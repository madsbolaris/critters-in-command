//! Diagnostic census of the tap-tokens decisions (Baylen oracle-gap analysis, Dec 31, 2026).
//! `CIC_BAYLEN_CENSUS=path` on `benchmark-planner` writes one JSON line per own turn: the
//! tap-tokens activations and casts in order, the spare tokens at each decision, at combat and
//! at the end of the turn, and the cards Baylen's draw found. Observation only: no game, result,
//! hash or metric changes, and nothing is recorded when the variable is unset.

use std::sync::{Mutex, OnceLock};

use serde::Serialize;

use super::{CardType, Planner};
use crate::engine::GameState;
use crate::game;
use crate::ir::AbilityKind;

pub(super) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("CIC_BAYLEN_CENSUS").is_some())
}

/// Finished games' lines, `(seed, line)`; written in seed order by `take_lines`.
static LINES: Mutex<Vec<(u64, String)>> = Mutex::new(Vec::new());

/// The census lines collected so far, in seed order (and turn order within a seed).
pub(super) fn take_lines() -> String {
    let mut lines = std::mem::take(&mut *LINES.lock().unwrap_or_else(|error| error.into_inner()));
    lines.sort_by_key(|(seed, _)| *seed);
    lines.into_iter().map(|(_, line)| line + "\n").collect()
}

/// One decision or cast, in the order it happened.
#[derive(Clone, Debug, Serialize)]
pub(super) struct Event {
    /// `draw`, `pump`, `cast`.
    pub kind: &'static str,
    pub post: bool,
    /// Spare tokens for the cost before the action (the policy's `spare_tokens`).
    pub spare: u32,
    /// Untapped own tokens without a mana ability that could attack now (precombat only).
    pub attackers: u32,
    pub hand: u32,
    /// The cast card, or the card the draw found.
    pub card: String,
    /// Mana a cast's payment took from tap-tokens mana abilities.
    pub token_mana: u32,
    /// Pump only: the power that could attack and the living opponents' life, before it.
    pub power: i32,
    pub life: i32,
}

#[derive(Clone, Debug, Default, Serialize)]
pub(super) struct Turn {
    pub seed: u64,
    pub turn: u8,
    pub events: Vec<Event>,
    /// At the first declare-attackers step: spare (non-attacking) tokens and attacking tokens.
    pub combat_spare: Option<u32>,
    pub combat_attackers: Option<u32>,
    /// At the turn's end: untapped own tokens without a mana ability.
    pub end_untapped: u32,
    /// Cards Baylen's draw found this turn: (name, land, left the hand by the turn's end).
    pub drawn: Vec<(String, bool, bool)>,
    pub won: bool,
    /// A permanent with a tap-tokens ability (Baylen) was on the battlefield at combat / at
    /// the turn's end.
    pub source_combat: bool,
    pub source_end: bool,
    #[serde(skip)]
    pub drawn_ids: Vec<crate::game::CardInstanceId>,
}

/// Whether the player controls a permanent with a tap-tokens ability.
pub(super) fn has_source(me: usize, state: &GameState) -> bool {
    state
        .game
        .cards_in(game::Zone::Battlefield)
        .iter()
        .any(|card| {
            state
                .registered_permanents
                .get(card)
                .and_then(|id| state.permanents.get(id))
                .is_some_and(|permanent| permanent.controller == me)
                && state.effective_definition(*card).is_ok_and(|definition| {
                    definition
                        .abilities
                        .iter()
                        .any(|ability| super::tokens::tap_tokens_cost(ability).is_some())
                })
        })
}

/// Untapped own tokens without a mana ability: (cannot attack now, could attack now).
pub(super) fn token_counts(me: usize, state: &GameState) -> (u32, u32) {
    let sources = state.registered_sources();
    let (mut spare, mut attackers) = (0, 0);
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
        if state.effective_definition(*card).is_ok_and(|definition| {
            definition
                .abilities
                .iter()
                .any(|ability| ability.kind == AbilityKind::Mana)
        }) {
            continue;
        }
        let creature = state
            .characteristics_for(&sources, id)
            .is_ok_and(|characteristics| characteristics.card_types.contains(&CardType::Creature));
        if creature && state.can_attack(id).unwrap_or(false) {
            attackers += 1;
        } else {
            spare += 1;
        }
    }
    (spare, attackers)
}

