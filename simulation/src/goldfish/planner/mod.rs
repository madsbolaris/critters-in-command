//! The engine-driven goldfish planner (rebuild, Dec 28, 2026; Mads's option 2).
//!
//! The old goldfish runtime (`goldfish.rs`) is its own rules interpreter on `game::GameState`.
//! This module plays full games on the **verified engine** (`engine::GameState`) instead: every
//! land play, mana activation, cast, resolution and combat damage is an engine call, and the
//! planner layer here only makes the player's choices (which land, which mana, which spell,
//! which search result, which attackers and defenders). Nothing here re-implements a card.
//!
//! Fail closed: `coverage` classifies every card of a deck before any game runs. A card whose
//! use needs an action or a resolution choice the planner does not drive is *unsupported*
//! and the benchmark refuses the deck (naming every gap); a card the planner deliberately
//! never uses is *held* only if the deck's policy lists it with a reason (`HELD_BY_POLICY`).
//! At run time, any engine error or unclassified resolution stops the benchmark with the
//! seed and card instead of being skipped.
//!
//! Determinism and seed purity: a game is a pure function of (deck, seed). The engine's
//! `DeterministicRng` is reseeded with the game seed and the cards are registered in deck
//! order exactly like `goldfish::prepare_game`, so the shuffled library and the opening hands
//! (the same `london_mulligan` and opening-hand model) are identical to the old runtime's for
//! every seed: before/after deltas are paired per seed.
//!
//! Approximations of this planner are listed in `reports/shortcut-audit.md` ("Planner (engine
//! rebuild)" section), each with its location, direction and removal cost.

mod activations;
mod assault;
mod assign;
mod baylen;
mod cast_order;
mod census;
mod checkpoint;
mod choices;
pub mod coverage;
mod cube;
mod discover;
pub mod duel;
mod effects;
mod equip;
mod finale;
mod forge;
mod haste;
mod land_policy;
mod mana;
mod modal;
mod random;
mod ring;
mod rings;
mod saga;
mod tokens;
mod trickery;
mod xtokens;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::metrics::{self, GameMetrics, TurnMetrics, TurnSnapshot};
use super::{GoldfishOutcome, GoldfishOutcomeCounts, GoldfishResult};
use crate::engine::{self, ColoredMana, EngineError, GameState};
use crate::game::{self, CardInstanceId, EntryChoice, LibrarySearchChoice};
use crate::importer::CompiledDeck;
use crate::ir::{
    AbilityKind, CardDefinition, CardFace, CardType, Effect, ManaSymbol, OtherFace, TriggerEvent,
};

use effects::ChoiceKind;
use mana::{ManaOption, Need};

/// The planner's player (seat 0); seats 1-3 are the passive opponents.
pub(super) const ME: usize = 0;
const SEATS: usize = 4;
const STARTING_LIFE: i32 = 40;
const MAX_HAND_SIZE: usize = 7;
/// Bound on stack resolutions and main-phase actions per step: a game that exceeds it is an
/// engine or planner loop and fails instead of spinning.
const ACTION_LIMIT: usize = 500;

#[derive(Clone, Debug, Serialize)]
pub struct PlannerBenchmark {
    pub engine: &'static str,
    /// Only valid games contribute to metrics and the result hash.
    pub games: usize,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub failed_seeds: BTreeMap<u64, String>,
    pub max_turns: u8,
    pub elapsed_ms: u128,
    pub games_per_second: f64,
    pub median_game_ns: u128,
    pub p95_game_ns: u128,
    pub completed_games: usize,
    pub outcome_counts: GoldfishOutcomeCounts,
    pub turn_histogram: BTreeMap<u8, usize>,
    pub mean_own_turns: f64,
    pub median_own_turns: u8,
    pub p95_own_turns: u8,
    pub result_sha256: String,
    /// Cards the deck policy holds by design (`coverage::HELD_BY_POLICY`), with the reason.
    pub held_by_policy: BTreeMap<String, String>,
    /// Knockout, pressure, resource and resilience metrics (observation only).
    pub deck_metrics: super::DeckMetrics,
}

/// Run `games` passive-goldfish games of the compiled deck on the verified engine (seeds
/// 1..=games). Refuses the deck if `coverage` finds any unsupported card.
pub fn benchmark_planner(
    compiled_deck: &Path,
    commander_name: &str,
    games: usize,
    max_turns: u8,
) -> Result<PlannerBenchmark> {
    benchmark_planner_report(compiled_deck, commander_name, games, max_turns, false)
}

// P59: only the audited Harvestrite Host stacks qualify, never other errors on these seeds.
fn known_p59(commander: &str, seed: u64, error: &anyhow::Error) -> bool {
    let waiting = match seed {
        2048 => 398,
        4904 => 155,
        8291 => 85,
        _ => return false,
    };
    commander == "Baylen, the Haymaker"
        && error.to_string()
            == format!(
                "stack resolution exceeded 500 objects; still on the stack: {{\"ability of Harvestrite Host\": {waiting}}}"
            )
}

pub fn benchmark_planner_report(
    compiled_deck: &Path,
    commander_name: &str,
    games: usize,
    max_turns: u8,
    report_p59: bool,
) -> Result<PlannerBenchmark> {
    super::validate_benchmark_request(games, max_turns)?;
    let PlannerDeck {
        definitions,
        commander_index,
        held,
    } = load_planner_deck(compiled_deck, commander_name)?;
    let checkpoint = checkpoint::Checkpoint::from_env(compiled_deck, commander_name, max_turns)?;
    let started = Instant::now();
    let mut durations = Vec::with_capacity(games);
    let mut hasher = Sha256::new();
    let mut results = Vec::with_capacity(games);
    let mut game_metrics = Vec::with_capacity(games);
    let mut failed_seeds = BTreeMap::new();
    // Paired before/after diagnostic, the same format as the old runtime's: `CIC_GAME_LOG=path`
    // writes one `seed<TAB>outcome<TAB>own_turns` line per game (no effect on the hash).
    let game_log_path = std::env::var("CIC_GAME_LOG").ok();
    let mut game_log = String::new();
    let turn_log_path = std::env::var("CIC_TURN_LOG").ok();
    let mut turn_log = String::new();
    for (seed, outcome, duration) in simulate_seeds(
        &definitions,
        commander_index,
        games,
        max_turns,
        checkpoint.as_ref(),
    ) {
        if report_p59
            && let Err(error) = &outcome
            && known_p59(commander_name, seed, error)
        {
            failed_seeds.insert(seed, error.to_string());
            continue;
        }
        let (result, metrics) = outcome.with_context(|| format!("planner game seed {seed}"))?;
        if game_log_path.is_some() {
            game_log.push_str(&format!("{seed}\t{:?}\t{}\n", result.outcome, result.turns));
        }
        if turn_log_path.is_some() {
            turn_log.push_str(&super::metrics::turn_log_lines(seed, &metrics));
        }
        durations.push(duration);
        hasher.update(serde_json::to_vec(&result)?);
        results.push(result);
        game_metrics.push(metrics);
    }
    let elapsed = started.elapsed();
    let games = results.len();
    if games == 0 {
        bail!("no valid planner games; failed seeds: {failed_seeds:?}");
    }
    if let Some(path) = &game_log_path {
        fs::write(path, &game_log).with_context(|| format!("write {path}"))?;
    }
    if let Some(path) = &turn_log_path {
        fs::write(path, &turn_log).with_context(|| format!("write {path}"))?;
    }
    if let Ok(path) = std::env::var("CIC_BAYLEN_CENSUS") {
        fs::write(&path, census::take_lines()).with_context(|| format!("write {path}"))?;
    }
    durations.sort_unstable();
    let aggregation = super::aggregate_results(&results)?;
    let finished: Vec<u8> = results
        .iter()
        .filter(|result| result.outcome != GoldfishOutcome::TurnLimit)
        .map(|result| result.turns)
        .collect();
    let deck_metrics =
        metrics::deck_metrics(&game_metrics, aggregation.outcome_counts.empty_library);
    Ok(PlannerBenchmark {
        engine: "verified engine (engine::GameState) + planner",
        games,
        failed_seeds,
        max_turns,
        elapsed_ms: elapsed.as_millis(),
        games_per_second: games as f64 / elapsed.as_secs_f64(),
        median_game_ns: percentile(&durations, 50).as_nanos(),
        p95_game_ns: percentile(&durations, 95).as_nanos(),
        completed_games: aggregation.completed_games,
        outcome_counts: aggregation.outcome_counts,
        turn_histogram: aggregation.turn_histogram,
        mean_own_turns: if finished.is_empty() {
            0.0
        } else {
            finished.iter().map(|turn| f64::from(*turn)).sum::<f64>() / finished.len() as f64
        },
        median_own_turns: aggregation.median_own_turns,
        p95_own_turns: aggregation.p95_own_turns,
        result_sha256: format!("{:x}", hasher.finalize()),
        held_by_policy: held,
        deck_metrics,
    })
}

/// The compiled deck's definitions (deck order) and the commander's index, refusing a deck
/// with unsupported cards or any card the planner does not drive (fail closed).
pub(super) fn load_planner_deck(compiled_deck: &Path, commander_name: &str) -> Result<PlannerDeck> {
    let deck: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(compiled_deck)
            .with_context(|| format!("read {}", compiled_deck.display()))?,
    )?;
    if deck.unsupported_cards != 0 {
        bail!(
            "compiled deck has {} unsupported cards; refusing success-shaped simulation",
            deck.unsupported_cards
        );
    }
    super::validate_compiled_deck_metadata(&deck)?;
    let definitions = super::expand_deck(&deck)?;
    let commander_index = super::resolve_commander_index(&deck, commander_name)?;
    let report = coverage::coverage(&definitions, commander_index);
    if !report.unsupported.is_empty() {
        bail!(
            "planner refuses the deck: {} of {} distinct cards need actions or choices the \
             planner does not drive (fail closed):\n{}",
            report.unsupported.len(),
            report.cards.len(),
            report
                .unsupported
                .iter()
                .map(|(name, reasons)| format!("  {name}: {}", reasons.join("; ")))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    Ok(PlannerDeck {
        definitions,
        commander_index,
        held: report.held,
    })
}

/// A compiled deck the planner drives (`load_planner_deck`).
pub(super) struct PlannerDeck {
    pub definitions: Vec<CardDefinition>,
    pub commander_index: usize,
    /// Cards the deck policy holds by design (`coverage::HELD_BY_POLICY`), with the reason.
    pub held: BTreeMap<String, String>,
}

/// Diagnostic only (`cic-sim planner-failures`): every seed in 1..=games whose game stops
/// fail-closed, with its error chain, counted by first error line. No benchmark numbers.
#[derive(Clone, Debug, Serialize)]
pub struct PlannerFailures {
    pub games: usize,
    pub failed_games: usize,
    pub by_error: BTreeMap<String, Vec<u64>>,
}

pub fn planner_failures(
    compiled_deck: &Path,
    commander_name: &str,
    games: usize,
    max_turns: u8,
) -> Result<PlannerFailures> {
    let deck: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(compiled_deck)
            .with_context(|| format!("read {}", compiled_deck.display()))?,
    )?;
    super::validate_benchmark_request(games, max_turns)?;
    super::validate_compiled_deck_metadata(&deck)?;
    let definitions = super::expand_deck(&deck)?;
    let commander_index = super::resolve_commander_index(&deck, commander_name)?;
    let report = coverage::coverage(&definitions, commander_index);
    if !report.unsupported.is_empty() {
        bail!(
            "planner refuses the deck: {} unsupported cards",
            report.unsupported.len()
        );
    }
    let mut by_error: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for (seed, outcome, _) in simulate_seeds(&definitions, commander_index, games, max_turns, None)
    {
        if let Err(error) = outcome {
            by_error.entry(format!("{error:#}")).or_default().push(seed);
        }
    }
    Ok(PlannerFailures {
        games,
        failed_games: by_error.values().map(Vec::len).sum(),
        by_error,
    })
}

/// Diagnostic (`planner-seeds`): the listed seeds' games, each with its result and the
/// `CIC_TURN_LOG`-format turn lines, for paired per-seed tracing. No benchmark numbers.
pub fn planner_seeds(
    compiled_deck: &Path,
    commander_name: &str,
    seeds: &[u64],
    max_turns: u8,
) -> Result<Vec<(GoldfishResult, String)>> {
    let deck = load_planner_deck(compiled_deck, commander_name)?;
    let mut games = Vec::with_capacity(seeds.len());
    for seed in seeds {
        let (result, metrics) = simulate(&deck.definitions, deck.commander_index, *seed, max_turns)
            .with_context(|| format!("planner game seed {seed}"))?;
        games.push((result, super::metrics::turn_log_lines(*seed, &metrics)));
    }
    Ok(games)
}

