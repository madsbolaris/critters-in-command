//! Aggravated Assault and additional combat phases on the verified engine (shortcut audit
//! P32, old runtime `activate_aggravated_assault`): "{3}{R}{R}: Untap all creatures you
//! control. After this main phase, there is an additional combat phase followed by an
//! additional main phase. Activate only as a sorcery."
//!
//! Policy (the old runtime's): at most once per main phase, only in a postcombat main phase
//! (regular or additional) of the planner's turn, before that phase's casts (so creatures cast
//! afterwards with haste attack too), and only if after the resolution some creature could
//! attack with positive power (checked on an engine clone: pay, activate, resolve, look). The
//! engine untaps and records the additional combat-and-main pair; `Planner::own_turn` plays
//! each pending pair (combat, then a postcombat main phase).

use anyhow::{Result, anyhow};

use super::{Planner, engine_error, mana, player_id};
use crate::game;
use crate::ir::Ability;

pub(super) fn is_assault(ability: &Ability) -> bool {
    crate::ir::is_aggravated_assault_ability(ability)
}

impl Planner {
    pub(super) fn activate_assault(&mut self) -> Result<bool> {
        if self.assault_used_this_phase
            || self.state.game.turn.phase != game::Phase::PostcombatMain
            || self.living_opponents()?.is_empty()
        {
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
            let Some(index) = definition.abilities.iter().position(is_assault) else {
                continue;
            };
            let crate::ir::Cost::Mana(cost) = &definition.abilities[index].cost else {
                continue;
            };
            let Some(need) = mana::Need::from_symbols(cost, 0) else {
                continue;
            };
            let groups = mana::options(self.me, &self.state);
            let pool = mana::pool_units(self.me, &self.state);
            let Some(plan) = mana::solve(&groups, &pool, &need, None) else {
                continue;
            };
            let saved = self.state.clone();
            let saved_metrics = self.metrics.clone();
            let saved_drawn = self.cards_drawn;
            let Some(_) = self.pay_plan(&groups, &plan)? else {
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
                .activate(&definition, index, self.me, id, &[], &[], None)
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
            if !self.any_attacker()? {
                self.state = saved;
                self.metrics = saved_metrics;
                self.cards_drawn = saved_drawn;
                continue;
            }
            self.assault_used_this_phase = true;
            *self
                .policy_activations
                .entry(definition.name.clone())
                .or_default() += 1;
            return Ok(true);
        }
        Ok(false)
    }

    /// Whether some own creature could attack now with positive power.
    fn any_attacker(&self) -> Result<bool> {
        let sources = self.state.registered_sources();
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
            if self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?
                .power
                > 0
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
