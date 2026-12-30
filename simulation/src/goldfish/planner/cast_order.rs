//! Cast order (shortcut audit P3, slice 36): the old runtime's A/B-tested cast policy
//! (`goldfish::cast_next_permanent` and `cast_priority_order`), ported so the paired Bello
//! before/after comparison measures rules, not a different policy.
//!
//! - When the commander can be cast, it is cast first, unless one of the before-commander
//!   cards (Thran Dynamo, Blinkmoth Urn, Coveted Jewel, Bonehoard Dracosaur; old Critic B
//!   rounds 3-4) is affordable: the first of those in priority order is cast instead.
//! - Otherwise the priority order: engine-first cards (The Immortal Sun, Forsaken Monument,
//!   Cosmic Cube, Blinkmoth Urn, Mole Module, Stone Calendar, Etali), then ramp (sorceries,
//!   Aura ramp, permanents with a mana ability), then Mole Module within the engine tier, then
//!   highest mana value, then a card playable only this turn (exile, Forge top). Ties keep
//!   hand order, then exile, then the Forge top (old `playable_cards`).
//! - Ghalta, Stampede Tyrant goes just before Etali when Etali would come first.
//! - Rings of Brighthearth is never cast (old Critic B round 4).
//!
//! The first card in that order that the mana solver can pay is cast.

use std::cmp::Reverse;

use anyhow::Result;

use super::{CardDefinition, CardInstanceId, CardType, Planner, coverage, game, mana_value};
use crate::engine::GameState;
use crate::ir::AbilityKind;

const ARTIFACT_ENGINES: [&str; 4] = [
    "Cosmic Cube",
    "Blinkmoth Urn",
    "Mole Module",
    "Stone Calendar",
];

const BEFORE_COMMANDER: [&str; 4] = [
    "Thran Dynamo",
    "Blinkmoth Urn",
    "Coveted Jewel",
    "Bonehoard Dracosaur",
];

fn is_etali(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Creature)
        && definition
            .abilities
            .iter()
            .any(crate::ir::is_etali_etb_trigger)
}

fn engine_first(definition: &CardDefinition) -> bool {
    crate::ir::is_immortal_sun_card(definition)
        || crate::ir::is_forsaken_monument_card(definition)
        || (definition.card_types == [CardType::Artifact]
            && ARTIFACT_ENGINES.contains(&definition.name.as_str()))
        || is_etali(definition)
}

fn ramp(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Sorcery)
        || coverage::is_aura_ramp(definition)
        || definition
            .abilities
            .iter()
            .any(|ability| ability.kind == AbilityKind::Mana)
}

/// Whether the policy casts `definition` before an affordable commander.
pub(super) fn before_commander(definition: &CardDefinition) -> bool {
    BEFORE_COMMANDER.contains(&definition.name.as_str())
}

impl Planner {
    /// `candidates` (from `cast_candidates`) without the commander, in the policy's priority
    /// order (see the module comment).
    pub(super) fn cast_priority(
        &self,
        state: &GameState,
        candidates: &[CardInstanceId],
    ) -> Result<Vec<CardInstanceId>> {
        let hand = state
            .game
            .cards_in(game::Zone::Hand(super::player_id(self.me)));
        let exiled = self.exile_playable(state)?;
        let mut keyed = Vec::new();
        for card in candidates {
            if *card == self.commander {
                continue;
            }
            let definition = self.definition(*card)?;
            if definition.name == "Rings of Brighthearth" {
                continue;
            }
            // Old `playable_cards` order: hand, then exile, then the Forge top.
            let (place, position) = if let Some(index) = hand.iter().position(|c| c == card) {
                (0u8, index)
            } else if let Some(index) = exiled.iter().position(|c| c == card) {
                (1, index)
            } else {
                (2, 0)
            };
            let engine = engine_first(definition);
            let mole = engine && definition.name == "Mole Module";
            keyed.push((
                Reverse((
                    engine,
                    ramp(definition),
                    mole,
                    mana_value(&definition.mana_cost),
                    place != 0,
                )),
                place,
                position,
                *card,
            ));
        }
        keyed.sort();
        let mut order: Vec<CardInstanceId> =
            keyed.into_iter().map(|(_, _, _, card)| card).collect();
        let etali = order
            .iter()
            .position(|card| self.definition(*card).is_ok_and(is_etali));
        let ghalta = order.iter().position(|card| {
            self.definition(*card)
                .is_ok_and(|definition| definition.name == "Ghalta, Stampede Tyrant")
        });
        if let (Some(etali), Some(ghalta)) = (etali, ghalta)
            && etali < ghalta
        {
            let card = order.remove(ghalta);
            order.insert(etali, card);
        }
        Ok(order)
    }
}

/// P56: a sorcery whose effects include a library search for a land put onto the
/// battlefield (Three Visits, Nature's Lore, Farseek, Rampant Growth).
pub(super) fn land_search_sorcery(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Sorcery)
        && definition.abilities.iter().any(|ability| {
            ability.kind == AbilityKind::Spell
                && ability.effects.iter().any(coverage::is_land_search)
        })
}

/// `CIC_PLANNER_CAST=commander-first`: the slice 36-39 order without P56 (A/B only).
pub(super) fn commander_before_ramp() -> bool {
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OLD.get_or_init(|| std::env::var("CIC_PLANNER_CAST").is_ok_and(|v| v == "commander-first"))
}

/// `CIC_PLANNER_CAST=generic`: the slice 2-35 cast order (A/B only).
pub(super) fn generic() -> bool {
    static GENERIC: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *GENERIC.get_or_init(|| std::env::var("CIC_PLANNER_CAST").is_ok_and(|v| v == "generic"))
}