/// The planner coverage (`coverage::coverage`) of a compiled deck file.
pub fn coverage_of_compiled_deck(
    compiled_deck: &Path,
    commander_name: &str,
) -> Result<coverage::CoverageReport> {
    let deck: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(compiled_deck)
            .with_context(|| format!("read {}", compiled_deck.display()))?,
    )?;
    let definitions = super::expand_deck(&deck)?;
    let commander_index = super::resolve_commander_index(&deck, commander_name)?;
    Ok(coverage::coverage(&definitions, commander_index))
}

type SeedOutcome = (u64, Result<(GoldfishResult, GameMetrics)>, Duration);

/// Seeds 1..=games, each a pure function of (deck, seed), played on worker threads
/// (`CIC_THREADS`, default the available parallelism) and returned in seed order, so every
/// result, hash and metric is identical to a serial run; only the wall clock changes.
/// With a `checkpoint`, seeds stored by an earlier run are loaded instead of replayed and
/// every newly finished seed is stored (`checkpoint`: resumable long runs).
fn simulate_seeds(
    definitions: &[CardDefinition],
    commander_index: usize,
    games: usize,
    max_turns: u8,
    checkpoint: Option<&checkpoint::Checkpoint>,
) -> Vec<SeedOutcome> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let threads = std::env::var("CIC_THREADS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or_else(|| {
            std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
        })
        .clamp(1, games.max(1));
    // Paired A/B on fresh seeds (as the old runtime's): `CIC_SEED_OFFSET=n` plays seeds
    // n+1..n+games. Unset: seeds 1..games.
    let seed_offset: u64 = std::env::var("CIC_SEED_OFFSET")
        .ok()
        .map_or(0, |value| value.parse().expect("CIC_SEED_OFFSET"));
    let next = AtomicUsize::new(0);
    let mut outcomes: Vec<SeedOutcome> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut local = Vec::new();
                    loop {
                        let game_number = next.fetch_add(1, Ordering::Relaxed);
                        if game_number >= games {
                            break;
                        }
                        let seed = seed_offset + game_number as u64 + 1;
                        if let Some(stored) = checkpoint.map(|store| store.load(seed)) {
                            match stored {
                                Ok(Some((result, metrics, duration))) => {
                                    local.push((seed, Ok((result, metrics)), duration));
                                    continue;
                                }
                                Ok(None) => {}
                                Err(error) => {
                                    local.push((seed, Err(error), Duration::ZERO));
                                    continue;
                                }
                            }
                        }
                        let started = Instant::now();
                        let mut outcome = simulate(definitions, commander_index, seed, max_turns);
                        let duration = started.elapsed();
                        if let (Some(store), Ok((result, metrics))) = (checkpoint, &outcome)
                            && let Err(error) = store.store(result, metrics, duration)
                        {
                            outcome = Err(error);
                        }
                        local.push((seed, outcome, duration));
                    }
                    local
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| match worker.join() {
                Ok(local) => local,
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    });
    outcomes.sort_unstable_by_key(|(seed, _, _)| *seed);
    outcomes
}

fn percentile(values: &[Duration], percentile: usize) -> Duration {
    if values.is_empty() {
        return Duration::ZERO;
    }
    values[(values.len() - 1) * percentile / 100]
}

/// One game: setup, mulligan, then own turns until the opponents are defeated, the planner's
/// player loses, or `max_turns` own turns were played.
pub(super) fn simulate(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    max_turns: u8,
) -> Result<(GoldfishResult, GameMetrics)> {
    let mut game = Planner::new(deck, commander_index, seed)?;
    game.play(max_turns)?;
    game.finish_metrics()?;
    game.census_finish();
    let result = GoldfishResult {
        seed,
        turns: game.turns_played,
        outcome: game.outcome,
        cards_drawn: game.drawn(),
        permanents_cast: game.permanents_cast,
        cards_remaining: game
            .state
            .game
            .cards_in(game::Zone::Library(player_id(game.me)))
            .len(),
    };
    Ok((result, game.metrics))
}

fn player_id(player: usize) -> game::PlayerId {
    game::PlayerId::new(player as u32)
}

fn engine_error(error: EngineError) -> anyhow::Error {
    anyhow!("engine: {error:?}")
}

/// A game in progress.
pub(super) struct Planner {
    /// The planner's seat (`ME` in goldfish games; either seat in a head-to-head game).
    pub(super) me: usize,
    pub state: GameState,
    commander: CardInstanceId,
    turns_played: u8,
    /// Own draws through the last finished turn (opening seven included).
    cards_drawn: usize,
    /// Entries of this turn's `drawn_this_turn` not to count (mulligan redraws before turn 1).
    drawn_base: usize,
    /// The answer kept queued for "as this enters, choose a creature type" (P46): the
    /// commander's first creature type; `None` when no card in the deck asks.
    type_answer: Option<crate::ir::Subtype>,
    /// A modal entry mode queued at resolution (P14) for an entry that is not a hand cast;
    /// dropped at the next resolution step if no trigger used it.
    entry_mode_queued: bool,
    permanents_cast: usize,
    outcome: GoldfishOutcome,
    metrics: GameMetrics,
    /// Commander colors (its mana cost's colors), for commander-identity mana and demand.
    commander_colors: Vec<ColoredMana>,
    /// The card the next library search selects (`activations`: a tutor activation chose
    /// its card before paying), overriding `search_choice`.
    forced_search: Option<CardInstanceId>,
    /// Policy activations made this game, by card name (`activate_policy_ability`).
    pub(super) policy_activations: std::collections::BTreeMap<String, u32>,
    /// Aggravated Assault was activated in the current main phase (P32).
    assault_used_this_phase: bool,
    /// The pick for the random tutor being resolved (`random::cast_random_tutor`).
    random_tutor: Option<random::RandomTutorPick>,
    /// Finale of Devastation casts this game: [pump, tutor] (`finale::cast_finale`).
    pub(super) finale_casts: [u32; 2],
    /// Discover hits cast without paying their mana cost this game (`discover`).
    pub(super) discover_free_casts: u32,
    /// Attackers that gained first strike or double strike between their declaration and
    /// combat damage this game (P58: a declare-attackers trigger such as Cosmic Cube casting
    /// Akroma's Memorial).
    pub(super) first_strike_granted_in_combat: u32,
    /// X token makers cast this game and their summed X (`xtokens`).
    pub(super) x_token_casts: u32,
    pub(super) x_token_x_total: u32,
    /// Chord of Calling casts this game (`finale::cast_chord`).
    pub(super) chord_casts: u32,
    /// Warren Warleader modes chosen this game: [token, pump] (`baylen`, P49).
    pub(super) warleader_modes: [u32; 2],
    /// Skullclamp kills this game (P50) and Class level-ups (P51).
    pub(super) clamp_kills: u32,
    pub(super) level_ups: u32,
    /// The deck has a targeted trigger answered by the standing ranking (P48).
    ranked_triggers: bool,
    /// A head-to-head game (`duel`): the defending seat declares blockers (`duel::blocks`)
    /// and attacks hold back creatures that would only die to a block (`duel::attack_filter`).
    pub(super) duel: bool,
    /// Skip the next draw step (the first player of a two-player game, CR 103.8c; `duel`).
    pub(super) skip_next_draw: bool,
    /// The other seat's planner in a head-to-head game while this seat holds the game state
    /// (`duel`); it resolves the stack objects its seat controls.
    pub(super) partner: Option<Box<Planner>>,
    /// This turn's head-to-head counters (`duel`).
    pub(super) duel_stats: duel::DuelTurnStats,
    /// Own permanents tapped right after this turn's untap step (instrumentation only:
    /// `potential_attackers_tapped`, as the old runtime's `tapped_controlled_permanents`).
    tapped_at_turn_start: BTreeSet<engine::ObjectId>,
    /// The tap-tokens census (`CIC_BAYLEN_CENSUS`, diagnostic only), one entry per own turn.
    census: Option<Vec<census::Turn>>,
    census_seed: u64,
    /// The tap-tokens policy (`CIC_PLANNER_TOKENS`; tests may replace it).
    tokens_policy: tokens::TokensPolicy,
}

impl Planner {
    /// The game for `seed`: four seats at 40 life, the deck registered in deck order (the
    /// commander in the command zone), the library shuffled and the opening hand chosen with
    /// the same `london_mulligan` as the old runtime (identical hands for identical seeds).
    pub fn new(deck: &[CardDefinition], commander_index: usize, seed: u64) -> Result<Self> {
        let mut state = GameState::new(SEATS);
        state.game.rng = game::DeterministicRng::new(seed);
        let mut planner = Self::seat(state, deck, commander_index, ME)?;
        if census::enabled() {
            planner.census = Some(Vec::new());
            planner.census_seed = seed;
        }
        Ok(planner)
    }

