//! Baylen's last six card families on the verified engine (slice 34; new policies, the old
//! runtime never ran this deck). The engine plays every rule; this module only chooses:
//!
//! - **Trigger targets** (P48: Harvestrite Host's "+1/+0 to target creature you control",
//!   Caretaker's Talent's level 2 "create a token copy of target token you control"): the
//!   planner keeps the engine's standing ranking (`GameState::trigger_target_ranking`) of its
//!   own permanents up to date before every resolution and action: creatures that can still
//!   attack this turn first, then by power (highest first), then object id. A permanent that
//!   entered since the ranking was made is ranked after it, by object id.
//! - **Warren Warleader's attack mode** (P49): "create a 1/1 Rabbit tapped and attacking" or
//!   "attacking creatures you control get +1/+1". The pump is chosen when it adds more damage
//!   this combat than the token (`WARLEADER_PUMP_MINIMUM` attackers or more), otherwise the
//!   token.
//! - **Skullclamp** (P50): equipped only to kill a creature token of toughness 1 (it dies on
//!   the state-based check and Skullclamp's trigger draws two), never as a pump; precombat only
//!   a token that can't attack this turn. Repeated while its `{1}` is payable.
//! - **Class levels** (P51, Caretaker's Talent): each level-up is activated as soon as its
//!   mana is payable once nothing more is cast (precombat without an attacker's mana).
//! - **Halo Fountain** (P52): in the postcombat main phase, the best affordable ability, win
//!   (15 untaps) over draw (2) over token (1); the untapped creatures are the tapped own
//!   creatures with a mana ability first, then lowest card id.
//! - **For the Common Good** (P53): cast like the X token makers (`xtokens`), largest payable
//!   X (at least 1), copying the planner's highest-power creature token (ties: lowest id).

use anyhow::{Result, anyhow};

use super::{CardType, Planner, engine_error, mana};
use crate::engine::{self, ObjectId};
use crate::game::{self, CardInstanceId};
use crate::ir::{Ability, AbilityKind, CardDefinition, Condition, Cost, Effect, TriggerEvent};

/// Warren Warleader's pump is chosen with at least this many attackers (P49): it adds one
/// damage per attacker, the token adds one (and stays).
pub(super) const WARLEADER_PUMP_MINIMUM: usize = 3;

/// For the Common Good: `{X}{X}{G}` sorcery, target token you control, X token copies.
pub(super) fn is_common_good(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Sorcery)
        && definition.abilities.iter().any(|ability| {
            ability.kind == AbilityKind::Spell
                && ability
                    .effects
                    .contains(&Effect::CreateXTokenCopiesOfTarget)
        })
}

/// A Class level-up: `{mana}: gain level N`, sorcery speed at the level below.
pub(super) fn is_level_up(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && matches!(ability.cost, Cost::Mana(_))
        && ability.targets.is_empty()
        && matches!(ability.effects.as_slice(), [Effect::GainClassLevel { .. }])
        && matches!(&ability.activation_condition, Some(Condition::And(parts))
            if parts.contains(&Condition::SorcerySpeed)
                && parts.iter().any(|part| matches!(part, Condition::ClassLevelIs(_))))
}

/// Halo Fountain's shape: `{mana}, {T}, untap N tapped creatures you control: <effects>`,
/// no targets, effects that need no answer.
pub(super) fn untap_count(ability: &Ability) -> Option<usize> {
    if ability.kind != AbilityKind::Activated
        || !ability.targets.is_empty()
        || ability.activation_condition.is_some()
    {
        return None;
    }
    let Cost::Composite(costs) = &ability.cost else {
        return None;
    };
    let mut count = None;
    let mut tap = false;
    for cost in costs {
        match cost {
            Cost::Mana(_) => {}
            Cost::TapSource => tap = true,
            Cost::UntapTappedCreatures { count: n } => count = Some(*n),
            _ => return None,
        }
    }
    let answered = ability.effects.iter().all(|effect| {
        super::effects::resolution_choice(effect) == super::effects::ChoiceKind::None
    });
    (tap && answered).then_some(count?)
}

