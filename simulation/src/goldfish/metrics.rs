//! Diagnostic per-turn instrumentation for the goldfish benchmark.
//!
//! Metrics are observations only: nothing here feeds back into a policy decision, and they
//! are reported beside (never inside) the hashed `GoldfishResult`, so collecting them cannot
//! change a game or the deterministic result hash.

use std::collections::BTreeMap;

use serde::Serialize;

/// One goldfish-player turn, recorded at the end of its postcombat main phase (or at the
/// point the game ended during that turn).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct TurnMetrics {
    /// Mana added to the goldfish player's pool by mana abilities this turn.
    pub mana_produced: u32,
    /// Mana still floating when a phase change emptied the pool (made but never spent).
    pub mana_floating_lost: u32,
    /// Mana the still-untapped plain `{T}` mana sources could have made at end of turn
    /// (before Bootleggers' Stash banking), i.e. available but unspent.
    pub mana_unspent_sources: u32,
    /// Total mana value (plus commander tax / additional generic) of spells cast this turn.
    pub mana_spent_on_spells: u32,
    pub spells_cast: u32,
    pub land_played: bool,
    /// No land drop was made although a land (other than held Urza's Saga) was in hand.
    pub land_in_hand_unplayed: bool,
    pub hand_end: u32,
    pub lands_in_hand_end: u32,
    /// Nonland cards in hand the policy never casts (`is_castable_card` false).
    pub policy_dead_in_hand_end: u32,
    /// Castable cards in hand (or the commander in the command zone) that the remaining
    /// sources could not pay for at end of turn.
    pub castable_unaffordable_end: u32,
    pub attackers: u32,
    /// Untapped-at-turn-start creatures able to attack that were tapped (for mana or costs)
    /// before attackers were declared.
    pub potential_attackers_tapped: u32,
    pub combat_damage: u32,
    /// Combat damage beyond the life the defending opponent had left.
    pub overkill: u32,
    pub opponents_alive_end: u32,
    pub commander_on_battlefield: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct GameMetrics {
    pub turns: Vec<TurnMetrics>,
    pub commander_first_cast_turn: Option<u8>,
    pub mulligans: usize,
    /// Coercive Portals cast (`cast_coercive_portal`).
    pub portal_casts: usize,
    /// Coercive Portal votes won by homage / by carnage (`opponent::resolve_portal_vote`).
    pub portal_homage: usize,
    pub portal_carnage: usize,
    /// Gamble / Reckless Handling casts (`random_spells::cast_random_tutor`), casts whose random
    /// discard hit the tutored card, and Reckless Handling artifact discards (damage dealt).
    pub random_tutor_casts: usize,
    pub random_tutor_target_discarded: usize,
    pub reckless_damage_triggers: usize,
    /// Tibalt's Trickery self-counters (`random_spells::cast_trickery_flip`) and their free casts.
    pub trickery_flips: usize,
    pub trickery_free_casts: usize,
    /// Etali, Primal Conqueror and Urza's Saga event counts (`etali_saga::count`).
    pub etali_saga: BTreeMap<&'static str, usize>,
    /// Mystic Forge and The One Ring event counts (`forge_ring::count`).
    pub forge_ring: BTreeMap<&'static str, usize>,
    /// Versus-mode event counts (`versus::count`); empty in the passive goldfish.
    pub versus: BTreeMap<&'static str, usize>,
}

