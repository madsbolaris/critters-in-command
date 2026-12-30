//! Equip on the verified engine (shortcut audit P35, old runtime `activate_equip`, Conqueror's
//! Flail): `equip {N}` (sorcery speed, target own creature, attach the source). Tried once
//! nothing more can be cast in the planner's main phases:
//!
//! - only an Equipment the planner controls that is attached to nothing (moving it gains
//!   nothing: nobody blocks, so every attacker's power counts the same);
//! - the target is an own creature that is a creature by its printed (or token) definition,
//!   never one animated only on the planner's turn (Bello's 4/4s: it would fall off at end of
//!   turn); precombat it must be able to attack now; ties: the lowest card id;
//! - the mana must be payable, precombat without tapping a creature that could attack.

use anyhow::{Result, anyhow};

use super::{CardType, Planner, engine_error, mana, player_id};
use crate::game::{self, CardInstanceId};
use crate::ir::{Ability, AbilityKind, Condition, Cost, Effect};

pub(super) fn is_equip(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.activation_condition == Some(Condition::SorcerySpeed)
        && ability.targets.len() == 1
        && matches!(ability.cost, Cost::Mana(_))
        && ability.effects == [Effect::AttachSourceEquipmentToTarget]
}

impl Planner {
    pub(super) fn activate_equip(&mut self) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            let object = self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller != player_id(self.me) || object.attached_to.is_some() {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            let Some(index) = definition.abilities.iter().position(is_equip) else {
                continue;
            };
            // Skullclamp is equipped only to kill a token (`baylen::activate_clamp`, P50).
            if super::baylen::is_clamp(&definition) {
                continue;
            }
            let Some(target) = self.equip_target(card, precombat)? else {
                continue;
            };
            let Some(need) = mana::Need::from_symbols(
                &super::activations::cost_mana(&definition.abilities[index].cost),
                0,
            ) else {
                continue;
            };
            let mut groups = Vec::new();
            for group in mana::options(self.me, &self.state) {
                let attacker = match group.first() {
                    Some(option) => precombat && self.could_attack(option.source)?,
                    None => false,
                };
                if !attacker {
                    groups.push(group);
                }
            }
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
            let id = self.state.legacy_object_id(card).map_err(engine_error)?;
            let target_id = self.state.legacy_object_id(target).map_err(engine_error)?;
            if self
                .state
                .activate(&definition, index, self.me, id, &[], &[target_id], None)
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

    fn equip_target(
        &self,
        equipment: CardInstanceId,
        precombat: bool,
    ) -> Result<Option<CardInstanceId>> {
        let mut creatures: Vec<CardInstanceId> = Vec::new();
        for card in self.state.game.cards_in(game::Zone::Battlefield) {
            if *card == equipment {
                continue;
            }
            let object = self
                .state
                .game
                .object(*card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller != player_id(self.me) {
                continue;
            }
            let printed = self
                .state
                .definitions
                .get(card)
                .is_some_and(|definition| definition.card_types.contains(&CardType::Creature));
            if !printed {
                continue;
            }
            if precombat && !self.could_attack(*card)? {
                continue;
            }
            creatures.push(*card);
        }
        Ok(creatures.into_iter().min())
    }
}