/// A targeted trigger whose target the standing ranking answers (P48): one own-permanent
/// target, effects that need no other answer. The engine itself admits only Harvestrite
/// Host's and Caretaker's Talent's (and Aura Shards', never cast: P44).
pub(super) fn ranked_trigger(ability: &Ability) -> bool {
    crate::ir::is_harvestrite_host_trigger(ability)
        || (ability.effects == [Effect::CreateTokenCopyOfTarget]
            && ability.targets == [crate::ir::token_you_control_target()])
}

/// A modal trigger on "whenever you attack" whose modes need no target and no answer
/// (Warren Warleader); the planner queues the mode at the declaration (P49).
pub(super) fn attack_modal_trigger(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Triggered
        && ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.event == TriggerEvent::YouAttack)
        && matches!(ability.effects.as_slice(), [Effect::Modal { modes }]
            if modes.len() == 2 && modes.iter().all(|mode| mode.targets.is_empty()
                && mode.effects.iter().all(|effect|
                    super::effects::resolution_choice(effect)
                        == super::effects::ChoiceKind::None)))
}

/// Skullclamp's shape: a static "+1/-1 to the equipped creature" and an equipped-creature-dies
/// trigger.
pub(super) fn is_clamp(definition: &CardDefinition) -> bool {
    definition.abilities.iter().any(|ability| {
        ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.event == TriggerEvent::EquippedCreatureDies)
    })
}

impl Planner {
    /// Own permanents, ranked for targeted triggers (P48).
    pub(super) fn refresh_trigger_ranking(&mut self) -> Result<()> {
        let sources = self.state.registered_sources();
        let mut ranked: Vec<(bool, i32, ObjectId)> = Vec::new();
        for (card, id) in &self.state.registered_permanents {
            let Some(permanent) = self.state.permanents.get(id) else {
                continue;
            };
            if permanent.controller != self.me
                || self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield)
            {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            let attacker = !permanent.tapped && self.state.can_attack(*id).unwrap_or(false);
            ranked.push((!attacker, -characteristics.power, *id));
        }
        drop(sources);
        ranked.sort_unstable();
        self.state.trigger_target_ranking = Some(ranked.into_iter().map(|(_, _, id)| id).collect());
        Ok(())
    }

    /// Warren Warleader's modes for this attack (P49): one per own "whenever you attack"
    /// modal trigger, the same mode for each.
    pub(super) fn queue_attack_modes(&mut self, attackers: usize) -> Result<usize> {
        let mut triggers = 0;
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            let Some(id) = self.state.registered_permanents.get(&card).copied() else {
                continue;
            };
            if self
                .state
                .permanents
                .get(&id)
                .is_none_or(|permanent| permanent.controller != self.me)
            {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            triggers += definition
                .abilities
                .iter()
                .filter(|ability| attack_modal_trigger(ability))
                .count();
        }
        let mode = usize::from(attackers >= WARLEADER_PUMP_MINIMUM);
        self.state.mode_choices = (0..triggers)
            .map(|_| engine::ModeChoice {
                mode,
                targets: Vec::new(),
            })
            .collect();
        if triggers > 0 {
            self.warleader_modes[mode] += triggers as u32;
        }
        Ok(triggers)
    }

