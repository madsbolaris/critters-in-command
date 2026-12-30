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

use super::{CardType, Planner, coverage, engine_error, mana, mana_value, player_id};
use crate::engine::ObjectId;
use crate::game::{self, CardInstanceId};
use crate::ir::{
    Ability, AbilityKind, AffectedPlayer, CardDefinition, Condition, Cost, Effect, ManaSymbol,
    PermanentFilter, Supertype,
};

/// Life the planner keeps after paying life for a token (old runtime `TOKEN_LIFE_FLOOR`).
const TOKEN_LIFE_FLOOR: i32 = 10;
/// Lands kept after sacrificing one for a token, at least (old runtime `SPARE_LAND_FLOOR`).
const SPARE_LAND_FLOOR: usize = 6;

/// `{mana}, {T}, <discard | pay life | sacrifice>: <effect>` activations (old runtime
/// `CostedMode`: Trading Post, Hammer of Purphoros).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Costed {
    DiscardForLife,
    CreateToken,
    SacrificeForReturn,
    SacrificeForDraw,
}

/// The policy activations (shortcut audit P13, P18), all tried in one battlefield-order pass
/// once nothing more can be cast (old runtime `activate_next_ability`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Policy {
    Tutor(Tutor),
    /// Voltaic Key: `{1}, {T}: untap target artifact`.
    Untap,
    /// Quicksilver Amulet, Monster Manual: `{N}, {T}: you may put a creature card from your
    /// hand onto the battlefield`.
    PutFromHand,
    Costed(Costed),
}

/// What a policy activation will do: the cost selection (discard, sacrifice), the target,
/// the card its resolution picks, and whether a land is sacrificed after paying the mana.
#[derive(Clone, Debug, Default)]
struct Choice {
    selected: Vec<CardInstanceId>,
    targets: Vec<CardInstanceId>,
    pick: Option<CardInstanceId>,
    land_after_paying: Option<PermanentFilter>,
}

/// The policy shape of an activated ability, if it has one.
pub(super) fn policy_kind(ability: &Ability) -> Option<Policy> {
    if let Some(tutor) = tutor_kind(ability) {
        return Some(Policy::Tutor(tutor));
    }
    if ability.kind != AbilityKind::Activated
        || ability.activation_condition.is_some()
        || !cost_has(&ability.cost, &|cost| *cost == Cost::TapSource)
    {
        return None;
    }
    let extras = cost_extras(&ability.cost);
    match (
        ability.effects.as_slice(),
        extras.as_slice(),
        ability.targets.len(),
    ) {
        ([Effect::UntapTarget], [], 1) => Some(Policy::Untap),
        (
            [
                Effect::PutFromHandOntoBattlefield {
                    optional: true,
                    tapped: false,
                    maximum: Some(1),
                    ..
                },
            ],
            [],
            0,
        ) => Some(Policy::PutFromHand),
        (
            [
                Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    ..
                },
            ],
            [Cost::Discard { count: 1, .. }],
            0,
        ) => Some(Policy::Costed(Costed::DiscardForLife)),
        ([Effect::CreateToken { .. }], [Cost::PayLife(_) | Cost::SacrificeTarget { .. }], 0) => {
            Some(Policy::Costed(Costed::CreateToken))
        }
        ([Effect::ReturnFromGraveyardToHandTarget], [Cost::SacrificeTarget { .. }], 1) => {
            Some(Policy::Costed(Costed::SacrificeForReturn))
        }
        ([Effect::DrawCards { .. }], [Cost::SacrificeTarget { .. }], 0) => {
            Some(Policy::Costed(Costed::SacrificeForDraw))
        }
        _ => None,
    }
}

/// The parts of an activation cost other than mana and `{T}`.
fn cost_extras(cost: &Cost) -> Vec<&Cost> {
    match cost {
        Cost::Composite(costs) => costs.iter().flat_map(cost_extras).collect(),
        Cost::Mana(_) | Cost::TapSource => Vec::new(),
        other => vec![other],
    }
}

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
pub(super) fn cost_mana(cost: &Cost) -> Vec<ManaSymbol> {
    match cost {
        Cost::Mana(symbols) => symbols.clone(),
        Cost::Composite(costs) => costs.iter().flat_map(cost_mana).collect(),
        _ => Vec::new(),
    }
}

