//! Haste-for-lethal activations on the verified engine (shortcut audit P33, old runtime
//! `activate_hanweir_haste_for_lethal`): Hanweir Battlements' `{R}, {T}: target creature gains
//! haste until end of turn`. Precombat only, and only when it makes this turn's attack lethal:
//! the own creature that can't attack now with the most power (ties: card id) is the target,
//! and the activation is kept only if, after paying and resolving on the engine, the summed
//! power of the creatures that could attack reaches the opponents' summed life. Otherwise the
//! state is rolled back.

use anyhow::{Result, anyhow};

use super::{Planner, engine_error, mana, player_id};
use crate::game;
use crate::ir::{Ability, AbilityKind, Effect, Keyword};

/// `<mana>, {T}: target creature gains haste until end of turn`, one creature target.
pub(super) fn is_haste_grant(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.activation_condition.is_none()
        && ability.targets.len() == 1
        && matches!(
            ability.effects.as_slice(),
            [Effect::GainAbilityTarget {
                keyword: Keyword::Haste,
                ..
            }]
        )
}

impl Planner {
    pub(super) fn activate_haste_for_lethal(&mut self) -> Result<bool> {
        if self.state.game.turn.phase != game::Phase::PrecombatMain {
            return Ok(false);
        }
        let living = self.living_opponents()?;
        if living.is_empty() {
            return Ok(false);
        }
        let life: i32 = living
            .iter()
            .map(|opponent| self.state.players[*opponent].life.max(0))
            .sum();
        if self.attack_power()? >= life {
            return Ok(false);
        }
        // The best creature that can't attack now.
        let sources = self.state.registered_sources();
        let mut best: Option<(i32, game::CardInstanceId)> = None;
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let Some(permanent) = self.state.permanents.get(id) else {
                continue;
            };
            if permanent.controller != self.me
                || permanent.tapped
                || self.state.can_attack(*id).map_err(engine_error)?
            {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            if !characteristics
                .card_types
                .contains(&crate::ir::CardType::Creature)
                || characteristics.power <= 0
            {
                continue;
            }
            if best.is_none_or(|(power, other)| {
                characteristics.power > power || (characteristics.power == power && *card < other)
            }) {
                best = Some((characteristics.power, *card));
            }
        }
        drop(sources);
        let Some((_, target)) = best else {
            return Ok(false);
        };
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
            let Some(index) = definition.abilities.iter().position(is_haste_grant) else {
                continue;
            };
            let Some(need) = mana::Need::from_symbols(
                &super::activations::cost_mana(&definition.abilities[index].cost),
                0,
            ) else {
                continue;
            };
            let groups: Vec<Vec<mana::ManaOption>> = mana::options(self.me, &self.state)
                .into_iter()
                .filter(|group| {
                    group
                        .first()
                        .is_none_or(|option| option.source != card && option.source != target)
                })
                .collect();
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
            if self.over() {
                return Ok(true);
            }
            if self.attack_power()? < life {
                self.state = saved;
                self.metrics = saved_metrics;
                continue;
            }
            *self
                .policy_activations
                .entry(definition.name.clone())
                .or_default() += 1;
            return Ok(true);
        }
        Ok(false)
    }

    /// The summed power of the own creatures that could attack now.
    pub(super) fn attack_power(&self) -> Result<i32> {
        let sources = self.state.registered_sources();
        let mut total = 0;
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            if self
                .state
                .permanents
                .get(id)
                .is_none_or(|permanent| permanent.controller != self.me)
                || !self.state.can_attack(*id).map_err(engine_error)?
            {
                continue;
            }
            total += self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?
                .power
                .max(0);
        }
        Ok(total)
    }
}
