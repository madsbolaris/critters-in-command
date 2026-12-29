//! The One Ring's draw on the verified engine (shortcut audit P30, old runtime
//! `forge_ring::activate_ring_draw`): `{T}: put a burden counter on it, then draw a card for
//! each burden counter`. The engine resolves the counter, the draws and the burden upkeep loss;
//! the planner only chooses when to activate:
//!
//! - only in the opponents' turns, after their upkeep (`opponent_window`), whenever the Ring is
//!   untapped there (the old runtime measured a draw on the own turn slower: a precombat draw
//!   taps a Ring a later Bello cast would have animated, and postcombat draws meet the own
//!   cleanup discard first);
//! - only while the projected burden loss over `LIFE_HORIZON` upkeeps (the burden after the
//!   draw, each upkeep) leaves more than `LIFE_FLOOR` life;
//! - only while the library keeps `LIBRARY_RESERVE` cards plus one per own nonland permanent
//!   (a bound on the next turn's combat draws) after the draw: a draw from an empty library
//!   loses the game.

use anyhow::{Result, anyhow};

use super::{CardType, ME, Planner, engine_error, player_id};
use crate::game;
use crate::ir::{Ability, AbilityKind, Cost, Effect};

const LIFE_FLOOR: i32 = 10;
const LIFE_HORIZON: i32 = 3;
const LIBRARY_RESERVE: usize = 5;

/// The exact Ring draw shape: `{T}`, add one counter to the source, draw per counter.
pub(super) fn is_ring_draw(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.cost == Cost::TapSource
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(
            ability.effects.as_slice(),
            [
                Effect::AddCountersToSource { counter: added, amount: 1 },
                Effect::DrawCardsPerSourceCounter { counter },
            ] if added == counter
        )
}

impl Planner {
    /// The planner's actions in an opponent's turn after its upkeep: a Forge exile (P31),
    /// then Ring draws.
    pub(super) fn opponent_window(&mut self) -> Result<()> {
        while self.activate_forge_exile()? {
            if self.over() {
                return Ok(());
            }
        }
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            if self.over() {
                return Ok(());
            }
            let object = self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller != player_id(ME) {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            for (index, ability) in definition.abilities.iter().enumerate() {
                if !is_ring_draw(ability) {
                    continue;
                }
                let Effect::DrawCardsPerSourceCounter { counter } = &ability.effects[1] else {
                    continue;
                };
                let id = self.state.legacy_object_id(card).map_err(engine_error)?;
                if self.state.permanents.get(&id).is_none_or(|p| p.tapped) {
                    continue;
                }
                let burden = self
                    .state
                    .counters_on(card, *counter)
                    .map_err(engine_error)?;
                let after = burden + 1;
                let loss = i32::try_from(after)? * LIFE_HORIZON;
                if self.state.players[ME].life - loss <= LIFE_FLOOR {
                    continue;
                }
                let library = self
                    .state
                    .game
                    .cards_in(game::Zone::Library(player_id(ME)))
                    .len();
                let reserve = LIBRARY_RESERVE + self.nonland_permanents()?;
                if library < after as usize + reserve {
                    continue;
                }
                let mut next = self.state.clone();
                if next
                    .activate(&definition, index, ME, id, &[], &[], None)
                    .is_err()
                {
                    continue;
                }
                let hand_before = self.hand().len();
                self.state = next;
                self.resolve_stack()?;
                self.cards_drawn += self.hand().len().saturating_sub(hand_before);
                *self
                    .policy_activations
                    .entry(definition.name.clone())
                    .or_default() += 1;
                self.check_losses()?;
            }
        }
        Ok(())
    }

    fn nonland_permanents(&self) -> Result<usize> {
        let mut count = 0;
        for card in self.state.game.cards_in(game::Zone::Battlefield) {
            let object = self
                .state
                .game
                .object(*card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller == player_id(ME)
                && !self
                    .state
                    .effective_definition(*card)
                    .map_err(engine_error)?
                    .card_types
                    .contains(&CardType::Land)
            {
                count += 1;
            }
        }
        Ok(count)
    }
}