/// The best plain `{T}` mana ability's mana of a permanent (the old `plain_tap_mana_yield`).
pub(super) fn plain_tap_mana(definition: &CardDefinition) -> u32 {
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
    best
}

/// A card the planner can cast (the old runtime's `is_castable_card`).
pub(super) fn castable(definition: &CardDefinition) -> bool {
    coverage::castable_permanent(definition)
        || (coverage::castable_spell(definition) && !coverage::is_deferred_spell(definition))
}

impl Planner {
    /// Try each policy activation of the player's permanents in battlefield and ability order;
    /// the first one the policy accepts and the other mana sources can pay for is activated
    /// and resolved (old runtime `activate_next_ability`).
    pub(super) fn activate_policy_ability(&mut self) -> Result<bool> {
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            if self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?
                .controller
                != player_id(self.me)
            {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            for (index, ability) in definition.abilities.iter().enumerate() {
                let Some(policy) = policy_kind(ability) else {
                    continue;
                };
                let Some(mut choice) = self.policy_choice(policy, card, index, &definition)? else {
                    continue;
                };
                let Some(need) = mana::Need::from_symbols(&cost_mana(&ability.cost), 0) else {
                    continue;
                };
                let groups: Vec<Vec<mana::ManaOption>> = mana::options(self.me, &self.state)
                    .into_iter()
                    .filter(|group| {
                        group.first().is_none_or(|option| {
                            option.source != card
                                && !choice.selected.contains(&option.source)
                                && !choice.targets.contains(&option.source)
                        })
                    })
                    .collect();
                let pool = mana::pool_units(self.me, &self.state);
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
                if let Some(filter) = choice.land_after_paying.take() {
                    let Some(land) = self.spare_land(card, &filter)? else {
                        self.state = saved;
                        self.metrics = saved_metrics;
                        continue;
                    };
                    choice.selected.push(land);
                }
                let id = self.state.legacy_object_id(card).map_err(engine_error)?;
                let selected = self.object_ids(&choice.selected)?;
                let targets = self.object_ids(&choice.targets)?;
                if self
                    .state
                    .activate(&definition, index, self.me, id, &selected, &targets, None)
                    .is_err()
                {
                    self.state = saved;
                    self.metrics = saved_metrics;
                    continue;
                }
                if let Some(turn) = self.metrics.current() {
                    turn.mana_produced += produced;
                }
                self.forced_search = choice.pick;
                let resolved = self.resolve_stack();
                self.forced_search = None;
                resolved?;
                *self
                    .policy_activations
                    .entry(definition.name.clone())
                    .or_default() += 1;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The policy's decision for one activation, or `None` to decline (nothing is paid).
    fn policy_choice(
        &self,
        policy: Policy,
        source: CardInstanceId,
        index: usize,
        definition: &CardDefinition,
    ) -> Result<Option<Choice>> {
        let ability = &definition.abilities[index];
        Ok(match policy {
            Policy::Tutor(kind) => self
                .tutor_target(kind, source, ability)?
                .map(|card| Choice {
                    pick: Some(card),
                    ..Choice::default()
                }),
            Policy::Untap => {
                if !self.castable_waiting_for_mana()? {
                    return Ok(None);
                }
                self.untap_target(source, ability)?.map(|card| Choice {
                    targets: vec![card],
                    ..Choice::default()
                })
            }
            Policy::PutFromHand => self.put_from_hand_target(ability)?.map(|card| Choice {
                pick: Some(card),
                ..Choice::default()
            }),
            Policy::Costed(mode) => self.costed_choice(mode, source, index, definition)?,
        })
    }

    /// Old runtime `choose_costed_activation` (P18), per mode:
    /// discard-for-life only postcombat with more than seven cards in hand (the first card,
    /// one cleanup would discard anyway); a token for life only while life stays above
    /// `TOKEN_LIFE_FLOOR` and no other costed ability of the source would activate; a token
    /// for a land only if a land is spare (`spare_land`, chosen after paying); any other
    /// sacrifice only an expendable token; return only a castable artifact card (highest
    /// mana value, lowest id); draw only with a nonempty library.
    fn costed_choice(
        &self,
        mode: Costed,
        source: CardInstanceId,
        index: usize,
        definition: &CardDefinition,
    ) -> Result<Option<Choice>> {
        let ability = &definition.abilities[index];
        let extras = cost_extras(&ability.cost);
        let Some(extra) = extras.first() else {
            return Ok(None);
        };
        let mut choice = Choice::default();
        match extra {
            Cost::Discard { .. } => {
                let hand = self.hand();
                if self.state.game.turn.phase != game::Phase::PostcombatMain
                    || hand.len() <= super::MAX_HAND_SIZE
                {
                    return Ok(None);
                }
                let Some(card) = hand.into_iter().find(|card| *card != self.commander) else {
                    return Ok(None);
                };
                choice.selected.push(card);
            }
            Cost::PayLife(amount) => {
                if self.state.players[self.me].life - i32::from(*amount) <= TOKEN_LIFE_FLOOR {
                    return Ok(None);
                }
            }
            Cost::SacrificeTarget { filter } => {
                if filter.card_types == [CardType::Land] && mode == Costed::CreateToken {
                    if self.spare_land(source, filter)?.is_none() {
                        return Ok(None);
                    }
                    choice.land_after_paying = Some(filter.clone());
                } else {
                    let Some(victim) = self.expendable_token(source, filter)? else {
                        return Ok(None);
                    };
                    choice.selected.push(victim);
                }
            }
            _ => return Ok(None),
        }
        match mode {
            Costed::DiscardForLife => {}
            Costed::CreateToken => {
                if matches!(extra, Cost::PayLife(_)) {
                    for (other_index, other) in definition.abilities.iter().enumerate() {
                        let Some(Policy::Costed(other_mode)) = policy_kind(other) else {
                            continue;
                        };
                        if other_index != index
                            && other_mode != Costed::CreateToken
                            && self
                                .costed_choice(other_mode, source, other_index, definition)?
                                .is_some()
                        {
                            return Ok(None);
                        }
                    }
                }
            }
            Costed::SacrificeForReturn => {
                let Some(target) = self.graveyard_return_target()? else {
                    return Ok(None);
                };
                choice.targets.push(target);
            }
            Costed::SacrificeForDraw => {
                if self
                    .state
                    .game
                    .cards_in(game::Zone::Library(player_id(self.me)))
                    .is_empty()
                {
                    return Ok(None);
                }
            }
        }
        Ok(Some(choice))
    }

    /// The castable artifact card in the graveyard with the highest mana value, lowest id
    /// first (old runtime `graveyard_return_target`; Trading Post's target filter).
    fn graveyard_return_target(&self) -> Result<Option<CardInstanceId>> {
        let mut graveyard = self
            .state
            .game
            .cards_in(game::Zone::Graveyard(player_id(self.me)))
            .to_vec();
        graveyard.sort_unstable();
        let mut best: Option<(u32, CardInstanceId)> = None;
        for card in graveyard {
            let definition = self.definition(card)?;
            if !castable(definition) || !definition.card_types.contains(&CardType::Artifact) {
                continue;
            }
            let value = mana_value(&definition.mana_cost);
            if best.is_none_or(|(best_value, _)| value > best_value) {
                best = Some((value, card));
            }
        }
        Ok(best.map(|(_, card)| card))
    }

    /// The player's battlefield permanents, with their engine ids, in battlefield order.
    fn own_permanents(&self) -> Vec<(CardInstanceId, ObjectId)> {
        self.state
            .game
            .cards_in(game::Zone::Battlefield)
            .iter()
            .filter_map(|card| {
                let id = *self.state.registered_permanents.get(card)?;
                let permanent = self.state.permanents.get(&id)?;
                (permanent.controller == self.me).then_some((*card, id))
            })
            .collect()
    }

    /// Engine object ids of `cards` (battlefield permanents by their permanent id, other
    /// cards by their legacy id).
    fn object_ids(&self, cards: &[CardInstanceId]) -> Result<Vec<ObjectId>> {
        cards
            .iter()
            .map(|card| match self.state.registered_permanents.get(card) {
                Some(id) if self.state.game.zone_of(*card) == Ok(game::Zone::Battlefield) => {
                    Ok(*id)
                }
                _ => self.state.legacy_object_id(*card).map_err(engine_error),
            })
            .collect()
    }

    /// A token whose sacrifice costs nothing usable (old runtime `expendable_token`): a
    /// token other than `source` with no abilities that is not a creature or has power 0 or
    /// less, matching the sacrifice filter's card types; battlefield order.
    fn expendable_token(
        &self,
        source: CardInstanceId,
        filter: &PermanentFilter,
    ) -> Result<Option<CardInstanceId>> {
        let sources = self.state.registered_sources();
        for (card, id) in self.own_permanents() {
            let Some(permanent) = self.state.permanents.get(&id) else {
                continue;
            };
            if card == source || !permanent.token || !self.definition(card)?.abilities.is_empty() {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, id)
                .map_err(engine_error)?;
            if !filter
                .card_types
                .iter()
                .all(|kind| characteristics.card_types.contains(kind))
            {
                continue;
            }
            if !characteristics.card_types.contains(&CardType::Creature)
                || characteristics.power <= 0
            {
                return Ok(Some(card));
            }
        }
        Ok(None)
    }

    /// The most mana a cast candidate (commander tax included) would cost now (old runtime
    /// `largest_pending_cost`).
    fn largest_pending_cost(&self) -> Result<u32> {
        let mut largest = 0;
        for card in self.cast_candidates(&self.state)? {
            if let Some(need) = super::cast_need(self.me, &self.state, card)? {
                largest = largest.max(need.total());
            }
        }
        Ok(largest)
    }

    /// A land to sacrifice, if one is spare (old runtime `spare_land`): at least
    /// `max(SPARE_LAND_FLOOR, largest_pending_cost)` lands stay; the land has only mana
    /// abilities, is not `source` and matches the filter's card types. Tapped first, then
    /// basic, then the lowest card id.
    fn spare_land(
        &self,
        source: CardInstanceId,
        filter: &PermanentFilter,
    ) -> Result<Option<CardInstanceId>> {
        let sources = self.state.registered_sources();
        let mut lands = Vec::new();
        for (card, id) in self.own_permanents() {
            let characteristics = self
                .state
                .characteristics_for(&sources, id)
                .map_err(engine_error)?;
            if characteristics.card_types.contains(&CardType::Land) {
                lands.push((card, id, characteristics.card_types));
            }
        }
        drop(sources);
        let keep = SPARE_LAND_FLOOR.max(self.largest_pending_cost()? as usize);
        if lands.len() <= keep {
            return Ok(None);
        }
        type Rank = (bool, bool, std::cmp::Reverse<CardInstanceId>);
        let mut best: Option<(Rank, CardInstanceId)> = None;
        for (card, id, card_types) in lands {
            let definition = self.definition(card)?;
            if card == source
                || card == self.commander
                || definition
                    .abilities
                    .iter()
                    .any(|ability| ability.kind != AbilityKind::Mana)
                || !filter
                    .card_types
                    .iter()
                    .all(|kind| card_types.contains(kind))
            {
                continue;
            }
            let tapped = self.state.permanents.get(&id).is_some_and(|p| p.tapped);
            let key = (
                tapped,
                definition.supertypes.contains(&Supertype::Basic),
                std::cmp::Reverse(card),
            );
            if best.as_ref().is_none_or(|(best_key, _)| key > *best_key) {
                best = Some((key, card));
            }
        }
        Ok(best.map(|(_, card)| card))
    }

    /// Whether a cast candidate exists that the mana sources can't pay for now (old runtime
    /// `castable_card_waiting_for_mana`): extra mana is only useful then.
    fn castable_waiting_for_mana(&self) -> Result<bool> {
        let groups = mana::options(self.me, &self.state);
        let pool = mana::pool_units(self.me, &self.state);
        for card in self.cast_candidates(&self.state)? {
            let Some(need) = super::cast_need(self.me, &self.state, card)? else {
                continue;
            };
            if mana::solve(&groups, &pool, &need, self.state.definitions.get(&card)).is_none() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Voltaic Key's untap target (old runtime `ranked_untap_targets`): a tapped permanent of
    /// the player's other than the Key, matching the target's card types, with no activated
    /// abilities, not a summoning-sick creature without haste, whose plain `{T}` mana exceeds
    /// the activation's mana; the most mana first, ties in battlefield order.
    fn untap_target(
        &self,
        source: CardInstanceId,
        ability: &Ability,
    ) -> Result<Option<CardInstanceId>> {
        let cost_total = mana_value(&cost_mana(&ability.cost));
        let Some(spec) = ability.targets.first() else {
            return Ok(None);
        };
        let sources = self.state.registered_sources();
        let mut best: Option<(u32, CardInstanceId)> = None;
        for (card, id) in self.own_permanents() {
            let Some(permanent) = self.state.permanents.get(&id) else {
                continue;
            };
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            if card == source
                || !permanent.tapped
                || definition
                    .abilities
                    .iter()
                    .any(|ability| ability.kind == AbilityKind::Activated)
            {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, id)
                .map_err(engine_error)?;
            if !spec
                .filter
                .card_types
                .iter()
                .all(|kind| characteristics.card_types.contains(kind))
                || (permanent.summoning_sick
                    && characteristics.card_types.contains(&CardType::Creature)
                    && !characteristics.haste)
            {
                continue;
            }
            let produced = plain_tap_mana(&definition);
            if produced > cost_total && best.is_none_or(|(best_yield, _)| produced > best_yield) {
                best = Some((produced, card));
            }
        }
        Ok(best.map(|(_, card)| card))
    }

    /// The card a put-from-hand activation puts (old runtime `ranked_put_from_hand`): a
    /// castable nonland permanent card in hand matching the filter that the mana sources
    /// can't pay for now, highest mana value first, ties in hand order.
    fn put_from_hand_target(&self, ability: &Ability) -> Result<Option<CardInstanceId>> {
        let Some(Effect::PutFromHandOntoBattlefield { filter, .. }) = ability.effects.first()
        else {
            return Ok(None);
        };
        let groups = mana::options(self.me, &self.state);
        let pool = mana::pool_units(self.me, &self.state);
        let mut best: Option<(u32, CardInstanceId)> = None;
        for card in self.hand() {
            let definition = self.definition(card)?;
            if !filter.matches(definition)
                || definition.card_types.contains(&CardType::Land)
                || !coverage::castable_permanent(definition)
            {
                continue;
            }
            if let Some(need) = super::cast_need(self.me, &self.state, card)?
                && mana::solve(&groups, &pool, &need, Some(definition)).is_some()
            {
                continue;
            }
            let value = mana_value(&definition.mana_cost);
            if best.is_none_or(|(best_value, _)| value > best_value) {
                best = Some((value, card));
            }
        }
        Ok(best.map(|(_, card)| card))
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
                    != player_id(self.me)
            {
                continue;
            }
            let definition = self
                .state
                .effective_definition(*card)
                .map_err(engine_error)?;
            budget += plain_tap_mana(&definition);
        }
        Ok(budget)
    }

    fn hand_has_land(&self) -> Result<bool> {
        for card in self.hand() {
            let definition = self.definition(card)?;
            // The lands `play_land` would play (either face of a modal double-faced land).
            if definition.card_types.contains(&CardType::Land) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn land_play_left(&self) -> Result<bool> {
        let me = player_id(self.me);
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
            .cards_in(game::Zone::Library(player_id(self.me)))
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
