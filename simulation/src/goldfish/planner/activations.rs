//! Idle-mana tutor activations (shortcut audit P13), ported from the old runtime's policies so
//! the before/after comparison keeps the same choices:
//!
//! - **Wish** (Ring of Three Wishes, `GoldfishActivation::SearchToHand`): `{N}, {T}, remove a
//!   counter: search for a card, put it into your hand`. The card is the castable matching
//!   card with the highest mana value, ties going to the lowest card instance id
//!   (`tutor_target`).
//! - **Metalcraft** (Inventors' Fair, `MetalcraftTutor`): `{N}, {T}, sacrifice this` with three
//!   artifacts. The card is a castable artifact whose mana value is at most the plain `{T}`
//!   mana of the player's *other* permanents, highest mana value first.
//! - **Moonsilver** (Moonsilver Key, `moonsilver_key_target`): a basic land, if a land play is
//!   left and the hand has no land. Otherwise a castable mana artifact within that budget
//!   (Forsaken Monument ranked just above mana value 6). Otherwise a basic land, if the hand
//!   has no land. Otherwise nothing.
//!
//! As in the old runtime, these run only once the main phase can cast nothing more (the mana
//! is otherwise idle). The mana is paid by sources other than the activating permanent. The
//! engine activates the ability, pays every cost, checks the activation condition, and
//! resolves the search with the card chosen here (`Planner::forced_search`).

use anyhow::{Result, anyhow};

use super::{CardType, ME, Planner, coverage, engine_error, mana, mana_value, player_id};
use crate::game::{self, CardInstanceId};
use crate::ir::{Ability, AbilityKind, CardDefinition, Condition, Cost, Effect, ManaSymbol};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tutor {
    Wish,
    Metalcraft,
    Moonsilver,
}

/// The tutor shape of an activated ability, if it is one of the three reviewed shapes.
pub(super) fn tutor_kind(ability: &Ability) -> Option<Tutor> {
    if ability.kind != AbilityKind::Activated
        || !ability.targets.is_empty()
        || !cost_has(&ability.cost, &|cost| *cost == Cost::TapSource)
    {
        return None;
    }
    let sacrifices = cost_has(&ability.cost, &|cost| *cost == Cost::SacrificeSource);
    let removes_counter = cost_has(&ability.cost, &|cost| {
        matches!(cost, Cost::RemoveCounters { .. })
    });
    match (ability.effects.as_slice(), &ability.activation_condition) {
        ([Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { .. }], None) if sacrifices => {
            Some(Tutor::Moonsilver)
        }
        ([Effect::SearchLibraryPutInHand { .. }], Some(Condition::ControlsArtifactsAtLeast(_)))
            if sacrifices =>
        {
            Some(Tutor::Metalcraft)
        }
        ([Effect::SearchLibraryPutInHand { .. }], None) if removes_counter && !sacrifices => {
            Some(Tutor::Wish)
        }
        _ => None,
    }
}

fn cost_has(cost: &Cost, predicate: &dyn Fn(&Cost) -> bool) -> bool {
    match cost {
        Cost::Composite(costs) => costs.iter().any(|cost| cost_has(cost, predicate)),
        other => predicate(other),
    }
}

/// The mana symbols of an activation cost (`{N}` parts of a composite cost).
fn cost_mana(cost: &Cost) -> Vec<ManaSymbol> {
    match cost {
        Cost::Mana(symbols) => symbols.clone(),
        Cost::Composite(costs) => costs.iter().flat_map(cost_mana).collect(),
        _ => Vec::new(),
    }
}

/// A card the planner can cast (the old runtime's `is_castable_card`).
fn castable(definition: &CardDefinition) -> bool {
    coverage::castable_permanent(definition) || coverage::castable_spell(definition)
}