impl Planner {
    fn census_turn(&mut self) -> Option<&mut Turn> {
        let turn = self.turns_played;
        let seed = self.census_seed;
        let census = self.census.as_mut()?;
        if census.last().is_none_or(|last| last.turn != turn) {
            census.push(Turn {
                seed,
                turn,
                ..Turn::default()
            });
        }
        census.last_mut()
    }

    pub(super) fn census_event(&mut self, mut event: Event) {
        if self.census.is_none() {
            return;
        }
        event.post = self.state.game.turn.phase != game::Phase::PrecombatMain;
        event.hand = self.hand().len() as u32;
        if let Some(turn) = self.census_turn() {
            turn.events.push(event);
        }
    }

    /// A cast paid by `plan` (only the tap-tokens mana is read).
    pub(super) fn census_cast(
        &mut self,
        card: crate::game::CardInstanceId,
        groups: &[Vec<super::mana::ManaOption>],
        plan: &[(usize, usize)],
    ) {
        if self.census.is_none() {
            return;
        }
        let token_mana = plan
            .iter()
            .filter(|(group, index)| !groups[*group][*index].selected.is_empty())
            .map(|(group, index)| groups[*group][*index].units.len() as u32)
            .sum();
        let name = self
            .definition(card)
            .map(|definition| definition.name.clone())
            .unwrap_or_default();
        self.census_event(Event {
            kind: "cast",
            post: false,
            spare: 0,
            attackers: 0,
            hand: 0,
            card: name,
            token_mana,
            power: 0,
            life: 0,
        });
    }

    pub(super) fn census_drawn(&mut self, cards: Vec<crate::game::CardInstanceId>) {
        if let Some(turn) = self.census_turn() {
            turn.drawn_ids.extend(cards);
        }
    }

    pub(super) fn census_combat(&mut self) {
        if self.census.is_none() {
            return;
        }
        let (spare, attackers) = token_counts(self.me, &self.state);
        let source = has_source(self.me, &self.state);
        if let Some(turn) = self.census_turn()
            && turn.combat_spare.is_none()
        {
            turn.source_combat = source;
            turn.combat_spare = Some(spare);
            turn.combat_attackers = Some(attackers);
        }
    }

    pub(super) fn census_turn_end(&mut self) {
        if self.census.is_none() {
            return;
        }
        let (spare, attackers) = token_counts(self.me, &self.state);
        let won = self.outcome == super::GoldfishOutcome::OpponentsDefeated;
        let source = has_source(self.me, &self.state);
        let hand = self.hand();
        let mut drawn = Vec::new();
        let ids = self
            .census
            .as_ref()
            .and_then(|census| census.last())
            .filter(|last| last.turn == self.turns_played)
            .map(|last| last.drawn_ids.clone())
            .unwrap_or_default();
        for card in ids {
            let Ok(definition) = self.definition(card) else {
                continue;
            };
            drawn.push((
                definition.name.clone(),
                definition.card_types.contains(&CardType::Land),
                !hand.contains(&card),
            ));
        }
        if let Some(turn) = self.census_turn() {
            turn.end_untapped = spare + attackers;
            turn.drawn = drawn;
            turn.won = won;
            turn.source_end = source;
        }
    }

    /// Store this game's lines (`simulate`).
    pub(super) fn census_finish(&mut self) {
        let Some(census) = self.census.take() else {
            return;
        };
        let mut lines = LINES.lock().unwrap_or_else(|error| error.into_inner());
        for turn in census {
            if let Ok(line) = serde_json::to_string(&turn) {
                lines.push((turn.seed, line));
            }
        }
    }
}
