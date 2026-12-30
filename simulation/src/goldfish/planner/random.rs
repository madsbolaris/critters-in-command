//! Random-discard tutors on the verified engine (shortcut audit P19): Gamble and Reckless
//! Handling, ported from the old runtime's `random_spells::cast_random_tutor`.
//!
//! The tutor is tried once `cast_next` can cast nothing more, so the cards the turn deploys
//! anyway are out of the hand before the random discard. The planner pays and casts it on the
//! engine, then picks the card: among the library cards matching the search filter that are
//! worth something in hand, the greatest expected hand-value gain over not casting (exact
//! enumeration over the actual hand, `tutor_gain_scaled`), only cards castable with the mana
//! still available; ties go to the lowest card id. With no pick of positive gain the cast is
//! rolled back, unless Reckless Handling's certain artifact discard (empty hand) defeats an
//! opponent. The engine resolves the search and the discard
//! (`GameState::resolve_top_with_random_discard`); the planner gives the random discard as a
//! keyed pick on `RngStream::RandomDiscard`, the same stream as the old runtime, so a game
//! stays a pure function of the seed.

use anyhow::Result;

use super::{CardType, Planner, coverage, engine_error, mana, mana_value, player_id};
use crate::engine;
use crate::game::{self, CardInstanceId, LibrarySearchChoice, RngStream};
use crate::ir::{CardDefinition, Effect, SearchLibraryFilter};

/// Value of a playable land in hand, in mana-value units (old runtime `LAND_VALUE`).
const LAND_VALUE: u32 = 2;
/// Lands in hand that still have value: the next two land drops (old `LANDS_WANTED`).
const LANDS_WANTED: usize = 2;

/// The search filter and the damage (Reckless Handling) of a random-discard tutor's spell.
pub(super) fn shape(definition: &CardDefinition) -> Option<(&SearchLibraryFilter, Option<u16>)> {
    let spell = definition
        .abilities
        .iter()
        .find(|ability| ability.kind == crate::ir::AbilityKind::Spell)?;
    match spell.effects.as_slice() {
        [
            Effect::SearchLibraryPutInHand { filter, .. },
            Effect::DiscardAtRandomIfArtifactDamageEachOpponent { amount },
        ] => Some((filter, Some(*amount))),
        [
            Effect::SearchLibraryPutInHand { filter, .. },
            Effect::DiscardAtRandom,
        ] => Some((filter, None)),
        _ => None,
    }
}

/// Gamble or Reckless Handling: a castable spell whose resolution is a tutor then a random
/// discard.
pub(super) fn is_random_tutor(definition: &CardDefinition) -> bool {
    coverage::castable_spell(definition) && shape(definition).is_some()
}

/// The search choice and random discard the planner gives a resolving random tutor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RandomTutorPick {
    pub(super) card: CardInstanceId,
}

impl Planner {
    /// The value of a set of hand cards (old runtime `hand_value`): cards the planner casts
    /// are worth their mana value, other nonland cards nothing, and the first `LANDS_WANTED`
    /// lands `LAND_VALUE` each.
    fn hand_value(&self, cards: &[CardInstanceId]) -> Result<u32> {
        let mut total = 0u32;
        let mut lands = 0usize;
        for card in cards {
            let definition = self.definition(*card)?;
            if definition.card_types.contains(&CardType::Land) {
                lands += 1;
            } else if coverage::castable_permanent(definition)
                || coverage::castable_spell(definition)
            {
                total += mana_value(&definition.mana_cost);
            }
        }
        Ok(total + LAND_VALUE * u32::try_from(lands.min(LANDS_WANTED))?)
    }

    /// Expected hand-value gain of tutoring `target` into `hand` and then discarding a card
    /// of the result uniformly at random, times the number of outcomes (old runtime
    /// `tutor_gain_scaled`). Positive iff casting beats not casting.
    fn tutor_gain_scaled(&self, hand: &[CardInstanceId], target: CardInstanceId) -> Result<i64> {
        let mut after = hand.to_vec();
        after.push(target);
        let before = i64::from(self.hand_value(hand)?);
        let outcomes = i64::try_from(after.len())?;
        let mut total = 0i64;
        for index in 0..after.len() {
            let mut kept = after.clone();
            kept.remove(index);
            total += i64::from(self.hand_value(&kept)?);
        }
        Ok(total - outcomes * before)
    }

    /// Whether a library card could be cast now with the mana still available (its mana
    /// cost; cost reductions apply only to cards in hand, so none is assumed).
    fn castable_now(&self, card: CardInstanceId) -> Result<bool> {
        let definition = self.definition(card)?;
        if !super::activations::castable(definition) {
            return Ok(false);
        }
        let Some(need) = mana::Need::from_symbols(&definition.mana_cost, 0) else {
            return Ok(false);
        };
        let groups = mana::options(self.me, &self.state);
        let pool = mana::pool_units(self.me, &self.state);
        Ok(mana::solve(&groups, &pool, &need, Some(definition)).is_some())
    }

