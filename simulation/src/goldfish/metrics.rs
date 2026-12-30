//! Diagnostic per-turn instrumentation for the goldfish benchmark.
//!
//! Metrics are observations only: nothing here feeds back into a policy decision, and they
//! are reported beside (never inside) the hashed `GoldfishResult`, so collecting them cannot
//! change a game or the deterministic result hash.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

/// One goldfish-player turn, recorded at the end of its postcombat main phase (or at the
/// point the game ended during that turn).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    /// Pressure/resource snapshot (`record_snapshot`), taken at the end of the turn or when
    /// the game ended during it; `None` only for a turn the game never reached the end of
    /// without a snapshot (never after `finish_game`).
    pub snapshot: Option<TurnSnapshot>,
}

/// Cumulative and board-state observations at the end of one goldfish turn (or at the point
/// the game ended during it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TurnSnapshot {
    /// Cards the goldfish player has drawn so far (`Simulation::cards_drawn`): the kept
    /// opening seven plus every later draw (mulligan redraws are not counted).
    pub cards_drawn: u32,
    /// Life the three opponents have lost from 40, each capped at 40 (a defeated opponent
    /// counts at most 40; commander-damage kills count the life actually lost).
    pub opponent_life_lost: u32,
    /// Total power of the goldfish player's creatures on the battlefield (tapped and
    /// summoning-sick ones included: all of them can attack next turn).
    pub board_power: u32,
    /// `board_power` is at least the remaining life of the living opponents (or none are
    /// left): unblocked, the board kills the table next turn.
    pub lethal_on_board: bool,
    pub lands_on_battlefield: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct GameMetrics {
    pub turns: Vec<TurnMetrics>,
    /// Diagnostic only (`CIC_ZONE_LOG=1`, `zone_line`): the own battlefield and hand at each
    /// turn end, by card name. Never serialized; empty unless the variable is set.
    #[serde(skip)]
    pub zone_log: Vec<String>,
    pub commander_first_cast_turn: Option<u8>,
    /// Commander casts from the command zone (first cast included).
    pub commander_casts: usize,
    /// The commander was on the battlefield when the game ended.
    pub commander_on_battlefield_at_end: bool,
    /// Own turn on which each opponent was knocked out, in knockout order. A knockout during
    /// the opponents' turns after own turn `n` counts as turn `n` (`observe_knockouts`).
    pub knockout_turns: Vec<u8>,
    /// Opponents already recorded in `knockout_turns`.
    pub knocked_out: Vec<crate::game::PlayerId>,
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
    #[serde(deserialize_with = "interned_counts")]
    pub etali_saga: BTreeMap<&'static str, usize>,
    /// Mystic Forge and The One Ring event counts (`forge_ring::count`).
    #[serde(deserialize_with = "interned_counts")]
    pub forge_ring: BTreeMap<&'static str, usize>,
    /// Versus-mode event counts (`versus::count`); empty in the passive goldfish.
    #[serde(deserialize_with = "interned_counts")]
    pub versus: BTreeMap<&'static str, usize>,
}

/// Event-count maps keyed by `&'static str` read back from a checkpoint file
/// (`planner::checkpoint`): each distinct name is leaked once and reused.
fn interned_counts<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<&'static str, usize>, D::Error> {
    use std::collections::BTreeSet;
    use std::sync::{Mutex, PoisonError};
    static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let owned = BTreeMap::<String, usize>::deserialize(deserializer)?;
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    Ok(owned
        .into_iter()
        .map(|(name, count)| {
            let name: &'static str = match names.get(name.as_str()) {
                Some(known) => known,
                None => {
                    let leaked: &'static str = Box::leak(name.into_boxed_str());
                    names.insert(leaked);
                    leaked
                }
            };
            (name, count)
        })
        .collect())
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

// ---------------------------------------------------------------------------------------
// Observation hooks (read the simulation, write only `Simulation::metrics`).
// ---------------------------------------------------------------------------------------

const STARTING_LIFE: i32 = 40;

/// Record the current own turn for every opponent eliminated since the last observation.
/// Called before each own turn starts and when the game ends, so a knockout during the
/// opponents' turns after own turn `n` is attributed to turn `n`.
pub(super) fn observe_knockouts(simulation: &mut super::Simulation) {
    for opponent in super::OPPONENTS {
        if !simulation.living_opponents.contains(&opponent)
            && !simulation.metrics.knocked_out.contains(&opponent)
        {
            simulation.metrics.knocked_out.push(opponent);
            simulation
                .metrics
                .knockout_turns
                .push(simulation.turns_played);
        }
    }
}

