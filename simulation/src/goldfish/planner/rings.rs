//! Rings of Brighthearth on the verified engine (shortcut audit P37, old runtime
//! `brighthearth_rings`): "whenever you activate an ability that isn't a mana ability, you may
//! pay {2}; if you do, copy that ability". The engine puts the trigger on the stack with the
//! activated ability it refers to and copies it when paid. The planner pays only for the
//! old runtime's two ability kinds: a library search (fetch lands, tutors) and Aggravated
//! Assault's extra combat; never for anything else (Constructs, Ring draws, ...). The {2} is
//! planned like any activation cost (precombat without tapping a creature that could attack);
//! unpayable: declined.

use anyhow::{Result, anyhow};

use super::{Effect, Planner, mana};
use crate::engine::{StackObject, StackReference};
use crate::ir::Cost;

fn worth_copying(object: &StackObject) -> bool {
    object.effects.iter().any(|effect| {
        super::is_land_search(effect)
            || matches!(
                effect,
                Effect::SearchLibraryPut { .. }
                    | Effect::SearchLibraryPutInHand { .. }
                    | Effect::AdditionalCombatAndMainPhase
            )
    })
}

impl Planner {
    pub(super) fn resolve_rings(&mut self, label: &str) -> Result<()> {
        let top = self
            .state
            .stack
            .last()
            .cloned()
            .ok_or_else(|| anyhow!("{label}: empty stack"))?;
        let [
            Effect::DoIfCostPaid {
                cost: Cost::Mana(cost),
                ..
            },
        ] = top.effects.as_slice()
        else {
            return Err(anyhow!("{label}: not a Rings of Brighthearth trigger"));
        };
        let referenced = match top.reference.as_deref() {
            Some(StackReference::Activated(object)) => Some(object.clone()),
            _ => None,
        };
        let pay = match referenced {
            Some(object) if worth_copying(&object) => self.plan_rings_mana(cost)?,
            _ => false,
        };
        let saved = self.state.clone();
        if self.state.resolve_top_with_cost_choice(pay).is_err() {
            self.state = saved;
            return Err(anyhow!("{label}: engine refused the Rings answer"));
        }
        if pay {
            *self
                .policy_activations
                .entry("Rings of Brighthearth copy".into())
                .or_default() += 1;
        }
        Ok(())
    }

    /// Produce the {2} into the pool (mana stays within the step); false if unpayable.
    fn plan_rings_mana(&mut self, cost: &[crate::ir::ManaSymbol]) -> Result<bool> {
        let Some(need) = mana::Need::from_symbols(cost, 0) else {
            return Ok(false);
        };
        let precombat = self.state.game.turn.phase == crate::game::Phase::PrecombatMain;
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
            return Ok(false);
        };
        // Activate the mana abilities without resolving the stack (the Rings trigger is on
        // top). A mana activation that puts a trigger on the stack is rolled back and the
        // copy declined (slower, tiny).
        let saved = self.state.clone();
        let depth = self.state.stack.len();
        for (group, index) in &plan {
            let option = &groups[*group][*index];
            let definition = self
                .state
                .effective_definition(option.source)
                .map_err(super::engine_error)?;
            let id = self
                .state
                .legacy_object_id(option.source)
                .map_err(super::engine_error)?;
            if self
                .state
                .activate(
                    &definition,
                    option.ability,
                    self.me,
                    id,
                    &option.selected,
                    &[],
                    option.choice,
                )
                .is_err()
                || self.state.stack.len() != depth
            {
                self.state = saved;
                return Ok(false);
            }
        }
        Ok(true)
    }
}
