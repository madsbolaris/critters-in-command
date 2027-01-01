//! "Tap N untapped tokens you control" abilities (Baylen, the Haymaker) on the verified
//! engine (shortcut audit P24; a new policy: the old runtime never ran Baylen).
//!
//! Token choice (`spare_tokens`): own untapped tokens matching the cost's filter that have no
//! mana ability of their own (those stay mana sources), and before combat none that could
//! still attack; noncreature tokens first, then the lowest power, then card id.
//!
//! - Mana (`{tap two tokens}: one mana of any colour`): offered to the mana solver as one
//!   option group per disjoint set of spare tokens (`mana::options`, the same order), with the
//!   tapped tokens' creature penalty, so tokens are tapped for mana only after other sources.
//! - Pump (`{tap four tokens}: three +1/+1 counters and trample`): before combat, only while
//!   the source could attack, and (since the Baylen oracle audit, Dec 31, 2026) only when the
//!   three counters make this combat kill every living opponent under the planner's own
//!   defender assignment (`pump_allowed`, `attack_kills_all`).
//! - Draw (`{tap three tokens}: draw a card`): in either main phase, once nothing else is
//!   left to do (the policy activation pass). Since the Baylen oracle audit a precombat draw
//!   may also tap tokens that could attack (lowest power first, as `spare_tokens` orders them),
//!   except (`draw-guard`) while the attack already kills every living opponent.
//!
//! `CIC_PLANNER_TOKENS=p24` restores the slice-13 policy (pump whenever the source could
//! attack, draw only with tokens that could not attack); see `TokensPolicy`. The audit's rules
//! are goldfish-only: head-to-head seats (`duel::play`) always use the slice-13 policy, whose
//! lethal arithmetic would ignore blockers.

use anyhow::Result;

use super::{CardType, Planner, engine_error};
use crate::engine::{self, GameState};
use crate::game::{self, CardInstanceId};
use crate::ir::{Ability, AbilityKind, Cost, Effect, PermanentFilter};

/// The shape of a tap-tokens activated ability the planner uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TapTokens {
    Draw,
    Pump,
}

/// The `TapPermanents` cost of an ability whose whole cost is tapping untapped tokens.
pub(super) fn tap_tokens_cost(ability: &Ability) -> Option<(usize, &PermanentFilter)> {
    match &ability.cost {
        Cost::TapPermanents { count, filter }
            if filter.token
                && filter.untapped
                && filter.controller == crate::ir::ControllerPredicate::You =>
        {
            Some((*count, filter))
        }
        _ => None,
    }
}

pub(super) fn tap_tokens_kind(ability: &Ability) -> Option<TapTokens> {
    if ability.kind != AbilityKind::Activated
        || ability.activation_condition.is_some()
        || !ability.targets.is_empty()
    {
        return None;
    }
    tap_tokens_cost(ability)?;
    match ability.effects.as_slice() {
        [Effect::DrawCards { .. }] => Some(TapTokens::Draw),
        [
            Effect::AddCountersToSource { .. },
            Effect::GrantKeywordToSource { .. },
        ] => Some(TapTokens::Pump),
        _ => None,
    }
}

/// The spare tokens for a tap-tokens cost, best first (see the module docs). `precombat`
/// excludes tokens that could still attack.
pub(super) fn spare_tokens(
    me: usize,
    state: &GameState,
    filter: &PermanentFilter,
    precombat: bool,
) -> Result<Vec<engine::ObjectId>> {
    let sources = state.registered_sources();
    let mut found: Vec<(bool, i32, CardInstanceId, engine::ObjectId)> = Vec::new();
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
        let characteristics = state
            .characteristics_for(&sources, id)
            .map_err(engine_error)?;
        if !filter.card_types.is_empty()
            && !filter
                .card_types
                .iter()
                .any(|kind| characteristics.card_types.contains(kind))
        {
            continue;
        }
        let definition = state.effective_definition(*card).map_err(engine_error)?;
        if definition
            .abilities
            .iter()
            .any(|ability| ability.kind == AbilityKind::Mana)
        {
            continue;
        }
        let creature = characteristics.card_types.contains(&CardType::Creature);
        if precombat && creature && state.can_attack(id).map_err(engine_error)? {
            continue;
        }
        found.push((creature, characteristics.power, *card, id));
    }
    found.sort();
    Ok(found.into_iter().map(|(_, _, _, id)| id).collect())
}