/// Pressure/resource snapshot of the current turn (`TurnSnapshot`). Read-only on the game.
pub(super) fn record_snapshot(simulation: &mut super::Simulation) -> anyhow::Result<()> {
    use super::{CardType, GOLDFISH_PLAYER, OPPONENTS, Zone};
    let mut board_power = 0u32;
    let mut lands = 0u32;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller != GOLDFISH_PLAYER {
            continue;
        }
        let characteristics = super::dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Land) {
            lands += 1;
        }
        if characteristics.card_types.contains(&CardType::Creature) && characteristics.power > 0 {
            board_power =
                board_power.saturating_add(u32::try_from(characteristics.power).unwrap_or(0));
        }
    }
    let mut life_lost = 0u32;
    let mut remaining_life = 0u32;
    for opponent in OPPONENTS {
        let life = simulation.state.player(opponent)?.life;
        life_lost += u32::try_from((STARTING_LIFE - life).clamp(0, STARTING_LIFE)).unwrap_or(0);
        if simulation.living_opponents.contains(&opponent) {
            remaining_life += u32::try_from(life.max(0)).unwrap_or(0);
        }
    }
    let snapshot = TurnSnapshot {
        cards_drawn: u32::try_from(simulation.cards_drawn).unwrap_or(u32::MAX),
        opponent_life_lost: life_lost,
        board_power,
        lethal_on_board: simulation.living_opponents.is_empty() || board_power >= remaining_life,
        lands_on_battlefield: lands,
    };
    if let Some(turn) = simulation.metrics.current() {
        turn.snapshot = Some(snapshot);
    }
    Ok(())
}

/// End-of-game observations: knockouts, the final turn's snapshot if the game ended before
/// `record_turn_end` ran, and whether the commander is on the battlefield.
pub(super) fn finish_game(simulation: &mut super::Simulation) -> anyhow::Result<()> {
    observe_knockouts(simulation);
    if simulation
        .metrics
        .current()
        .is_some_and(|turn| turn.snapshot.is_none())
    {
        record_snapshot(simulation)?;
    }
    simulation.metrics.commander_on_battlefield_at_end =
        simulation.state.zone_of(simulation.commander)? == super::Zone::Battlefield;
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Deck metrics report (DeckCheck-style groups computed from the simulated games).
// ---------------------------------------------------------------------------------------

/// A per-game turn statistic (a knockout turn, the commander's first cast, ...). Games where
/// it never happened are counted in `never` and excluded from mean/median/p95.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TurnDistribution {
    pub games: usize,
    pub never: usize,
    pub mean: f64,
    pub median: u8,
    pub p95: u8,
    pub histogram: BTreeMap<u8, usize>,
    /// Share of all games in which it had happened by the end of own turn `turn`
    /// (index 0 = turn 1, up to `REPORTED_TURNS`).
    pub by_turn_rate: Vec<f64>,
}

fn turn_distribution(values: &[Option<u8>]) -> TurnDistribution {
    let mut happened: Vec<u8> = values.iter().flatten().copied().collect();
    happened.sort_unstable();
    let games = values.len();
    let mut histogram = BTreeMap::new();
    for turn in &happened {
        *histogram.entry(*turn).or_default() += 1;
    }
    let at = |percentile: usize| {
        if happened.is_empty() {
            0
        } else {
            happened[(happened.len() - 1) * percentile / 100]
        }
    };
    let by_turn_rate = (1..=REPORTED_TURNS)
        .map(|turn| {
            happened.iter().filter(|t| usize::from(**t) <= turn).count() as f64
                / games.max(1) as f64
        })
        .collect();
    TurnDistribution {
        games,
        never: games - happened.len(),
        mean: if happened.is_empty() {
            0.0
        } else {
            happened.iter().map(|t| f64::from(*t)).sum::<f64>() / happened.len() as f64
        },
        median: at(50),
        p95: at(95),
        histogram,
        by_turn_rate,
    }
}

/// Mean and median of one quantity at the end of one own turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct MeanMedian {
    pub mean: f64,
    pub median: f64,
}

fn mean_median(values: &mut [u32]) -> MeanMedian {
    if values.is_empty() {
        return MeanMedian::default();
    }
    values.sort_unstable();
    let n = values.len();
    let median = if n % 2 == 1 {
        f64::from(values[n / 2])
    } else {
        (f64::from(values[n / 2 - 1]) + f64::from(values[n / 2])) / 2.0
    };
    MeanMedian {
        mean: values.iter().map(|v| f64::from(*v)).sum::<f64>() / n as f64,
        median,
    }
}

