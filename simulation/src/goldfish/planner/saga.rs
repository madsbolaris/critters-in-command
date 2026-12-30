//! Urza's Saga on the verified engine (shortcut audit P34, old runtime `etali_saga`, Saga
//! half). The engine adds the lore counters (CR 714.3b, at `begin_step(BeginningOfFirstMain)`),
//! raises the chapters, grants the gained abilities and sacrifices the Saga after chapter III.
//! The planner answers:
//!
//! - **Chapter III** ("search for an artifact card with mana cost {0} or {1}, put it onto the
//!   battlefield"): the old runtime's key since slice 40 (renewable {T} mana per activation,
//!   then no sacrifice-for-mana, then mana value; ties the lowest card id;
//!   `saga_search_choice`); none: decline.
//! - **Construct activations** (the chapter II gained `{2}, {T}: create a Construct token`,
//!   and any other `<mana>, {T}: create a token` ability without other costs): only
//!   postcombat, once nothing else uses the mana (the last step of the main-phase pass),
//!   as the old runtime ("Constructs from leftover mana postcombat"). The old runtime's chapter
//!   III response (a Construct in response to the chapter if it keeps the turn's best play) is
//!   not ported: the chapter resolves at once (**slower**, tiny).

use anyhow::{Result, anyhow};

use super::{Planner, engine_error, mana, mana_value, player_id};
use crate::game::{self, CardInstanceId, LibrarySearchChoice};
use crate::ir::{Ability, AbilityKind, CardType, Cost, Effect, ManaSymbol};

/// `<mana>, {T}: create a token`, no target, no other cost, no condition.
pub(super) fn is_mana_token_maker(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(ability.effects.as_slice(), [Effect::CreateToken { .. }])
        && matches!(&ability.cost, Cost::Composite(costs)
            if costs.len() == 2
                && costs.contains(&Cost::TapSource)
                && costs.iter().any(|cost| matches!(cost, Cost::Mana(_))))
}

/// Chapter III ranking (slice 40, the old runtime's `resolve_saga_search` key): the mana a
/// renewable (non-sacrifice) mana ability adds per activation, then no sacrifice-for-mana
/// ability, then mana value: Sol Ring (2) first, then Voltaic Key (no mana ability, but
/// nothing used up), then Lotus Petal (sacrificed). Slices 22-39 put any mana ability first,
/// so Lotus Petal beat Voltaic Key (Bello seed 145).
pub(super) fn saga_search_key(definition: &crate::ir::CardDefinition) -> (u32, bool, u32) {
    let mut renewable = 0u32;
    let mut sacrifices = false;
    for ability in &definition.abilities {
        if ability.kind != AbilityKind::Mana {
            continue;
        }
        if super::super::cost_contains_sacrifice(&ability.cost) {
            sacrifices = true;
            continue;
        }
        for effect in &ability.effects {
            if let Effect::AddMana { amount, .. } = effect {
                renewable += u32::from(*amount);
            }
        }
    }
    (renewable, !sacrifices, mana_value(&definition.mana_cost))
}

/// A/B switch (slice 40): `CIC_PLANNER_SAGA=generic` restores the slice 22-39 chapter III
/// ranking. Read once per process.
fn generic_saga_choice() -> bool {
    static GENERIC: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *GENERIC.get_or_init(|| std::env::var("CIC_PLANNER_SAGA").is_ok_and(|value| value == "generic"))
}

impl Planner {
    pub(super) fn saga_search_choice(
        &self,
        costs: &[Vec<ManaSymbol>],
    ) -> Result<LibrarySearchChoice> {
        let mut library: Vec<CardInstanceId> = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .to_vec();
        library.sort_unstable();
        let generic = generic_saga_choice();
        let mut best: Option<((u32, bool, u32), CardInstanceId)> = None;
        for card in library {
            let definition = self.definition(card)?;
            if !definition.card_types.contains(&CardType::Artifact)
                || definition.mana_cost.is_empty()
                || !costs.contains(&definition.mana_cost)
            {
                continue;
            }
            let key = if generic {
                // Slices 22-39: any mana ability first, then mana value.
                (
                    u32::from(
                        definition
                            .abilities
                            .iter()
                            .any(|ability| ability.kind == AbilityKind::Mana),
                    ),
                    true,
                    mana_value(&definition.mana_cost),
                )
            } else {
                saga_search_key(definition)
            };
            if best.is_none_or(|(other, _)| key > other) {
                best = Some((key, card));
            }
        }
        Ok(match best {
            Some((_, card)) => LibrarySearchChoice::Select(vec![card]),
            None => LibrarySearchChoice::Decline,
        })
    }

    /// One token-maker activation from leftover mana, postcombat (see the module docs).
    pub(super) fn activate_token_maker(&mut self) -> Result<bool> {
        if self.state.game.turn.phase != game::Phase::PostcombatMain {
            return Ok(false);
        }
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            let object = self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller != player_id(self.me) {
                continue;
            }
            let id = self.state.legacy_object_id(card).map_err(engine_error)?;
            if self.state.permanents.get(&id).is_none_or(|p| p.tapped) {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            let Some(index) = definition.abilities.iter().position(is_mana_token_maker) else {
                continue;
            };
            let Some(need) = mana::Need::from_symbols(
                &super::activations::cost_mana(&definition.abilities[index].cost),
                0,
            ) else {
                continue;
            };
            let groups: Vec<Vec<mana::ManaOption>> = mana::options(self.me, &self.state)
                .into_iter()
                .filter(|group| group.first().is_none_or(|option| option.source != card))
                .collect();
            let pool = mana::pool_units(self.me, &self.state);
            let Some(plan) = mana::solve(&groups, &pool, &need, None) else {
                continue;
            };
            let saved = self.state.clone();
            let saved_metrics = self.metrics.clone();
            let Some(_) = self.pay_plan(&groups, &plan)? else {
                self.state = saved;
                self.metrics = saved_metrics;
                continue;
            };
            if self.over() {
                return Ok(true);
            }
            if self
                .state
                .activate(&definition, index, self.me, id, &[], &[], None)
                .is_err()
            {
                self.state = saved;
                self.metrics = saved_metrics;
                continue;
            }
            self.resolve_stack()?;
            *self
                .policy_activations
                .entry(definition.name.clone())
                .or_default() += 1;
            return Ok(true);
        }
        Ok(false)
    }
}