    /// The tutor's pick, with the tutor paid and on the stack (old runtime
    /// `choose_random_tutor_target`). The library is searched, so reading it is legal; it is
    /// visited in card-id order, so the hidden order never matters.
    fn random_tutor_pick(
        &self,
        filter: &SearchLibraryFilter,
        damage: Option<u16>,
    ) -> Result<Option<RandomTutorPick>> {
        let hand = self.hand();
        let mut library = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .to_vec();
        library.sort_unstable();
        let mut best: Option<(i64, CardInstanceId)> = None;
        let mut seen = std::collections::BTreeSet::new();
        for card in &library {
            let definition = self.definition(*card)?;
            if !filter.matches(definition) || !seen.insert(definition.name.clone()) {
                continue;
            }
            if !definition.card_types.contains(&CardType::Land)
                && !coverage::castable_permanent(definition)
                && !coverage::castable_spell(definition)
            {
                continue;
            }
            let gain = self.tutor_gain_scaled(&hand, *card)?;
            if gain <= 0 || !self.castable_now(*card)? {
                continue;
            }
            if best.is_none_or(|(best_gain, _)| gain > best_gain) {
                best = Some((gain, *card));
            }
        }
        if let Some((_, card)) = best {
            return Ok(Some(RandomTutorPick { card }));
        }
        // Reckless Handling with an empty hand discards the tutored card for certain: cast it
        // if an artifact's damage defeats an opponent (old runtime `burn_kills`).
        let Some(amount) = damage else {
            return Ok(None);
        };
        if !hand.is_empty()
            || !self
                .living_opponents()?
                .iter()
                .any(|opponent| self.state.players[*opponent].life <= i32::from(amount))
        {
            return Ok(None);
        }
        Ok(library
            .iter()
            .copied()
            .find(|card| {
                self.state
                    .definitions
                    .get(card)
                    .is_some_and(|definition| filter.matches(definition))
            })
            .map(|card| RandomTutorPick { card }))
    }

    /// Cast a Gamble or Reckless Handling whose pick has a positive expected gain (P19).
    /// Before combat the mana may not come from a creature that could still attack.
    pub(super) fn cast_random_tutor(&mut self) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        let mut groups = mana::options(self.me, &self.state);
        if precombat {
            let mut kept = Vec::new();
            for group in groups {
                let attacker = match group.first() {
                    Some(option) => self.could_attack(option.source)?,
                    None => false,
                };
                if !attacker {
                    kept.push(group);
                }
            }
            groups = kept;
        }
        let pool = mana::pool_units(self.me, &self.state);
        for card in self.hand() {
            let definition = self.definition(card)?.clone();
            if !is_random_tutor(&definition) {
                continue;
            }
            let Some((filter, damage)) = shape(&definition) else {
                continue;
            };
            let Some(need) = super::cast_need(self.me, &self.state, card)? else {
                continue;
            };
            let Some(plan) = mana::solve(&groups, &pool, &need, Some(&definition)) else {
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
            if self
                .state
                .cast_spell_paying_mana(
                    card,
                    self.me,
                    engine::ModeChoice {
                        mode: 0,
                        targets: Vec::new(),
                    },
                    None,
                    &[],
                )
                .is_err()
            {
                self.state = saved;
                self.metrics = saved_metrics;
                continue;
            }
            let Some(pick) = self.random_tutor_pick(filter, damage)? else {
                self.state = saved;
                self.metrics = saved_metrics;
                continue;
            };
            if let Some(turn) = self.metrics.current() {
                turn.mana_produced += produced;
                turn.mana_spent_on_spells += need.total();
                turn.spells_cast += 1;
            }
            self.metrics.random_tutor_casts += 1;
            self.random_tutor = Some(pick);
            let resolved = self.resolve_stack();
            self.random_tutor = None;
            resolved?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Resolve the random tutor on top of the stack with the planner's pick and a keyed
    /// random discard from the hand the search leaves (`RngStream::RandomDiscard`).
    pub(super) fn resolve_random_tutor(&mut self, label: &str) -> Result<()> {
        let Some(pick) = self.random_tutor else {
            anyhow::bail!("{label}: random discard without a planner pick (fail closed)");
        };
        let mut hand = self.hand();
        hand.push(pick.card);
        let discard = self
            .state
            .game
            .rng
            .choose_keyed(RngStream::RandomDiscard, &hand);
        if discard == Some(pick.card) {
            self.metrics.random_tutor_target_discarded += 1;
        }
        let artifact = discard
            .and_then(|card| self.state.definitions.get(&card))
            .is_some_and(|definition| definition.card_types.contains(&CardType::Artifact));
        let spell = self.state.stack.last().and_then(|object| object.spell_card);
        let damages = match spell {
            Some(card) => shape(self.definition(card)?).is_some_and(|(_, damage)| damage.is_some()),
            None => anyhow::bail!("{label}: random discard on a non-spell (fail closed)"),
        };
        self.state
            .resolve_top_with_random_discard(LibrarySearchChoice::Select(vec![pick.card]), discard)
            .map_err(engine_error)?;
        if artifact && damages {
            self.metrics.reckless_damage_triggers += 1;
        }
        Ok(())
    }
}