/// Pump rule (`CIC_PLANNER_TOKENS=pump=...`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PumpRule {
    /// Before combat while the source could attack (P24 until the Baylen oracle audit).
    Always,
    Never,
    /// Only when the three counters make this combat kill every living opponent
    /// (`attack_kills_all`; the default since the Baylen oracle audit, Dec 31, 2026).
    Lethal,
}

/// Tap-tokens policy (`CIC_PLANNER_TOKENS`, comma-separated, applied left to right; unset is
/// the default). `p24` restores the slice-13 policy (the off-switch of the Baylen oracle
/// audit's rules); `pump=always|never|lethal`, `draw-attackers` / `no-draw-attackers`,
/// `draw-guard` / `no-draw-guard`, `mana-penalty=N` and `no-mana` are the A/B arms kept for documentation (see
/// `reports/research/baylen/baylen-oracle-audit.md`). Unknown switches fail loudly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TokensPolicy {
    /// A precombat draw may tap tokens that could attack (the default; P24 kept them for
    /// combat).
    pub draw_attackers: bool,
    /// `draw-guard`: a precombat draw taps no would-be attacker while the attack already kills
    /// every living opponent counting double strike twice (`attack_damage_kills_all`; critic
    /// round 2 of the Baylen oracle audit; the default since Jan 1, 2027, `no-draw-guard`
    /// turns it off). Only matters with `draw_attackers`.
    pub draw_guard: bool,
    pub pump: PumpRule,
    /// `mana-penalty=N`: the solver penalty per tapped creature token (default `CREATURE`).
    pub mana_penalty: Option<i32>,
    /// `no-mana`: tokens are never tapped for mana.
    pub no_mana: bool,
}

impl TokensPolicy {
    /// The Baylen oracle audit's rules (Dec 31, 2026): draw with would-be attackers, pump only
    /// for lethal; since critic round 2 (Jan 1, 2027) no draw taps a would-be attacker while
    /// the attack already kills every living opponent (`draw-guard`).
    pub(super) const DEFAULT: TokensPolicy = TokensPolicy {
        draw_attackers: true,
        draw_guard: true,
        pump: PumpRule::Lethal,
        mana_penalty: None,
        no_mana: false,
    };

    /// The slice-13 policy (`p24`).
    pub(super) const P24: TokensPolicy = TokensPolicy {
        draw_attackers: false,
        draw_guard: false,
        pump: PumpRule::Always,
        mana_penalty: None,
        no_mana: false,
    };

    pub(super) fn parse(text: &str) -> std::result::Result<Self, String> {
        let mut policy = Self::DEFAULT;
        for part in text
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            match key {
                "p24" => policy = Self::P24,
                "draw-attackers" => policy.draw_attackers = true,
                "no-draw-attackers" => policy.draw_attackers = false,
                "draw-guard" => policy.draw_guard = true,
                "no-draw-guard" => policy.draw_guard = false,
                "pump" => {
                    policy.pump = match value {
                        "always" => PumpRule::Always,
                        "never" => PumpRule::Never,
                        "lethal" => PumpRule::Lethal,
                        _ => return Err(format!("CIC_PLANNER_TOKENS: {part}: unknown pump rule")),
                    }
                }
                "mana-penalty" => {
                    policy.mana_penalty =
                        Some(value.parse::<i32>().map_err(|_| {
                            format!("CIC_PLANNER_TOKENS: {part}: expected a number")
                        })?)
                }
                "no-mana" => policy.no_mana = true,
                _ => return Err(format!("CIC_PLANNER_TOKENS: unknown switch {part}")),
            }
        }
        Ok(policy)
    }
}