impl GameMetrics {
    pub fn current(&mut self) -> Option<&mut TurnMetrics> {
        self.turns.last_mut()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TurnUtilization {
    pub turn: usize,
    /// Games in which the goldfish player started this own turn.
    pub games: usize,
    pub avg_mana_produced: f64,
    pub avg_mana_spent_on_spells: f64,
    pub avg_mana_unspent_sources: f64,
    pub avg_mana_floating_lost: f64,
    pub avg_spells_cast: f64,
    pub missed_land_drop_rate: f64,
    pub missed_land_drop_with_land_in_hand_rate: f64,
    pub avg_hand_end: f64,
    pub avg_lands_in_hand_end: f64,
    pub avg_policy_dead_in_hand_end: f64,
    pub avg_castable_unaffordable_end: f64,
    pub avg_attackers: f64,
    pub avg_potential_attackers_tapped: f64,
    pub avg_combat_damage: f64,
    pub avg_overkill: f64,
    pub avg_opponents_alive_end: f64,
    pub commander_on_battlefield_rate: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ManaUtilization {
    pub per_turn: Vec<TurnUtilization>,
    /// Own turn of the first commander cast; key `"never"` for games without one.
    pub commander_first_cast_turn: BTreeMap<String, usize>,
    pub mulligan_histogram: BTreeMap<usize, usize>,
    pub total_combat_damage: u64,
    pub total_overkill: u64,
    pub avg_mana_produced_per_turn: f64,
    pub avg_mana_unspent_sources_per_turn: f64,
    pub total_portal_casts: usize,
    pub total_portal_homage: usize,
    pub total_portal_carnage: usize,
    pub total_random_tutor_casts: usize,
    pub total_random_tutor_target_discarded: usize,
    pub total_reckless_damage_triggers: usize,
    pub total_trickery_flips: usize,
    pub total_trickery_free_casts: usize,
    pub etali_saga_counts: BTreeMap<String, usize>,
    pub forge_ring_counts: BTreeMap<String, usize>,
    /// Versus-mode event counts; absent from the passive goldfish report.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub versus_counts: BTreeMap<String, usize>,
}

/// Turns reported individually; later turns are rare and noisy.
const REPORTED_TURNS: usize = 25;

pub(super) fn aggregate(games: &[GameMetrics]) -> ManaUtilization {
    let mut out = ManaUtilization::default();
    let mut all_turns = 0u64;
    let mut all_produced = 0u64;
    let mut all_unspent = 0u64;
    for game in games {
        let key = game
            .commander_first_cast_turn
            .map_or_else(|| "never".to_string(), |turn| format!("{turn:02}"));
        *out.commander_first_cast_turn.entry(key).or_default() += 1;
        *out.mulligan_histogram.entry(game.mulligans).or_default() += 1;
        out.total_portal_casts += game.portal_casts;
        out.total_portal_homage += game.portal_homage;
        out.total_portal_carnage += game.portal_carnage;
        out.total_random_tutor_casts += game.random_tutor_casts;
        out.total_random_tutor_target_discarded += game.random_tutor_target_discarded;
        out.total_reckless_damage_triggers += game.reckless_damage_triggers;
        out.total_trickery_flips += game.trickery_flips;
        out.total_trickery_free_casts += game.trickery_free_casts;
        for (name, count) in &game.etali_saga {
            *out.etali_saga_counts.entry((*name).to_owned()).or_default() += count;
        }
        for (name, count) in &game.forge_ring {
            *out.forge_ring_counts.entry((*name).to_owned()).or_default() += count;
        }
        for (name, count) in &game.versus {
            *out.versus_counts.entry((*name).to_owned()).or_default() += count;
        }
        for turn in &game.turns {
            all_turns += 1;
            all_produced += u64::from(turn.mana_produced);
            all_unspent += u64::from(turn.mana_unspent_sources);
            out.total_combat_damage += u64::from(turn.combat_damage);
            out.total_overkill += u64::from(turn.overkill);
        }
    }
    if all_turns > 0 {
        out.avg_mana_produced_per_turn = all_produced as f64 / all_turns as f64;
        out.avg_mana_unspent_sources_per_turn = all_unspent as f64 / all_turns as f64;
    }
    for index in 0..REPORTED_TURNS {
        let rows: Vec<&TurnMetrics> = games.iter().filter_map(|g| g.turns.get(index)).collect();
        if rows.is_empty() {
            break;
        }
        let n = rows.len() as f64;
        let avg = |f: &dyn Fn(&TurnMetrics) -> u32| {
            rows.iter().map(|row| f64::from(f(row))).sum::<f64>() / n
        };
        let rate =
            |f: &dyn Fn(&TurnMetrics) -> bool| rows.iter().filter(|row| f(row)).count() as f64 / n;
        out.per_turn.push(TurnUtilization {
            turn: index + 1,
            games: rows.len(),
            avg_mana_produced: avg(&|r| r.mana_produced),
            avg_mana_spent_on_spells: avg(&|r| r.mana_spent_on_spells),
            avg_mana_unspent_sources: avg(&|r| r.mana_unspent_sources),
            avg_mana_floating_lost: avg(&|r| r.mana_floating_lost),
            avg_spells_cast: avg(&|r| r.spells_cast),
            missed_land_drop_rate: rate(&|r| !r.land_played),
            missed_land_drop_with_land_in_hand_rate: rate(&|r| r.land_in_hand_unplayed),
            avg_hand_end: avg(&|r| r.hand_end),
            avg_lands_in_hand_end: avg(&|r| r.lands_in_hand_end),
            avg_policy_dead_in_hand_end: avg(&|r| r.policy_dead_in_hand_end),
            avg_castable_unaffordable_end: avg(&|r| r.castable_unaffordable_end),
            avg_attackers: avg(&|r| r.attackers),
            avg_potential_attackers_tapped: avg(&|r| r.potential_attackers_tapped),
            avg_combat_damage: avg(&|r| r.combat_damage),
            avg_overkill: avg(&|r| r.overkill),
            avg_opponents_alive_end: avg(&|r| r.opponents_alive_end),
            commander_on_battlefield_rate: rate(&|r| r.commander_on_battlefield),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregation_averages_per_turn_and_counts_never_cast() {
        let turn = |produced, land| TurnMetrics {
            mana_produced: produced,
            land_played: land,
            ..TurnMetrics::default()
        };
        let games = vec![
            GameMetrics {
                turns: vec![turn(1, true), turn(3, false)],
                commander_first_cast_turn: Some(2),
                mulligans: 0,
                ..GameMetrics::default()
            },
            GameMetrics {
                turns: vec![turn(2, false)],
                commander_first_cast_turn: None,
                mulligans: 1,
                ..GameMetrics::default()
            },
        ];
        let report = aggregate(&games);
        assert_eq!(report.per_turn.len(), 2);
        assert_eq!(report.per_turn[0].games, 2);
        assert!((report.per_turn[0].avg_mana_produced - 1.5).abs() < 1e-9);
        assert!((report.per_turn[0].missed_land_drop_rate - 0.5).abs() < 1e-9);
        assert_eq!(report.per_turn[1].games, 1);
        assert_eq!(report.commander_first_cast_turn["02"], 1);
        assert_eq!(report.commander_first_cast_turn["never"], 1);
        assert_eq!(report.mulligan_histogram[&1], 1);
        assert!((report.avg_mana_produced_per_turn - 2.0).abs() < 1e-9);
    }
}