    /// Register `deck` for seat `me` in `state` (other seats may already hold their decks: a
    /// head-to-head game, `duel`), shuffle its library and take its opening hand with the
    /// seat-generic `london_mulligan_for`. The turn is set to turn 1 with `me` active; a
    /// head-to-head driver resets it once every seat is registered.
    pub(super) fn seat(
        mut state: GameState,
        deck: &[CardDefinition],
        commander_index: usize,
        me: usize,
    ) -> Result<Self> {
        if commander_index >= deck.len() {
            bail!("commander index {commander_index} is outside the deck");
        }
        let mut commander = None;
        for (index, definition) in deck.iter().enumerate() {
            let is_commander = index == commander_index;
            let zone = if is_commander {
                game::Zone::Command(player_id(me))
            } else {
                game::Zone::Library(player_id(me))
            };
            let card = state
                .register_card_with_commander(definition.clone(), me, zone, is_commander)
                .map_err(engine_error)?;
            if is_commander {
                commander = Some(card);
            }
        }
        let commander = commander.context("commander missing after registration")?;
        let commander_colors: Vec<ColoredMana> = {
            let mut colors = Vec::new();
            for symbol in &deck[commander_index].mana_cost {
                if let Ok(color) = ColoredMana::try_from(*symbol)
                    && color != ColoredMana::Colorless
                    && !colors.contains(&color)
                {
                    colors.push(color);
                }
            }
            colors
        };
        state.players[me].commander_colors = commander_colors.clone();
        state
            .game
            .shuffle_library(player_id(me))
            .map_err(|error| anyhow!("{error:?}"))?;
        let opening =
            super::london_mulligan_for(player_id(me), &mut state.game, &state.definitions)?;
        state.sync_zone_counts().map_err(engine_error)?;
        state.game.turn.number = 1;
        state.game.turn.active_player = player_id(me);
        // This seat's mulligan draws only (another seat's opening draws are not its own).
        let drawn_base = state
            .game
            .drawn_this_turn()
            .iter()
            .filter(|card| {
                state
                    .game
                    .card(**card)
                    .is_ok_and(|instance| instance.owner == player_id(me))
            })
            .count();
        let type_answer = if deck.iter().any(|definition| {
            definition
                .abilities
                .iter()
                .any(|ability| ability.effects == [Effect::ChooseCreatureTypeAsEnters])
        }) {
            Some(
                deck[commander_index]
                    .subtypes
                    .iter()
                    .find(|subtype| crate::ir::creature_type_key(subtype).is_some())
                    .cloned()
                    .context("commander has no creature type to choose (P46)")?,
            )
        } else {
            None
        };
        let ranked_triggers = deck.iter().any(|definition| {
            definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Triggered && baylen::ranked_trigger(ability)
            })
        });
        Ok(Self {
            me,
            state,
            commander,
            turns_played: 0,
            cards_drawn: opening.cards_drawn,
            drawn_base,
            type_answer,
            entry_mode_queued: false,
            permanents_cast: 0,
            outcome: GoldfishOutcome::TurnLimit,
            metrics: GameMetrics {
                mulligans: opening.mulligans_taken,
                ..GameMetrics::default()
            },
            commander_colors,
            forced_search: None,
            policy_activations: std::collections::BTreeMap::new(),
            assault_used_this_phase: false,
            random_tutor: None,
            finale_casts: [0; 2],
            discover_free_casts: 0,
            first_strike_granted_in_combat: 0,
            x_token_casts: 0,
            x_token_x_total: 0,
            chord_casts: 0,
            warleader_modes: [0; 2],
            clamp_kills: 0,
            level_ups: 0,
            ranked_triggers,
            duel: false,
            skip_next_draw: false,
            partner: None,
            duel_stats: duel::DuelTurnStats::default(),
            tapped_at_turn_start: BTreeSet::new(),
            census: None,
            census_seed: 0,
            tokens_policy: *tokens::policy(),
        })
    }

    fn eliminated(&self, player: usize) -> Result<bool> {
        Ok(self
            .state
            .game
            .player(player_id(player))
            .map_err(|error| anyhow!("{error:?}"))?
            .eliminated)
    }

    /// Every other seat, in seat order.
    fn opponents(&self) -> Vec<usize> {
        (0..self.state.players.len())
            .filter(|seat| *seat != self.me)
            .collect()
    }

    fn living_opponents(&self) -> Result<Vec<usize>> {
        let mut living = Vec::new();
        for opponent in self.opponents() {
            if !self.eliminated(opponent)? {
                living.push(opponent);
            }
        }
        Ok(living)
    }

    fn over(&self) -> bool {
        self.outcome != GoldfishOutcome::TurnLimit
    }

    /// State-based player losses (`engine::check_player_losses`), then the game result.
    fn check_losses(&mut self) -> Result<()> {
        let lost = self.state.check_player_losses().map_err(engine_error)?;
        if lost.contains(&self.me) {
            self.outcome = if self.state.players[self.me].attempted_empty_draw
                && self.state.players[self.me].life > 0
            {
                GoldfishOutcome::EmptyLibrary
            } else {
                GoldfishOutcome::DeckPlayerDefeated
            };
        } else if self.living_opponents()?.is_empty() {
            self.outcome = GoldfishOutcome::OpponentsDefeated;
        }
        Ok(())
    }

    fn set_step(&mut self, phase: game::Phase, step: game::Step) -> Result<()> {
        let lost = self.state.empty_mana_pools().map_err(engine_error)?;
        if let Some(turn) = self.metrics.current() {
            turn.mana_floating_lost += lost[self.me];
        }
        self.state.game.turn.phase = phase;
        self.state.game.turn.step = step;
        Ok(())
    }

    fn play(&mut self, max_turns: u8) -> Result<()> {
        for _ in 0..max_turns {
            self.observe_knockouts();
            self.turns_played += 1;
            self.metrics.turns.push(TurnMetrics::default());
            self.own_turn()?;
            if self.over() {
                return Ok(());
            }
            self.record_turn_end()?;
            self.cleanup()?;
            self.end_turn();
            self.opponent_turns()?;
            if self.over() {
                return Ok(());
            }
        }
        Ok(())
    }

    /// Own draws so far: finished turns plus this turn's (`Game::drawn_this_turn`, every
    /// card drawn by any effect or the draw step).
    pub(super) fn drawn(&self) -> usize {
        let this_turn = self
            .state
            .game
            .drawn_this_turn()
            .iter()
            .filter(|card| {
                self.state
                    .game
                    .card(**card)
                    .is_ok_and(|instance| instance.owner == player_id(self.me))
            })
            .count();
        self.cards_drawn + this_turn.saturating_sub(self.drawn_base)
    }

    /// End the turn on the engine, first banking this turn's draws.
    fn end_turn(&mut self) {
        self.cards_drawn = self.drawn();
        self.drawn_base = 0;
        self.state.end_turn();
    }

    fn own_turn(&mut self) -> Result<()> {
        self.own_turn_start()?;
        if self.over() {
            return Ok(());
        }
        self.own_turn_rest()
    }

    /// Untap and upkeep of the planner's own turn (a head-to-head driver gives the other seat
    /// its instant-speed window here, `duel`).
    pub(super) fn own_turn_start(&mut self) -> Result<()> {
        if self.state.active_player != self.me {
            bail!(
                "own turn started with seat {} active",
                self.state.active_player
            );
        }
        // Untap, upkeep, draw (the first player draws on turn 1 in multiplayer Commander,
        // CR 103.8c applies only to two-player games).
        self.set_step(game::Phase::Beginning, game::Step::Untap)?;
        self.state.perform_untap_step().map_err(engine_error)?;
        self.tapped_at_turn_start = self
            .state
            .permanents
            .iter()
            .filter(|(_, permanent)| permanent.controller == self.me && permanent.tapped)
            .map(|(id, _)| *id)
            .collect();
        self.set_step(game::Phase::Beginning, game::Step::Upkeep)?;
        self.state
            .begin_step(TriggerEvent::Upkeep)
            .map_err(engine_error)?;
        self.resolve_stack()
    }

    /// Instrumentation (old runtime `record_tapped_potential_attackers`): own creatures with
    /// positive power, not summoning sick (or with haste), that were untapped after the untap
    /// step and are tapped when the first combat begins (tapped for mana or a cost).
    fn record_tapped_potential_attackers(&mut self) -> Result<()> {
        let sources = self.state.registered_sources();
        let mut count = 0u32;
        for (id, permanent) in &self.state.permanents {
            if permanent.controller != self.me
                || !permanent.tapped
                || self.tapped_at_turn_start.contains(id)
            {
                continue;
            }
            let Ok(characteristics) = self.state.characteristics_for(&sources, *id) else {
                continue;
            };
            if characteristics.card_types.contains(&CardType::Creature)
                && characteristics.power > 0
                && (!permanent.summoning_sick || characteristics.haste)
            {
                count += 1;
            }
        }
        drop(sources);
        if let Some(turn) = self.metrics.current() {
            turn.potential_attackers_tapped = count;
        }
        Ok(())
    }

    /// Draw step through the end step of the planner's own turn.
    pub(super) fn own_turn_rest(&mut self) -> Result<()> {
        self.set_step(game::Phase::Beginning, game::Step::Draw)?;
        if self.skip_next_draw {
            self.skip_next_draw = false;
        } else {
            self.state.begin_draw_step().map_err(engine_error)?;
        }
        self.check_losses()?;
        if self.over() {
            return Ok(());
        }
        self.resolve_stack()?;
        if self.over() {
            return Ok(());
        }
        self.set_step(game::Phase::PrecombatMain, game::Step::Main)?;
        self.state
            .begin_step(TriggerEvent::BeginningOfFirstMain)
            .map_err(engine_error)?;
        self.resolve_stack()?;
        if self.over() {
            return Ok(());
        }
        self.main_phase()?;
        if self.over() {
            return Ok(());
        }
        self.combat()?;
        if self.over() {
            return Ok(());
        }
        self.set_step(game::Phase::PostcombatMain, game::Step::Main)?;
        self.main_phase()?;
        if self.over() {
            return Ok(());
        }
        // Additional combat-and-main pairs (Aggravated Assault, P32), in order.
        while self.state.game.turn.additional_combat_main_pairs > 0 {
            self.state.game.turn.additional_combat_main_pairs -= 1;
            self.combat()?;
            if self.over() {
                return Ok(());
            }
            self.set_step(game::Phase::PostcombatMain, game::Step::Main)?;
            self.main_phase()?;
            if self.over() {
                return Ok(());
            }
        }
        self.set_step(game::Phase::Ending, game::Step::End)?;
        Ok(())
    }

    /// The passive opponents' turns (shortcut-audit P1): they untap, take no draw (they have
    /// no libraries), do nothing, and their beginning-of-step triggers (none of the deck's own
    /// cards trigger there yet) are resolved.
    fn opponent_turns(&mut self) -> Result<()> {
        let mut guard = 0;
        while self.state.active_player != self.me {
            guard += 1;
            if guard > SEATS {
                bail!("turn order did not return to the planner's seat");
            }
            self.set_step(game::Phase::Beginning, game::Step::Untap)?;
            self.state.perform_untap_step().map_err(engine_error)?;
            self.set_step(game::Phase::Beginning, game::Step::Upkeep)?;
            self.state
                .begin_step(TriggerEvent::Upkeep)
                .map_err(engine_error)?;
            self.resolve_stack()?;
            if self.over() {
                return Ok(());
            }
            // The planner's instant-speed window in an opponent's turn (P30).
            self.opponent_window()?;
            if self.over() {
                return Ok(());
            }
            self.set_step(game::Phase::PrecombatMain, game::Step::Main)?;
            self.state
                .begin_step(TriggerEvent::BeginningOfFirstMain)
                .map_err(engine_error)?;
            self.resolve_stack()?;
            if self.over() {
                return Ok(());
            }
            self.set_step(game::Phase::Ending, game::Step::End)?;
            self.end_turn();
        }
        Ok(())
    }

    /// Exiled cards the planner may play this turn (Jeska's Will, Bonehoard Dracosaur; P29),
    /// in exile order.
    fn exile_playable(&self, state: &GameState) -> Result<Vec<CardInstanceId>> {
        let mut cards = Vec::new();
        for card in state.game.cards_in(game::Zone::Exile) {
            if state
                .game
                .may_play_from_exile(*card, player_id(self.me))
                .map_err(|error| anyhow!("{error:?}"))?
            {
                cards.push(*card);
            }
        }
        Ok(cards)
    }

    /// Etali's casts (P42, old runtime `etali_saga`): of the nonland card each player's exile
    /// reaches, cast every one the planner would free-cast (`discover::free_castable`), in turn
    /// order. Passive opponents have no libraries (P1), so only the planner's own library is
    /// exiled from: **slower** than a real table. The planner reads its library top only as
    /// far as the engine exiles.
    fn etali_cast(&self) -> Result<Vec<CardInstanceId>> {
        let mut cast = Vec::new();
        for card in self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .iter()
            .rev()
        {
            let definition = self.definition(*card)?;
            if definition.card_types.contains(&CardType::Land) {
                continue;
            }
            if discover::free_castable(definition) {
                cast.push(*card);
            }
            break;
        }
        Ok(cast)
    }

    fn hand(&self) -> Vec<CardInstanceId> {
        self.state
            .game
            .cards_in(game::Zone::Hand(player_id(self.me)))
            .to_vec()
    }

    fn definition(&self, card: CardInstanceId) -> Result<&CardDefinition> {
        self.state
            .definitions
            .get(&card)
            .context("card without definition")
    }

    // ----------------------------------------------------------------------------------
    // Main phase
    // ----------------------------------------------------------------------------------

    fn main_phase(&mut self) -> Result<()> {
        self.assault_used_this_phase = false;
        for _ in 0..ACTION_LIMIT {
            if self.over() {
                return Ok(());
            }
            // P54: once the creatures that could attack are lethal against the passive
            // opponents, the precombat main phase ends and the planner attacks. More precombat
            // casts cannot win sooner, and their draw triggers (Garruk's Uprising, Vaultborn
            // Tyrant) could empty the library and lose the game before combat.
            if self.lethal_first()? {
                return Ok(());
            }
            if self.activate_forge_exile()?
                || self.activate_assault()?
                || self.play_land()?
                || self.activate_fetch()?
                || self.cast_finale(finale::FinaleMode::Pump)?
                || self.cast_next()?
                || self.cast_random_tutor()?
                || self.cast_finale(finale::FinaleMode::Tutor)?
                || self.cast_chord()?
                || self.cast_x_token_card()?
                || self.cast_last_resort()?
                || self.activate_policy_ability()?
                || self.cast_common_good()?
                || self.activate_level_up()?
                || self.activate_clamp()?
                || self.activate_equip()?
                || self.activate_fountain()?
                || self.activate_tap_tokens()?
                || self.cast_trickery_flip()?
                || self.activate_haste_for_lethal()?
                || self.activate_token_maker()?
            {
                continue;
            }
            return Ok(());
        }
        bail!("main phase exceeded {ACTION_LIMIT} actions")
    }

    /// Colors the nonland cards in hand and the commander (if in the command zone) need,
    /// with how many symbols of each (policy input for lands, searches and mana).
    fn color_demand(&self) -> Result<BTreeMap<ColoredMana, u32>> {
        let mut demand = BTreeMap::new();
        let mut cards = self.hand();
        if self.state.game.zone_of(self.commander) == Ok(game::Zone::Command(player_id(self.me))) {
            cards.push(self.commander);
        }
        for card in cards {
            let definition = self.definition(card)?;
            if definition.card_types.contains(&CardType::Land) {
                continue;
            }
            for symbol in &definition.mana_cost {
                match symbol {
                    ManaSymbol::HybridGreenWhite => {
                        *demand.entry(ColoredMana::Green).or_default() += 1;
                    }
                    other => {
                        if let Ok(color) = ColoredMana::try_from(*other)
                            && color != ColoredMana::Colorless
                        {
                            *demand.entry(color).or_default() += 1;
                        }
                    }
                }
            }
        }
        Ok(demand)
    }

    /// Colors `definition`'s mana abilities can make (read from the IR, a policy estimate
    /// for choosing lands; payment itself is always probed on the engine).
    fn producible_colors(&self, definition: &CardDefinition) -> Vec<ColoredMana> {
        let mut colors = Vec::new();
        for ability in &definition.abilities {
            if ability.kind != AbilityKind::Mana {
                continue;
            }
            for effect in &ability.effects {
                match effect {
                    Effect::AddMana { mana, .. } => {
                        if let Ok(color) = ColoredMana::try_from(*mana) {
                            colors.push(color);
                        }
                    }
                    Effect::AddManaChoice { choices, .. } => {
                        for mana in choices {
                            if let Ok(color) = ColoredMana::try_from(*mana) {
                                colors.push(color);
                            }
                        }
                    }
                    Effect::AddManaAnyColor { .. }
                    | Effect::AddConditionalManaAnyColor { .. }
                    | Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce => {
                        colors.extend([
                            ColoredMana::White,
                            ColoredMana::Blue,
                            ColoredMana::Black,
                            ColoredMana::Red,
                            ColoredMana::Green,
                        ]);
                    }
                    Effect::AddManaCommanderIdentity { .. } => {
                        colors.extend(self.commander_colors.iter().copied());
                    }
                    _ => {}
                }
            }
        }
        colors.sort_unstable();
        colors.dedup();
        colors
    }

    /// Colors the battlefield's mana sources can make.
    fn battlefield_colors(&self) -> Result<Vec<ColoredMana>> {
        let mut colors = Vec::new();
        for card in self.state.game.cards_in(game::Zone::Battlefield) {
            if self
                .state
                .game
                .object(*card)
                .map_err(|error| anyhow!("{error:?}"))?
                .controller
                != player_id(self.me)
            {
                continue;
            }
            colors.extend(self.producible_colors(self.definition(*card)?));
        }
        colors.sort_unstable();
        colors.dedup();
        Ok(colors)
    }

    /// Land policy score (higher is better): colors in demand that the battlefield can't
    /// make yet, then colors in demand, then any colors, then a land that searches (a fetch
    /// land, worth one new color), minus a penalty for entering tapped.
    fn land_score(&self, definition: &CardDefinition) -> Result<i64> {
        let demand = self.color_demand()?;
        let have = self.battlefield_colors()?;
        let mut colors = self.producible_colors(definition);
        let fetches = definition
            .abilities
            .iter()
            .any(|ability| ability.effects.iter().any(is_land_search));
        let mut score = 0i64;
        for color in &colors {
            if let Some(amount) = demand.get(color) {
                score += if have.contains(color) { 3 } else { 30 } + i64::from(*amount);
            }
        }
        colors.retain(|color| *color != ColoredMana::Colorless);
        score += colors.len() as i64;
        if fetches {
            score += 20;
        }
        if definition.abilities.iter().any(|ability| {
            ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::SelfEntry {
                        replacement: crate::ir::EntryReplacement::AlwaysTapped
                    }
                )
            })
        }) {
            score -= 5;
        }
        Ok(score)
    }

    /// Play the best land in hand, if a land play is left (`land_score`; ties keep deck
    /// order). A "tapped unless you pay life" land pays only if that makes a better spell
    /// castable this turn (`entry_pays`).
    fn play_land(&mut self) -> Result<bool> {
        let me = player_id(self.me);
        let player = self
            .state
            .game
            .player(me)
            .map_err(|error| anyhow!("{error:?}"))?;
        let limit = self
            .state
            .game
            .land_play_limit(me, &self.state.definitions)
            .map_err(|error| anyhow!("{error:?}"))?;
        if player.land_plays_used >= limit {
            return Ok(false);
        }
        if !land_policy::generic() {
            let Some((land, face, choice)) = self.ported_land_drop()? else {
                if let Some(turn) = self.metrics.current() {
                    turn.land_in_hand_unplayed = false;
                }
                return Ok(false);
            };
            play_land_as(self.me, &mut self.state, land, face, choice).map_err(engine_error)?;
            if let Some(turn) = self.metrics.current() {
                turn.land_played = true;
            }
            self.resolve_stack()?;
            return Ok(true);
        }
        // (score, card, face): a modal double-faced land offers each land face (P7).
        let mut best: Option<(i64, CardInstanceId, Option<CardFace>)> = None;
        let mut lands = self.exile_playable(&self.state)?;
        lands.extend(self.hand());
        for card in lands {
            let definition = self.definition(card)?;
            if !definition.card_types.contains(&CardType::Land) {
                continue;
            }
            let faces: Vec<(Option<CardFace>, CardDefinition)> = if matches!(
                definition.other_face.as_deref(),
                Some(OtherFace::ModalBack(_))
            ) {
                [CardFace::Front, CardFace::Back]
                    .into_iter()
                    .filter_map(|face| {
                        definition
                            .modal_face(face)
                            .filter(|side| side.card_types.contains(&CardType::Land))
                            .map(|side| (Some(face), side))
                    })
                    .collect()
            } else {
                vec![(None, definition.clone())]
            };
            for (face, side) in faces {
                let score = self.land_score(&side)?;
                if best.is_none_or(|(best_score, _, _)| score > best_score) {
                    best = Some((score, card, face));
                }
            }
        }
        let Some((_, land, face)) = best else {
            if let Some(turn) = self.metrics.current() {
                turn.land_in_hand_unplayed = false;
            }
            return Ok(false);
        };
        let played = match face {
            Some(face) => self
                .definition(land)?
                .modal_face(face)
                .context("modal face")?,
            None => self.definition(land)?.clone(),
        };
        let pays_life = played.abilities.iter().any(|ability| {
            ability.effects.iter().any(|effect| {
                matches!(
                    effect,
                    Effect::SelfEntry {
                        replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { .. }
                    }
                )
            })
        });
        let choice = if pays_life && !self.entry_pays(land, face)? {
            EntryChoice::Decline
        } else {
            EntryChoice::FirstLegal
        };
        play_land_as(self.me, &mut self.state, land, face, choice).map_err(engine_error)?;
        if let Some(turn) = self.metrics.current() {
            turn.land_played = true;
        }
        self.resolve_stack()?;
        Ok(true)
    }

    /// Whether paying life for `land` to enter untapped lets this turn cast a spell with a
    /// greater mana value than entering tapped would (a one-step lookahead on engine clones).
    fn entry_pays(&self, land: CardInstanceId, face: Option<CardFace>) -> Result<bool> {
        let mut untapped = self.state.clone();
        if play_land_as(self.me, &mut untapped, land, face, EntryChoice::FirstLegal).is_err() {
            return Ok(false);
        }
        let mut tapped = self.state.clone();
        play_land_as(self.me, &mut tapped, land, face, EntryChoice::Decline)
            .map_err(engine_error)?;
        Ok(self.best_castable_value(&untapped)? > self.best_castable_value(&tapped)?)
    }

    /// The greatest mana value among the spells castable now in `state` (0 if none).
    fn best_castable_value(&self, state: &GameState) -> Result<u32> {
        let groups = mana::options(self.me, state);
        let pool = mana::pool_units(self.me, state);
        let mut best = 0;
        for card in self.cast_candidates(state)? {
            if let Some(need) = cast_need(self.me, state, card)?
                && mana::solve(&groups, &pool, &need, state.definitions.get(&card)).is_some()
            {
                best = best.max(need.total());
            }
        }
        Ok(best)
    }

    /// Crack a fetch land (an activated ability with a library search that sacrifices its
    /// source) as soon as it is on the battlefield: thinning first, the land arrives untapped
    /// for this turn's casts. The search answer is `search_choice`.
    fn activate_fetch(&mut self) -> Result<bool> {
        for card in self.state.game.cards_in(game::Zone::Battlefield).to_vec() {
            if self
                .state
                .game
                .object(card)
                .map_err(|error| anyhow!("{error:?}"))?
                .controller
                != player_id(self.me)
            {
                continue;
            }
            let definition = self
                .state
                .effective_definition(card)
                .map_err(engine_error)?;
            for (index, ability) in definition.abilities.iter().enumerate() {
                if !coverage::is_fetch_ability(ability) {
                    continue;
                }
                let id = self.state.legacy_object_id(card).map_err(engine_error)?;
                let mut next = self.state.clone();
                if next
                    .activate(&definition, index, self.me, id, &[], &[], None)
                    .is_err()
                {
                    continue;
                }
                self.state = next;
                self.resolve_stack()?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The cards that could be cast now by kind (not yet by mana): nonland permanent cards in
    /// hand the planner casts (`coverage::castable_permanent`), and the commander in the
    /// command zone.
    fn cast_candidates(&self, state: &GameState) -> Result<Vec<CardInstanceId>> {
        let mut candidates = Vec::new();
        // Exiled permanent cards the planner may play this turn (P29). An exiled instant or
        // sorcery is not cast: the engine fails closed on spells from exile.
        for card in self.exile_playable(state)? {
            let definition = state.definitions.get(&card).context("exiled card")?;
            if coverage::castable_permanent(definition) {
                candidates.push(card);
            }
        }
        if let Some(top) = self.forge_candidate(state)? {
            candidates.push(top);
        }
        if state.game.zone_of(self.commander) == Ok(game::Zone::Command(player_id(self.me))) {
            candidates.push(self.commander);
        }
        for card in state.game.cards_in(game::Zone::Hand(player_id(self.me))) {
            let definition = state.definitions.get(card).context("hand card")?;
            if coverage::is_aura_ramp(definition) {
                if self.aura_land_target(state, definition)?.is_some() {
                    candidates.push(*card);
                }
            } else if coverage::castable_permanent(definition)
                || (coverage::castable_spell(definition)
                    && !coverage::is_deferred_spell(definition)
                    && spell_worth_casting(self.me, state, definition)?
                    && (modal::answered_modes(definition).is_none()
                        || self.modal_mode(definition)?.is_some()))
            {
                candidates.push(*card);
            }
        }
        Ok(candidates)
    }

    /// Cast policy (shortcut-audit P3, `cast_order`): the old runtime's order. The commander
    /// first when it is affordable (unless a before-commander card is affordable), otherwise
    /// the priority order; the first card the mana sources can pay is cast and fully resolved.
    fn cast_next(&mut self) -> Result<bool> {
        if cast_order::generic() {
            return self.cast_next_generic();
        }
        let candidates = self.cast_candidates(&self.state)?;
        if candidates.is_empty() {
            return Ok(false);
        }
        let order = self.cast_priority(&self.state, &candidates)?;
        let groups = self.spend_groups()?;
        let pool = mana::pool_units(self.me, &self.state);
        let commander_affordable =
            candidates.contains(&self.commander) && self.commander_affordable()?;
        if commander_affordable
            && !cast_order::commander_before_ramp()
            && self.ramp_before_commander(&order)?
        {
            return Ok(true);
        }
        let mut attempts = Vec::with_capacity(order.len() + 1);
        if commander_affordable {
            for card in &order {
                if cast_order::before_commander(self.definition(*card)?) {
                    attempts.push(*card);
                }
            }
            attempts.push(self.commander);
        }
        let rest: Vec<CardInstanceId> = order
            .iter()
            .copied()
            .filter(|card| !attempts.contains(card))
            .collect();
        attempts.extend(rest);
        for card in attempts {
            let Some(need) = cast_need(self.me, &self.state, card)? else {
                continue;
            };
            let spell = self.definition(card)?.clone();
            let Some(plan) = mana::solve(&groups, &pool, &need, Some(&spell)) else {
                continue;
            };
            if self.cast_with_plan(card, &groups, &plan, need.total())? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the commander in the command zone can be paid now (P3, P7a sources).
    fn commander_affordable(&self) -> Result<bool> {
        if self.state.game.zone_of(self.commander) != Ok(game::Zone::Command(player_id(self.me))) {
            return Ok(false);
        }
        let Some(need) = cast_need(self.me, &self.state, self.commander)? else {
            return Ok(false);
        };
        let groups = self.spend_groups()?;
        let pool = mana::pool_units(self.me, &self.state);
        let commander = self.definition(self.commander)?.clone();
        Ok(mana::solve(&groups, &pool, &need, Some(&commander)).is_some())
    }

    /// P56 (slice 40): with the commander affordable, a land-search sorcery in hand (Three
    /// Visits, Nature's Lore, Farseek, Rampant Growth) is cast first when the commander is
    /// still affordable after it resolves (engine probe: the cast is rolled back otherwise).
    /// An untapped land from the search pays for the commander's mana, so this turn gets both.
    /// The old runtime reached this line by a gap in its greedy mana planner (Bello seed 18:
    /// Stomping Ground tapped for {R} first left no {G}, so Three Visits was cast before the
    /// commander). `CIC_PLANNER_CAST=commander-first` keeps the slice 36-39 order (A/B).
    fn ramp_before_commander(&mut self, order: &[CardInstanceId]) -> Result<bool> {
        for card in order {
            let definition = self.definition(*card)?.clone();
            if !cast_order::land_search_sorcery(&definition) {
                continue;
            }
            let groups = self.spend_groups()?;
            let pool = mana::pool_units(self.me, &self.state);
            let Some(need) = cast_need(self.me, &self.state, *card)? else {
                continue;
            };
            let Some(plan) = mana::solve(&groups, &pool, &need, Some(&definition)) else {
                continue;
            };
            let saved = self.state.clone();
            let saved_metrics = self.metrics.clone();
            let saved_cast = self.permanents_cast;
            let saved_entry = self.entry_mode_queued;
            let saved_search = self.forced_search;
            if !self.cast_with_plan(*card, &groups, &plan, need.total())? {
                continue;
            }
            if self.over() || self.commander_affordable()? {
                return Ok(true);
            }
            self.state = saved;
            self.metrics = saved_metrics;
            self.permanents_cast = saved_cast;
            self.entry_mode_queued = saved_entry;
            self.forced_search = saved_search;
        }
        Ok(false)
    }

    /// P54: in the precombat main phase of a goldfish game (not head-to-head, where blockers
    /// make the estimate unreliable, shortcut audit D5), whether the creatures that could
    /// attack now have at least the living opponents' total life in power.
    fn lethal_first(&self) -> Result<bool> {
        if self.duel || self.state.game.turn.phase != game::Phase::PrecombatMain {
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
        Ok(self.attack_power()? >= life)
    }

    /// The mana sources a spell may use (slice 36, old runtime `plan_mana_sources`): before
    /// combat, when the creatures that could attack are lethal now (`attack_power` against the
    /// living opponents' total life; opponents never block), none of them is tapped for mana.
    fn spend_groups(&self) -> Result<Vec<Vec<mana::ManaOption>>> {
        let groups = mana::options(self.me, &self.state);
        if self.state.game.turn.phase != game::Phase::PrecombatMain {
            return Ok(groups);
        }
        let living = self.living_opponents()?;
        let life: i32 = living
            .iter()
            .map(|opponent| self.state.players[*opponent].life.max(0))
            .sum();
        if living.is_empty() || self.attack_power()? < life {
            return Ok(groups);
        }
        let mut kept = Vec::new();
        for group in groups {
            let attacker = match group.first() {
                Some(option) => self.could_attack(option.source)?,
                None => false,
            };
            if !attacker {
                kept.push(group);
            }
        }
        Ok(kept)
    }

    /// The slice 2-35 cast policy (`CIC_PLANNER_CAST=generic`, A/B only): mana producers
    /// first (cheapest first), then the commander, then the rest by highest mana value; the
    /// first one the mana sources can pay is cast and fully resolved.
    fn cast_next_generic(&mut self) -> Result<bool> {
        let candidates = self.cast_candidates(&self.state)?;
        if candidates.is_empty() {
            return Ok(false);
        }
        let mut exiled = self.exile_playable(&self.state)?;
        exiled.extend(self.forge_candidate(&self.state)?);
        let mut ordered: Vec<(u8, i64, bool, CardInstanceId)> = Vec::new();
        for card in candidates {
            let definition = self.definition(card)?;
            let value = i64::from(mana_value(&definition.mana_cost));
            let producer = definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Mana
                    || (ability.kind == AbilityKind::Spell
                        && ability.effects.iter().any(is_land_search))
            });
            let tier = if producer {
                0
            } else if card == self.commander {
                1
            } else {
                2
            };
            let key = if tier == 0 { value } else { -value };
            // Exiled cards first on ties: their permission ends this turn (old runtime #15).
            ordered.push((tier, key, !exiled.contains(&card), card));
        }
        ordered.sort();
        let groups = mana::options(self.me, &self.state);
        let pool = mana::pool_units(self.me, &self.state);
        for (_, _, _, card) in ordered {
            let Some(need) = cast_need(self.me, &self.state, card)? else {
                continue;
            };
            let spell = self.definition(card)?.clone();
            let Some(plan) = mana::solve(&groups, &pool, &need, Some(&spell)) else {
                continue;
            };
            if self.cast_with_plan(card, &groups, &plan, need.total())? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Activate the planned mana options, resolve any trigger they put on the stack (mana
    /// stays in the pool within the step), then cast `card` paying from the pool. Any engine
    /// refusal rolls the whole attempt back and returns false.
    fn cast_with_plan(
        &mut self,
        card: CardInstanceId,
        groups: &[Vec<ManaOption>],
        plan: &[(usize, usize)],
        spent: u32,
    ) -> Result<bool> {
        let saved = self.state.clone();
        let saved_metrics = self.metrics.clone();
        let Some(produced) = self.pay_plan(groups, plan)? else {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        };
        if self.over() {
            return Ok(true);
        }
        let spell = coverage::castable_spell(self.definition(card)?);
        let aura = coverage::is_aura_ramp(self.definition(card)?);
        let jeska = crate::ir::is_jeskas_will_card(self.definition(card)?);
        let cast = if jeska {
            // P29 (old runtime `cast_last_resort_spell`): only the exile mode; passive
            // opponents hold no cards, so the mana mode would add nothing.
            self.state.cast_jeskas_will_paying_mana(
                card,
                self.me,
                engine::JeskasWillChoice {
                    opponent: None,
                    exile: true,
                },
            )
        } else if aura {
            // The target is chosen after paying (a land that can still tap, P16).
            let definition = self.definition(card)?.clone();
            let Some(land) = self.aura_land_target(&self.state, &definition)? else {
                self.state = saved;
                self.metrics = saved_metrics;
                return Ok(false);
            };
            if crate::ir::is_utopia_sprawl_card(&definition) {
                let color = self.utopia_color()?;
                self.state.queue_color_choice(color);
            }
            let target = self.state.legacy_object_id(land).map_err(engine_error)?;
            self.state.cast_spell_paying_mana(
                card,
                self.me,
                engine::ModeChoice {
                    mode: 0,
                    targets: vec![target],
                },
                None,
                &[],
            )
        } else if spell {
            // A modal spell's mode is chosen as it is cast (P38).
            let definition = self.definition(card)?.clone();
            let mode = if modal::answered_modes(&definition).is_some() {
                self.modal_mode(&definition)?
            } else {
                Some(0)
            };
            let Some(mode) = mode else {
                self.state = saved;
                self.metrics = saved_metrics;
                return Ok(false);
            };
            self.state.cast_spell_paying_mana(
                card,
                self.me,
                engine::ModeChoice {
                    mode,
                    targets: Vec::new(),
                },
                None,
                &[],
            )
        } else {
            // A modal self-entry trigger's mode is chosen as it is put on the stack; queue
            // the policy mode (P14) and drop it if the trigger never fired.
            if let Some(mode) = modal_entry_choice(self.definition(card)?) {
                self.state.mode_choices = vec![mode];
            }
            self.state.cast_permanent_paying_mana(card, self.me)
        };
        if cast.is_err() {
            self.state = saved;
            self.metrics = saved_metrics;
            return Ok(false);
        }
        self.census_cast(card, groups, plan);
        if card == self.commander {
            self.metrics.commander_casts += 1;
            if self.metrics.commander_first_cast_turn.is_none() {
                self.metrics.commander_first_cast_turn = Some(self.turns_played);
            }
        }
        if !spell || aura {
            self.permanents_cast += 1;
        }
        if let Some(turn) = self.metrics.current() {
            turn.mana_produced += produced;
            turn.mana_spent_on_spells += spent;
            turn.spells_cast += 1;
        }
        self.resolve_stack()?;
        self.state.mode_choices.clear();
        Ok(true)
    }

    /// Last-resort spells (old runtime `cast_last_resort_spell`, P15): Commune with Dinosaurs,
    /// tried once `cast_next` can cast nothing more, so its mana had no other use. Before
    /// combat the mana may not come from a creature that could still attack.
    fn cast_last_resort(&mut self) -> Result<bool> {
        let precombat = self.state.game.turn.phase == game::Phase::PrecombatMain;
        let mut groups = mana::options(self.me, &self.state);
        if precombat {
            let mut kept = Vec::new();
            for group in groups {
                let attacker = match group.first() {
                    Some(option) => self.could_attack(option.source)?,
                    None => false,
                };
                if !attacker {
                    kept.push(group);
                }
            }
            groups = kept;
        }
        let pool = mana::pool_units(self.me, &self.state);
        let mut hand = self.hand();
        let mut jeska_first = Vec::new();
        for card in &hand {
            jeska_first.push(!crate::ir::is_jeskas_will_card(self.definition(*card)?));
        }
        let mut keyed: Vec<(bool, usize, CardInstanceId)> = hand
            .drain(..)
            .enumerate()
            .map(|(index, card)| (jeska_first[index], index, card))
            .collect();
        keyed.sort();
        for (_, _, card) in keyed {
            let definition = self.definition(card)?.clone();
            if !coverage::is_last_resort_spell(&definition) {
                continue;
            }
            let Some(need) = cast_need(self.me, &self.state, card)? else {
                continue;
            };
            let Some(plan) = mana::solve(&groups, &pool, &need, Some(&definition)) else {
                continue;
            };
            if self.cast_with_plan(card, &groups, &plan, need.total())? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The land an Aura ramp spell enchants (old runtime `aura_land_target`, P16): one of the
    /// player's lands (a Forest for Utopia Sprawl, by current characteristics, so Yavimaya
    /// counts) preferring one that is untapped with plain `{T}` mana (the Aura's mana arrives
    /// only when the land is tapped for mana), then the most plain `{T}` mana; ties keep
    /// battlefield order. `None`: no legal land, the Aura is not cast.
    fn aura_land_target(
        &self,
        state: &GameState,
        aura: &CardDefinition,
    ) -> Result<Option<CardInstanceId>> {
        let forest_only = crate::ir::is_utopia_sprawl_card(aura);
        let sources = state.registered_sources();
        let mut best: Option<((bool, u32), CardInstanceId)> = None;
        for card in state.game.cards_in(game::Zone::Battlefield) {
            let Some(id) = state.registered_permanents.get(card).copied() else {
                continue;
            };
            let Some(permanent) = state.permanents.get(&id) else {
                continue;
            };
            if permanent.controller != self.me {
                continue;
            }
            let characteristics = state
                .characteristics_for(&sources, id)
                .map_err(engine_error)?;
            if !characteristics.card_types.contains(&CardType::Land)
                || (forest_only
                    && !characteristics
                        .subtypes
                        .contains(&crate::ir::Subtype::Forest))
            {
                continue;
            }
            let definition = state.effective_definition(*card).map_err(engine_error)?;
            let yield_now = activations::plain_tap_mana(&definition);
            let untapped = !state
                .game
                .object(*card)
                .map_err(|error| anyhow!("{error:?}"))?
                .tapped;
            let score = (untapped && yield_now > 0, yield_now);
            if best.is_none_or(|(best_score, _)| score > best_score) {
                best = Some((score, *card));
            }
        }
        Ok(best.map(|(_, card)| card))
    }

    /// Utopia Sprawl's colour (old runtime `choose_utopia_color`, P16): the colour with the
    /// most coloured symbols in the hand's nonland cards and the commander in the command
    /// zone; ties go green, red, white, blue, black.
    fn utopia_color(&self) -> Result<crate::ir::Color> {
        use crate::ir::Color;
        let demand = self.color_demand()?;
        let order = [
            (Color::Green, ColoredMana::Green),
            (Color::Red, ColoredMana::Red),
            (Color::White, ColoredMana::White),
            (Color::Blue, ColoredMana::Blue),
            (Color::Black, ColoredMana::Black),
        ];
        let mut best = order[0];
        for candidate in order.iter().skip(1) {
            if demand.get(&candidate.1).copied().unwrap_or(0)
                > demand.get(&best.1).copied().unwrap_or(0)
            {
                best = *candidate;
            }
        }
        Ok(best.0)
    }

    /// Whether `card` is a creature on the battlefield that can attack now.
    fn could_attack(&self, card: CardInstanceId) -> Result<bool> {
        let Some(id) = self.state.registered_permanents.get(&card).copied() else {
            return Ok(false);
        };
        Ok(self
            .state
            .permanents
            .get(&id)
            .is_some_and(|permanent| permanent.controller == self.me)
            && self.state.can_attack(id).unwrap_or(false))
    }

    /// Activate the planned mana options, then resolve any trigger they put on the stack
    /// (mana stays in the pool within the step). Returns the mana produced, or `None` if the
    /// engine refused an activation (the caller rolls the state back).
    fn pay_plan(
        &mut self,
        groups: &[Vec<ManaOption>],
        plan: &[(usize, usize)],
    ) -> Result<Option<u32>> {
        let Some(produced) = self.activate_plan(groups, plan)? else {
            return Ok(None);
        };
        if !self.state.stack.is_empty() {
            self.resolve_stack()?;
        }
        Ok(Some(produced))
    }

    /// Activate the planned mana options without resolving the stack (a spell already on
    /// it stays there, `trickery::flip_split`). `None`: the engine refused an activation.
    fn activate_plan(
        &mut self,
        groups: &[Vec<ManaOption>],
        plan: &[(usize, usize)],
    ) -> Result<Option<u32>> {
        let mut produced = 0u32;
        for (group, index) in plan {
            let option = &groups[*group][*index];
            let definition = self
                .state
                .effective_definition(option.source)
                .map_err(engine_error)?;
            let id = self
                .state
                .legacy_object_id(option.source)
                .map_err(engine_error)?;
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
            {
                return Ok(None);
            }
            produced += option.units.len() as u32;
        }
        Ok(Some(produced))
    }

    // ----------------------------------------------------------------------------------
    // Stack resolution
    // ----------------------------------------------------------------------------------

    /// Resolve the whole stack, top first, answering each object's choices (`effects`); then
    /// the player-loss state-based actions. Fails closed on any unclassified resolution.
    fn resolve_stack(&mut self) -> Result<()> {
        for _ in 0..ACTION_LIMIT {
            self.check_losses()?;
            if self.over() {
                return Ok(());
            }
            let Some(top) = self.state.stack.last() else {
                return Ok(());
            };
            // Host targets are already locked in. A +1/+0 and conditional draw cannot
            // queue another targeted entry. Count a finite run as one planner step,
            // retaining the usual pre-resolution ranking for its final object.
            if !self.duel && crate::ir::is_harvestrite_host_effects(&top.effects) {
                let mut remaining = self.state.stack.len();
                while remaining > 1
                    && self.state.stack.len() == remaining
                    && crate::ir::is_harvestrite_host_effects(
                        &self.state.stack[remaining - 2].effects,
                    )
                {
                    self.state.resolve_top(None).map_err(engine_error)?;
                    self.check_losses()?;
                    if self.over() {
                        return Ok(());
                    }
                    remaining -= 1;
                }
            }
            let Some(top) = self.state.stack.last().cloned() else {
                return Ok(());
            };
            // Head-to-head (`duel`): an object the other seat controls is resolved by that
            // seat's planner (its own answers to its choices), which hands back as soon as
            // the top object is this seat's again.
            if self.duel && top.controller != self.me {
                let Some(mut partner) = self.partner.take() else {
                    return Ok(());
                };
                std::mem::swap(&mut self.state, &mut partner.state);
                let result = partner.resolve_stack();
                std::mem::swap(&mut self.state, &mut partner.state);
                self.partner = Some(partner);
                result?;
                continue;
            }
            // P46: any permanent entering on this resolution that asks for a creature type
            // finds the answer queued.
            if self.ranked_triggers {
                self.refresh_trigger_ranking()?;
            }
            if let Some(answer) = &self.type_answer
                && self.state.creature_type_choices.is_empty()
            {
                self.state.queue_creature_type_choice(answer.clone());
            }
            // P14 for entries other than hand casts (free casts, Etali, Cube, Discover): the
            // permanent spell on top gets its modal entry mode queued as it resolves.
            if self.entry_mode_queued {
                self.state.mode_choices.clear();
                self.entry_mode_queued = false;
            }
            if self.state.mode_choices.is_empty()
                && let Some(card) = top.spell_card
                && let Some(mode) = modal_entry_choice(self.definition(card)?)
            {
                self.state.mode_choices = vec![mode];
                self.entry_mode_queued = true;
            }
            let (label, resolving) = self.resolving_effects(&top)?;
            // The same for Mole Module's put (P40): the card the planner will choose.
            for effect in &resolving {
                if self.state.mode_choices.is_empty()
                    && matches!(effect, Effect::MillThenMayPutPermanentFromMilled { .. })
                    && let LibrarySearchChoice::Select(cards) = self.search_choice(effect)?
                    && let Some(card) = cards.first()
                    && let Some(mode) = modal_entry_choice(self.definition(*card)?)
                {
                    self.state.mode_choices = vec![mode];
                    self.entry_mode_queued = true;
                }
            }
            let mut searches = Vec::new();
            let mut look_pick = None;
            let mut random_discard = false;
            let mut cube = None;
            let mut rings = false;
            let mut trickery = false;
            let mut etali = false;
            let mut library_or_graveyard = None;
            let mut discover = None;
            let mut scry = None;
            let mut sylvan = None;
            for effect in &resolving {
                // A put-from-hand resolves only with the policy activation's pick
                // (`activations::put_from_hand_target`); otherwise it fails closed below.
                if matches!(effect, Effect::PutFromHandOntoBattlefield { .. })
                    && self.forced_search.is_some()
                {
                    searches.push(effect.clone());
                    continue;
                }
                match effects::resolution_choice(effect) {
                    ChoiceKind::None => {}
                    ChoiceKind::Search => searches.push(effect.clone()),
                    ChoiceKind::LookPick => look_pick = Some(self.look_pick_choice(effect)?),
                    ChoiceKind::RandomDiscard => random_discard = true,
                    ChoiceKind::RingsCopy => rings = true,
                    ChoiceKind::Trickery => trickery = true,
                    ChoiceKind::Etali => etali = true,
                    ChoiceKind::CubeLook => {
                        let Effect::LookAtTopMayCastFreeByGreatestAttackingPower { count } = effect
                        else {
                            bail!("{label}: look-and-cast choice for {effect:?}");
                        };
                        cube = Some(*count);
                    }
                    ChoiceKind::Scry => scry = Some(self.scry_to_bottom()?),
                    ChoiceKind::SylvanLibrary => sylvan = Some(self.sylvan_choice()?),
                    ChoiceKind::Discover => {
                        let Effect::Discover { amount } = effect else {
                            bail!("{label}: discover choice for {effect:?}");
                        };
                        discover = Some(self.discover_choice(*amount)?);
                    }
                    ChoiceKind::LibraryOrGraveyard => {
                        let Some(x) = top.x_value else {
                            bail!("{label}: library/graveyard search without X (fail closed)");
                        };
                        let library_only =
                            matches!(effect, Effect::SearchLibraryPutWithManaValueAtMostX { .. });
                        library_or_graveyard = Some(self.finale_choice(x, library_only)?);
                    }
                    ChoiceKind::Unsupported => bail!(
                        "{label}: resolution needs an answer the planner does not give \
                         (fail closed): {effect:?}"
                    ),
                }
            }
            if random_discard {
                self.resolve_random_tutor(&label)?;
                continue;
            }
            if etali {
                if resolving.len() != 1 {
                    bail!("{label}: Etali with other effects is not driven");
                }
                let cast = self.etali_cast()?;
                self.state
                    .resolve_top_with_etali_choice(&cast)
                    .map_err(|error| anyhow!("{label}: engine refused Etali's casts: {error:?}"))?;
                continue;
            }
            if trickery {
                if resolving.len() != 1 {
                    bail!("{label}: Trickery with other effects is not driven");
                }
                self.resolve_trickery(&label)?;
                continue;
            }
            if rings {
                if resolving.len() != 1 {
                    bail!("{label}: Rings copy with other effects is not driven");
                }
                self.resolve_rings(&label)?;
                continue;
            }
            if let Some(count) = cube {
                if resolving.len() != 1 {
                    bail!("{label}: look-and-cast with other effects is not driven");
                }
                self.resolve_cube(count, &label)?;
                continue;
            }
            if (scry.is_some() || sylvan.is_some()) && resolving.len() != 1 {
                bail!("{label}: scry or Sylvan Library with other effects is not driven");
            }
            let result = if let Some(to_bottom) = scry {
                self.state.resolve_top_with_scry_choice(to_bottom)
            } else if let Some(choice) = sylvan {
                self.state.resolve_top_with_sylvan_library_choice(choice)
            } else if let Some(choice) = discover {
                if resolving.len() != 1 {
                    bail!("{label}: discover with other effects is not driven");
                }
                self.state.resolve_top_with_discover_choice(choice)
            } else if let Some(choice) = library_or_graveyard {
                if look_pick.is_some() || !searches.is_empty() {
                    bail!("{label}: library/graveyard search with another choice is not driven");
                }
                self.state
                    .resolve_top_with_library_or_graveyard_choice(choice)
            } else if let Some(choice) = look_pick {
                if !searches.is_empty() {
                    bail!("{label}: look-and-pick with a library search is not driven");
                }
                self.state.resolve_top_with_look_pick_choice(choice)
            } else if searches.is_empty() {
                self.state.resolve_top(None)
            } else {
                let mut choices = Vec::new();
                for search in &searches {
                    choices.push(self.search_choice(search)?);
                }
                // P47: the pick answers one resolution only.
                self.forced_search = None;
                if resolving
                    .iter()
                    .any(|effect| matches!(effect, Effect::RepeatPreviousSearchIf { .. }))
                {
                    self.resolve_repeated_search(&label, &resolving, &searches, choices)?
                } else if choices.len() == 1 {
                    self.state
                        .resolve_top_with_search_choice(None, choices.remove(0))
                } else {
                    self.state.resolve_top_with_search_choices(choices)
                }
            };
            result.map_err(|error| anyhow!("{label}: engine refused resolution: {error:?}"))?;
        }
        let mut waiting: BTreeMap<String, usize> = BTreeMap::new();
        for object in self.state.stack.clone() {
            let name = self
                .resolving_effects(&object)
                .map_or_else(|_| "?".to_string(), |(name, _)| name);
            *waiting.entry(name).or_default() += 1;
        }
        bail!("stack resolution exceeded {ACTION_LIMIT} objects; still on the stack: {waiting:?}")
    }

    /// A stack object's name and the effects that resolve with it: a spell's spell-ability
    /// effects (none for a permanent spell), an ability's own effects.
    fn resolving_effects(&self, object: &engine::StackObject) -> Result<(String, Vec<Effect>)> {
        if let Some(card) = object.spell_card {
            let definition = self.definition(card)?;
            if modal::answered_modes(definition).is_some()
                || crate::ir::is_jeskas_will_card(definition)
            {
                return Ok((format!("spell {}", definition.name), object.effects.clone()));
            }
            let effects = definition
                .abilities
                .iter()
                .filter(|ability| ability.kind == AbilityKind::Spell)
                .flat_map(|ability| ability.effects.iter().cloned())
                .collect();
            return Ok((format!("spell {}", definition.name), effects));
        }
        let name = self
            .state
            .registered_permanents
            .iter()
            .find_map(|(card, id)| (*id == object.source_id).then_some(*card))
            .and_then(|card| self.state.definitions.get(&card))
            .map_or_else(
                || format!("object {}", object.source_id),
                |d| d.name.clone(),
            );
        Ok((format!("ability of {name}"), object.effects.clone()))
    }

    /// Search policy (shortcut-audit P4): a land search takes the lands that best fill the
    /// color demand (`land_score`); any other search takes the highest mana value. The
    /// candidates are the library cards matching the search's filter; the hidden library
    /// order is never read (ties keep registration order).
    /// A search followed by `Effect::RepeatPreviousSearchIf` (Claim Jumper, slice 41): the
    /// first pick is tried alone on a clone; if the engine then asks for the repeat (its
    /// condition still holds after the first card arrived), the second pick is the same
    /// policy over the library without the first pick's cards. Only one search with one
    /// repeat is driven; anything else fails closed.
    fn resolve_repeated_search(
        &mut self,
        label: &str,
        resolving: &[Effect],
        searches: &[Effect],
        mut choices: Vec<LibrarySearchChoice>,
    ) -> Result<std::result::Result<(), engine::EngineError>> {
        let repeats = resolving
            .iter()
            .filter(|effect| matches!(effect, Effect::RepeatPreviousSearchIf { .. }))
            .count();
        if searches.len() != 1 || choices.len() != 1 || repeats != 1 {
            bail!(
                "{label}: repeated search with {} searches is not driven",
                searches.len()
            );
        }
        let first = choices.remove(0);
        let mut once = self.state.clone();
        match once.resolve_top_with_search_choice(None, first.clone()) {
            Err(engine::EngineError::MissingSearchChoice) => {}
            other => {
                if other.is_ok() {
                    self.state = once;
                }
                return Ok(other);
            }
        }
        let excluded = match &first {
            LibrarySearchChoice::Select(cards) => cards.clone(),
            _ => Vec::new(),
        };
        let second = self.search_choice_excluding(&searches[0], &excluded)?;
        Ok(self
            .state
            .resolve_top_with_search_choices(vec![first, second]))
    }

    fn search_choice(&self, effect: &Effect) -> Result<LibrarySearchChoice> {
        self.search_choice_excluding(effect, &[])
    }

    /// `search_choice` over the library without `excluded` (a repeated search's first pick,
    /// still in the library while the choice is planned).
    fn search_choice_excluding(
        &self,
        effect: &Effect,
        excluded: &[CardInstanceId],
    ) -> Result<LibrarySearchChoice> {
        // The policy activation's pick answers the first search it is still legal for
        // (P47): a pick another object already took, or one that does not match this
        // effect, falls back to the policy below.
        if let Some(card) = self.forced_search
            && self.forced_pick_legal(effect, card)?
        {
            return Ok(LibrarySearchChoice::Select(vec![card]));
        }
        let (filter, maximum) = match effect {
            Effect::SearchLibraryPut {
                filter, maximum, ..
            } => (filter, *maximum),
            Effect::SearchLibraryPutInHand { filter, .. } => (filter, 1),
            Effect::SearchLibraryPutArtifactWithManaCost { costs } => {
                return self.saga_search_choice(costs);
            }
            // P40 (old runtime `resolve_mole_module_trigger`): of the cards the mill reveals
            // (the library's top `count`, read only at resolution), the permanent card with
            // the highest mana value (ties: the first milled); none: decline.
            Effect::MillThenMayPutPermanentFromMilled { count } => {
                let milled: Vec<CardInstanceId> = self
                    .state
                    .game
                    .cards_in(game::Zone::Library(player_id(self.me)))
                    .iter()
                    .rev()
                    .take(usize::from(*count))
                    .copied()
                    .collect();
                let mut best: Option<(u32, CardInstanceId)> = None;
                for card in milled {
                    let definition = self.definition(card)?;
                    if !game::is_permanent_card(definition) || coverage::is_never_cast(definition) {
                        continue;
                    }
                    let value = mana_value(&definition.mana_cost);
                    if best.is_none_or(|(other, _)| value > other) {
                        best = Some((value, card));
                    }
                }
                return Ok(match best {
                    Some((_, card)) => LibrarySearchChoice::Select(vec![card]),
                    None => LibrarySearchChoice::Decline,
                });
            }
            // P28: every eligible card in hand (Ghalta): each is a free permanent.
            Effect::PutFromHandOntoBattlefield {
                filter,
                optional: true,
                maximum: None,
                ..
            } => {
                let mut selected = Vec::new();
                for card in self.hand() {
                    let definition = self.definition(card)?;
                    if filter.matches(definition) && coverage::castable_permanent(definition) {
                        selected.push(card);
                    }
                }
                return Ok(if selected.is_empty() {
                    LibrarySearchChoice::Decline
                } else {
                    LibrarySearchChoice::Select(selected)
                });
            }
            _ => bail!("not a library search: {effect:?}"),
        };
        let mut library: Vec<CardInstanceId> = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)))
            .to_vec();
        library.sort_unstable();
        library.retain(|card| !excluded.contains(card));
        let mut scored = Vec::new();
        for card in library {
            let definition = self.definition(card)?;
            if !filter.matches(definition) {
                continue;
            }
            let score = if definition.card_types.contains(&CardType::Land) {
                if land_policy::generic() {
                    self.land_score(definition)?
                } else {
                    self.ported_search_key(definition)?
                }
            } else {
                i64::from(mana_value(&definition.mana_cost))
            };
            scored.push((std::cmp::Reverse(score), card));
        }
        scored.sort();
        let mut selected = Vec::new();
        let mut names: Vec<&str> = Vec::new();
        for (_, card) in scored {
            if selected.len() == maximum {
                break;
            }
            // Several copies of one basic land are interchangeable; prefer distinct names
            // only when a search takes more than one card.
            let name = self.definition(card)?.name.as_str();
            if maximum > 1 && names.contains(&name) {
                continue;
            }
            names.push(name);
            selected.push(card);
        }
        // Nothing matches: the search is made and finds nothing (CR 701.19b), which a
        // mandatory search allows and `Decline` (not searching) does not.
        Ok(LibrarySearchChoice::Select(selected))
    }

    fn forced_pick_legal(&self, effect: &Effect, card: CardInstanceId) -> Result<bool> {
        let zone = self
            .state
            .game
            .zone_of(card)
            .map_err(|error| anyhow!("{error:?}"))?;
        let definition = self.definition(card)?;
        Ok(match effect {
            Effect::PutFromHandOntoBattlefield { filter, .. } => {
                zone == game::Zone::Hand(player_id(self.me))
                    && filter.matches(definition)
                    && game::is_permanent_card(definition)
            }
            Effect::SearchLibraryPut { filter, .. }
            | Effect::SearchLibraryPutInHand { filter, .. } => {
                zone == game::Zone::Library(player_id(self.me)) && filter.matches(definition)
            }
            _ => zone == game::Zone::Library(player_id(self.me)),
        })
    }

    /// Commune with Dinosaurs' pick (old runtime `resolve_commune`, P15): of the top `count`
    /// cards, a land if the hand has no land, otherwise the castable Dinosaur with the highest
    /// mana value (ties: nearest the top); failing the preferred kind, the other; the rest go
    /// to the bottom in the order they were looked at. The player looks at these cards, so
    /// reading them is legal.
    fn look_pick_choice(&self, effect: &Effect) -> Result<engine::LookPickChoice> {
        let Effect::LookAtTopCardsPickToHandRestToBottom { count, filter } = effect else {
            bail!("not a look-and-pick: {effect:?}");
        };
        let library = self
            .state
            .game
            .cards_in(game::Zone::Library(player_id(self.me)));
        let looked: Vec<CardInstanceId> = library
            .iter()
            .rev()
            .take(usize::from(*count))
            .copied()
            .collect();
        let mut land = None;
        let mut creature: Option<(u32, CardInstanceId)> = None;
        for card in &looked {
            let definition = self.definition(*card)?;
            if !filter.matches(definition) {
                continue;
            }
            if definition.card_types.contains(&CardType::Land) {
                if land.is_none() {
                    land = Some(*card);
                }
            } else if coverage::castable_permanent(definition) {
                let value = mana_value(&definition.mana_cost);
                if creature.is_none_or(|(best, _)| value > best) {
                    creature = Some((value, *card));
                }
            }
        }
        let creature = creature.map(|(_, card)| card);
        let hand_land = self.hand().iter().any(|card| {
            self.state
                .definitions
                .get(card)
                .is_some_and(|definition| definition.card_types.contains(&CardType::Land))
        });
        let pick = if hand_land {
            creature.or(land)
        } else {
            land.or(creature)
        };
        Ok(engine::LookPickChoice {
            pick,
            bottom_order: looked
                .into_iter()
                .filter(|card| Some(*card) != pick)
                .collect(),
        })
    }

    // ----------------------------------------------------------------------------------
    // Combat
    // ----------------------------------------------------------------------------------

    /// Attack policy against passive opponents (no blockers, shortcut-audit P1/P5): every
    /// creature that can attack and has positive power attacks, except mana creatures when
    /// the attack is not lethal; defenders follow the old runtime's minimal-overkill
    /// assignment (P57, `assign::assign_defenders`).
    fn combat(&mut self) -> Result<()> {
        if self.state.game.turn.phase == game::Phase::PrecombatMain {
            self.record_tapped_potential_attackers()?;
            self.census_combat();
        }
        self.set_step(game::Phase::Combat, game::Step::BeginCombat)?;
        self.set_step(game::Phase::Combat, game::Step::DeclareAttackers)?;
        let sources = self.state.registered_sources();
        let mut candidates: Vec<(i32, bool, bool, engine::ObjectId)> = Vec::new();
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield) {
                continue;
            }
            let Some(permanent) = self.state.permanents.get(id) else {
                continue;
            };
            if permanent.controller != self.me
                || !self.state.can_attack(*id).map_err(engine_error)?
            {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            if characteristics.power <= 0 {
                continue;
            }
            // P5: a printed creature with a mana ability (Birds of Paradise, Fanatic of
            // Rhonas) is held back from a non-lethal attack. A permanent that is a creature
            // only by an effect (Bello's 4/4 mana rocks: haste, draw on combat damage)
            // always attacks, as in the old runtime (slice 37).
            let mana_creature = self.state.definitions.get(card).is_some_and(|definition| {
                definition.card_types.contains(&CardType::Creature)
                    && definition
                        .abilities
                        .iter()
                        .any(|ability| ability.kind == AbilityKind::Mana)
            });
            candidates.push((
                characteristics.power,
                mana_creature,
                characteristics.first_strike || characteristics.double_strike,
                *id,
            ));
        }
        drop(sources);
        let living = self.living_opponents()?;
        let remaining_life: i32 = living
            .iter()
            .map(|opponent| self.state.players[*opponent].life.max(0))
            .sum();
        let total_power: i32 = candidates.iter().map(|candidate| candidate.0).sum();
        let lethal = total_power >= remaining_life;
        candidates.retain(|candidate| lethal || !candidate.1);
        // Head-to-head (`duel`): a non-lethal attack holds back a creature that a single
        // untapped potential blocker would kill while surviving (`duel::attack_filter`).
        if self.duel && !lethal {
            let mut kept = Vec::new();
            for candidate in candidates {
                if duel::attack_worthwhile(&self.state, candidate.3)? {
                    kept.push(candidate);
                } else {
                    self.duel_stats.attackers_held += 1;
                }
            }
            candidates = kept;
        }
        // Largest first; ties by object id (deterministic).
        candidates.sort_by_key(|candidate| (std::cmp::Reverse(candidate.0), candidate.3));
        if candidates.is_empty() || living.is_empty() {
            self.set_step(game::Phase::Combat, game::Step::EndCombat)?;
            return Ok(());
        }
        let attackers: Vec<engine::ObjectId> =
            candidates.iter().map(|candidate| candidate.3).collect();
        // P49: Warren Warleader's mode, queued before its trigger goes on the stack.
        let attack_modes = self.queue_attack_modes(attackers.len())?;
        if attack_modes > 0 {
            self.entry_mode_queued = false;
        }
        if self.ranked_triggers {
            self.refresh_trigger_ranking()?;
        }
        self.state
            .attackers_declared(&attackers)
            .map_err(|error| anyhow!("declare attackers: {error:?}"))?;
        if attack_modes > 0 {
            self.state.mode_choices.clear();
        }
        self.resolve_stack()?;
        if self.over() {
            return Ok(());
        }
        // Creatures put onto the battlefield attacking (Warren Warleader's Rabbits, CR 508.4)
        // join the assignment after the declared ones, largest first.
        let sources = self.state.registered_sources();
        let mut extra = Vec::new();
        for id in &self.state.attacking {
            if candidates.iter().any(|candidate| candidate.3 == *id) {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            extra.push((
                characteristics.power,
                false,
                characteristics.first_strike || characteristics.double_strike,
                *id,
            ));
        }
        drop(sources);
        extra.sort_by_key(|candidate| (std::cmp::Reverse(candidate.0), candidate.3));
        candidates.extend(extra);
        if let Some(turn) = self.metrics.current() {
            turn.attackers += candidates.len() as u32;
        }
        // Defenders (P57, `assign`): the old runtime's minimal-overkill assignment.
        let lives: Vec<(usize, i32)> = living
            .iter()
            .map(|opponent| (*opponent, self.state.players[*opponent].life))
            .collect();
        let powers: Vec<i32> = candidates.iter().map(|candidate| candidate.0).collect();
        let defenders = assign::assign_defenders(&lives, &powers, assign::greedy_assignment());
        let assignment: Vec<(engine::ObjectId, usize, bool)> = candidates
            .iter()
            .zip(defenders)
            .map(|((_, _, first_strike, id), target)| (*id, target, *first_strike))
            .collect();
        self.set_step(game::Phase::Combat, game::Step::DeclareBlockers)?;
        // Head-to-head (`duel::blocks`): the defending seat's blocks, declared on the engine.
        let blocks: Vec<(engine::ObjectId, engine::ObjectId)> = if self.duel {
            let blocks = duel::blocks(&self.state, &assignment, &mut self.duel_stats)?;
            self.state
                .declare_blockers(&blocks)
                .map_err(|error| anyhow!("declare blockers: {error:?}"))?;
            blocks
        } else {
            Vec::new()
        };
        let blocked = |id: &engine::ObjectId| blocks.iter().any(|(attacker, _)| attacker == id);
        self.set_step(game::Phase::Combat, game::Step::CombatDamage)?;
        // P58 (slice 43): whether there is a first-strike damage step follows the attackers'
        // characteristics as combat damage begins (CR 510.4), not as they were declared: a
        // declare-attackers trigger (Cosmic Cube casting Akroma's Memorial) can grant first
        // strike to every attacker, which then deals its damage in the first-strike step.
        // An attacker no longer on the battlefield keeps its flag (the engine refuses its
        // damage in either step).
        let mut assignment = assignment;
        let sources = self.state.registered_sources();
        for (id, _, first_strike) in &mut assignment {
            if !self.state.permanents.contains_key(id) {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            let now = characteristics.first_strike || characteristics.double_strike;
            if now && !*first_strike {
                self.first_strike_granted_in_combat += 1;
            }
            *first_strike = now;
        }
        drop(sources);
        let life_before: BTreeMap<usize, i32> = living
            .iter()
            .map(|opponent| (*opponent, self.state.players[*opponent].life))
            .collect();
        if assignment.iter().any(|(_, _, first)| *first) {
            for (id, defender, _) in &assignment {
                if blocked(id) {
                    // A blocked first striker: the engine's blocked damage fails closed on it.
                    continue;
                }
                self.state
                    .deal_unblocked_combat_damage_in_step_ordered(
                        *id,
                        *defender,
                        true,
                        // P45: a granted draw resolves before the attacker's own trigger.
                        Some(engine::CombatTriggerOrder::GrantedDrawFirst),
                    )
                    .map_err(|error| anyhow!("first-strike damage: {error:?}"))?;
            }
            self.resolve_stack()?;
            if self.over() {
                return self.record_combat(&life_before);
            }
        }
        for (id, defender, _) in &assignment {
            if self.eliminated(*defender)? {
                continue;
            }
            if blocked(id) {
                let blockers: Vec<engine::ObjectId> = blocks
                    .iter()
                    .filter(|(attacker, _)| attacker == id)
                    .map(|(_, blocker)| *blocker)
                    .collect();
                // CR 510.2: state-based actions wait until every attacker has dealt its
                // damage (`combat_damage_state_based_actions` below).
                self.state
                    .deal_blocked_combat_damage_deferring_sba(*id, *defender, &blockers)
                    .map_err(|error| anyhow!("blocked combat damage: {error:?}"))?;
                continue;
            }
            self.state
                .deal_unblocked_combat_damage_in_step_ordered(
                    *id,
                    *defender,
                    false,
                    // P45: a granted draw resolves before the attacker's own trigger.
                    Some(engine::CombatTriggerOrder::GrantedDrawFirst),
                )
                .map_err(|error| anyhow!("combat damage: {error:?}"))?;
        }
        if !blocks.is_empty() {
            self.state
                .combat_damage_state_based_actions()
                .map_err(|error| anyhow!("combat damage state-based actions: {error:?}"))?;
        }
        self.check_losses()?;
        self.resolve_stack()?;
        self.record_combat(&life_before)?;
        if !self.over() {
            self.set_step(game::Phase::Combat, game::Step::EndCombat)?;
        }
        Ok(())
    }

    fn record_combat(&mut self, life_before: &BTreeMap<usize, i32>) -> Result<()> {
        let mut damage = 0u32;
        let mut overkill = 0u32;
        for (opponent, before) in life_before {
            let after = self.state.players[*opponent].life;
            let lost = (before - after).max(0) as u32;
            damage += lost;
            overkill += (-after).max(0) as u32;
        }
        if let Some(turn) = self.metrics.current() {
            turn.combat_damage += damage;
            turn.overkill += overkill;
        }
        Ok(())
    }

    // ----------------------------------------------------------------------------------
    // Cleanup and metrics
    // ----------------------------------------------------------------------------------

    /// Cleanup discard to seven (CR 514.1; shortcut-audit P6): lands first once five lands
    /// are on the battlefield, otherwise the highest mana value card the planner can't cast.
    fn cleanup(&mut self) -> Result<()> {
        self.set_step(game::Phase::Ending, game::Step::Cleanup)?;
        loop {
            let hand = self.hand();
            if hand.len() <= MAX_HAND_SIZE {
                return Ok(());
            }
            let lands_out = self.lands_on_battlefield()?;
            let mut worst: Option<((i64, i64), CardInstanceId)> = None;
            for card in hand {
                let definition = self.definition(card)?;
                let land = definition.card_types.contains(&CardType::Land);
                let castable = coverage::castable_permanent(definition);
                let value = i64::from(mana_value(&definition.mana_cost));
                // Higher key is discarded first.
                let key = if land {
                    (if lands_out >= 5 { 2 } else { 0 }, 0)
                } else if !castable {
                    (3, value)
                } else {
                    (1, value)
                };
                if worst.is_none_or(|(best, _)| key > best) {
                    worst = Some((key, card));
                }
            }
            let (_, card) = worst.context("discard")?;
            self.state
                .game
                .move_card(card, game::Zone::Graveyard(player_id(self.me)))
                .map_err(|error| anyhow!("{error:?}"))?;
            self.state.sync_zone_counts().map_err(engine_error)?;
        }
    }

    fn lands_on_battlefield(&self) -> Result<u32> {
        let mut lands = 0;
        for card in self.state.game.cards_in(game::Zone::Battlefield) {
            if self
                .state
                .game
                .object(*card)
                .map_err(|error| anyhow!("{error:?}"))?
                .controller
                == player_id(self.me)
                && self.definition(*card)?.card_types.contains(&CardType::Land)
            {
                lands += 1;
            }
        }
        Ok(lands)
    }

    fn observe_knockouts(&mut self) {
        for opponent in self.opponents() {
            let id = player_id(opponent);
            if self.eliminated(opponent).unwrap_or(false) && !self.metrics.knocked_out.contains(&id)
            {
                self.metrics.knocked_out.push(id);
                self.metrics.knockout_turns.push(self.turns_played);
            }
        }
    }

    fn record_turn_end(&mut self) -> Result<()> {
        let snapshot = self.snapshot()?;
        let hand = self.hand();
        let lands_in_hand = hand
            .iter()
            .filter(|card| {
                self.state
                    .definitions
                    .get(card)
                    .is_some_and(|definition| definition.card_types.contains(&CardType::Land))
            })
            .count() as u32;
        let alive = self.living_opponents()?.len() as u32;
        let commander_out = self.state.game.zone_of(self.commander) == Ok(game::Zone::Battlefield);
        // As the old runtime's `record_turn_end`: nonland cards in hand the planner never
        // plays, and the cards it would cast (hand and the commander in the command zone)
        // that the untapped sources and the pool cannot pay for now.
        let mut dead = 0u32;
        for card in &hand {
            let definition = self.definition(*card)?;
            if !definition.card_types.contains(&CardType::Land) && !forge::planner_plays(definition)
            {
                dead += 1;
            }
        }
        // A token-heavy board can have thousands of mana options but no spell to price.
        let mut groups = None;
        let pool = mana::pool_units(self.me, &self.state);
        let mut unaffordable = 0u32;
        for card in self.cast_candidates(&self.state)? {
            let in_hand = hand.contains(&card);
            if !in_hand && card != self.commander {
                continue;
            }
            let payable = match cast_need(self.me, &self.state, card)? {
                Some(need) => {
                    let spell = self.definition(card)?.clone();
                    let options = groups.get_or_insert_with(|| mana::options(self.me, &self.state));
                    mana::solve(options, &pool, &need, Some(&spell)).is_some()
                }
                None => false,
            };
            if !payable {
                unaffordable += 1;
            }
        }
        if let Some(turn) = self.metrics.current() {
            turn.snapshot = Some(snapshot);
            turn.hand_end = hand.len() as u32;
            turn.lands_in_hand_end = lands_in_hand;
            turn.policy_dead_in_hand_end = dead;
            turn.castable_unaffordable_end = unaffordable;
            turn.opponents_alive_end = alive;
            turn.commander_on_battlefield = commander_out;
        }
        self.census_turn_end();
        if metrics::zone_log_enabled() {
            let line = metrics::zone_line(&self.state.game, player_id(self.me), &|card| {
                self.state
                    .definitions
                    .get(&card)
                    .map(|definition| definition.name.clone())
            });
            self.metrics.zone_log.push(line);
        }
        Ok(())
    }

    fn snapshot(&self) -> Result<TurnSnapshot> {
        let sources = self.state.registered_sources();
        let mut board_power = 0u32;
        for (card, id) in &self.state.registered_permanents {
            if self.state.game.zone_of(*card) != Ok(game::Zone::Battlefield)
                || self
                    .state
                    .permanents
                    .get(id)
                    .is_none_or(|p| p.controller != self.me)
            {
                continue;
            }
            let characteristics = self
                .state
                .characteristics_for(&sources, *id)
                .map_err(engine_error)?;
            if characteristics.card_types.contains(&CardType::Creature) && characteristics.power > 0
            {
                board_power += characteristics.power as u32;
            }
        }
        drop(sources);
        let mut life_lost = 0u32;
        let mut remaining = 0u32;
        let living = self.living_opponents()?;
        for opponent in self.opponents() {
            let life = self.state.players[opponent].life;
            life_lost += (STARTING_LIFE - life).clamp(0, STARTING_LIFE) as u32;
            if living.contains(&opponent) {
                remaining += life.max(0) as u32;
            }
        }
        Ok(TurnSnapshot {
            cards_drawn: self.drawn() as u32,
            opponent_life_lost: life_lost,
            board_power,
            lethal_on_board: living.is_empty() || board_power >= remaining,
            lands_on_battlefield: self.lands_on_battlefield()?,
        })
    }

    fn finish_metrics(&mut self) -> Result<()> {
        self.observe_knockouts();
        let unrecorded = self
            .metrics
            .current()
            .is_some_and(|turn| turn.snapshot.is_none());
        // The winning turn ends recorded like any other (old runtime: `record_turn_end` when
        // the last opponent dies): hand, lands in hand, opponents alive, commander out.
        if unrecorded && self.outcome == GoldfishOutcome::OpponentsDefeated {
            self.record_turn_end()?;
        } else if unrecorded {
            let snapshot = self.snapshot()?;
            if let Some(turn) = self.metrics.current() {
                turn.snapshot = Some(snapshot);
            }
        }
        self.metrics.commander_on_battlefield_at_end =
            self.state.game.zone_of(self.commander) == Ok(game::Zone::Battlefield);
        Ok(())
    }
}

/// The mana a cast of `card` needs now (`engine::casting_cost_for`), or `None` if the
/// planner can't plan it (`{X}`, Phyrexian mana).
fn cast_need(me: usize, state: &GameState, card: CardInstanceId) -> Result<Option<Need>> {
    let Ok(cost) = state.casting_cost_for(card, me, None) else {
        return Ok(None);
    };
    Ok(Need::from_symbols(&cost.symbols, cost.additional_generic))
}

/// Play `land` as its chosen modal face, or as itself.
fn play_land_as(
    me: usize,
    state: &mut GameState,
    land: CardInstanceId,
    face: Option<CardFace>,
    choice: EntryChoice,
) -> Result<game::EntryResult, EngineError> {
    match face {
        Some(face) => state.play_land_face(land, me, face, choice),
        None => state.play_land(land, me, choice),
    }
}

/// The policy mode of `definition`'s modal self-entry trigger, if it has one (P14).
fn modal_entry_choice(definition: &CardDefinition) -> Option<engine::ModeChoice> {
    definition.abilities.iter().find_map(|ability| {
        let trigger = ability.trigger.as_ref()?;
        if ability.kind != AbilityKind::Triggered
            || trigger.event != TriggerEvent::EntersBattlefield
        {
            return None;
        }
        let [Effect::Modal { modes }] = ability.effects.as_slice() else {
            return None;
        };
        Some(engine::ModeChoice {
            mode: coverage::modal_entry_mode(modes)?,
            targets: Vec::new(),
        })
    })
}

/// Shortcut audit P27: a spell whose whole value scales with what is already there is cast
/// only when it does something. Second Harvest (copy each controlled token) waits for at
/// least `SECOND_HARVEST_TOKENS` own tokens; Raise the Past (return creature cards with mana
/// value N or less) waits for at least one such card in the planner's graveyard. Every other
/// spell is worth casting.
fn spell_worth_casting(me: usize, state: &GameState, definition: &CardDefinition) -> Result<bool> {
    for ability in &definition.abilities {
        if ability.kind != AbilityKind::Spell {
            continue;
        }
        for effect in &ability.effects {
            match effect {
                Effect::CreateTokenCopyOfEachControlledToken => {
                    let mut tokens = 0usize;
                    for card in state.game.cards_in(game::Zone::Battlefield) {
                        if state.game.is_token(*card)
                            && state
                                .game
                                .object(*card)
                                .map_err(|e| anyhow!("{e:?}"))?
                                .controller
                                == player_id(me)
                        {
                            tokens += 1;
                        }
                    }
                    if tokens < SECOND_HARVEST_TOKENS {
                        return Ok(false);
                    }
                }
                Effect::ReturnCreatureCardsFromGraveyardToBattlefield { maximum_mana_value } => {
                    let mut found = false;
                    for card in state.game.cards_in(game::Zone::Graveyard(player_id(me))) {
                        let other = state.definitions.get(card).context("graveyard card")?;
                        if other.card_types.contains(&CardType::Creature)
                            && mana_value(&other.mana_cost) <= u32::from(*maximum_mana_value)
                        {
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        return Ok(false);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(true)
}

/// Own tokens Second Harvest waits for (P27).
const SECOND_HARVEST_TOKENS: usize = 2;

fn mana_value(cost: &[ManaSymbol]) -> u32 {
    cost.iter()
        .map(|symbol| match symbol {
            ManaSymbol::Generic(amount) => u32::from(*amount),
            ManaSymbol::X => 0,
            _ => 1,
        })
        .sum()
}

fn is_land_search(effect: &Effect) -> bool {
    coverage::is_land_search(effect)
}

#[cfg(test)]
mod tests;