    /// Mana groups usable now: precombat, none from a creature that could still attack.
    fn idle_groups(&self) -> Result<Vec<Vec<mana::ManaOption>>> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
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
        Ok(groups)
    }

    /// Pay `cost`'s mana from idle groups and run `act`; rolls back if either is refused.
    fn pay_and(
        &mut self,
        cost: &Cost,
        act: &mut dyn FnMut(&mut Planner) -> Result<bool>,
    ) -> Result<bool> {
        let Some(need) = mana::Need::from_symbols(&super::activations::cost_mana(cost), 0) else {
            return Ok(false);
        };
        let groups = self.idle_groups()?;
        let pool = mana::pool_units(self.me, &self.state);
        let Some(plan) = mana::solve(&groups, &pool, &need, None) else {
            return Ok(false);
        };
        let saved = self.state.clone();
        let saved_metrics = self.metrics.clone();
        let Some(produced) = self.pay_plan(&groups, &plan)? else {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        };
        if self.over() {
            return Ok(true);
        }
        if !act(self)? {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        }
        if let Some(turn) = self.metrics.current() {
            turn.mana_produced += produced;
        }
        Ok(true)
    }

    /// Skullclamp's kill (P50).
    pub(super) fn activate_clamp(&mut self) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            let object = self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller != super::player_id(self.me) {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            if !is_clamp(&definition) {
                continue;
            }
            let Some(index) = definition.abilities.iter().position(super::equip::is_equip) else {
                continue;
            };
            let Some(target) = self.clamp_target(precombat)? else {
                continue;
            };
            let source = self.state.legacy_object_id(card).map_err(engine_error)?;
            let cost = definition.abilities[index].cost.clone();
            let done = self.pay_and(&cost, &mut |planner| {
                if planner
                    .state
                    .activate(&definition, index, planner.me, source, &[], &[target], None)
                    .is_err()
                {
                    return Ok(false);
                }
                planner.resolve_stack()?;
                Ok(true)
            })?;
            if done {
                self.clamp_kills += 1;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// An own creature token of toughness 1 (it dies with Skullclamp's -1); precombat one that
    /// can't attack this turn. Lowest object id.
    fn clamp_target(&self, precombat: bool) -> Result<Option<ObjectId>> {
        let sources = self.state.registered_sources();
        let mut found = None;
        for (card, id) in &self.state.registered_permanents {
            if !self.state.game.is_token(*card)
                || self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield)
            {
                continue;
            }
            let Some(permanent) = self.state.permanents.get(id) else {
                continue;
            };
            if permanent.controller != self.me {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            if !characteristics.card_types.contains(&CardType::Creature)
                || characteristics.toughness != 1
                || characteristics.indestructible
            {
                continue;
            }
            if precombat && self.could_attack(*card)? {
                continue;
            }
            if found.is_none_or(|best| *id < best) {
                found = Some(*id);
            }
        }
        Ok(found)
    }

    /// Class level-ups (P51).
    pub(super) fn activate_level_up(&mut self) -> Result<bool> {
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            let object = self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?;
            if object.controller != super::player_id(self.me) {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            let source = self.state.legacy_object_id(card).map_err(engine_error)?;
            for (index, ability) in definition.abilities.iter().enumerate() {
                if !is_level_up(ability) {
                    continue;
                }
                // The engine checks the level condition; a refused activation rolls back.
                let cost = ability.cost.clone();
                let done = self.pay_and(&cost, &mut |planner| {
                    if planner
                        .state
                        .activate(&definition, index, planner.me, source, &[], &[], None)
                        .is_err()
                    {
                        return Ok(false);
                    }
                    planner.resolve_stack()?;
                    Ok(true)
                })?;
                if done {
                    self.level_ups += 1;
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Halo Fountain (P52): postcombat main only.
    pub(super) fn activate_fountain(&mut self) -> Result<bool> {
        if self.state.game.turn.phase != game::Phase::PostcombatMain {
            return Ok(false);
        }
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            let Some(source) = self.state.registered_permanents.get(&card).copied() else {
                continue;
            };
            let Some(permanent) = self.state.permanents.get(&source) else {
                continue;
            };
            if permanent.controller != self.me || permanent.tapped {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            let mut abilities: Vec<(usize, usize)> = definition
                .abilities
                .iter()
                .enumerate()
                .filter_map(|(index, ability)| untap_count(ability).map(|count| (count, index)))
                .collect();
            // Most untaps first: win, draw, token.
            abilities.sort_unstable_by(|a, b| b.cmp(a));
            let legacy = self.state.legacy_object_id(card).map_err(engine_error)?;
            for (count, index) in abilities {
                if self.tapped_creatures(source)?.len() < count {
                    continue;
                }
                let cost = definition.abilities[index].cost.clone();
                let done = self.pay_and(&cost, &mut |planner| {
                    let untap: Vec<ObjectId> = planner
                        .tapped_creatures(source)?
                        .into_iter()
                        .take(count)
                        .collect();
                    if untap.len() < count
                        || planner
                            .state
                            .activate(&definition, index, planner.me, legacy, &untap, &[], None)
                            .is_err()
                    {
                        return Ok(false);
                    }
                    planner.resolve_stack()?;
                    Ok(true)
                })?;
                if done {
                    *self
                        .policy_activations
                        .entry(format!("{} #{index}", definition.name))
                        .or_default() += 1;
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Own tapped creatures other than `except`: a mana ability first, then lowest card id.
    fn tapped_creatures(&self, except: ObjectId) -> Result<Vec<ObjectId>> {
        let sources = self.state.registered_sources();
        let mut found: Vec<(bool, CardInstanceId, ObjectId)> = Vec::new();
        for (card, id) in &self.state.registered_permanents {
            if *id == except || self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let Some(permanent) = self.state.permanents.get(id) else {
                continue;
            };
            if permanent.controller != self.me || !permanent.tapped {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            if !characteristics.card_types.contains(&CardType::Creature) {
                continue;
            }
            let mana = self
                .state
                .effective_definition(*card)
                .map_err(engine_error)?
                .abilities
                .iter()
                .any(|ability| ability.kind == AbilityKind::Mana);
            found.push((!mana, *card, *id));
        }
        found.sort_unstable();
        Ok(found.into_iter().map(|(_, _, id)| id).collect())
    }

    /// For the Common Good (P53).
    pub(super) fn cast_common_good(&mut self) -> Result<bool> {
        let Some(card) = self
            .hand()
            .into_iter()
            .find(|card| self.definition(*card).is_ok_and(is_common_good))
        else {
            return Ok(false);
        };
        let Some(target) = self.best_token()? else {
            return Ok(false);
        };
        let groups = self.idle_groups()?;
        let Some(x) = self.largest_token_x(card, &groups, &[])? else {
            return Ok(false);
        };
        let Some((need, plan, _)) = self.x_token_plan(card, x, &groups, &[])? else {
            anyhow::bail!("validated For the Common Good payment became unpayable");
        };
        let saved = self.state.clone();
        let saved_metrics = self.metrics.clone();
        let Some(produced) = self.pay_plan(&groups, &plan)? else {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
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
                    targets: vec![target],
                },
                Some(x),
                &[],
            )
            .is_err()
        {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        }
        if let Some(turn) = self.metrics.current() {
            turn.mana_produced += produced;
            turn.mana_spent_on_spells += need.total();
            turn.spells_cast += 1;
        }
        self.x_token_casts += 1;
        self.x_token_x_total += u32::from(x);
        self.census_cast(card, &groups, &plan);
        self.resolve_stack()?;
        Ok(true)
    }

    /// The planner's highest-power creature token (ties: lowest object id).
    fn best_token(&self) -> Result<Option<ObjectId>> {
        let sources = self.state.registered_sources();
        let mut best: Option<(i32, ObjectId)> = None;
        for (card, id) in &self.state.registered_permanents {
            if !self.state.game.is_token(*card)
                || self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield)
                || self
                    .state
                    .permanents
                    .get(id)
                    .is_none_or(|permanent| permanent.controller != self.me)
            {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            if !characteristics.card_types.contains(&CardType::Creature) {
                continue;
            }
            let power = characteristics.power;
            if best.is_none_or(|(best_power, best_id)| {
                power > best_power || (power == best_power && *id < best_id)
            }) {
                best = Some((power, *id));
            }
        }
        Ok(best.map(|(_, id)| id))
    }
}
