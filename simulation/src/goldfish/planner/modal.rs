//! Modal instants and sorceries on the verified engine (shortcut audit P38, new policy:
//! Cabaretti Charm, Pawpatch Formation). A modal spell is castable when it has untargeted
//! modes whose effects all resolve without an answer (`answered_modes`); targeted modes are
//! never chosen (against passive opponents their only legal targets are the planner's own).
//! The mode, chosen as the spell is cast:
//!
//! - a pump mode (only "creatures you control get +N/+N" / "gain <keyword>") only precombat,
//!   when the boost makes this turn's attack lethal (attack power + N per creature that could
//!   attack reaches the opponents' summed life);
//! - otherwise the first other answered mode (tokens, cards);
//! - no mode: the spell is not cast.
//!
//! The engine puts only the chosen mode's effects on the stack; the planner resolves those.

use anyhow::Result;

use super::effects::{self, ChoiceKind};
use super::{AbilityKind, CardDefinition, Effect, Planner, engine_error, game};
use crate::ir::Cost;

/// The answered untargeted modes of a single-ability modal spell, if it is one.
pub(super) fn answered_modes(definition: &CardDefinition) -> Option<Vec<usize>> {
    let spells: Vec<_> = definition
        .abilities
        .iter()
        .filter(|ability| ability.kind == AbilityKind::Spell)
        .collect();
    let [spell] = spells.as_slice() else {
        return None;
    };
    if spell.cost != Cost::None || !spell.targets.is_empty() || spell.activation_condition.is_some()
    {
        return None;
    }
    let [Effect::Modal { modes }] = spell.effects.as_slice() else {
        return None;
    };
    let answered: Vec<usize> = modes
        .iter()
        .enumerate()
        .filter(|(_, mode)| {
            mode.targets.is_empty()
                && !mode.effects.is_empty()
                && mode
                    .effects
                    .iter()
                    .all(|effect| effects::resolution_choice(effect) == ChoiceKind::None)
        })
        .map(|(index, _)| index)
        .collect();
    (!answered.is_empty()).then_some(answered)
}

/// The +N power of a pump-only mode, if the mode is one.
fn pump_power(effects: &[Effect]) -> Option<i32> {
    let mut power = None;
    for effect in effects {
        match effect {
            Effect::BoostControlledCreaturesUntilEndOfTurn { power: boost, .. } => {
                power = Some(*boost);
            }
            Effect::GainKeywordControlledCreaturesUntilEndOfTurn { .. } => {}
            _ => return None,
        }
    }
    power.or(Some(0))
}

impl Planner {
    /// The mode the planner casts `definition` with now (see the module docs), if any.
    pub(super) fn modal_mode(&self, definition: &CardDefinition) -> Result<Option<usize>> {
        let Some(answered) = answered_modes(definition) else {
            return Ok(None);
        };
        let modes = match definition
            .abilities
            .iter()
            .find(|ability| ability.kind == AbilityKind::Spell)
            .map(|ability| ability.effects.as_slice())
        {
            Some([Effect::Modal { modes }]) => modes,
            _ => return Ok(None),
        };
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        let mut fallback = None;
        for index in answered {
            match pump_power(&modes[index].effects) {
                Some(boost) => {
                    if precombat && self.pump_is_lethal(boost)? {
                        return Ok(Some(index));
                    }
                }
                None => {
                    if fallback.is_none() {
                        fallback = Some(index);
                    }
                }
            }
        }
        Ok(fallback)
    }

    fn pump_is_lethal(&self, boost: i32) -> Result<bool> {
        let living = self.living_opponents()?;
        if living.is_empty() {
            return Ok(false);
        }
        let life: i32 = living
            .iter()
            .map(|opponent| self.state.players[*opponent].life.max(0))
            .sum();
        let sources = self.state.registered_sources();
        let (mut count, mut power) = (0i32, 0i32);
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield)
                || self
                    .state
                    .permanents
                    .get(id)
                    .is_none_or(|permanent| permanent.controller != self.me)
                || !self.state.can_attack(*id).map_err(engine_error)?
            {
                continue;
            }
            count += 1;
            power += self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?
                .power
                .max(0);
        }
        Ok(count > 0 && power + boost * count >= life)
    }
}