impl Planner {
    /// Try each tutor activation of the player's permanents in battlefield order; the first
    /// one with a target that the other mana sources can pay for is activated and resolved.
    pub(super) fn activate_idle_tutor(&mut self) -> Result<bool> {
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            if self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?
                .controller
                != player_id(ME)
            {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            for (index, ability) in definition.abilities.iter().enumerate() {
                let Some(kind) = tutor_kind(ability) else {
                    continue;
                };
                let Some(target) = self.tutor_target(kind, card, ability)? else {
                    continue;
                };
                let Some(need) = mana::Need::from_symbols(&cost_mana(&ability.cost), 0) else {
                    continue;
                };
                let groups: Vec<Vec<mana::ManaOption>> = mana::options(&self.state)
                    .into_iter()
                    .filter(|group| group.first().is_none_or(|option| option.source != card))
                    .collect();
                let pool = mana::pool_units(&self.state);
                let Some(plan) = mana::solve(&groups, &pool, &need, None) else {
                    continue;
                };
                let saved = self.state.clone();
                let saved_metrics = self.metrics.clone();
                let Some(produced) = self.pay_plan(&groups, &plan)? else {
                    self.state = saved;
                    self.metrics = saved_metrics;
                    continue;
                };
                if self.over() {
                    return Ok(true);
                }
                let id = self.state.legacy_object_id(card).map_err(engine_error)?;
                if self
                    .state
                    .activate(&definition, index, ME, id, &[], &[], None)
                    .is_err()
                {
                    self.state = saved;
                    self.metrics = saved_metrics;
                    continue;
                }
                if let Some(turn) = self.metrics.current() {
                    turn.mana_produced += produced;
                }
                self.forced_search = Some(target);
                let resolved = self.resolve_stack();
                self.forced_search = None;
                resolved?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Total plain `{T}` mana (the best `{T}`-only mana ability of each permanent, tapped or
    /// not) of the player's permanents other than `source` (the old `plain_tap_mana_yield`
    /// budget).
    fn other_plain_tap_mana(&self, source: CardInstanceId) -> Result<u32> {
        let mut budget = 0u32;
        for card in self.state.game.cards_in(game::Zone::Battlefield) {
            if *card == source
                || self
                    .state
                    .game
                    .object(*card)
                    .map_err(|error| anyhow!("{error:?}"))?
                    .controller
                    != player_id(ME)
            {
                continue;
            }
            let definition = self
                .state
                .effective_definition(*card)
                .map_err(engine_error)?;
            let mut best = 0u32;
            for ability in &definition.abilities {
                if ability.kind != AbilityKind::Mana || ability.cost != Cost::TapSource {
                    continue;
                }
                let total: u32 = ability
                    .effects
                    .iter()
                    .map(|effect| match effect {
                        Effect::AddMana { amount, .. }
                        | Effect::AddManaAnyColor { amount }
                        | Effect::AddManaChoice { amount, .. }
                        | Effect::AddManaCommanderIdentity { amount } => u32::from(*amount),
                        _ => 0,
                    })
                    .sum();
                best = best.max(total);
            }
            budget += best;
        }
        Ok(budget)
    }

    fn hand_has_land(&self) -> Result<bool> {
        for card in self.hand() {
            let definition = self.definition(card)?;
            // The lands `play_land` would play (not a modal double-faced card's back).
            if definition.card_types.contains(&CardType::Land)
                && !matches!(
                    definition.other_face.as_deref(),
                    Some(crate::ir::OtherFace::ModalBack(_))
                )
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn land_play_left(&self) -> Result<bool> {
        let me = player_id(ME);
        let player = self
            .state
            .game
            .player(me)
            .map_err(|error| anyhow!("{error:?}"))?;
        let limit = self
            .state
            .game
            .land_play_limit(me, &self.state.definitions)
            .map_err(|error| anyhow!("{error:?}"))?;
        Ok(player.land_plays_used < limit)
    }

    /// The card a tutor activation will fetch, or `None` to decline (nothing is paid).
    fn tutor_target(
        &self,
        kind: Tutor,
        source: CardInstanceId,
        ability: &Ability,
    ) -> Result<Option<CardInstanceId>> {
        let mut library: Vec<CardInstanceId> = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(ME)))
            .to_vec();
        library.sort_unstable();
        match kind {
            Tutor::Wish | Tutor::Metalcraft => {
                let Some(Effect::SearchLibraryPutInHand { filter, .. }) = ability.effects.first()
                else {
                    return Ok(None);
                };
                let budget = if kind == Tutor::Metalcraft {
                    Some(self.other_plain_tap_mana(source)?)
                } else {
                    None
                };
                let mut best: Option<(u32, CardInstanceId)> = None;
                for card in library {
                    let definition = self.definition(card)?;
                    if !filter.matches(definition) || !castable(definition) {
                        continue;
                    }
                    if kind == Tutor::Metalcraft
                        && !definition.card_types.contains(&CardType::Artifact)
                    {
                        continue;
                    }
                    let value = mana_value(&definition.mana_cost);
                    if budget.is_some_and(|budget| value > budget) {
                        continue;
                    }
                    // Library ids ascend, so a strictly greater value keeps the lowest id.
                    if best.is_none_or(|(best_value, _)| value > best_value) {
                        best = Some((value, card));
                    }
                }
                Ok(best.map(|(_, card)| card))
            }
            Tutor::Moonsilver => {
                let budget = self.other_plain_tap_mana(source)?;
                let mut best_basic: Option<(i64, CardInstanceId)> = None;
                let mut best_artifact: Option<(u32, CardInstanceId)> = None;
                for card in library {
                    let definition = self.definition(card)?;
                    if crate::ir::is_mana_artifact_or_basic_land(definition) != Some(true) {
                        continue;
                    }
                    if definition.card_types.contains(&CardType::Land) {
                        let score = self.land_score(definition)?;
                        if best_basic.is_none_or(|(best_score, _)| score > best_score) {
                            best_basic = Some((score, card));
                        }
                    } else if castable(definition) {
                        let value = mana_value(&definition.mana_cost);
                        let rank = value * 10
                            + if crate::ir::is_forsaken_monument_card(definition) {
                                15
                            } else {
                                0
                            };
                        if value <= budget
                            && best_artifact.is_none_or(|(best_rank, _)| rank > best_rank)
                        {
                            best_artifact = Some((rank, card));
                        }
                    }
                }
                let basic = best_basic.map(|(_, card)| card);
                let artifact = best_artifact.map(|(_, card)| card);
                let needs_land = !self.hand_has_land()?;
                if needs_land && self.land_play_left()? && basic.is_some() {
                    return Ok(basic);
                }
                if artifact.is_some() {
                    return Ok(artifact);
                }
                Ok(if needs_land { basic } else { None })
            }
        }
    }
}