/// The policy in force: `CIC_PLANNER_TOKENS`, read once.
pub(super) fn policy() -> &'static TokensPolicy {
    static POLICY: std::sync::OnceLock<TokensPolicy> = std::sync::OnceLock::new();
    POLICY.get_or_init(|| match std::env::var("CIC_PLANNER_TOKENS") {
        Ok(text) => TokensPolicy::parse(&text).unwrap_or_else(|error| panic!("{error}")),
        Err(_) => TokensPolicy::DEFAULT,
    })
}

/// Whether an attack with `powers` (every creature that could attack) kills every living
/// opponent in `lives` (seat, life) under the planner's own defender assignment
/// (`assign::assign_defenders`, largest attacker first as `combat` orders them): damage from
/// one attacker goes to one opponent, so the total power against the total life is not enough.
/// Goldfish only: passive opponents never block.
pub(super) fn attack_kills_all(lives: &[(usize, i32)], powers: &[i32], greedy: bool) -> bool {
    if lives.is_empty() {
        return false;
    }
    let mut powers: Vec<i32> = powers.iter().copied().filter(|power| *power > 0).collect();
    powers.sort_unstable_by_key(|power| std::cmp::Reverse(*power));
    let defenders = super::assign::assign_defenders(lives, &powers, greedy);
    lives.iter().all(|(seat, life)| {
        let dealt: i64 = powers
            .iter()
            .zip(&defenders)
            .filter(|(_, defender)| *defender == seat)
            .map(|(power, _)| i64::from(*power))
            .sum();
        dealt >= i64::from(*life)
    })
}

/// Whether the pump rule allows pumping the attacker at `pumped` in `powers` (three +1/+1
/// counters add 3 to its power): `Lethal` only when the attack does not kill every living
/// opponent now and does with the pump (`attack_kills_all`).
pub(super) fn pump_allowed(
    rule: PumpRule,
    lives: &[(usize, i32)],
    powers: &[i32],
    pumped: usize,
    greedy: bool,
) -> bool {
    match rule {
        PumpRule::Always => true,
        PumpRule::Never => false,
        PumpRule::Lethal => {
            let mut boosted = powers.to_vec();
            let Some(power) = boosted.get_mut(pumped) else {
                return false;
            };
            *power = power.saturating_add(3);
            !attack_kills_all(lives, powers, greedy) && attack_kills_all(lives, &boosted, greedy)
        }
    }
}

/// Each living opponent's (seat, life) and each own would-be attacker's (card, power).
type LivesAndAttackers = (Vec<(usize, i32)>, Vec<(CardInstanceId, i32)>);

impl Planner {
    /// Try the tap-tokens activations of the player's permanents (pump before combat first,
    /// then draw). Returns whether one was activated.
    pub(super) fn activate_tap_tokens(&mut self) -> Result<bool> {
        let policy = self.tokens_policy;
        for wanted in [TapTokens::Pump, TapTokens::Draw] {
            if self.tap_tokens_once(wanted, &policy)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Each living opponent's seat and life, and each own creature that could attack now with
    /// its power (`pump_allowed`).
    fn lives_and_attackers(&self) -> Result<LivesAndAttackers> {
        let lives = self
            .living_opponents()?
            .into_iter()
            .map(|opponent| (opponent, self.state.players[opponent].life))
            .collect();
        let sources = self.state.registered_sources();
        let mut attackers = Vec::new();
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
            let power = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?
                .power;
            attackers.push((*card, power));
        }
        Ok((lives, attackers))
    }

    /// `draw-guard`: whether the creatures that could attack now kill every living opponent,
    /// each dealing its power twice with double strike (Jetmir, Nexus of Revels with nine
    /// creatures). Without double strike this is never true in the main phase: `lethal_first`
    /// (total power against total life, P54) has already ended it.
    fn attack_damage_kills_all(&self) -> Result<bool> {
        let lives: Vec<(usize, i32)> = self
            .living_opponents()?
            .into_iter()
            .map(|opponent| (opponent, self.state.players[opponent].life))
            .collect();
        let sources = self.state.registered_sources();
        let mut damage = Vec::new();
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
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            let hits = if characteristics.double_strike { 2 } else { 1 };
            damage.push(characteristics.power.max(0).saturating_mul(hits));
        }
        Ok(attack_kills_all(
            &lives,
            &damage,
            super::assign::greedy_assignment(),
        ))
    }

