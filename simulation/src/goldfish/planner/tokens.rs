//! "Tap N untapped tokens you control" abilities (Baylen, the Haymaker) on the verified
//! engine (shortcut audit P24; a new policy: the old runtime never ran Baylen).
//!
//! Token choice (`spare_tokens`): own untapped tokens matching the cost's filter that have no
//! mana ability of their own (those stay mana sources), and before combat none that could
//! still attack; noncreature tokens first, then the lowest power, then card id.
//!
//! - Mana (`{tap two tokens}: one mana of any colour`): offered to the mana solver as one
//!   option group per disjoint set of spare tokens (`mana::options`, the same order), with the
//!   tapped tokens' creature penalty, so tokens are tapped for mana only after other sources.
//! - Pump (`{tap four tokens}: three +1/+1 counters and trample`): before combat, only while
//!   the source could attack.
//! - Draw (`{tap three tokens}: draw a card`): in either main phase, once nothing else is
//!   left to do (the policy activation pass).

use anyhow::Result;

use super::{CardType, Planner, engine_error};
use crate::engine::{self, GameState};
use crate::game::{self, CardInstanceId};
use crate::ir::{Ability, AbilityKind, Cost, Effect, PermanentFilter};

/// The shape of a tap-tokens activated ability the planner uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TapTokens {
    Draw,
    Pump,
}

/// The `TapPermanents` cost of an ability whose whole cost is tapping untapped tokens.
pub(super) fn tap_tokens_cost(ability: &Ability) -> Option<(usize, &PermanentFilter)> {
    match &ability.cost {
        Cost::TapPermanents { count, filter }
            if filter.token
                && filter.untapped
                && filter.controller == crate::ir::ControllerPredicate::You =>
        {
            Some((*count, filter))
        }
        _ => None,
    }
}

pub(super) fn tap_tokens_kind(ability: &Ability) -> Option<TapTokens> {
    if ability.kind != AbilityKind::Activated
        || ability.activation_condition.is_some()
        || !ability.targets.is_empty()
    {
        return None;
    }
    tap_tokens_cost(ability)?;
    match ability.effects.as_slice() {
        [Effect::DrawCards { .. }] => Some(TapTokens::Draw),
        [
            Effect::AddCountersToSource { .. },
            Effect::GrantKeywordToSource { .. },
        ] => Some(TapTokens::Pump),
        _ => None,
    }
}

/// The spare tokens for a tap-tokens cost, best first (see the module docs). `precombat`
/// excludes tokens that could still attack.
pub(super) fn spare_tokens(
    me: usize,
    state: &GameState,
    filter: &PermanentFilter,
    precombat: bool,
) -> Result<Vec<engine::ObjectId>> {
    let sources = state.registered_sources();
    let mut found: Vec<(bool, i32, CardInstanceId, engine::ObjectId)> = Vec::new();
    for card in state.game.cards_in(game::Zone::Battlefield) {
        let Some(id) = state.registered_permanents.get(card).copied() else {
            continue;
        };
        let Some(permanent) = state.permanents.get(&id) else {
            continue;
        };
        if permanent.controller != me || permanent.tapped || !permanent.token {
            continue;
        }
        let characteristics = state
            .characteristics_for(&sources, id)
            .map_err(engine_error)?;
        if !filter.card_types.is_empty()
            && !filter
                .card_types
                .iter()
                .any(|kind| characteristics.card_types.contains(kind))
        {
            continue;
        }
        let definition = state.effective_definition(*card).map_err(engine_error)?;
        if definition
            .abilities
            .iter()
            .any(|ability| ability.kind == AbilityKind::Mana)
        {
            continue;
        }
        let creature = characteristics.card_types.contains(&CardType::Creature);
        if precombat && creature && state.can_attack(id).map_err(engine_error)? {
            continue;
        }
        found.push((creature, characteristics.power, *card, id));
    }
    found.sort();
    Ok(found.into_iter().map(|(_, _, _, id)| id).collect())
}

impl Planner {
    /// Try the tap-tokens activations of the player's permanents (pump before combat first,
    /// then draw). Returns whether one was activated.
    pub(super) fn activate_tap_tokens(&mut self) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        for wanted in [TapTokens::Pump, TapTokens::Draw] {
            if wanted == TapTokens::Pump && !precombat {
                continue;
            }
            for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
                let Some(id) = self.state.registered_permanents.get(&card).copied() else {
                    continue;
                };
                if self
                    .state
                    .permanents
                    .get(&id)
                    .is_none_or(|permanent| permanent.controller != self.me)
                {
                    continue;
                }
                let definition = self
                    .state
                    .effective_definition(card)
                    .map_err(engine_error)?;
                for (index, ability) in definition.abilities.iter().enumerate() {
                    if tap_tokens_kind(ability) != Some(wanted) {
                        continue;
                    }
                    if wanted == TapTokens::Pump && !self.could_attack(card)? {
                        continue;
                    }
                    let Some((count, filter)) = tap_tokens_cost(ability) else {
                        continue;
                    };
                    let tokens = spare_tokens(self.me, &self.state, filter, precombat)?;
                    if tokens.len() < count {
                        continue;
                    }
                    let selected = &tokens[..count];
                    let saved = self.state.clone();
                    if self
                        .state
                        .activate(&definition, index, self.me, id, selected, &[], None)
                        .is_err()
                    {
                        self.state = saved;
                        continue;
                    }
                    *self
                        .policy_activations
                        .entry(format!("{} ({wanted:?})", definition.name))
                        .or_default() += 1;
                    self.resolve_stack()?;
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
