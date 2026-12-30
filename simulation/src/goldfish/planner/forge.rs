//! Mystic Forge on the verified engine (shortcut audit P31, old runtime `forge_ring`):
//!
//! - **Look at the top card any time**: while the planner controls a Forge (by its effective
//!   definition), it may read its library's top card (`forge_top`); nothing else reads it.
//! - **Cast artifact and colorless spells from the top**: the top card joins the cast
//!   candidates when it is a permanent the planner casts and passes
//!   `ir::is_mystic_forge_castable`; the engine checks the permission
//!   (`may_cast_from_library_top`) and the cast is paid like any other. On cast-priority ties
//!   the top card goes first (old runtime #15). An instant or sorcery on top is not cast (the
//!   engine fails closed on it: slower, tiny).
//! - **`{T}, Pay 1 life: exile the top card`** (`activate_forge_exile`): only when the top
//!   card is dead (a card the planner never plays, or a land while the hand already holds
//!   `DEAD_LAND_HAND_LANDS` lands), the Forge could not attack now, and more than `LIFE_FLOOR`
//!   life stays. Tried first in each own main-phase step and in the opponents' turns.

use anyhow::{Result, anyhow};

use super::{CardType, Planner, coverage, engine_error, player_id};
use crate::engine::GameState;
use crate::game::{self, CardInstanceId};
use crate::ir::{Ability, AbilityKind, CardDefinition, Cost, Effect};

const LIFE_FLOOR: i32 = 10;
const DEAD_LAND_HAND_LANDS: usize = 2;

/// The exact Forge exile shape: `{T}, pay 1 life: exile the top card of your library`.
pub(super) fn is_forge_exile(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && ability.cost == Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)])
        && ability.effects == [Effect::ExileTopCardsOfLibrary { count: 1 }]
}

/// Whether the planner ever plays this card (a land, or a card one of its cast policies
/// casts); everything else is dead for the Forge exile.
pub(super) fn planner_plays(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Land)
        || coverage::castable_permanent(definition)
        || coverage::castable_spell(definition)
        || coverage::is_aura_ramp(definition)
        || super::xtokens::is_x_token_card(definition)
}

fn grants_top_look(definition: &CardDefinition) -> bool {
    definition.abilities.iter().any(|ability| {
        ability.kind == AbilityKind::Static
            && ability.effects == [Effect::LookAtTopCardOfLibraryAnyTime]
    })
}

impl Planner {
    /// The top card of the planner's library, if a Forge it controls lets it look at it.
    pub(super) fn forge_top(&self, state: &GameState) -> Result<Option<CardInstanceId>> {
        let mut looks = false;
        for card in state.game.cards_in(game::Zone::Battlefield) {
            let object = state
                .game
                .object(*card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller == player_id(self.me)
                && !object.abilities_removed
                && grants_top_look(&state.effective_definition(*card).map_err(engine_error)?)
            {
                looks = true;
                break;
            }
        }
        if !looks {
            return Ok(None);
        }
        Ok(state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .last()
            .copied())
    }

    /// The top card as a cast candidate (see the module docs).
    pub(super) fn forge_candidate(&self, state: &GameState) -> Result<Option<CardInstanceId>> {
        let Some(top) = self.forge_top(state)? else {
            return Ok(None);
        };
        let definition = state
            .definitions
            .get(&top)
            .ok_or_else(|| anyhow!("library card without definition"))?;
        Ok((crate::ir::is_mystic_forge_castable(definition)
            && coverage::castable_permanent(definition))
        .then_some(top))
    }

    /// The Forge's exile of a dead top card (see the module docs).
    pub(super) fn activate_forge_exile(&mut self) -> Result<bool> {
        let Some(top) = self.forge_top(&self.state)? else {
            return Ok(false);
        };
        let top_definition = self.definition(top)?;
        let dead = if top_definition.card_types.contains(&CardType::Land) {
            let mut lands = 0;
            for card in self.hand() {
                if self.definition(card)?.card_types.contains(&CardType::Land) {
                    lands += 1;
                }
            }
            lands >= DEAD_LAND_HAND_LANDS
        } else {
            !planner_plays(top_definition)
        };
        if !dead || self.state.players[self.me].life - 1 <= LIFE_FLOOR {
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
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            let Some(index) = definition.abilities.iter().position(is_forge_exile) else {
                continue;
            };
            let id = self.state.legacy_object_id(card).map_err(engine_error)?;
            if self.state.permanents.get(&id).is_none_or(|p| p.tapped)
                || (self.state.active_player == self.me && self.could_attack(card)?)
            {
                continue;
            }
            let mut next = self.state.clone();
            if next
                .activate(&definition, index, self.me, id, &[], &[], None)
                .is_err()
            {
                continue;
            }
            self.state = next;
            self.resolve_stack()?;
            *self
                .policy_activations
                .entry(definition.name.clone())
                .or_default() += 1;
            self.check_losses()?;
            return Ok(true);
        }
        Ok(false)
    }
}