/// One own turn of the by-turn tables.
///
/// Two populations: **cumulative** quantities (`*_cumulative`, `*_rate_by_turn`) are over all
/// games, a game that already ended carrying its final value forward (a won game keeps its
/// final damage and counts as lethal); **live** quantities are over the games that started
/// this own turn (`games_alive`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TurnPressure {
    pub turn: usize,
    pub games_alive: usize,
    // Pressure.
    pub opponent_life_lost_cumulative: MeanMedian,
    pub combat_damage_cumulative: MeanMedian,
    pub board_power_live: MeanMedian,
    pub lethal_on_board_rate_by_turn: f64,
    // Resources / access.
    pub mana_produced_live: MeanMedian,
    pub mana_spent_on_spells_live: MeanMedian,
    pub mana_produced_cumulative: MeanMedian,
    pub mana_spent_on_spells_cumulative: MeanMedian,
    pub cards_drawn_cumulative: MeanMedian,
    pub lands_on_battlefield_live: MeanMedian,
    pub land_drop_hit_rate_live: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DeckMetrics {
    pub games: usize,
    // Knockouts.
    pub first_knockout_turn: TurnDistribution,
    pub second_knockout_turn: TurnDistribution,
    pub third_knockout_turn: TurnDistribution,
    // Pressure + resources by turn.
    pub per_turn: Vec<TurnPressure>,
    /// First own turn the board was lethal (`TurnSnapshot::lethal_on_board`).
    pub first_lethal_on_board_turn: TurnDistribution,
    // Access.
    pub commander_first_cast_turn: TurnDistribution,
    pub mulligan_histogram: BTreeMap<usize, usize>,
    /// Share of games kept at seven (no mulligan).
    pub keep_seven_rate: f64,
    pub mean_mulligans: f64,
    // Resilience basics.
    pub deck_out_rate: f64,
    pub commander_casts_mean: f64,
    /// Commander casts after the first, per game (recasts after it left the battlefield).
    pub commander_recasts_mean: f64,
    pub commander_recast_histogram: BTreeMap<usize, usize>,
    /// Times the commander left the battlefield, per game: casts minus "on the battlefield
    /// at game end" (approximation: a flicker that returns it directly is not counted).
    pub commander_left_battlefield_mean: f64,
    pub games_commander_left_battlefield_rate: f64,
}