    /// The power that could attack now and the living opponents' total life (census only).
    fn power_and_life(&self) -> Result<(i32, i32)> {
        let life: i32 = self
            .living_opponents()?
            .iter()
            .map(|opponent| self.state.players[*opponent].life.max(0))
            .sum();
        Ok((self.attack_power()?, life))
    }

    /// One `wanted` activation if the policy allows it and the spare tokens pay the cost.
    fn tap_tokens_once(&mut self, wanted: TapTokens, policy: &TokensPolicy) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        if wanted == TapTokens::Pump && (!precombat || policy.pump == PumpRule::Never) {
            return Ok(false);
        }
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
            for (index, ability) in definition.abilities.iter().enumerate() {
                if tap_tokens_kind(ability) != Some(wanted) {
                    continue;
                }
                if wanted == TapTokens::Pump {
                    if !self.could_attack(card)? {
                        continue;
                    }
                    if policy.pump == PumpRule::Lethal {
                        let (lives, attackers) = self.lives_and_attackers()?;
                        let powers: Vec<i32> = attackers.iter().map(|(_, power)| *power).collect();
                        let Some(pumped) =
                            attackers.iter().position(|(attacker, _)| *attacker == card)
                        else {
                            continue;
                        };
                        if !pump_allowed(
                            policy.pump,
                            &lives,
                            &powers,
                            pumped,
                            super::assign::greedy_assignment(),
                        ) {
                            continue;
                        }
                    }
                }
                let Some((count, filter)) = tap_tokens_cost(ability) else {
                    continue;
                };
                let exclude_attackers = precombat
                    && !(wanted == TapTokens::Draw
                        && policy.draw_attackers
                        && !(policy.draw_guard && self.attack_damage_kills_all()?));
                let tokens = spare_tokens(self.me, &self.state, filter, exclude_attackers)?;
                if tokens.len() < count {
                    continue;
                }
                let selected = &tokens[..count];
                let census = self.census.is_some().then(|| {
                    let (_, attackers) = super::census::token_counts(self.me, &self.state);
                    (attackers, self.hand())
                });
                let (power, life) = if census.is_some() && wanted == TapTokens::Pump {
                    self.power_and_life()?
                } else {
                    (0, 0)
                };
                let saved = self.state.clone();
                if self
                    .state
                    .activate(&definition, index, self.me, id, selected, &[], None)
                    .is_err()
                {
                    self.state = saved;
                    continue;
                }
                *self
                    .policy_activations
                    .entry(format!("{} ({wanted:?})", definition.name))
                    .or_default() += 1;
                self.resolve_stack()?;
                if let Some((attackers, before)) = census {
                    let drawn: Vec<CardInstanceId> = self
                        .hand()
                        .into_iter()
                        .filter(|card| !before.contains(card))
                        .collect();
                    let card = drawn
                        .iter()
                        .filter_map(|card| self.definition(*card).ok())
                        .map(|definition| definition.name.clone())
                        .collect::<Vec<_>>()
                        .join(" + ");
                    self.census_event(super::census::Event {
                        kind: match wanted {
                            TapTokens::Draw => "draw",
                            TapTokens::Pump => "pump",
                        },
                        post: false,
                        spare: tokens.len() as u32,
                        attackers,
                        hand: 0,
                        card,
                        token_mana: 0,
                        power,
                        life,
                    });
                    self.census_drawn(drawn);
                }
                return Ok(true);
            }
        }
        Ok(false)
    }
}