/// Aggregate the deck metrics of a benchmark run; `deck_outs` from the hashed outcomes.
pub(super) fn deck_metrics(games: &[GameMetrics], deck_outs: usize) -> DeckMetrics {
    let n = games.len();
    let ko = |index: usize| -> Vec<Option<u8>> {
        games
            .iter()
            .map(|game| game.knockout_turns.get(index).copied())
            .collect()
    };
    let final_snapshot = |game: &GameMetrics| {
        game.turns
            .iter()
            .rev()
            .find_map(|turn| turn.snapshot)
            .unwrap_or_default()
    };
    let mut per_turn = Vec::new();
    for index in 0..REPORTED_TURNS {
        let alive: Vec<&TurnMetrics> = games.iter().filter_map(|g| g.turns.get(index)).collect();
        if alive.is_empty() {
            break;
        }
        let mut life = Vec::with_capacity(n);
        let mut combat = Vec::with_capacity(n);
        let mut drawn = Vec::with_capacity(n);
        let mut produced_cum = Vec::with_capacity(n);
        let mut spent_cum = Vec::with_capacity(n);
        let mut lethal = 0usize;
        for game in games {
            let upto = &game.turns[..game.turns.len().min(index + 1)];
            let snapshot = game
                .turns
                .get(index)
                .and_then(|turn| turn.snapshot)
                .unwrap_or_else(|| final_snapshot(game));
            life.push(snapshot.opponent_life_lost);
            drawn.push(snapshot.cards_drawn);
            combat.push(upto.iter().map(|t| t.combat_damage).sum());
            produced_cum.push(upto.iter().map(|t| t.mana_produced).sum());
            spent_cum.push(upto.iter().map(|t| t.mana_spent_on_spells).sum());
            if upto
                .iter()
                .any(|t| t.snapshot.is_some_and(|s| s.lethal_on_board))
            {
                lethal += 1;
            }
        }
        let live = |f: &dyn Fn(&TurnMetrics) -> u32| {
            mean_median(&mut alive.iter().map(|t| f(t)).collect::<Vec<_>>())
        };
        let snap = |f: &dyn Fn(&TurnSnapshot) -> u32| live(&|t| t.snapshot.map_or(0, |s| f(&s)));
        per_turn.push(TurnPressure {
            turn: index + 1,
            games_alive: alive.len(),
            opponent_life_lost_cumulative: mean_median(&mut life),
            combat_damage_cumulative: mean_median(&mut combat),
            board_power_live: snap(&|s| s.board_power),
            lethal_on_board_rate_by_turn: lethal as f64 / n.max(1) as f64,
            mana_produced_live: live(&|t| t.mana_produced),
            mana_spent_on_spells_live: live(&|t| t.mana_spent_on_spells),
            mana_produced_cumulative: mean_median(&mut produced_cum),
            mana_spent_on_spells_cumulative: mean_median(&mut spent_cum),
            cards_drawn_cumulative: mean_median(&mut drawn),
            lands_on_battlefield_live: snap(&|s| s.lands_on_battlefield),
            land_drop_hit_rate_live: alive.iter().filter(|t| t.land_played).count() as f64
                / alive.len() as f64,
        });
    }
    let first_lethal: Vec<Option<u8>> = games
        .iter()
        .map(|game| {
            game.turns
                .iter()
                .position(|t| t.snapshot.is_some_and(|s| s.lethal_on_board))
                .and_then(|index| u8::try_from(index + 1).ok())
        })
        .collect();
    let mut mulligan_histogram = BTreeMap::new();
    let mut recast_histogram = BTreeMap::new();
    let mut left = 0usize;
    let mut games_left = 0usize;
    for game in games {
        *mulligan_histogram.entry(game.mulligans).or_default() += 1;
        *recast_histogram
            .entry(game.commander_casts.saturating_sub(1))
            .or_default() += 1;
        let departures = game
            .commander_casts
            .saturating_sub(usize::from(game.commander_on_battlefield_at_end));
        left += departures;
        games_left += usize::from(departures > 0);
    }
    let per_game = |total: usize| total as f64 / n.max(1) as f64;
    let casts: usize = games.iter().map(|g| g.commander_casts).sum();
    let recasts: usize = games
        .iter()
        .map(|g| g.commander_casts.saturating_sub(1))
        .sum();
    DeckMetrics {
        games: n,
        first_knockout_turn: turn_distribution(&ko(0)),
        second_knockout_turn: turn_distribution(&ko(1)),
        third_knockout_turn: turn_distribution(&ko(2)),
        per_turn,
        first_lethal_on_board_turn: turn_distribution(&first_lethal),
        commander_first_cast_turn: turn_distribution(
            &games
                .iter()
                .map(|g| g.commander_first_cast_turn)
                .collect::<Vec<_>>(),
        ),
        keep_seven_rate: per_game(mulligan_histogram.get(&0).copied().unwrap_or(0)),
        mean_mulligans: per_game(games.iter().map(|g| g.mulligans).sum()),
        mulligan_histogram,
        deck_out_rate: per_game(deck_outs),
        commander_casts_mean: per_game(casts),
        commander_recasts_mean: per_game(recasts),
        commander_recast_histogram: recast_histogram,
        commander_left_battlefield_mean: per_game(left),
        games_commander_left_battlefield_rate: per_game(games_left),
    }
}

/// Diagnostic only (`CIC_TURN_LOG=path` on `benchmark-goldfish` / `benchmark-planner`): one
/// tab-separated line per own turn of a game, for paired per-seed comparisons of the two
/// runtimes. Observation only; no effect on any result or hash.
pub(super) fn turn_log_lines(seed: u64, metrics: &GameMetrics) -> String {
    let mut out = String::new();
    for (index, turn) in metrics.turns.iter().enumerate() {
        let snapshot = turn.snapshot.unwrap_or_default();
        out.push_str(&format!(
            "{seed}\t{}\tland={}\tlands={}\tmana={}\tspent={}\tspells={}\tcmdr={}\tatk={}\tdmg={}\tpower={}\tdrawn={}\thand={}\tunafford={}\tdead={}\tlost={}\n",
            index + 1,
            u8::from(turn.land_played),
            snapshot.lands_on_battlefield,
            turn.mana_produced,
            turn.mana_spent_on_spells,
            turn.spells_cast,
            u8::from(turn.commander_on_battlefield),
            turn.attackers,
            turn.combat_damage,
            snapshot.board_power,
            snapshot.cards_drawn,
            turn.hand_end,
            turn.castable_unaffordable_end,
            turn.policy_dead_in_hand_end,
            snapshot.opponent_life_lost,
        ));
        if let Some(zones) = metrics.zone_log.get(index) {
            out.pop();
            out.push_str(&format!("\t{zones}\n"));
        }
    }
    out
}

/// Whether the diagnostic zone log is on (`CIC_ZONE_LOG` set; read once).
pub(super) fn zone_log_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("CIC_ZONE_LOG").is_some())
}

/// Diagnostic only: `player`'s permanents and hand by name (sorted), for the turn log.
/// Observation only; no effect on any result or hash.
pub(super) fn zone_line(
    game: &crate::game::GameState,
    player: crate::game::PlayerId,
    name: &dyn Fn(crate::game::CardInstanceId) -> Option<String>,
) -> String {
    let names = |cards: Vec<crate::game::CardInstanceId>| {
        let mut names: Vec<String> = cards
            .into_iter()
            .map(|card| name(card).unwrap_or_else(|| "?".into()))
            .collect();
        names.sort();
        names.join("|")
    };
    let battlefield = game
        .cards_in(crate::game::Zone::Battlefield)
        .iter()
        .copied()
        .filter(|card| {
            game.card(*card)
                .is_ok_and(|instance| instance.owner == player)
        })
        .collect();
    let hand = game.cards_in(crate::game::Zone::Hand(player)).to_vec();
    format!("bf={}\thand={}", names(battlefield), names(hand))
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

    #[test]
    fn deck_metrics_knockouts_carry_forward_and_lethal() {
        let snap = |drawn, lost, power, lethal| {
            Some(TurnSnapshot {
                cards_drawn: drawn,
                opponent_life_lost: lost,
                board_power: power,
                lethal_on_board: lethal,
                lands_on_battlefield: 1,
            })
        };
        let turn = |damage, land, snapshot| TurnMetrics {
            combat_damage: damage,
            mana_produced: 2,
            land_played: land,
            snapshot,
            ..TurnMetrics::default()
        };
        let games = vec![
            // Won on turn 2: knockouts on turns 2, 2, 2; lethal on board from turn 1.
            GameMetrics {
                turns: vec![
                    turn(10, true, snap(8, 10, 120, true)),
                    turn(110, false, snap(9, 120, 130, true)),
                ],
                knockout_turns: vec![2, 2, 2],
                commander_casts: 2,
                commander_on_battlefield_at_end: true,
                ..GameMetrics::default()
            },
            // Three turns, one knockout on turn 3, never lethal.
            GameMetrics {
                turns: vec![
                    turn(0, true, snap(8, 0, 0, false)),
                    turn(5, true, snap(9, 5, 5, false)),
                    turn(40, true, snap(10, 45, 5, false)),
                ],
                knockout_turns: vec![3],
                mulligans: 1,
                commander_casts: 1,
                ..GameMetrics::default()
            },
        ];
        let report = deck_metrics(&games, 1);
        assert_eq!(report.first_knockout_turn.histogram[&2], 1);
        assert_eq!(report.first_knockout_turn.histogram[&3], 1);
        assert!((report.first_knockout_turn.mean - 2.5).abs() < 1e-9);
        assert_eq!(report.second_knockout_turn.never, 1);
        assert!((report.third_knockout_turn.by_turn_rate[1] - 0.5).abs() < 1e-9);
        assert!((report.first_knockout_turn.by_turn_rate[0]).abs() < 1e-9);
        assert!((report.first_knockout_turn.by_turn_rate[2] - 1.0).abs() < 1e-9);
        // Turn 3: the won game carries its final 120 life lost / 120 combat damage forward.
        let third = &report.per_turn[2];
        assert_eq!(third.games_alive, 1);
        assert!((third.opponent_life_lost_cumulative.mean - 82.5).abs() < 1e-9);
        assert!((third.combat_damage_cumulative.mean - 82.5).abs() < 1e-9);
        assert!((third.board_power_live.mean - 5.0).abs() < 1e-9);
        assert!((third.lethal_on_board_rate_by_turn - 0.5).abs() < 1e-9);
        assert!((third.cards_drawn_cumulative.median - 9.5).abs() < 1e-9);
        assert!((report.per_turn[1].land_drop_hit_rate_live - 0.5).abs() < 1e-9);
        assert!((report.per_turn[1].mana_produced_cumulative.mean - 4.0).abs() < 1e-9);
        assert_eq!(report.first_lethal_on_board_turn.histogram[&1], 1);
        assert_eq!(report.first_lethal_on_board_turn.never, 1);
        assert!((report.keep_seven_rate - 0.5).abs() < 1e-9);
        assert!((report.deck_out_rate - 0.5).abs() < 1e-9);
        assert!((report.commander_recasts_mean - 0.5).abs() < 1e-9);
        // Game 1: 2 casts, on the battlefield at the end -> left once; game 2: cast once, gone.
        assert!((report.commander_left_battlefield_mean - 1.0).abs() < 1e-9);
        assert!((report.games_commander_left_battlefield_rate - 1.0).abs() < 1e-9);
    }
}
