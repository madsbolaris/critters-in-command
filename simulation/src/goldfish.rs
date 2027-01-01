use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::game::{
    CardInstanceId, EntryChoice, GameState, IdMap, LibrarySearchChoice, Mana, MoveOptions, Phase,
    PlayerId, Step, Zone, ZonePosition,
};
use crate::{
    importer::{AuditStatus, CompiledDeck},
    ir::{
        Ability, AbilityKind, AffectedPlayer, CardDefinition, CardType, Condition,
        ControllerPredicate, Cost, Effect, Keyword, ManaSymbol, Subtype, Supertype, TriggerEvent,
        TurnCondition,
    },
};

mod discard_table;
mod etali_saga;
mod forge_ring;
mod hand_model;
mod metrics;
mod metrics_report;
mod mulligan_audit;
mod opponent;
pub(crate) mod oracle;
mod oracle_search;
mod planeswalker;
pub mod planner;
mod random_spells;
mod versus;

pub use metrics_report::{
    MetricsReport, MetricsRun, VersusDeltas, metrics_report, render_markdown,
};
pub use mulligan_audit::{MulliganAuditConfig, mulligan_audit_compiled_deck};
pub use oracle_search::{GapConfig, OracleConfig, gap_compiled_deck, oracle_compiled_deck};

pub use metrics::{
    DeckMetrics, ManaUtilization, MeanMedian, TurnDistribution, TurnPressure, TurnUtilization,
};

const GOLDFISH_PLAYER: PlayerId = PlayerId::new(0);
const OPPONENTS: [PlayerId; 3] = [PlayerId::new(1), PlayerId::new(2), PlayerId::new(3)];
const OPENING_HAND_SIZE: usize = 7;
const MAX_PAID_MULLIGANS: usize = 7;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoldfishResult {
    pub seed: u64,
    pub turns: u8,
    pub outcome: GoldfishOutcome,
    pub cards_drawn: usize,
    pub permanents_cast: usize,
    pub cards_remaining: usize,
}

fn cost_contains_sacrifice(cost: &Cost) -> bool {
    match cost {
        Cost::SacrificeSource => true,
        Cost::Composite(costs) => costs.iter().any(cost_contains_sacrifice),
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GoldfishOutcome {
    OpponentsDefeated,
    DeckPlayerDefeated,
    EmptyLibrary,
    TurnLimit,
}

fn pay_mana_activation_cost(
    simulation: &mut Simulation,
    source: CardInstanceId,
    cost: &Cost,
) -> Result<bool> {
    let costs = match cost {
        Cost::TapSource => vec![cost],
        Cost::Composite(costs) => costs.iter().collect(),
        _ => bail!("unsupported mana activation cost reached runtime: {cost:?}"),
    };
    let life_payment = costs
        .iter()
        .find_map(|cost| match cost {
            Cost::PayLife(amount) => Some(i32::from(*amount)),
            _ => None,
        })
        .unwrap_or_default();
    let player = simulation.state.player(GOLDFISH_PLAYER)?;
    if player.eliminated
        || (life_payment > 0 && player.life < life_payment)
        || (life_payment > 0 && player.life_payments_prohibited)
        || (cost_contains_sacrifice(cost)
            && simulation.state.prohibited_sacrifices.contains(&source))
    {
        return Ok(false);
    }

    if !tap_symbol_available(simulation, source, GOLDFISH_PLAYER)? {
        return Ok(false);
    }
    if !tap_permanent(simulation, source)? {
        return Ok(false);
    }
    if life_payment > 0 {
        simulation.state.player_mut(GOLDFISH_PLAYER)?.life -= life_payment;
    }
    if costs
        .iter()
        .any(|cost| matches!(cost, Cost::SacrificeSource))
    {
        let owner = simulation.state.card(source)?.owner;
        simulation.state.move_card(source, Zone::Graveyard(owner))?;
    }
    Ok(true)
}

#[derive(Clone, Debug, Serialize)]
pub struct GoldfishBenchmark {
    pub games: usize,
    pub max_turns: u8,
    pub elapsed_ms: u128,
    pub games_per_second: f64,
    pub median_game_ns: u128,
    pub p95_game_ns: u128,
    pub completed_games: usize,
    pub outcome_counts: GoldfishOutcomeCounts,
    pub turn_histogram: BTreeMap<u8, usize>,
    pub median_own_turns: u8,
    pub p95_own_turns: u8,
    pub result_sha256: String,
    /// Diagnostic per-turn instrumentation (`metrics`); not part of the result hash.
    pub mana_utilization: ManaUtilization,
    /// Knockout, pressure, resource and resilience metrics (`metrics::deck_metrics`);
    /// observation only, not part of the result hash.
    pub deck_metrics: DeckMetrics,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct GoldfishOutcomeCounts {
    pub opponents_defeated: usize,
    pub deck_player_defeated: usize,
    pub empty_library: usize,
    pub turn_limit: usize,
}

pub fn benchmark_compiled_deck(
    compiled_deck: &Path,
    commander_name: &str,
    games: usize,
    max_turns: u8,
) -> Result<GoldfishBenchmark> {
    let benchmark = run_benchmark(compiled_deck, commander_name, games, max_turns, false)?.0;
    validate_completion_gate(games, &benchmark.outcome_counts)?;
    if games >= 10_000 && benchmark.elapsed_ms > 60_000 {
        bail!(
            "10,000-game goldfish gate exceeded 60 seconds: {:.3}s",
            benchmark.elapsed_ms as f64 / 1000.0
        );
    }
    Ok(benchmark)
}

/// The versus benchmark (`versus`): the deck against the three opponent agents, 40 life
/// each. Same seeds as the passive goldfish benchmark (seed `n` = game `n`).
#[derive(Clone, Debug, Serialize)]
pub struct VersusBenchmark {
    pub games: usize,
    pub max_turns: u8,
    pub elapsed_ms: u128,
    /// Games the deck won (every opponent eliminated).
    pub wins: usize,
    pub win_rate: f64,
    /// Games lost to the opponents' damage (or the deck's own payments).
    pub losses: usize,
    pub empty_library: usize,
    pub turn_limit: usize,
    /// Own turn of the win, wins only.
    pub win_turn_histogram: BTreeMap<u8, usize>,
    pub mean_win_turn: f64,
    pub median_win_turn: u8,
    pub p95_win_turn: u8,
    /// Own turn of the loss, losses only.
    pub loss_turn_histogram: BTreeMap<u8, usize>,
    pub result_sha256: String,
    /// Opponent-agent and combat event counts, plus the shared instrumentation.
    pub mana_utilization: ManaUtilization,
    /// Knockout, pressure, resource and resilience metrics (`metrics::deck_metrics`).
    pub deck_metrics: DeckMetrics,
}

pub fn benchmark_versus(
    compiled_deck: &Path,
    commander_name: &str,
    games: usize,
    max_turns: u8,
) -> Result<VersusBenchmark> {
    let (benchmark, results) =
        run_benchmark(compiled_deck, commander_name, games, max_turns, true)?;
    let mut win_turns: Vec<u8> = results
        .iter()
        .filter(|result| result.outcome == GoldfishOutcome::OpponentsDefeated)
        .map(|result| result.turns)
        .collect();
    win_turns.sort_unstable();
    let mut win_turn_histogram = BTreeMap::new();
    for turn in &win_turns {
        *win_turn_histogram.entry(*turn).or_default() += 1;
    }
    let mut loss_turn_histogram = BTreeMap::new();
    for result in &results {
        if result.outcome == GoldfishOutcome::DeckPlayerDefeated {
            *loss_turn_histogram.entry(result.turns).or_default() += 1;
        }
    }
    let at = |percentile: usize| {
        if win_turns.is_empty() {
            0
        } else {
            win_turns[(win_turns.len() - 1) * percentile / 100]
        }
    };
    let counts = &benchmark.outcome_counts;
    Ok(VersusBenchmark {
        games,
        max_turns,
        elapsed_ms: benchmark.elapsed_ms,
        wins: counts.opponents_defeated,
        win_rate: counts.opponents_defeated as f64 / games.max(1) as f64,
        losses: counts.deck_player_defeated,
        empty_library: counts.empty_library,
        turn_limit: counts.turn_limit,
        mean_win_turn: if win_turns.is_empty() {
            0.0
        } else {
            win_turns.iter().map(|turn| f64::from(*turn)).sum::<f64>() / win_turns.len() as f64
        },
        median_win_turn: at(50),
        p95_win_turn: at(95),
        win_turn_histogram,
        loss_turn_histogram,
        result_sha256: benchmark.result_sha256,
        mana_utilization: benchmark.mana_utilization,
        deck_metrics: benchmark.deck_metrics,
    })
}

fn run_benchmark(
    compiled_deck: &Path,
    commander_name: &str,
    games: usize,
    max_turns: u8,
    versus_mode: bool,
) -> Result<(GoldfishBenchmark, Vec<GoldfishResult>)> {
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
    validate_benchmark_request(games, max_turns)?;
    validate_compiled_deck_metadata(&deck)?;
    let definitions = expand_deck(&deck)?;
    validate_runtime_capabilities(&definitions)?;
    let commander_index = resolve_commander_index(&deck, commander_name)?;

    let started = Instant::now();
    let mut durations = Vec::with_capacity(games);
    let mut hasher = Sha256::new();
    let mut results = Vec::with_capacity(games);
    let mut game_metrics = Vec::with_capacity(games);
    // Diagnostics for paired A/B runs on fresh seeds: `CIC_SEED_OFFSET=n` plays seeds n+1..n+games
    // (the result hash then differs from the gate's seeds 1..games), and `CIC_GAME_LOG=path`
    // writes one `seed<TAB>own_turns` line per game.
    let seed_offset: u64 = std::env::var("CIC_SEED_OFFSET")
        .ok()
        .map(|value| value.parse().expect("CIC_SEED_OFFSET"))
        .unwrap_or(0);
    let game_log_path = std::env::var("CIC_GAME_LOG").ok();
    let mut game_log = String::new();
    let turn_log_path = std::env::var("CIC_TURN_LOG").ok();
    let mut turn_log = String::new();
    for game_number in 0..games {
        let game_started = Instant::now();
        let seed = seed_offset + game_number as u64 + 1;
        let (result, metrics) =
            simulate_mode(&definitions, commander_index, seed, max_turns, versus_mode)
                .with_context(|| format!("game seed {seed}"))?;
        if game_log_path.is_some() {
            game_log.push_str(&format!("{seed}\t{:?}\t{}\n", result.outcome, result.turns));
        }
        if turn_log_path.is_some() {
            turn_log.push_str(&metrics::turn_log_lines(seed, &metrics));
        }
        durations.push(game_started.elapsed());
        hasher.update(serde_json::to_vec(&result)?);
        results.push(result);
        game_metrics.push(metrics);
    }
    let elapsed = started.elapsed();
    if let Some(path) = &game_log_path {
        fs::write(path, &game_log).with_context(|| format!("write {path}"))?;
    }
    if let Some(path) = &turn_log_path {
        fs::write(path, &turn_log).with_context(|| format!("write {path}"))?;
    }
    durations.sort_unstable();
    let aggregation = aggregate_results(&results)?;
    let deck_metrics =
        metrics::deck_metrics(&game_metrics, aggregation.outcome_counts.empty_library);
    let benchmark = GoldfishBenchmark {
        games,
        max_turns,
        elapsed_ms: elapsed.as_millis(),
        games_per_second: games as f64 / elapsed.as_secs_f64(),
        median_game_ns: percentile(&durations, 50).as_nanos(),
        p95_game_ns: percentile(&durations, 95).as_nanos(),
        completed_games: aggregation.completed_games,
        outcome_counts: aggregation.outcome_counts,
        turn_histogram: aggregation.turn_histogram,
        median_own_turns: aggregation.median_own_turns,
        p95_own_turns: aggregation.p95_own_turns,
        result_sha256: format!("{:x}", hasher.finalize()),
        mana_utilization: metrics::aggregate(&game_metrics),
        deck_metrics,
    };
    Ok((benchmark, results))
}

#[derive(Debug, PartialEq, Eq)]
struct ResultAggregation {
    completed_games: usize,
    outcome_counts: GoldfishOutcomeCounts,
    turn_histogram: BTreeMap<u8, usize>,
    median_own_turns: u8,
    p95_own_turns: u8,
}

fn aggregate_results(results: &[GoldfishResult]) -> Result<ResultAggregation> {
    let mut outcome_counts = GoldfishOutcomeCounts::default();
    let mut turn_histogram: BTreeMap<u8, usize> = BTreeMap::new();
    let mut completed_turns = Vec::new();
    for result in results {
        let count = turn_histogram.entry(result.turns).or_default();
        *count = count.checked_add(1).context("turn histogram overflow")?;
        let outcome_count = match result.outcome {
            GoldfishOutcome::OpponentsDefeated => &mut outcome_counts.opponents_defeated,
            GoldfishOutcome::DeckPlayerDefeated => &mut outcome_counts.deck_player_defeated,
            GoldfishOutcome::EmptyLibrary => &mut outcome_counts.empty_library,
            GoldfishOutcome::TurnLimit => &mut outcome_counts.turn_limit,
        };
        *outcome_count = outcome_count
            .checked_add(1)
            .context("outcome count overflow")?;
        if result.outcome != GoldfishOutcome::TurnLimit {
            completed_turns.push(result.turns);
        }
    }
    completed_turns.sort_unstable();
    let completed_games = completed_turns.len();
    let percentile_turns = |percentile: usize| {
        if completed_turns.is_empty() {
            0
        } else {
            completed_turns[(completed_turns.len() - 1) * percentile / 100]
        }
    };
    Ok(ResultAggregation {
        completed_games,
        outcome_counts,
        turn_histogram,
        median_own_turns: percentile_turns(50),
        p95_own_turns: percentile_turns(95),
    })
}

fn validate_completion_gate(games: usize, counts: &GoldfishOutcomeCounts) -> Result<()> {
    if games >= 10_000 && counts.turn_limit > 0 {
        bail!(
            "10,000-game goldfish gate rejects {} turn-limit censored runs",
            counts.turn_limit
        );
    }
    Ok(())
}

#[derive(Clone, Debug)]
struct Simulation {
    state: GameState,
    /// Shared copy-on-write: every transaction clones the `Simulation`, and the definitions
    /// change only when a token is created.
    definitions: Arc<IdMap<CardInstanceId, CardDefinition>>,
    commander: CardInstanceId,
    seed: u64,
    cards_drawn: usize,
    permanents_cast: usize,
    turns_played: u8,
    outcome: GoldfishOutcome,
    living_opponents: BTreeSet<PlayerId>,
    commander_damage: BTreeMap<PlayerId, u32>,
    ability_stack: Vec<PendingAbility>,
    /// The permanent spell whose resolution is entering the battlefield right now (set by the
    /// cast paths around `enter_battlefield` and `queue_entry_triggers`), so a "when this
    /// enters, if you cast it" trigger (The One Ring) sees that it was cast; `None` for every
    /// other entry (lands, puts, searches, tokens).
    resolving_cast: Option<CardInstanceId>,
    /// The goldfish player has protection from everything until its next turn begins (The
    /// One Ring's cast trigger, CR 702.16j): all damage that would be dealt to it is
    /// prevented. Life payments and life loss are not damage and still happen.
    protected_until_next_turn: bool,
    /// Colors of creature tokens the goldfish created (a token's `CardDefinition` has no mana
    /// cost, so its colors cannot be read from it); absent means colorless.
    token_colors: BTreeMap<CardInstanceId, Vec<crate::ir::Color>>,
    /// Abilities a permanent gained for as long as it stays the same object (Urza's Saga's
    /// chapters I and II, `etali_saga::gain_ability`), keyed by card, with the object id.
    gained_abilities: BTreeMap<CardInstanceId, (u64, Vec<Ability>)>,
    /// Transformed permanents (Etali, Primal Sickness) with their object id and front face.
    transformed: BTreeMap<CardInstanceId, (u64, CardDefinition)>,
    /// Opponent libraries (seat order), shuffled the first time an Etali needs them
    /// (`etali_saga::materialize_opponent_libraries`); empty until then.
    opponent_libraries: Vec<etali_saga::OpponentLibrary>,
    /// Cards each opponent has drawn (7 opening + 1 per turn), seat order.
    opponent_draws: [u32; 3],
    /// Versus mode (`versus`): opponents take turns and block. `None` is the passive goldfish.
    versus: Option<Box<versus::Versus>>,
    /// Observation-only instrumentation (`metrics`); never read by a policy decision.
    metrics: metrics::GameMetrics,
    #[cfg(test)]
    mulligans_taken: usize,
    #[cfg(test)]
    policy_activations: usize,
    #[cfg(test)]
    optional_payments: usize,
    /// Rings of Brighthearth copies paid for (`brighthearth_rings`).
    #[cfg(test)]
    rings_copies: usize,
}

#[derive(Clone, Debug)]
struct PendingAbility {
    controller: PlayerId,
    effects: Vec<Effect>,
    /// The permanent whose triggered ability this is; required by source-relative effects
    /// (`UntapSource`, `DoIfCostPaid`) and intervening-if conditions.
    source: Option<CardInstanceId>,
    /// Intervening-if condition, rechecked on resolution (CR 603.4).
    intervening_if: Option<Condition>,
}

fn tap_permanent(simulation: &mut Simulation, source: CardInstanceId) -> Result<bool> {
    let controller = simulation.state.object(source)?.controller;
    if !simulation.state.tap(source)? {
        return Ok(false);
    }
    if simulation.state.object(source)?.abilities_removed {
        return Ok(true);
    }
    let definition = &simulation.definitions[&source];
    for ability in &definition.abilities {
        if ability.kind == AbilityKind::Triggered
            && ability
                .trigger
                .as_ref()
                .is_some_and(|trigger| trigger.event == TriggerEvent::PermanentTapped)
        {
            simulation.ability_stack.push(PendingAbility {
                controller,
                effects: ability.effects.clone(),
                source: Some(source),
                intervening_if: None,
            });
        }
    }
    Ok(true)
}

fn resolve_pending_abilities(simulation: &mut Simulation) -> Result<()> {
    while !simulation.ability_stack.is_empty() {
        // Urza's Saga's chapter III response window (`etali_saga::respond_to_chapter_three`).
        if let Some(saga) = etali_saga::top_is_chapter_three(simulation) {
            etali_saga::respond_to_chapter_three(simulation, saga)?;
            if simulation.outcome != GoldfishOutcome::TurnLimit {
                break;
            }
        }
        resolve_top_ability(simulation, LibrarySearchChoice::FirstLegal, false)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
    }
    etali_saga::saga_state_based_actions(simulation)?;
    etali_saga::restore_transformed(simulation)?;
    etali_saga::remove_cards_of_eliminated_owners(simulation)?;
    put_illegal_auras_into_graveyards(simulation)?;
    unattach_illegal_equipment(simulation)?;
    Ok(())
}

fn resolve_top_ability(
    simulation: &mut Simulation,
    choice: LibrarySearchChoice,
    countered: bool,
) -> Result<()> {
    let ability = simulation
        .ability_stack
        .last()
        .context("no pending ability to resolve")?
        .clone();
    let mut next = simulation.clone();
    next.ability_stack.pop();
    let mut before = battlefield_objects(&next)?;
    let condition_holds = match (&ability.intervening_if, ability.source) {
        (None, _) => true,
        // The ability's controller (fixed when it triggered), even if the source has left.
        (Some(Condition::ControlsCreatureWithPowerAtLeast(power)), Some(_)) => {
            controls_creature_with_power_at_least(&next, ability.controller, *power)?
        }
        (Some(Condition::ControlsArtifactsAtLeast(count)), Some(_)) => {
            controls_artifacts_at_least(&next, ability.controller, *count)?
        }
        (Some(condition), Some(source)) => intervening_if_holds(&next, source, condition)?,
        (Some(_), None) => bail!("intervening-if trigger has no source"),
    };
    if !countered && condition_holds && !next.state.player(ability.controller)?.eliminated {
        for effect in ability.effects {
            match effect {
                Effect::UntapSource => {
                    let source = ability
                        .source
                        .context("untap-source trigger has no source")?;
                    if next.state.zone_of(source)? == Zone::Battlefield {
                        next.state.untap(source)?;
                    }
                }
                Effect::DoIfCostPaid { cost, effect } => {
                    let source = ability
                        .source
                        .context("optional-payment trigger has no source")?;
                    if *effect != Effect::UntapSource || ability.controller != GOLDFISH_PLAYER {
                        bail!("unsupported optional payment reached runtime");
                    }
                    pay_to_untap_source(&mut next, source, &cost)?;
                    if next.outcome != GoldfishOutcome::TurnLimit {
                        break;
                    }
                }
                Effect::SearchLibraryPut { .. } => {
                    let entry = EntryChoice::ConserveLife;
                    next.state.resolve_library_search_with_entry_choice(
                        ability.controller,
                        &effect,
                        &next.definitions,
                        choice.clone(),
                        entry,
                    )?;
                }
                Effect::DealDamage {
                    player: AffectedPlayer::Controller,
                    amount,
                } => {
                    // Protection from everything prevents the damage (CR 702.16j).
                    if !(ability.controller == GOLDFISH_PLAYER && next.protected_until_next_turn) {
                        let life = next.state.player(ability.controller)?.life;
                        next.state.player_mut(ability.controller)?.life = life
                            .checked_sub(i32::from(amount))
                            .context("triggered damage underflow")?;
                    }
                }
                // The One Ring's "you lose 1 life for each burden counter on The One Ring"
                // (`ir::is_one_ring_upkeep_trigger`): life loss, not damage, so protection
                // does not stop it. Burden comes from the draw (`forge_ring::activate_ring_draw`).
                Effect::ControllerLosesLifePerSourceCounter { counter } => {
                    let source = ability
                        .source
                        .context("per-counter life-loss trigger has no source")?;
                    if next.state.zone_of(source)? != Zone::Battlefield {
                        bail!("per-counter life loss without its source has no goldfish support");
                    }
                    let count = next
                        .state
                        .object(source)?
                        .counters
                        .get(counter.game_counter_name())
                        .copied()
                        .unwrap_or_default();
                    let loss = i32::try_from(count).context("counter count exceeds i32")?;
                    if ability.controller == GOLDFISH_PLAYER {
                        forge_ring::count(&mut next, "ring-burden-life-lost", count as usize);
                    }
                    let life = next.state.player(ability.controller)?.life;
                    next.state.player_mut(ability.controller)?.life =
                        life.checked_sub(loss).context("life loss underflow")?;
                }
                Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn => {
                    if ability.controller != GOLDFISH_PLAYER {
                        bail!("player protection of a passive opponent reached runtime");
                    }
                    next.protected_until_next_turn = true;
                }
                Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount,
                } => {
                    let life = next.state.player(ability.controller)?.life;
                    next.state.player_mut(ability.controller)?.life = life
                        .checked_add(i32::from(amount))
                        .context("triggered life overflow")?;
                }
                Effect::AddManaForEachControlledPermanent {
                    mana,
                    player,
                    card_types,
                } => {
                    let receiver = match player {
                        AffectedPlayer::ActivePlayer => next.state.turn.active_player,
                        AffectedPlayer::Controller => ability.controller,
                        _ => bail!("unsupported mana-for-each-permanent player reached runtime"),
                    };
                    let mana = game_mana(mana).context("generic mana reached runtime")?;
                    if !next.state.player(receiver)?.eliminated {
                        let mut count = 0u32;
                        for card in next.state.cards_in(Zone::Battlefield).to_vec() {
                            if next.state.object(card)?.controller == receiver
                                && dynamic_characteristics(&next, card)?
                                    .card_types
                                    .iter()
                                    .any(|kind| card_types.contains(kind))
                            {
                                count += 1;
                            }
                        }
                        if count > 0 {
                            next.state.player_mut(receiver)?.add_mana(mana, count)?;
                        }
                    }
                }
                Effect::PutFromHandOntoBattlefield {
                    optional: true,
                    maximum: None,
                    ..
                } => {
                    if ability.controller != GOLDFISH_PLAYER {
                        bail!("put-from-hand trigger of a passive opponent reached runtime");
                    }
                    put_all_from_hand(&mut next, &effect)?;
                }
                // Bonehoard Dracosaur's upkeep trigger (`resolve_dracosaur_upkeep`).
                Effect::ExileTopMayPlayThisTurnCreateTokensByKind {
                    count,
                    land_token,
                    nonland_token,
                } => {
                    if ability.controller != GOLDFISH_PLAYER {
                        bail!("exile-and-play trigger of a passive opponent reached runtime");
                    }
                    resolve_dracosaur_upkeep(&mut next, count, &land_token, &nonland_token)?;
                }
                // Trumpeting Carnosaur's discover (`resolve_discover`); the cast spell's entry
                // triggers are queued below with `resolving_cast` set.
                Effect::Discover { amount } => {
                    if ability.controller != GOLDFISH_PLAYER {
                        bail!("discover of a passive opponent reached runtime");
                    }
                    resolve_discover(&mut next, amount)?;
                }
                // Coercive Portal's will-of-the-council vote: every player's vote comes from
                // the opponent predictor (`opponent::predict_portal_votes`).
                Effect::VoteCarnageOrHomage => {
                    if ability.controller != GOLDFISH_PLAYER {
                        bail!("vote trigger of a passive opponent reached runtime");
                    }
                    let source = ability.source.context("vote trigger has no source")?;
                    opponent::resolve_portal_vote(&mut next, source)?;
                    if next.outcome != GoldfishOutcome::TurnLimit {
                        break;
                    }
                }
                // Garruk's Uprising's draws; an empty library ends the game like every other
                // goldfish draw.
                Effect::DrawCards { amount } => {
                    if ability.controller != GOLDFISH_PLAYER {
                        bail!("draw trigger of a passive opponent reached runtime");
                    }
                    draw_cards(&mut next, amount)?;
                    if next.outcome != GoldfishOutcome::TurnLimit {
                        break;
                    }
                }
                // Urza's Saga's chapters I and II.
                Effect::SourceGainsAbility { ability: gained } => {
                    let source = ability
                        .source
                        .context("gained-ability trigger has no source")?;
                    etali_saga::gain_ability(&mut next, source, &gained)?;
                }
                // Urza's Saga's chapter III; the found artifact's entry triggers are queued
                // below.
                Effect::SearchLibraryPutArtifactWithManaCost { costs } => {
                    etali_saga::resolve_saga_search(&mut next, ability.controller, &costs)?;
                }
                // Etali, Primal Conqueror's enters trigger: its free spells resolve (with their
                // own entry triggers) inside, so the entry snapshot is taken again after it.
                Effect::EachPlayerExilesUntilNonlandYouMayCastFree => {
                    etali_saga::resolve_etali_trigger(&mut next, ability.controller)?;
                    before = battlefield_objects(&next)?;
                    if next.outcome != GoldfishOutcome::TurnLimit {
                        break;
                    }
                }
                _ => bail!("unsupported pending ability effect reached runtime"),
            }
        }
    }
    // Permanents put onto the battlefield by this ability trigger in turn; their triggers
    // go above everything still pending and resolve next.
    queue_entry_triggers(&mut next, &before)?;
    // A discovered spell's "if you cast it" was answered while queueing.
    next.resolving_cast = None;
    check_player_defeat(&mut next, ability.controller)?;
    next.state.validate_invariants()?;
    *simulation = next;
    Ok(())
}

/// The goldfish player draws `amount` cards; drawing from an empty library ends the game with
/// `EmptyLibrary`.
fn draw_cards(simulation: &mut Simulation, amount: u8) -> Result<()> {
    for _ in 0..amount {
        if simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .is_empty()
        {
            simulation.outcome = GoldfishOutcome::EmptyLibrary;
            break;
        }
        simulation.state.draw_card(GOLDFISH_PLAYER)?;
        simulation.cards_drawn = simulation
            .cards_drawn
            .checked_add(1)
            .context("cards-drawn counter overflow")?;
    }
    Ok(())
}

/// An intervening-if condition on resolution. Like XMage's `SourceTappedCondition`, a source
/// that left the battlefield is neither tapped nor untapped.
fn intervening_if_holds(
    simulation: &Simulation,
    source: CardInstanceId,
    condition: &Condition,
) -> Result<bool> {
    if matches!(condition, Condition::SourceTapped(_))
        && simulation.state.zone_of(source)? != Zone::Battlefield
    {
        return Ok(false);
    }
    activation_condition_holds(simulation, source, Some(condition))
}

/// Every battlefield card with its current object, to detect what entered across a step.
fn battlefield_objects(simulation: &Simulation) -> Result<BTreeMap<CardInstanceId, u64>> {
    simulation
        .state
        .cards_in(Zone::Battlefield)
        .iter()
        .map(|card| Ok((*card, simulation.state.card(*card)?.object_id.get())))
        .collect()
}

/// Put the entry triggers of every permanent that entered since `before` (a new card, or a
/// new object for the same card) on the pending stack, entering permanents in battlefield
/// order, mirroring the engine's `queue_entry_triggers`: for each entering permanent, first
/// its own "when this enters" triggers (`TriggerEvent::EntersBattlefield`; validated by
/// `validate_enters_trigger`), whose creature-power intervening-if is checked now and again on
/// resolution, then one "whenever a creature with power N or greater you control enters"
/// trigger (`TriggerEvent::ControlledCreatureEnters`) per battlefield source with abilities
/// controlled by the entering creature's controller (sources that entered at the same time
/// included), with the creature's power read from its current characteristics. Callers
/// resolve them with `resolve_pending_abilities`. Ability-less permanents and eliminated
/// players' permanents do not trigger.
fn queue_entry_triggers(
    simulation: &mut Simulation,
    before: &BTreeMap<CardInstanceId, u64>,
) -> Result<()> {
    let battlefield = simulation.state.cards_in(Zone::Battlefield).to_vec();
    for card in battlefield.iter().copied() {
        let object = simulation.state.object(card)?;
        if before.get(&card) == Some(&simulation.state.card(card)?.object_id.get())
            || simulation.state.player(object.controller)?.eliminated
        {
            continue;
        }
        let controller = object.controller;
        let abilities_removed = object.abilities_removed;
        // "As this Saga enters, add a lore counter" (Urza's Saga's chapter I).
        etali_saga::saga_entered(simulation, card)?;
        if !abilities_removed {
            for ability in &simulation.definitions[&card].abilities {
                let Some(trigger) = ability.trigger.as_ref().filter(|trigger| {
                    ability.kind == AbilityKind::Triggered
                        && trigger.event == TriggerEvent::EntersBattlefield
                }) else {
                    continue;
                };
                // The creature-power intervening-if is checked now and again on resolution.
                let holds = match &trigger.condition {
                    None => true,
                    Some(condition @ Condition::ControlsCreatureWithPowerAtLeast(_)) => {
                        activation_condition_holds(simulation, card, Some(condition))?
                    }
                    Some(Condition::SourceWasCast) => simulation.resolving_cast == Some(card),
                    Some(_) => bail!("unsupported conditional ETB trigger reached runtime"),
                };
                if !holds {
                    continue;
                }
                // Whether the permanent was cast can't change before resolution, so that
                // intervening-if needs no recheck.
                let intervening_if = trigger
                    .condition
                    .clone()
                    .filter(|condition| *condition != Condition::SourceWasCast);
                simulation.ability_stack.push(PendingAbility {
                    controller,
                    effects: goldfish_mode_effects(ability)?,
                    source: Some(card),
                    intervening_if,
                });
            }
        }
        let entering = dynamic_characteristics(simulation, card)?;
        if !entering.card_types.contains(&CardType::Creature) {
            continue;
        }
        for watcher in battlefield.iter().copied() {
            let watcher_object = simulation.state.object(watcher)?;
            if watcher_object.abilities_removed || watcher_object.controller != controller {
                continue;
            }
            for ability in &simulation.definitions[&watcher].abilities {
                let Some(trigger) = &ability.trigger else {
                    continue;
                };
                // Vaultborn Tyrant's "whenever this or another creature with power 4 or
                // greater you control enters" (XMage `EntersBattlefieldThisOrAnotherTriggered
                // Ability`): the source itself triggers whatever its power; another creature
                // only with the minimum power.
                let (minimum_power, this_triggers) = match trigger.event {
                    TriggerEvent::ControlledCreatureEnters { minimum_power } => {
                        (minimum_power, false)
                    }
                    TriggerEvent::ThisOrAnotherControlledCreatureEnters { minimum_power } => {
                        (minimum_power, true)
                    }
                    _ => continue,
                };
                if ability.kind != AbilityKind::Triggered || trigger.condition.is_some() {
                    bail!("unsupported creature-enters trigger reached runtime");
                }
                if !(this_triggers && watcher == card) && entering.power < i32::from(minimum_power)
                {
                    continue;
                }
                simulation.ability_stack.push(PendingAbility {
                    controller,
                    effects: ability.effects.clone(),
                    source: Some(watcher),
                    intervening_if: None,
                });
            }
        }
    }
    Ok(())
}

/// The effects a goldfish ETB trigger puts on the stack. A modal trigger chooses its mode as
/// it is put on the stack (CR 700.2a); the only supported one is The Mightstone and
/// Weakstone's "draw N, or target creature gets +X/+Y until end of turn"
/// (`is_modal_draw_or_boost_trigger`), and the goldfish policy always chooses the draw: goldfish
/// opponents control no creatures, so the boost mode could only target the goldfish player's
/// own creatures (or have no legal target at all), which never advances a goldfish game.
fn goldfish_mode_effects(ability: &Ability) -> Result<Vec<Effect>> {
    match ability.effects.as_slice() {
        [Effect::Modal { modes }] => {
            if !crate::ir::is_modal_draw_or_boost_trigger(ability) {
                bail!("unsupported modal ETB trigger reached runtime");
            }
            Ok(modes[0].effects.clone())
        }
        effects => Ok(effects.to_vec()),
    }
}

/// Deterministic goldfish policy for "put any number of <type> cards from your hand onto the
/// battlefield" (Ghalta's ETB trigger): put EVERY eligible card — each card in the goldfish
/// player's hand that matches the filter, is a permanent card, and is not a held card
/// (`is_castable_card`: held cards such as Coercive Portal are never cast OR
/// put onto the battlefield, the same rule the library-put policies apply) — at once. Putting a
/// permanent for free never costs the goldfish anything it could otherwise use, so all is the
/// best choice. The cards enter through the shared entry path (entry replacements apply;
/// untapped unless the effect says tapped) and are summoning sick as usual. Their own ETB
/// triggers are queued by the caller (`resolve_top_ability`) and resolve next; a card with an
/// ETB trigger the goldfish cannot run was already rejected by `validate_enters_trigger`.
fn put_all_from_hand(simulation: &mut Simulation, effect: &Effect) -> Result<()> {
    let Effect::PutFromHandOntoBattlefield { filter, .. } = effect else {
        bail!("put-all policy reached a different effect");
    };
    let selected: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .iter()
        .copied()
        .filter(|card| {
            let definition = &simulation.definitions[card];
            filter.matches(definition)
                && crate::game::is_permanent_card(definition)
                && is_castable_card(definition)
        })
        .collect();
    simulation.state.put_from_hand_onto_battlefield(
        GOLDFISH_PLAYER,
        effect,
        &simulation.definitions,
        LibrarySearchChoice::Select(selected),
        EntryChoice::FirstLegal,
    )?;
    check_player_defeat(simulation, GOLDFISH_PLAYER)
}

/// Deterministic goldfish policy for "you may pay {N}. If you do, untap this" (Mana Vault's
/// upkeep `DoIfCostPaid`): pay if and only if
///
/// 1. the source is still on the battlefield and tapped — untapping an untapped source gains
///    nothing (XMage's choose hint), so the payment is declined; and
/// 2. the full cost can be planned (`plan_mana_sources`) from the goldfish player's pool and
///    *other* untapped mana sources — the tapped source itself can never fund its own untap.
///
/// Otherwise the payment is declined and nothing happens; declining is the documented
/// choice, never a silent skip. Paying taps the planned sources during the upkeep, so they
/// stay tapped for the rest of the turn, and any excess mana they produce empties with the
/// upkeep's mana pool. Mana-ability triggers (e.g. painland damage) resolve as usual.
fn pay_to_untap_source(
    simulation: &mut Simulation,
    source: CardInstanceId,
    cost: &Cost,
) -> Result<()> {
    let Cost::Mana(symbols) = cost else {
        bail!("unsupported optional payment cost reached runtime: {cost:?}");
    };
    if simulation.state.zone_of(source)? != Zone::Battlefield
        || !simulation.state.object(source)?.tapped
    {
        return Ok(());
    }
    let Some(plan) = plan_mana_sources(simulation, symbols, 0)? else {
        return Ok(());
    };
    if plan.iter().any(|(mana_source, _)| *mana_source == source) {
        bail!("optional untap payment planned to tap its own tapped source");
    }
    for (mana_source, mana_ability) in plan {
        if !pay_mana_activation_cost(simulation, mana_source, &mana_ability.cost)? {
            bail!("validated optional payment plan became unpayable");
        }
        execute_mana_ability(simulation, mana_source, &mana_ability, Some(symbols))?;
        check_player_defeat(simulation, GOLDFISH_PLAYER)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
    }
    // Mana-ability triggers (painland damage) wait on the ability stack until the payment is
    // complete; resolving them mid-payment would also resolve other pending upkeep triggers
    // (a second Mana Vault's untap), which could tap sources this plan still needs.
    pay_cost(&mut simulation.state, symbols, 0, false)?;
    simulation.state.untap(source)?;
    #[cfg(test)]
    {
        simulation.optional_payments += 1;
    }
    Ok(())
}

/// Put every "at the beginning of your upkeep/draw step" trigger of the active goldfish
/// player's permanents on the stack, in battlefield order (so they resolve last-first), then
/// resolve them. A trigger whose intervening-if condition is false when the step begins is
/// not put on the stack; a true one is rechecked on resolution.
fn run_step_triggers(simulation: &mut Simulation, event: TriggerEvent) -> Result<()> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || simulation.state.player(GOLDFISH_PLAYER)?.eliminated
    {
        return Ok(());
    }
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let object = simulation.state.object(card)?;
        if object.controller != GOLDFISH_PLAYER || object.abilities_removed {
            continue;
        }
        for ability in &simulation.definitions[&card].abilities {
            let Some(trigger) = ability
                .trigger
                .as_ref()
                .filter(|trigger| ability.kind == AbilityKind::Triggered && trigger.event == event)
            else {
                continue;
            };
            if let Some(condition) = &trigger.condition
                && !intervening_if_holds(simulation, card, condition)?
            {
                continue;
            }
            let pending = PendingAbility {
                controller: GOLDFISH_PLAYER,
                effects: ability.effects.clone(),
                source: Some(card),
                intervening_if: trigger.condition.clone(),
            };
            simulation.ability_stack.push(pending);
        }
    }
    resolve_pending_abilities(simulation)
}

/// Put every "at the beginning of [your|each player's] first main phase" trigger on the stack
/// and resolve them. Called on EVERY player's precombat main phase, including the passive
/// opponents' (their turns have a real precombat main phase in which they do nothing):
///
/// - `Controller`-scoped triggers fire only on their controller's turn; `EachPlayer`-scoped
///   ones (Blinkmoth Urn) fire on every player's.
/// - A trigger whose intervening-if is false when the phase begins is not put on the stack; a
///   true one is rechecked on resolution. Triggers of eliminated players' or ability-less
///   permanents do not fire.
/// - Stack order is APNAP (CR 603.3b), each player's in battlefield order; nothing can
///   respond in goldfish, so resolution follows immediately.
///
/// Policy for the resulting mana: on the goldfish player's turn it sits in their pool and the
/// main-phase spender plans from the pool before tapping sources; it empties when the phase
/// ends (`transition_to`). Mana given to a passive opponent is inert and likewise empties when
/// their precombat main phase ends. There are no choices to make.
fn run_first_main_triggers(simulation: &mut Simulation) -> Result<()> {
    let active = simulation.state.turn.active_player;
    let order = [GOLDFISH_PLAYER, OPPONENTS[0], OPPONENTS[1], OPPONENTS[2]];
    let active_index = order
        .iter()
        .position(|player| *player == active)
        .context("active player is not a goldfish seat")?;
    for offset in 0..order.len() {
        let controller = order[(active_index + offset) % order.len()];
        if simulation.state.player(controller)?.eliminated {
            continue;
        }
        for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
            let object = simulation.state.object(card)?;
            if object.controller != controller || object.abilities_removed {
                continue;
            }
            for ability in &simulation.definitions[&card].abilities {
                let Some(trigger) = ability.trigger.as_ref().filter(|trigger| {
                    ability.kind == AbilityKind::Triggered
                        && trigger.event == TriggerEvent::BeginningOfFirstMain
                        && (trigger.scope == crate::ir::TriggerScope::EachPlayer
                            || controller == active)
                }) else {
                    continue;
                };
                if let Some(condition) = &trigger.condition
                    && !intervening_if_holds(simulation, card, condition)?
                {
                    continue;
                }
                let pending = PendingAbility {
                    controller,
                    effects: ability.effects.clone(),
                    source: Some(card),
                    intervening_if: trigger.condition.clone(),
                };
                simulation.ability_stack.push(pending);
            }
        }
    }
    resolve_pending_abilities(simulation)
}

fn check_player_defeat(simulation: &mut Simulation, controller: PlayerId) -> Result<()> {
    if simulation.state.player(controller)?.life <= 0 {
        simulation.state.player_mut(controller)?.eliminated = true;
        simulation
            .ability_stack
            .retain(|ability| ability.controller != controller);
        if controller == GOLDFISH_PLAYER {
            simulation.outcome = GoldfishOutcome::DeckPlayerDefeated;
        } else {
            simulation.living_opponents.remove(&controller);
        }
    }
    Ok(())
}

fn supported_search_activation(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && matches!(&ability.cost, Cost::Composite(costs)
            if costs.as_slice() == [Cost::TapSource, Cost::PayLife(1), Cost::SacrificeSource])
        && !ability.effects.is_empty()
        && ability
            .effects
            .iter()
            .all(|effect| validate_search_effect(effect, "activation").is_ok())
}

fn can_activate_search(
    simulation: &Simulation,
    source: CardInstanceId,
    ability_index: usize,
    controller: PlayerId,
) -> Result<bool> {
    let player = simulation.state.player(controller)?;
    let definition = simulation
        .definitions
        .get(&source)
        .context("missing source definition")?;
    let ability = definition
        .abilities
        .get(ability_index)
        .context("unknown ability index")?;
    if !supported_search_activation(ability) {
        bail!("unsupported activated-library-search ability");
    }
    Ok(!player.eliminated
        && !player.life_payments_prohibited
        && !simulation.state.prohibited_sacrifices.contains(&source)
        && player.life >= activation_life_payment(&ability.cost)
        && tap_symbol_available(simulation, source, controller)?
        && !simulation
            .state
            .prohibited_activated_names
            .contains(&definition.name))
}

fn tap_symbol_available(
    simulation: &Simulation,
    source: CardInstanceId,
    controller: PlayerId,
) -> Result<bool> {
    if simulation.state.zone_of(source)? != Zone::Battlefield {
        return Ok(false);
    }
    let object = simulation.state.object(source)?;
    let characteristics = dynamic_characteristics(simulation, source)?;
    Ok(!simulation.state.player(controller)?.eliminated
        && object.controller == controller
        && !object.abilities_removed
        && !object.tapped
        && (!object.summoning_sick
            || !characteristics.card_types.contains(&CardType::Creature)
            || characteristics.haste))
}

fn activate_search(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability_index: usize,
    controller: PlayerId,
) -> Result<()> {
    if !can_activate_search(simulation, source, ability_index, controller)? {
        bail!("activated-library-search costs or source restrictions are not satisfied");
    }
    let ability = simulation.definitions[&source].abilities[ability_index].clone();
    let mut next = simulation.clone();
    // Tap triggers go above the activated ability after all its costs are paid.
    let old_stack_len = next.ability_stack.len();
    tap_permanent(&mut next, source)?;
    next.state.player_mut(controller)?.life -= activation_life_payment(&ability.cost);
    let owner = next.state.card(source)?.owner;
    next.state.move_card(source, Zone::Graveyard(owner))?;
    next.ability_stack.insert(
        old_stack_len,
        PendingAbility {
            controller,
            effects: ability.effects,
            source: Some(source),
            intervening_if: None,
        },
    );
    check_player_defeat(&mut next, controller)?;
    next.state.validate_invariants()?;
    *simulation = next;
    Ok(())
}

impl Simulation {
    fn result(&self) -> GoldfishResult {
        GoldfishResult {
            seed: self.seed,
            turns: self.turns_played,
            outcome: self.outcome,
            cards_drawn: self.cards_drawn,
            permanents_cast: self.permanents_cast,
            cards_remaining: self.state.cards_in(Zone::Library(GOLDFISH_PLAYER)).len(),
        }
    }
}

#[cfg(test)]
fn simulate(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    max_turns: u8,
) -> Result<GoldfishResult> {
    Ok(simulate_with_metrics(deck, commander_index, seed, max_turns)?.0)
}

fn simulate_with_metrics(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    max_turns: u8,
) -> Result<(GoldfishResult, metrics::GameMetrics)> {
    simulate_mode(deck, commander_index, seed, max_turns, false)
}

/// One game, passive goldfish (`versus` false) or against the opponent agents.
fn simulate_mode(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    max_turns: u8,
    versus_mode: bool,
) -> Result<(GoldfishResult, metrics::GameMetrics)> {
    let mut simulation = prepare_game(deck, commander_index, seed)?;
    if versus_mode {
        versus::setup(&mut simulation)?;
    }
    play_turns(&mut simulation, max_turns)?;
    metrics::finish_game(&mut simulation)?;
    let result = simulation.result();
    Ok((result, simulation.metrics))
}

fn prepare_game(deck: &[CardDefinition], commander_index: usize, seed: u64) -> Result<Simulation> {
    if commander_index >= deck.len() {
        bail!(
            "commander index {commander_index} is outside deck length {}",
            deck.len()
        );
    }
    let mut state = GameState::new(
        [GOLDFISH_PLAYER, OPPONENTS[0], OPPONENTS[1], OPPONENTS[2]],
        seed,
    )?;
    let mut definitions = BTreeMap::new();
    let mut commander = None;

    for (index, definition) in deck.iter().enumerate() {
        let is_commander = index == commander_index;
        let zone = if is_commander {
            Zone::Command(GOLDFISH_PLAYER)
        } else {
            Zone::Library(GOLDFISH_PLAYER)
        };
        let card =
            state.register_card(definition.name.clone(), GOLDFISH_PLAYER, zone, is_commander)?;
        definitions.insert(card, definition.clone());
        if is_commander {
            commander = Some(card);
        }
    }

    state.shuffle_library(GOLDFISH_PLAYER)?;
    let opening_hand = london_mulligan(&mut state, &definitions)?;
    state.validate_invariants()?;
    Ok(Simulation {
        state,
        definitions: Arc::new(definitions.into_iter().collect()),
        commander: commander.context("commander disappeared during setup")?,
        seed,
        cards_drawn: opening_hand.cards_drawn,
        permanents_cast: 0,
        turns_played: 0,
        outcome: GoldfishOutcome::TurnLimit,
        living_opponents: OPPONENTS.into_iter().collect(),
        commander_damage: BTreeMap::new(),
        ability_stack: Vec::new(),
        resolving_cast: None,
        protected_until_next_turn: false,
        token_colors: BTreeMap::new(),
        gained_abilities: BTreeMap::new(),
        transformed: BTreeMap::new(),
        opponent_libraries: Vec::new(),
        opponent_draws: [OPENING_HAND_SIZE as u32; 3],
        versus: None,
        metrics: metrics::GameMetrics {
            mulligans: opening_hand.mulligans_taken,
            ..metrics::GameMetrics::default()
        },
        #[cfg(test)]
        mulligans_taken: opening_hand.mulligans_taken,
        #[cfg(test)]
        policy_activations: 0,
        #[cfg(test)]
        optional_payments: 0,
        #[cfg(test)]
        rings_copies: 0,
    })
}

fn resolve_commander_index(deck: &CompiledDeck, commander_name: &str) -> Result<usize> {
    if commander_name.trim().is_empty() {
        bail!("commander name cannot be empty");
    }
    let mut offset = 0;
    let mut matches = Vec::new();
    for card in &deck.cards {
        let definition = card
            .definition
            .as_ref()
            .with_context(|| format!("compiled deck card '{}' has no definition", card.name))?;
        if definition.name == commander_name {
            matches.push((offset, card.quantity, definition));
        }
        offset += card.quantity;
    }
    if matches.len() != 1 {
        bail!(
            "commander '{commander_name}' must match exactly one compiled deck definition, found {}",
            matches.len()
        );
    }
    let (index, quantity, definition) = matches[0];
    if quantity != 1 {
        bail!("commander '{commander_name}' must have quantity 1, found {quantity}");
    }
    if !definition.supertypes.contains(&Supertype::Legendary)
        || !definition.card_types.contains(&CardType::Creature)
    {
        bail!("commander '{commander_name}' must be a legendary creature");
    }
    Ok(index)
}

fn validate_benchmark_request(games: usize, max_turns: u8) -> Result<()> {
    if games == 0 {
        bail!("goldfish benchmark requires at least one game");
    }
    if max_turns == 0 {
        bail!("goldfish benchmark requires at least one turn");
    }
    Ok(())
}

fn validate_compiled_deck_metadata(deck: &CompiledDeck) -> Result<()> {
    if deck.xmage_commit.trim().is_empty() {
        bail!("compiled deck metadata xmage_commit cannot be empty");
    }
    if deck.cards.is_empty() {
        bail!("compiled deck metadata contains no card entries");
    }

    let mut total_cards = 0usize;
    let mut supported_cards = 0usize;
    let mut unsupported_cards = 0usize;
    for (index, card) in deck.cards.iter().enumerate() {
        let path = format!("compiled_deck.cards[{index}]");
        if card.name.trim().is_empty() {
            bail!("{path}.name cannot be empty");
        }
        if card.quantity == 0 {
            bail!("{path}.quantity must be greater than zero");
        }
        total_cards = total_cards
            .checked_add(card.quantity)
            .with_context(|| format!("{path}.quantity overflows total_cards"))?;
        match card.status {
            AuditStatus::Supported => {
                supported_cards = supported_cards
                    .checked_add(card.quantity)
                    .with_context(|| format!("{path}.quantity overflows supported_cards"))?;
                let definition = card.definition.as_ref().with_context(|| {
                    format!("{path}.definition is missing for a supported card")
                })?;
                if definition.name != card.name {
                    bail!(
                        "{path}.definition.name '{}' does not match metadata name '{}'",
                        definition.name,
                        card.name
                    );
                }
            }
            AuditStatus::Unsupported | AuditStatus::Missing | AuditStatus::Ambiguous => {
                unsupported_cards = unsupported_cards
                    .checked_add(card.quantity)
                    .with_context(|| format!("{path}.quantity overflows unsupported_cards"))?;
            }
        }
    }

    if deck.total_cards != total_cards {
        bail!(
            "compiled_deck.total_cards is {}, but card quantities sum to {total_cards}",
            deck.total_cards
        );
    }
    if deck.supported_cards != supported_cards {
        bail!(
            "compiled_deck.supported_cards is {}, but supported quantities sum to {supported_cards}",
            deck.supported_cards
        );
    }
    if deck.unsupported_cards != unsupported_cards {
        bail!(
            "compiled_deck.unsupported_cards is {}, but unsupported quantities sum to {unsupported_cards}",
            deck.unsupported_cards
        );
    }
    Ok(())
}

/// Two-faced cards (`CardDefinition::other_face`) are validated whole (`CardDefinition::
/// validate`) and the goldfish only ever uses their front face, a legal choice for both
/// supported kinds. Conservative documented policy:
///
/// - Cragcrown Pathway // Timbercrown Pathway (modal double-faced lands): always played as the
///   front face through the ordinary land drop (it taps for {R}); the back face ({G}) is never
///   chosen, so the goldfish may under-use it for green.
/// - Monster Manual // Zoological Study: the adventure is never cast (milling five and choosing
///   among milled creature cards would need a library-planning policy); Monster Manual is cast
///   as the {3}{G} artifact and its `{1}{G},{T}` put uses Quicksilver Amulet's `PutFromHand`
///   policy.
///
/// The goldfish never reads `other_face`, so no unchosen face is ever used.
fn validate_runtime_capabilities(deck: &[CardDefinition]) -> Result<()> {
    if deck.is_empty() {
        bail!("runtime deck cannot be empty");
    }
    for (card_index, card) in deck.iter().enumerate() {
        let card_path = format!("cards[{card_index}] '{}'", card.name);
        card.validate()
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("{card_path}: invalid card definition"))?;
        if card
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
            && (card.card_types != vec![CardType::Sorcery]
                || card.abilities.len() != 1
                || card.abilities[0].kind != AbilityKind::Spell)
            && !is_held_removal_instant(card)
            && !is_held_utility_spell(card)
            && !crate::ir::is_vandalblast_card(card)
            && !is_held_alt_cost_modal_card(card)
            && !is_held_random_spell_card(card)
            && !crate::ir::is_counter_target_spell_card(card)
        {
            bail!("{card_path}.card_types: unsupported spell configuration");
        }
        if card.abilities.iter().any(is_land_trigger_overload_part)
            && !crate::ir::is_yavimaya_card(card)
            && !is_held_land_trigger_overload_card(card)
        {
            bail!(
                "{card_path}: unsupported all-lands-Forest, land-played, or overload configuration"
            );
        }
        if card.abilities.iter().any(is_vehicle_historic_part)
            && !crate::ir::is_mole_module_card(card)
            && !crate::ir::is_displaced_dinosaurs_card(card)
        {
            bail!(
                "{card_path}: unsupported menace, crew, combat-damage mill, or historic-entry configuration"
            );
        }
        if card.abilities.iter().any(is_cube_rings_part)
            && !crate::ir::is_cosmic_cube_card(card)
            && !crate::ir::is_rings_of_brighthearth_card(card)
            && !crate::ir::is_tyrranax_rex_card(card)
        {
            bail!(
                "{card_path}: unsupported ward, attack look-and-cast, or activation-copy configuration"
            );
        }
        if card.abilities.iter().any(is_held_lands_part)
            && !crate::ir::is_command_beacon_card(card)
            && !crate::ir::is_horizon_of_progress_card(card)
            && !crate::ir::is_forsaken_monument_card(card)
            && !crate::ir::is_hanweir_battlements_card(card)
        {
            bail!(
                "{card_path}: unsupported command-zone, any-type land mana, colorless-mana, haste-grant, or meld configuration"
            );
        }
        if card.abilities.iter().any(is_held_upkeep_draw_part)
            && !is_held_upkeep_draw_card(card)
            && !is_immortal_sun(card)
            && !is_bonehoard_dracosaur(card)
        {
            bail!(
                "{card_path}: unsupported exile-and-play, vote, loyalty-lock, or anthem configuration"
            );
        }
        if card.abilities.iter().any(is_held_phase_channel_aura_part)
            && !is_aura_ramp_card(card)
            && !is_aggravated_assault_card(card)
            && !is_channel_land(card)
        {
            bail!("{card_path}: unsupported activate-as-sorcery, channel, or aura configuration");
        }
        // Bonehoard Dracosaur, Coercive Portal, and The Immortal Sun are exact (checked above).
        // Coercive Portal is cast by `cast_coercive_portal`, its vote resolved by `opponent`; the Sun's and the
        // Dracosaur's parts run through dedicated runtime code (`is_immortal_sun`,
        // `is_bonehoard_dracosaur`: flying and first strike change nothing unblocked).
        if is_held_upkeep_draw_card(card) || is_immortal_sun(card) || is_bonehoard_dracosaur(card) {
            continue;
        }
        // Deflecting Swat, Force of Vigor, and Untimely Malfunction are exact (their parts are
        // only valid in their exact shapes, `CardDefinition::validate`) and never cast
        // (`is_held_alt_cost_modal_card`), so none of their abilities is ever used.
        if is_held_alt_cost_modal_card(card) {
            continue;
        }
        // Tibalt's Trickery, Reckless Handling, and Gamble are exact (their parts are only
        // valid in their exact shapes, `CardDefinition::validate`) and run only through
        // `random_spells` (`is_held_random_spell_card`).
        if is_held_random_spell_card(card) {
            continue;
        }
        // Counterspell and Negate are exact (`ir::is_counter_target_spell_card`) and never
        // cast (`is_castable_card` is false for every instant): a goldfish opponent casts no
        // spells, and countering one of the goldfish's own spells is never beneficial. They
        // reach the goldfish only as Etali hits, which stay exiled.
        if crate::ir::is_counter_target_spell_card(card) {
            continue;
        }
        // Belbe's Portal, Moonsilver Key, and Mystic Forge are exact (their parts are only
        // valid in their exact shapes, `CardDefinition::validate`): the Key is cast and its
        // tutor has its own policy (`choose_moonsilver_key`); the other two are cast but none of their
        // abilities is ever used (`is_cast_only_portal_forge_card`).
        if crate::ir::is_portal_key_forge_card(card) {
            continue;
        }
        // Conqueror's Flail is exact (its parts are only valid in its exact shape); its parts
        // run through `dynamic_characteristics` and `activate_equip` (the cast prohibition
        // never matters). Fanatic of Rhonas is validated below (eternalize
        // skipped).
        if crate::ir::is_conquerors_flail_card(card) {
            continue;
        }
        // Vaultborn Tyrant is exact: its this-or-another enters trigger runs through
        // `queue_entry_triggers` and `resolve_top_ability`, and its dies trigger can never
        // trigger in a goldfish game (see `is_vaultborn_tyrant`).
        if is_vaultborn_tyrant(card) {
            continue;
        }
        // The One Ring and Trumpeting Carnosaur are exact (their parts are only valid in their
        // exact shapes); both are cast.
        if card
            .abilities
            .iter()
            .any(crate::ir::is_ring_carnosaur_family_part)
            && !is_trumpeting_carnosaur(card)
            && !is_cast_only_ring(card)
        {
            bail!("{card_path}: unsupported player protection, burden, or discover configuration");
        }
        // The One Ring's parts run through dedicated runtime code (`is_cast_only_ring`).
        if is_cast_only_ring(card) {
            continue;
        }
        // Trumpeting Carnosaur: trample is a plain static keyword, the discover ETB trigger
        // runs through `resolve_discover`, and the hand-only damage ability is never
        // activated (see `is_trumpeting_carnosaur`).
        if is_trumpeting_carnosaur(card) {
            continue;
        }
        // Planeswalkers are exact whole-card shapes (`ir::is_planeswalker_card`; loyalty
        // counters and loyalty abilities are valid only in them) and run through
        // `planeswalker`: entered with loyalty, loyalty abilities chosen by the predictor.
        if crate::ir::is_planeswalker_card(card) {
            continue;
        }
        // Etali, Primal Conqueror and Urza's Saga are exact (their parts are only valid in
        // their exact shapes) and run through `etali_saga`.
        if card.abilities.iter().any(|ability| {
            crate::ir::is_etali_family_part(ability)
                || crate::ir::is_urzas_saga_family_part(ability)
        }) && !is_etali_or_saga_card(card)
        {
            bail!("{card_path}: unsupported transform, exile-and-cast, or Saga configuration");
        }
        if is_etali_or_saga_card(card) {
            continue;
        }
        // Keyword-predicate targets ("creature with flying") have no goldfish policy.
        if card.abilities.iter().any(|ability| {
            ability
                .targets
                .iter()
                .chain(ability.effects.iter().flat_map(|effect| match effect {
                    Effect::Modal { modes } => {
                        modes.iter().flat_map(|mode| mode.targets.iter()).collect()
                    }
                    _ => Vec::new(),
                }))
                .any(|target| target.filter.keyword.is_some())
        }) {
            bail!("{card_path}: keyword-predicate targets are unsupported");
        }
        for (ability_index, ability) in card.abilities.iter().enumerate() {
            // Fanatic of Rhonas's eternalize is a graveyard activation (never available to a
            // battlefield permanent and never activated by the goldfish).
            if crate::ir::is_fanatic_of_rhonas_eternalize(ability) {
                continue;
            }
            validate_runtime_ability(ability, &format!("{card_path}.abilities[{ability_index}]"))?;
        }
    }
    Ok(())
}

/// The parts of Command Beacon, Horizon of Progress, and Forsaken Monument the goldfish never
/// uses (card shape checked by the preflight; each card is exact, `ir::is_command_beacon_card`,
/// `ir::is_horizon_of_progress_card`, `ir::is_forsaken_monument_card`). Conservative documented
/// policy:
///
/// - Command Beacon is played as an ordinary land and taps for {C}; its sacrifice ability is
///   never activated: the goldfish commander never leaves the command zone except to be cast
///   and nothing removes it, so there is never a commander to return (exact);
/// - Horizon of Progress is played as an ordinary land (the first land in hand, like every
///   land). Its pay-1-life mana ability is a planned mana source like Mana Confluence's: one
///   mana of a type the goldfish's other lands could produce (`other_lands_mana_types`). Until
///   Dec 22, 2026 it was held (no mana); the oracle coverage critic measured supporting it at
///   -0.043 own turns (9,999). Its {3},{T} land put and its {1},{T},sacrifice draw are never
///   activated (a pure under-use);
/// - Forsaken Monument is cast like any castable permanent and all three abilities are
///   modeled: the colorless-creature anthem (`dynamic_characteristics`: +2/+2 to colorless
///   creatures, tokens by their recorded colors), the extra {C} per `{T}` mana ability that
///   produced colorless mana (`tap_trigger_mana`, in execution and planning), and 2 life per
///   colorless spell cast (`resolve_colorless_cast_triggers`).
///
/// - Hanweir Battlements is played as an ordinary land and taps for {C}; its `{R},{T}` haste
///   grant is never activated by the generic activation policy, only by
///   `activate_hanweir_haste_for_lethal` (when it makes the attack kill every opponent), and
///   its `{3}{R}{R},{T}` meld ability is never activated (Hanweir Garrison is not in the deck,
///   so the meld would only waste mana: a pure under-use).
///
/// The held parts are Horizon's three abilities, Command Beacon's activation, Forsaken
/// Monument's three abilities, and Hanweir Battlements' two activations.
fn is_held_lands_part(ability: &Ability) -> bool {
    crate::ir::is_lands_family_part(ability)
        || crate::ir::is_horizon_put_land_ability(ability)
        || crate::ir::is_horizon_draw_ability(ability)
        || crate::ir::is_hanweir_haste_ability(ability)
        || crate::ir::is_hanweir_family_part(ability)
}

/// Trumpeting Carnosaur is cast like any castable nonland permanent (exact,
/// `ir::is_trumpeting_carnosaur_card`; a 7/6 trampler). Its parts:
///
/// - trample: goldfish opponents never block, so it changes nothing;
/// - "when this enters, discover 5": `resolve_discover` (cast the discovered permanent for
///   free when it is one the goldfish casts, otherwise put it into the hand; the rest go to
///   the bottom in a random order from the game RNG, like XMage's);
/// - "{2}{R}, discard this card: it deals 3 damage to target creature or planeswalker" works
///   only from the hand and its only legal targets would be the goldfish player's own
///   creatures (passive opponents control none), so it is never activated (a legal under-use;
///   on the battlefield `activate_next_ability` skips it).
fn is_trumpeting_carnosaur(card: &CardDefinition) -> bool {
    crate::ir::is_trumpeting_carnosaur_card(card)
}

/// The One Ring is cast like any castable nonland permanent (with Bello, Bard of the Brambles
/// it is a mana value 4 artifact that becomes a 4/4 attacker on the goldfish's turns; exact,
/// `ir::is_the_one_ring_card`). Every part runs as printed:
///
/// - indestructible: computed by `dynamic_characteristics` (nothing destroys it here);
/// - "when The One Ring enters, if you cast it, you gain protection from everything until
///   your next turn": `queue_entry_triggers` sees the cast through `resolving_cast` (a Ring
///   put onto the battlefield without being cast does not trigger); on resolution the
///   goldfish player is `protected_until_next_turn`, which prevents every damage dealt to it
///   (painland and City of Brass damage, Mana Vault's upkeep damage) until its next turn
///   begins (`beginning_phase`). Protection's targeting, enchanting, and blocking parts have
///   no goldfish counterpart (passive opponents never target, and nothing enchants players);
/// - the burden upkeep trigger resolves through `run_step_triggers` and loses 1 life per
///   burden counter (life loss, not damage, so protection doesn't stop it);
/// - the `{T}` burden draw runs only through `forge_ring::activate_ring_draw` (policy in
///   `goldfish/forge_ring.rs`; `activate_next_ability` skips it).
fn is_cast_only_ring(card: &CardDefinition) -> bool {
    crate::ir::is_the_one_ring_card(card)
}

/// Etali, Primal Conqueror and Urza's Saga (each exact, `ir::is_etali_card`,
/// `ir::is_urzas_saga_card`) run through dedicated runtime code (`etali_saga`): Etali is cast
/// like any castable permanent, its enters trigger exiles from every library (the opponents'
/// pinned decklists) and casts the supported hits for free, and it transforms for an attack;
/// Urza's Saga is played as a land with its lore counters, chapters, Constructs, and chapter
/// III search.
fn is_etali_or_saga_card(card: &CardDefinition) -> bool {
    crate::ir::is_etali_card(card) || crate::ir::is_urzas_saga_card(card)
}

/// Coercive Portal (exact, `ir::is_coercive_portal_card`; Bonehoard Dracosaur and The Immortal
/// Sun share its preflight family, `is_bonehoard_dracosaur`, `is_immortal_sun`) is not
/// `is_castable_card`: no tutor, put, or free-cast policy picks it, and it is cast only by
/// `cast_coercive_portal`, which consults the opponent predictor (`opponent`). Its upkeep
/// vote resolves through `opponent::resolve_portal_vote`: each living player's vote is
/// predicted from the board (`opponent::predict_portal_votes`) and the result is applied
/// exactly (`opponent::apply_portal_outcome`).
fn is_held_upkeep_draw_card(card: &CardDefinition) -> bool {
    crate::ir::is_coercive_portal_card(card)
}

/// Bonehoard Dracosaur is cast like any castable nonland permanent (exact,
/// `ir::is_bonehoard_dracosaur_card`; a 5/5). Every part runs as printed:
///
/// - flying and first strike: goldfish opponents never block, so all its combat damage
///   reaches the player either way (first strike only moves it to an earlier damage step);
/// - "at the beginning of your upkeep, exile the top two cards of your library. You may play
///   them this turn. If you exiled a land card this way, create a 3/1 red Dinosaur creature
///   token. If you exiled a nonland card this way, create a Treasure token.":
///   `resolve_dracosaur_upkeep` exiles the cards (as many as the library holds), grants the
///   play permission (`GameState::grant_play_from_exile`, ended in cleanup), and creates the
///   tokens through the shared token-entry path. The goldfish then plays them like hand cards
///   (`playable_cards`): an exiled land is its first choice for a land drop, and exiled
///   castable cards join the cast order (ahead of equal-priority hand cards). Held cards
///   exiled this way are never played, like held cards in hand.
fn is_bonehoard_dracosaur(card: &CardDefinition) -> bool {
    crate::ir::is_bonehoard_dracosaur_card(card)
}

/// Resolve Bonehoard Dracosaur's upkeep trigger for the goldfish player (see
/// `is_bonehoard_dracosaur`). The created tokens' entry triggers are queued by the caller
/// (`resolve_top_ability`).
fn resolve_dracosaur_upkeep(
    simulation: &mut Simulation,
    count: u8,
    land_token: &crate::ir::TokenDefinition,
    nonland_token: &crate::ir::TokenDefinition,
) -> Result<()> {
    let exiled = exile_top_with_play_permission(simulation, count)?;
    let mut land = false;
    let mut nonland = false;
    for card in &exiled {
        if simulation.definitions[card]
            .card_types
            .contains(&CardType::Land)
        {
            land = true;
        } else {
            nonland = true;
        }
    }
    for (create, token) in [(land, land_token), (nonland, nonland_token)] {
        if !create {
            continue;
        }
        let created = simulation
            .state
            .create_token(token.name.clone(), GOLDFISH_PLAYER)?;
        let definition = token.card_definition();
        Arc::make_mut(&mut simulation.definitions).insert(created, definition.clone());
        simulation
            .token_colors
            .insert(created, token.colors.clone());
        simulation.state.apply_token_entry_animations(
            created,
            &definition,
            &simulation.definitions,
        )?;
    }
    Ok(())
}

/// The Immortal Sun is cast like any castable nonland permanent (with Bello, Bard of the
/// Brambles it is a mana value 6 artifact that becomes a 4/4 attacker on the goldfish's turns;
/// exact, `ir::is_immortal_sun_card`). Every ability runs as printed:
///
/// - "Players can't activate loyalty abilities": no goldfish card has a loyalty ability the
///   runtime could activate (the preflight rejects any) and passive opponents activate
///   nothing, so the lock never changes an action;
/// - "At the beginning of your draw step, draw an additional card": a draw-step trigger
///   resolved by `run_step_triggers` after the turn's draw;
/// - "Spells you cast cost {1} less": the shared `GameState::casting_cost` reduction (generic
///   only, commander tax included), so every cast and every cast-affordability check sees it;
/// - "Creatures you control get +1/+1": layer 7c in `dynamic_characteristics`, after
///   animations set base power and toughness (Bello's 4/4 elementals become 5/5, the Sun
///   included while it is a creature).
fn is_immortal_sun(card: &CardDefinition) -> bool {
    crate::ir::is_immortal_sun_card(card)
}

/// The parts only Bonehoard Dracosaur, Coercive Portal, and The Immortal Sun may carry (the
/// preflight requires one of the exact cards; see `is_held_upkeep_draw_card`).
fn is_held_upkeep_draw_part(ability: &Ability) -> bool {
    crate::ir::is_upkeep_draw_family_part(ability)
        || crate::ir::is_dracosaur_upkeep_trigger(ability)
        || crate::ir::is_portal_vote_trigger(ability)
        || crate::ir::is_immortal_sun_draw_trigger(ability)
}

/// The parts of Aggravated Assault (used only by `activate_aggravated_assault`), Boseiju, Who
/// Endures' channel (never used), and Wild Growth / Utopia Sprawl (their mana triggers run only
/// through `tap_trigger_mana`, their Aura entry through `enter_aura_attached`) (validated with
/// their cards in `CardDefinition::validate`; the card-level preflight requires one of the
/// exact cards below).
fn is_held_phase_channel_aura_part(ability: &Ability) -> bool {
    crate::ir::is_aggravated_assault_ability(ability)
        || crate::ir::is_boseiju_channel_ability(ability)
        || crate::ir::is_aura_attach_land_spell(ability)
        || crate::ir::is_enchant_land_ability(ability)
        || crate::ir::is_enchanted_land_mana_trigger(ability)
        || crate::ir::is_sokenzan_channel_ability(ability)
        || crate::ir::is_aura_attach_forest_spell(ability)
        || ability.effects == [Effect::EnchantForest]
        || ability.effects == [Effect::ChooseColorAsEnters]
        || crate::ir::is_utopia_mana_trigger(ability)
}

/// The Aura ramp cards Wild Growth (`ir::is_wild_growth_card`, enchant land) and Utopia Sprawl
/// (`ir::is_utopia_sprawl_card`, enchant Forest, as-enters color choice). They are cast like
/// any castable permanent, but only while a land (a Forest for Utopia Sprawl) of the goldfish's
/// own is on the battlefield (`aura_land_target`; otherwise they stay in hand). The spell's
/// target is the land chosen after paying (one that can still tap this turn if possible); the
/// Aura enters attached to it (`GameState::attach`) and Utopia Sprawl records its color
/// (`choose_utopia_color`). Their mana trigger is "enchanted permanent tapped for mana": every
/// `{T}` mana ability activation of the enchanted land that produced mana adds the Aura's mana
/// at once (`tap_trigger_mana`, in `execute_mana_ability` and in the mana planner's estimate,
/// as the engine's `resolve_enchanted_tapped_for_mana`). An Aura whose land left the
/// battlefield goes to the graveyard (`put_illegal_auras_into_graveyards`).
fn is_aura_ramp_card(card: &CardDefinition) -> bool {
    crate::ir::is_wild_growth_card(card) || crate::ir::is_utopia_sprawl_card(card)
}

/// Aggravated Assault's exact card shape: a plain enchantment whose only ability is
/// `ir::is_aggravated_assault_ability`. It is cast like any castable permanent and its ability
/// is activated only by `activate_aggravated_assault`.
fn is_aggravated_assault_card(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Enchantment]
        && card.supertypes.is_empty()
        && card.subtypes.is_empty()
        && matches!(
            card.abilities.as_slice(),
            [ability] if crate::ir::is_aggravated_assault_ability(ability)
        )
}

/// Boseiju, Who Endures: a land (played and tapped for {G} like any land with a mana ability)
/// whose second ability is the hand-only channel (`ir::is_boseiju_channel_ability`). The
/// goldfish never channels it: channel functions only from the hand, its target must be an
/// artifact, enchantment, or nonbasic land an opponent controls, and goldfish opponents never
/// have permanents, so it never has a legal target (exact, not an approximation). On the
/// battlefield the channel ability does nothing and is skipped by `activate_next_ability`.
fn is_channel_land(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Land]
        && matches!(
            card.abilities.as_slice(),
            [mana, channel] if mana.kind == AbilityKind::Mana
                && (crate::ir::is_boseiju_channel_ability(channel)
                    || crate::ir::is_sokenzan_channel_ability(channel))
        )
}

/// The parts of Yavimaya, Cradle of Growth, Burgeoning, and Vandalblast (validated with their
/// cards in `CardDefinition::validate`; the card-level preflight requires one of the exact
/// cards).
fn is_land_trigger_overload_part(ability: &Ability) -> bool {
    crate::ir::is_all_lands_forest_ability(ability)
        || crate::ir::is_burgeoning_trigger(ability)
        || crate::ir::is_vandalblast_spell(ability)
        || crate::ir::is_vandalblast_overload(ability)
}

/// The parts of Mole Module and Displaced Dinosaurs (validated with their cards in
/// `CardDefinition::validate`; the card-level preflight requires one of the exact cards).
/// Goldfish policy (documented, deterministic):
///
/// - Both are cast like any castable nonland permanent.
/// - Displaced Dinosaurs' replacement applies automatically through the shared entry path
///   (`game::GameState::enter_battlefield`, and `apply_token_entry_animations` for tokens):
///   every historic permanent (artifact, legendary, Saga; tokens such as Treasures included)
///   entering under the goldfish player's control while a Displaced Dinosaurs with abilities
///   is on the battlefield is a 7/7 Dinosaur creature for as long as it stays there. It is
///   summoning sick like any creature, so its {T} abilities (mana abilities included) can't be
///   used until the goldfish player's next turn, and it attacks from then on. Its base 7/7 is
///   layered by timestamp against Bello's 4/4 (`dynamic_characteristics`).
/// - Menace only restricts blockers; goldfish opponents never block, so it changes nothing.
/// - Crew (`crew_vehicles`): only at the beginning of combat, and only for a Vehicle that is
///   untapped, has its abilities, is not already a creature, and is not summoning sick (a
///   crewed Vehicle that can't attack gains nothing). Crew candidates are the goldfish
///   player's other untapped creatures with positive power: first those that can't attack
///   this turn (summoning sick without haste), strongest first, then attack-capable ones,
///   weakest first, until their power reaches the crew number. The Vehicle is crewed only if
///   it is reached and the attack-capable creatures used have less total power than the
///   Vehicle (net damage gain); otherwise nothing is tapped.
/// - Mole Module's combat-damage trigger (`resolve_mole_module_trigger`): resolved after the
///   combat-damage draws, if an opponent is still alive. It mills four (fewer if the library
///   is smaller) and always puts the milled permanent card with the highest mana value
///   (ties: the first milled; held cards such as Coercive Portal are never put; Etali and
///   Urza's Saga are put and run `etali_saga`) onto the battlefield through the shared entry path (first
///   legal entry choice, like the other put policies); its ETB triggers resolve next.
fn is_vehicle_historic_part(ability: &Ability) -> bool {
    crate::ir::is_menace_ability(ability)
        || crate::ir::is_mole_module_trigger(ability)
        || crate::ir::is_crew_ability(ability)
        || crate::ir::is_displaced_dinosaurs_ability(ability)
}

/// The parts of Cosmic Cube and Rings of Brighthearth (validated with their cards in
/// `CardDefinition::validate`; the card-level preflight requires one of the exact cards).
/// Goldfish policy (documented, deterministic given the game seed):
///
/// - Cosmic Cube is cast like any castable nonland permanent (with Bello, Bard of the Brambles
///   it is a mana value 5 artifact that becomes a 4/4 attacker on the goldfish's turns).
/// - Ward never triggers: goldfish opponents never cast spells or activate abilities, so
///   nothing an opponent controls ever targets it (exact).
/// - The attack trigger (`resolve_cosmic_cube_trigger`) resolves after attackers are declared
///   and their tap triggers resolved, once per Cosmic Cube with abilities, whenever at least
///   one creature attacks. The greatest power is read then from the attackers still on the
///   battlefield as creatures (0 if none). Among the top six cards (fewer if the library is
///   shorter), it casts the castable (`is_castable_card`) nonland permanent card with the
///   highest mana value at most that power (ties: nearest the top) that has a mana cost
///   without `{X}` and is not an Aura; instants, sorceries, lands, and every other card are
///   never cast (declining is always legal). The cast card leaves the library first; the rest
///   go to the bottom in a random order drawn from the game RNG; then the spell resolves
///   through the shared entry path and its ETB triggers resolve. Combat damage then uses each
///   attacker's characteristics at the damage step (`combat_phase`), so anything the cast
///   changed applies.
/// - Rings of Brighthearth is cast like any castable nonland permanent (mana value 3, never
///   animated by Bello). Its trigger is resolved where the goldfish activates an ability whose
///   copy it pays for (`brighthearth_rings`: fetch-land searches and Aggravated Assault);
///   every other copy is declined, which "you may pay" always allows.
fn is_cube_rings_part(ability: &Ability) -> bool {
    crate::ir::is_ward_ability(ability)
        || crate::ir::is_cosmic_cube_trigger(ability)
        || crate::ir::is_rings_of_brighthearth_trigger(ability)
}

/// Cards the goldfish holds and never casts (`is_castable_card` is false for them).
/// Conservative documented policy:
///
/// - Burgeoning (`ir::is_burgeoning_card`): its only ability triggers when an opponent plays a
///   land, and goldfish opponents never play lands, so it would never trigger; casting it
///   would only spend {G}, so it is held (exact: it never does anything in a goldfish game);
/// - Vandalblast (`ir::is_vandalblast_card`): both modes affect only artifacts the caster
///   doesn't control, and goldfish opponents never have permanents, so the normal spell never
///   has a legal target and the overload would destroy nothing; it is never cast (exact).
///
/// They stay in hand (and still count toward hand size and discard choices) and are never
/// tutored as castable cards. Yavimaya, Cradle of Growth is a land and is played normally;
/// every land then taps for {G} (`battlefield_mana_abilities`).
///
/// In versus mode (opponents with permanents and land plays) `versus::cast_interaction` casts
/// them instead (`goldfish/versus/interaction.rs`); this passive policy is unchanged.
fn is_held_land_trigger_overload_card(card: &CardDefinition) -> bool {
    crate::ir::is_burgeoning_card(card) || crate::ir::is_vandalblast_card(card)
}

/// Targeted removal instants the goldfish holds and never casts (`is_castable_card` is false
/// for every instant): Beast Within, Abrade, Chaos Warp, and (only as Etali hits) Swords to
/// Plowshares and Path to Exile (`ir::is_removal_spell`, exactly
/// one spell ability on an instant). Conservative documented policy — a goldfish opponent has
/// no permanents, so every legal target is the goldfish player's own:
///
/// - Beast Within: destroying one of its own permanents for a 3/3 Beast is never cast (a land
///   or mana rock traded for a vanilla creature is not reliably beneficial and is not
///   modeled as a choice);
/// - Abrade: damaging its own creature or destroying its own artifact is never beneficial;
/// - Chaos Warp: shuffling its own permanent away for a random top card is a gamble the
///   goldfish never takes;
/// - Swords to Plowshares / Path to Exile: exiling its own creature for life or a tapped
///   basic is never beneficial.
///
/// They stay in hand (and still count toward hand size and discard choices).
///
/// In versus mode (opponents with permanents and land plays) `versus::cast_interaction` casts
/// them instead (`goldfish/versus/interaction.rs`); this passive policy is unchanged.
fn is_held_removal_instant(card: &CardDefinition) -> bool {
    crate::ir::is_krosan_grip_card(card)
        || (card.card_types == [CardType::Instant]
            && matches!(card.abilities.as_slice(), [ability] if crate::ir::is_removal_spell(ability)))
}

/// Deflecting Swat, Force of Vigor, and Untimely Malfunction are held and never cast
/// (`is_castable_card` is false for every instant; each card is exact,
/// `ir::is_deflecting_swat_card`, `ir::is_force_of_vigor_card`,
/// `ir::is_untimely_malfunction_card`). Conservative documented policy — a goldfish opponent
/// casts no spells and has no permanents:
///
/// - Deflecting Swat: its only effect is choosing new targets for a spell or ability on the
///   stack, and the goldfish never has an opponent's spell to redirect (its own instants are
///   held too), so it never has a useful target; its free alternative cost changes nothing;
/// - Force of Vigor: every artifact or enchantment it could destroy is the goldfish player's
///   own, and its alternative cost (exile a green card, only on another player's turn) would
///   only throw away a card; never cast;
/// - Untimely Malfunction: destroying its own artifact is never beneficial, there is no
///   opposing spell with a single target to redirect, and making creatures unable to block
///   matters only against a blocking opponent, which a goldfish never has; never cast.
///
/// They stay in hand (and still count toward hand size and discard choices) and are never
/// tutored as castable cards. Like the other held spells this under-uses the cards; it never
/// takes an illegal or approximated action.
///
/// In versus mode `versus::cast_interaction` casts Force of Vigor (hard cast) and Untimely
/// Malfunction (`goldfish/versus/interaction.rs`); Deflecting Swat stays held there too (no
/// opposing spell or ability ever targets). This passive policy is unchanged.
fn is_held_alt_cost_modal_card(card: &CardDefinition) -> bool {
    crate::ir::is_alt_cost_modal_card(card)
}

/// Tibalt's Trickery, Reckless Handling, and Gamble are not `is_castable_card` (no tutor, put,
/// or free-cast path treats them as castable) and are cast only by their own policies in
/// `random_spells`; Jeska's Will is cast as a last resort (`cast_last_resort_spell`). Each card
/// is exact (`ir::is_tibalts_trickery_card`, `ir::is_reckless_handling_card`,
/// `ir::is_gamble_card`, `ir::is_jeskas_will_card`). Policies:
///
/// - Gamble / Reckless Handling (`random_spells::cast_random_tutor`): once nothing castable is
///   left, tutor the card castable right now with the greatest expected hand-value gain over
///   the exact random-discard distribution of the actual hand; cast only if that gain is
///   positive. The random discard is a keyed draw on `RngStream::RandomDiscard`.
/// - Tibalt's Trickery (`random_spells::cast_trickery_flip`): with only leftover mana, counter
///   the goldfish's own cheapest dead card to flip a free permanent; the random number is drawn
///   on `RngStream::RandomNumber`.
///
/// For mulligans, bottoming, cleanup discards, and the tutor's hand values they stay
/// "never-played" (`is_never_played_card`): counting them as live cards measured slower
/// (2k same-seed mean 9.127 against 9.1025, before the castable-now target rule).
fn is_held_random_spell_card(card: &CardDefinition) -> bool {
    crate::ir::is_random_spell_card(card) || crate::ir::is_jeskas_will_card(card)
}

/// Belbe's Portal and Mystic Forge are cast like any castable nonland permanent (with Bello,
/// Bard of the Brambles each is a mana value 4+ artifact that becomes a 4/4 attacker on the
/// goldfish's turns); `activate_next_ability` never activates either (each card is exact,
/// `ir::is_belbes_portal_card`, `ir::is_mystic_forge_card`):
///
/// - Belbe's Portal: the as-enters creature-type choice is made but never recorded, because
///   its only reader is the `{3},{T}` put-from-hand activation, which the goldfish never
///   activates (optional, so a legal under-use): the chosen type can affect nothing;
/// - Mystic Forge: looking at the top card, casting artifact and colorless spells from the
///   top of the library, and the `{T}, pay 1 life` exile all run through `forge_ring`.
fn is_cast_only_portal_forge_card(card: &CardDefinition) -> bool {
    crate::ir::is_belbes_portal_card(card) || crate::ir::is_mystic_forge_card(card)
}

/// Conqueror's Flail, Fanatic of Rhonas, and Vaultborn Tyrant are all cast (each card is
/// exact, `ir::is_flail_fanatic_vaultborn_card`). Fanatic of Rhonas's two `{T}` mana abilities
/// run through the ordinary mana planner (the Ferocious `{G}{G}{G}{G}` ability only while the
/// goldfish controls a creature with power 4 or greater, `activation_condition_holds`) and its
/// eternalize works only from the graveyard, so it is never activated. Vaultborn Tyrant: see
/// `is_vaultborn_tyrant`. Conqueror's Flail (a mana value 2 Equipment, never animated by
/// Bello, Bard of the Brambles):
///
/// - "equipped creature gets +1/+1 for each color among permanents you control": layer 7c in
///   `dynamic_characteristics` (`colors_among_permanents`: the union of the colors of the
///   goldfish player's permanents, from mana costs, tokens by their recorded colors);
/// - "as long as this is attached to a creature, your opponents can't cast spells during your
///   turn": passive opponents never cast spells, so it never changes anything;
/// - "equip {2}": `activate_equip` (sorcery timing, the policy and its target choice are
///   documented there). An Equipment attached to an illegal or departed permanent becomes
///   unattached (`unattach_illegal_equipment`, CR 704.5n).
///
/// Vaultborn Tyrant is cast like any castable nonland permanent (exact,
/// `ir::is_vaultborn_tyrant_card`). Every ability runs as printed:
///
/// - trample: goldfish opponents never block, so all its combat damage reaches the player;
/// - "whenever this or another creature with power 4 or greater you control enters, you gain
///   3 life and draw a card": `queue_entry_triggers` (Vaultborn itself always triggers; other
///   creatures by their power as they enter, Bello's animated 4/4 artifacts and enchantments
///   and Displaced Dinosaurs' 7/7 historic permanents included), resolved by
///   `resolve_top_ability`;
/// - "when this dies, if it's not a token, create a token copy (an artifact)": nothing in a
///   goldfish game makes it die — opponents never block, deal damage, or remove anything, the
///   sacrifice policies only ever sacrifice lands and ability-less tokens (`spare_land`,
///   `expendable_token`), and the one destroy-all activation declines any wipe that would kill
///   a permanent with a dies trigger (`choose_activation`) — so the trigger never fires.
fn is_vaultborn_tyrant(card: &CardDefinition) -> bool {
    crate::ir::is_vaultborn_tyrant_card(card)
}

/// Whether the card has a "when this dies" trigger (Vaultborn Tyrant's), which the goldfish
/// runtime never resolves: permanents with one are never destroyed by a goldfish policy.
fn has_dies_trigger(card: &CardDefinition) -> bool {
    card.abilities.iter().any(|ability| {
        ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.event == TriggerEvent::Dies)
    })
}

/// Utility spells (`is_castable_card` is false for them): Heroic Intervention (an instant,
/// held and never cast) and Commune with Dinosaurs (a sorcery, cast only as a last resort,
/// `cast_last_resort_spell`), `ir::is_utility_spell` as the single ability. Krosan Grip
/// (`ir::is_krosan_grip_card`, split second) is held as a removal instant. Conservative
/// documented policy:
///
/// - Heroic Intervention: a goldfish opponent never targets or destroys anything, so
///   hexproof and indestructible protect against nothing and the card is never cast (it is
///   a pure response card);
/// - Krosan Grip: a goldfish opponent has no artifacts or enchantments, so destroying its own
///   is never beneficial; split second has no effect without an opponent holding responses.
///
/// The held ones stay in hand (and still count toward hand size and discard choices) and are
/// never tutored as castable cards. Like the other held spells this under-uses the cards; it
/// never takes an illegal or approximated action.
fn is_held_utility_spell(card: &CardDefinition) -> bool {
    matches!(
        (card.card_types.as_slice(), card.abilities.as_slice()),
        ([CardType::Instant | CardType::Sorcery], [ability]) if crate::ir::is_utility_spell(ability)
    )
}

/// The X sorcery the goldfish holds and never casts (`is_castable_card` is false for it):
/// Subterranean Tremors (`ir::is_subterranean_tremors_spell`, the single ability of a sorcery).
/// Conservative documented policy: a goldfish opponent has no creatures or artifacts, so its X
/// damage to each creature without flying and its X >= 4 artifact destruction would only hit
/// the goldfish player's own board (Bello's animated 4/4 artifacts included), and the 8/8
/// Lizard needs X >= 8 (ten mana) for a vanilla creature with no haste; never cast.
///
/// It stays in hand (and still counts toward hand size and discard choices), and is never
/// tutored as a castable card. Like the held removal instants, this under-uses the card; it
/// never takes an illegal or approximated action. The other X sorcery, Finale of Devastation,
/// is cast by `cast_finale` (`is_finale_of_devastation`).
///
/// In versus mode (opponents with permanents and land plays) `versus::cast_interaction` casts
/// them instead (`goldfish/versus/interaction.rs`); this passive policy is unchanged.
fn is_held_x_sorcery(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && matches!(card.abilities.as_slice(), [ability]
            if crate::ir::is_subterranean_tremors_spell(ability))
}

fn validate_runtime_ability(ability: &Ability, path: &str) -> Result<()> {
    if supported_search_activation(ability) {
        return Ok(());
    }
    // Command Beacon's, Horizon of Progress's, Forsaken Monument's, and Hanweir Battlements'
    // held parts (card shape checked by the preflight; see `is_held_lands_part`).
    if is_held_lands_part(ability) {
        return Ok(());
    }
    // Bonehoard Dracosaur's, Coercive Portal's, and The Immortal Sun's family parts (card
    // shape checked by the preflight; see `is_held_upkeep_draw_card`).
    if is_held_upkeep_draw_part(ability) {
        return Ok(());
    }
    // X sorceries: Subterranean Tremors is held (`is_held_x_sorcery`), Finale of Devastation
    // runs only through `cast_finale` / `resolve_finale`; only the exact shapes are accepted
    // (the card-level preflight also requires a sorcery with exactly one `{X}`).
    if crate::ir::is_x_spell(ability) {
        return Ok(());
    }
    // Held removal instants (`is_held_removal_instant`) are never cast; only the exact
    // shapes are accepted.
    if crate::ir::is_removal_spell(ability) {
        return Ok(());
    }
    // Wild Growth's mana trigger (run by `tap_trigger_mana`) and Boseiju's hand-only channel
    // (`is_held_phase_channel_aura_part`, card shape checked by the preflight; the channel is
    // never used); Aggravated Assault's ability (exact
    // card shape checked by the preflight) runs only through `activate_aggravated_assault`.
    if is_held_phase_channel_aura_part(ability) {
        return Ok(());
    }
    // Held Burgeoning and Vandalblast parts are never used (card shape checked by the
    // preflight); Yavimaya's static ability goes through `validate_static_effect`.
    if is_land_trigger_overload_part(ability) && !crate::ir::is_all_lands_forest_ability(ability) {
        return Ok(());
    }
    // Mole Module's and Displaced Dinosaurs' parts (card shape checked by the preflight) run
    // through `crew_vehicles`, `resolve_mole_module_trigger`, `dynamic_characteristics`, and
    // the shared entry path.
    if is_vehicle_historic_part(ability) {
        return Ok(());
    }
    // Cosmic Cube's and Rings of Brighthearth's parts (card shape checked by the preflight):
    // ward never triggers, the attack trigger runs through `resolve_cosmic_cube_trigger`, and
    // Rings' trigger is resolved where its copies are paid for (`brighthearth_rings`).
    if is_cube_rings_part(ability) {
        return Ok(());
    }
    // Held utility spells (`is_held_utility_spell`) and Krosan Grip's split second ability
    // (validated with its card in `CardDefinition::validate`) are never cast either.
    if crate::ir::is_utility_spell(ability) || crate::ir::is_split_second_ability(ability) {
        return Ok(());
    }
    if ability.kind == AbilityKind::Activated {
        goldfish_activation_kind(ability, path)?;
        return Ok(());
    }
    if ability.kind == AbilityKind::Replacement {
        if ability.cost != Cost::None
            || ability.trigger.is_some()
            || ability.activation_condition.is_some()
            || !ability.targets.is_empty()
            || ability.effects.len() != 1
        {
            bail!("{path}: malformed self-entry replacement");
        }
        match &ability.effects[0] {
            Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { amount },
            } if *amount > 0 => {}
            Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::TappedUnless { condition },
            } => {
                if !matches!(condition, Condition::ActiveOpponentsAtLeast(_)) {
                    bail!("{path}: unsupported self-entry condition");
                }
            }
            Effect::SelfEntry {
                replacement:
                    crate::ir::EntryReplacement::OptionalDiscard {
                        otherwise: crate::ir::EntryFailureDestination::OwnerGraveyard,
                        ..
                    },
            }
            | Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::AlwaysTapped,
            } => {}
            // Wish counters are only read by remove-counter costs; other counter kinds (e.g.
            // +1/+1, which would change power and toughness) have no goldfish support.
            Effect::SelfEntry {
                replacement:
                    crate::ir::EntryReplacement::WithCounters {
                        counter: crate::ir::CounterType::Wish,
                        amount,
                    },
            } if *amount > 0 => {}
            _ => bail!("{path}: unsupported self-entry replacement"),
        }
        return Ok(());
    }
    if ability.kind == AbilityKind::Spell {
        if ability.trigger.is_some()
            || ability.activation_condition.is_some()
            || ability.cost != Cost::None
            || !ability.targets.is_empty()
            || ability.effects.is_empty()
        {
            bail!("{path}: malformed non-targeted search spell");
        }
        for (index, effect) in ability.effects.iter().enumerate() {
            validate_search_effect(effect, &format!("{path}.effects[{index}]"))?;
        }
        return Ok(());
    }
    if ability.kind == AbilityKind::Triggered {
        let trigger = ability
            .trigger
            .as_ref()
            .with_context(|| format!("{path}.trigger is missing"))?;
        if matches!(trigger.event, TriggerEvent::Upkeep | TriggerEvent::Draw) {
            return validate_step_trigger(ability, path);
        }
        if trigger.event == TriggerEvent::BeginningOfFirstMain {
            return validate_first_main_trigger(ability, path);
        }
        if trigger.event == TriggerEvent::EntersBattlefield {
            return validate_enters_trigger(ability, path);
        }
        if matches!(trigger.event, TriggerEvent::ControlledCreatureEnters { .. }) {
            return validate_creature_enters_trigger(ability, path);
        }
        // Coveted Jewel: "whenever one or more creatures an opponent controls attack you and
        // aren't blocked, that player draws three cards and gains control of this. Untap it."
        // Goldfish opponents are passive and never attack, so this never triggers; only the
        // exact validated shape is accepted.
        if trigger.event == TriggerEvent::OpponentCreaturesAttackYouUnblocked {
            if !crate::ir::is_attack_steal_trigger(ability) {
                bail!("{path}: unsupported opponent-attack trigger shape");
            }
            return Ok(());
        }
        if trigger.event != TriggerEvent::PermanentTapped || trigger.condition.is_some() {
            bail!("{path}.trigger: only unconditional self PermanentTapped is supported");
        }
        if ability.activation_condition.is_some()
            || ability.cost != Cost::None
            || !ability.targets.is_empty()
        {
            bail!("{path}: malformed PermanentTapped trigger metadata");
        }
        for (index, effect) in ability.effects.iter().enumerate() {
            if !matches!(
                effect,
                Effect::DealDamage {
                    player: AffectedPlayer::Controller,
                    ..
                } | Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    ..
                }
            ) {
                bail!("{path}.effects[{index}]: unsupported PermanentTapped trigger effect");
            }
        }
        return Ok(());
    }
    if ability.kind == AbilityKind::Static {
        if ability.trigger.is_some()
            || ability.activation_condition.is_some()
            || ability.cost != Cost::None
            || !ability.targets.is_empty()
        {
            bail!("{path}: malformed static ability metadata");
        }
        for (effect_index, effect) in ability.effects.iter().enumerate() {
            validate_static_effect(effect, &format!("{path}.effects[{effect_index}]"))?;
        }
        return Ok(());
    }
    if ability.kind != AbilityKind::Mana {
        bail!("{path}.kind: {:?} abilities are unsupported", ability.kind);
    }
    if ability.trigger.is_some() {
        bail!("{path}.trigger: mana abilities cannot have runtime triggers");
    }
    if let Some(condition) = &ability.activation_condition {
        validate_runtime_condition(condition, &format!("{path}.activation_condition"))?;
    }
    validate_mana_activation_cost(&ability.cost, &format!("{path}.cost"))?;
    if !ability.targets.is_empty() {
        bail!("{path}.targets: targeted mana abilities are unsupported");
    }

    for (effect_index, effect) in ability.effects.iter().enumerate() {
        if cost_contains_sacrifice(&ability.cost)
            && matches!(effect, Effect::AddCountersToSource { .. })
        {
            bail!("{path}.effects[{effect_index}]: sacrificed source cannot receive counters");
        }
        validate_runtime_effect(effect, &format!("{path}.effects[{effect_index}]"))?;
    }
    Ok(())
}

/// "At the beginning of your upkeep/draw step[, if this is (un)tapped], <effect>" with
/// exactly one untargeted effect: controller damage or life change, untap this, or the
/// optional generic-mana `DoIfCostPaid` untap (see `pay_to_untap_source` for the policy).
fn validate_step_trigger(ability: &Ability, path: &str) -> Result<()> {
    let trigger = ability
        .trigger
        .as_ref()
        .context("step trigger is missing")?;
    if let Some(Condition::ControlsArtifactsAtLeast(count)) = trigger.condition {
        // Inventors' Fair: "at the beginning of your upkeep, if you control N or more
        // artifacts, you gain M life", checked when the upkeep begins and on resolution.
        if trigger.event != TriggerEvent::Upkeep
            || trigger.scope != crate::ir::TriggerScope::Controller
            || count == 0
            || ability.activation_condition.is_some()
            || ability.cost != Cost::None
            || !ability.targets.is_empty()
            || !matches!(
                ability.effects.as_slice(),
                [Effect::ChangeLife { player: AffectedPlayer::Controller, amount }] if *amount > 0
            )
        {
            bail!(
                "{path}: a controls-artifacts intervening-if is only supported on a controller upkeep life-gain trigger"
            );
        }
        return Ok(());
    }
    if !matches!(trigger.condition, None | Some(Condition::SourceTapped(_))) {
        bail!("{path}.trigger.condition: only a source-tapped intervening-if is supported");
    }
    if ability.activation_condition.is_some()
        || ability.cost != Cost::None
        || !ability.targets.is_empty()
    {
        bail!("{path}: malformed beginning-of-step trigger metadata");
    }
    let [effect] = ability.effects.as_slice() else {
        bail!("{path}.effects: beginning-of-step triggers must have exactly one effect");
    };
    match effect {
        Effect::DealDamage {
            player: AffectedPlayer::Controller,
            ..
        }
        | Effect::ChangeLife {
            player: AffectedPlayer::Controller,
            ..
        }
        | Effect::UntapSource => Ok(()),
        Effect::DoIfCostPaid { cost, effect }
            if **effect == Effect::UntapSource
                && matches!(cost, Cost::Mana(symbols)
                    if !symbols.is_empty()
                        && symbols.iter().all(|symbol| matches!(symbol, ManaSymbol::Generic(_)))) =>
        {
            Ok(())
        }
        _ => bail!("{path}.effects[0]: unsupported beginning-of-step trigger effect"),
    }
}

/// "At the beginning of [your|each player's] first main phase[, if this is (un)tapped],
/// <player> adds <mana> for each <type> permanent they control" (Blinkmoth Urn's shape) with
/// exactly one untargeted `AddManaForEachControlledPermanent` effect for the controller or the
/// active player. See `run_first_main_triggers` for the runtime policy.
fn validate_first_main_trigger(ability: &Ability, path: &str) -> Result<()> {
    let trigger = ability
        .trigger
        .as_ref()
        .context("first-main trigger is missing")?;
    if !matches!(trigger.condition, None | Some(Condition::SourceTapped(_))) {
        bail!("{path}.trigger.condition: only a source-tapped intervening-if is supported");
    }
    if ability.activation_condition.is_some()
        || ability.cost != Cost::None
        || !ability.targets.is_empty()
    {
        bail!("{path}: malformed first-main trigger metadata");
    }
    match ability.effects.as_slice() {
        [
            Effect::AddManaForEachControlledPermanent {
                mana,
                player: AffectedPlayer::ActivePlayer | AffectedPlayer::Controller,
                card_types,
            },
        ] if game_mana(*mana).is_some() && !card_types.is_empty() => Ok(()),
        _ => bail!("{path}.effects: unsupported first-main trigger effect"),
    }
}

/// "When this enters" triggers in exactly two shapes; every other ETB trigger has no goldfish
/// support and fails here, so a card's ETB trigger can never be silently skipped.
///
/// - Ghalta's: "put any number of <type> cards from your hand onto the battlefield", an
///   unconditional controller ETB trigger whose single untargeted effect is an optional
///   put-from-hand with no maximum and a nonland permanent-type filter. See
///   `put_all_from_hand` for the runtime policy.
/// - Garruk's Uprising's: "when this enters, if you control a creature with power N or
///   greater, draw M cards", a controller ETB trigger with exactly the
///   `ControlsCreatureWithPowerAtLeast` intervening-if and a single `DrawCards` effect.
fn validate_enters_trigger(ability: &Ability, path: &str) -> Result<()> {
    let trigger = ability
        .trigger
        .as_ref()
        .context("enters trigger is missing")?;
    if trigger.scope != crate::ir::TriggerScope::Controller {
        bail!("{path}.trigger: only a controller ETB trigger is supported");
    }
    if ability.activation_condition.is_some()
        || ability.cost != Cost::None
        || !ability.targets.is_empty()
    {
        bail!("{path}: malformed ETB trigger metadata");
    }
    match (&trigger.condition, ability.effects.as_slice()) {
        (Some(Condition::ControlsCreatureWithPowerAtLeast(_)), [Effect::DrawCards { amount }])
            if *amount > 0 =>
        {
            Ok(())
        }
        (Some(_), _) => bail!(
            "{path}.trigger: only an unconditional ETB trigger or a creature-power intervening-if draw is supported"
        ),
        // Coveted Jewel: "when this enters, draw N cards".
        (None, [Effect::DrawCards { amount }]) if *amount > 0 => Ok(()),
        // Trumpeting Carnosaur: "when this enters, discover 5" (`resolve_discover`).
        (None, [Effect::Discover { .. }]) if crate::ir::is_carnosaur_discover_trigger(ability) => {
            Ok(())
        }
        // The Mightstone and Weakstone: "choose one — draw N; or target creature gets +X/+Y
        // until end of turn". Goldfish policy (`goldfish_mode_effects`): always draw.
        (None, [Effect::Modal { .. }]) if crate::ir::is_modal_draw_or_boost_trigger(ability) => {
            Ok(())
        }
        (
            None,
            [
                Effect::PutFromHandOntoBattlefield {
                    filter,
                    optional: true,
                    maximum: None,
                    ..
                },
            ],
        ) if !filter.card_types.is_empty() && !filter.card_types.contains(&CardType::Land) => {
            Ok(())
        }
        (None, _) => bail!(
            "{path}.effects: only a draw, the draw-or-boost modal choice, or an optional any-number nonland put-from-hand ETB effect is supported"
        ),
    }
}

/// "Whenever a creature with power N or greater you control enters, draw M cards" (Garruk's
/// Uprising): an unconditional controller-scoped trigger with a single `DrawCards` effect.
/// It fires for the goldfish player's creatures entering by any route (`queue_entry_triggers`
/// runs after every cast, put, search, and land play); opponents are passive and control no
/// sources, so their entries never draw for the goldfish player.
fn validate_creature_enters_trigger(ability: &Ability, path: &str) -> Result<()> {
    let trigger = ability
        .trigger
        .as_ref()
        .context("creature-enters trigger is missing")?;
    if trigger.condition.is_some() || trigger.scope != crate::ir::TriggerScope::Controller {
        bail!(
            "{path}.trigger: only an unconditional controller creature-enters trigger is supported"
        );
    }
    if ability.activation_condition.is_some()
        || ability.cost != Cost::None
        || !ability.targets.is_empty()
    {
        bail!("{path}: malformed creature-enters trigger metadata");
    }
    match ability.effects.as_slice() {
        [Effect::DrawCards { amount }] if *amount > 0 => Ok(()),
        _ => bail!(
            "{path}.effects: only a single draw effect is supported on a creature-enters trigger"
        ),
    }
}

fn validate_search_effect(effect: &Effect, path: &str) -> Result<()> {
    let Effect::SearchLibraryPut {
        minimum,
        maximum,
        library_owner,
        destination,
        destination_controller,
        ..
    } = effect
    else {
        bail!("{path}: only library-search spell effects are supported");
    };
    if *maximum == 0
        || minimum > maximum
        || *library_owner != AffectedPlayer::Controller
        || *destination != crate::ir::Zone::Battlefield
        || *destination_controller != AffectedPlayer::Controller
    {
        bail!("{path}: unsupported search bounds or context");
    }
    Ok(())
}

fn validate_mana_activation_cost(cost: &Cost, path: &str) -> Result<()> {
    match cost {
        Cost::TapSource => Ok(()),
        Cost::Composite(costs)
            if matches!(
                costs.as_slice(),
                [Cost::TapSource, Cost::PayLife(_)]
                    | [Cost::PayLife(_), Cost::TapSource]
                    | [Cost::TapSource, Cost::SacrificeSource]
                    | [Cost::SacrificeSource, Cost::TapSource]
            ) =>
        {
            Ok(())
        }
        _ => bail!("{path}: mana activation cost {cost:?} is unsupported"),
    }
}

fn validate_static_effect(effect: &Effect, path: &str) -> Result<()> {
    if matches!(
        effect,
        Effect::AdditionalLandPlays { .. }
            | Effect::ReduceSpellGenericCost { .. }
            | Effect::UntapDuringUntapStep { .. }
            | Effect::DoesNotUntapDuringControllersUntapStep
    ) {
        return Ok(());
    }
    // Creatures you control have trample (Garruk's Uprising). The goldfish never blocks and
    // its passive opponents control no creatures, so all combat damage goes to the defending
    // player and trample changes nothing; the grant is still computed by
    // `dynamic_characteristics`. Other keywords and other controllers have no goldfish policy.
    // Creatures you control have haste (Hammer of Purphoros): `dynamic_characteristics`
    // computes the grant, so `combat_phase` attacks with creatures (tokens included) the turn
    // they enter and `tap_symbol_available` lets them pay `{T}` costs.
    // Akroma's Memorial's flying, first strike, vigilance, trample, haste, and protection
    // from black and from red: the goldfish's passive opponents control no creatures and
    // never block, target, or deal damage, so flying, first strike, trample, and protection
    // change nothing in a goldfish game (the grant is still computed by
    // `dynamic_characteristics`); haste is used as above and vigilance by `combat_phase`
    // (attackers with vigilance stay untapped, so their `{T}` abilities stay available).
    if let Effect::GrantKeywordToCreatures {
        keyword:
            Keyword::Trample
            | Keyword::Haste
            | Keyword::Flying
            | Keyword::FirstStrike
            | Keyword::Vigilance
            | Keyword::ProtectionFrom(_),
        controller: ControllerPredicate::You,
    } = effect
    {
        return Ok(());
    }
    // Each land is a Forest (Yavimaya, Cradle of Growth): `dynamic_characteristics` adds the
    // subtype and `battlefield_mana_abilities` the Forest's "{T}: Add {G}." to every land.
    if let Effect::AllLandsHaveBasicLandType {
        subtype: Subtype::Forest,
    } = effect
    {
        return Ok(());
    }
    // Lands you control have "{T}: Create a Treasure token." (Bootleggers' Stash): see
    // `bank_idle_lands_as_treasure` for when lands make Treasures instead of mana.
    if let Effect::GrantAbilityToControlledLands { ability } = effect
        && crate::ir::is_land_treasure_ability(ability)
    {
        return Ok(());
    }
    if let Effect::StaticSourceKeyword { keyword } = effect
        && matches!(
            keyword,
            Keyword::Flying
                | Keyword::Reach
                | Keyword::Trample
                | Keyword::Indestructible
                | Keyword::Haste
                | Keyword::Toxic(_)
                // "Can't be blocked": goldfish opponents never block, so it changes nothing
                // (the engine's `can_block` still enforces it).
                | Keyword::CantBeBlocked
        )
    {
        return Ok(());
    }
    // Tyrranax Rex's "This spell can't be countered.": goldfish opponents never counter, so it
    // changes nothing (validated with its card in `CardDefinition::validate`).
    if *effect == Effect::CantBeCounteredSource {
        return Ok(());
    }
    // Utopia Sprawl's "Enchant Forest" and as-enters color choice are applied by
    // `aura_land_target` and `choose_utopia_color` (`enter_aura_attached`).
    let Effect::AnimatePermanents {
        condition,
        filter,
        keywords,
        ..
    } = effect
    else {
        bail!("{path}: only AnimatePermanents static effects are supported");
    };
    if *condition != TurnCondition::YourTurn {
        bail!("{path}.condition: only YourTurn animation is supported");
    }
    if keywords
        .iter()
        .any(|keyword| !matches!(keyword, Keyword::Haste | Keyword::Indestructible))
    {
        bail!("{path}.keywords: unsupported animation keyword");
    }
    if filter
        .card_types
        .iter()
        .any(|card_type| !matches!(card_type, CardType::Artifact | CardType::Enchantment))
    {
        bail!("{path}.filter.card_types: only artifact/enchantment animation is supported");
    }
    Ok(())
}

fn validate_runtime_condition(condition: &Condition, path: &str) -> Result<()> {
    match condition {
        Condition::YourTurn
        | Condition::ActiveOpponentsAtLeast(_)
        | Condition::SourceOnBattlefield
        | Condition::CommanderControlled
        | Condition::OpponentPresent
        | Condition::SourceTapped(_)
        | Condition::ControlsCreatureWithPowerAtLeast(_) => Ok(()),
        Condition::And(conditions) | Condition::Or(conditions) => {
            for (index, condition) in conditions.iter().enumerate() {
                validate_runtime_condition(condition, &format!("{path}[{index}]"))?;
            }
            Ok(())
        }
        Condition::Not(condition) => validate_runtime_condition(condition, &format!("{path}.not")),
        Condition::Threshold { .. }
        | Condition::ControlsArtifactsAtLeast(_)
        | Condition::ManaValueAtLeast(_)
        | Condition::XAtLeast(_)
        | Condition::SorcerySpeed
        | Condition::SourceIsNotToken
        | Condition::SourceWasCreature
        | Condition::SourceWasCast
        | Condition::OffspringPaid
        | Condition::ClassLevelIs(_)
        | Condition::OpponentControlsMoreLands => {
            bail!("{path}: condition {condition:?} is unsupported")
        }
    }
}

fn validate_runtime_effect(effect: &Effect, path: &str) -> Result<()> {
    match effect {
        Effect::AddMana { mana, .. } => {
            if matches!(mana, ManaSymbol::Generic(_)) {
                bail!("{path}.mana: generic mana cannot be produced directly");
            }
        }
        Effect::AddManaAnyColor { .. }
        | Effect::AddManaCommanderIdentity { .. }
        | Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce => {}
        // Powerstone mana (The Mightstone and Weakstone): planned only for artifact spells
        // (`plan_mana_sources_excluding`), kept apart in the pool (`restricted_colorless`), and
        // spent only on artifact spells (`pay_cost`). The goldfish never spends it on
        // activations (a conservative under-use, never an illegal spend).
        Effect::AddRestrictedMana {
            mana: ManaSymbol::Colorless,
            restriction: crate::ir::ManaRestriction::NoNonartifactSpells,
            ..
        } => {}
        Effect::AddRestrictedMana { .. } => {
            bail!("{path}: only colorless Powerstone mana is supported")
        }
        // Conditional (Delighted Halfling, Cavern of Souls) and chosen-color-per-count (Nykthos,
        // Three Tree City) mana are not planned by the goldfish.
        Effect::AddConditionalManaAnyColor { .. } | Effect::AddChosenColorManaPerCount { .. } => {
            bail!("{path}: effect {effect:?} is unsupported")
        }
        // Triggered or modal effects, validated with their triggers, never mana effects.
        Effect::PlayerDrawsCards { .. }
        | Effect::GainControlOfSource { .. }
        | Effect::Modal { .. }
        | Effect::BoostTarget { .. } => {
            bail!("{path}: effect {effect:?} is unsupported here")
        }
        // A stack-using triggered effect (validated by `validate_first_main_trigger`), never a
        // mana-ability effect.
        Effect::AddManaForEachControlledPermanent { .. } => {
            bail!("{path}: mana-for-each-permanent is only supported as a first-main trigger")
        }
        Effect::AddManaChoice { choices, .. } => {
            if choices.is_empty() {
                bail!("{path}.choices cannot be empty");
            }
            if choices
                .iter()
                .any(|choice| matches!(choice, ManaSymbol::Generic(_)))
            {
                bail!("{path}.choices cannot contain generic mana");
            }
        }
        Effect::ChangeLife {
            player: AffectedPlayer::Controller,
            ..
        }
        | Effect::DealDamage {
            player: AffectedPlayer::Controller,
            ..
        }
        | Effect::DrawCards { .. }
        | Effect::AddCountersToSource { .. } => {}
        Effect::ChangeLife {
            player: AffectedPlayer::EachOpponent,
            amount,
        } => {
            if *amount < 0 {
                bail!("{path}.amount: opponent life loss is not yet executable");
            }
        }
        Effect::ChangeLife { player, .. } | Effect::DealDamage { player, .. } => {
            bail!("{path}.player: affected player {player:?} is unsupported")
        }
        Effect::SelfEntry { .. }
        | Effect::AdditionalLandPlays { .. }
        | Effect::ReduceSpellGenericCost { .. }
        | Effect::UntapDuringUntapStep { .. }
        | Effect::StaticSourceKeyword { .. }
        | Effect::SearchLibraryPut { .. }
        | Effect::GrantKeywordToSource { .. }
        | Effect::GrantKeywordToCreatures { .. }
        | Effect::GrantAbilityToControlledLands { .. }
        | Effect::AnimatePermanents { .. } => {
            bail!("{path}: effect {effect:?} is unsupported")
        }
        // TODO(triggered family): goldfish support for the triggered-family
        // effects (UntapSource resolution, DoIfCostPaid decline policy).
        Effect::UntapTarget
        | Effect::UntapSource
        | Effect::DoIfCostPaid { .. }
        | Effect::DoesNotUntapDuringControllersUntapStep
        | Effect::DestroyAll { .. }
        | Effect::PutFromHandOntoBattlefield { .. }
        | Effect::SearchLibraryPutInHand { .. }
        | Effect::GainAbilityTarget { .. }
        | Effect::ReturnFromGraveyardToHandTarget
        | Effect::DealDamageToTarget { .. }
        | Effect::CreateToken { .. }
        | Effect::RepeatPreviousSearchIf { .. }
        | Effect::CreateTokensByX { .. }
        | Effect::CreateTokensPerOtherControlledCreatureNamed { .. }
        | Effect::BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn
        | Effect::WinGame
        | Effect::DestroyTarget
        | Effect::MayDestroyTarget
        | Effect::DrawCardsIfAbilityResolvedTimesThisTurn { .. }
        | Effect::CreateTokenForTargetController { .. }
        | Effect::ShuffleTargetIntoOwnersLibrary
        | Effect::OwnerRevealsTopPermanentOntoBattlefield
        | Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX { .. }
        | Effect::SearchLibraryPutWithManaValueAtMostX { .. }
        | Effect::IfXAtLeast { .. }
        | Effect::BoostControlledCreaturesByXUntilEndOfTurn
        | Effect::GainKeywordControlledCreaturesUntilEndOfTurn { .. }
        | Effect::DamageEachCreatureX { .. }
        | Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn { .. }
        | Effect::SplitSecond
        | Effect::Convoke
        | Effect::LookAtTopCardsPickToHandRestToBottom { .. }
        | Effect::UntapAllControlledCreatures
        | Effect::ReturnCreatureCardsFromGraveyardToBattlefield { .. }
        | Effect::AdditionalCombatAndMainPhase
        | Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield
        | Effect::EnchantLand
        | Effect::AttachToTarget
        | Effect::AddManaToEnchantedPermanentController { .. }
        | Effect::CreateTokensWithHasteUntilEndOfTurn { .. }
        | Effect::EnchantForest
        | Effect::ChooseColorAsEnters
        | Effect::AddManaOfChosenColorToEnchantedPermanentController { .. }
        | Effect::CantBeCounteredSource
        | Effect::AllLandsHaveBasicLandType { .. }
        | Effect::DestroyEach { .. }
        | Effect::BecomesArtifactCreatureUntilEndOfTurn
        | Effect::MillThenMayPutPermanentFromMilled { .. }
        | Effect::HistoricEntersAsCreature { .. }
        | Effect::CounterTargetingObjectUnlessItsControllerPays { .. }
        | Effect::LookAtTopMayCastFreeByGreatestAttackingPower { .. }
        | Effect::CopyTriggeringAbility
        | Effect::PutCommanderFromCommandZoneIntoHand
        | Effect::BoostColorlessCreaturesYouControl { .. }
        | Effect::ExileTopMayPlayThisTurnCreateTokensByKind { .. }
        | Effect::VoteCarnageOrHomage
        | Effect::PlayersCantActivateLoyaltyAbilities
        | Effect::BoostCreaturesYouControl { .. }
        | Effect::AlternativeCost { .. }
        | Effect::ChooseNewTargetsForTargetStackObject
        | Effect::ChangeTargetOfTargetSingleTargetStackObject
        | Effect::CantBlockTargetThisTurn
        | Effect::PhaseOutTarget
        | Effect::CounterTargetSpellMillRandomExileUntilMayCastFree
        | Effect::CounterTargetSpell
        | Effect::ExileTarget
        | Effect::ExileTargetControllerGainsLifeEqualPower
        | Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped
        | Effect::DiscardAtRandomIfArtifactDamageEachOpponent { .. }
        | Effect::DiscardAtRandom
        | Effect::AddManaForEachCardInTargetOpponentHand { .. }
        | Effect::ExileTopMayPlayThisTurn { .. }
        | Effect::MillThenReturnCreatureMilledToHand { .. }
        | Effect::ChooseCreatureTypeAsEnters
        | Effect::PutCreatureCardOfChosenTypeFromHandOntoBattlefield
        | Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { .. }
        | Effect::LookAtTopCardOfLibraryAnyTime
        | Effect::CastArtifactAndColorlessSpellsFromTopOfLibrary
        | Effect::ExileTopCardsOfLibrary { .. }
        | Effect::BoostEquippedCreaturePerColorAmongPermanentsYouControl
        | Effect::OpponentsCantCastSpellsDuringYourTurnWhileAttachedToCreature
        | Effect::AttachSourceEquipmentToTarget
        | Effect::EternalizeSourceCard
        | Effect::CreateArtifactTokenCopyOfSource
        | Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn
        | Effect::ControllerLosesLifePerSourceCounter { .. }
        | Effect::DrawCardsPerSourceCounter { .. }
        | Effect::Discover { .. }
        | Effect::MeldSourceWith { .. }
        | Effect::EachPlayerExilesUntilNonlandYouMayCastFree
        | Effect::TransformSource
        | Effect::DamagedPlayerGetsPoisonCountersEqualToDamage
        | Effect::SagaLoreCounters { .. }
        | Effect::SourceGainsAbility { .. }
        | Effect::SearchLibraryPutArtifactWithManaCost { .. }
        | Effect::BoostSourcePerArtifactYouControl
        | Effect::CreateTwiceThatManyTokens { .. }
        | Effect::EntersTriggersTriggerAdditionalTime
        | Effect::SetBasePowerToughnessSourcePerCount { .. }
        | Effect::BoostControlledCreaturesUntilEndOfTurn { .. }
        | Effect::BoostCreatureTokensYouControl { .. }
        | Effect::BoostTargetPerControlledCreatureUntilEndOfTurn
        | Effect::EntersWithXPlusOneCounters
        | Effect::Scry { .. }
        | Effect::BoostOtherControlledRabbitsBatsBirdsMice { .. }
        | Effect::BoostEquippedCreature { .. }
        | Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards
        | Effect::CreateTokenCopyOfEachControlledToken
        | Effect::CreateXTokenCopiesOfTarget
        | Effect::ControlledCreatureTokensHaveAnyColorMana
        | Effect::ControlledCreaturesHaveAnyColorMana
        | Effect::ReturnDiedSourceAsEnchantment
        | Effect::ReduceSourceSpellCostByGreatestControlledPower
        | Effect::TieredControlledCreatureAnthem { .. }
        | Effect::PutPlusOneCounterOnEnteredPermanent
        | Effect::ControlledTokensGainIndestructibleUntilYourNextTurn
        | Effect::GainLifePerControlledToken
        | Effect::CreateTokensEqualToSourcePower { .. }
        | Effect::OffspringCost { .. }
        | Effect::GainClassLevel { .. }
        | Effect::CreateTokenCopyOfTarget
        | Effect::BoostCreatureTokensYouControlAtClassLevel { .. }
        | Effect::CreateOneOneTokenCopyOfSource
        | Effect::CreateTokensTappedAndAttacking { .. }
        | Effect::BoostAttackingCreaturesYouControlUntilEndOfTurn { .. }
        | Effect::DealDamageToTargetPerControlledCreature => {
            bail!("{path}: effect {effect:?} is unsupported")
        }
    }
    Ok(())
}

/// Non-mana activated abilities the goldfish loop executes, each with a deterministic policy.
///
/// - `UntapManaSource` (Voltaic Key): untap a tapped permanent whose plain `{T}` mana
///   ability yields strictly more mana than the activation costs, only while a castable card
///   is still waiting for mana. Sources of non-mana activated abilities are never untapped.
/// - `PutFromHand` (Quicksilver Amulet): put the highest-mana-value eligible nonland permanent
///   card from hand that cannot currently be cast by paying its own cost.
/// - `DestroyAll` (Nevinyrral's Disk): activate only if it destroys strictly more permanents
///   opponents control than permanents the goldfish player controls. Goldfish opponents control
///   no permanents, so in a normal goldfish game this never wipes the player's own board.
/// - `SearchToHand` (Ring of Three Wishes): like every policy activation, this is tried only
///   once nothing in hand can be cast, so it spends otherwise idle mana. It activates only if
///   the source has the counters its cost removes and the library holds a matching card the
///   goldfish can cast (`tutor_target`); otherwise it declines and nothing is paid. The
///   tutored card is the castable matching card with the highest mana value, ties broken by
///   the lowest card instance id, chosen again at resolution.
///
/// Every supported cost includes `{T}`, so each source activates at most once per untap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GoldfishActivation {
    UntapManaSource,
    PutFromHand,
    DestroyAll,
    SearchToHand,
    /// Inventors' Fair: `{N}, {T}, Sacrifice this: search for an artifact card, reveal it,
    /// put it into your hand`, activate only with metalcraft. See `choose_metalcraft_tutor`.
    MetalcraftTutor,
    /// `{mana}, {T}, <discard a card | pay N life | sacrifice a <type>>: <effect>` (Trading
    /// Post, Hammer of Purphoros). See `choose_costed_activation`.
    Costed(CostedMode),
}

/// The effect of a `Costed` activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CostedMode {
    /// `{mana}, {T}, Discard a card: You gain N life.`
    DiscardForLife,
    /// `{mana}, {T}, <pay life | sacrifice>: Create a <creature token>.`
    CreateToken,
    /// `{mana}, {T}, Sacrifice a <type>: Return target artifact card from your graveyard to
    /// your hand.`
    SacrificeForReturn,
    /// `{mana}, {T}, Sacrifice a <type>: Draw N cards.`
    SacrificeForDraw,
}

/// Life the goldfish keeps after paying life for a token (Trading Post's Goat): it pays only
/// while its life stays strictly above this floor.
const TOKEN_LIFE_FLOOR: i32 = 10;
/// Lands the goldfish keeps after sacrificing one for a token (Hammer of Purphoros), at least.
const SPARE_LAND_FLOOR: usize = 6;
/// The maximum hand size; cleanup discards down to it.
const MAX_HAND_SIZE: usize = 7;

/// The goldfish shape of a `{mana}, {T}, <additional cost>` activation, or `None` if the
/// ability is not one. `Err` if it is one with an effect, target, or cost the goldfish has no
/// policy for.
fn costed_mode(ability: &Ability, path: &str) -> Result<Option<CostedMode>> {
    let Some(extra) = crate::ir::costed_activation_extra(&ability.cost) else {
        return Ok(None);
    };
    let sacrifice = matches!(extra, Cost::SacrificeTarget { .. });
    let mode = match (ability.effects.as_slice(), extra) {
        (
            [
                Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount,
                },
            ],
            Cost::Discard { .. },
        ) if *amount > 0 && ability.targets.is_empty() => CostedMode::DiscardForLife,
        (
            [Effect::CreateToken { token, amount: 1 }],
            Cost::PayLife(_) | Cost::SacrificeTarget { .. },
        ) if ability.targets.is_empty() && token.validate().is_ok() => CostedMode::CreateToken,
        ([Effect::ReturnFromGraveyardToHandTarget], _)
            if sacrifice
                && matches!(ability.targets.as_slice(), [spec]
                    if spec.zones == [crate::ir::Zone::Graveyard]
                        && spec.minimum == 1
                        && spec.maximum == 1
                        && spec.filter.owner == Some(ControllerPredicate::You)
                        && spec.filter.controller.is_none()
                        && spec.filter.card_types == [CardType::Artifact]) =>
        {
            CostedMode::SacrificeForReturn
        }
        ([Effect::DrawCards { amount }], _)
            if sacrifice && *amount > 0 && ability.targets.is_empty() =>
        {
            CostedMode::SacrificeForDraw
        }
        _ => bail!(
            "{path}: {{mana}}, {{T}}, {extra:?} activation with effects {:?} has no goldfish policy",
            ability.effects
        ),
    };
    Ok(Some(mode))
}

/// A costed activation's choices, captured before costs are paid.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CostedChoice {
    /// The card discarded (DiscardForLife).
    discard: Option<CardInstanceId>,
    /// The permanent sacrificed when it is chosen before payment (expendable tokens); a land
    /// for a token is chosen after the mana is paid (`spare_land`).
    sacrifice: Option<CardInstanceId>,
    /// The graveyard card returned (SacrificeForReturn).
    target: Option<CardInstanceId>,
}

/// A permanent whose sacrifice costs the goldfish nothing it can use: a token the goldfish
/// controls, other than `source`, with no abilities and no combat damage to deal (not a
/// creature, or a creature with power 0 or less), matching the sacrifice filter. Lowest card
/// id first. Real cards are never sacrificed this way.
fn expendable_token(
    simulation: &Simulation,
    source: CardInstanceId,
    filter: &crate::ir::PermanentFilter,
) -> Result<Option<CardInstanceId>> {
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if *card == source
            || !simulation.state.is_token(*card)
            || simulation.state.prohibited_sacrifices.contains(card)
            || !simulation.definitions[card].abilities.is_empty()
            || !goldfish_permanent_matches(simulation, *card, GOLDFISH_PLAYER, filter)?
        {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if !characteristics.card_types.contains(&CardType::Creature) || characteristics.power <= 0 {
            return Ok(Some(*card));
        }
    }
    Ok(None)
}

/// Lands the goldfish controls.
fn controlled_lands(simulation: &Simulation) -> Result<Vec<CardInstanceId>> {
    let mut lands = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller == GOLDFISH_PLAYER
            && dynamic_characteristics(simulation, *card)?
                .card_types
                .contains(&CardType::Land)
        {
            lands.push(*card);
        }
    }
    Ok(lands)
}

/// The most mana any castable card the goldfish holds (or its commander in the command zone)
/// would cost right now, including commander tax.
fn largest_pending_cost(simulation: &Simulation) -> Result<u32> {
    let mut candidates = Vec::new();
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(GOLDFISH_PLAYER) {
        candidates.push(simulation.commander);
    }
    for card in playable_cards(simulation)? {
        if is_castable_card(&simulation.definitions[&card]) {
            candidates.push(card);
        }
    }
    let mut largest = 0u32;
    for card in candidates {
        let cost = simulation.state.casting_cost(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        let total = mana_value(&cost.symbols)?
            .checked_add(cost.additional_generic)
            .context("pending cost overflow")?;
        largest = largest.max(total);
    }
    Ok(largest)
}

/// The land to sacrifice for a token, if one is spare: the goldfish keeps at least
/// `max(SPARE_LAND_FLOOR, largest_pending_cost)` lands afterwards, and the land is plain (no
/// abilities other than mana abilities, so no fetch, tutor, or utility ability is lost), not
/// the source, not protected from sacrifice. Preference: tapped (its mana was already used),
/// then basic, then the lowest card id.
fn spare_land(
    simulation: &Simulation,
    source: CardInstanceId,
    filter: &crate::ir::PermanentFilter,
) -> Result<Option<CardInstanceId>> {
    let lands = controlled_lands(simulation)?;
    let keep = SPARE_LAND_FLOOR.max(
        usize::try_from(largest_pending_cost(simulation)?).context("pending cost exceeds usize")?,
    );
    if lands.len() <= keep {
        return Ok(None);
    }
    type Rank = (bool, bool, std::cmp::Reverse<CardInstanceId>);
    let mut best: Option<(Rank, CardInstanceId)> = None;
    for card in lands {
        let definition = &simulation.definitions[&card];
        if card == source
            || simulation.state.card(card)?.commander
            || simulation.state.prohibited_sacrifices.contains(&card)
            || definition
                .abilities
                .iter()
                .any(|ability| ability.kind != AbilityKind::Mana)
            || !goldfish_permanent_matches(simulation, card, GOLDFISH_PLAYER, filter)?
        {
            continue;
        }
        let key = (
            simulation.state.object(card)?.tapped,
            definition.supertypes.contains(&Supertype::Basic),
            std::cmp::Reverse(card),
        );
        if best.as_ref().is_none_or(|(best_key, _)| key > *best_key) {
            best = Some((key, card));
        }
    }
    Ok(best.map(|(_, card)| card))
}

/// The castable artifact card in the goldfish graveyard matching `filter` with the highest
/// mana value, ties broken by the lowest card id.
fn graveyard_return_target(
    simulation: &Simulation,
    filter: &crate::ir::ObjectFilter,
) -> Result<Option<CardInstanceId>> {
    let mut best: Option<(u32, CardInstanceId)> = None;
    for card in simulation.state.cards_in(Zone::Graveyard(GOLDFISH_PLAYER)) {
        let definition = &simulation.definitions[card];
        if !is_castable_card(definition) || !goldfish_object_matches(simulation, *card, filter)? {
            continue;
        }
        let value = mana_value(&definition.mana_cost)?;
        if best.is_none_or(|(best_value, best_card)| {
            value > best_value || (value == best_value && *card < best_card)
        }) {
            best = Some((value, *card));
        }
    }
    Ok(best.map(|(_, card)| card))
}

/// Goldfish policy for `Costed` activations. Like every policy activation it runs only once
/// nothing in hand can be cast, so the mana it spends is otherwise idle. It requires the
/// source to pay `{T}` (not named by a Pithing Needle effect) and the mana to be payable by
/// other sources, and then, per mode:
///
/// - `DiscardForLife`: only in the postcombat main phase with more than seven cards in hand,
///   discarding the first non-commander card — a card cleanup would discard anyway.
/// - `CreateToken` paying life: only if life stays above `TOKEN_LIFE_FLOOR` and no other
///   costed ability of the same source would activate now (recursion and draws come first).
/// - `CreateToken` sacrificing a permanent: a land only if one is spare (`spare_land`), so the
///   goldfish never sacrifices mana it needs; any other type only an `expendable_token`.
/// - `SacrificeForReturn`: only with an `expendable_token` to sacrifice and a castable
///   artifact card in the graveyard to return (highest mana value).
/// - `SacrificeForDraw`: only with an `expendable_token` to sacrifice and a nonempty library.
///
/// Otherwise it declines and nothing is paid.
fn choose_costed_activation(
    simulation: &Simulation,
    source: CardInstanceId,
    ability_index: usize,
) -> Result<Option<CostedChoice>> {
    let definition = &simulation.definitions[&source];
    let ability = &definition.abilities[ability_index];
    let Some(mode) = costed_mode(ability, "runtime costed activation")? else {
        bail!("costed policy reached a different ability shape");
    };
    let extra = crate::ir::costed_activation_extra(&ability.cost)
        .context("costed activation lost its cost shape")?;
    let Cost::Composite(costs) = &ability.cost else {
        bail!("costed activation lost its composite cost");
    };
    let Cost::Mana(mana) = &costs[0] else {
        bail!("costed activation lost its mana cost");
    };
    if !tap_symbol_available(simulation, source, GOLDFISH_PLAYER)?
        || simulation
            .state
            .prohibited_activated_names
            .contains(&definition.name)
        || plan_mana_sources_excluding(simulation, mana, 0, Some(source), false)?.is_none()
    {
        return Ok(None);
    }
    let player = simulation.state.player(GOLDFISH_PLAYER)?;
    let mut choice = CostedChoice {
        discard: None,
        sacrifice: None,
        target: None,
    };
    match extra {
        Cost::Discard { .. } => {
            if simulation.state.turn.phase != Phase::PostcombatMain {
                return Ok(None);
            }
            let hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER));
            if hand.len() <= MAX_HAND_SIZE {
                return Ok(None);
            }
            let mut first = None;
            for card in hand {
                if !simulation.state.card(*card)?.commander {
                    first = Some(*card);
                    break;
                }
            }
            let Some(card) = first else {
                return Ok(None);
            };
            choice.discard = Some(card);
        }
        Cost::PayLife(amount) => {
            if player.life_payments_prohibited
                || player.life - i32::from(*amount) <= TOKEN_LIFE_FLOOR
            {
                return Ok(None);
            }
        }
        Cost::SacrificeTarget { filter } => {
            if filter.card_types == [CardType::Land] && mode == CostedMode::CreateToken {
                if spare_land(simulation, source, filter)?.is_none() {
                    return Ok(None);
                }
            } else {
                let Some(victim) = expendable_token(simulation, source, filter)? else {
                    return Ok(None);
                };
                choice.sacrifice = Some(victim);
            }
        }
        _ => bail!("costed policy reached an unsupported additional cost"),
    }
    match mode {
        CostedMode::DiscardForLife => {}
        CostedMode::CreateToken => {
            if matches!(extra, Cost::PayLife(_)) {
                for (other_index, other) in definition.abilities.iter().enumerate() {
                    if other_index == ability_index
                        || !matches!(
                            costed_mode(other, "runtime costed activation")?,
                            Some(mode) if mode != CostedMode::CreateToken
                        )
                    {
                        continue;
                    }
                    // A check, not a choice: no oracle decision is recorded.
                    if oracle::suspended(|| {
                        choose_costed_activation(simulation, source, other_index)
                    })?
                    .is_some()
                    {
                        return Ok(None);
                    }
                }
            }
        }
        CostedMode::SacrificeForReturn => {
            let Some(target) = graveyard_return_target(simulation, &ability.targets[0].filter)?
            else {
                return Ok(None);
            };
            let filter = &ability.targets[0].filter;
            let candidates: Vec<CardInstanceId> = simulation
                .state
                .cards_in(Zone::Graveyard(GOLDFISH_PLAYER))
                .iter()
                .copied()
                .filter(|card| {
                    is_castable_card(&simulation.definitions[card])
                        && goldfish_object_matches(simulation, *card, filter).unwrap_or(false)
                })
                .collect();
            let target = choose_by_name(
                oracle::DecisionKind::Tutor,
                target,
                &candidates,
                |card| simulation.definitions[card].name.clone(),
                Some(ORACLE_SEARCH_ALTERNATIVES),
            )
            .unwrap_or(target);
            choice.target = Some(target);
        }
        CostedMode::SacrificeForDraw => {
            if simulation
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .is_empty()
            {
                return Ok(None);
            }
        }
    }
    Ok(Some(choice))
}

/// Pay a costed activation (mana from other sources, `{T}`, then the additional cost) and
/// resolve its effect. Errors leave the simulation unchanged.
fn activate_costed(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability_index: usize,
    choice: CostedChoice,
) -> Result<()> {
    let ability = simulation.definitions[&source].abilities[ability_index].clone();
    let Some(mode) = costed_mode(&ability, "costed activation")? else {
        bail!("costed activation reached a different ability shape");
    };
    let extra = crate::ir::costed_activation_extra(&ability.cost)
        .context("costed activation lost its cost shape")?
        .clone();
    let Cost::Composite(costs) = &ability.cost else {
        bail!("costed activation lost its composite cost");
    };
    let Cost::Mana(mana) = costs[0].clone() else {
        bail!("costed activation lost its mana cost");
    };
    let mut next = simulation.clone();
    let plan = plan_mana_sources_excluding(&next, &mana, 0, Some(source), false)?
        .context("activation mana became unpayable")?;
    for (mana_source, mana_ability) in plan {
        if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
            bail!("validated activation mana plan became unpayable");
        }
        execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&mana))?;
        check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(());
        }
    }
    pay_cost(&mut next.state, &mana, 0, false)?;
    if !tap_permanent(&mut next, source)? {
        bail!("costed activation source was already tapped");
    }
    match &extra {
        Cost::Discard { .. } => {
            let card = choice
                .discard
                .context("discard cost without a chosen card")?;
            if next.state.zone_of(card)? != Zone::Hand(GOLDFISH_PLAYER) {
                bail!("chosen discard left the hand");
            }
            next.state
                .move_card(card, Zone::Graveyard(GOLDFISH_PLAYER))?;
        }
        Cost::PayLife(amount) => {
            next.state.player_mut(GOLDFISH_PLAYER)?.life -= i32::from(*amount);
            check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        }
        Cost::SacrificeTarget { filter } => {
            let victim = match choice.sacrifice {
                Some(victim) => victim,
                None => spare_land(&next, source, filter)?
                    .context("spare land disappeared while paying mana")?,
            };
            if next.state.zone_of(victim)? != Zone::Battlefield
                || !goldfish_permanent_matches(&next, victim, GOLDFISH_PLAYER, filter)?
            {
                bail!("chosen sacrifice is no longer legal");
            }
            let owner = next.state.card(victim)?.owner;
            next.state.move_card(victim, Zone::Graveyard(owner))?;
        }
        _ => bail!("costed activation reached an unsupported additional cost"),
    }
    // Triggers from paying the cost go on the stack above the ability and resolve first.
    resolve_pending_abilities(&mut next)?;
    if next.outcome == GoldfishOutcome::TurnLimit {
        match (mode, &ability.effects[0]) {
            (CostedMode::DiscardForLife, Effect::ChangeLife { amount, .. }) => {
                let player = next.state.player_mut(GOLDFISH_PLAYER)?;
                player.life = player
                    .life
                    .checked_add(i32::from(*amount))
                    .context("life overflow")?;
            }
            (CostedMode::CreateToken, Effect::CreateToken { token, amount }) => {
                let before = battlefield_objects(&next)?;
                for _ in 0..*amount {
                    let created = next
                        .state
                        .create_token(token.name.clone(), GOLDFISH_PLAYER)?;
                    Arc::make_mut(&mut next.definitions).insert(created, token.card_definition());
                    next.token_colors.insert(created, token.colors.clone());
                    next.state.apply_token_entry_animations(
                        created,
                        &token.card_definition(),
                        &next.definitions,
                    )?;
                }
                queue_entry_triggers(&mut next, &before)?;
                resolve_pending_abilities(&mut next)?;
            }
            (CostedMode::SacrificeForReturn, Effect::ReturnFromGraveyardToHandTarget) => {
                // CR 608.2b: a target that left the graveyard is illegal; the ability does
                // nothing.
                let target = choice.target.context("return without a chosen target")?;
                if next.state.contains_card(target)
                    && next.state.zone_of(target)? == Zone::Graveyard(GOLDFISH_PLAYER)
                {
                    next.state.return_graveyard_card_to_owner_hand(target)?;
                }
            }
            (CostedMode::SacrificeForDraw, Effect::DrawCards { amount }) => {
                draw_cards(&mut next, *amount)?;
            }
            (mode, effect) => bail!("costed mode {mode:?} does not fit effect {effect:?}"),
        }
    }
    next.state.validate_invariants()?;
    #[cfg(test)]
    {
        next.policy_activations += 1;
    }
    *simulation = next;
    Ok(())
}

/// Preflight for non-mana activated abilities: only shapes with an executable goldfish policy
/// pass; everything else fails with a precise path.
fn goldfish_activation_kind(ability: &Ability, path: &str) -> Result<GoldfishActivation> {
    if ability.kind != AbilityKind::Activated {
        bail!(
            "{path}.kind: {:?} is not an activated ability",
            ability.kind
        );
    }
    if ability.trigger.is_some() {
        bail!("{path}.trigger: activated abilities cannot have runtime triggers");
    }
    if ability.activation_condition.is_some() {
        if metalcraft_tutor_mana_cost(ability).is_some() {
            return Ok(GoldfishActivation::MetalcraftTutor);
        }
        bail!(
            "{path}.activation_condition: conditional activated abilities have no goldfish policy"
        );
    }
    if let Some(mode) = costed_mode(ability, path)? {
        return Ok(GoldfishActivation::Costed(mode));
    }
    activation_mana_cost(&ability.cost, &format!("{path}.cost"))?;
    activation_counter_cost(&ability.cost, &format!("{path}.cost"))?;
    let [effect] = ability.effects.as_slice() else {
        bail!("{path}.effects: goldfish activated abilities must have exactly one effect");
    };
    let effect_path = format!("{path}.effects[0]");
    match effect {
        Effect::UntapTarget => {
            let [spec] = ability.targets.as_slice() else {
                bail!("{path}.targets: untap requires exactly one target");
            };
            if spec.zones != [crate::ir::Zone::Battlefield]
                || spec.minimum != 1
                || spec.maximum != 1
            {
                bail!("{path}.targets[0]: only one battlefield target is supported");
            }
            Ok(GoldfishActivation::UntapManaSource)
        }
        Effect::PutFromHandOntoBattlefield {
            filter, maximum, ..
        } => {
            if !ability.targets.is_empty() {
                bail!("{path}.targets: put-from-hand is untargeted");
            }
            if *maximum != Some(1) {
                bail!("{effect_path}.maximum: only single-card puts have a goldfish policy");
            }
            if filter.card_types.is_empty() || filter.card_types.contains(&CardType::Land) {
                bail!(
                    "{effect_path}.filter: only nonland permanent-type filters have a goldfish policy"
                );
            }
            Ok(GoldfishActivation::PutFromHand)
        }
        Effect::DestroyAll { .. } => {
            if !ability.targets.is_empty() {
                bail!("{path}.targets: destroy-all is untargeted");
            }
            Ok(GoldfishActivation::DestroyAll)
        }
        Effect::SearchLibraryPutInHand { .. } => {
            if !ability.targets.is_empty() {
                bail!("{path}.targets: search-to-hand is untargeted");
            }
            Ok(GoldfishActivation::SearchToHand)
        }
        other => {
            bail!("{effect_path}: activated effect {other:?} has no goldfish activation policy")
        }
    }
}

/// The generic mana cost of Inventors' Fair's exact tutor shape, or `None` for any other
/// ability: an untargeted activated ability, activate only if you control N >= 1 artifacts
/// (the restriction alone), cost exactly `[{generic}, {T}, sacrifice this]`, and the single
/// effect "search your library for an artifact card, reveal it, put it into your hand".
fn metalcraft_tutor_mana_cost(ability: &Ability) -> Option<Vec<ManaSymbol>> {
    let Cost::Composite(costs) = &ability.cost else {
        return None;
    };
    let [Cost::Mana(symbols), Cost::TapSource, Cost::SacrificeSource] = costs.as_slice() else {
        return None;
    };
    let supported = ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.targets.is_empty()
        && matches!(ability.activation_condition, Some(Condition::ControlsArtifactsAtLeast(count)) if count > 0)
        && !symbols.is_empty()
        && symbols
            .iter()
            .all(|symbol| matches!(symbol, ManaSymbol::Generic(_)))
        && matches!(
            ability.effects.as_slice(),
            [Effect::SearchLibraryPutInHand {
                filter: crate::ir::SearchLibraryFilter { card_types, subtypes_any, basic: None },
                reveal: true,
            }] if card_types.as_slice() == [CardType::Artifact] && subtypes_any.is_empty()
        );
    supported.then(|| symbols.clone())
}

/// Inventors' Fair tutor policy. Runs only where every other policy activation runs: after
/// the main phase can cast nothing more, so the mana it spends is otherwise idle. Activates
/// only if all of these hold, and returns the artifact it will fetch:
///
/// - metalcraft holds now (the activation restriction; CR 602.5b);
/// - the source can pay `{T}`, may be sacrificed, and is not named by a Pithing Needle effect;
/// - the generic cost can be paid by mana sources other than the source itself;
/// - the library holds an artifact card the goldfish can cast whose mana value is at most the
///   plain `{T}` mana the player's OTHER permanents produce (tapped or not) — so the land is
///   never sacrificed for a card the remaining mana base cannot cast in a single turn. Among
///   those, the highest mana value, ties broken by the lowest card instance id.
///
/// Otherwise the Fair stays on the battlefield as a land.
fn choose_metalcraft_tutor(
    simulation: &Simulation,
    source: CardInstanceId,
    ability: &Ability,
) -> Result<Option<CardInstanceId>> {
    let Some(cost) = metalcraft_tutor_mana_cost(ability) else {
        bail!("metalcraft tutor policy reached a different ability shape");
    };
    let definition = &simulation.definitions[&source];
    if !activation_condition_holds(simulation, source, ability.activation_condition.as_ref())?
        || !tap_symbol_available(simulation, source, GOLDFISH_PLAYER)?
        || simulation.state.prohibited_sacrifices.contains(&source)
        || simulation
            .state
            .prohibited_activated_names
            .contains(&definition.name)
    {
        return Ok(None);
    }
    if plan_mana_sources_excluding(simulation, &cost, 0, Some(source), false)?.is_none() {
        return Ok(None);
    }
    let mut budget = 0u32;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if *card != source && simulation.state.object(*card)?.controller == GOLDFISH_PLAYER {
            budget = budget
                .checked_add(plain_tap_mana_yield(simulation, *card)?)
                .context("mana budget overflow")?;
        }
    }
    let [Effect::SearchLibraryPutInHand { filter, .. }] = ability.effects.as_slice() else {
        bail!("metalcraft tutor policy reached a different effect");
    };
    let mut best: Option<(u32, CardInstanceId)> = None;
    for card in simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)) {
        let candidate = &simulation.definitions[card];
        if !filter.matches(candidate) || !is_castable_card(candidate) {
            continue;
        }
        let value = mana_value(&candidate.mana_cost)?;
        if value <= budget
            && best.is_none_or(|(best_value, best_card)| {
                value > best_value || (value == best_value && *card < best_card)
            })
        {
            best = Some((value, *card));
        }
    }
    Ok(best.map(|(_, card)| card))
}

/// Pay the Fair's costs (generic mana from other sources, `{T}`, sacrifice) and resolve the
/// search: the card chosen before payment if it is still in the library, otherwise the
/// lowest-id artifact card left (a search of a library with an artifact must find one under
/// this policy), otherwise nothing (fail to find). The library is shuffled either way.
fn activate_metalcraft_tutor(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability_index: usize,
    chosen: CardInstanceId,
) -> Result<()> {
    let ability = simulation.definitions[&source].abilities[ability_index].clone();
    let cost =
        metalcraft_tutor_mana_cost(&ability).context("metalcraft tutor shape is unsupported")?;
    let mut next = simulation.clone();
    let plan = plan_mana_sources_excluding(&next, &cost, 0, Some(source), false)?
        .context("activation mana became unpayable")?;
    for (mana_source, mana_ability) in plan {
        if mana_source == source {
            bail!("metalcraft tutor would pay with its own source");
        }
        if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
            bail!("validated activation mana plan became unpayable");
        }
        execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost))?;
        check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(());
        }
    }
    pay_cost(&mut next.state, &cost, 0, false)?;
    if !tap_permanent(&mut next, source)? {
        bail!("metalcraft tutor source was already tapped");
    }
    let owner = next.state.card(source)?.owner;
    next.state.move_card(source, Zone::Graveyard(owner))?;
    resolve_pending_abilities(&mut next)?;
    if next.outcome == GoldfishOutcome::TurnLimit {
        let effect = &ability.effects[0];
        let Effect::SearchLibraryPutInHand { filter, .. } = effect else {
            bail!("metalcraft tutor reached a different effect");
        };
        let library = next.state.cards_in(Zone::Library(GOLDFISH_PLAYER));
        let selected = if library.contains(&chosen) && filter.matches(&next.definitions[&chosen]) {
            Some(chosen)
        } else {
            library
                .iter()
                .copied()
                .filter(|card| filter.matches(&next.definitions[card]))
                .min()
        };
        let candidates: Vec<CardInstanceId> = library
            .iter()
            .copied()
            .filter(|card| {
                filter.matches(&next.definitions[card]) && is_castable_card(&next.definitions[card])
            })
            .collect();
        let selected =
            oracle_tutor_pick(&mut next.state, &next.definitions, selected, &candidates)?;
        next.state.search_library_put_in_hand(
            GOLDFISH_PLAYER,
            effect,
            &next.definitions,
            LibrarySearchChoice::Select(selected.into_iter().collect()),
        )?;
    }
    next.state.validate_invariants()?;
    #[cfg(test)]
    {
        next.policy_activations += 1;
    }
    *simulation = next;
    Ok(())
}

/// Moonsilver Key policy (`ir::is_moonsilver_key_activation`: "{1}, {T}, Sacrifice this: Search
/// your library for an artifact card with a mana ability or a basic land card, reveal it, put
/// it into your hand, then shuffle."). Runs only where every other policy activation runs:
/// after the main phase can cast nothing more, so the {1} it spends is otherwise idle (the Key
/// has no other ability, so sacrificing it gives up nothing but the {1}). Activates only if the
/// source can pay `{T}`, may be sacrificed, is not named by a Pithing Needle effect, and `{1}`
/// can be paid by mana sources other than the Key; the card it will fetch
/// (`moonsilver_key_target`) must exist. Returns that card.
fn choose_moonsilver_key(
    simulation: &Simulation,
    source: CardInstanceId,
) -> Result<Option<CardInstanceId>> {
    let definition = &simulation.definitions[&source];
    if !tap_symbol_available(simulation, source, GOLDFISH_PLAYER)?
        || simulation.state.prohibited_sacrifices.contains(&source)
        || simulation
            .state
            .prohibited_activated_names
            .contains(&definition.name)
    {
        return Ok(None);
    }
    if plan_mana_sources_excluding(
        simulation,
        &[ManaSymbol::Generic(1)],
        0,
        Some(source),
        false,
    )?
    .is_none()
    {
        return Ok(None);
    }
    moonsilver_key_target(simulation, source)
}

/// Whether the goldfish's hand holds a land card it would play (`play_available_lands`).
fn hand_has_playable_land(simulation: &Simulation) -> bool {
    simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .iter()
        .any(|card| is_playable_land(&simulation.definitions[card]))
}

/// The card Moonsilver Key's search fetches, among library cards that are legal
/// (`ir::is_mana_artifact_or_basic_land` is `Some(true)`; a card whose legality cannot be
/// determined is never selected, which is always legal since finding nothing is legal):
///
/// 1. a basic land, if a land play is still available this turn and the hand holds no land to
///    play (`play_available_lands` then plays it this phase);
/// 2. otherwise an artifact the goldfish can cast (`is_castable_card`) whose mana value is at
///    most the plain `{T}` mana the goldfish's OTHER permanents produce (tapped or not), the
///    highest mana value first, Forsaken Monument counted as above Coveted Jewel;
/// 3. otherwise a basic land, if the hand holds no land to play (next turn's land drop);
/// 4. otherwise nothing: the Key is kept for a later turn.
///
/// The basic land is the one whose color (by basic land type) the hand's nonland cards and the
/// commander in the command zone need most (`color_demand`), colorless or unknown types last.
/// Ties are broken by the lowest card instance id.
fn moonsilver_key_target(
    simulation: &Simulation,
    source: CardInstanceId,
) -> Result<Option<CardInstanceId>> {
    let demand = color_demand(simulation)?;
    let mut best_basic: Option<(u32, CardInstanceId)> = None;
    let mut best_artifact: Option<(u32, CardInstanceId)> = None;
    let mut budget = 0u32;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if *card != source && simulation.state.object(*card)?.controller == GOLDFISH_PLAYER {
            budget = budget
                .checked_add(plain_tap_mana_yield(simulation, *card)?)
                .context("mana budget overflow")?;
        }
    }
    for card in simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)) {
        let definition = &simulation.definitions[card];
        if crate::ir::is_mana_artifact_or_basic_land(definition) != Some(true) {
            continue;
        }
        if definition.card_types.contains(&CardType::Land) {
            let score = basic_land_colors(definition)
                .into_iter()
                .map(|color| demand[color_index(color)])
                .max()
                .unwrap_or(0);
            if best_basic.is_none_or(|(best_score, _)| score > best_score) {
                best_basic = Some((score, *card));
            }
        } else if is_castable_card(definition) {
            let value = mana_value(&definition.mana_cost)?;
            // Forsaken Monument ranks between mana value 6 and 7 (above Coveted Jewel): an
            // extra {C} per colorless {T} mana ability and +2/+2 for Bello's colorless
            // creatures. Oracle tutor gap (Dec 22, 2026): when the Key fetched the Jewel,
            // Monument was the most common better pick, and Monument picks were never beaten;
            // same-seed A/B: 2k 8.5550 -> 8.5390, 9,999 8.5610 -> 8.5460.
            let rank = value * 10
                + if crate::ir::is_forsaken_monument_card(definition) {
                    15
                } else {
                    0
                };
            if value <= budget && best_artifact.is_none_or(|(best_rank, _)| rank > best_rank) {
                best_artifact = Some((rank, *card));
            }
        }
    }
    let basic = best_basic.map(|(_, card)| card);
    let artifact = best_artifact.map(|(_, card)| card);
    let needs_land = !hand_has_playable_land(simulation);
    let land_play_left = simulation.state.player(GOLDFISH_PLAYER)?.land_plays_used
        < simulation
            .state
            .land_play_limit(GOLDFISH_PLAYER, &simulation.definitions)?;
    if needs_land && land_play_left && basic.is_some() {
        return Ok(basic);
    }
    if artifact.is_some() {
        return Ok(artifact);
    }
    Ok(if needs_land { basic } else { None })
}

/// The colors a basic land card's mana abilities add (Wastes: none).
fn basic_land_colors(definition: &CardDefinition) -> Vec<crate::ir::Color> {
    use crate::ir::Color;
    let mut colors = Vec::new();
    for ability in &definition.abilities {
        if ability.kind != AbilityKind::Mana {
            continue;
        }
        for effect in &ability.effects {
            let Effect::AddMana { mana, .. } = effect else {
                continue;
            };
            let color = match mana {
                ManaSymbol::White => Color::White,
                ManaSymbol::Blue => Color::Blue,
                ManaSymbol::Black => Color::Black,
                ManaSymbol::Red => Color::Red,
                ManaSymbol::Green => Color::Green,
                _ => continue,
            };
            if !colors.contains(&color) {
                colors.push(color);
            }
        }
    }
    colors
}

/// Pay Moonsilver Key's costs ({1} from other sources, `{T}`, sacrifice) and resolve its search:
/// the card chosen before payment if it is still in the library, otherwise the policy's choice
/// now (`moonsilver_key_target`), otherwise nothing (fail to find). The library is shuffled
/// either way (the engine's `search_mana_artifact_or_basic_land`).
fn activate_moonsilver_key(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability_index: usize,
    chosen: CardInstanceId,
) -> Result<()> {
    let ability = simulation.definitions[&source].abilities[ability_index].clone();
    if !crate::ir::is_moonsilver_key_activation(&ability) {
        bail!("Moonsilver Key policy reached a different ability shape");
    }
    let cost = [ManaSymbol::Generic(1)];
    let mut next = simulation.clone();
    let plan = plan_mana_sources_excluding(&next, &cost, 0, Some(source), false)?
        .context("activation mana became unpayable")?;
    for (mana_source, mana_ability) in plan {
        if mana_source == source {
            bail!("Moonsilver Key would pay with its own source");
        }
        if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
            bail!("validated activation mana plan became unpayable");
        }
        execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost))?;
        check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(());
        }
    }
    pay_cost(&mut next.state, &cost, 0, false)?;
    if !tap_permanent(&mut next, source)? {
        bail!("Moonsilver Key was already tapped");
    }
    let owner = next.state.card(source)?.owner;
    next.state.move_card(source, Zone::Graveyard(owner))?;
    resolve_pending_abilities(&mut next)?;
    if next.outcome == GoldfishOutcome::TurnLimit {
        let library = next.state.cards_in(Zone::Library(GOLDFISH_PLAYER));
        let selected = if library.contains(&chosen)
            && crate::ir::is_mana_artifact_or_basic_land(&next.definitions[&chosen]) == Some(true)
        {
            Some(chosen)
        } else {
            moonsilver_key_target(&next, source)?
        };
        let candidates: Vec<CardInstanceId> = next
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .iter()
            .copied()
            .filter(|card| {
                let definition = &next.definitions[card];
                crate::ir::is_mana_artifact_or_basic_land(definition) == Some(true)
                    && (definition.card_types.contains(&CardType::Land)
                        || is_castable_card(definition))
            })
            .collect();
        let selected =
            oracle_tutor_pick(&mut next.state, &next.definitions, selected, &candidates)?;
        if let Some(card) = selected {
            next.state.move_card(card, Zone::Hand(GOLDFISH_PLAYER))?;
        }
        next.state.shuffle_library(GOLDFISH_PLAYER)?;
    }
    next.state.validate_invariants()?;
    #[cfg(test)]
    {
        next.policy_activations += 1;
    }
    *simulation = next;
    Ok(())
}

/// The mana part of an activated cost made of exactly one `{T}` and at most one mana cost.
fn activation_mana_cost(cost: &Cost, path: &str) -> Result<Vec<ManaSymbol>> {
    match cost {
        Cost::TapSource => Ok(Vec::new()),
        Cost::Composite(costs) => {
            let taps = costs
                .iter()
                .filter(|cost| matches!(cost, Cost::TapSource))
                .count();
            let mana: Vec<_> = costs
                .iter()
                .filter_map(|cost| match cost {
                    Cost::Mana(symbols) => Some(symbols),
                    _ => None,
                })
                .collect();
            let counters = costs
                .iter()
                .filter(|cost| matches!(cost, Cost::RemoveCounters { .. }))
                .count();
            if taps != 1
                || mana.len() > 1
                || counters > 1
                || taps + mana.len() + counters != costs.len()
            {
                bail!(
                    "{path}: activated cost {cost:?} has no goldfish payment (requires {{T}} plus at most one mana cost and one remove-counters cost)"
                );
            }
            Ok(mana
                .first()
                .map(|symbols| symbols.to_vec())
                .unwrap_or_default())
        }
        _ => bail!("{path}: activated cost {cost:?} has no goldfish payment (requires {{T}})"),
    }
}

/// The number of wish counters an activated cost removes from its source (0 if none). Only
/// wish counters are stored by the goldfish runtime; other counter kinds fail closed.
fn activation_counter_cost(cost: &Cost, path: &str) -> Result<u8> {
    let parts = match cost {
        Cost::Composite(costs) => costs.as_slice(),
        cost => std::slice::from_ref(cost),
    };
    let mut removed = 0u8;
    for part in parts {
        if let Cost::RemoveCounters { counter, amount } = part {
            if *counter != crate::ir::CounterType::Wish || *amount == 0 {
                bail!("{path}: remove-counters cost {part:?} has no goldfish payment");
            }
            removed = removed
                .checked_add(*amount)
                .context("remove-counters cost overflow")?;
        }
    }
    Ok(removed)
}

/// Whether the source has the wish counters its activation cost removes.
fn source_has_cost_counters(
    simulation: &Simulation,
    source: CardInstanceId,
    cost: &Cost,
) -> Result<bool> {
    let needed = activation_counter_cost(cost, "runtime activation cost")?;
    Ok(needed == 0
        || simulation
            .state
            .object(source)?
            .counters
            .get(crate::ir::CounterType::Wish.game_counter_name())
            .is_some_and(|count| *count >= u32::from(needed)))
}

/// The search-to-hand policy's card: among library cards matching `filter` that the
/// goldfish can cast, the highest mana value, ties broken by the lowest card instance id.
fn tutor_target(
    simulation: &Simulation,
    filter: &crate::ir::SearchLibraryFilter,
) -> Result<Option<CardInstanceId>> {
    let mut best: Option<(u32, CardInstanceId)> = None;
    for card in simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)) {
        let definition = &simulation.definitions[card];
        if !filter.matches(definition) || !is_castable_card(definition) {
            continue;
        }
        let value = mana_value(&definition.mana_cost)?;
        if best.is_none_or(|(best_value, best_card)| {
            value > best_value || (value == best_value && *card < best_card)
        }) {
            best = Some((value, *card));
        }
    }
    Ok(best.map(|(_, card)| card))
}

/// A resolved choice for one policy activation, captured before costs are paid.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ActivationChoice {
    Untap {
        target: CardInstanceId,
        object: crate::game::ObjectId,
    },
    Put(CardInstanceId),
    DestroyAll,
    /// The tutored card is chosen on resolution (`tutor_target`).
    SearchToHand,
}

/// Whether a castable card (commander in the command zone or a castable hand card) exists
/// that cannot currently be paid for: extra mana is only useful while something waits for it.
fn castable_card_waiting_for_mana(simulation: &Simulation) -> Result<bool> {
    let mut candidates = Vec::new();
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(GOLDFISH_PLAYER)
        && is_nonland_permanent(&simulation.definitions[&simulation.commander])
    {
        candidates.push(simulation.commander);
    }
    for card in playable_cards(simulation)? {
        if is_castable_card(&simulation.definitions[&card]) {
            candidates.push(card);
        }
    }
    for card in candidates {
        let cost = simulation.state.casting_cost(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        if plan_spell_mana_sources(simulation, card, &cost.symbols, cost.additional_generic)?
            .is_none()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Total mana a permanent's best plain `{T}` mana ability produces, if it has one usable now.
fn plain_tap_mana_yield(simulation: &Simulation, card: CardInstanceId) -> Result<u32> {
    let mut best = 0;
    for ability in &battlefield_mana_abilities(simulation, card)? {
        if !supported_mana_ability(ability)
            || ability.cost != Cost::TapSource
            || !activation_condition_holds(simulation, card, ability.activation_condition.as_ref())?
            || !mana_ability_has_legal_choice(simulation, ability)
        {
            continue;
        }
        let mut total = 0u32;
        for effect in &ability.effects {
            let amount = match effect {
                Effect::AddMana { amount, .. }
                | Effect::AddManaAnyColor { amount }
                | Effect::AddManaChoice { amount, .. }
                | Effect::AddManaCommanderIdentity { amount } => u32::from(*amount),
                _ => 0,
            };
            total = total.checked_add(amount).context("mana yield overflow")?;
        }
        best = best.max(total);
    }
    Ok(best)
}

fn goldfish_object_matches(
    simulation: &Simulation,
    card: CardInstanceId,
    filter: &crate::ir::ObjectFilter,
) -> Result<bool> {
    let definition = &simulation.definitions[&card];
    let characteristics = dynamic_characteristics(simulation, card)?;
    let controller = simulation.state.object(card)?.controller;
    let owner = simulation.state.card(card)?.owner;
    let relative = |predicate: ControllerPredicate, player: PlayerId| match predicate {
        ControllerPredicate::You => player == GOLDFISH_PLAYER,
        ControllerPredicate::Opponent => player != GOLDFISH_PLAYER,
        ControllerPredicate::Any => true,
    };
    let value = mana_value(&definition.mana_cost)?;
    Ok(filter
        .controller
        .is_none_or(|predicate| relative(predicate, controller))
        && filter
            .owner
            .is_none_or(|predicate| relative(predicate, owner))
        && (filter.card_types.is_empty()
            || filter
                .card_types
                .iter()
                .any(|kind| characteristics.card_types.contains(kind)))
        && filter
            .subtypes
            .iter()
            .all(|subtype| characteristics.subtypes.contains(subtype))
        && !filter
            .excluded_card_types
            .iter()
            .any(|kind| characteristics.card_types.contains(kind))
        && !filter
            .excluded_subtypes
            .iter()
            .any(|subtype| characteristics.subtypes.contains(subtype))
        && filter
            .token
            .is_none_or(|token| simulation.state.is_token(card) == token)
        && filter
            .basic
            .is_none_or(|basic| definition.supertypes.contains(&Supertype::Basic) == basic)
        && filter
            .minimum_mana_value
            .is_none_or(|minimum| value >= u32::from(minimum))
        && filter
            .maximum_mana_value
            .is_none_or(|maximum| value <= u32::from(maximum)))
}

fn goldfish_permanent_matches(
    simulation: &Simulation,
    card: CardInstanceId,
    controller: PlayerId,
    filter: &crate::ir::PermanentFilter,
) -> Result<bool> {
    let characteristics = dynamic_characteristics(simulation, card)?;
    let object = simulation.state.object(card)?;
    let controller_matches = match filter.controller {
        ControllerPredicate::You => object.controller == controller,
        ControllerPredicate::Opponent => object.controller != controller,
        ControllerPredicate::Any => true,
    };
    Ok(controller_matches
        && (!filter.token || simulation.state.is_token(card))
        && (!filter.untapped || !object.tapped)
        && (filter.card_types.is_empty()
            || filter
                .card_types
                .iter()
                .any(|kind| characteristics.card_types.contains(kind)))
        && !filter
            .excluded_subtypes
            .iter()
            .any(|subtype| characteristics.subtypes.contains(subtype))
        && filter.minimum_mana_value.is_none_or(|minimum| {
            mana_value(&simulation.definitions[&card].mana_cost)
                .is_ok_and(|value| value >= u32::from(minimum))
        }))
}

/// Permanents a destroy-all would destroy right now, in battlefield order.
fn destroy_all_victims(
    simulation: &Simulation,
    controller: PlayerId,
    filter: &crate::ir::PermanentFilter,
) -> Result<Vec<CardInstanceId>> {
    let mut victims = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if goldfish_permanent_matches(simulation, *card, controller, filter)?
            && !dynamic_characteristics(simulation, *card)?.indestructible
        {
            victims.push(*card);
        }
    }
    Ok(victims)
}

fn choose_activation(
    simulation: &Simulation,
    source: CardInstanceId,
    ability: &Ability,
    kind: GoldfishActivation,
    cost: &[ManaSymbol],
) -> Result<Option<ActivationChoice>> {
    match kind {
        GoldfishActivation::UntapManaSource => {
            if !castable_card_waiting_for_mana(simulation)? {
                return Ok(None);
            }
            Ok(ranked_untap_targets(simulation, source, ability, cost)?
                .first()
                .map(|target| untap_choice(simulation, *target)))
        }
        GoldfishActivation::PutFromHand => Ok(ranked_put_from_hand(simulation, ability)?
            .first()
            .map(|card| ActivationChoice::Put(*card))),
        GoldfishActivation::DestroyAll => {
            let Effect::DestroyAll { filter, .. } = &ability.effects[0] else {
                bail!("destroy-all policy reached a different effect");
            };
            let victims = destroy_all_victims(simulation, GOLDFISH_PLAYER, filter)?;
            // A dies trigger (Vaultborn Tyrant's) has no goldfish runtime, so a
            // wipe that would kill such a permanent is declined (a legal under-use).
            if victims
                .iter()
                .any(|card| has_dies_trigger(&simulation.definitions[card]))
            {
                return Ok(None);
            }
            let mut own = 0usize;
            let mut opposing = 0usize;
            for card in &victims {
                if simulation.state.object(*card)?.controller == GOLDFISH_PLAYER {
                    own += 1;
                } else {
                    opposing += 1;
                }
            }
            Ok((opposing > own).then_some(ActivationChoice::DestroyAll))
        }
        GoldfishActivation::SearchToHand => {
            let Effect::SearchLibraryPutInHand { filter, .. } = &ability.effects[0] else {
                bail!("search-to-hand policy reached a different effect");
            };
            // Declines (no activation, nothing paid) when no castable card can be tutored.
            Ok(tutor_target(simulation, filter)?.map(|_| ActivationChoice::SearchToHand))
        }
        GoldfishActivation::MetalcraftTutor => {
            bail!("metalcraft tutor is chosen by choose_metalcraft_tutor")
        }
        GoldfishActivation::Costed(_) => {
            bail!("costed activations are chosen by choose_costed_activation")
        }
    }
}

/// Voltaic Key-style untap targets, the policy's best first: tapped goldfish mana sources
/// without activated abilities whose plain `{T}` yield exceeds the activation's cost, highest
/// yield first (ties: battlefield order).
fn ranked_untap_targets(
    simulation: &Simulation,
    source: CardInstanceId,
    ability: &Ability,
    cost: &[ManaSymbol],
) -> Result<Vec<CardInstanceId>> {
    let cost_total = mana_value(cost)?;
    let mut ranked: Vec<(u32, CardInstanceId)> = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if *card == source
            || !object.tapped
            || object.controller != GOLDFISH_PLAYER
            || object.abilities_removed
            || object
                .untap_restrictions
                .contains(&crate::game::UntapRestriction::Never)
            || object.counters.get("stun").is_some_and(|count| *count > 0)
            || simulation.definitions[card]
                .abilities
                .iter()
                .any(|ability| ability.kind == AbilityKind::Activated)
            || !goldfish_object_matches(simulation, *card, &ability.targets[0].filter)?
        {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if object.summoning_sick
            && characteristics.card_types.contains(&CardType::Creature)
            && !characteristics.haste
        {
            continue;
        }
        let produced = plain_tap_mana_yield(simulation, *card)?;
        if produced > cost_total {
            ranked.push((produced, *card));
        }
    }
    // Stable: battlefield order on equal yields, as the strict "better than" scan picked.
    ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    Ok(ranked.into_iter().map(|(_, card)| card).collect())
}

fn untap_choice(simulation: &Simulation, target: CardInstanceId) -> ActivationChoice {
    ActivationChoice::Untap {
        target,
        object: simulation
            .state
            .card(target)
            .expect("battlefield card exists")
            .object_id,
    }
}

/// Put-from-hand candidates (Monster Manual, Quicksilver Amulet), the policy's best first:
/// castable nonland permanent cards the goldfish cannot pay for now, highest mana value first
/// (ties: hand order).
fn ranked_put_from_hand(simulation: &Simulation, ability: &Ability) -> Result<Vec<CardInstanceId>> {
    let Effect::PutFromHandOntoBattlefield { filter, .. } = &ability.effects[0] else {
        bail!("put-from-hand policy reached a different effect");
    };
    let mut ranked: Vec<(u32, CardInstanceId)> = Vec::new();
    for card in simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)) {
        let definition = &simulation.definitions[card];
        if !filter.matches(definition)
            || !crate::game::is_permanent_card(definition)
            || definition.card_types.contains(&CardType::Land)
            // Held cards (Coercive Portal, ...) are never cast or put
            // onto the battlefield; `is_castable_card` covers every held family.
            || !is_castable_card(definition)
        {
            continue;
        }
        let casting = simulation.state.casting_cost(
            *card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        if plan_spell_mana_sources(
            simulation,
            *card,
            &casting.symbols,
            casting.additional_generic,
        )?
        .is_some()
        {
            continue;
        }
        let value = mana_value(&definition.mana_cost)?;
        ranked.push((value, *card));
    }
    ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    Ok(ranked.into_iter().map(|(_, card)| card).collect())
}

/// Oracle target hook for an approved activation (`DecisionKind::Target`): another Voltaic Key
/// untap target or put-from-hand card (one per distinct name, at most 4 alternatives).
fn oracle_activation_target(
    simulation: &mut Simulation,
    source: CardInstanceId,
    index: usize,
    kind: GoldfishActivation,
    cost: &[ManaSymbol],
    choice: ActivationChoice,
) -> Result<ActivationChoice> {
    if !oracle::active() {
        return Ok(choice);
    }
    let ability = simulation.definitions[&source].abilities[index].clone();
    let ability = &ability;
    let chosen = match &choice {
        ActivationChoice::Untap { target, .. } if kind == GoldfishActivation::UntapManaSource => {
            let ranked = ranked_untap_targets(simulation, source, ability, cost)?;
            choose_by_name(
                oracle::DecisionKind::Target,
                *target,
                &ranked,
                |card| format!("untap {}", simulation.definitions[card].name),
                Some(4),
            )
            .map(|card| untap_choice(simulation, card))
        }
        ActivationChoice::Put(card) => {
            let ranked = ranked_put_from_hand(simulation, ability)?;
            choose_by_name(
                oracle::DecisionKind::Target,
                *card,
                &ranked,
                |card| format!("put {}", simulation.definitions[card].name),
                Some(4),
            )
            .map(ActivationChoice::Put)
        }
        _ => None,
    };
    apply_oracle_resample(&mut simulation.state)?;
    Ok(chosen.unwrap_or(choice))
}

/// Oracle per-activation gate (`oracle::DecisionKind::Gate`): activate this policy-approved
/// ability, or skip it (and later offers of it) for the rest of this main phase so the next
/// approved activation is tried instead.
fn oracle_skips_activation(
    simulation: &mut Simulation,
    source: CardInstanceId,
    index: usize,
) -> Result<bool> {
    if !oracle::active() {
        return Ok(false);
    }
    let key = format!("{source:?}#{index}");
    if oracle::named_skipped(&key) {
        return Ok(true);
    }
    let name = &simulation.definitions[&source].name;
    let skip = oracle::decide(oracle::DecisionKind::Gate, 2, || {
        vec![
            format!("activate {name}#{index}"),
            format!("skip {name}#{index}"),
        ]
    }) == 1;
    apply_oracle_resample(&mut simulation.state)?;
    if skip {
        oracle::skip_named(key);
    }
    Ok(skip)
}

/// Activate the first policy-approved non-mana activated ability, in battlefield and ability
/// order. Returns whether anything was activated.
fn activate_next_ability(simulation: &mut Simulation) -> Result<bool> {
    activate_next_ability_mode(simulation, false)
}

/// `activate_next_ability`, or (`force_tap`, the oracle's "force-tap-activation") only the
/// `{T}` activations the policy declines because the source's attack outvalues them
/// (`attack_outvalues_tap_activation`): the first such approved activation is made.
fn activate_next_ability_mode(simulation: &mut Simulation, force_tap: bool) -> Result<bool> {
    let candidates: Vec<(CardInstanceId, usize)> = simulation
        .state
        .cards_in(Zone::Battlefield)
        .iter()
        // Only the goldfish's own permanents (versus-mode opponents control permanents too).
        .filter(|source| {
            simulation
                .state
                .object(**source)
                .is_ok_and(|object| object.controller == GOLDFISH_PLAYER)
        })
        .flat_map(|source| {
            simulation.definitions[source]
                .abilities
                .iter()
                .enumerate()
                .filter(|(_, ability)| {
                    ability.kind == AbilityKind::Activated
                        && !supported_search_activation(ability)
                        && !crate::ir::is_boseiju_channel_ability(ability)
                        && !crate::ir::is_sokenzan_channel_ability(ability)
                        && !is_held_lands_part(ability)
                        // Crew is activated only by the combat policy (`crew_vehicles`).
                        && !crate::ir::is_crew_ability(ability)
                        // Aggravated Assault: `activate_aggravated_assault` only.
                        && !crate::ir::is_aggravated_assault_ability(ability)
                        // Belbe's Portal's activation is never used; Mystic Forge's exile:
                        // `forge_ring::activate_forge_exile` only.
                        && !is_cast_only_portal_forge_card(&simulation.definitions[source])
                        // The One Ring's burden draw: `forge_ring::activate_ring_draw` only.
                        && !crate::ir::is_one_ring_draw_ability(ability)
                        // Fanatic of Rhonas's eternalize works only from the graveyard.
                        && !crate::ir::is_fanatic_of_rhonas_eternalize(ability)
                        // Trumpeting Carnosaur's damage ability works only from the hand.
                        && !crate::ir::is_carnosaur_hand_damage_ability(ability)
                        // Conqueror's Flail's equip: `activate_equip` only.
                        && !crate::ir::is_conquerors_flail_equip(ability)
                        // Etali's transform: `etali_saga::activate_etali_transform` only.
                        && !crate::ir::is_etali_family_part(ability)
                        // Loyalty abilities: `planeswalker::activate_planeswalkers` only.
                        && !crate::ir::is_planeswalker_family_part(ability)
                })
                .map(|(index, _)| (*source, index))
        })
        .collect();
    for (source, index) in candidates {
        let definition = &simulation.definitions[&source];
        let ability = &definition.abilities[index];
        if crate::ir::is_moonsilver_key_activation(ability) {
            if force_tap {
                continue;
            }
            if let Some(chosen) = choose_moonsilver_key(simulation, source)? {
                if !force_tap && oracle_skips_activation(simulation, source, index)? {
                    continue;
                }
                activate_moonsilver_key(simulation, source, index, chosen)?;
                return Ok(true);
            }
            continue;
        }
        {
            let kind = goldfish_activation_kind(ability, "runtime activation")?;
            if attack_outvalues_tap_activation(simulation, source, &ability.cost)? != force_tap {
                continue;
            }
            if kind == GoldfishActivation::MetalcraftTutor {
                if let Some(chosen) = choose_metalcraft_tutor(simulation, source, ability)? {
                    if !force_tap && oracle_skips_activation(simulation, source, index)? {
                        continue;
                    }
                    activate_metalcraft_tutor(simulation, source, index, chosen)?;
                    return Ok(true);
                }
                continue;
            }
            if let GoldfishActivation::Costed(_) = kind {
                if let Some(choice) = choose_costed_activation(simulation, source, index)? {
                    if !force_tap && oracle_skips_activation(simulation, source, index)? {
                        continue;
                    }
                    activate_costed(simulation, source, index, choice)?;
                    return Ok(true);
                }
                continue;
            }
            if !tap_symbol_available(simulation, source, GOLDFISH_PLAYER)?
                || simulation
                    .state
                    .prohibited_activated_names
                    .contains(&definition.name)
                || !source_has_cost_counters(simulation, source, &ability.cost)?
            {
                continue;
            }
            let cost = activation_mana_cost(&ability.cost, "runtime activation cost")?;
            let Some(choice) = choose_activation(simulation, source, ability, kind, &cost)? else {
                continue;
            };
            let Some(plan) = plan_mana_sources(simulation, &cost, 0)? else {
                continue;
            };
            if plan.iter().any(|(mana_source, _)| *mana_source == source) {
                continue;
            }
            if !force_tap && oracle_skips_activation(simulation, source, index)? {
                continue;
            }
            let choice = oracle_activation_target(simulation, source, index, kind, &cost, choice)?;
            activate_goldfish_ability(simulation, source, index, choice)?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// Total power of the goldfish creatures that could be declared as attackers in a combat
/// beginning now if every creature it controls were untapped first (`GameState::untap`
/// semantics: a stunned permanent loses a stun counter instead, and one that never untaps
/// stays tapped). Characteristics are the current ones (Bello's animation lasts the whole turn).
fn power_after_untapping_creatures(simulation: &Simulation) -> Result<u32> {
    let mut total = 0u32;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != GOLDFISH_PLAYER {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if !characteristics.card_types.contains(&CardType::Creature)
            || characteristics.power <= 0
            || (object.summoning_sick && !characteristics.haste)
            || (object.tapped
                && (object.counters.get("stun").is_some_and(|count| *count > 0)
                    || object
                        .untap_restrictions
                        .contains(&crate::game::UntapRestriction::Never)))
        {
            continue;
        }
        total = total.saturating_add(u32::try_from(characteristics.power).unwrap_or(0));
    }
    Ok(total)
}

/// Commune with Dinosaurs' exact shape: a {G} sorcery whose single spell ability is "look at
/// the top five cards of your library; you may reveal a Dinosaur or land card from among them
/// and put it into your hand; put the rest on the bottom of your library in any order."
fn is_commune_with_dinosaurs(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && card.mana_cost == [ManaSymbol::Green]
        && matches!(card.abilities.as_slice(), [ability]
        if crate::ir::is_utility_spell(ability)
            && ability.effects
                == [Effect::LookAtTopCardsPickToHandRestToBottom {
                    count: 5,
                    filter: crate::ir::dinosaur_or_land_filter(),
                }])
}

/// Sorceries the goldfish casts only as a last resort (`cast_last_resort_spell`): Commune with
/// Dinosaurs and Jeska's Will. Neither is in `is_castable_card` (so no tutor, put, or free-cast
/// policy treats them as castable permanents or ramp), but they are never "dead" cards either.
fn is_last_resort_spell(card: &CardDefinition) -> bool {
    is_commune_with_dinosaurs(card) || crate::ir::is_jeskas_will_card(card)
}

/// Goldfish policy for Commune with Dinosaurs and Jeska's Will, tried in a main phase of its
/// own turn once nothing castable (`cast_next_permanent`) and no equip is left, so the mana they
/// spend had no other use this turn. Jeska's Will is tried before Commune. The spell's cost
/// (`GameState::casting_cost`) must be payable (`plan_spell_mana_sources`), and before combat
/// the plan must not tap a creature that could still attack. Resolution:
///
/// - Commune with Dinosaurs (`resolve_commune`): of the top five cards (fewer if the library is
///   smaller), take a land if no playable land is in hand (`hand_has_playable_land`), otherwise
///   the castable Dinosaur card with the highest mana value; failing the preferred kind, the
///   other (ties: nearest the top; Urza's Saga counts as a land and Etali as a castable
///   Dinosaur); nothing if none qualifies. The rest go to the
///   bottom in the order they were looked at ("in any order": the goldfish's choice);
/// - Jeska's Will (`ir::is_jeskas_will_card`): "choose one; if you control a commander as you
///   cast this spell, you may choose both instead — add {R} for each card in target opponent's
///   hand; or exile the top three cards of your library, you may play them this turn". Goldfish
///   opponents hold no cards, so the first mode would add nothing: the goldfish always chooses
///   only the second (legal with or without a commander). The exiled cards (as many as the
///   library holds) are played like Bonehoard Dracosaur's (`playable_cards`), and the
///   permission ends in cleanup.
///
/// Returns whether a spell was cast.
fn cast_last_resort_spell(simulation: &mut Simulation) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || !matches!(
            simulation.state.turn.phase,
            Phase::PrecombatMain | Phase::PostcombatMain
        )
        || simulation.state.turn.step != Step::Main
        || !simulation.ability_stack.is_empty()
        || simulation.outcome != GoldfishOutcome::TurnLimit
    {
        return Ok(false);
    }
    let mut candidates: Vec<CardInstanceId> = playable_cards(simulation)?
        .into_iter()
        .filter(|card| is_last_resort_spell(&simulation.definitions[card]))
        .collect();
    // Jeska's Will first (a stable sort keeps hand order otherwise).
    candidates.sort_by_key(|card| !crate::ir::is_jeskas_will_card(&simulation.definitions[card]));
    for card in candidates {
        let cost = simulation.state.casting_cost(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        let Some(plan) =
            plan_spell_mana_sources(simulation, card, &cost.symbols, cost.additional_generic)?
        else {
            continue;
        };
        let mut attacker_tapped = false;
        for (mana_source, _) in &plan {
            attacker_tapped |= could_still_attack(simulation, *mana_source)?;
        }
        if attacker_tapped {
            continue;
        }
        let mut next = simulation.clone();
        for (mana_source, mana_ability) in plan {
            if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
                bail!("validated spell mana plan became unpayable");
            }
            execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost.symbols))?;
            check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
            resolve_pending_abilities(&mut next)?;
            if next.outcome != GoldfishOutcome::TurnLimit {
                next.state.validate_invariants()?;
                *simulation = next;
                return Ok(true);
            }
        }
        pay_cost(
            &mut next.state,
            &cost.symbols,
            cost.additional_generic,
            false,
        )?;
        record_spell_cast(&mut next, &cost.symbols, cost.additional_generic)?;
        next.state.move_card(card, Zone::Stack)?;
        next.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
        if crate::ir::is_jeskas_will_card(&next.definitions[&card]) {
            exile_top_with_play_permission(&mut next, 3)?;
        } else {
            resolve_commune(&mut next)?;
        }
        let owner = next.state.card(card)?.owner;
        next.state.move_card(card, Zone::Graveyard(owner))?;
        next.state.validate_invariants()?;
        *simulation = next;
        return Ok(true);
    }
    Ok(false)
}

/// Oracle-only forcing option "force-early-last-resort": before the precombat land drop, with
/// the land drop unused and no playable land in hand, cast Jeska's Will / Commune with Dinosaurs
/// (`cast_last_resort_spell`) so either can find this turn's land. The policy never does this:
/// as a rule it measured worse (paired 2 x 9,999 fresh seeds, +0.0030 ± 0.0017 turns per game).
/// A no-op outside oracle mode.
fn oracle_force_early_last_resort(simulation: &mut Simulation) -> Result<bool> {
    const NAME: &str = "force-early-last-resort";
    if !oracle::active()
        || oracle::gate_skipped(NAME)
        || simulation.state.turn.phase != Phase::PrecombatMain
        || simulation.state.player(GOLDFISH_PLAYER)?.land_plays_used
            >= simulation
                .state
                .land_play_limit(GOLDFISH_PLAYER, &simulation.definitions)?
        || hand_has_playable_land(simulation)
    {
        return Ok(false);
    }
    let mut probe = simulation.clone();
    if !oracle::suspended(|| cast_last_resort_spell(&mut probe))? {
        return Ok(false);
    }
    let force = oracle::decide(oracle::DecisionKind::Gate, 2, || {
        vec![format!("decline {NAME}"), NAME.to_owned()]
    }) == 1;
    apply_oracle_resample(&mut simulation.state)?;
    if !force {
        oracle::skip_gate(NAME);
        return Ok(false);
    }
    cast_last_resort_spell(simulation)
}

/// Finale of Devastation (`ir::is_finale_of_devastation_spell` as the single ability of a
/// sorcery): "{X}{G}{G}: search your library and/or graveyard for a creature card with mana
/// value X or less and put it onto the battlefield. If you search your library this way,
/// shuffle. If X is 10 or more, creatures you control get +X/+X and gain haste until end of
/// turn." It is not `is_castable_card` (no tutor, put, or free-cast policy treats it as a
/// castable permanent, and a free cast would make X 0); it is cast only by `cast_finale`.
fn is_finale_of_devastation(card: &CardDefinition) -> bool {
    card.card_types == [CardType::Sorcery]
        && matches!(card.abilities.as_slice(), [ability]
            if crate::ir::is_finale_of_devastation_spell(ability))
}

/// Cards the goldfish may still cast although they are not `is_castable_card`: never "dead"
/// cards for the discard policy and the instrumentation.
fn is_policy_cast_spell(card: &CardDefinition) -> bool {
    is_last_resort_spell(card) || is_finale_of_devastation(card) || is_held_upkeep_draw_card(card)
}

/// Goldfish policy for Coercive Portal (`is_held_upkeep_draw_card`), tried in a main phase of
/// its own turn once nothing else castable is left (`cast_next_permanent`), from the hand or
/// an exile play permission. The cost must be payable (`plan_spell_mana_sources`). The cast is
/// made on a copy of the game and kept only if, on the resulting board:
///
/// - the opponent predictor expects homage at the next upkeep (`opponent::predict_portal_votes`
///   evaluated on the board right after the cast — the board at that upkeep is unknown; a
///   named approximation), and before combat the payment tapped no creature that could still
///   attack; or
/// - before combat, the attack becomes lethal (`attack_would_be_lethal`) when it was not
///   before: with Bello the Portal is a hasty 4/4, and the game ends before its vote.
///
/// Otherwise it stays in hand: a predicted carnage would destroy the goldfish's own
/// non-indestructible permanents (its commander included) and sacrifice the Portal.
/// Returns whether the Portal was cast.
fn cast_coercive_portal(simulation: &mut Simulation) -> Result<bool> {
    cast_coercive_portal_mode(simulation, false)
}

/// `cast_coercive_portal`, or (`force`, the oracle's "force-coercive-portal") cast the first
/// affordable Portal even when the homage/lethal rule declines it.
fn cast_coercive_portal_mode(simulation: &mut Simulation, force: bool) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || !matches!(
            simulation.state.turn.phase,
            Phase::PrecombatMain | Phase::PostcombatMain
        )
        || simulation.state.turn.step != Step::Main
        || !simulation.ability_stack.is_empty()
        || simulation.outcome != GoldfishOutcome::TurnLimit
    {
        return Ok(false);
    }
    let candidates: Vec<CardInstanceId> = playable_cards(simulation)?
        .into_iter()
        .filter(|card| is_held_upkeep_draw_card(&simulation.definitions[card]))
        .collect();
    let lethal_before = attack_would_be_lethal(simulation)?;
    for card in candidates {
        let cost = simulation.state.casting_cost(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        let Some(plan) =
            plan_spell_mana_sources(simulation, card, &cost.symbols, cost.additional_generic)?
        else {
            continue;
        };
        let mut attacker_tapped = false;
        for (mana_source, _) in &plan {
            attacker_tapped |= could_still_attack(simulation, *mana_source)?;
        }
        let mut next = simulation.clone();
        for (mana_source, mana_ability) in plan {
            if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
                bail!("validated spell mana plan became unpayable");
            }
            execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost.symbols))?;
            check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
            resolve_pending_abilities(&mut next)?;
            if next.outcome != GoldfishOutcome::TurnLimit {
                // Paying for it would end the game (life payments): never cast.
                return Ok(false);
            }
        }
        pay_cost(
            &mut next.state,
            &cost.symbols,
            cost.additional_generic,
            spell_may_spend_restricted_mana(&next.definitions[&card]),
        )?;
        record_spell_cast(&mut next, &cost.symbols, cost.additional_generic)?;
        forge_ring::note_cast_origin(&mut next, card)?;
        next.state.move_card(card, Zone::Stack)?;
        next.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
        resolve_colorless_cast_triggers(&mut next, card)?;
        let before = battlefield_objects(&next)?;
        next.state.enter_battlefield(
            card,
            GOLDFISH_PLAYER,
            &next.definitions,
            EntryChoice::FirstLegal,
            false,
        )?;
        next.permanents_cast += 1;
        next.resolving_cast = Some(card);
        queue_entry_triggers(&mut next, &before)?;
        next.resolving_cast = None;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(true);
        }
        let homage = !opponent::carnage_wins(&opponent::predict_portal_votes(&next, card)?);
        let precombat = simulation.state.turn.phase == Phase::PrecombatMain;
        let lethal = precombat && !lethal_before && attack_would_be_lethal(&next)?;
        if force || (homage && !(precombat && attacker_tapped)) || lethal {
            next.metrics.portal_casts += 1;
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(true);
        }
    }
    Ok(false)
}

/// When `cast_finale` tries Finale of Devastation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinaleMode {
    /// Precombat, before anything else is cast: only with X at least the spell's pump
    /// threshold (10), for the +X/+X and haste alpha strike.
    Pump,
    /// Once nothing castable is left (`cast_next_permanent`): as a creature tutor, X exactly
    /// the fetched creature's mana value (or the largest X when that reaches the pump).
    Tutor,
    /// Oracle only ("force-finale-pump"): `Pump` without the projected-lethal requirement.
    PumpForced,
}

/// Goldfish policy for Finale of Devastation (`is_finale_of_devastation`), tried in a main
/// phase of its own turn with an empty stack (sorcery timing), from the hand or an exile play
/// permission. X is announced, then the cost `{X}{G}{G}` (`GameState::casting_cost_with_x`:
/// generic reductions apply to the X part too) must be payable (`plan_spell_mana_sources`).
///
/// - `FinaleMode::Pump` (precombat main, before any permanent is cast this pass): the largest X
///   of at least the pump threshold whose payment taps no creature (a tapped creature can't
///   attack, and every creature would gain haste). The cast is made only if it is projected
///   lethal: after resolution the summed power of the goldfish's untapped creatures (all able
///   to attack: they have haste) is at least the summed life of the living opponents. The
///   alpha strike otherwise spends the whole turn's mana without finishing the game (casting
///   it ungated measured the same: 2k same-seed mean 9.474 against 9.472).
/// - `FinaleMode::Tutor` (after nothing castable is left, either main phase): fetch the best
///   eligible creature (`choose_finale_creature`) the leftover mana reaches, paying X equal to
///   its mana value; before combat the payment must not tap a creature that could still
///   attack. If the largest affordable X reaches the pump threshold, that X is used instead
///   (the pump is free extra damage then). Even a cheap fetch (Birds of Paradise) is taken:
///   holding Finale for a bigger X measured slower (2k same-seed goldfish: requiring mana
///   value >= 3, 5, or 7 gave mean win turn 9.475 / 9.472 / 9.474 against 9.447).
///
/// Resolution (`resolve_finale`) follows XMage's order. Returns whether Finale was cast.
fn cast_finale(simulation: &mut Simulation, mode: FinaleMode) -> Result<bool> {
    let forced = mode == FinaleMode::PumpForced;
    let mode = if forced { FinaleMode::Pump } else { mode };
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || !matches!(
            simulation.state.turn.phase,
            Phase::PrecombatMain | Phase::PostcombatMain
        )
        || simulation.state.turn.step != Step::Main
        || !simulation.ability_stack.is_empty()
        || simulation.outcome != GoldfishOutcome::TurnLimit
        || (mode == FinaleMode::Pump && simulation.state.turn.phase != Phase::PrecombatMain)
    {
        return Ok(false);
    }
    let Some(card) = playable_cards(simulation)?
        .into_iter()
        .find(|card| is_finale_of_devastation(&simulation.definitions[card]))
    else {
        return Ok(false);
    };
    let threshold = finale_pump_threshold(&simulation.definitions[&card])?;
    let precombat = simulation.state.turn.phase == Phase::PrecombatMain;
    // Before combat the pump must tap no creature; after combat (tutor mode) anything goes.
    let pump_spare = if precombat {
        FinaleSpare::Creatures
    } else {
        FinaleSpare::Nothing
    };
    let tutor_spare = if precombat {
        FinaleSpare::WouldBeAttackers
    } else {
        FinaleSpare::Nothing
    };
    let payable =
        |simulation: &Simulation, x: u8| finale_payment_ok(simulation, card, x, pump_spare);
    let largest = largest_payable_x(simulation, &payable)?;
    let x = match mode {
        FinaleMode::Pump | FinaleMode::PumpForced => match largest {
            Some(x) if u16::from(x) >= threshold => x,
            _ => return Ok(false),
        },
        FinaleMode::Tutor => {
            let pump = largest.filter(|x| u16::from(*x) >= threshold);
            match pump {
                Some(x) => x,
                None => {
                    // The best creature fetchable with an affordable X, X = its mana value.
                    let mut chosen = None;
                    // Oracle only: every distinct creature an affordable X reaches.
                    let mut reached: Vec<CardInstanceId> = Vec::new();
                    let mut x = 0u8;
                    loop {
                        if !finale_payment_ok(simulation, card, x, tutor_spare)? {
                            break;
                        }
                        if let Some(pick) = choose_finale_creature(simulation, x, precombat)? {
                            chosen = Some((x, pick));
                            if oracle::active() {
                                reached.push(pick.0);
                            }
                        }
                        x = match x.checked_add(1) {
                            Some(next) if u16::from(next) < threshold => next,
                            _ => break,
                        };
                    }
                    let Some((_, (pick, _))) = chosen else {
                        return Ok(false);
                    };
                    // Oracle (`DecisionKind::FinaleX`): a smaller X, the mana value of a cheaper
                    // creature it reaches (largest first, at most 4 alternatives), saving mana.
                    reached.reverse();
                    let pick = choose_by_name(
                        oracle::DecisionKind::FinaleX,
                        pick,
                        &reached,
                        |card| {
                            let definition = &simulation.definitions[card];
                            format!(
                                "X={} {}",
                                mana_value(&definition.mana_cost).unwrap_or_default(),
                                definition.name
                            )
                        },
                        Some(4),
                    )
                    .unwrap_or(pick);
                    apply_oracle_resample(&mut simulation.state)?;
                    let value = mana_value(&simulation.definitions[&pick].mana_cost)?;
                    u8::try_from(value).context("Finale X exceeds u8")?
                }
            }
        }
    };
    let mut next = simulation.clone();
    let cost = next.state.casting_cost_with_x(
        card,
        GOLDFISH_PLAYER,
        &next.definitions,
        &crate::game::CostReductionChoice::Maximum,
        Some(x),
    )?;
    let Some(plan) = plan_spell_mana_sources(&next, card, &cost.symbols, cost.additional_generic)?
    else {
        bail!("validated Finale of Devastation payment became unpayable");
    };
    for (mana_source, mana_ability) in plan {
        if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
            bail!("validated spell mana plan became unpayable");
        }
        execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost.symbols))?;
        check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(true);
        }
    }
    pay_cost(
        &mut next.state,
        &cost.symbols,
        cost.additional_generic,
        false,
    )?;
    record_spell_cast(&mut next, &cost.symbols, cost.additional_generic)?;
    next.state.move_card(card, Zone::Stack)?;
    next.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
    resolve_colorless_cast_triggers(&mut next, card)?;
    resolve_finale(&mut next, card, x, precombat)?;
    if mode == FinaleMode::Pump && !forced && next.outcome == GoldfishOutcome::TurnLimit {
        let mut projected = 0i64;
        for permanent in next.state.cards_in(Zone::Battlefield) {
            let object = next.state.object(*permanent)?;
            let characteristics = dynamic_characteristics(&next, *permanent)?;
            if object.controller == GOLDFISH_PLAYER
                && !object.tapped
                && characteristics.card_types.contains(&CardType::Creature)
                && (!object.summoning_sick || characteristics.haste)
            {
                projected += i64::from(characteristics.power.max(0));
            }
        }
        let mut life = 0i64;
        for opponent in &next.living_opponents {
            life += i64::from(next.state.player(*opponent)?.life.max(0));
        }
        if projected < life {
            return Ok(false);
        }
    }
    *simulation = next;
    Ok(true)
}

/// Finale of Devastation's pump threshold (its `IfXAtLeast`; 10 as printed).
fn finale_pump_threshold(card: &CardDefinition) -> Result<u16> {
    match card.abilities[0].effects.as_slice() {
        [_, Effect::IfXAtLeast { threshold, .. }] => Ok(*threshold),
        _ => bail!("Finale of Devastation has no X threshold"),
    }
}

/// Which permanents a Finale of Devastation payment must not tap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinaleSpare {
    /// Anything may be tapped (after combat).
    Nothing,
    /// No creature that could still attack this turn (`could_still_attack`).
    WouldBeAttackers,
    /// No creature at all (the pump would give each one haste and +X/+X).
    Creatures,
}

/// Whether Finale with this X is payable now with a payment that taps nothing in `spare`.
fn finale_payment_ok(
    simulation: &Simulation,
    card: CardInstanceId,
    x: u8,
    spare: FinaleSpare,
) -> Result<bool> {
    let cost = simulation.state.casting_cost_with_x(
        card,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        &crate::game::CostReductionChoice::Maximum,
        Some(x),
    )?;
    let Some(plan) =
        plan_spell_mana_sources(simulation, card, &cost.symbols, cost.additional_generic)?
    else {
        return Ok(false);
    };
    for (mana_source, _) in &plan {
        let tapped_creature = match spare {
            FinaleSpare::Nothing => false,
            FinaleSpare::WouldBeAttackers => could_still_attack(simulation, *mana_source)?,
            FinaleSpare::Creatures => dynamic_characteristics(simulation, *mana_source)?
                .card_types
                .contains(&CardType::Creature),
        };
        if tapped_creature {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The largest X (0..=255) for which `payable` holds, by binary search (paying more never gets
/// easier, and the planner taps creatures last). `None` if not even X = 0 is payable.
fn largest_payable_x(
    simulation: &Simulation,
    payable: &dyn Fn(&Simulation, u8) -> Result<bool>,
) -> Result<Option<u8>> {
    if !payable(simulation, 0)? {
        return Ok(None);
    }
    let (mut low, mut high) = (0u8, u8::MAX);
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        if payable(simulation, middle)? {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    Ok(Some(low))
}

/// The creature card Finale of Devastation fetches with this X, and whether it is in the
/// library (`false`: the graveyard). Eligible: a creature card the goldfish owns in its library
/// or graveyard with mana value at most X that it would cast (`is_castable_card`: never held
/// cards). Best first: before combat a
/// creature with haste (it attacks this turn), then the highest power, then the highest mana
/// value; ties: the library first, then zone order. `None` if nothing is eligible.
fn choose_finale_creature(
    simulation: &Simulation,
    x: u8,
    precombat: bool,
) -> Result<Option<(CardInstanceId, bool)>> {
    // (haste before combat, power, mana value) -> (card, in the library).
    type Ranked = ((bool, i32, u32), (CardInstanceId, bool));
    let mut best: Option<Ranked> = None;
    for (zone, in_library) in [
        (Zone::Library(GOLDFISH_PLAYER), true),
        (Zone::Graveyard(GOLDFISH_PLAYER), false),
    ] {
        for card in simulation.state.cards_in(zone) {
            let definition = &simulation.definitions[card];
            if !definition.card_types.contains(&CardType::Creature)
                || !is_castable_card(definition)
                || simulation.state.card(*card)?.owner != GOLDFISH_PLAYER
            {
                continue;
            }
            let value = mana_value(&definition.mana_cost)?;
            if value > u32::from(x) {
                continue;
            }
            let haste = definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Static
                    && ability.effects
                        == [Effect::StaticSourceKeyword {
                            keyword: Keyword::Haste,
                        }]
            });
            let key = (precombat && haste, definition.power, value);
            if best.is_none_or(|(best_key, _)| key > best_key) {
                best = Some((key, (*card, in_library)));
            }
        }
    }
    Ok(best.map(|(_, pick)| pick))
}

/// Every creature card Finale of Devastation may fetch with this X (`choose_finale_creature`'s
/// eligibility), library first: the oracle's alternatives.
fn finale_candidates(simulation: &Simulation, x: u8) -> Result<Vec<(CardInstanceId, bool)>> {
    let mut candidates = Vec::new();
    for (zone, in_library) in [
        (Zone::Library(GOLDFISH_PLAYER), true),
        (Zone::Graveyard(GOLDFISH_PLAYER), false),
    ] {
        for card in simulation.state.cards_in(zone) {
            let definition = &simulation.definitions[card];
            if definition.card_types.contains(&CardType::Creature)
                && is_castable_card(definition)
                && simulation.state.card(*card)?.owner == GOLDFISH_PLAYER
                && mana_value(&definition.mana_cost)? <= u32::from(x)
            {
                candidates.push((*card, in_library));
            }
        }
    }
    Ok(candidates)
}

/// Resolve Finale of Devastation (on the stack, X announced) for the goldfish player, in
/// XMage's order (the engine's `resolve_library_or_graveyard_search` and `apply_x_effects`):
///
/// 1. The search: the chosen creature (`choose_finale_creature`, mana value at most X) is put
///    onto the battlefield under the goldfish's control (not cast: no "if you cast it"
///    trigger). The library is searched (and then shuffled) only when the chosen card is in
///    the library; a graveyard card or no eligible card searches only the graveyard (finding
///    nothing is always legal). Its entry triggers are queued now, with its power as it
///    entered (`queue_entry_triggers`), and resolve after Finale finishes resolving.
/// 2. If X is at least the threshold, each creature the goldfish controls now (the fetched one
///    included; the set is fixed here, CR 611.2c) gets +X/+X
///    (`GameState::boost_until_end_of_turn`) and gains haste
///    (`GameState::grant_keyword_until_end_of_turn`) until end of turn.
/// 3. Finale goes to its owner's graveyard; the queued triggers resolve.
///
/// Every effect other than the exact Finale shape fails closed.
fn resolve_finale(
    simulation: &mut Simulation,
    card: CardInstanceId,
    x: u8,
    precombat: bool,
) -> Result<()> {
    let definition = simulation.definitions[&card].clone();
    if !is_finale_of_devastation(&definition) {
        bail!("resolve_finale reached a card that is not Finale of Devastation");
    }
    let before = battlefield_objects(simulation)?;
    for effect in &definition.abilities[0].effects {
        match effect {
            Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX { card_types }
                if card_types == &[CardType::Creature] =>
            {
                let pick = choose_finale_creature(simulation, x, precombat)?;
                let pick = if oracle::active()
                    && let Some(policy) = pick
                {
                    let candidates = finale_candidates(simulation, x)?;
                    let cards: Vec<CardInstanceId> =
                        candidates.iter().map(|(card, _)| *card).collect();
                    let chosen = oracle_tutor_pick(
                        &mut simulation.state,
                        &simulation.definitions,
                        Some(policy.0),
                        &cards,
                    )?;
                    candidates
                        .into_iter()
                        .find(|(card, _)| Some(*card) == chosen)
                        .or(Some(policy))
                } else {
                    pick
                };
                if let Some((found, _)) = pick {
                    simulation.state.enter_battlefield(
                        found,
                        GOLDFISH_PLAYER,
                        &simulation.definitions,
                        EntryChoice::FirstLegal,
                        false,
                    )?;
                    queue_entry_triggers(simulation, &before)?;
                }
                if pick.is_some_and(|(_, in_library)| in_library) {
                    simulation.state.shuffle_library(GOLDFISH_PLAYER)?;
                }
            }
            Effect::IfXAtLeast { threshold, effects } => {
                if u16::from(x) < *threshold {
                    continue;
                }
                for inner in effects {
                    let creatures: Vec<CardInstanceId> = simulation
                        .state
                        .cards_in(Zone::Battlefield)
                        .iter()
                        .copied()
                        .filter(|permanent| {
                            simulation
                                .state
                                .object(*permanent)
                                .is_ok_and(|object| object.controller == GOLDFISH_PLAYER)
                        })
                        .collect();
                    let mut controlled = Vec::new();
                    for permanent in creatures {
                        if dynamic_characteristics(simulation, permanent)?
                            .card_types
                            .contains(&CardType::Creature)
                        {
                            controlled.push(permanent);
                        }
                    }
                    match inner {
                        Effect::BoostControlledCreaturesByXUntilEndOfTurn => {
                            let amount = i32::from(x);
                            for permanent in controlled {
                                simulation
                                    .state
                                    .boost_until_end_of_turn(permanent, amount, amount)?;
                            }
                        }
                        Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                            keyword: Keyword::Haste,
                        } => {
                            for permanent in controlled {
                                simulation
                                    .state
                                    .grant_keyword_until_end_of_turn(permanent, Keyword::Haste)?;
                            }
                        }
                        other => bail!("unsupported Finale of Devastation X effect {other:?}"),
                    }
                }
            }
            other => bail!("unsupported Finale of Devastation effect {other:?}"),
        }
    }
    let owner = simulation.state.card(card)?.owner;
    simulation.state.move_card(card, Zone::Graveyard(owner))?;
    simulation.state.validate_invariants()?;
    resolve_pending_abilities(simulation)
}

/// Whether the card has the Dinosaur creature type. Extracted cards spell it `DINOSAUR` (XMage
/// `SubType.DINOSAUR`) while Commune's filter (`ir::dinosaur_or_land_filter`) spells it
/// `Dinosaur`, so the comparison ignores case.
fn is_dinosaur_card(definition: &CardDefinition) -> bool {
    definition.subtypes.iter().any(
        |subtype| matches!(subtype, Subtype::Named(name) if name.eq_ignore_ascii_case("dinosaur")),
    )
}

/// Resolve Commune with Dinosaurs for the goldfish player (see `cast_last_resort_spell`).
fn resolve_commune(simulation: &mut Simulation) -> Result<()> {
    let looked: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .iter()
        .rev()
        .take(5)
        .copied()
        .collect();
    let mut land = None;
    let mut dinosaur: Option<(u32, CardInstanceId)> = None;
    for card in &looked {
        let definition = &simulation.definitions[card];
        if definition.card_types.contains(&CardType::Land) {
            if land.is_none() && is_playable_land(definition) {
                land = Some(*card);
            }
        } else if is_dinosaur_card(definition) && is_castable_card(definition) {
            let value = mana_value(&definition.mana_cost)?;
            if dinosaur.is_none_or(|(best, _)| value > best) {
                dinosaur = Some((value, *card));
            }
        }
    }
    let dinosaur = dinosaur.map(|(_, card)| card);
    let pick = if hand_has_playable_land(simulation) {
        dinosaur.or(land)
    } else {
        land.or(dinosaur)
    };
    // Oracle (`DecisionKind::Tutor`): any other land or castable Dinosaur among the five.
    let pick = pick.map(|policy| {
        let candidates: Vec<CardInstanceId> = looked
            .iter()
            .copied()
            .filter(|card| {
                let definition = &simulation.definitions[card];
                is_playable_land(definition)
                    || (is_dinosaur_card(definition) && is_castable_card(definition))
            })
            .collect();
        choose_by_name(
            oracle::DecisionKind::Tutor,
            policy,
            &candidates,
            |card| simulation.definitions[card].name.clone(),
            None,
        )
        .unwrap_or(policy)
    });
    if let Some(card) = pick {
        simulation
            .state
            .move_card(card, Zone::Hand(GOLDFISH_PLAYER))?;
    }
    for card in looked {
        if Some(card) != pick {
            simulation
                .state
                .move_within_library_to_bottom(GOLDFISH_PLAYER, card)?;
        }
    }
    // After the looked-at cards are placed, so only the unseen library is resampled.
    apply_oracle_resample(&mut simulation.state)?;
    Ok(())
}

/// Exile the top `count` cards of the goldfish player's library (as many as it holds) and let
/// the goldfish play them this turn (`GameState::grant_play_from_exile`; the permission ends in
/// cleanup and the cards stay exiled). Returns the exiled cards, top first.
fn exile_top_with_play_permission(
    simulation: &mut Simulation,
    count: u8,
) -> Result<Vec<CardInstanceId>> {
    let exiled: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .iter()
        .rev()
        .take(usize::from(count))
        .copied()
        .collect();
    for card in &exiled {
        simulation.state.move_card(*card, Zone::Exile)?;
        simulation
            .state
            .grant_play_from_exile(*card, GOLDFISH_PLAYER)?;
    }
    Ok(exiled)
}

/// Goldfish policy for Conqueror's Flail's "equip {2}" (`ir::is_conquerors_flail_equip`),
/// tried in a main phase of the goldfish player's turn with an empty stack (sorcery timing)
/// once nothing more can be cast:
///
/// - only a Flail the goldfish controls, with its abilities, that is not already attached to
///   one of its creatures is equipped (moving it gains nothing: no goldfish creature ever
///   blocks or is blocked, so every attacker's power counts the same);
/// - the target is a creature the goldfish controls that stays a creature on every turn — a
///   printed creature (tokens included) or a permanent animated as it entered (Displaced
///   Dinosaurs) — never one animated only during its own turn (Bello's 4/4s), which would
///   become unattached as soon as that turn ends; before combat it must be able to attack
///   this turn (untapped, not summoning sick unless it has haste); ties: the lowest card id;
/// - the `{2}` must be payable (`plan_mana_sources`); before combat the plan must not tap a
///   creature that could still attack (the boost would cost more damage than it adds).
///
/// Returns whether the Flail was equipped. Paying the mana resolves its triggers first, as for
/// every goldfish activation.
fn activate_equip(simulation: &mut Simulation) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || !matches!(
            simulation.state.turn.phase,
            Phase::PrecombatMain | Phase::PostcombatMain
        )
        || simulation.state.turn.step != Step::Main
        || !simulation.ability_stack.is_empty()
        || simulation.outcome != GoldfishOutcome::TurnLimit
    {
        return Ok(false);
    }
    let precombat = simulation.state.turn.phase == Phase::PrecombatMain;
    for source in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let object = simulation.state.object(source)?;
        let definition = &simulation.definitions[&source];
        if object.controller != GOLDFISH_PLAYER
            || object.abilities_removed
            || !crate::ir::is_conquerors_flail_card(definition)
        {
            continue;
        }
        let attached = object
            .attached_to
            .and_then(|attached| simulation.state.card_for_object(attached))
            .filter(|card| simulation.state.zone_of(*card) == Ok(Zone::Battlefield));
        if let Some(card) = attached
            && simulation.state.object(card)?.controller == GOLDFISH_PLAYER
            && dynamic_characteristics(simulation, card)?
                .card_types
                .contains(&CardType::Creature)
        {
            continue;
        }
        let Some(target) = equip_target(simulation, precombat)? else {
            return Ok(false);
        };
        let Cost::Mana(cost) = definition.abilities[2].cost.clone() else {
            bail!("Conqueror's Flail's equip cost is not a mana cost");
        };
        let Some(plan) = plan_mana_sources(simulation, &cost, 0)? else {
            return Ok(false);
        };
        if precombat {
            for (mana_source, _) in &plan {
                if could_still_attack(simulation, *mana_source)? {
                    return Ok(false);
                }
            }
        }
        // Oracle (`DecisionKind::Target`): another eligible creature (at most 4 alternatives).
        let target = if oracle::active() {
            let targets = equip_targets(simulation, precombat, false)?;
            let chosen = choose_by_name(
                oracle::DecisionKind::Target,
                target,
                &targets,
                |card| format!("equip {}", simulation.definitions[card].name),
                Some(4),
            )
            .unwrap_or(target);
            apply_oracle_resample(&mut simulation.state)?;
            chosen
        } else {
            target
        };
        let target_object = simulation.state.card(target)?.object_id;
        let mut next = simulation.clone();
        for (mana_source, mana_ability) in plan {
            if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
                bail!("validated equip mana plan became unpayable");
            }
            execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost))?;
            check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
            resolve_pending_abilities(&mut next)?;
            if next.outcome != GoldfishOutcome::TurnLimit {
                next.state.validate_invariants()?;
                *simulation = next;
                return Ok(true);
            }
        }
        pay_cost(&mut next.state, &cost, 0, false)?;
        // CR 608.2b: a target that changed zones or stopped being a creature the goldfish
        // controls is illegal and the ability does nothing; the Flail itself must still be
        // on the battlefield to be attached.
        let legal = next.state.zone_of(target)? == Zone::Battlefield
            && next.state.card(target)?.object_id == target_object
            && next.state.object(target)?.controller == GOLDFISH_PLAYER
            && dynamic_characteristics(&next, target)?
                .card_types
                .contains(&CardType::Creature)
            && next.state.zone_of(source)? == Zone::Battlefield;
        if legal {
            next.state.attach(source, target)?;
        }
        next.state.validate_invariants()?;
        #[cfg(test)]
        {
            next.policy_activations += 1;
        }
        *simulation = next;
        return Ok(true);
    }
    Ok(false)
}

/// The creature `activate_equip` attaches Conqueror's Flail to (see there).
fn equip_target(simulation: &Simulation, precombat: bool) -> Result<Option<CardInstanceId>> {
    Ok(equip_targets(simulation, precombat, true)?.first().copied())
}

/// Every creature `equip_target` accepts, in its order (`first`: stop at the first).
fn equip_targets(
    simulation: &Simulation,
    precombat: bool,
    first: bool,
) -> Result<Vec<CardInstanceId>> {
    let mut targets = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != GOLDFISH_PLAYER {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        let lasting = simulation.definitions[card]
            .card_types
            .contains(&CardType::Creature)
            || !object.entry_animations.is_empty();
        if !characteristics.card_types.contains(&CardType::Creature) || !lasting {
            continue;
        }
        if precombat && !could_still_attack(simulation, *card)? {
            continue;
        }
        targets.push(*card);
        if first {
            break;
        }
    }
    Ok(targets)
}

/// State-based action for Equipment (CR 704.5n): a Conqueror's Flail attached to a permanent
/// that left the battlefield or is no longer a creature becomes unattached (it stays on the
/// battlefield). Checked with the Aura check after every resolution; the equip policy only
/// attaches to permanents that stay creatures (`equip_target`), so no animation can end
/// between checks.
fn unattach_illegal_equipment(simulation: &mut Simulation) -> Result<()> {
    for equipment in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        if !crate::ir::is_conquerors_flail_card(&simulation.definitions[&equipment]) {
            continue;
        }
        let Some(attached) = simulation.state.object(equipment)?.attached_to else {
            continue;
        };
        let legal = match simulation
            .state
            .card_for_object(attached)
            .filter(|card| simulation.state.zone_of(*card) == Ok(Zone::Battlefield))
        {
            Some(card) => dynamic_characteristics(simulation, card)?
                .card_types
                .contains(&CardType::Creature),
            None => false,
        };
        if !legal {
            simulation.state.object_mut(equipment)?.attached_to = None;
        }
    }
    Ok(())
}

/// Aggravated Assault policy (`is_aggravated_assault_card`): "{3}{R}{R}: Untap all creatures
/// you control. After this main phase, there is an additional combat phase followed by an
/// additional main phase. Activate only as a sorcery." The goldfish activates it at most once
/// per main phase (a second activation in the same phase untaps nothing new), only in a
/// postcombat main phase (regular or additional) of its own turn with an empty stack and a
/// living opponent, and only when the creatures that could attack after the untap have
/// positive total power, so the additional combat deals damage (goldfish opponents never
/// block). It is activated before that phase's casting, so permanents cast afterwards with
/// haste attack in the additional combat too. Mana is paid like any activation
/// (`plan_mana_sources`); creatures tapped for that mana are untapped by the resolution.
/// The activation resolves immediately (no opponent ever responds): every permanent the
/// goldfish controls that is a creature then is untapped (`GameState::untap`, stun counters
/// included), then one additional combat-and-main pair is recorded on the turn
/// (`TurnState::add_combat_and_main`), which `play_turns` plays after this main phase ends.
/// Returns whether it was activated.
fn activate_aggravated_assault(simulation: &mut Simulation) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || simulation.state.turn.phase != Phase::PostcombatMain
        || simulation.state.turn.step != Step::Main
        || !simulation.ability_stack.is_empty()
        || simulation.living_opponents.is_empty()
        || simulation.outcome != GoldfishOutcome::TurnLimit
    {
        return Ok(false);
    }
    let source = simulation
        .state
        .cards_in(Zone::Battlefield)
        .iter()
        .copied()
        .find(|card| {
            let object = simulation
                .state
                .object(*card)
                .expect("battlefield card exists");
            object.controller == GOLDFISH_PLAYER
                && !object.abilities_removed
                && is_aggravated_assault_card(&simulation.definitions[card])
        });
    let Some(source) = source else {
        return Ok(false);
    };
    if power_after_untapping_creatures(simulation)? == 0 {
        return Ok(false);
    }
    let Cost::Mana(cost) = simulation.definitions[&source].abilities[0].cost.clone() else {
        bail!("Aggravated Assault's activation cost is not a mana cost");
    };
    let mut next = simulation.clone();
    let Some(plan) = plan_mana_sources(&next, &cost, 0)? else {
        return Ok(false);
    };
    for (mana_source, mana_ability) in plan {
        if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
            bail!("validated activation mana plan became unpayable");
        }
        execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost))?;
        check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(true);
        }
    }
    pay_cost(&mut next.state, &cost, 0, false)?;
    // Rings of Brighthearth: each paid copy resolves first, then the original
    // (`brighthearth_rings`).
    let mut resolutions = 1;
    for _ in 0..brighthearth_rings(&next)? {
        if next.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        if oracle::active() {
            // Oracle (`DecisionKind::Force`): decline a copy the policy pays.
            let mut trial = next.clone();
            if pay_generic_mana(&mut trial, &RINGS_COPY_COST)? {
                let pay = oracle_yes_no(oracle::DecisionKind::Force, true, || {
                    "rings-copy aggravated-assault".to_owned()
                });
                if pay {
                    next = trial;
                    resolutions += 1;
                }
                apply_oracle_resample(&mut next.state)?;
            } else {
                next = trial;
            }
            continue;
        }
        if pay_generic_mana(&mut next, &RINGS_COPY_COST)? {
            resolutions += 1;
            #[cfg(test)]
            {
                next.rings_copies += 1;
            }
        }
    }
    if next.outcome != GoldfishOutcome::TurnLimit {
        next.state.validate_invariants()?;
        *simulation = next;
        return Ok(true);
    }
    for _ in 0..resolutions {
        for card in next.state.cards_in(Zone::Battlefield).to_vec() {
            if next.state.object(card)?.controller == GOLDFISH_PLAYER
                && dynamic_characteristics(&next, card)?
                    .card_types
                    .contains(&CardType::Creature)
            {
                next.state.untap(card)?;
            }
        }
        next.state.turn.add_combat_and_main()?;
    }
    next.state.validate_invariants()?;
    *simulation = next;
    Ok(true)
}

/// Pay an activated ability's costs (mana first, then `{T}` and its triggers) and resolve it
/// against the choice captured before payment. Errors leave the simulation unchanged.
fn activate_goldfish_ability(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability_index: usize,
    choice: ActivationChoice,
) -> Result<()> {
    let ability = simulation.definitions[&source].abilities[ability_index].clone();
    let cost = activation_mana_cost(&ability.cost, "activation cost")?;
    let counters = activation_counter_cost(&ability.cost, "activation cost")?;
    if !tap_symbol_available(simulation, source, GOLDFISH_PLAYER)? {
        bail!("activated ability source cannot pay {{T}}");
    }
    if !source_has_cost_counters(simulation, source, &ability.cost)? {
        bail!("activated ability source lacks the counters its cost removes");
    }
    let mut next = simulation.clone();
    let plan = plan_mana_sources_excluding(&next, &cost, 0, Some(source), false)?
        .context("activation mana became unpayable")?;
    for (mana_source, mana_ability) in plan {
        if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
            bail!("validated activation mana plan became unpayable");
        }
        execute_mana_ability(&mut next, mana_source, &mana_ability, Some(&cost))?;
        check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.state.validate_invariants()?;
            *simulation = next;
            return Ok(());
        }
    }
    pay_cost(&mut next.state, &cost, 0, false)?;
    if counters > 0 {
        let name = crate::ir::CounterType::Wish.game_counter_name();
        let object = next.state.object_mut(source)?;
        let remaining = object
            .counters
            .get(name)
            .copied()
            .unwrap_or_default()
            .checked_sub(u32::from(counters))
            .context("activation counters became unpayable")?;
        if remaining == 0 {
            object.counters.remove(name);
        } else {
            object.counters.insert(name.to_owned(), remaining);
        }
    }
    if !tap_permanent(&mut next, source)? {
        bail!("activated ability source was already tapped");
    }
    // Triggers from paying the cost go on the stack above the ability and resolve first.
    resolve_pending_abilities(&mut next)?;
    if next.outcome == GoldfishOutcome::TurnLimit {
        match (&ability.effects[0], choice) {
            (Effect::UntapTarget, ActivationChoice::Untap { target, object }) => {
                // CR 608.2b: a target that changed zones or stopped matching is illegal.
                let legal = next.state.zone_of(target)? == Zone::Battlefield
                    && next.state.card(target)?.object_id == object
                    && goldfish_object_matches(&next, target, &ability.targets[0].filter)?;
                if legal {
                    next.state.untap(target)?;
                }
            }
            (effect @ Effect::PutFromHandOntoBattlefield { .. }, ActivationChoice::Put(card)) => {
                let before = battlefield_objects(&next)?;
                next.state.put_from_hand_onto_battlefield(
                    GOLDFISH_PLAYER,
                    effect,
                    &next.definitions,
                    LibrarySearchChoice::Select(vec![card]),
                    EntryChoice::FirstLegal,
                )?;
                check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
                queue_entry_triggers(&mut next, &before)?;
                resolve_pending_abilities(&mut next)?;
            }
            (Effect::DestroyAll { filter, .. }, ActivationChoice::DestroyAll) => {
                let victims = destroy_all_victims(&next, GOLDFISH_PLAYER, filter)?;
                if victims
                    .iter()
                    .any(|card| has_dies_trigger(&next.definitions[card]))
                {
                    bail!("destroy-all would fire a dies trigger the goldfish cannot run");
                }
                next.state.destroy_permanents(&victims)?;
                // A commander put into a graveyard may return to the command zone
                // (CR 903.9a); the goldfish player always returns it.
                if next.state.zone_of(next.commander)? == Zone::Graveyard(GOLDFISH_PLAYER) {
                    next.state
                        .move_card(next.commander, Zone::Command(GOLDFISH_PLAYER))?;
                }
            }
            (
                effect @ Effect::SearchLibraryPutInHand { filter, .. },
                ActivationChoice::SearchToHand,
            ) => {
                // Choose on resolution. If no castable card remains (a payment trigger drew
                // it), take the lowest-id matching card so an unqualified search of a
                // nonempty library still finds a card, as the rules require.
                let selected = match tutor_target(&next, filter)? {
                    Some(card) => Some(card),
                    None => next
                        .state
                        .cards_in(Zone::Library(GOLDFISH_PLAYER))
                        .iter()
                        .copied()
                        .filter(|card| filter.matches(&next.definitions[card]))
                        .min(),
                };
                let candidates: Vec<CardInstanceId> = next
                    .state
                    .cards_in(Zone::Library(GOLDFISH_PLAYER))
                    .iter()
                    .copied()
                    .filter(|card| filter.matches(&next.definitions[card]))
                    .collect();
                let selected: Vec<CardInstanceId> =
                    oracle_tutor_pick(&mut next.state, &next.definitions, selected, &candidates)?
                        .into_iter()
                        .collect();
                next.state.search_library_put_in_hand(
                    GOLDFISH_PLAYER,
                    effect,
                    &next.definitions,
                    LibrarySearchChoice::Select(selected),
                )?;
            }
            (effect, choice) => {
                bail!("activation choice {choice:?} does not fit effect {effect:?}")
            }
        }
    }
    next.state.validate_invariants()?;
    #[cfg(test)]
    {
        next.policy_activations += 1;
    }
    *simulation = next;
    Ok(())
}

/// Oracle resampling (`oracle::take_resample`): once the resampled decision is made, salt every
/// later library shuffle and reshuffle the library now, so what follows is drawn from a fresh
/// sample of the library the player cannot see.
fn apply_oracle_resample(state: &mut GameState) -> Result<()> {
    apply_oracle_resample_for(GOLDFISH_PLAYER, state)
}

/// `apply_oracle_resample` reshuffling `player`'s library (seat-generic mulligan).
fn apply_oracle_resample_for(player: PlayerId, state: &mut GameState) -> Result<()> {
    if let Some(salt) = oracle::take_resample() {
        state.rng.set_salt(salt);
        state.shuffle_library(player)?;
    }
    Ok(())
}

/// Alternatives (distinct card names) a library search offers the oracle besides its pick.
const ORACLE_SEARCH_ALTERNATIVES: usize = 8;

/// Oracle decision among cards (`oracle::decide`): the policy's `default` first, then one card
/// per other distinct name in `cards` order (at most `limit` alternatives). Returns `None`
/// outside oracle mode, so the policy path stays unchanged.
fn choose_by_name(
    kind: oracle::DecisionKind,
    default: CardInstanceId,
    cards: &[CardInstanceId],
    name: impl Fn(&CardInstanceId) -> String,
    limit: Option<usize>,
) -> Option<CardInstanceId> {
    if !oracle::active() {
        return None;
    }
    let mut options = vec![(default, name(&default))];
    for card in cards {
        let card_name = name(card);
        if options.iter().all(|(_, seen)| *seen != card_name) {
            if limit.is_some_and(|limit| options.len() > limit) {
                break;
            }
            options.push((*card, card_name));
        }
    }
    let index = oracle::decide(kind, options.len(), || {
        options.iter().map(|(_, label)| label.clone()).collect()
    });
    Some(options[index].0)
}

/// Oracle yes/no decision where the policy's answer is `policy` (option 0) and option 1 is the
/// opposite. Returns the answer taken; outside oracle mode, `policy`. The caller applies the
/// pending resample (`apply_oracle_resample`) once the game state it can see is settled.
fn oracle_yes_no(kind: oracle::DecisionKind, policy: bool, what: impl FnOnce() -> String) -> bool {
    if !oracle::active() {
        return policy;
    }
    let flip = oracle::decide(kind, 2, || {
        let what = what();
        let skip = format!("skip {what}");
        if policy {
            vec![what, skip]
        } else {
            vec![skip, what]
        }
    }) == 1;
    policy ^ flip
}

/// Oracle-only forcing option (`DecisionKind::Force`, label `name`) for a main-phase action
/// the policy rule declines: `action` is the action with the policy's condition dropped. When
/// a suspended probe on a clone shows it would happen, the oracle may force it; once declined
/// it is not offered again this main phase. Never runs outside oracle mode, and is placed
/// outside `gated` (whose probe would hide it: the probe takes the policy's decline).
fn oracle_force(
    simulation: &mut Simulation,
    name: &'static str,
    action: impl Fn(&mut Simulation) -> Result<bool>,
) -> Result<bool> {
    if !oracle::active() || oracle::gate_skipped(name) {
        return Ok(false);
    }
    let mut probe = simulation.clone();
    if !oracle::suspended(|| action(&mut probe))? {
        return Ok(false);
    }
    let force = oracle::decide(oracle::DecisionKind::Force, 2, || {
        vec![format!("decline {name}"), name.to_owned()]
    }) == 1;
    apply_oracle_resample(&mut simulation.state)?;
    if !force {
        oracle::skip_gate(name);
        return Ok(false);
    }
    action(simulation)
}

/// Payment alternatives the oracle is offered per cast (`DecisionKind::Payment`): the plan that
/// keeps one of the planner's sources untapped, for at most this many distinct source names.
const PAYMENT_ALTERNATIVES: usize = 4;

/// Policy tutor preference (Critic B round 2): whenever a tutor's candidates include Forsaken
/// Monument, take it, else The Immortal Sun, instead of the site's own ranking (both lead the
/// engine-first cast tier). Paired fresh seeds 20001..40000: Monument −0.0326 ± 0.0025, then
/// Sun −0.0404 ± 0.0026 turns per game; adding Mole Module (−0.0406) or Mystic Forge
/// (Monument + Forge −0.0342) adds nothing. Gamble's lethal-burn pick is exempt
/// (`oracle_tutor_pick_exact`). `CIC_TUTOR_PREF=old` disables it; any other value is a
/// comma-separated preference list (experiments).
fn preferred_tutor_pick(
    definitions: &IdMap<CardInstanceId, CardDefinition>,
    pick: Option<CardInstanceId>,
    candidates: &[CardInstanceId],
) -> Option<CardInstanceId> {
    static PREFERENCE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let preference = PREFERENCE.get_or_init(|| match std::env::var("CIC_TUTOR_PREF") {
        Ok(value) if value == "old" => Vec::new(),
        Ok(value) => value.split(',').map(str::to_owned).collect(),
        Err(_) => vec![
            "Forsaken Monument".to_owned(),
            "The Immortal Sun".to_owned(),
        ],
    });
    let pick = pick?;
    for name in preference {
        if definitions[&pick].name == *name {
            return Some(pick);
        }
        if let Some(card) = candidates
            .iter()
            .find(|card| definitions[card].name == *name)
        {
            return Some(*card);
        }
    }
    Some(pick)
}

/// Oracle tutor hook (`oracle::DecisionKind::Tutor`): the policy's `pick`, or another card in
/// `candidates` (one per distinct name). No decision when the policy fetches nothing.
fn oracle_tutor_pick(
    state: &mut GameState,
    definitions: &IdMap<CardInstanceId, CardDefinition>,
    pick: Option<CardInstanceId>,
    candidates: &[CardInstanceId],
) -> Result<Option<CardInstanceId>> {
    let pick = preferred_tutor_pick(definitions, pick, candidates);
    oracle_tutor_pick_exact(state, definitions, pick, candidates)
}

/// `oracle_tutor_pick` without the policy preference (a pick that must stand, e.g. Gamble's
/// lethal burn).
fn oracle_tutor_pick_exact(
    state: &mut GameState,
    definitions: &IdMap<CardInstanceId, CardDefinition>,
    pick: Option<CardInstanceId>,
    candidates: &[CardInstanceId],
) -> Result<Option<CardInstanceId>> {
    let Some(pick) = pick else {
        return Ok(None);
    };
    let chosen = choose_by_name(
        oracle::DecisionKind::Tutor,
        pick,
        candidates,
        |card| definitions[card].name.clone(),
        Some(ORACLE_SEARCH_ALTERNATIVES),
    )
    .unwrap_or(pick);
    apply_oracle_resample(state)?;
    Ok(Some(chosen))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpeningHand {
    cards_drawn: usize,
    mulligans_taken: usize,
}

/// Mulligans taken before which a weak hand is still mulliganed (`london_mulligan`): the free
/// first one and the one to six cards. Measured on 2k same seeds: 1 -> mean 9.280, 2 -> 9.230,
/// 3 -> 9.238 own turns.
const SELECTIVE_MULLIGANS: usize = 2;

/// Commander London mulligan (CR 103.5, 103.5c: a multiplayer game's first mulligan is free,
/// so the hand after it is again seven cards; each later one bottoms one more card). Keeping or
/// mulliganing is the player's free choice; the goldfish policy:
///
/// - the first three steps (both seven-card hands and the six-card one) use the opening-hand
///   model when it covers every card in the hand (`hand_model`, `mulligan_policy_keep`): keep
///   iff the predicted mean own win turn after the model's bottoms is below
///   `HAND_MODEL_THRESHOLDS`. The rules below apply to later steps and to other decks;
/// - always mulligan a hand with fewer than 2 or more than 5 playable lands (`count_lands_in_hand`);
/// - with fewer than `SELECTIVE_MULLIGANS` mulligans taken (the free one, then the one to six
///   cards), also mulligan a weak hand (`is_weak_opening_hand`): exactly 2 playable lands and no
///   cheap ramp, or 3 or more cards the goldfish never plays. Measured on the Bello deck (2k
///   seeds, kept seven-card hands under the plain land rule): those hands won on mean own turn
///   10.39 and 10.51, against 9.36 after one free mulligan and 9.81 after two;
/// - the last allowed mulligan is always kept, as is any hand once the library is empty.
fn london_mulligan_for(
    player: PlayerId,
    state: &mut GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> Result<OpeningHand> {
    for mulligans_taken in 0..=MAX_PAID_MULLIGANS + 1 {
        let draw_count = OPENING_HAND_SIZE.min(state.cards_in(Zone::Library(player)).len());
        state.draw_cards(player, draw_count)?;
        let forced = mulligans_taken == MAX_PAID_MULLIGANS + 1
            || state.cards_in(Zone::Library(player)).is_empty();
        let policy_keep = mulligan_policy_keep_for(player, state, definitions, mulligans_taken)?;
        let keep = forced
            || policy_keep
                ^ (oracle::decide(oracle::DecisionKind::Mulligan, 2, || {
                    let hand = state
                        .cards_in(Zone::Hand(player))
                        .iter()
                        .map(|card| definitions[card].name.clone())
                        .collect::<Vec<_>>()
                        .join("|");
                    let (first, second) = if policy_keep {
                        ("keep", "mulligan")
                    } else {
                        ("mulligan", "keep")
                    };
                    vec![
                        format!("{first} #{mulligans_taken} [{hand}]"),
                        format!("{second} #{mulligans_taken} [{hand}]"),
                    ]
                }) == 1);
        let keep = mulligan_audit::override_keep(mulligans_taken, forced, policy_keep, || {
            state
                .cards_in(Zone::Hand(player))
                .iter()
                .map(|card| definitions[card].name.clone())
                .collect()
        })
        .unwrap_or(keep);
        apply_oracle_resample_for(player, state)?;
        if keep {
            if let Some(salt) = mulligan_audit::keep_salt() {
                state.rng.set_salt(salt);
                state.shuffle_library(player)?;
            }
            bottom_after_mulligan_for(
                player,
                state,
                definitions,
                mulligans_taken.saturating_sub(1),
            )?;
            return Ok(OpeningHand {
                cards_drawn: draw_count,
                mulligans_taken,
            });
        }

        for card in state.cards_in(Zone::Hand(player)).to_vec() {
            state.move_card(card, Zone::Library(player))?;
        }
        state.shuffle_library(player)?;
    }
    unreachable!("the final Commander London mulligan is always kept")
}

/// Keep thresholds of the opening-hand model (`hand_model`) per mulligan step: keep when the
/// predicted mean own win turn of the hand after the model's bottoms is below the threshold.
/// Steps 0 and 1 are the two seven-card hands, step 2 the six-card one; later steps fall back
/// to the land rule. Tuned offline on the audit (`mulligan_audit`) against the measured value
/// of mulliganing on (V(3) = 9.65 own turns) and confirmed by same-seed A/B.
const HAND_MODEL_THRESHOLDS: [f64; 3] = [8.80, 9.20, 9.65];

/// Experiment override (`CIC_MULL=t0,t1,t2`, or `off` for the land rule) of the thresholds.
fn hand_model_thresholds() -> Option<[f64; 3]> {
    static THRESHOLDS: std::sync::OnceLock<Option<[f64; 3]>> = std::sync::OnceLock::new();
    *THRESHOLDS.get_or_init(|| match std::env::var("CIC_MULL") {
        Err(_) => Some(HAND_MODEL_THRESHOLDS),
        Ok(value) if value == "off" => None,
        Ok(value) => {
            let numbers: Vec<f64> = value
                .split(',')
                .map(|part| part.trim().parse().expect("CIC_MULL: number"))
                .collect();
            Some([numbers[0], numbers[1], numbers[2]])
        }
    })
}

/// The cleanup-discard score of `card` (`discard_table`), or None when it is unscored.
/// `CIC_DISCARD=off` disables the table (the old discard rule, for A/B).
fn discard_score(definition: &CardDefinition) -> Option<f64> {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *OFF.get_or_init(|| std::env::var("CIC_DISCARD").is_ok_and(|value| value == "off")) {
        return None;
    }
    discard_table::DISCARD_SCORES
        .binary_search_by(|(entry, _)| entry.cmp(&definition.name.as_str()))
        .ok()
        .map(|index| discard_table::DISCARD_SCORES[index].1)
}

/// The model weight of every card in `hand`, or None when a card is not in the model (another
/// deck): the model only covers the deck it was fit on.
fn hand_model_weights(
    hand: &[CardInstanceId],
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> Option<Vec<f64>> {
    hand.iter()
        .map(|card| {
            let name = definitions[card].name.as_str();
            hand_model::CARD_WEIGHTS
                .binary_search_by(|(entry, _)| entry.cmp(&name))
                .ok()
                .map(|index| hand_model::CARD_WEIGHTS[index].1)
        })
        .collect()
}

/// Predicted mean own win turn of keeping exactly `kept` (`hand_model`), seven or six cards.
fn hand_model_ev(
    kept: &[CardInstanceId],
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> Result<Option<f64>> {
    let Some(weights) = hand_model_weights(kept, definitions) else {
        return Ok(None);
    };
    let mut lands = 0usize;
    let mut cheap_mana = 0usize;
    for card in kept {
        let definition = &definitions[card];
        if is_playable_land(definition) && !crate::ir::is_horizon_of_progress_card(definition) {
            lands += 1;
        }
        if is_cheap_ramp(definition)? {
            cheap_mana += 1;
        }
    }
    let size_offset = if kept.len() < OPENING_HAND_SIZE {
        hand_model::SIX_CARD
    } else {
        0.0
    };
    Ok(Some(
        hand_model::MU_SEVEN
            + size_offset
            + hand_model::GRID[lands.min(6)][cheap_mana.min(3)]
            + weights.iter().sum::<f64>(),
    ))
}

/// The model's bottoms (`hand_model`): greedily bottom the card whose removal leaves the hand
/// with the lowest predicted mean win turn; None when a card is not in the model.
fn hand_model_bottoms(
    hand: &[CardInstanceId],
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
    count: usize,
) -> Result<Option<Vec<CardInstanceId>>> {
    if hand_model_weights(hand, definitions).is_none() {
        return Ok(None);
    }
    let mut kept = hand.to_vec();
    let mut bottoms = Vec::new();
    for _ in 0..count.min(hand.len()) {
        let mut best: Option<(f64, usize)> = None;
        for index in 0..kept.len() {
            let mut rest = kept.clone();
            rest.remove(index);
            let Some(ev) = hand_model_ev(&rest, definitions)? else {
                return Ok(None);
            };
            if best.is_none_or(|(best_ev, _)| ev < best_ev) {
                best = Some((ev, index));
            }
        }
        let Some((_, index)) = best else { break };
        bottoms.push(kept.remove(index));
    }
    Ok(Some(bottoms))
}

fn mulligan_policy_keep_for(
    player: PlayerId,
    state: &GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
    mulligans_taken: usize,
) -> Result<bool> {
    let hand = state.cards_in(Zone::Hand(player));
    if let Some(thresholds) = hand_model_thresholds()
        && let Some(threshold) = thresholds.get(mulligans_taken)
        && let Some(bottoms) =
            hand_model_bottoms(hand, definitions, mulligans_taken.saturating_sub(1))?
    {
        let kept: Vec<CardInstanceId> = hand
            .iter()
            .copied()
            .filter(|card| !bottoms.contains(card))
            .collect();
        if let Some(ev) = hand_model_ev(&kept, definitions)? {
            return Ok(ev < *threshold);
        }
    }
    let land_count = count_lands_in_hand_for(player, state, definitions);
    Ok((2..=5).contains(&land_count)
        && !(mulligans_taken < SELECTIVE_MULLIGANS
            && is_weak_opening_hand_for(player, state, definitions)?))
}

/// A kept-but-weak opening hand (`london_mulligan`): exactly 2 playable lands and no cheap ramp
/// (`is_cheap_ramp`), or at least 3 cards the goldfish never plays (`is_never_played_card`).
fn is_weak_opening_hand_for(
    player: PlayerId,
    state: &GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> Result<bool> {
    let hand = state.cards_in(Zone::Hand(player));
    let mut cheap_ramp = 0usize;
    for card in hand {
        if is_cheap_ramp(&definitions[card])? {
            cheap_ramp += 1;
        }
    }
    let never_played = hand
        .iter()
        .filter(|card| is_never_played_card(&definitions[card]))
        .count();
    Ok(
        (count_lands_in_hand_for(player, state, definitions) == 2 && cheap_ramp == 0)
            || never_played >= 3,
    )
}

/// Ramp the goldfish casts first (`is_ramp_card`) that costs at most 2 mana value: Sol Ring,
/// Lotus Petal, Birds of Paradise, Fanatic of Rhonas, Wild Growth, Utopia Sprawl, and the
/// two-mana land searches in the Bello deck.
fn is_cheap_ramp(card: &CardDefinition) -> Result<bool> {
    Ok(is_castable_card(card) && is_ramp_card(card) && mana_value(&card.mana_cost)? <= 2)
}

/// A card the goldfish never plays from its hand: a held nonland card (`is_castable_card` and
/// `is_policy_cast_spell` both false) or a held land (`is_playable_land` false; none since
/// Urza's Saga is played, `etali_saga`).
/// Coercive Portal also counts for the mulligan and the bottoming: the opponent predictor
/// votes carnage whenever it can win, so `cast_coercive_portal` casts it only once a homage
/// tie is certain (one opponent left) or for a lethal attack — an end-game card that does not
/// make an opening hand (measured 2k same seeds: mean 9.2025 counted, 9.2095 not counted).
fn is_never_played_card(card: &CardDefinition) -> bool {
    if card.card_types.contains(&CardType::Land) {
        return !is_playable_land(card);
    }
    (!is_castable_card(card) && !is_policy_cast_spell(card)) || is_held_upkeep_draw_card(card)
}

/// Lands in hand the goldfish will actually play (`play_available_lands`, `is_playable_land`):
/// a held land would never make a land drop, so it would not count toward the mulligan's land
/// count and would be bottomed like spells (Urza's Saga counts since it is played).
fn count_lands_in_hand_for(
    player: PlayerId,
    state: &GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> usize {
    state
        .cards_in(Zone::Hand(player))
        .iter()
        .filter(|card| is_playable_land(&definitions[card]))
        .count()
}

fn is_playable_land(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Land)
}

/// London mulligan bottoms (CR 103.5): `count` cards, one at a time. When the opening-hand
/// model covers the hand (`hand_model_bottoms`) it bottoms the card whose removal leaves the
/// lowest predicted mean win turn: on the Bello audit the old fallback (`hand.first()` for a
/// 3-5 land hand without a never-played card) bottomed Sol Ring, fetch lands and ramp, and the
/// model's choice was worth 0.09 own turns per six-card keep. Otherwise the rule below.
/// A mulligan-audit plan (`mulligan_audit::bottoms`) overrides both.
fn bottom_after_mulligan_for(
    player: PlayerId,
    state: &mut GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
    count: usize,
) -> Result<()> {
    if let Some(names) = mulligan_audit::bottoms() {
        for name in names {
            let card = state
                .cards_in(Zone::Hand(player))
                .iter()
                .copied()
                .find(|card| definitions[card].name == name)
                .context("bottom override names a card not in hand")?;
            mulligan_audit::record_bottom(&name);
            state.move_card_with(
                card,
                Zone::Library(player),
                MoveOptions {
                    position: ZonePosition::Bottom,
                    commander_replacement: false,
                },
            )?;
        }
        return Ok(());
    }
    for _ in 0..count.min(state.cards_in(Zone::Hand(player)).len()) {
        let hand = state.cards_in(Zone::Hand(player));
        let land_count = count_lands_in_hand_for(player, state, definitions);
        // Prefer bottoming a land from a flooded hand, otherwise a card the goldfish never
        // plays (`is_never_played_card`), then a spell from a land-light hand; a hand of only
        // playable lands (deep mulligans) bottoms its first card.
        let model_choice = if hand_model_thresholds().is_some() {
            hand_model_bottoms(hand, definitions, 1)?.and_then(|bottoms| bottoms.first().copied())
        } else {
            None
        };
        let selected = model_choice
            .or_else(|| {
                if land_count > 5 {
                    hand.iter()
                        .find(|card| is_playable_land(&definitions[card]))
                } else if let Some(card) = hand
                    .iter()
                    .find(|card| is_never_played_card(&definitions[card]))
                {
                    Some(card)
                } else if land_count <= 2 {
                    hand.iter()
                        .find(|card| !is_playable_land(&definitions[card]))
                } else {
                    None
                }
                .or_else(|| hand.first())
                .copied()
            })
            .context("cannot bottom a card from an empty hand")?;
        let selected = choose_by_name(
            oracle::DecisionKind::Bottom,
            selected,
            hand,
            |card| definitions[card].name.clone(),
            None,
        )
        .unwrap_or(selected);
        apply_oracle_resample_for(player, state)?;
        mulligan_audit::record_bottom(&definitions[&selected].name);
        state.move_card_with(
            selected,
            Zone::Library(player),
            MoveOptions {
                position: ZonePosition::Bottom,
                commander_replacement: false,
            },
        )?;
    }
    Ok(())
}

/// `london_mulligan_for` for the goldfish player's seat (every old-runtime game).
fn london_mulligan(
    state: &mut GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> Result<OpeningHand> {
    london_mulligan_for(GOLDFISH_PLAYER, state, definitions)
}

#[cfg(test)]
fn is_weak_opening_hand(
    state: &GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> Result<bool> {
    is_weak_opening_hand_for(GOLDFISH_PLAYER, state, definitions)
}

#[cfg(test)]
fn count_lands_in_hand(
    state: &GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
) -> usize {
    count_lands_in_hand_for(GOLDFISH_PLAYER, state, definitions)
}

#[cfg(test)]
fn bottom_after_mulligan(
    state: &mut GameState,
    definitions: &BTreeMap<CardInstanceId, CardDefinition>,
    count: usize,
) -> Result<()> {
    bottom_after_mulligan_for(GOLDFISH_PLAYER, state, definitions, count)
}

fn play_turns(simulation: &mut Simulation, max_turns: u8) -> Result<()> {
    for _ in 0..max_turns {
        metrics::observe_knockouts(simulation);
        simulation.turns_played += 1;
        oracle::begin_turn(simulation.turns_played);
        simulation
            .metrics
            .turns
            .push(metrics::TurnMetrics::default());
        if !beginning_phase(simulation)? {
            simulation.outcome = GoldfishOutcome::EmptyLibrary;
            return Ok(());
        }
        let tapped_at_start = tapped_controlled_permanents(simulation)?;
        precombat_main_phase(simulation)?;
        if simulation.state.player(GOLDFISH_PLAYER)?.life <= 0 {
            simulation.outcome = GoldfishOutcome::DeckPlayerDefeated;
            return Ok(());
        }
        record_tapped_potential_attackers(simulation, &tapped_at_start)?;
        combat_phase(simulation)?;
        if simulation.outcome == GoldfishOutcome::EmptyLibrary {
            return Ok(());
        }
        if simulation.living_opponents.is_empty() {
            simulation.outcome = GoldfishOutcome::OpponentsDefeated;
            record_turn_end(simulation)?;
            return Ok(());
        }
        main_phase(simulation, Phase::PostcombatMain)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
        // Additional combat-and-main pairs (Aggravated Assault), one at a time after each
        // postcombat main phase ends (`TurnState::finish_main`; `combat_phase` begins the
        // combat itself).
        while simulation.state.turn.additional_combat_main_pairs > 0 {
            simulation.state.turn.additional_combat_main_pairs -= 1;
            combat_phase(simulation)?;
            if simulation.outcome == GoldfishOutcome::EmptyLibrary {
                return Ok(());
            }
            if simulation.living_opponents.is_empty() {
                simulation.outcome = GoldfishOutcome::OpponentsDefeated;
                record_turn_end(simulation)?;
                return Ok(());
            }
            main_phase(simulation, Phase::PostcombatMain)?;
            if simulation.outcome != GoldfishOutcome::TurnLimit {
                return Ok(());
            }
        }
        record_turn_end(simulation)?;
        bank_idle_lands_as_treasure(simulation)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
        finish_active_turn(simulation)?;
        while simulation.state.turn.active_player != GOLDFISH_PLAYER {
            if !OPPONENTS.contains(&simulation.state.turn.active_player) {
                bail!("turn order invariant failed before opponent turn");
            }
            transition_to(simulation, Phase::Beginning, Step::Untap)?;
            if !simulation.ability_stack.is_empty() {
                bail!("opponent untap step has pending abilities");
            }
            simulation
                .state
                .perform_untap_step(&simulation.definitions)?;
            if simulation.versus.is_some() {
                // Versus mode: the opponent agent's turn (`versus::opponent_turn`).
                versus::opponent_turn(simulation)?;
                if simulation.outcome != GoldfishOutcome::TurnLimit {
                    return Ok(());
                }
                finish_active_turn(simulation)?;
                continue;
            }
            // The passive opponent's draw step: its library is real only for Etali
            // (`etali_saga::opponent_draws`); nothing else reads it.
            let active = simulation.state.turn.active_player;
            etali_saga::opponent_draws(simulation, active, 1);
            // The passive opponent's precombat main phase: they do nothing, but "each
            // player's first main phase" triggers still fire (see `run_first_main_triggers`).
            transition_to(simulation, Phase::PrecombatMain, Step::Main)?;
            run_first_main_triggers(simulation)?;
            if simulation.outcome != GoldfishOutcome::TurnLimit {
                return Ok(());
            }
            // The goldfish's instant-speed actions on this opponent's turn (The One Ring's
            // draw, Mystic Forge's exile; Unwinding Clock untapped them in this untap step).
            forge_ring::opponent_turn_window(simulation)?;
            if simulation.outcome != GoldfishOutcome::TurnLimit {
                return Ok(());
            }
            finish_active_turn(simulation)?;
        }
    }
    Ok(())
}

/// Total mana (restricted included) in a player's pool.
fn pool_total(state: &GameState, player: PlayerId) -> Result<u32> {
    let player = state.player(player)?;
    Ok(player.mana_pool.values().sum::<u32>() + player.restricted_colorless)
}

/// Goldfish-controlled permanents tapped right after the untap step (instrumentation only).
fn tapped_controlled_permanents(simulation: &Simulation) -> Result<BTreeSet<CardInstanceId>> {
    let mut tapped = BTreeSet::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller == GOLDFISH_PLAYER && object.tapped {
            tapped.insert(*card);
        }
    }
    Ok(tapped)
}

/// Instrumentation: creatures with positive power that could have attacked but were tapped
/// during the precombat main phase (for mana or a cost). Observes state only.
fn record_tapped_potential_attackers(
    simulation: &mut Simulation,
    tapped_at_start: &BTreeSet<CardInstanceId>,
) -> Result<()> {
    let mut count = 0u32;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != GOLDFISH_PLAYER || !object.tapped || tapped_at_start.contains(card)
        {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && characteristics.power > 0
            && (!object.summoning_sick || characteristics.haste)
        {
            count += 1;
        }
    }
    if let Some(turn) = simulation.metrics.current() {
        turn.potential_attackers_tapped = count;
    }
    Ok(())
}

/// Instrumentation: mana value (plus additional generic, e.g. commander tax) of a cast spell.
fn record_spell_cast(
    simulation: &mut Simulation,
    symbols: &[ManaSymbol],
    additional_generic: u32,
) -> Result<()> {
    let spent = mana_value(symbols)? + additional_generic;
    if let Some(turn) = simulation.metrics.current() {
        turn.mana_spent_on_spells += spent;
        turn.spells_cast += 1;
    }
    Ok(())
}

/// Instrumentation snapshot at the end of the goldfish player's turn (before Treasure banking
/// and cleanup). Observes state only; never changes a decision.
fn record_turn_end(simulation: &mut Simulation) -> Result<()> {
    oracle::record_progress(|| {
        (
            oracle_progress(simulation),
            simulation
                .state
                .rng
                .draws(crate::game::RngStream::LibraryShuffle(GOLDFISH_PLAYER)),
            simulation
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .iter()
                .map(|card| card.get())
                .collect(),
        )
    });
    let mut unspent = 0u32;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if tap_symbol_available(simulation, *card, GOLDFISH_PLAYER)? {
            unspent += plain_tap_mana_yield(simulation, *card)?;
        }
    }
    let hand = simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .to_vec();
    let mut lands = 0u32;
    let mut land_playable = false;
    let mut dead = 0u32;
    let mut unaffordable = 0u32;
    let mut candidates = Vec::new();
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(GOLDFISH_PLAYER) {
        candidates.push(simulation.commander);
    }
    for card in &hand {
        let definition = &simulation.definitions[card];
        if definition.card_types.contains(&CardType::Land) {
            lands += 1;
            land_playable |= is_playable_land(definition);
        } else if is_castable_card(definition) || is_policy_cast_spell(definition) {
            candidates.push(*card);
        } else {
            dead += 1;
        }
    }
    for card in candidates {
        // Finale of Devastation counts as affordable at its cheapest, X = 0.
        let x = is_finale_of_devastation(&simulation.definitions[&card]).then_some(0);
        let cost = simulation.state.casting_cost_with_x(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
            x,
        )?;
        if plan_spell_mana_sources(simulation, card, &cost.symbols, cost.additional_generic)?
            .is_none()
        {
            unaffordable += 1;
        }
    }
    let land_played = simulation.state.player(GOLDFISH_PLAYER)?.land_plays_used > 0;
    let commander_on_battlefield =
        simulation.state.zone_of(simulation.commander)? == Zone::Battlefield;
    let living = u32::try_from(simulation.living_opponents.len()).unwrap_or(u32::MAX);
    if let Some(turn) = simulation.metrics.current() {
        turn.mana_unspent_sources = unspent;
        turn.land_played = land_played;
        turn.land_in_hand_unplayed = !land_played && land_playable;
        turn.hand_end = u32::try_from(hand.len()).unwrap_or(u32::MAX);
        turn.lands_in_hand_end = lands;
        turn.policy_dead_in_hand_end = dead;
        turn.castable_unaffordable_end = unaffordable;
        turn.opponents_alive_end = living;
        turn.commander_on_battlefield = commander_on_battlefield;
    }
    if metrics::zone_log_enabled() {
        let line = metrics::zone_line(&simulation.state, GOLDFISH_PLAYER, &|card| {
            simulation
                .definitions
                .get(&card)
                .map(|definition| definition.name.clone())
        });
        simulation.metrics.zone_log.push(line);
    }
    metrics::record_snapshot(simulation)
}

/// Oracle tiebreak: damage progress toward defeating every opponent (an opponent defeated
/// counts 1000; otherwise the larger of life lost and commander damage scaled to 40).
fn oracle_progress(simulation: &Simulation) -> u32 {
    OPPONENTS
        .iter()
        .map(|opponent| {
            if !simulation.living_opponents.contains(opponent) {
                return 1000;
            }
            let life = simulation
                .state
                .player(*opponent)
                .map_or(40, |player| player.life);
            let lost = u32::try_from((40 - life).clamp(0, 40)).unwrap_or(0);
            let commander = simulation
                .commander_damage
                .get(opponent)
                .copied()
                .unwrap_or(0);
            lost.max(commander.min(21) * 40 / 21)
        })
        .sum()
}

fn finish_active_turn(simulation: &mut Simulation) -> Result<()> {
    transition_to(simulation, Phase::Ending, Step::End)?;
    transition_to(simulation, Phase::Ending, Step::Cleanup)?;
    if simulation.state.turn.active_player == GOLDFISH_PLAYER {
        cleanup_hand(simulation)?;
    }
    simulation.state.finish_turn()?;
    Ok(())
}

fn transition_to(simulation: &mut Simulation, phase: Phase, step: Step) -> Result<()> {
    if phase == Phase::Beginning && step == Step::Untap {
        return Ok(simulation.state.start_untap_step()?);
    }
    if simulation.state.turn.active_player == GOLDFISH_PLAYER {
        let floating = pool_total(&simulation.state, GOLDFISH_PLAYER)?;
        if let Some(turn) = simulation.metrics.current() {
            turn.mana_floating_lost += floating;
        }
    }
    for player in [GOLDFISH_PLAYER, OPPONENTS[0], OPPONENTS[1], OPPONENTS[2]] {
        let pool = simulation.state.player_mut(player)?;
        pool.mana_pool.clear();
        pool.restricted_colorless = 0;
    }
    simulation.state.turn.phase = phase;
    simulation.state.turn.step = step;
    Ok(())
}

/// Cleanup discard policy: discard cards the goldfish never plays first (held nonland cards and
/// held lands, `is_castable_card` / `is_playable_land`), then the
/// oldest card in hand. Discarding is a free choice of the player (CR 514.1); no held card is
/// ever cast, tutored, or otherwise used, so discarding one never loses an option.
fn cleanup_hand(simulation: &mut Simulation) -> Result<()> {
    while simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len() > 7 {
        let hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER));
        let card = hand
            .iter()
            .find(|card| {
                let definition = &simulation.definitions[*card];
                if definition.card_types.contains(&CardType::Land) {
                    !is_playable_land(definition)
                } else {
                    !is_castable_card(definition) && !is_policy_cast_spell(definition)
                }
            })
            .copied()
            .unwrap_or(hand[0]);
        // The oracle-fit score table (`discard_table`) overrides the default pick with the
        // lowest-scored card when that scores below it; only for the deck the opening-hand model
        // was fit on (every card in hand has a model weight), so other decks keep the old rule.
        let card = if hand.iter().all(|card| {
            let name = simulation.definitions[card].name.as_str();
            hand_model::CARD_WEIGHTS
                .binary_search_by(|(entry, _)| entry.cmp(&name))
                .is_ok()
        }) {
            let score = |card: &CardInstanceId| discard_score(&simulation.definitions[card]);
            hand.iter()
                .copied()
                .filter(|candidate| score(candidate).is_some())
                .min_by(|a, b| {
                    score(a)
                        .partial_cmp(&score(b))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .filter(|best| score(best) < score(&card).or(Some(0.0)))
                .unwrap_or(card)
        } else {
            card
        };
        let card = choose_by_name(
            oracle::DecisionKind::Discard,
            card,
            hand,
            |card| simulation.definitions[card].name.clone(),
            None,
        )
        .unwrap_or(card);
        apply_oracle_resample(&mut simulation.state)?;
        let is_commander = simulation.state.card(card)?.commander;
        simulation.state.move_card_with(
            card,
            Zone::Graveyard(GOLDFISH_PLAYER),
            MoveOptions {
                position: ZonePosition::Top,
                commander_replacement: is_commander,
            },
        )?;
    }
    simulation.state.validate_invariants()?;
    Ok(())
}

fn beginning_phase(simulation: &mut Simulation) -> Result<bool> {
    // "Until your next turn" effects end as the goldfish player's turn begins.
    simulation.protected_until_next_turn = false;
    transition_to(simulation, Phase::Beginning, Step::Untap)?;
    if !simulation.ability_stack.is_empty() {
        bail!("untap step has pending abilities");
    }
    simulation
        .state
        .perform_untap_step(&simulation.definitions)?;

    transition_to(simulation, Phase::Beginning, Step::Upkeep)?;
    run_step_triggers(simulation, TriggerEvent::Upkeep)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(true);
    }
    transition_to(simulation, Phase::Beginning, Step::Draw)?;
    if simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .is_empty()
    {
        return Ok(false);
    }
    apply_oracle_resample(&mut simulation.state)?;
    // The turn-based draw happens first; "beginning of your draw step" triggers follow it.
    simulation.state.draw_card(GOLDFISH_PLAYER)?;
    simulation.cards_drawn += 1;
    run_step_triggers(simulation, TriggerEvent::Draw)?;
    Ok(true)
}

fn precombat_main_phase(simulation: &mut Simulation) -> Result<()> {
    main_phase(simulation, Phase::PrecombatMain)
}

fn main_phase(simulation: &mut Simulation, phase: Phase) -> Result<()> {
    transition_to(simulation, phase, Step::Main)?;
    if phase == Phase::PrecombatMain {
        // Lore counters first (a turn-based action, CR 714.3b), then the phase's triggers.
        etali_saga::add_precombat_lore(simulation)?;
        // Triggers resolve before the goldfish player acts, after the pool was emptied by
        // the phase change, so their mana is available to this phase's spender.
        run_first_main_triggers(simulation)?;
    }

    oracle::begin_main_phase();
    let mut activations = 0usize;
    let mut assault_activated = false;
    loop {
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Mystic Forge's exile of a dead top card comes before lands and casts, so the card it
        // reveals can be used this phase (each taps the Forge: this terminates). The One
        // Ring draws only on the opponents' turns (`forge_ring::opponent_turn_window`).
        if gated(simulation, "forge-exile", forge_ring::activate_forge_exile)? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Loyalty abilities before lands and casts, so the mana a +1 adds can pay for this
        // phase's spells (each activation uses up that planeswalker's turn: this terminates).
        if gated(
            simulation,
            "planeswalker",
            planeswalker::activate_planeswalkers,
        )? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        if oracle_force_early_last_resort(simulation)? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        play_available_lands(simulation)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        if !assault_activated
            && gated(
                simulation,
                "aggravated-assault",
                activate_aggravated_assault,
            )?
        {
            assault_activated = true;
            continue;
        }
        // Each activation taps a Hanweir Battlements, so this terminates.
        if gated(
            simulation,
            "hanweir-haste",
            activate_hanweir_haste_for_lethal,
        )? || oracle_force_hanweir_haste(simulation)?
        {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Each transform turns an Etali into its back face, so this terminates.
        if gated(
            simulation,
            "etali-transform",
            etali_saga::activate_etali_transform,
        )? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Each cast moves Finale of Devastation to the graveyard, so this terminates.
        if gated(simulation, "finale-pump", |simulation| {
            cast_finale(simulation, FinaleMode::Pump)
        })? || oracle_force(simulation, "force-finale-pump", |simulation| {
            cast_finale(simulation, FinaleMode::PumpForced)
        })? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        if activate_available_mana(simulation)? && cast_next_permanent(simulation)? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Each cast moves a Coercive Portal to the battlefield, so this terminates.
        if gated(simulation, "coercive-portal", cast_coercive_portal)?
            || oracle_force(simulation, "force-coercive-portal", |simulation| {
                cast_coercive_portal_mode(simulation, true)
            })?
        {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Each cast moves a Gamble or Reckless Handling to the graveyard, so this terminates.
        if gated(simulation, "random-tutor", random_spells::cast_random_tutor)? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        if gated(simulation, "finale-tutor", |simulation| {
            cast_finale(simulation, FinaleMode::Tutor)
        })? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Each Flail is equipped at most once while it stays attached, so this terminates.
        if gated(simulation, "equip", activate_equip)? {
            continue;
        }
        // Each cast moves a card from hand or exile to the graveyard, so this terminates.
        if gated(simulation, "last-resort", cast_last_resort_spell)? {
            continue;
        }
        // Leftover mana: an Urza's Saga Construct (each taps the Saga, so this terminates).
        if gated(
            simulation,
            "saga-construct",
            etali_saga::activate_saga_construct,
        )? {
            continue;
        }
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // Nothing more can be cast: try one policy-approved activated ability, then retry.
        if !gated(simulation, "activation", activate_next_ability)?
            && !oracle_force(simulation, "force-tap-activation", |simulation| {
                activate_next_ability_mode(simulation, true)
            })?
        {
            // Versus mode: the interaction cards (`versus::cast_interaction`); each cast moves
            // a card out of the hand, so this terminates. Never reached in passive mode.
            if simulation.versus.is_some()
                && gated(simulation, "versus-interaction", versus::cast_interaction)?
            {
                continue;
            }
            // Only leftover mana remains: Tibalt's Trickery flips a free card off a dead one.
            // Each flip moves a Trickery to the graveyard, so this terminates.
            if gated(
                simulation,
                "trickery-flip",
                random_spells::cast_trickery_flip,
            )? {
                continue;
            }
            break;
        }
        activations += 1;
        // Every policy activation taps its source and the untap policy never untaps a
        // source of a non-mana activated ability, so this bound is an invariant check.
        if activations > simulation.definitions.len() {
            bail!("goldfish activation policy exceeded its per-phase bound");
        }
    }
    Ok(())
}

/// Run a policy action, or (oracle mode) offer the oracle to skip it for the rest of this main
/// phase when the policy would take it. A probe on a clone, with the tape suspended, finds
/// whether the action would happen; the decision is recorded before the real action's own
/// decisions, so a script reads in game order.
fn gated(
    simulation: &mut Simulation,
    name: &'static str,
    action: impl Fn(&mut Simulation) -> Result<bool>,
) -> Result<bool> {
    if !oracle::active() {
        return action(simulation);
    }
    if oracle::gate_skipped(name) {
        return Ok(false);
    }
    let mut probe = simulation.clone();
    if !oracle::suspended(|| action(&mut probe))? {
        return Ok(false);
    }
    let skip = oracle::decide(oracle::DecisionKind::Gate, 2, || {
        vec![name.to_owned(), format!("skip {name}")]
    }) == 1;
    apply_oracle_resample(&mut simulation.state)?;
    if skip {
        oracle::skip_gate(name);
        return Ok(false);
    }
    action(simulation)
}

/// The land drop's entry choice: `ConserveLife` (a shock land pays its life and enters
/// untapped), or (oracle, `DecisionKind::Timing`) a shock land enters tapped (`Decline`). Only
/// lands whose sole entry replacement is "tapped unless you pay life" get the option.
fn oracle_shock_entry(simulation: &mut Simulation, land: CardInstanceId) -> Result<EntryChoice> {
    if !oracle::active() {
        return Ok(EntryChoice::ConserveLife);
    }
    let definition = &simulation.definitions[&land];
    let mut shock = false;
    let mut other = false;
    for ability in &definition.abilities {
        for effect in &ability.effects {
            match effect {
                Effect::SelfEntry {
                    replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { .. },
                } => shock = true,
                Effect::SelfEntry { .. } => other = true,
                _ => {}
            }
        }
    }
    if !shock || other {
        return Ok(EntryChoice::ConserveLife);
    }
    let untapped = oracle_yes_no(oracle::DecisionKind::Timing, true, || {
        format!("shock untapped {}", definition.name)
    });
    apply_oracle_resample(&mut simulation.state)?;
    Ok(if untapped {
        EntryChoice::ConserveLife
    } else {
        EntryChoice::Decline
    })
}

fn play_available_lands(simulation: &mut Simulation) -> Result<()> {
    while simulation.state.player(GOLDFISH_PLAYER)?.land_plays_used
        < simulation
            .state
            .land_play_limit(GOLDFISH_PLAYER, &simulation.definitions)?
    {
        // A land playable from exile (Bonehoard Dracosaur) goes first: its permission ends
        // this turn, while a hand land keeps for a later land drop.
        let mut playable = playable_cards(simulation)?;
        playable.rotate_left(simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len());
        let lands: Vec<CardInstanceId> = playable
            .into_iter()
            .filter(|card| is_playable_land(&simulation.definitions[card]))
            .collect();
        let Some(&land) = lands.first() else {
            break;
        };
        // A land playable from exile keeps its place; otherwise the land drop is ranked
        // (`best_land_drop`).
        let land = if simulation.state.zone_of(land)? == Zone::Exile {
            land
        } else {
            best_land_drop(simulation, &lands)?
        };
        let land = choose_by_name(
            oracle::DecisionKind::Land,
            land,
            &lands,
            |card| simulation.definitions[card].name.clone(),
            None,
        )
        .unwrap_or(land);
        apply_oracle_resample(&mut simulation.state)?;
        let entry = oracle_shock_entry(simulation, land)?;
        let before = battlefield_objects(simulation)?;
        simulation.state.play_land(
            land,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            entry,
            simulation.ability_stack.is_empty(),
        )?;
        check_player_defeat(simulation, GOLDFISH_PLAYER)?;
        queue_entry_triggers(simulation, &before)?;
        resolve_pending_abilities(simulation)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
    }
    Ok(())
}

/// The mana a land (or any permanent) can add (`supported_mana_ability` effects; colorless
/// included) and whether it would enter tapped now (`SelfEntry` replacements).
/// Land drop ranking (`play_available_lands`): the hand land that enters untapped, then a first
/// Forest while a Utopia Sprawl is unplayed (`first_forest_wanted`), then the one that adds the most
/// colored symbols the castable hand (and the commander in the command zone) needs that no
/// permanent of the goldfish's already adds, then the most colors; hand order breaks ties. A
/// fetch land counts the colors of the lands it can find in the library now.
///
/// Found by the oracle line search (`reports/research/bello/oracle-line-analysis.md`): the policy used to
/// play the first land in hand order, and a different non-fetch land drop was the oracle's
/// most reliable no-foresight gain (+0.14 own turns per resampled check). Measured same seeds:
/// 2k mean 9.204 -> 9.146, 9,999 mean 9.223 -> 9.144 (held-out seeds 2001-9999: 9.228 ->
/// 9.144).
fn best_land_drop(simulation: &Simulation, lands: &[CardInstanceId]) -> Result<CardInstanceId> {
    let mut desired_cost = Vec::new();
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(GOLDFISH_PLAYER) {
        desired_cost.extend(&simulation.definitions[&simulation.commander].mana_cost);
    }
    for card in simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)) {
        if is_castable_card(&simulation.definitions[card]) {
            desired_cost.extend(&simulation.definitions[card].mana_cost);
        }
    }
    let available = battlefield_mana(simulation, GOLDFISH_PLAYER)?;
    let forest_wanted = first_forest_wanted(simulation)?;
    let mut best = None;
    for card in lands {
        let definition = &simulation.definitions[card];
        let (mut colors, enters_tapped) =
            land_mana_profile(simulation, GOLDFISH_PLAYER, definition)?;
        let forest = forest_wanted
            && (definition.subtypes.contains(&Subtype::Forest)
                || crate::ir::is_yavimaya_card(definition)
                || definition.abilities.iter().any(|ability| {
                    supported_search_activation(ability)
                        && ability.effects.iter().any(|effect| {
                            matches!(effect, Effect::SearchLibraryPut { filter, .. }
                                if simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)).iter().any(|found| {
                                    let found = &simulation.definitions[found];
                                    filter.matches(found) && found.subtypes.contains(&Subtype::Forest)
                                }))
                        })
                }));
        for ability in &definition.abilities {
            if !supported_search_activation(ability) {
                continue;
            }
            for effect in &ability.effects {
                if let Effect::SearchLibraryPut { filter, .. } = effect {
                    for found in simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)) {
                        let found = &simulation.definitions[found];
                        if filter.matches(found) {
                            colors.extend(land_mana_profile(simulation, GOLDFISH_PLAYER, found)?.0);
                        }
                    }
                }
            }
        }
        colors.remove(&Mana::Colorless);
        let needed = desired_cost
            .iter()
            .filter(|symbol| {
                game_mana(**symbol)
                    .is_some_and(|mana| colors.contains(&mana) && !available.contains(&mana))
            })
            .count();
        let key = (!enters_tapped, usize::from(forest), needed, colors.len());
        // Urza's Saga is played first (`etali_saga`: its chapter III Sol Ring comes two turns
        // after it enters, and its Constructs need it early).
        let key = if crate::ir::is_urzas_saga_card(definition) {
            (true, usize::MAX, usize::MAX, usize::MAX)
        } else {
            key
        };
        if best.as_ref().is_none_or(|(best_key, _)| key > *best_key) {
            best = Some((key, *card));
        }
    }
    best.map(|(_, card)| card)
        .context("land drop ranking needs a land")
}

/// Land drop: a first Forest (a Forest-typed land, Yavimaya, or a fetch land that can find a
/// Forest-typed land now) ranks just below "enters untapped" while the goldfish controls no
/// Forest and a Utopia Sprawl (which enchants a Forest) is still in hand or library.
///
/// Found by the oracle gap (Dec 22, 2026): "Forest" and "Yavimaya" were the most common better
/// land drops. Paired A/B on fresh seeds 20001..40000 (2 x 9,999): −0.0125 ± 0.0028 turns per
/// game; Sprawl-in-hand only −0.0063 ± 0.0010; ranked below needed colors −0.0087 ± 0.0026.
/// `CIC_LAND_FOREST=off` disables it (the old ranking, for A/B).
fn first_forest_wanted(simulation: &Simulation) -> Result<bool> {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *OFF.get_or_init(|| std::env::var("CIC_LAND_FOREST").is_ok_and(|value| value == "off")) {
        return Ok(false);
    }
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller == GOLDFISH_PLAYER
            && dynamic_characteristics(simulation, *card)?
                .subtypes
                .contains(&Subtype::Forest)
        {
            return Ok(false);
        }
    }
    let sprawl_in = |zone| {
        simulation
            .state
            .cards_in(zone)
            .iter()
            .any(|card| crate::ir::is_utopia_sprawl_card(&simulation.definitions[card]))
    };
    Ok(sprawl_in(Zone::Hand(GOLDFISH_PLAYER)) || sprawl_in(Zone::Library(GOLDFISH_PLAYER)))
}

/// The mana the permanents `controller` controls can add (`land_mana_profile`).
fn battlefield_mana(simulation: &Simulation, controller: PlayerId) -> Result<BTreeSet<Mana>> {
    let mut available = BTreeSet::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller == controller {
            available.extend(
                land_mana_profile(simulation, controller, &simulation.definitions[card])?.0,
            );
        }
    }
    Ok(available)
}

fn land_mana_profile(
    simulation: &Simulation,
    controller: PlayerId,
    definition: &CardDefinition,
) -> Result<(BTreeSet<Mana>, bool)> {
    let mut colors = BTreeSet::new();
    let mut enters_tapped = false;
    for ability in &definition.abilities {
        if supported_mana_ability(ability) {
            for effect in &ability.effects {
                match effect {
                    Effect::AddMana { mana, .. } => {
                        if let Some(mana) = game_mana(*mana) {
                            colors.insert(mana);
                        }
                    }
                    Effect::AddManaChoice { choices, .. } => {
                        colors.extend(choices.iter().filter_map(|mana| game_mana(*mana)));
                    }
                    Effect::AddManaAnyColor { .. } => {
                        colors.extend([
                            Mana::White,
                            Mana::Blue,
                            Mana::Black,
                            Mana::Red,
                            Mana::Green,
                        ]);
                    }
                    Effect::AddManaCommanderIdentity { .. } => {
                        colors.extend(commander_colors(simulation));
                    }
                    _ => {}
                }
            }
        }
        if let Some(Effect::SelfEntry {
            replacement: crate::ir::EntryReplacement::AlwaysTapped,
        }) = ability.effects.first()
        {
            enters_tapped = true;
        }
        if let Some(Effect::SelfEntry {
            replacement: crate::ir::EntryReplacement::TappedUnless { condition },
        }) = ability.effects.first()
        {
            enters_tapped |= !simulation
                .state
                .entry_condition_matches(controller, condition)?;
        }
        if let Some(Effect::SelfEntry {
            replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { amount },
        }) = ability.effects.first()
        {
            let player = simulation.state.player(controller)?;
            enters_tapped |= player.life_payments_prohibited || player.life <= i32::from(*amount);
        }
    }
    Ok((colors, enters_tapped))
}

fn choose_search_card(
    simulation: &Simulation,
    controller: PlayerId,
    effect: &Effect,
) -> Result<LibrarySearchChoice> {
    let Effect::SearchLibraryPut {
        filter, maximum, ..
    } = effect
    else {
        bail!("library choice requires a search effect");
    };
    let mut desired_cost = Vec::new();
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(controller) {
        desired_cost.extend(&simulation.definitions[&simulation.commander].mana_cost);
    }
    for card in simulation.state.cards_in(Zone::Hand(controller)) {
        if is_castable_card(&simulation.definitions[card]) {
            desired_cost.extend(&simulation.definitions[card].mana_cost);
        }
    }
    let pool = &simulation.state.player(controller)?.mana_pool;
    let mut ranked = Vec::new();
    for card in simulation.state.cards_in(Zone::Library(controller)) {
        let definition = simulation
            .definitions
            .get(card)
            .context("missing library definition")?;
        if !filter.matches(definition) {
            continue;
        }
        let (colors, enters_tapped) = land_mana_profile(simulation, controller, definition)?;
        let needed = desired_cost
            .iter()
            .filter(|symbol| {
                game_mana(**symbol).is_some_and(|mana| {
                    colors.contains(&mana) && pool.get(&mana).copied().unwrap_or_default() == 0
                })
            })
            .count();
        ranked.push((
            *card,
            (!enters_tapped, !colors.is_empty(), needed, colors.len()),
        ));
    }
    ranked.sort_by_key(|candidate| std::cmp::Reverse(candidate.1));
    let mut selected: Vec<CardInstanceId> = ranked
        .iter()
        .take(*maximum)
        .map(|(card, _)| *card)
        .collect();
    // Oracle: the first found card may be any matching card (one alternative per name).
    if *maximum >= 1
        && let Some(&first) = selected.first()
    {
        let rest: Vec<CardInstanceId> = ranked.iter().map(|(card, _)| *card).collect();
        if let Some(chosen) = choose_by_name(
            oracle::DecisionKind::Search,
            first,
            &rest,
            |card| simulation.definitions[card].name.clone(),
            Some(ORACLE_SEARCH_ALTERNATIVES),
        ) && chosen != first
        {
            selected.retain(|card| *card != chosen);
            selected[0] = chosen;
        }
    }
    Ok(LibrarySearchChoice::Select(selected))
}

/// Rings of Brighthearth's copies the goldfish pays for (see `is_cube_rings_part` for the
/// card). "Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you
/// do, copy that ability." One trigger per Rings the goldfish controls with its abilities
/// (`brighthearth_rings`); each is put on the stack above the activated ability and resolves
/// first, so a paid copy resolves before the original. The goldfish pays only for:
///
/// - a fetch-land search (`activate_available_searches`): the copy is the same "search for a
///   land card, put it onto the battlefield, then shuffle" with the same controller, resolved
///   before the original with its own search choice (`choose_search_card`). Paid only when the
///   library holds more matching cards than searches already pending for them (so the copy
///   and the original each find a land) and the payment keeps this turn's best play: the
///   highest mana value castable card (commander included) affordable before paying is still
///   affordable after it (`best_affordable_mana_value`, the new lands not counted);
/// - Aggravated Assault (`activate_aggravated_assault`): the copy untaps every creature the
///   goldfish controls and adds one more additional combat and main phase, exactly as the
///   original does. Paid whenever the {2} can be paid.
///
/// Every other activation's copy is declined (always legal: copying an equip, crew, tutor,
/// untap, or token activation is not modeled as a choice). The {2} is paid with mana abilities
/// like any goldfish payment (`pay_generic_mana`); their triggers resolve first.
fn brighthearth_rings(simulation: &Simulation) -> Result<usize> {
    let mut count = 0;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller == GOLDFISH_PLAYER
            && !object.abilities_removed
            && crate::ir::is_rings_of_brighthearth_card(&simulation.definitions[card])
        {
            count += 1;
        }
    }
    Ok(count)
}

/// The highest mana value among the castable cards the goldfish could pay for right now (the
/// commander in the command zone, cards in hand, and cards playable from exile), 0 if none.
fn best_affordable_mana_value(simulation: &Simulation) -> Result<u32> {
    let mut candidates = Vec::new();
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(GOLDFISH_PLAYER)
        && is_nonland_permanent(&simulation.definitions[&simulation.commander])
    {
        candidates.push(simulation.commander);
    }
    for card in playable_cards(simulation)? {
        if is_castable_card(&simulation.definitions[&card]) {
            candidates.push(card);
        }
    }
    let mut best = 0;
    for card in candidates {
        let cost = simulation.state.casting_cost(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        if plan_spell_mana_sources(simulation, card, &cost.symbols, cost.additional_generic)?
            .is_some()
        {
            best = best.max(mana_value(&simulation.definitions[&card].mana_cost)?);
        }
    }
    Ok(best)
}

/// Pay `cost` (generic mana) from the pool and the goldfish's mana sources
/// (`plan_mana_sources`), resolving the mana abilities' triggers as they happen. Returns
/// `Ok(false)` with nothing changed if it can't be planned or, before combat, the plan would
/// tap a creature that could still attack. The pending stack is set aside during payment, so
/// only the payment's own triggers resolve.
fn pay_generic_mana(simulation: &mut Simulation, cost: &[ManaSymbol]) -> Result<bool> {
    let Some(plan) = plan_mana_sources(simulation, cost, 0)? else {
        return Ok(false);
    };
    for (mana_source, _) in &plan {
        if could_still_attack(simulation, *mana_source)? {
            return Ok(false);
        }
    }
    let mut next = simulation.clone();
    let pending = std::mem::take(&mut next.ability_stack);
    for (mana_source, mana_ability) in plan {
        if !pay_mana_activation_cost(&mut next, mana_source, &mana_ability.cost)? {
            bail!("validated payment plan became unpayable");
        }
        execute_mana_ability(&mut next, mana_source, &mana_ability, Some(cost))?;
        check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(&mut next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            next.ability_stack = pending;
            *simulation = next;
            return Ok(true);
        }
    }
    pay_cost(&mut next.state, cost, 0, false)?;
    next.ability_stack = pending;
    next.state.validate_invariants()?;
    *simulation = next;
    Ok(true)
}

const RINGS_COPY_COST: [ManaSymbol; 1] = [ManaSymbol::Generic(2)];

/// Rings of Brighthearth's triggers for a fetch-land search just activated (its pending
/// ability is on the stack): for each Rings, pay {2} and put a copy of the search on top of the
/// stack when the policy (`brighthearth_rings`) says so.
fn copy_search_with_rings(simulation: &mut Simulation, effects: &[Effect]) -> Result<()> {
    let [Effect::SearchLibraryPut { filter, .. }] = effects else {
        return Ok(());
    };
    for _ in 0..brighthearth_rings(simulation)? {
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
        let pending_searches = simulation
            .ability_stack
            .iter()
            .filter(|pending| pending.effects == effects)
            .count();
        let matches = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .iter()
            .filter(|card| filter.matches(&simulation.definitions[card]))
            .count();
        if matches <= pending_searches {
            return Ok(());
        }
        let best = best_affordable_mana_value(simulation)?;
        let mut next = simulation.clone();
        if !pay_generic_mana(&mut next, &RINGS_COPY_COST)? {
            return Ok(());
        }
        let policy = !(next.outcome == GoldfishOutcome::TurnLimit
            && best_affordable_mana_value(&next)? < best);
        // Oracle (`DecisionKind::Force`): pay a copy the policy declines, or decline one it pays.
        let pay = oracle_yes_no(oracle::DecisionKind::Force, policy, || {
            "rings-copy fetch".to_owned()
        });
        if !pay {
            apply_oracle_resample(&mut simulation.state)?;
            return Ok(());
        }
        apply_oracle_resample(&mut next.state)?;
        let original = next
            .ability_stack
            .iter()
            .rev()
            .find(|pending| pending.effects == effects)
            .context("copied search is not pending")?
            .clone();
        next.ability_stack.push(original);
        #[cfg(test)]
        {
            next.rings_copies += 1;
        }
        *simulation = next;
    }
    Ok(())
}

fn activate_available_searches(simulation: &mut Simulation) -> Result<()> {
    for source in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let indices: Vec<_> = simulation.definitions[&source]
            .abilities
            .iter()
            .enumerate()
            .filter(|(_, ability)| supported_search_activation(ability))
            .map(|(index, _)| index)
            .collect();
        for index in indices {
            if !can_activate_search(simulation, source, index, GOLDFISH_PLAYER)? {
                continue;
            }
            let effect = &simulation.definitions[&source].abilities[index].effects[0];
            // Only a check that the search finds something: suspended, so oracle mode records
            // no phantom Search decision (the real one is recorded on resolution).
            let choice =
                oracle::suspended(|| choose_search_card(simulation, GOLDFISH_PLAYER, effect))?;
            if matches!(&choice, LibrarySearchChoice::Select(cards) if cards.is_empty())
                || simulation.state.player(GOLDFISH_PLAYER)?.life <= 1
            {
                continue;
            }
            // Oracle (`DecisionKind::Timing`): hold the fetch for the rest of this main phase.
            if oracle::active() {
                let key = format!("hold-fetch {source:?}#{index}");
                if oracle::named_skipped(&key) {
                    continue;
                }
                let crack = oracle_yes_no(oracle::DecisionKind::Timing, true, || {
                    format!("crack {}", simulation.definitions[&source].name)
                });
                apply_oracle_resample(&mut simulation.state)?;
                if !crack {
                    oracle::skip_named(key);
                    continue;
                }
            }
            activate_search(simulation, source, index, GOLDFISH_PLAYER)?;
            let effects = simulation.definitions[&source].abilities[index]
                .effects
                .clone();
            copy_search_with_rings(simulation, &effects)?;
            while !simulation.ability_stack.is_empty()
                && simulation.outcome == GoldfishOutcome::TurnLimit
            {
                let pending = simulation.ability_stack.last().expect("stack is not empty");
                let choice = if let Some(effect @ Effect::SearchLibraryPut { .. }) =
                    pending.effects.first()
                {
                    choose_search_card(simulation, pending.controller, effect)?
                } else {
                    LibrarySearchChoice::FirstLegal
                };
                resolve_top_ability(simulation, choice, false)?;
            }
            break;
        }
    }
    Ok(())
}

fn activate_available_mana(simulation: &mut Simulation) -> Result<bool> {
    activate_available_searches(simulation)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(false);
    }
    let mut candidates = Vec::new();
    let mut order = cast_priority_order(simulation)?;
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(GOLDFISH_PLAYER) {
        // The commander first, after the few mana engines that are better cast before it.
        let mut first: Vec<_> = order
            .iter()
            .copied()
            .filter(|card| is_before_commander_card(&simulation.definitions[card]))
            .collect();
        order.retain(|card| !first.contains(card));
        first.push(simulation.commander);
        first.append(&mut order);
        order = first;
    }
    for card in order {
        let cost = simulation.state.casting_cost(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        candidates.push((card, cost.symbols, cost.additional_generic));
    }
    let mut planned = Vec::new();
    for (candidate, cost, tax) in candidates {
        let Some(plan) = plan_spell_mana_sources(simulation, candidate, &cost, tax)? else {
            continue;
        };
        planned.push((candidate, cost, plan, tax));
        if !oracle::active() {
            break;
        }
    }
    if oracle::active() && !planned.is_empty() {
        // Oracle Cast decision, before any mana is tapped: any plannable spell (one per name,
        // the policy's first) or hold casting for the rest of this main phase.
        if oracle::casts_held() {
            return Ok(false);
        }
        let mut options: Vec<(usize, String)> = Vec::new();
        for (index, (candidate, _, _, _)) in planned.iter().enumerate() {
            let name = simulation.definitions[candidate].name.clone();
            if options.iter().all(|(_, seen)| *seen != name) {
                options.push((index, name));
            }
        }
        let index = oracle::decide(oracle::DecisionKind::Cast, options.len() + 1, || {
            options
                .iter()
                .map(|(_, name)| name.clone())
                .chain(["hold".to_owned()])
                .collect()
        });
        apply_oracle_resample(&mut simulation.state)?;
        if index == options.len() {
            oracle::hold_casts();
            return Ok(false);
        }
        let (chosen, name) = options.swap_remove(index);
        oracle::set_cast_pick((index != 0).then_some(name));
        planned.swap(0, chosen);
        planned.truncate(1);
    }
    let Some((candidate, cost, plan, tax)) = planned.into_iter().next() else {
        return Ok(false);
    };
    let plan = oracle_payment(simulation, candidate, &cost, tax, plan)?;
    for (source, ability) in plan {
        if !pay_mana_activation_cost(simulation, source, &ability.cost)? {
            bail!("validated mana plan became unpayable");
        }
        execute_mana_ability(simulation, source, &ability, Some(&cost))?;
        check_player_defeat(simulation, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(simulation)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `CIC_PAY=old`: the planner order before Dec 26, 2026 (Lotus Petal and Urza's Saga in
/// battlefield order with the other sources), for A/B.
fn old_payment_order() -> bool {
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OLD.get_or_init(|| std::env::var("CIC_PAY").is_ok_and(|value| value == "old"))
}

fn sacrifices_for_mana(definition: &CardDefinition) -> bool {
    definition
        .abilities
        .iter()
        .any(|ability| ability.kind == AbilityKind::Mana && cost_contains_sacrifice(&ability.cost))
}

/// Oracle payment hook (`DecisionKind::Payment`) for the spell `activate_available_mana` pays
/// for: the planner's `plan`, or the plan that keeps one of its sources untapped
/// (`plan_mana_sources_excluding`), one per distinct source name, at most
/// `PAYMENT_ALTERNATIVES`, skipping alternatives that tap the same sources.
fn oracle_payment(
    simulation: &mut Simulation,
    card: CardInstanceId,
    cost: &[ManaSymbol],
    tax: u32,
    plan: Vec<(CardInstanceId, Ability)>,
) -> Result<Vec<(CardInstanceId, Ability)>> {
    if !oracle::active() || plan.is_empty() {
        return Ok(plan);
    }
    let restricted = spell_may_spend_restricted_mana(&simulation.definitions[&card]);
    let sources = |plan: &[(CardInstanceId, Ability)]| {
        let mut sources: Vec<CardInstanceId> = plan.iter().map(|(source, _)| *source).collect();
        sources.sort();
        sources
    };
    let mut seen_plans = vec![sources(&plan)];
    let mut seen_names: Vec<String> = Vec::new();
    let mut options: Vec<(String, Vec<(CardInstanceId, Ability)>)> = Vec::new();
    for (source, _) in &plan {
        let name = simulation.definitions[source].name.clone();
        if seen_names.contains(&name) || options.len() >= PAYMENT_ALTERNATIVES {
            continue;
        }
        seen_names.push(name.clone());
        let Some(alternative) =
            plan_mana_sources_excluding(simulation, cost, tax, Some(*source), restricted)?
        else {
            continue;
        };
        let used = sources(&alternative);
        if seen_plans.contains(&used) {
            continue;
        }
        seen_plans.push(used);
        options.push((format!("keep {name} untapped"), alternative));
    }
    let index = oracle::decide(oracle::DecisionKind::Payment, options.len() + 1, || {
        std::iter::once("planner payment".to_owned())
            .chain(options.iter().map(|(label, _)| label.clone()))
            .collect()
    });
    apply_oracle_resample(&mut simulation.state)?;
    Ok(if index == 0 {
        plan
    } else {
        options.swap_remove(index - 1).1
    })
}

/// Plan a non-spell cost (an activation): restricted (Powerstone) mana is never planned.
fn plan_mana_sources(
    simulation: &Simulation,
    cost: &[ManaSymbol],
    tax: u32,
) -> Result<Option<Vec<(CardInstanceId, Ability)>>> {
    plan_mana_sources_excluding(simulation, cost, tax, None, false)
}

/// Plan casting `card`: restricted (Powerstone) mana in the pool and restricted mana abilities
/// count only if the spell is an artifact (`spell_may_spend_restricted_mana`).
fn plan_spell_mana_sources(
    simulation: &Simulation,
    card: CardInstanceId,
    cost: &[ManaSymbol],
    tax: u32,
) -> Result<Option<Vec<(CardInstanceId, Ability)>>> {
    plan_mana_sources_excluding(
        simulation,
        cost,
        tax,
        None,
        spell_may_spend_restricted_mana(&simulation.definitions[&card]),
    )
}

/// `plan_mana_sources` that never taps `excluded` (a source whose own `{T}` is part of the
/// cost being paid, such as Inventors' Fair's tutor).
fn plan_mana_sources_excluding(
    simulation: &Simulation,
    cost: &[ManaSymbol],
    tax: u32,
    excluded: Option<CardInstanceId>,
    restricted: bool,
) -> Result<Option<Vec<(CardInstanceId, Ability)>>> {
    // Hybrid {G/W}: plan the first single-color reading the sources can pay (green first);
    // `pay_cost` then pays the hybrid symbols from whatever green or white the plan made.
    if cost.contains(&ManaSymbol::HybridGreenWhite) {
        for reading in hybrid_readings(cost) {
            if let Some(plan) =
                plan_mana_sources_excluding(simulation, &reading, tax, excluded, restricted)?
            {
                return Ok(Some(plan));
            }
        }
        return Ok(None);
    }
    let mut pool = spendable_pool(simulation.state.player(GOLDFISH_PLAYER)?, restricted)?;
    if mana_pool_can_pay(&pool, cost, tax)? {
        return Ok(Some(Vec::new()));
    }
    let mut remaining_life = simulation.state.player(GOLDFISH_PLAYER)?.life;
    let mut plan = Vec::new();
    // Treasures are used up when they make mana, so every renewable source is planned first;
    // before combat, creatures that could still attack this turn (Bello's animated mana rocks)
    // are planned after everything else, so a land or Treasure pays before an attacker loses
    // its attack (a stable sort keeps battlefield order otherwise).
    let mut cards = simulation.state.cards_in(Zone::Battlefield).to_vec();
    let mut attack_capable = BTreeSet::new();
    for card in &cards {
        if could_still_attack(simulation, *card)? {
            attack_capable.insert(*card);
        }
    }
    // Like Treasures, a sacrifice-for-mana source (Lotus Petal) is used up, and Urza's Saga
    // taps for its Constructs too, so both are planned after the other renewable sources
    // (paired fresh seeds 20001..40000: −0.0061 ± 0.0009 turns per game; `CIC_PAY=old`
    // restores the previous order).
    let new_order = !old_payment_order();
    cards.sort_by_key(|card| {
        let definition = &simulation.definitions[card];
        (
            attack_capable.contains(card),
            is_treasure(simulation, *card),
            new_order && sacrifices_for_mana(definition),
            new_order && etali_saga::is_urzas_saga(definition),
        )
    });
    // Lethal holdback: when the creatures that would attack right now already kill every
    // opponent, none of them is tapped for mana (the game ends in this combat, so mana they
    // would add cannot matter more than keeping the kill).
    let hold_attackers = !attack_capable.is_empty() && attack_would_be_lethal(simulation)?;
    for card in cards {
        if Some(card) == excluded
            || (hold_attackers && attack_capable.contains(&card))
            || !tap_symbol_available(simulation, card, GOLDFISH_PLAYER)?
        {
            continue;
        }
        let definition = &simulation.definitions[&card];
        let abilities = battlefield_mana_abilities(simulation, card)?;
        let mut best = None;
        for candidate in &abilities {
            if supported_mana_ability(candidate)
                && (restricted || !adds_restricted_mana(candidate))
                && activation_condition_holds(
                    simulation,
                    card,
                    candidate.activation_condition.as_ref(),
                )?
                && mana_ability_has_legal_choice(simulation, candidate)
            {
                let life_payment = activation_life_payment(&candidate.cost);
                if (life_payment > 0
                    && (remaining_life < life_payment
                        || simulation
                            .state
                            .player(GOLDFISH_PLAYER)?
                            .life_payments_prohibited))
                    || (cost_contains_sacrifice(&candidate.cost)
                        && simulation.state.prohibited_sacrifices.contains(&card))
                {
                    continue;
                }
                let mut candidate_pool = pool.clone();
                let mut produced = false;
                for effect in &candidate.effects {
                    produced |= add_estimated_mana(simulation, effect, cost, &mut candidate_pool)?;
                }
                if !produced {
                    continue;
                }
                let colorless_gained = candidate_pool
                    .get(&Mana::Colorless)
                    .copied()
                    .unwrap_or_default()
                    > pool.get(&Mana::Colorless).copied().unwrap_or_default();
                for (mana, amount) in
                    tap_trigger_mana(simulation, card, candidate, true, colorless_gained)?
                {
                    let entry = candidate_pool.entry(mana).or_default();
                    *entry = entry.checked_add(amount).context("planned mana overflow")?;
                }
                let life_delta = mana_activation_life_delta(definition, candidate)?;
                let score = (
                    satisfied_colored_symbols(cost, &candidate_pool),
                    mana_pool_can_pay(&candidate_pool, cost, tax)?,
                    life_delta,
                    candidate_pool
                        .values()
                        .map(|amount| u64::from(*amount))
                        .sum::<u64>(),
                );
                if best.as_ref().is_none_or(
                    |(best_score, _, _): &(_, &Ability, BTreeMap<Mana, u32>)| score > *best_score,
                ) {
                    best = Some((score, candidate, candidate_pool));
                }
            }
        }
        if let Some((score, candidate, candidate_pool)) = best {
            remaining_life = remaining_life
                .checked_add(score.2)
                .context("planned life overflow")?;
            pool = candidate_pool;
            plan.push((card, candidate.clone()));
        }
        if mana_pool_can_pay(&pool, cost, tax)? {
            return Ok(Some(plan));
        }
    }
    Ok(None)
}

/// Activation policy: before combat, a non-mana `{T}` ability is not activated on a source that
/// could still attack and draws a card when it deals combat damage (Bello's animated
/// artifacts). Attacking yields that card plus its damage, which dominates every `{T}` mode the
/// goldfish uses (a Goat token, an expendable-token draw or return, an untap, a tutor), so
/// the source attacks instead. Mana abilities are unaffected (mana planning only taps such
/// sources last, `plan_mana_sources_excluding`).
fn attack_outvalues_tap_activation(
    simulation: &Simulation,
    source: CardInstanceId,
    cost: &Cost,
) -> Result<bool> {
    fn taps_source(cost: &Cost) -> bool {
        matches!(cost, Cost::TapSource)
            || matches!(cost, Cost::Composite(costs) if costs.iter().any(taps_source))
    }
    Ok(taps_source(cost)
        && could_still_attack(simulation, source)?
        && (dynamic_characteristics(simulation, source)?.combat_damage_draw > 0
            || attack_would_be_lethal(simulation)?))
}

/// Whether declaring attackers now would kill every living opponent: the creatures
/// `combat_phase` would declare (untapped goldfish creatures, not summoning sick unless they
/// have haste) with their current characteristics, assigned by the same
/// `assign_attack_targets`, each opponent dying at 0 life or 21 commander damage. Goldfish
/// opponents never block. Only in the goldfish's precombat main phase.
fn attack_would_be_lethal(simulation: &Simulation) -> Result<bool> {
    if simulation.living_opponents.is_empty() {
        return Ok(false);
    }
    Ok(attack_kills(simulation)?.len() == simulation.living_opponents.len())
}

/// The opponents an attack declared now (the goldfish's precombat main phase, every creature
/// that could attack, `assign_attack_targets`) would eliminate: by life, commander damage, or
/// poison (Etali, Primal Sickness, `etali_saga::is_poison_attacker`).
fn attack_kills(simulation: &Simulation) -> Result<BTreeSet<PlayerId>> {
    let mut killed = BTreeSet::new();
    if simulation.living_opponents.is_empty()
        || simulation.state.turn.active_player != GOLDFISH_PLAYER
        || simulation.state.turn.phase != Phase::PrecombatMain
    {
        return Ok(killed);
    }
    let mut attackers = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if object.controller == GOLDFISH_PLAYER
            && characteristics.card_types.contains(&CardType::Creature)
            && !object.tapped
            && (!object.summoning_sick || characteristics.haste)
        {
            attackers.push((*card, characteristics));
        }
    }
    if attackers.is_empty() {
        return Ok(killed);
    }
    let targets = assign_attack_targets(simulation, &attackers)?;
    let mut damage: BTreeMap<PlayerId, i64> = BTreeMap::new();
    let mut commander_damage: BTreeMap<PlayerId, u64> = BTreeMap::new();
    let mut poison: BTreeMap<PlayerId, u64> = BTreeMap::new();
    for ((card, characteristics), target) in attackers.iter().zip(targets) {
        let dealt = i64::from(characteristics.power.max(0));
        *damage.entry(target).or_default() += dealt;
        if *card == simulation.commander {
            *commander_damage.entry(target).or_default() += dealt as u64;
        }
        if etali_saga::is_poison_attacker(simulation, *card) {
            *poison.entry(target).or_default() += dealt as u64;
        }
    }
    for opponent in &simulation.living_opponents {
        let player = simulation.state.player(*opponent)?;
        let life = i64::from(player.life);
        let commander = u64::from(
            simulation
                .commander_damage
                .get(opponent)
                .copied()
                .unwrap_or_default(),
        ) + commander_damage.get(opponent).copied().unwrap_or_default();
        let poisoned = u64::from(player.poison) + poison.get(opponent).copied().unwrap_or_default();
        if life - damage.get(opponent).copied().unwrap_or_default() <= 0
            || commander >= 21
            || poisoned >= u64::from(POISON_LIMIT)
        {
            killed.insert(*opponent);
        }
    }
    Ok(killed)
}

/// Ten or more poison counters: the player loses (CR 104.3d).
const POISON_LIMIT: u32 = 10;

/// Hanweir Battlements' "{R},{T}: Target creature gains haste until end of turn." Policy:
/// activated in the goldfish's precombat main phase only when it turns a non-lethal attack
/// into one that kills every opponent (`attack_would_be_lethal`, checked on the state after
/// paying and resolving). Targets are untapped summoning-sick goldfish creatures without
/// haste and with positive power (opponents control no creatures), in battlefield order; the
/// first that makes the attack lethal is chosen. The {R} is planned without Hanweir itself,
/// and the planner holds back the attackers only once the attack is already lethal, so the
/// lethal check after payment is what decides. Returns whether it was activated.
fn activate_hanweir_haste_for_lethal(simulation: &mut Simulation) -> Result<bool> {
    activate_hanweir_haste(simulation, false)
}

/// Oracle-only forcing option for Hanweir Battlements' haste (`DecisionKind::Gate`
/// "force hanweir-haste"): when the policy declines because the attack would not be lethal,
/// offer haste anyway on the highest-power eligible creature. Once declined it is not offered
/// again this main phase. Never runs outside oracle mode.
fn oracle_force_hanweir_haste(simulation: &mut Simulation) -> Result<bool> {
    const NAME: &str = "force-hanweir-haste";
    if !oracle::active() || oracle::gate_skipped(NAME) {
        return Ok(false);
    }
    let mut probe = simulation.clone();
    if !oracle::suspended(|| activate_hanweir_haste(&mut probe, true))? {
        return Ok(false);
    }
    let force = oracle::decide(oracle::DecisionKind::Gate, 2, || {
        vec![format!("decline {NAME}"), NAME.to_owned()]
    }) == 1;
    apply_oracle_resample(&mut simulation.state)?;
    if !force {
        oracle::skip_gate(NAME);
        return Ok(false);
    }
    activate_hanweir_haste(simulation, true)
}

/// Hanweir haste: for lethal (the policy), or `force`d on the highest-power target.
fn activate_hanweir_haste(simulation: &mut Simulation, force: bool) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || simulation.state.turn.phase != Phase::PrecombatMain
        || simulation.living_opponents.is_empty()
    {
        return Ok(false);
    }
    let mut sources = Vec::new();
    let mut targets = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != GOLDFISH_PLAYER {
            continue;
        }
        let definition = &simulation.definitions[card];
        if crate::ir::is_hanweir_battlements_card(definition)
            && !object.abilities_removed
            && definition
                .abilities
                .iter()
                .any(crate::ir::is_hanweir_haste_ability)
        {
            sources.push(*card);
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && !object.tapped
            && object.summoning_sick
            && !characteristics.haste
            && characteristics.power > 0
        {
            targets.push(*card);
        }
    }
    if targets.is_empty() || attack_would_be_lethal(simulation)? {
        return Ok(false);
    }
    if force {
        let mut powered = Vec::new();
        for target in &targets {
            powered.push((
                std::cmp::Reverse(dynamic_characteristics(simulation, *target)?.power),
                *target,
            ));
        }
        powered.sort();
        targets = powered.into_iter().map(|(_, target)| target).collect();
    }
    let cost = [ManaSymbol::Red];
    for source in sources {
        if !tap_symbol_available(simulation, source, GOLDFISH_PLAYER)? {
            continue;
        }
        let Some(plan) = plan_mana_sources_excluding(simulation, &cost, 0, Some(source), false)?
        else {
            continue;
        };
        for target in &targets {
            let mut next = simulation.clone();
            let mut ended = false;
            for (mana_source, mana_ability) in &plan {
                if !pay_mana_activation_cost(&mut next, *mana_source, &mana_ability.cost)? {
                    bail!("validated haste mana plan became unpayable");
                }
                execute_mana_ability(&mut next, *mana_source, mana_ability, Some(&cost))?;
                check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
                resolve_pending_abilities(&mut next)?;
                if next.outcome != GoldfishOutcome::TurnLimit {
                    ended = true;
                    break;
                }
            }
            if ended {
                continue;
            }
            pay_cost(&mut next.state, &cost, 0, false)?;
            if !tap_permanent(&mut next, source)? {
                bail!("Hanweir Battlements was already tapped");
            }
            resolve_pending_abilities(&mut next)?;
            if next.outcome != GoldfishOutcome::TurnLimit
                || next.state.zone_of(*target)? != Zone::Battlefield
            {
                continue;
            }
            next.state
                .grant_keyword_until_end_of_turn(*target, Keyword::Haste)?;
            if force || attack_would_be_lethal(&next)? {
                next.state.validate_invariants()?;
                *simulation = next;
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether `card` is an untapped goldfish creature with positive power that could still be
/// declared as an attacker this turn (the goldfish's precombat main phase only).
fn could_still_attack(simulation: &Simulation, card: CardInstanceId) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || simulation.state.turn.phase != Phase::PrecombatMain
    {
        return Ok(false);
    }
    let object = simulation.state.object(card)?;
    if object.controller != GOLDFISH_PLAYER || object.tapped {
        return Ok(false);
    }
    let characteristics = dynamic_characteristics(simulation, card)?;
    Ok(characteristics.card_types.contains(&CardType::Creature)
        && characteristics.power > 0
        && (!object.summoning_sick || characteristics.haste))
}

/// The abilities a battlefield card has for the goldfish's mana planning: its own, then the
/// Forest's intrinsic "{T}: Add {G}." (`ir::forest_mana_ability`) if it is a land (current
/// characteristics) while any permanent with Yavimaya, Cradle of Growth's
/// `AllLandsHaveBasicLandType { Forest }` is on the battlefield with its abilities (any
/// controller), unless the land already has that exact ability (XMage `containsRule`; once
/// however many Yavimayas). Yavimaya itself, a land, taps for {G} this way.
fn battlefield_mana_abilities(
    simulation: &Simulation,
    card: CardInstanceId,
) -> Result<Vec<Ability>> {
    let mut abilities = simulation.definitions[&card].abilities.clone();
    abilities.extend(etali_saga::gained_mana_abilities(simulation, card)?);
    let forest = crate::ir::forest_mana_ability();
    if abilities.contains(&forest)
        || !all_lands_are_forests(simulation)?
        || !dynamic_characteristics(simulation, card)?
            .card_types
            .contains(&CardType::Land)
    {
        return Ok(abilities);
    }
    abilities.push(forest);
    Ok(abilities)
}

/// Whether a permanent with `AllLandsHaveBasicLandType { Forest }` (Yavimaya) is on the
/// battlefield with its abilities, so every land is a Forest.
fn all_lands_are_forests(simulation: &Simulation) -> Result<bool> {
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.abilities_removed {
            continue;
        }
        if simulation.definitions[card]
            .abilities
            .iter()
            .any(crate::ir::is_all_lands_forest_ability)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `TokenDefinition::treasure().card_definition()`, built once: `is_treasure` runs as a sort
/// key inside mana planning, and building the definition allocates.
fn treasure_definition() -> &'static CardDefinition {
    static TREASURE: std::sync::LazyLock<CardDefinition> =
        std::sync::LazyLock::new(|| crate::ir::TokenDefinition::treasure().card_definition());
    &TREASURE
}

/// Whether a battlefield object is a Treasure token (`TokenDefinition::treasure`).
fn is_treasure(simulation: &Simulation, card: CardInstanceId) -> bool {
    simulation.state.is_token(card)
        && simulation.definitions.get(&card) == Some(treasure_definition())
}

/// Whether a permanent the goldfish controls grants its lands "{T}: Create a Treasure token"
/// (Bootleggers' Stash) right now: on the battlefield with its abilities.
fn lands_make_treasure(simulation: &Simulation) -> Result<bool> {
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != GOLDFISH_PLAYER || object.abilities_removed {
            continue;
        }
        if simulation.definitions[card]
            .abilities
            .iter()
            .any(|ability| {
                ability.kind == AbilityKind::Static
                    && ability.effects.iter().any(|effect| {
                        matches!(effect, Effect::GrantAbilityToControlledLands { ability }
                        if crate::ir::is_land_treasure_ability(ability))
                    })
            })
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Goldfish policy for the granted "{T}: Create a Treasure token" (Bootleggers' Stash): once
/// the goldfish's own postcombat main phase is over (nothing more can be cast or activated,
/// so any land still untapped would make mana nobody uses this turn), every untapped land it
/// controls whose `{T}` is available (not summoning sick as a creature, abilities not
/// removed, not named by a Pithing Needle effect) taps to create a Treasure. Lands untap in
/// the next untap step, so this never costs mana the goldfish could use; each Treasure banks
/// one mana of any color for a later turn and counts as an artifact. Lands never make
/// Treasures earlier in the turn (their mana may still pay for a spell) or during opponents'
/// turns (the goldfish takes no actions then). Treasures are spent last
/// (`plan_mana_sources_excluding`), so they accumulate until a cost needs them.
fn bank_idle_lands_as_treasure(simulation: &mut Simulation) -> Result<()> {
    if !lands_make_treasure(simulation)? {
        return Ok(());
    }
    for land in controlled_lands(simulation)? {
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        // The Stash may have left (a tap trigger) since the last land.
        if !lands_make_treasure(simulation)?
            || !tap_symbol_available(simulation, land, GOLDFISH_PLAYER)?
            || simulation
                .state
                .prohibited_activated_names
                .contains(&simulation.definitions[&land].name)
        {
            continue;
        }
        let mut next = simulation.clone();
        if !tap_permanent(&mut next, land)? {
            continue;
        }
        // Tap triggers go on the stack above the activated ability and resolve first.
        resolve_pending_abilities(&mut next)?;
        if next.outcome == GoldfishOutcome::TurnLimit
            && !next.state.player(GOLDFISH_PLAYER)?.eliminated
        {
            let before = battlefield_objects(&next)?;
            let token = crate::ir::TokenDefinition::treasure();
            let created = next
                .state
                .create_token(token.name.clone(), GOLDFISH_PLAYER)?;
            Arc::make_mut(&mut next.definitions).insert(created, token.card_definition());
            next.state.apply_token_entry_animations(
                created,
                &token.card_definition(),
                &next.definitions,
            )?;
            queue_entry_triggers(&mut next, &before)?;
            resolve_pending_abilities(&mut next)?;
        }
        next.state.validate_invariants()?;
        #[cfg(test)]
        {
            next.policy_activations += 1;
        }
        *simulation = next;
    }
    Ok(())
}

fn satisfied_colored_symbols(cost: &[ManaSymbol], pool: &BTreeMap<Mana, u32>) -> usize {
    [
        Mana::White,
        Mana::Blue,
        Mana::Black,
        Mana::Red,
        Mana::Green,
        Mana::Colorless,
    ]
    .iter()
    .map(|mana| {
        let required = cost
            .iter()
            .filter(|symbol| game_mana(**symbol) == Some(*mana))
            .count();
        required.min(pool.get(mana).copied().unwrap_or_default() as usize)
    })
    .sum()
}

fn mana_activation_life_delta(definition: &CardDefinition, ability: &Ability) -> Result<i32> {
    let mut delta = -activation_life_payment(&ability.cost);
    let tap_effects = definition.abilities.iter().filter(|ability| {
        ability.kind == AbilityKind::Triggered
            && ability.trigger.as_ref().is_some_and(|trigger| {
                trigger.event == TriggerEvent::PermanentTapped && trigger.condition.is_none()
            })
    });
    for effect in ability
        .effects
        .iter()
        .chain(tap_effects.flat_map(|ability| &ability.effects))
    {
        let change = match effect {
            Effect::ChangeLife {
                player: AffectedPlayer::Controller,
                amount,
            } => i32::from(*amount),
            Effect::DealDamage {
                player: AffectedPlayer::Controller,
                amount,
            } => -i32::from(*amount),
            _ => 0,
        };
        delta = delta.checked_add(change).context("planned life overflow")?;
    }
    Ok(delta)
}

fn activation_life_payment(cost: &Cost) -> i32 {
    match cost {
        Cost::PayLife(amount) => i32::from(*amount),
        Cost::Composite(costs) => costs.iter().map(activation_life_payment).sum(),
        _ => 0,
    }
}

fn add_estimated_mana(
    simulation: &Simulation,
    effect: &Effect,
    cost: &[ManaSymbol],
    pool: &mut BTreeMap<Mana, u32>,
) -> Result<bool> {
    let (mana, amount) = match effect {
        Effect::AddMana { mana, amount } => (
            game_mana(*mana).context("generic mana cannot be produced directly")?,
            u32::from(*amount),
        ),
        Effect::AddManaAnyColor { amount } => (
            choose_mana_for_cost(
                cost,
                pool,
                &[Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green],
            ),
            u32::from(*amount),
        ),
        Effect::AddManaChoice { choices, amount } => {
            let choices: Vec<_> = choices
                .iter()
                .filter_map(|choice| game_mana(*choice))
                .collect();
            (
                choose_mana_for_cost(cost, pool, &choices),
                u32::from(*amount),
            )
        }
        Effect::AddManaCommanderIdentity { amount } => (
            choose_mana_for_cost(cost, pool, &commander_colors(simulation)),
            u32::from(*amount),
        ),
        Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce => {
            let choices = other_lands_mana_types(simulation)?;
            if choices.is_empty() {
                return Ok(false);
            }
            (choose_mana_for_cost(cost, pool, &choices), 1)
        }
        // Only reached when the cost being planned may spend restricted mana (an artifact
        // spell), where it is equivalent to colorless mana.
        Effect::AddRestrictedMana {
            mana: ManaSymbol::Colorless,
            amount,
            ..
        } => (Mana::Colorless, u32::from(*amount)),
        _ => return Ok(false),
    };
    let current = pool.entry(mana).or_default();
    *current = current
        .checked_add(amount)
        .context("planned mana overflow")?;
    Ok(amount > 0)
}

/// Whether a cost taps its source (a `{T}` mana ability: XMage `hasTapCost`).
fn cost_taps_source(cost: &Cost) -> bool {
    matches!(cost, Cost::TapSource)
        || matches!(cost, Cost::Composite(costs) if costs.iter().any(cost_taps_source))
}

/// A card's colors from its mana cost (no color indicators are modeled), as the engine's
/// `definition_colors`.
fn definition_has_color(definition: &CardDefinition) -> bool {
    definition.mana_cost.iter().any(|symbol| {
        matches!(
            symbol,
            ManaSymbol::White
                | ManaSymbol::Blue
                | ManaSymbol::Black
                | ManaSymbol::Red
                | ManaSymbol::Green
                | ManaSymbol::PhyrexianGreen
                | ManaSymbol::HybridGreenWhite
        )
    })
}

/// The colors of a battlefield permanent: a token's recorded colors (`Simulation::
/// token_colors`; none recorded is colorless), a card's colors from its mana cost.
fn permanent_colors(simulation: &Simulation, card: CardInstanceId) -> Vec<crate::ir::Color> {
    use crate::ir::Color;
    if simulation.state.is_token(card) {
        return simulation
            .token_colors
            .get(&card)
            .cloned()
            .unwrap_or_default();
    }
    let mut colors = Vec::new();
    for symbol in &simulation.definitions[&card].mana_cost {
        let color = match symbol {
            ManaSymbol::White => Color::White,
            ManaSymbol::Blue => Color::Blue,
            ManaSymbol::Black => Color::Black,
            ManaSymbol::Red => Color::Red,
            ManaSymbol::Green | ManaSymbol::PhyrexianGreen => Color::Green,
            // Hybrid {G/W}: both green and white (CR 202.2d).
            ManaSymbol::HybridGreenWhite => {
                for color in [Color::Green, Color::White] {
                    if !colors.contains(&color) {
                        colors.push(color);
                    }
                }
                continue;
            }
            ManaSymbol::Colorless | ManaSymbol::Generic(_) | ManaSymbol::X => continue,
        };
        if !colors.contains(&color) {
            colors.push(color);
        }
    }
    colors
}

/// The number of colors among the battlefield permanents `controller` controls (XMage
/// `ColorsAmongControlledPermanentsCount.ALL_PERMANENTS`: the union of their colors).
fn colors_among_permanents(simulation: &Simulation, controller: PlayerId) -> Result<usize> {
    let mut colors = BTreeSet::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller == controller {
            colors.extend(
                permanent_colors(simulation, *card)
                    .into_iter()
                    .map(color_index),
            );
        }
    }
    Ok(colors.len())
}

/// Whether a battlefield permanent has no color (a token's colors are recorded when it is
/// created, `Simulation::token_colors`).
fn is_colorless_permanent(simulation: &Simulation, card: CardInstanceId) -> bool {
    if simulation.state.is_token(card) {
        return simulation
            .token_colors
            .get(&card)
            .is_none_or(|colors| colors.is_empty());
    }
    !definition_has_color(&simulation.definitions[&card])
}

/// The mana the triggered mana abilities add when `card` is tapped for mana by `ability`, given
/// whether that activation produced any mana at all and whether it produced colorless mana
/// (as the engine's `resolve_enchanted_tapped_for_mana` and `resolve_colorless_tap_triggers`):
///
/// - each Aura attached to the permanent (with abilities) adds its mana (Wild Growth: {G};
///   Utopia Sprawl: one mana of the color it chose; none chosen adds nothing), only if the
///   activation produced mana;
/// - each permanent the goldfish controls with Forsaken Monument's `{T}`-for-{C} trigger adds
///   {C}, once per activation, only if the activation produced colorless mana (restricted
///   colorless included, XMage `TappedForManaEvent` `getColorless() > 0`).
///
/// Only a `{T}` mana ability triggers either (`cost_taps_source`).
fn tap_trigger_mana(
    simulation: &Simulation,
    card: CardInstanceId,
    ability: &Ability,
    produced: bool,
    produced_colorless: bool,
) -> Result<Vec<(Mana, u32)>> {
    let mut added = Vec::new();
    if !cost_taps_source(&ability.cost) || !produced {
        return Ok(added);
    }
    // A source sacrificed as a cost (a Treasure token) no longer exists and carries no Aura.
    let object_id = simulation
        .state
        .contains_card(card)
        .then(|| simulation.state.card(card).map(|card| card.object_id))
        .transpose()?;
    for aura in simulation.state.cards_in(Zone::Battlefield) {
        let aura_object = simulation.state.object(*aura)?;
        if object_id.is_none()
            || aura_object.attached_to != object_id
            || aura_object.abilities_removed
        {
            continue;
        }
        for aura_ability in &simulation.definitions[aura].abilities {
            if aura_ability.trigger.as_ref().map(|trigger| trigger.event)
                != Some(TriggerEvent::EnchantedPermanentTappedForMana)
            {
                continue;
            }
            for effect in &aura_ability.effects {
                match effect {
                    Effect::AddManaToEnchantedPermanentController { mana, amount } => {
                        let mana = game_mana(*mana).context("aura mana has no color")?;
                        added.push((mana, u32::from(*amount)));
                    }
                    Effect::AddManaOfChosenColorToEnchantedPermanentController { amount } => {
                        if let Some(color) = aura_object.chosen_color {
                            added.push((mana_of_color(color), u32::from(*amount)));
                        }
                    }
                    _ => bail!("unsupported enchanted-permanent mana trigger effect"),
                }
            }
        }
    }
    if produced_colorless {
        for source in simulation.state.cards_in(Zone::Battlefield) {
            let source_object = simulation.state.object(*source)?;
            if source_object.controller != GOLDFISH_PLAYER || source_object.abilities_removed {
                continue;
            }
            for source_ability in &simulation.definitions[source].abilities {
                if source_ability.trigger.as_ref().map(|trigger| trigger.event)
                    == Some(TriggerEvent::YouTapPermanentForColorlessMana)
                {
                    for effect in &source_ability.effects {
                        let Effect::AddMana {
                            mana: ManaSymbol::Colorless,
                            amount,
                        } = effect
                        else {
                            bail!("unsupported colorless-tap trigger effect");
                        };
                        added.push((Mana::Colorless, u32::from(*amount)));
                    }
                }
            }
        }
    }
    Ok(added)
}

fn mana_of_color(color: crate::ir::Color) -> Mana {
    match color {
        crate::ir::Color::White => Mana::White,
        crate::ir::Color::Blue => Mana::Blue,
        crate::ir::Color::Black => Mana::Black,
        crate::ir::Color::Red => Mana::Red,
        crate::ir::Color::Green => Mana::Green,
    }
}

/// "Whenever you cast a colorless spell, you gain 2 life" (Forsaken Monument, one trigger per
/// source with abilities; resolved at once, nothing else can respond in a goldfish game).
fn resolve_colorless_cast_triggers(
    simulation: &mut Simulation,
    spell: CardInstanceId,
) -> Result<()> {
    if definition_has_color(&simulation.definitions[&spell]) {
        return Ok(());
    }
    let mut gain = 0i32;
    for source in simulation.state.cards_in(Zone::Battlefield) {
        let source_object = simulation.state.object(*source)?;
        if source_object.controller != GOLDFISH_PLAYER || source_object.abilities_removed {
            continue;
        }
        for ability in &simulation.definitions[source].abilities {
            if ability.trigger.as_ref().map(|trigger| trigger.event)
                == Some(TriggerEvent::YouCastColorlessSpell)
            {
                for effect in &ability.effects {
                    let Effect::ChangeLife {
                        player: AffectedPlayer::Controller,
                        amount,
                    } = effect
                    else {
                        bail!("unsupported colorless-cast trigger effect");
                    };
                    gain = gain
                        .checked_add(i32::from(*amount))
                        .context("life gain overflow")?;
                }
            }
        }
    }
    if gain > 0 {
        let player = simulation.state.player_mut(GOLDFISH_PLAYER)?;
        player.life = player
            .life
            .checked_add(gain)
            .context("life total overflow")?;
    }
    Ok(())
}

fn choose_mana_for_cost(cost: &[ManaSymbol], pool: &BTreeMap<Mana, u32>, choices: &[Mana]) -> Mana {
    for choice in choices {
        let required = cost
            .iter()
            .filter(|symbol| game_mana(**symbol) == Some(*choice))
            .count() as u32;
        if required > pool.get(choice).copied().unwrap_or_default() {
            return *choice;
        }
    }
    choices.first().copied().unwrap_or(Mana::Colorless)
}

fn supported_mana_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Mana
        && ability.trigger.is_none()
        && ability.targets.is_empty()
        && validate_mana_activation_cost(&ability.cost, "cost").is_ok()
        && ability
            .activation_condition
            .as_ref()
            .is_none_or(|condition| {
                validate_runtime_condition(condition, "activation_condition").is_ok()
            })
        && ability.effects.iter().all(|effect| {
            if matches!(effect, Effect::ChangeLife {
                player: AffectedPlayer::EachOpponent,
                amount,
            } if *amount < 0)
            {
                return false;
            }
            matches!(
                effect,
                Effect::AddMana { .. }
                    | Effect::AddManaAnyColor { .. }
                    | Effect::AddManaChoice { .. }
                    | Effect::AddManaCommanderIdentity { .. }
                    | Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce
                    | Effect::ChangeLife {
                        player: AffectedPlayer::Controller,
                        ..
                    }
                    | Effect::ChangeLife {
                        player: AffectedPlayer::EachOpponent,
                        ..
                    }
                    | Effect::DealDamage {
                        player: AffectedPlayer::Controller,
                        ..
                    }
                    | Effect::DrawCards { .. }
                    | Effect::AddCountersToSource { .. }
                    | Effect::AddRestrictedMana {
                        mana: ManaSymbol::Colorless,
                        restriction: crate::ir::ManaRestriction::NoNonartifactSpells,
                        ..
                    }
            )
        })
}

/// Whether an ability adds restricted (Powerstone) mana.
fn adds_restricted_mana(ability: &Ability) -> bool {
    ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::AddRestrictedMana { .. }))
}

/// Whether restricted (Powerstone) mana may help cast this card: it can't be spent to cast
/// nonartifact spells (XMage `PowerstoneTokenManaCondition` checks the spell's artifact type).
fn spell_may_spend_restricted_mana(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Artifact)
}

/// Whether `player` controls a creature whose current power is at least `power` (Ferocious),
/// from current characteristics (animation, counters), as XMage's `PowerPredicate` reads
/// current power.
fn controls_creature_with_power_at_least(
    simulation: &Simulation,
    player: PlayerId,
    power: u8,
) -> Result<bool> {
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller != player {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && characteristics.power >= i32::from(power)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether `player` controls at least `count` artifacts (Metalcraft), from current
/// characteristics, as XMage's `MetalcraftCondition` counts controlled artifact permanents.
fn controls_artifacts_at_least(
    simulation: &Simulation,
    player: PlayerId,
    count: u8,
) -> Result<bool> {
    let mut artifacts = 0usize;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller == player
            && dynamic_characteristics(simulation, *card)?
                .card_types
                .contains(&CardType::Artifact)
        {
            artifacts += 1;
        }
    }
    Ok(artifacts >= usize::from(count))
}

fn activation_condition_holds(
    simulation: &Simulation,
    source: CardInstanceId,
    condition: Option<&Condition>,
) -> Result<bool> {
    let Some(condition) = condition else {
        return Ok(true);
    };
    match condition {
        Condition::ActiveOpponentsAtLeast(count) => Ok(simulation
            .state
            .active_opponents(simulation.state.object(source)?.controller)?
            >= *count),
        Condition::YourTurn => Ok(simulation.state.turn.active_player == GOLDFISH_PLAYER),
        Condition::SourceOnBattlefield => {
            Ok(simulation.state.zone_of(source)? == Zone::Battlefield)
        }
        Condition::SourceTapped(tapped) => Ok(simulation.state.object(source)?.tapped == *tapped),
        // Current characteristics (animation, counters) of the source controller's
        // creatures, as XMage's `PowerPredicate` reads current power.
        Condition::ControlsCreatureWithPowerAtLeast(power) => {
            controls_creature_with_power_at_least(
                simulation,
                simulation.state.object(source)?.controller,
                *power,
            )
        }
        Condition::ControlsArtifactsAtLeast(count) => controls_artifacts_at_least(
            simulation,
            simulation.state.object(source)?.controller,
            *count,
        ),
        Condition::CommanderControlled => Ok(simulation.state.zone_of(simulation.commander)?
            == Zone::Battlefield
            && simulation.state.object(simulation.commander)?.controller == GOLDFISH_PLAYER),
        Condition::OpponentPresent => Ok(!simulation.living_opponents.is_empty()),
        Condition::And(conditions) => {
            for condition in conditions {
                if !activation_condition_holds(simulation, source, Some(condition))? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Condition::Or(conditions) => {
            for condition in conditions {
                if activation_condition_holds(simulation, source, Some(condition))? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        Condition::Not(condition) => Ok(!activation_condition_holds(
            simulation,
            source,
            Some(condition),
        )?),
        Condition::Threshold { .. }
        | Condition::ManaValueAtLeast(_)
        | Condition::XAtLeast(_)
        | Condition::SorcerySpeed
        | Condition::SourceIsNotToken
        | Condition::SourceWasCreature
        | Condition::SourceWasCast
        | Condition::OffspringPaid
        | Condition::ClassLevelIs(_)
        | Condition::OpponentControlsMoreLands => {
            bail!("unsupported activation condition reached runtime: {condition:?}")
        }
    }
}

fn mana_ability_has_legal_choice(simulation: &Simulation, ability: &Ability) -> bool {
    ability.effects.iter().all(|effect| match effect {
        Effect::AddManaCommanderIdentity { .. } => !commander_colors(simulation).is_empty(),
        Effect::AddManaChoice { choices, .. } => {
            choices.iter().any(|choice| game_mana(*choice).is_some())
        }
        Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce => {
            other_lands_mana_types(simulation).is_ok_and(|types| !types.is_empty())
        }
        _ => true,
    })
}

/// Horizon of Progress's mana types (`ir::is_horizon_mana_ability`: "one mana of any type that
/// a land you control could produce"): the types the mana abilities of the goldfish's other
/// lands could add (Yavimaya's granted Forest ability included). A Horizon itself adds nothing
/// to the set: its own ability only repeats the others' types.
fn other_lands_mana_types(simulation: &Simulation) -> Result<Vec<Mana>> {
    let mut types = BTreeSet::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != GOLDFISH_PLAYER
            || object.abilities_removed
            || crate::ir::is_horizon_of_progress_card(&simulation.definitions[card])
            || !dynamic_characteristics(simulation, *card)?
                .card_types
                .contains(&CardType::Land)
        {
            continue;
        }
        for ability in battlefield_mana_abilities(simulation, *card)? {
            if ability.kind != AbilityKind::Mana {
                continue;
            }
            for effect in &ability.effects {
                match effect {
                    Effect::AddMana { mana, .. } => types.extend(game_mana(*mana)),
                    Effect::AddManaChoice { choices, .. } => {
                        types.extend(choices.iter().filter_map(|mana| game_mana(*mana)));
                    }
                    Effect::AddManaAnyColor { .. } => {
                        types.extend([Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green])
                    }
                    Effect::AddManaCommanderIdentity { .. } => {
                        types.extend(commander_colors(simulation));
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(types.into_iter().collect())
}

fn execute_mana_ability(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability: &Ability,
    desired_cost: Option<&[ManaSymbol]>,
) -> Result<()> {
    let before = pool_total(&simulation.state, GOLDFISH_PLAYER)?;
    let colorless_before = colorless_total(simulation)?;
    execute_mana_ability_effects(simulation, source, ability, desired_cost)?;
    let produced = pool_total(&simulation.state, GOLDFISH_PLAYER)?.saturating_sub(before) > 0;
    let produced_colorless = colorless_total(simulation)? > colorless_before;
    for (mana, amount) in
        tap_trigger_mana(simulation, source, ability, produced, produced_colorless)?
    {
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)?
            .add_mana(mana, amount)?;
    }
    let after = pool_total(&simulation.state, GOLDFISH_PLAYER)?;
    if let Some(turn) = simulation.metrics.current() {
        turn.mana_produced += after.saturating_sub(before);
    }
    Ok(())
}

/// Colorless mana in the pool plus restricted colorless mana (for "tapped for {C}" checks).
fn colorless_total(simulation: &Simulation) -> Result<u32> {
    let player = simulation.state.player(GOLDFISH_PLAYER)?;
    Ok(player
        .mana_pool
        .get(&Mana::Colorless)
        .copied()
        .unwrap_or_default()
        .saturating_add(player.restricted_colorless))
}

fn execute_mana_ability_effects(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability: &Ability,
    desired_cost: Option<&[ManaSymbol]>,
) -> Result<()> {
    for effect in &ability.effects {
        match effect {
            Effect::AddMana { mana, amount } => {
                let mana = game_mana(*mana).context("generic mana cannot be produced directly")?;
                simulation
                    .state
                    .player_mut(GOLDFISH_PLAYER)?
                    .add_mana(mana, u32::from(*amount))?;
            }
            Effect::AddManaAnyColor { amount } => {
                let choices = [Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green];
                let selected = desired_cost
                    .map(|cost| {
                        choose_mana_for_cost(
                            cost,
                            &simulation
                                .state
                                .player(GOLDFISH_PLAYER)
                                .expect("player exists")
                                .mana_pool,
                            &choices,
                        )
                    })
                    .or_else(|| choose_mana_for_playable_card(simulation, &choices))
                    .unwrap_or(Mana::White);
                simulation
                    .state
                    .player_mut(GOLDFISH_PLAYER)?
                    .add_mana(selected, u32::from(*amount))?;
            }
            Effect::AddManaChoice { choices, amount } => {
                let choices: Vec<_> = choices.iter().filter_map(|mana| game_mana(*mana)).collect();
                let selected = desired_cost
                    .map(|cost| {
                        choose_mana_for_cost(
                            cost,
                            &simulation
                                .state
                                .player(GOLDFISH_PLAYER)
                                .expect("player exists")
                                .mana_pool,
                            &choices,
                        )
                    })
                    .or_else(|| choose_mana_for_playable_card(simulation, &choices))
                    .or_else(|| choices.first().copied())
                    .context("mana-choice ability has no producible color")?;
                simulation
                    .state
                    .player_mut(GOLDFISH_PLAYER)?
                    .add_mana(selected, u32::from(*amount))?;
            }
            Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce => {
                let choices = other_lands_mana_types(simulation)?;
                let selected = desired_cost
                    .map(|cost| {
                        choose_mana_for_cost(
                            cost,
                            &simulation
                                .state
                                .player(GOLDFISH_PLAYER)
                                .expect("player exists")
                                .mana_pool,
                            &choices,
                        )
                    })
                    .or_else(|| choose_mana_for_playable_card(simulation, &choices))
                    .or_else(|| choices.first().copied())
                    .context("Horizon of Progress has no producible mana type")?;
                simulation
                    .state
                    .player_mut(GOLDFISH_PLAYER)?
                    .add_mana(selected, 1)?;
            }
            Effect::AddManaCommanderIdentity { amount } => {
                let choices = commander_colors(simulation);
                let selected = desired_cost
                    .map(|cost| {
                        choose_mana_for_cost(
                            cost,
                            &simulation
                                .state
                                .player(GOLDFISH_PLAYER)
                                .expect("player exists")
                                .mana_pool,
                            &choices,
                        )
                    })
                    .or_else(|| choose_mana_for_playable_card(simulation, &choices))
                    .or_else(|| choices.first().copied())
                    .context("commander identity contains no producible color")?;
                simulation
                    .state
                    .player_mut(GOLDFISH_PLAYER)?
                    .add_mana(selected, u32::from(*amount))?;
            }

            Effect::ChangeLife {
                player: AffectedPlayer::Controller,
                amount,
            } => {
                let player = simulation.state.player_mut(GOLDFISH_PLAYER)?;
                player.life = player
                    .life
                    .checked_add(i32::from(*amount))
                    .context("life total overflow")?;
            }
            Effect::ChangeLife {
                player: AffectedPlayer::EachOpponent,
                amount,
            } => {
                for opponent in simulation.state.active_opponent_ids(GOLDFISH_PLAYER)? {
                    let player = simulation.state.player_mut(opponent)?;
                    player.life = player
                        .life
                        .checked_add(i32::from(*amount))
                        .context("life total overflow")?;
                }
            }
            Effect::DealDamage {
                player: AffectedPlayer::Controller,
                amount,
            } => {
                // Protection from everything prevents the damage (CR 702.16j).
                if !simulation.protected_until_next_turn {
                    let player = simulation.state.player_mut(GOLDFISH_PLAYER)?;
                    player.life = player
                        .life
                        .checked_sub(i32::from(*amount))
                        .context("life total overflow")?;
                }
            }
            Effect::DrawCards { amount } => {
                for _ in 0..*amount {
                    if simulation
                        .state
                        .cards_in(Zone::Library(GOLDFISH_PLAYER))
                        .is_empty()
                    {
                        simulation.outcome = GoldfishOutcome::EmptyLibrary;
                        break;
                    }
                    simulation.state.draw_card(GOLDFISH_PLAYER)?;
                    simulation.cards_drawn = simulation
                        .cards_drawn
                        .checked_add(1)
                        .context("cards-drawn counter overflow")?;
                }
            }
            Effect::AddCountersToSource { counter, amount } => {
                simulation
                    .state
                    .add_counter(source, format!("{counter:?}"), u32::from(*amount))?;
            }
            Effect::AddRestrictedMana {
                mana: ManaSymbol::Colorless,
                amount,
                restriction: crate::ir::ManaRestriction::NoNonartifactSpells,
            } => {
                let player = simulation.state.player_mut(GOLDFISH_PLAYER)?;
                player.restricted_colorless = player
                    .restricted_colorless
                    .checked_add(u32::from(*amount))
                    .context("restricted mana overflow")?;
            }
            _ => bail!("unsupported effect reached mana-ability execution"),
        }
    }
    Ok(())
}

fn choose_mana_for_playable_card(simulation: &Simulation, choices: &[Mana]) -> Option<Mana> {
    let pool = &simulation.state.player(GOLDFISH_PLAYER).ok()?.mana_pool;
    let mut candidates = Vec::new();
    if simulation.state.zone_of(simulation.commander).ok() == Some(Zone::Command(GOLDFISH_PLAYER)) {
        candidates.push(simulation.commander);
    }
    candidates.extend_from_slice(simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)));
    for card in candidates {
        let definition = &simulation.definitions[&card];
        for choice in choices {
            let required = definition
                .mana_cost
                .iter()
                .filter(|symbol| game_mana(**symbol) == Some(*choice))
                .count() as u32;
            if required > pool.get(choice).copied().unwrap_or_default() {
                return Some(*choice);
            }
        }
    }
    choices.first().copied()
}

fn commander_colors(simulation: &Simulation) -> Vec<Mana> {
    let mut colors = Vec::new();
    for symbol in &simulation.definitions[&simulation.commander].mana_cost {
        let Some(mana) = game_mana(*symbol) else {
            continue;
        };
        if mana != Mana::Colorless && !colors.contains(&mana) {
            colors.push(mana);
        }
    }
    colors
}

fn cast_next_permanent(simulation: &mut Simulation) -> Result<bool> {
    if oracle::casts_held() {
        return Ok(false);
    }
    let oracle_mode = oracle::active();
    let mut candidates = Vec::new();
    if commander_castable_now(simulation)? {
        // The mana engines cast before the commander (`is_before_commander_card`), when
        // affordable; in oracle mode all of them, so option 0 stays the policy's pick.
        for card in cast_priority_order(simulation)? {
            let definition = &simulation.definitions[&card];
            if !is_before_commander_card(definition) {
                continue;
            }
            let cost = simulation.state.casting_cost(
                card,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                &crate::game::CostReductionChoice::Maximum,
            )?;
            if can_pay(
                &simulation.state,
                &cost.symbols,
                cost.additional_generic,
                spell_may_spend_restricted_mana(definition),
            )? {
                candidates.push(card);
                if !oracle_mode {
                    break;
                }
            }
        }
        if candidates.is_empty() || oracle_mode {
            candidates.push(simulation.commander);
        }
    }
    if candidates.is_empty() || oracle_mode {
        for card in cast_priority_order(simulation)? {
            let definition = &simulation.definitions[&card];
            let cost = simulation.state.casting_cost(
                card,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                &crate::game::CostReductionChoice::Maximum,
            )?;
            if can_pay(
                &simulation.state,
                &cost.symbols,
                cost.additional_generic,
                spell_may_spend_restricted_mana(definition),
            )? {
                candidates.push(card);
                if !oracle_mode {
                    break;
                }
            }
        }
    }
    let Some(&default) = candidates.first() else {
        return Ok(false);
    };
    let mut chosen = default;
    // The oracle already chose this spell before its mana was tapped (`activate_available_mana`).
    let picked = if oracle_mode {
        oracle::take_cast_pick()
    } else {
        None
    };
    if let Some(pick) = picked {
        if let Some(name) = pick {
            chosen = candidates
                .iter()
                .copied()
                .find(|card| simulation.definitions[card].name == name)
                .unwrap_or(default);
        }
    } else if oracle_mode {
        // Oracle: any affordable card (one per name) or hold casting for the rest of the phase.
        let mut options: Vec<(CardInstanceId, String)> = Vec::new();
        for card in &candidates {
            let name = simulation.definitions[card].name.clone();
            if options.iter().all(|(_, seen)| *seen != name) {
                options.push((*card, name));
            }
        }
        let index = oracle::decide(oracle::DecisionKind::Cast, options.len() + 1, || {
            options
                .iter()
                .map(|(_, name)| name.clone())
                .chain(["hold".to_owned()])
                .collect()
        });
        apply_oracle_resample(&mut simulation.state)?;
        if index == options.len() {
            oracle::hold_casts();
            return Ok(false);
        }
        chosen = options[index].0;
    }
    if chosen == simulation.commander {
        cast_commander_now(simulation)?;
        return Ok(true);
    }
    cast_card_now(simulation, chosen)
}

/// The commander is in the command zone, is a nonland permanent, and its cost is payable now.
fn commander_castable_now(simulation: &Simulation) -> Result<bool> {
    let commander_definition = &simulation.definitions[&simulation.commander];
    if simulation.state.zone_of(simulation.commander)? != Zone::Command(GOLDFISH_PLAYER)
        || !is_nonland_permanent(commander_definition)
    {
        return Ok(false);
    }
    let cost = simulation.state.casting_cost(
        simulation.commander,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        &crate::game::CostReductionChoice::Maximum,
    )?;
    can_pay(
        &simulation.state,
        &cost.symbols,
        cost.additional_generic,
        spell_may_spend_restricted_mana(commander_definition),
    )
}

/// Cast the commander from the command zone (`commander_castable_now` must hold).
fn cast_commander_now(simulation: &mut Simulation) -> Result<()> {
    let commander_definition = &simulation.definitions[&simulation.commander];
    let cost = simulation.state.casting_cost(
        simulation.commander,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        &crate::game::CostReductionChoice::Maximum,
    )?;
    let restricted = spell_may_spend_restricted_mana(commander_definition);
    pay_cost(
        &mut simulation.state,
        &cost.symbols,
        cost.additional_generic,
        restricted,
    )?;
    simulation
        .state
        .cast_commander(simulation.commander, GOLDFISH_PLAYER)?;
    resolve_colorless_cast_triggers(simulation, simulation.commander)?;
    record_spell_cast(simulation, &cost.symbols, cost.additional_generic)?;
    simulation.metrics.commander_casts += 1;
    if simulation.metrics.commander_first_cast_turn.is_none() {
        simulation.metrics.commander_first_cast_turn = Some(simulation.turns_played);
    }
    let before = battlefield_objects(simulation)?;
    simulation.state.enter_battlefield(
        simulation.commander,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        EntryChoice::FirstLegal,
        false,
    )?;
    simulation.permanents_cast += 1;
    simulation.resolving_cast = Some(simulation.commander);
    queue_entry_triggers(simulation, &before)?;
    simulation.resolving_cast = None;
    resolve_pending_abilities(simulation)?;
    Ok(())
}

/// Cast `card` (affordable, from `cast_priority_order`) and resolve it.
fn cast_card_now(simulation: &mut Simulation, card: CardInstanceId) -> Result<bool> {
    let cost = simulation.state.casting_cost(
        card,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        &crate::game::CostReductionChoice::Maximum,
    )?;
    let definition = &simulation.definitions[&card];
    pay_cost(
        &mut simulation.state,
        &cost.symbols,
        cost.additional_generic,
        spell_may_spend_restricted_mana(definition),
    )?;
    record_spell_cast(simulation, &cost.symbols, cost.additional_generic)?;
    forge_ring::note_cast_origin(simulation, card)?;
    let definition = &simulation.definitions[&card];
    let is_spell = definition.card_types.contains(&CardType::Sorcery);
    let effects = if is_spell {
        definition.abilities[0].effects.clone()
    } else {
        vec![]
    };
    simulation.state.move_card(card, Zone::Stack)?;
    simulation.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
    resolve_colorless_cast_triggers(simulation, card)?;
    let before = battlefield_objects(simulation)?;
    if is_aura_ramp_card(&simulation.definitions[&card]) {
        // Wild Growth / Utopia Sprawl: the Aura spell targets a land (a Forest) when cast; the
        // goldfish chooses after paying, so the land is one still untapped if possible.
        enter_aura_attached(simulation, card)?;
        simulation.permanents_cast += 1;
        simulation.resolving_cast = Some(card);
    } else if is_spell {
        resolve_search_spell(simulation, card, GOLDFISH_PLAYER, &effects, false)?;
    } else {
        simulation.state.enter_battlefield(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            EntryChoice::FirstLegal,
            false,
        )?;
        simulation.permanents_cast += 1;
        simulation.resolving_cast = Some(card);
    }
    // A resolved permanent spell (or a search spell's found cards) triggers on entry; the
    // triggers resolve before the goldfish player casts anything else.
    queue_entry_triggers(simulation, &before)?;
    simulation.resolving_cast = None;
    resolve_pending_abilities(simulation)?;
    Ok(true)
}

/// Put Wild Growth or Utopia Sprawl onto the battlefield attached to its land
/// (`aura_land_target`, which must exist), with Utopia Sprawl's as-enters color choice
/// (`choose_utopia_color`). Used for both the resolving Aura spell and an Aura put onto the
/// battlefield without being cast.
fn enter_aura_attached(simulation: &mut Simulation, card: CardInstanceId) -> Result<()> {
    let utopia = crate::ir::is_utopia_sprawl_card(&simulation.definitions[&card]);
    let target = aura_land_target(simulation, utopia)?
        .context("Aura entering without a legal land to enchant")?;
    // Oracle (`DecisionKind::Target`): another land (one per name and tapped state, at most 4).
    let target = if oracle::active() {
        let targets = aura_land_targets(simulation, utopia)?;
        let label = |card: &CardInstanceId| {
            let tapped = simulation
                .state
                .object(*card)
                .is_ok_and(|object| object.tapped);
            format!(
                "enchant {}{}",
                simulation.definitions[card].name,
                if tapped { " (tapped)" } else { "" }
            )
        };
        let chosen = choose_by_name(
            oracle::DecisionKind::Target,
            target,
            &targets,
            label,
            Some(4),
        )
        .unwrap_or(target);
        apply_oracle_resample(&mut simulation.state)?;
        chosen
    } else {
        target
    };
    let color = utopia
        .then(|| choose_utopia_color(simulation))
        .transpose()?;
    let color = match color {
        Some(policy) => {
            let mut options = vec![policy];
            for other in [
                crate::ir::Color::Green,
                crate::ir::Color::Red,
                crate::ir::Color::Blue,
                crate::ir::Color::Black,
                crate::ir::Color::White,
            ] {
                if !options.contains(&other) {
                    options.push(other);
                }
            }
            let index = oracle::decide(oracle::DecisionKind::Color, options.len(), || {
                options.iter().map(|color| format!("{color:?}")).collect()
            });
            apply_oracle_resample(&mut simulation.state)?;
            Some(options[index])
        }
        None => None,
    };
    simulation.state.enter_battlefield(
        card,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        EntryChoice::FirstLegal,
        false,
    )?;
    simulation.state.attach(card, target)?;
    simulation.state.object_mut(card)?.chosen_color = color;
    Ok(())
}

/// The land an Aura ramp spell (Wild Growth: any land; Utopia Sprawl: a Forest, by current
/// characteristics) enchants: a land of the goldfish's own with a plain `{T}` mana ability,
/// preferring one that can still tap this turn (the extra mana arrives only when the enchanted
/// land is tapped for mana). `None` when no land is legal (the spell is not cast).
fn aura_land_target(simulation: &Simulation, forest_only: bool) -> Result<Option<CardInstanceId>> {
    Ok(aura_land_targets(simulation, forest_only)?.first().copied())
}

/// Every land `aura_land_target` accepts, its pick first (stable: best score, then
/// battlefield order).
fn aura_land_targets(simulation: &Simulation, forest_only: bool) -> Result<Vec<CardInstanceId>> {
    let mut ranked: Vec<((bool, u32), CardInstanceId)> = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller != GOLDFISH_PLAYER {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if !characteristics.card_types.contains(&CardType::Land)
            || (forest_only && !characteristics.subtypes.contains(&Subtype::Forest))
        {
            continue;
        }
        let yield_now = plain_tap_mana_yield(simulation, *card)?;
        let untapped = !simulation.state.object(*card)?.tapped;
        let score = (untapped && yield_now > 0, yield_now);
        ranked.push((score, *card));
    }
    ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    Ok(ranked.into_iter().map(|(_, card)| card).collect())
}

/// Utopia Sprawl's as-enters color choice: the color with the most colored mana symbols in the
/// hand's nonland cards and the commander (when it is in the command zone), preferring green on
/// ties; the Aura's mana is then that color for as long as it stays attached.
fn choose_utopia_color(simulation: &Simulation) -> Result<crate::ir::Color> {
    let counts = color_demand(simulation)?;
    let mut best = 0;
    for index in 1..COLOR_ORDER.len() {
        if counts[index] > counts[best] {
            best = index;
        }
    }
    Ok(COLOR_ORDER[best])
}

/// Colors in the goldfish's tie-break order (green first).
const COLOR_ORDER: [crate::ir::Color; 5] = [
    crate::ir::Color::Green,
    crate::ir::Color::Red,
    crate::ir::Color::White,
    crate::ir::Color::Blue,
    crate::ir::Color::Black,
];

fn color_index(color: crate::ir::Color) -> usize {
    COLOR_ORDER
        .iter()
        .position(|candidate| *candidate == color)
        .expect("every color is in COLOR_ORDER")
}

/// Colored mana symbols, per color (`COLOR_ORDER` index), in the hand's cards and the commander
/// (when it is in the command zone).
fn color_demand(simulation: &Simulation) -> Result<[u32; 5]> {
    use crate::ir::Color;
    let mut counts = [0u32; 5];
    let mut cards = simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .to_vec();
    if simulation.state.zone_of(simulation.commander)? == Zone::Command(GOLDFISH_PLAYER) {
        cards.push(simulation.commander);
    }
    for card in cards {
        for symbol in &simulation.definitions[&card].mana_cost {
            if *symbol == ManaSymbol::HybridGreenWhite {
                // Either color pays it: demand counts toward both.
                counts[color_index(Color::Green)] += 1;
                counts[color_index(Color::White)] += 1;
                continue;
            }
            let color = match symbol {
                ManaSymbol::Green | ManaSymbol::PhyrexianGreen => Color::Green,
                ManaSymbol::Red => Color::Red,
                ManaSymbol::White => Color::White,
                ManaSymbol::Blue => Color::Blue,
                ManaSymbol::Black => Color::Black,
                _ => continue,
            };
            counts[color_index(color)] += 1;
        }
    }
    Ok(counts)
}

/// State-based action for Auras (CR 704.5m): an Aura attached to nothing (its enchanted
/// permanent left the battlefield) or to an illegal permanent (not a land; Utopia Sprawl: not a
/// Forest) goes to its owner's graveyard.
fn put_illegal_auras_into_graveyards(simulation: &mut Simulation) -> Result<()> {
    let mut illegal = Vec::new();
    for aura in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        if !is_aura_ramp_card(&simulation.definitions[&aura]) {
            continue;
        }
        let forest_only = crate::ir::is_utopia_sprawl_card(&simulation.definitions[&aura]);
        let attached = simulation
            .state
            .object(aura)?
            .attached_to
            .and_then(|object| simulation.state.card_for_object(object))
            .filter(|card| simulation.state.zone_of(*card) == Ok(Zone::Battlefield));
        let legal = match attached {
            Some(card) => {
                let characteristics = dynamic_characteristics(simulation, card)?;
                characteristics.card_types.contains(&CardType::Land)
                    && (!forest_only || characteristics.subtypes.contains(&Subtype::Forest))
            }
            None => false,
        };
        if !legal {
            illegal.push(aura);
        }
    }
    for aura in illegal {
        let owner = simulation.state.card(aura)?.owner;
        simulation.state.move_card(aura, Zone::Graveyard(owner))?;
    }
    Ok(())
}

fn resolve_search_spell(
    simulation: &mut Simulation,
    source: CardInstanceId,
    controller: PlayerId,
    effects: &[Effect],
    countered: bool,
) -> Result<()> {
    if !countered {
        for effect in effects {
            validate_search_effect(effect, "resolving search spell")?;
            let choice = choose_search_card(simulation, controller, effect)?;
            let entry = EntryChoice::ConserveLife;
            simulation.state.resolve_library_search_with_entry_choice(
                controller,
                effect,
                &simulation.definitions,
                choice,
                entry,
            )?;
            check_player_defeat(simulation, controller)?;
            if simulation.outcome != GoldfishOutcome::TurnLimit {
                break;
            }
        }
    }
    if simulation.state.zone_of(source)? == Zone::Stack {
        let owner = simulation.state.card(source)?.owner;
        simulation.state.move_card(source, Zone::Graveyard(owner))?;
    }
    simulation.state.validate_invariants()?;
    Ok(())
}

/// Castable hand cards in the order the goldfish tries to cast them (the commander, when in the
/// command zone, is tried first by its callers: Bello enables every other threat; only Thran
/// Dynamo and Blinkmoth Urn go before it, `is_before_commander_card`).
/// Ramp first — permanents with a mana ability and the castable sorceries (all land searches) —
/// because mana made now is spendable this turn and every later turn; then higher mana value
/// first, so the turn's mana goes to the biggest play (with Bello, mana value 4+ artifacts and
/// enchantments are hasty 4/4 attackers) rather than whichever card was drawn first.
/// Ties keep hand order. Policy only: which castable card to cast is the player's choice.
/// Engines cast before everything else (`cast_priority_order`): The Immortal Sun (spells cost
/// {1} less, creatures +1/+1) and Forsaken Monument (colorless creatures +2/+2, an extra {C}
/// per {C} tapped). Found by the oracle line search (casting these ahead of the policy's pick
/// was the top no-foresight cast deviation); measured same seeds: 2k mean 9.204 -> 9.166
/// (Immortal Sun alone 9.1825), 9,999 9.223 -> 9.188; with the land drop ranking 2k 9.107,
/// 9,999 9.113 (held-out seeds 2001-9999: 9.228 -> 9.114).
///
/// Four five-mana artifact engines join them (Dec 22, 2026): Cosmic Cube, Blinkmoth Urn, Mole
/// Module and Stone Calendar. Once the Cast oracle was offered before any mana is tapped, these
/// were the alternatives that most often beat the policy's ramp-first pick, in two independent
/// gap samples (seeds 600001.. and 700001.., 2,399 cast decisions). Paired A/B on fresh seeds
/// 20001..40000 (2 x 9,999): Cube −0.0099, + Urn −0.0200, + Mole Module −0.0537, all four
/// −0.0601 ± 0.0027 turns per game. `CIC_ENGINE=old` restores the two-card tier (for A/B).
///
/// Etali, Primal Conqueror joins the tier (Dec 26, 2026). On the 2a12dfa cast gap data (seeds
/// 961001.. and 962001.., 2,697 cast decisions) Etali was the better alternative to The
/// Immortal Sun, The Mightstone and Weakstone and Coveted Jewel picks. With mana value 7 it is
/// cast first within the tier. Paired A/B, 2 x 9,999 games: seeds 20001..40000 −0.0108 ± 0.0015,
/// fresh seeds 40001..60000 −0.0113 ± 0.0015 turns per game; a tier of its own below the
/// engines was worse (−0.0065). `CIC_ETALI=old` restores the previous tier (for A/B).
fn is_engine_first_card(definition: &CardDefinition) -> bool {
    const ARTIFACT_ENGINES: [&str; 4] = [
        "Cosmic Cube",
        "Blinkmoth Urn",
        "Mole Module",
        "Stone Calendar",
    ];
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static OLD_ETALI: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    is_immortal_sun(definition)
        || crate::ir::is_forsaken_monument_card(definition)
        || (!*OLD.get_or_init(|| std::env::var("CIC_ENGINE").is_ok_and(|value| value == "old"))
            && definition.card_types == [CardType::Artifact]
            && ARTIFACT_ENGINES.contains(&definition.name.as_str()))
        || (!*OLD_ETALI
            .get_or_init(|| std::env::var("CIC_ETALI").is_ok_and(|value| value == "old"))
            && is_etali_primal_conqueror(definition))
}

/// Etali, Primal Conqueror: the creature face carries Etali's cast-from-the-libraries ETB.
fn is_etali_primal_conqueror(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Creature)
        && definition
            .abilities
            .iter()
            .any(crate::ir::is_etali_etb_trigger)
}

/// Thran Dynamo and Blinkmoth Urn are cast before the commander when both are castable
/// (Critic B round 3: on the 2a12dfa cast gap data they beat the Bello pick by −0.27 and −0.28
/// per decision; paired seeds 20001..40000 −0.0119 ± 0.0011, fresh 70001..90000
/// −0.0090 ± 0.0010; adding Three Visits or Exploration + Wild Growth did not replicate).
/// `CIC_COMMANDER=old` restores the commander always first (for A/B).
/// Coveted Jewel and Bonehoard Dracosaur joined the list after Critic B round 4 (fresh 62a2812
/// cast gap: Bello picks lost to Jewel −0.733, n = 5, and to Dracosaur −0.433, n = 5; paired
/// increments −0.0026 ± 0.0005 and −0.0030 ± 0.0007). `CIC_BELLO_LATE=old` drops those two.
fn is_before_commander_card(definition: &CardDefinition) -> bool {
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static OLD_LATE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !env_is_old(&OLD, "CIC_COMMANDER")
        && (matches!(definition.name.as_str(), "Thran Dynamo" | "Blinkmoth Urn")
            || (!env_is_old(&OLD_LATE, "CIC_BELLO_LATE")
                && matches!(
                    definition.name.as_str(),
                    "Coveted Jewel" | "Bonehoard Dracosaur"
                )))
}

/// True when the A/B switch `var` is set to `old` (read once per process).
fn env_is_old(cell: &'static std::sync::OnceLock<bool>, var: &str) -> bool {
    *cell.get_or_init(|| std::env::var(var).is_ok_and(|value| value == "old"))
}

fn cast_priority_order(simulation: &Simulation) -> Result<Vec<CardInstanceId>> {
    // Rings of Brighthearth is never cast (Critic B round 4: "hold" beat casting it in every gap
    // dataset, pooled n = 94, t about −3; paired −0.0078 ± 0.0015; postcombat-only −0.0069).
    // Its copies matter only with fetch or Assault activations; a Bello 4/4 or a ramp spell is
    // worth more. `CIC_RINGS=old` casts it again (for A/B).
    static OLD_RINGS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let rings_cast = env_is_old(&OLD_RINGS, "CIC_RINGS");
    let mut cards = Vec::new();
    for card in &playable_cards(simulation)? {
        let definition = &simulation.definitions[card];
        if !is_castable_card(definition) {
            continue;
        }
        if !rings_cast && definition.name == "Rings of Brighthearth" {
            continue;
        }
        // An Aura needs a land (Utopia Sprawl: a Forest) of the goldfish's own to enchant.
        if is_aura_ramp_card(definition)
            && aura_land_target(simulation, crate::ir::is_utopia_sprawl_card(definition))?.is_none()
        {
            continue;
        }
        let ramp = is_ramp_card(definition);
        let engine = is_engine_first_card(definition);
        let value = mana_value(&definition.mana_cost)?;
        // Among equal priorities, a card playable from exile goes first: its permission ends
        // this turn, while a hand card keeps. So does the top of the library under Mystic
        // Forge: casting it reveals the next card, which may be castable too.
        let zone = simulation.state.zone_of(*card)?;
        let elsewhere = zone == Zone::Exile || zone == Zone::Library(GOLDFISH_PLAYER);
        // Mole Module first within the engine tier (Critic A round 4 lead; paired −0.0060 and
        // fresh −0.0055 ± 0.0009). `CIC_MOLE_FIRST=old` restores mana-value order (for A/B).
        static OLD_MOLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let mole_first = engine
            && definition.name == "Mole Module"
            && !*OLD_MOLE
                .get_or_init(|| std::env::var("CIC_MOLE_FIRST").is_ok_and(|value| value == "old"));
        cards.push((
            std::cmp::Reverse((engine, ramp, mole_first, value, elsewhere)),
            *card,
        ));
    }
    // A stable sort keeps hand order among equal priorities.
    cards.sort_by_key(|(priority, _)| *priority);
    let mut order: Vec<CardInstanceId> = cards.into_iter().map(|(_, card)| card).collect();
    // Ghalta, Stampede Tyrant goes just before Etali when Etali would come first (Critic B
    // round 4: Etali picks lost to Ghalta −0.383 per decision, n = 10, t −3.7; paired
    // −0.0057 ± 0.0006). Ghalta puts the hand's creatures in at once, which Etali's free casts
    // then add to. `CIC_GHALTA=old` keeps Etali first (for A/B).
    static OLD_GHALTA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !env_is_old(&OLD_GHALTA, "CIC_GHALTA") {
        let etali = order
            .iter()
            .position(|card| is_etali_primal_conqueror(&simulation.definitions[card]));
        let ghalta = order
            .iter()
            .position(|card| simulation.definitions[card].name == "Ghalta, Stampede Tyrant");
        if let (Some(etali), Some(ghalta)) = (etali, ghalta)
            && etali < ghalta
        {
            let card = order.remove(ghalta);
            order.insert(etali, card);
        }
    }
    Ok(order)
}

/// The cards the goldfish player may play now from where they are: the hand, in hand order,
/// then the exiled cards it may play this turn (Bonehoard Dracosaur's,
/// `GameState::may_play_from_exile`), in exile order, then the top card of the library if a
/// Mystic Forge lets it be cast (`forge_ring::forge_castable_top`).
fn playable_cards(simulation: &Simulation) -> Result<Vec<CardInstanceId>> {
    let mut cards = simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .to_vec();
    for card in simulation.state.cards_in(Zone::Exile) {
        if simulation
            .state
            .may_play_from_exile(*card, GOLDFISH_PLAYER)?
        {
            cards.push(*card);
        }
    }
    if let Some(top) = forge_ring::forge_castable_top(simulation)? {
        cards.push(top);
    }
    Ok(cards)
}

/// Ramp among castable cards (`cast_priority_order` casts it first): the castable sorceries
/// (all land searches), Wild Growth and Utopia Sprawl, and permanents with a mana ability.
fn is_ramp_card(definition: &CardDefinition) -> bool {
    definition.card_types.contains(&CardType::Sorcery)
        || is_aura_ramp_card(definition)
        || definition
            .abilities
            .iter()
            .any(|ability| ability.kind == AbilityKind::Mana)
}

fn is_castable_card(card: &CardDefinition) -> bool {
    (is_nonland_permanent(card)
        && !is_held_land_trigger_overload_card(card)
        && !is_held_upkeep_draw_card(card)
        // Urza's Saga is a land (an enchantment land), played, never cast.
        && !card.card_types.contains(&CardType::Land))
        || (card.card_types == vec![CardType::Sorcery]
            && !is_held_random_spell_card(card)
            && !is_held_x_sorcery(card)
            && !is_finale_of_devastation(card)
            && !is_held_utility_spell(card)
            && !is_held_land_trigger_overload_card(card))
}

fn is_nonland_permanent(card: &CardDefinition) -> bool {
    card.card_types.iter().any(|card_type| {
        matches!(
            card_type,
            CardType::Creature
                | CardType::Artifact
                | CardType::Enchantment
                | CardType::Planeswalker
                | CardType::Battle
        )
    })
}

/// The goldfish player's pool as one map, with restricted (Powerstone) mana counted as
/// colorless only if `restricted` (the cost may spend it).
fn spendable_pool(
    player: &crate::game::PlayerState,
    restricted: bool,
) -> Result<BTreeMap<Mana, u32>> {
    let mut pool = player.mana_pool.clone();
    if restricted && player.restricted_colorless > 0 {
        let colorless = pool.entry(Mana::Colorless).or_default();
        *colorless = colorless
            .checked_add(player.restricted_colorless)
            .context("mana pool overflow")?;
    }
    Ok(pool)
}

/// Whether the pool pays `cost`; `restricted`: the cost may spend restricted (Powerstone)
/// mana (an artifact spell).
fn can_pay(
    state: &GameState,
    cost: &[ManaSymbol],
    commander_tax: u32,
    restricted: bool,
) -> Result<bool> {
    mana_pool_can_pay(
        &spendable_pool(state.player(GOLDFISH_PLAYER)?, restricted)?,
        cost,
        commander_tax,
    )
}

fn mana_pool_can_pay(
    pool: &BTreeMap<Mana, u32>,
    cost: &[ManaSymbol],
    commander_tax: u32,
) -> Result<bool> {
    let mut available = pool.clone();
    let mut generic = commander_tax;
    let mut hybrid = 0u32;
    for symbol in cost {
        match symbol {
            ManaSymbol::Generic(amount) => {
                generic = generic
                    .checked_add(u32::from(*amount))
                    .context("mana cost overflow")?;
            }
            ManaSymbol::HybridGreenWhite => hybrid += 1,
            _ => {
                let mana = game_mana(*symbol).context("colored mana symbol was not recognized")?;
                let Some(amount) = available.get_mut(&mana) else {
                    return Ok(false);
                };
                if *amount == 0 {
                    return Ok(false);
                }
                *amount -= 1;
            }
        }
    }
    for _ in 0..hybrid {
        let Some(mana) = hybrid_payment_color(&available) else {
            return Ok(false);
        };
        *available.get_mut(&mana).context("hybrid mana vanished")? -= 1;
    }
    let total = available.values().try_fold(0u32, |total, amount| {
        total.checked_add(*amount).context("mana pool overflow")
    })?;
    Ok(total >= generic)
}

/// Pay `cost` from the pool. With `restricted` (an artifact spell), restricted (Powerstone)
/// mana is spent first, the least flexible mana: on `{C}` symbols the unrestricted colorless
/// mana can't cover, then on generic mana. Otherwise it is never spent.
fn pay_cost(
    state: &mut GameState,
    cost: &[ManaSymbol],
    commander_tax: u32,
    restricted: bool,
) -> Result<()> {
    if !can_pay(state, cost, commander_tax, restricted)? {
        bail!("attempted to pay an unaffordable mana cost");
    }
    let mut generic = commander_tax;
    let mut restricted_left = if restricted {
        state.player(GOLDFISH_PLAYER)?.restricted_colorless
    } else {
        0
    };
    let mut restricted_spent = 0u32;
    let mut hybrid = 0u32;
    for symbol in cost {
        match symbol {
            ManaSymbol::Generic(amount) => {
                generic += u32::from(*amount);
            }
            ManaSymbol::HybridGreenWhite => hybrid += 1,
            ManaSymbol::Colorless
                if restricted_left > 0
                    && state
                        .player(GOLDFISH_PLAYER)?
                        .mana_pool
                        .get(&Mana::Colorless)
                        .copied()
                        .unwrap_or_default()
                        == 0 =>
            {
                restricted_left -= 1;
                restricted_spent += 1;
            }
            _ => {
                let mana = game_mana(*symbol).context("colored mana symbol was not recognized")?;
                state.player_mut(GOLDFISH_PLAYER)?.spend_mana(mana, 1)?;
            }
        }
    }
    for _ in 0..hybrid {
        let mana = hybrid_payment_color(&state.player(GOLDFISH_PLAYER)?.mana_pool)
            .context("hybrid mana could not be paid")?;
        state.player_mut(GOLDFISH_PLAYER)?.spend_mana(mana, 1)?;
    }
    let from_restricted = restricted_left.min(generic);
    generic -= from_restricted;
    restricted_spent += from_restricted;
    if restricted_spent > 0 {
        let player = state.player_mut(GOLDFISH_PLAYER)?;
        player.restricted_colorless = player
            .restricted_colorless
            .checked_sub(restricted_spent)
            .context("restricted mana underflow")?;
    }
    for mana in [
        Mana::White,
        Mana::Blue,
        Mana::Black,
        Mana::Red,
        Mana::Green,
        Mana::Colorless,
    ] {
        if generic == 0 {
            break;
        }
        let available = state
            .player(GOLDFISH_PLAYER)?
            .mana_pool
            .get(&mana)
            .copied()
            .unwrap_or_default();
        let spent = available.min(generic);
        if spent > 0 {
            state.player_mut(GOLDFISH_PLAYER)?.spend_mana(mana, spent)?;
            generic -= spent;
        }
    }
    Ok(())
}

/// The color a hybrid `{G/W}` symbol is paid with from `pool` after the single-color symbols
/// (the engine's `plan_mana_payment` rule): whichever of green or white has more left, green
/// on a tie; `None` if neither is left. Generic mana takes any color, so this never makes a
/// payable cost unpayable.
fn hybrid_payment_color(pool: &BTreeMap<Mana, u32>) -> Option<Mana> {
    let green = pool.get(&Mana::Green).copied().unwrap_or_default();
    let white = pool.get(&Mana::White).copied().unwrap_or_default();
    match (green, white) {
        (0, 0) => None,
        (green, white) if green >= white => Some(Mana::Green),
        _ => Some(Mana::White),
    }
}

/// Every single-color reading of a cost with hybrid `{G/W}` symbols (each read as {G} or
/// {W}), green first; a cost without hybrid symbols is its only reading.
fn hybrid_readings(cost: &[ManaSymbol]) -> Vec<Vec<ManaSymbol>> {
    let mut readings = vec![Vec::new()];
    for symbol in cost {
        if *symbol == ManaSymbol::HybridGreenWhite {
            readings = readings
                .into_iter()
                .flat_map(|reading: Vec<ManaSymbol>| {
                    [ManaSymbol::Green, ManaSymbol::White].map(|color| {
                        let mut reading = reading.clone();
                        reading.push(color);
                        reading
                    })
                })
                .collect();
        } else {
            for reading in &mut readings {
                reading.push(*symbol);
            }
        }
    }
    readings
}

fn game_mana(symbol: ManaSymbol) -> Option<Mana> {
    match symbol {
        ManaSymbol::White => Some(Mana::White),
        ManaSymbol::Blue => Some(Mana::Blue),
        ManaSymbol::Black => Some(Mana::Black),
        ManaSymbol::Red => Some(Mana::Red),
        ManaSymbol::Green => Some(Mana::Green),
        ManaSymbol::Colorless => Some(Mana::Colorless),
        ManaSymbol::Generic(_)
        | ManaSymbol::X
        | ManaSymbol::PhyrexianGreen
        | ManaSymbol::HybridGreenWhite => None,
    }
}

impl DynamicCharacteristics {
    fn add_keyword(&mut self, keyword: Keyword) {
        match keyword {
            Keyword::Flying => self.flying = true,
            Keyword::Reach => self.reach = true,
            Keyword::Trample => self.trample = true,
            Keyword::Indestructible => self.indestructible = true,
            Keyword::Haste => self.haste = true,
            Keyword::FirstStrike => self.first_strike = true,
            // Only Jetmir grants double strike, and its anthem fails closed in
            // `validate_runtime_effect`, so a goldfish game never reaches this.
            Keyword::DoubleStrike => {}
            Keyword::Vigilance => self.vigilance = true,
            Keyword::ProtectionFrom(color) => {
                if !self.protection_from.contains(&color) {
                    self.protection_from.push(color);
                }
            }
            // Hexproof only matters to an opponent's targeting, and a goldfish has no
            // opponent actions; it is only ever granted by held instants anyway.
            Keyword::Hexproof => {}
            // Menace and "can't be blocked" only restrict blocks (versus mode,
            // `versus::can_block`); passive goldfish opponents never block.
            Keyword::Menace => self.menace = true,
            Keyword::CantBeBlocked => self.cant_be_blocked = true,
            // Toxic only adds poison counters to the defending player, which the goldfish
            // does not track (its opponents are never eliminated by poison): ignoring it
            // under-uses the keyword and never takes an illegal action.
            Keyword::Toxic(_) => {}
            // Lifelink exists only on `TokenDefinition::soldier_lifelink`, created only by the
            // X-token spell effect (`Effect::CreateTokensByX`), which the goldfish preflight
            // rejects (`validate_runtime_effect`): unreachable here.
            Keyword::Lifelink => {}
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DynamicCharacteristics {
    card_types: Vec<CardType>,
    subtypes: Vec<Subtype>,
    power: i32,
    toughness: i32,
    haste: bool,
    indestructible: bool,
    first_strike: bool,
    flying: bool,
    reach: bool,
    trample: bool,
    combat_damage_draw: u32,
    vigilance: bool,
    protection_from: Vec<crate::ir::Color>,
    menace: bool,
    cant_be_blocked: bool,
}

fn dynamic_characteristics(
    simulation: &Simulation,
    card: CardInstanceId,
) -> Result<DynamicCharacteristics> {
    let definition = &simulation.definitions[&card];
    let mut result = DynamicCharacteristics {
        card_types: definition.card_types.clone(),
        subtypes: definition.subtypes.clone(),
        power: definition.power,
        toughness: definition.toughness,
        haste: false,
        indestructible: false,
        first_strike: false,
        flying: false,
        reach: false,
        trample: false,
        combat_damage_draw: 0,
        vigilance: false,
        protection_from: Vec::new(),
        menace: false,
        cant_be_blocked: false,
    };
    let target_object = simulation.state.object(card)?;
    // Crew (layer 4): an artifact creature until end of turn.
    if target_object.crewed {
        for card_type in [CardType::Artifact, CardType::Creature] {
            if !result.card_types.contains(&card_type) {
                result.card_types.push(card_type);
            }
        }
    }
    // Displaced Dinosaurs' entry animations: creature type and subtype (layer 4), base
    // power/toughness (layer 7b) timestamped as the object entered.
    for animation in &target_object.entry_animations {
        if !result.card_types.contains(&CardType::Creature) {
            result.card_types.push(CardType::Creature);
        }
        if !result.subtypes.contains(&animation.subtype) {
            result.subtypes.push(animation.subtype.clone());
        }
        result.power = animation.power;
        result.toughness = animation.toughness;
    }
    let entry_animated = !target_object.entry_animations.is_empty();
    let target_timestamp = simulation.state.card(card)?.object_id.get();
    // Keyword grants to creatures (layer 6) apply after animation (layer 4).
    let mut creature_grants = Vec::new();
    // Basic land types every land gains (layer 4, Yavimaya, Cradle of Growth).
    let mut land_types = Vec::new();
    // "Creatures you control get +N/+M" (layer 7c, The Immortal Sun).
    let mut anthem = (0i32, 0i32);
    // "Colorless creatures you control get +N/+M" (layer 7c, Forsaken Monument).
    let mut colorless_anthem = (0i32, 0i32);
    // "Equipped creature gets +1/+1 for each color among permanents you control" (layer 7c,
    // Conqueror's Flail attached to this permanent).
    let mut equipment_boost = 0i32;

    for source in simulation.state.cards_in(Zone::Battlefield) {
        let source_definition = &simulation.definitions[source];
        let source_object = simulation.state.object(*source)?;
        if source_object.abilities_removed {
            continue;
        }
        let source_controller = source_object.controller;
        for ability in &source_definition.abilities {
            if ability.kind != AbilityKind::Static {
                continue;
            }
            for effect in &ability.effects {
                if let Effect::AllLandsHaveBasicLandType { subtype } = effect {
                    land_types.push(subtype.clone());
                    continue;
                }
                if let Effect::StaticSourceKeyword { keyword } = effect {
                    if *source == card {
                        result.add_keyword(*keyword);
                    }
                    continue;
                }
                // The Construct token's "+1/+1 for each artifact you control" (layer 7c).
                if *effect == Effect::BoostSourcePerArtifactYouControl {
                    if *source == card {
                        let artifacts =
                            etali_saga::artifacts_controlled(simulation, source_controller)?;
                        anthem.0 = anthem.0.checked_add(artifacts).context("boost overflow")?;
                        anthem.1 = anthem.1.checked_add(artifacts).context("boost overflow")?;
                    }
                    continue;
                }
                if let Effect::BoostCreaturesYouControl { power, toughness } = effect {
                    if target_object.controller == source_controller {
                        anthem.0 = anthem.0.checked_add(*power).context("anthem overflow")?;
                        anthem.1 = anthem
                            .1
                            .checked_add(*toughness)
                            .context("anthem overflow")?;
                    }
                    continue;
                }
                if *effect == Effect::BoostEquippedCreaturePerColorAmongPermanentsYouControl {
                    if source_object.attached_to == Some(simulation.state.card(card)?.object_id) {
                        let colors =
                            i32::try_from(colors_among_permanents(simulation, source_controller)?)
                                .context("color count exceeds i32")?;
                        equipment_boost = equipment_boost
                            .checked_add(colors)
                            .context("equipment boost overflow")?;
                    }
                    continue;
                }
                if let Effect::BoostColorlessCreaturesYouControl { power, toughness } = effect {
                    if target_object.controller == source_controller {
                        colorless_anthem.0 = colorless_anthem
                            .0
                            .checked_add(*power)
                            .context("anthem overflow")?;
                        colorless_anthem.1 = colorless_anthem
                            .1
                            .checked_add(*toughness)
                            .context("anthem overflow")?;
                    }
                    continue;
                }
                if let Effect::GrantKeywordToCreatures {
                    keyword,
                    controller,
                } = effect
                {
                    let controller_matches = match controller {
                        ControllerPredicate::You => target_object.controller == source_controller,
                        ControllerPredicate::Opponent => {
                            target_object.controller != source_controller
                        }
                        ControllerPredicate::Any => true,
                    };
                    if controller_matches {
                        creature_grants.push(*keyword);
                    }
                    continue;
                }
                let Effect::AnimatePermanents {
                    condition,
                    filter,
                    power,
                    toughness,
                    subtype,
                    keywords,
                    combat_damage_draw,
                } = effect
                else {
                    continue;
                };
                if *condition == TurnCondition::YourTurn
                    && simulation.state.turn.active_player != source_controller
                {
                    continue;
                }
                let controller_matches = match filter.controller {
                    ControllerPredicate::You => target_object.controller == source_controller,
                    ControllerPredicate::Opponent => target_object.controller != source_controller,
                    ControllerPredicate::Any => true,
                };
                let type_matches = filter.card_types.is_empty()
                    || filter
                        .card_types
                        .iter()
                        .any(|card_type| definition.card_types.contains(card_type));
                let excluded = filter
                    .excluded_subtypes
                    .iter()
                    .any(|subtype| definition.subtypes.contains(subtype));
                let mana_value = mana_value(&definition.mana_cost)?;
                if !controller_matches
                    || filter.token
                    || (filter.untapped && target_object.tapped)
                    || !type_matches
                    || excluded
                    || filter
                        .minimum_mana_value
                        .is_some_and(|minimum| mana_value < u32::from(minimum))
                {
                    continue;
                }
                if !result.card_types.contains(&CardType::Creature) {
                    result.card_types.push(CardType::Creature);
                }
                if !result.subtypes.contains(subtype) {
                    result.subtypes.push(subtype.clone());
                }
                // Layer 7b in timestamp order: object ids follow battlefield entry order, so
                // an entry animation set before this source entered is overridden, a later one
                // is not.
                if !entry_animated
                    || simulation.state.card(*source)?.object_id.get() > target_timestamp
                {
                    result.power = *power;
                    result.toughness = *toughness;
                }
                result.haste |= keywords.contains(&Keyword::Haste);
                result.indestructible |= keywords.contains(&Keyword::Indestructible);
                result.flying |= keywords.contains(&Keyword::Flying);
                result.reach |= keywords.contains(&Keyword::Reach);
                result.trample |= keywords.contains(&Keyword::Trample);
                result.combat_damage_draw = result
                    .combat_damage_draw
                    .checked_add(u32::from(*combat_damage_draw))
                    .context("combat-draw count overflow")?;
            }
        }
    }

    if result.card_types.contains(&CardType::Land) {
        for subtype in land_types {
            if !result.subtypes.contains(&subtype) {
                result.subtypes.push(subtype);
            }
        }
    }
    if result.card_types.contains(&CardType::Creature) {
        for keyword in creature_grants {
            result.add_keyword(keyword);
        }
        result.power = result
            .power
            .checked_add(anthem.0)
            .context("power overflow")?;
        result.toughness = result
            .toughness
            .checked_add(anthem.1)
            .context("toughness overflow")?;
        result.power = result
            .power
            .checked_add(equipment_boost)
            .context("power overflow")?;
        result.toughness = result
            .toughness
            .checked_add(equipment_boost)
            .context("toughness overflow")?;
        if colorless_anthem != (0, 0) && is_colorless_permanent(simulation, card) {
            result.power = result
                .power
                .checked_add(colorless_anthem.0)
                .context("power overflow")?;
            result.toughness = result
                .toughness
                .checked_add(colorless_anthem.1)
                .context("toughness overflow")?;
        }
    }
    // "Gets +X/+X until end of turn" (layer 7c, Finale of Devastation's X >= 10 pump,
    // `resolve_finale`). It is locked in on the object, so it still applies if the object
    // stops being a creature (the power/toughness then simply goes unused); it ends in cleanup
    // and with the object (`GameState::finish_turn`, CR 400.7).
    if let Some((power, toughness)) = target_object.boost_until_end_of_turn {
        result.power = result.power.checked_add(power).context("power overflow")?;
        result.toughness = result
            .toughness
            .checked_add(toughness)
            .context("toughness overflow")?;
    }
    for keyword in target_object
        .granted_keywords
        .iter()
        .chain(target_object.keywords_until_next_turn_of.keys())
    {
        result.add_keyword(*keyword);
    }
    let counters = target_object
        .counters
        .get("PlusOnePlusOne")
        .copied()
        .unwrap_or_default()
        .checked_add(
            target_object
                .counters
                .get("+1/+1")
                .copied()
                .unwrap_or_default(),
        )
        .context("counter total overflow")?;
    let counter_bonus = i32::try_from(counters).context("counter total exceeds i32")?;
    result.power = result
        .power
        .checked_add(counter_bonus)
        .context("power overflow")?;
    result.toughness = result
        .toughness
        .checked_add(counter_bonus)
        .context("toughness overflow")?;
    Ok(result)
}

fn mana_value(cost: &[ManaSymbol]) -> Result<u32> {
    cost.iter().try_fold(0u32, |total, symbol| {
        let value = match symbol {
            ManaSymbol::Generic(amount) => u32::from(*amount),
            // X is 0 everywhere but on the stack (CR 202.3e).
            ManaSymbol::X => 0,
            _ => 1,
        };
        total.checked_add(value).context("mana value overflow")
    })
}

/// Oracle attack-target hook (`oracle::DecisionKind::AttackTarget`): the policy's split
/// (`assign_attack_targets`), or every attacker at one living opponent.
fn oracle_attack_targets(
    simulation: &mut Simulation,
    policy: Vec<PlayerId>,
) -> Result<Vec<PlayerId>> {
    if !oracle::active() || policy.is_empty() {
        return Ok(policy);
    }
    let mut options = vec![policy.clone()];
    for opponent in &simulation.living_opponents {
        let all = vec![*opponent; policy.len()];
        if !options.contains(&all) {
            options.push(all);
        }
    }
    let index = oracle::decide(oracle::DecisionKind::AttackTarget, options.len(), || {
        options
            .iter()
            .map(|targets| {
                targets
                    .iter()
                    .map(|player| format!("{player:?}"))
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .collect()
    });
    apply_oracle_resample(&mut simulation.state)?;
    Ok(options.swap_remove(index))
}

fn combat_phase(simulation: &mut Simulation) -> Result<()> {
    transition_to(simulation, Phase::Combat, Step::BeginCombat)?;
    simulation.state.turn.begin_combat();
    crew_vehicles(simulation)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(());
    }
    transition_to(simulation, Phase::Combat, Step::DeclareAttackers)?;
    if simulation.living_opponents.is_empty() {
        return Ok(());
    }
    let mut attackers = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let object = simulation.state.object(card)?;
        let characteristics = dynamic_characteristics(simulation, card)?;
        if object.controller == GOLDFISH_PLAYER
            && characteristics.card_types.contains(&CardType::Creature)
            && !object.tapped
            && (!object.summoning_sick || characteristics.haste)
        {
            // Vigilance (CR 702.20b): attacking doesn't cause the creature to tap.
            if !characteristics.vigilance {
                tap_permanent(simulation, card)?;
            }
            attackers.push((card, characteristics));
        }
    }

    let targets = assign_attack_targets(simulation, &attackers)?;
    let targets = oracle_attack_targets(simulation, targets)?;
    if let Some(turn) = simulation.metrics.current() {
        turn.attackers += u32::try_from(attackers.len()).context("attacker count overflow")?;
    }
    resolve_pending_abilities(simulation)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(());
    }
    if !attackers.is_empty() {
        let attacking: Vec<CardInstanceId> = attackers.iter().map(|(card, _)| *card).collect();
        for cube in simulation.state.cards_in(Zone::Battlefield).to_vec() {
            let object = simulation.state.object(cube)?;
            if object.controller != GOLDFISH_PLAYER || object.abilities_removed {
                continue;
            }
            let triggers = simulation.definitions[&cube]
                .abilities
                .iter()
                .filter(|ability| crate::ir::is_cosmic_cube_trigger(ability))
                .count();
            for _ in 0..triggers {
                resolve_cosmic_cube_trigger(simulation, &attacking)?;
                if simulation.outcome != GoldfishOutcome::TurnLimit {
                    return Ok(());
                }
            }
        }
    }
    // Declare blockers (versus mode only: passive goldfish opponents never block), then
    // the "attack you and aren't blocked" triggers (Coveted Jewel) of the defenders.
    let blocks = if simulation.versus.is_some() {
        let attacks: Vec<(CardInstanceId, PlayerId)> = attackers
            .iter()
            .map(|(card, _)| *card)
            .zip(targets.iter().copied())
            .collect();
        let blocks = versus::declare_blockers(simulation, &attacks)?;
        versus::unblocked_attack_triggers(simulation, &attacks, &blocks)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
        blocks
    } else {
        BTreeMap::new()
    };
    transition_to(simulation, Phase::Combat, Step::CombatDamage)?;
    let attacking: Vec<CardInstanceId> = attackers.iter().map(|(card, _)| *card).collect();
    let (draw_count, mole_triggers) =
        combat_damage_step(simulation, &attacking, &targets, &blocks)?;
    if !simulation.living_opponents.is_empty() {
        for _ in 0..draw_count {
            if simulation
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .is_empty()
            {
                simulation.outcome = GoldfishOutcome::EmptyLibrary;
                return Ok(());
            }
            simulation.state.draw_card(GOLDFISH_PLAYER)?;
            simulation.cards_drawn += 1;
        }
        for _ in mole_triggers {
            resolve_mole_module_trigger(simulation)?;
            if simulation.outcome != GoldfishOutcome::TurnLimit {
                return Ok(());
            }
        }
    }
    while simulation.state.turn.phase == Phase::Combat {
        simulation.state.turn.finish_combat();
    }
    simulation.state.validate_invariants()?;
    Ok(())
}

/// The goldfish's combat damage step: each attacker still on the battlefield under the
/// goldfish's control and still a creature deals damage equal to its current power to the
/// player it attacks, unless it was blocked (`blocks`, versus mode only): a blocked attacker
/// deals its damage to its blocker instead, a trampler only the excess over lethal damage to
/// the player (`versus::blocked_player_damage`), and the blocked pairs exchange damage
/// (`versus::exchange_blocked_damage`). Then defenders at 0 life, 10 poison, or 21 commander
/// damage leave the game. Returns the combat-damage draws and the Mole Module triggers, which
/// the caller resolves. With no blocks this is exactly the passive goldfish combat.
fn combat_damage_step(
    simulation: &mut Simulation,
    attackers: &[CardInstanceId],
    targets: &[PlayerId],
    blocks: &BTreeMap<CardInstanceId, CardInstanceId>,
) -> Result<(u32, Vec<CardInstanceId>)> {
    let defenders: BTreeSet<PlayerId> = targets.iter().copied().collect();
    let mut life_before_damage = BTreeMap::new();
    for defender in &defenders {
        life_before_damage.insert(*defender, simulation.state.player(*defender)?.life);
    }
    let mut draw_count = 0u32;
    let mut mole_triggers = Vec::new();
    for (card, target) in attackers.iter().copied().zip(targets.iter().copied()) {
        // Combat damage uses the attacker's characteristics now (CR 510.1): triggers that
        // resolved after attackers were declared (tap triggers, Cosmic Cube's free cast) may
        // have changed them, and an attacker that left the battlefield or stopped being a
        // creature deals no combat damage.
        if simulation.state.zone_of(card)? != Zone::Battlefield
            || simulation.state.object(card)?.controller != GOLDFISH_PLAYER
        {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, card)?;
        if !characteristics.card_types.contains(&CardType::Creature) {
            continue;
        }
        let damage = match blocks.get(&card) {
            Some(blocker) => {
                versus::blocked_player_damage(simulation, card, *blocker, &characteristics)?
            }
            None => characteristics.power.max(0),
        };
        if damage == 0 {
            continue;
        }
        // "Whenever this Vehicle deals combat damage to a player" (Mole Module), unless it
        // lost its abilities.
        if !simulation.state.object(card)?.abilities_removed {
            for ability in &simulation.definitions[&card].abilities {
                if crate::ir::is_mole_module_trigger(ability) {
                    mole_triggers.push(card);
                }
            }
        }
        let life = simulation.state.player(target)?.life;
        simulation.state.player_mut(target)?.life =
            life.checked_sub(damage).context("life total underflow")?;
        // Etali, Primal Sickness: "that player gets that many poison counters".
        if etali_saga::is_poison_attacker(simulation, card) {
            let player = simulation.state.player_mut(target)?;
            player.poison = player
                .poison
                .checked_add(damage as u32)
                .context("poison overflow")?;
            etali_saga::count(simulation, "etali_poison_hits");
        }
        if card == simulation.commander {
            let current = simulation.commander_damage.entry(target).or_default();
            *current = current
                .checked_add(damage as u32)
                .context("commander damage overflow")?;
        }
        draw_count = draw_count
            .checked_add(characteristics.combat_damage_draw)
            .context("combat draw overflow")?;
    }
    if !blocks.is_empty() {
        versus::exchange_blocked_damage(simulation, blocks)?;
    }
    let mut dealt = 0i32;
    let mut overkill = 0i32;
    for (defender, before) in life_before_damage {
        let after = simulation.state.player(defender)?.life;
        dealt = dealt.saturating_add(before.saturating_sub(after).max(0));
        overkill = overkill.saturating_add((-after).max(0));
        let life_lost = after <= 0 || simulation.state.player(defender)?.poison >= POISON_LIMIT;
        let commander_lost = simulation
            .commander_damage
            .get(&defender)
            .copied()
            .unwrap_or_default()
            >= 21;
        if life_lost || commander_lost {
            simulation.living_opponents.remove(&defender);
            simulation.state.player_mut(defender)?.eliminated = true;
        }
    }
    etali_saga::remove_cards_of_eliminated_owners(simulation)?;
    let living_after = simulation.living_opponents.len();
    if let Some(turn) = simulation.metrics.current() {
        turn.combat_damage = turn
            .combat_damage
            .saturating_add(u32::try_from(dealt).unwrap_or(u32::MAX));
        turn.overkill = turn
            .overkill
            .saturating_add(u32::try_from(overkill).unwrap_or(u32::MAX));
        turn.opponents_alive_end = u32::try_from(living_after).unwrap_or(u32::MAX);
    }
    if simulation.living_opponents.is_empty() {
        simulation.outcome = GoldfishOutcome::OpponentsDefeated;
    }
    Ok((draw_count, mole_triggers))
}

/// Goldfish attack-assignment policy (CR 508.1b: each attacker chooses which defending player
/// it attacks). Goldfish opponents never block, so the declared power of each attacker is the
/// damage it is expected to deal. Opponents are considered from the lowest life total up (ties:
/// player order); for each, if the still-unassigned attackers can kill it, the subset with the
/// smallest total power that is still lethal is assigned to it (minimal overkill, ties broken
/// deterministically by the subset-sum table). Attackers that cannot finish another opponent all
/// attack the lowest-life opponent still standing, so the leftover damage sets up the next kill.
/// Commander damage is tracked per defender as before; the 21-point rule is not planned for
/// (it can only make an opponent die sooner than planned). This replaces "everyone attacks the
/// first living opponent", which wasted lethal overkill on an opponent who was already dead.
fn assign_attack_targets(
    simulation: &Simulation,
    attackers: &[(CardInstanceId, DynamicCharacteristics)],
) -> Result<Vec<PlayerId>> {
    let mut opponents = Vec::new();
    for opponent in &simulation.living_opponents {
        opponents.push((simulation.state.player(*opponent)?.life, *opponent));
    }
    opponents.sort();
    let Some(&(_, fallback)) = opponents.first() else {
        return Ok(Vec::new());
    };
    let powers: Vec<u32> = attackers
        .iter()
        .map(|(_, characteristics)| u32::try_from(characteristics.power.max(0)).unwrap_or(0))
        .collect();
    let mut assigned: Vec<Option<PlayerId>> = vec![None; attackers.len()];
    // Poison attackers (Etali, Primal Sickness) first: each alone kills the opponent with the
    // most life whose poison count its power completes (`POISON_LIMIT`), so life damage is
    // spent on the others.
    let mut poisoned = BTreeSet::new();
    let mut poison_attackers: Vec<usize> = (0..attackers.len())
        .filter(|index| etali_saga::is_poison_attacker(simulation, attackers[*index].0))
        .collect();
    poison_attackers.sort_by_key(|index| std::cmp::Reverse(powers[*index]));
    for index in poison_attackers {
        let mut best: Option<(i32, PlayerId)> = None;
        for (life, opponent) in &opponents {
            let poison = simulation.state.player(*opponent)?.poison;
            if poisoned.contains(opponent)
                || powers[index] < POISON_LIMIT.saturating_sub(poison)
                || u32::try_from(*life).is_ok_and(|life| life <= powers[index])
            {
                continue;
            }
            if best.is_none_or(|(best_life, _)| *life > best_life) {
                best = Some((*life, *opponent));
            }
        }
        if let Some((_, opponent)) = best {
            assigned[index] = Some(opponent);
            poisoned.insert(opponent);
        }
    }
    let opponents: Vec<(i32, PlayerId)> = opponents
        .into_iter()
        .filter(|(_, opponent)| !poisoned.contains(opponent))
        .collect();
    let mut next_standing = None;
    for (life, opponent) in opponents {
        let unassigned: Vec<usize> = (0..attackers.len())
            .filter(|index| assigned[*index].is_none() && powers[*index] > 0)
            .collect();
        let mut needed = u32::try_from(life.max(1)).unwrap_or(u32::MAX);
        // Versus mode (V9): each potential blocker is assumed to stop one of the largest
        // still-unassigned attackers, so the lethal subset must cover their power too.
        if simulation.versus.is_some() {
            let blockers = versus::potential_blockers(simulation, opponent)?;
            let mut largest: Vec<u32> = unassigned.iter().map(|index| powers[*index]).collect();
            largest.sort_unstable_by(|a, b| b.cmp(a));
            needed = needed.saturating_add(largest.iter().take(blockers).sum());
        }
        match minimal_lethal_subset(&unassigned, &powers, needed) {
            Some(subset) => {
                for index in subset {
                    assigned[index] = Some(opponent);
                }
            }
            None => {
                next_standing.get_or_insert(opponent);
            }
        }
    }
    let leftover = next_standing.unwrap_or(fallback);
    Ok(assigned
        .into_iter()
        .map(|target| target.unwrap_or(leftover))
        .collect())
}

/// Among `candidates` (indexes into `powers`), the subset whose total power is the smallest
/// value at least `needed`; `None` if even all of them fall short. Deterministic: a 0/1
/// subset-sum table over candidates in order, each reachable sum remembering the first way
/// it was reached.
fn minimal_lethal_subset(candidates: &[usize], powers: &[u32], needed: u32) -> Option<Vec<usize>> {
    let total: u32 = candidates.iter().map(|index| powers[*index]).sum();
    if total < needed {
        return None;
    }
    let size = usize::try_from(total).ok()? + 1;
    // reached[sum] = Some((candidate position that first reached it, previous sum)).
    let mut reached: Vec<Option<(usize, usize)>> = vec![None; size];
    let mut reachable = vec![false; size];
    reachable[0] = true;
    for (position, index) in candidates.iter().enumerate() {
        let power = usize::try_from(powers[*index]).ok()?;
        for sum in (power..size).rev() {
            if !reachable[sum] && reachable[sum - power] {
                reachable[sum] = true;
                reached[sum] = Some((position, sum - power));
            }
        }
    }
    let needed = usize::try_from(needed).ok()?;
    let mut sum = (needed..size).find(|sum| reachable[*sum])?;
    let mut subset = Vec::new();
    while sum > 0 {
        let (position, previous) = reached[sum]?;
        subset.push(candidates[position]);
        sum = previous;
    }
    Some(subset)
}

/// The beginning-of-combat crew policy (see `is_vehicle_historic_part`): crew each eligible
/// Vehicle the goldfish player controls, in battlefield order, when it is a net damage gain.
fn crew_vehicles(simulation: &mut Simulation) -> Result<()> {
    for vehicle in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let Some(Cost::CrewPower(crew)) = simulation.definitions[&vehicle]
            .abilities
            .iter()
            .find(|ability| crate::ir::is_crew_ability(ability))
            .map(|ability| ability.cost.clone())
        else {
            continue;
        };
        let object = simulation.state.object(vehicle)?;
        let characteristics = dynamic_characteristics(simulation, vehicle)?;
        if object.controller != GOLDFISH_PLAYER
            || object.tapped
            || object.abilities_removed
            || object.summoning_sick
            || characteristics.card_types.contains(&CardType::Creature)
        {
            continue;
        }
        // (can attack this turn, power, card) for each other untapped creature with power.
        let mut candidates = Vec::new();
        for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
            let object = simulation.state.object(card)?;
            let creature = dynamic_characteristics(simulation, card)?;
            if card == vehicle
                || object.controller != GOLDFISH_PLAYER
                || object.tapped
                || !creature.card_types.contains(&CardType::Creature)
                || creature.power <= 0
            {
                continue;
            }
            let attacks = !object.summoning_sick || creature.haste;
            candidates.push((attacks, creature.power, card));
        }
        // Non-attackers strongest first, then attackers weakest first (stable on ties).
        candidates.sort_by(|left, right| match (left.0, right.0) {
            (false, false) => right.1.cmp(&left.1),
            (true, true) => left.1.cmp(&right.1),
            (attacks, _) => attacks.cmp(&right.0),
        });
        let mut chosen = Vec::new();
        let mut total = 0i32;
        let mut lost = 0i32;
        for (attacks, power, card) in candidates {
            if total >= i32::from(crew) {
                break;
            }
            total = total.checked_add(power).context("crew power overflow")?;
            if attacks {
                lost = lost.checked_add(power).context("crew power overflow")?;
            }
            chosen.push(card);
        }
        if total < i32::from(crew) {
            continue;
        }
        // Oracle (`DecisionKind::Force`): crew when the policy declines (the crew's attack is
        // worth at least the vehicle's), or skip a crew it makes.
        let policy = lost < characteristics.power;
        let crews = oracle_yes_no(oracle::DecisionKind::Force, policy, || {
            format!("crew {}", simulation.definitions[&vehicle].name)
        });
        apply_oracle_resample(&mut simulation.state)?;
        if !crews {
            continue;
        }
        for card in chosen {
            tap_permanent(simulation, card)?;
        }
        // Tap triggers resolve before the crew ability (which was put on the stack after
        // its cost was paid, below them).
        resolve_pending_abilities(simulation)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
        if simulation.state.zone_of(vehicle)? == Zone::Battlefield {
            simulation.state.object_mut(vehicle)?.crewed = true;
        }
    }
    Ok(())
}

/// A card the goldfish casts without paying its mana cost when an effect offers it (Cosmic
/// Cube's attack trigger, Trumpeting Carnosaur's discover): a castable (`is_castable_card`)
/// nonland permanent card with a mana cost without `{X}` that is not an Aura and has no other
/// face. Instants, sorceries, Auras (whose target the free cast would need), and every other
/// card are never cast this way (declining is always legal).
fn is_free_castable_permanent(definition: &CardDefinition) -> bool {
    is_castable_card(definition)
        && is_nonland_permanent(definition)
        && !definition.subtypes.contains(&crate::ir::Subtype::Aura)
        && !definition.mana_cost.is_empty()
        && !definition.mana_cost.contains(&ManaSymbol::X)
        && definition.other_face.is_none()
}

/// Resolve a Discover N (Trumpeting Carnosaur's ETB trigger, `Effect::Discover`) for the
/// goldfish player, in XMage's `DiscoverEffect` order:
///
/// 1. Cards are exiled from the top of the library one at a time until a nonland card with
///    mana value N or less is exiled (or the library runs out).
/// 2. Policy for that card: cast it without paying its mana cost if it is a free-castable
///    permanent (`is_free_castable_permanent`: casting a permanent the goldfish would cast
///    anyway for free saves its whole mana cost); otherwise put it into the hand (always
///    legal: sorceries, Auras, and held cards).
/// 3. The other exiled cards go to the bottom of the library in a random order drawn from the
///    game RNG.
///
/// The cast spell then resolves (it is the top object): it enters through the shared entry
/// path and `simulation.resolving_cast` is set, so the caller (`resolve_top_ability`) queues
/// its "if you cast it" and other entry triggers above everything still pending and then
/// clears it. Exiled cards are never anything but on their way to the hand, the stack, or the
/// library bottom, and nothing in a goldfish game looks at exile in between, so the exile
/// step is left implicit: the cards stay in the library until they are moved (the same final
/// zones and order).
fn resolve_discover(simulation: &mut Simulation, amount: u8) -> Result<()> {
    let library: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .iter()
        .rev()
        .copied()
        .collect();
    let mut exiled = Vec::new();
    let mut discovered = None;
    for card in library {
        let definition = &simulation.definitions[&card];
        if simulation.state.card(card)?.commander {
            bail!("a commander in the library has no goldfish discover support");
        }
        if !definition.card_types.contains(&CardType::Land)
            && mana_value(&definition.mana_cost)? <= u32::from(amount)
        {
            discovered = Some(card);
            break;
        }
        exiled.push(card);
    }
    let cast = discovered.filter(|card| is_free_castable_permanent(&simulation.definitions[card]));
    // Oracle (`DecisionKind::FreeCast`): put a free-castable hit into the hand instead.
    let cast = cast.filter(|card| {
        oracle_yes_no(oracle::DecisionKind::FreeCast, true, || {
            format!("discover cast {}", simulation.definitions[card].name)
        })
    });
    match (discovered, cast) {
        (Some(card), Some(_)) => {
            simulation.state.move_card(card, Zone::Stack)?;
            simulation.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
            // A cast: Forsaken Monument's "whenever you cast a colorless spell" triggers.
            resolve_colorless_cast_triggers(simulation, card)?;
        }
        (Some(card), None) => {
            simulation
                .state
                .move_card(card, Zone::Hand(GOLDFISH_PLAYER))?;
        }
        (None, _) => {}
    }
    simulation
        .state
        .rng
        .shuffle_keyed(crate::game::RngStream::BottomOrder, &mut exiled);
    for card in exiled {
        simulation
            .state
            .move_within_library_to_bottom(GOLDFISH_PLAYER, card)?;
    }
    apply_oracle_resample(&mut simulation.state)?;
    if let Some(card) = cast {
        simulation.state.enter_battlefield(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            EntryChoice::FirstLegal,
            false,
        )?;
        simulation.permanents_cast += 1;
        simulation.resolving_cast = Some(card);
    }
    Ok(())
}

/// Resolve one Cosmic Cube attack trigger (see `is_cube_rings_part` for the policy).
fn resolve_cosmic_cube_trigger(
    simulation: &mut Simulation,
    attackers: &[CardInstanceId],
) -> Result<()> {
    let mut greatest: Option<i32> = None;
    for card in attackers {
        if simulation.state.zone_of(*card)? != Zone::Battlefield
            || simulation.state.object(*card)?.controller != GOLDFISH_PLAYER
        {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature) {
            greatest = Some(greatest.map_or(characteristics.power, |value| {
                value.max(characteristics.power)
            }));
        }
    }
    let greatest = i64::from(greatest.unwrap_or(0));
    let looked: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .iter()
        .rev()
        .take(6)
        .copied()
        .collect();
    let mut best: Option<(u32, CardInstanceId)> = None;
    let mut eligible: Vec<(u32, CardInstanceId)> = Vec::new();
    for card in &looked {
        let definition = &simulation.definitions[card];
        if !is_free_castable_permanent(definition) {
            continue;
        }
        let value = mana_value(&definition.mana_cost)?;
        if i64::from(value) <= greatest {
            eligible.push((value, *card));
        }
        if i64::from(value) <= greatest && best.is_none_or(|(best_value, _)| value > best_value) {
            best = Some((value, *card));
        }
    }
    // Oracle (`DecisionKind::Target`): another eligible card among the six (highest mana
    // value first, one per name, at most 4 alternatives) or none.
    if let Some((_, pick)) = best
        && oracle::active()
    {
        eligible.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        let mut options: Vec<(Option<(u32, CardInstanceId)>, String)> = Vec::new();
        let name =
            |card: &CardInstanceId| format!("cube cast {}", simulation.definitions[card].name);
        options.push((best, name(&pick)));
        for (value, card) in &eligible {
            let label = name(card);
            if options.len() < 5 && options.iter().all(|(_, seen)| *seen != label) {
                options.push((Some((*value, *card)), label));
            }
        }
        options.push((None, "cube cast nothing".to_owned()));
        let index = oracle::decide(oracle::DecisionKind::Target, options.len(), || {
            options.iter().map(|(_, label)| label.clone()).collect()
        });
        best = options[index].0;
    }
    if let Some((_, card)) = best {
        simulation.state.move_card(card, Zone::Stack)?;
        simulation.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
        // A cast: Forsaken Monument's "whenever you cast a colorless spell" triggers.
        resolve_colorless_cast_triggers(simulation, card)?;
    }
    let mut rest: Vec<CardInstanceId> = looked
        .into_iter()
        .filter(|card| best.is_none_or(|(_, cast)| cast != *card))
        .collect();
    simulation
        .state
        .rng
        .shuffle_keyed(crate::game::RngStream::BottomOrder, &mut rest);
    for card in rest {
        simulation
            .state
            .move_within_library_to_bottom(GOLDFISH_PLAYER, card)?;
    }
    apply_oracle_resample(&mut simulation.state)?;
    let Some((_, card)) = best else {
        simulation.state.validate_invariants()?;
        return Ok(());
    };
    let before = battlefield_objects(simulation)?;
    simulation.state.enter_battlefield(
        card,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        EntryChoice::FirstLegal,
        false,
    )?;
    simulation.permanents_cast += 1;
    simulation.resolving_cast = Some(card);
    queue_entry_triggers(simulation, &before)?;
    simulation.resolving_cast = None;
    resolve_pending_abilities(simulation)?;
    simulation.state.validate_invariants()?;
    Ok(())
}

/// Resolve one Mole Module trigger (see `is_vehicle_historic_part`): mill four (fewer if the
/// library is smaller), then put the milled permanent card with the highest mana value
/// (ties: the first milled) that is still in the graveyard onto the battlefield; its entry
/// triggers resolve next.
fn resolve_mole_module_trigger(simulation: &mut Simulation) -> Result<()> {
    let milled = simulation.state.mill_up_to(GOLDFISH_PLAYER, 4)?;
    let mut best: Option<(u32, CardInstanceId)> = None;
    // Oracle only: every eligible milled card, ranked like the policy (highest mana value,
    // then mill order).
    let mut eligible: Vec<(u32, CardInstanceId)> = Vec::new();
    for card in milled {
        let definition = &simulation.definitions[&card];
        // Held cards are never cast or put onto the battlefield: nonland held permanents
        // (`is_castable_card`, e.g. Coercive Portal) stay in the graveyard. Urza's Saga (a
        // land) and Etali are put and run `etali_saga`.
        if simulation.state.zone_of(card)? != Zone::Graveyard(GOLDFISH_PLAYER)
            || !crate::game::is_permanent_card(definition)
            || (is_nonland_permanent(definition)
                && !definition.card_types.contains(&CardType::Land)
                && !is_castable_card(definition))
        {
            continue;
        }
        // An Aura put onto the battlefield (not cast) needs a permanent it can enchant as it
        // enters; with none it cannot be put (CR 303.4g) and stays in the graveyard.
        if is_aura_ramp_card(definition)
            && aura_land_target(simulation, crate::ir::is_utopia_sprawl_card(definition))?.is_none()
        {
            continue;
        }
        let value = mana_value(&definition.mana_cost)?;
        if oracle::active() {
            eligible.push((value, card));
        }
        if best.is_none_or(|(best_value, _)| value > best_value) {
            best = Some((value, card));
        }
    }
    let Some((_, card)) = best else {
        return Ok(());
    };
    // Oracle (`DecisionKind::Target`, Critic A round 3): another eligible milled card (one per
    // name, at most 4 alternatives). The milled cards are already in the graveyard, so the
    // resample leaks nothing.
    let card = if oracle::active() {
        eligible.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        let cards: Vec<CardInstanceId> = eligible.iter().map(|(_, card)| *card).collect();
        let chosen = choose_by_name(
            oracle::DecisionKind::Target,
            card,
            &cards,
            |card| format!("mole put {}", simulation.definitions[card].name),
            Some(4),
        )
        .unwrap_or(card);
        apply_oracle_resample(&mut simulation.state)?;
        chosen
    } else {
        card
    };
    let before = battlefield_objects(simulation)?;
    if is_aura_ramp_card(&simulation.definitions[&card]) {
        enter_aura_attached(simulation, card)?;
    } else {
        simulation.state.enter_battlefield(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            EntryChoice::FirstLegal,
            false,
        )?;
    }
    check_player_defeat(simulation, GOLDFISH_PLAYER)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(());
    }
    queue_entry_triggers(simulation, &before)?;
    resolve_pending_abilities(simulation)
}

fn expand_deck(deck: &CompiledDeck) -> Result<Vec<CardDefinition>> {
    let mut definitions = Vec::with_capacity(deck.total_cards);
    for card in &deck.cards {
        let definition = card
            .definition
            .as_ref()
            .with_context(|| format!("{} has no compiled definition", card.name))?;
        for _ in 0..card.quantity {
            definitions.push(definition.clone());
        }
    }
    Ok(definitions)
}

fn percentile(values: &[Duration], percentile: usize) -> Duration {
    if values.is_empty() {
        return Duration::ZERO;
    }
    values[(values.len() - 1) * percentile / 100]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        importer::CompiledDeckCard,
        ir::{Subtype, Trigger, TriggerEvent},
    };

    fn ability(kind: AbilityKind, cost: Cost, effects: Vec<Effect>) -> Ability {
        Ability {
            kind,
            trigger: None,
            activation_condition: None,
            cost,
            targets: vec![],
            effects,
        }
    }

    fn commander_named(name: &str, cost: Vec<ManaSymbol>) -> CardDefinition {
        CardDefinition {
            name: name.into(),
            mana_cost: cost,
            supertypes: vec![Supertype::Legendary],
            card_types: vec![CardType::Creature],
            subtypes: vec![],
            power: 2,
            toughness: 2,
            abilities: vec![ability(
                AbilityKind::Mana,
                Cost::TapSource,
                vec![Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }],
            )],
            other_face: None,
        }
    }

    fn basic_land(name: &str, subtype: Subtype, mana: ManaSymbol) -> CardDefinition {
        CardDefinition {
            name: name.into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Land],
            subtypes: vec![subtype],
            power: 0,
            toughness: 0,
            abilities: vec![ability(
                AbilityKind::Mana,
                Cost::TapSource,
                vec![Effect::AddMana { mana, amount: 1 }],
            )],
            other_face: None,
        }
    }

    fn mana_rock(name: &str, cost: u8) -> CardDefinition {
        CardDefinition {
            name: name.into(),
            mana_cost: vec![ManaSymbol::Generic(cost)],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![ability(
                AbilityKind::Mana,
                Cost::TapSource,
                vec![Effect::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 1,
                }],
            )],
            other_face: None,
        }
    }

    fn enchantment(name: &str, cost: u8, subtypes: Vec<Subtype>) -> CardDefinition {
        let mut card = mana_rock(name, cost);
        card.card_types = vec![CardType::Enchantment];
        card.subtypes = subtypes;
        card
    }

    fn bello() -> CardDefinition {
        crate::generated::bello_bard_of_the_brambles::definition().clone()
    }

    fn birds() -> CardDefinition {
        crate::generated::birds_of_paradise::definition().clone()
    }

    fn city_of_brass() -> CardDefinition {
        CardDefinition {
            name: "City of Brass".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Land],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![
                ability(
                    AbilityKind::Mana,
                    Cost::TapSource,
                    vec![Effect::AddManaAnyColor { amount: 1 }],
                ),
                Ability {
                    kind: AbilityKind::Triggered,
                    trigger: Some(Trigger {
                        event: TriggerEvent::PermanentTapped,
                        condition: None,
                        scope: crate::ir::TriggerScope::Controller,
                    }),
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::DealDamage {
                        player: AffectedPlayer::Controller,
                        amount: 1,
                    }],
                },
            ],
            other_face: None,
        }
    }

    #[test]
    fn painland_planning_uses_each_color_and_avoids_damage_for_generic_costs() {
        let painland = crate::generated::karplusan_forest::definition();
        for (cost, index, mana, life) in [
            (ManaSymbol::Generic(1), 0, Mana::Colorless, 40),
            (ManaSymbol::Colorless, 0, Mana::Colorless, 40),
            (ManaSymbol::Red, 1, Mana::Red, 39),
            (ManaSymbol::Green, 2, Mana::Green, 39),
        ] {
            validate_runtime_capabilities(std::slice::from_ref(painland)).unwrap();
            let mut simulation =
                prepare_game(&[commander_named("Commander", vec![cost])], 0, 71).unwrap();
            let source = register_battlefield(&mut simulation, painland.clone());
            let plan = plan_mana_sources(&simulation, &[cost], 0)
                .unwrap()
                .expect("every native painland color must be usable");
            assert_eq!(plan, vec![(source, painland.abilities[index].clone())]);
            assert!(activate_available_mana(&mut simulation).unwrap());
            assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool,
                BTreeMap::from([(mana, 1)])
            );
            assert!(simulation.state.object(source).unwrap().tapped);
            assert!(simulation.ability_stack.is_empty());
        }
    }

    #[test]
    fn painland_damage_is_not_a_life_payment_cost_and_failed_taps_are_atomic() {
        let painland = crate::generated::karplusan_forest::definition();
        for life in [-1, 0, 1, 40] {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Red])],
                0,
                71,
            )
            .unwrap();
            let source = register_battlefield(&mut simulation, painland.clone());
            let player = simulation.state.player_mut(GOLDFISH_PLAYER).unwrap();
            player.life = life;
            player.life_payments_prohibited = true;
            let ability = &painland.abilities[1];
            let plan = plan_mana_sources(&simulation, &[ManaSymbol::Red], 0)
                .unwrap()
                .unwrap();
            assert_eq!(plan, vec![(source, ability.clone())]);
            assert!(pay_mana_activation_cost(&mut simulation, source, &ability.cost).unwrap());
            assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
            execute_mana_ability(&mut simulation, source, ability, None).unwrap();
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
                life - 1
            );
            assert!(!pay_mana_activation_cost(&mut simulation, source, &ability.cost).unwrap());
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
                life - 1
            );
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool,
                BTreeMap::from([(Mana::Red, 1)])
            );
        }
    }

    #[test]
    fn mana_plans_do_not_spend_opponent_sources_or_ignore_prior_damage() {
        for tapped_trigger in [false, true] {
            let commander = commander_named("Commander", vec![ManaSymbol::Red, ManaSymbol::Green]);
            let mut simulation = prepare_game(&[commander], 0, 71).unwrap();
            simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 1;
            let damaging = if tapped_trigger {
                crate::generated::city_of_brass::definition()
            } else {
                crate::generated::karplusan_forest::definition()
            };
            register_battlefield(&mut simulation, damaging.clone());
            register_battlefield(
                &mut simulation,
                crate::generated::mana_confluence::definition().clone(),
            );
            assert!(
                plan_mana_sources(&simulation, &[ManaSymbol::Red, ManaSymbol::Green], 0)
                    .unwrap()
                    .is_none()
            );
        }
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Red])],
            0,
            71,
        )
        .unwrap();
        let source = register_battlefield(
            &mut simulation,
            crate::generated::karplusan_forest::definition().clone(),
        );
        simulation.state.object_mut(source).unwrap().controller = OPPONENTS[0];
        assert!(
            plan_mana_sources(&simulation, &[ManaSymbol::Red], 0)
                .unwrap()
                .is_none()
        );
        assert!(!pay_mana_activation_cost(&mut simulation, source, &Cost::TapSource).unwrap());
        assert!(!simulation.state.object(source).unwrap().tapped);
    }

    #[test]
    fn grove_mana_gains_life_for_every_active_opponent_and_not_its_controller() {
        let grove = crate::generated::grove_of_the_burnwillows::definition();
        validate_runtime_capabilities(std::slice::from_ref(grove)).unwrap();
        let mut unsupported_loss = grove.clone();
        unsupported_loss.abilities[1].effects[1] = Effect::ChangeLife {
            player: AffectedPlayer::EachOpponent,
            amount: -1,
        };
        assert!(
            validate_runtime_capabilities(&[unsupported_loss])
                .unwrap_err()
                .to_string()
                .contains("opponent life loss is not yet executable")
        );
        for eliminated in 0..=3 {
            for (cost, mana, gain) in [
                (ManaSymbol::Generic(1), Mana::Colorless, 0),
                (ManaSymbol::Red, Mana::Red, 1),
                (ManaSymbol::Green, Mana::Green, 1),
            ] {
                let mut simulation =
                    prepare_game(&[commander_named("Commander", vec![cost])], 0, 71).unwrap();
                for opponent in &OPPONENTS[..eliminated] {
                    simulation.state.player_mut(*opponent).unwrap().eliminated = true;
                }
                let source = register_battlefield(&mut simulation, grove.clone());
                assert!(activate_available_mana(&mut simulation).unwrap());
                assert!(simulation.state.object(source).unwrap().tapped);
                assert!(simulation.ability_stack.is_empty());
                assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 40);
                assert_eq!(
                    simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool,
                    BTreeMap::from([(mana, 1)])
                );
                for (index, opponent) in OPPONENTS.iter().enumerate() {
                    assert_eq!(
                        simulation.state.player(*opponent).unwrap().life,
                        if index < eliminated { 40 } else { 40 + gain }
                    );
                }
            }
        }
    }

    fn register_battlefield(
        simulation: &mut Simulation,
        definition: CardDefinition,
    ) -> CardInstanceId {
        let card = simulation
            .state
            .register_card(
                definition.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Battlefield,
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(card, definition);
        card
    }

    fn search_spells() -> Vec<CardDefinition> {
        vec![
            crate::generated::natures_lore::definition().clone(),
            crate::generated::three_visits::definition().clone(),
            crate::generated::rampant_growth::definition().clone(),
            crate::generated::farseek::definition().clone(),
        ]
    }

    fn register_zone(
        simulation: &mut Simulation,
        definition: CardDefinition,
        owner: PlayerId,
        zone: Zone,
    ) -> CardInstanceId {
        let card = simulation
            .state
            .register_card(&definition.name, owner, zone, false)
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(card, definition);
        card
    }

    #[test]
    fn native_eight_fetches_pay_stack_and_resolve_with_captured_controller() {
        for fetch in fetches() {
            validate_runtime_capabilities(std::slice::from_ref(&fetch)).unwrap();
            for controller in [GOLDFISH_PLAYER, OPPONENTS[0]] {
                let mut simulation = prepare_game(
                    &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                    0,
                    71,
                )
                .unwrap();
                let source = register_zone(
                    &mut simulation,
                    fetch.clone(),
                    GOLDFISH_PLAYER,
                    Zone::Battlefield,
                );
                simulation.state.object_mut(source).unwrap().controller = controller;
                let land = fetch_test_land(&fetch);
                let selected =
                    register_zone(&mut simulation, land, controller, Zone::Library(controller));
                let old_object = simulation.state.card(source).unwrap().object_id;
                let mana = simulation
                    .state
                    .player(controller)
                    .unwrap()
                    .mana_pool
                    .clone();
                activate_search(&mut simulation, source, 0, controller).unwrap();
                assert_eq!(simulation.state.player(controller).unwrap().life, 39);
                assert_eq!(simulation.state.player(controller).unwrap().mana_pool, mana);
                assert_eq!(
                    simulation.state.zone_of(source).unwrap(),
                    Zone::Graveyard(GOLDFISH_PLAYER)
                );
                assert_ne!(simulation.state.card(source).unwrap().object_id, old_object);
                assert_eq!(
                    simulation.state.zone_of(selected).unwrap(),
                    Zone::Library(controller)
                );
                assert_eq!(simulation.ability_stack.len(), 1);
                simulation.state.move_card(source, Zone::Exile).unwrap();
                simulation.state.object_mut(source).unwrap().controller = OPPONENTS[1];
                resolve_top_ability(
                    &mut simulation,
                    LibrarySearchChoice::Select(vec![selected]),
                    false,
                )
                .unwrap();
                assert_eq!(
                    simulation.state.zone_of(selected).unwrap(),
                    Zone::Battlefield
                );
                assert_eq!(
                    simulation.state.object(selected).unwrap().controller,
                    controller
                );
                assert_eq!(simulation.state.card(selected).unwrap().owner, controller);
                assert!(!simulation.state.object(selected).unwrap().tapped);
                assert_eq!(
                    simulation.state.player(controller).unwrap().land_plays_used,
                    0
                );
                assert_eq!(
                    simulation
                        .state
                        .commander_tax(simulation.commander)
                        .unwrap(),
                    0
                );
                simulation.state.validate_invariants().unwrap();
            }
        }
    }

    fn fetches() -> Vec<CardDefinition> {
        vec![
            crate::generated::arid_mesa::definition().clone(),
            crate::generated::bloodstained_mire::definition().clone(),
            crate::generated::misty_rainforest::definition().clone(),
            crate::generated::scalding_tarn::definition().clone(),
            crate::generated::verdant_catacombs::definition().clone(),
            crate::generated::windswept_heath::definition().clone(),
            crate::generated::wooded_foothills::definition().clone(),
            crate::generated::prismatic_vista::definition().clone(),
        ]
    }

    fn fetch_test_land(fetch: &CardDefinition) -> CardDefinition {
        let Effect::SearchLibraryPut { filter, .. } = &fetch.abilities[0].effects[0] else {
            panic!("expected fetch search");
        };
        let mut land = crate::generated::forest::definition().clone();
        land.subtypes = filter.subtypes_any.first().cloned().into_iter().collect();
        land.name = "Eligible fixture land".into();
        land
    }

    #[test]
    fn native_fetch_counter_zero_find_and_no_match_preserve_costs_and_shuffle_semantics() {
        for fetch in fetches() {
            for mode in 0..3 {
                let mut simulation = prepare_game(
                    &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                    0,
                    71,
                )
                .unwrap();
                let source = register_battlefield(&mut simulation, fetch.clone());
                let land = if mode < 2 {
                    fetch_test_land(&fetch)
                } else {
                    mana_rock("Not eligible", 2)
                };
                let selected = register_zone(
                    &mut simulation,
                    land,
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                );
                for index in 0..5 {
                    register_zone(
                        &mut simulation,
                        mana_rock(&format!("Filler {index}"), 2),
                        GOLDFISH_PLAYER,
                        Zone::Library(GOLDFISH_PLAYER),
                    );
                }
                activate_search(&mut simulation, source, 0, GOLDFISH_PLAYER).unwrap();
                let before = simulation.state.rng.state();
                resolve_top_ability(
                    &mut simulation,
                    LibrarySearchChoice::Select(vec![]),
                    mode == 0,
                )
                .unwrap();
                assert_eq!(simulation.state.rng.state() == before, mode == 0);
                assert_eq!(
                    simulation.state.zone_of(selected).unwrap(),
                    Zone::Library(GOLDFISH_PLAYER)
                );
                assert_eq!(
                    simulation.state.zone_of(source).unwrap(),
                    Zone::Graveyard(GOLDFISH_PLAYER)
                );
                assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 39);
            }
        }
    }

    #[test]
    fn native_fetch_rejections_are_atomic_and_needle_does_not_block_mana() {
        for fetch in fetches() {
            for restriction in 0..10 {
                let mut simulation = prepare_game(
                    &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                    0,
                    71,
                )
                .unwrap();
                let source = register_battlefield(&mut simulation, fetch.clone());
                match restriction {
                    0 => simulation.state.set_tapped(source, true).unwrap(),
                    1 => simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 0,
                    2 => {
                        simulation
                            .state
                            .player_mut(GOLDFISH_PLAYER)
                            .unwrap()
                            .eliminated = true
                    }
                    3 => simulation.state.object_mut(source).unwrap().controller = OPPONENTS[0],
                    4 => {
                        simulation
                            .state
                            .object_mut(source)
                            .unwrap()
                            .abilities_removed = true
                    }
                    5 => {
                        simulation.state.move_card(source, Zone::Exile).unwrap();
                    }
                    6 => {
                        simulation
                            .state
                            .prohibited_activated_names
                            .insert(fetch.name.clone());
                    }
                    7 => {
                        Arc::make_mut(&mut simulation.definitions)
                            .get_mut(&source)
                            .unwrap()
                            .card_types
                            .push(CardType::Creature);
                    }
                    8 => {
                        simulation
                            .state
                            .player_mut(GOLDFISH_PLAYER)
                            .unwrap()
                            .life_payments_prohibited = true
                    }
                    9 => {
                        simulation.state.prohibited_sacrifices.insert(source);
                    }
                    _ => unreachable!(),
                }
                let before = simulation.state.clone();
                assert!(activate_search(&mut simulation, source, 0, GOLDFISH_PLAYER).is_err());
                assert_eq!(simulation.state, before);
                assert!(simulation.ability_stack.is_empty());
            }
        }
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Green])],
            0,
            71,
        )
        .unwrap();
        let forest = register_battlefield(
            &mut simulation,
            crate::generated::forest::definition().clone(),
        );
        simulation
            .state
            .prohibited_activated_names
            .insert("Forest".into());
        assert!(activate_available_mana(&mut simulation).unwrap());
        assert!(simulation.state.object(forest).unwrap().tapped);
    }

    #[test]
    fn native_exploration_cast_mid_main_enables_a_second_land_without_resetting_usage() {
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Generic(20)])],
            0,
            71,
        )
        .unwrap();
        let exploration = register_zone(
            &mut simulation,
            crate::generated::exploration::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        for _ in 0..3 {
            register_zone(
                &mut simulation,
                crate::generated::forest::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
        }
        main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
        assert_eq!(
            simulation.state.zone_of(exploration).unwrap(),
            Zone::Battlefield
        );
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .land_plays_used,
            2
        );
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            1
        );
        simulation
            .state
            .move_card(exploration, Zone::Exile)
            .unwrap();
        main_phase(&mut simulation, Phase::PostcombatMain).unwrap();
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .land_plays_used,
            2
        );
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            1
        );
    }

    #[test]
    fn native_cost_reducers_lower_real_payments_without_changing_bello_animation_threshold() {
        for reducer in [
            crate::generated::foundry_inspector::definition(),
            crate::generated::stone_calendar::definition(),
        ] {
            let mut simulation = prepare_game(
                &[crate::generated::bello_bard_of_the_brambles::definition().clone()],
                0,
                71,
            )
            .unwrap();
            simulation
                .state
                .enter_battlefield(
                    simulation.commander,
                    GOLDFISH_PLAYER,
                    &simulation.definitions,
                    EntryChoice::FirstLegal,
                    false,
                )
                .unwrap();
            register_battlefield(&mut simulation, reducer.clone());
            let dynamo = register_zone(
                &mut simulation,
                crate::generated::thran_dynamo::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            for _ in 0..3 {
                register_battlefield(
                    &mut simulation,
                    crate::generated::forest::definition().clone(),
                );
            }
            main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
            assert_eq!(simulation.state.zone_of(dynamo).unwrap(), Zone::Battlefield);
            assert_eq!(simulation.permanents_cast, 1);
            assert_eq!(
                mana_value(&simulation.definitions[&dynamo].mana_cost).unwrap(),
                4
            );
            let characteristics = dynamic_characteristics(&simulation, dynamo).unwrap();
            assert!(characteristics.card_types.contains(&CardType::Creature));
            assert_eq!((characteristics.power, characteristics.toughness), (4, 4));
            assert!(characteristics.haste && characteristics.indestructible);
            assert_eq!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .mana_pool
                    .values()
                    .sum::<u32>(),
                0
            );
        }
    }

    #[test]
    fn native_cost_reduction_pays_reduced_commander_tax_with_exact_colored_symbols() {
        for reducer in [
            crate::generated::foundry_inspector::definition(),
            crate::generated::stone_calendar::definition(),
        ] {
            let mut commander = commander_named(
                "Artifact Commander",
                vec![ManaSymbol::Green, ManaSymbol::Red],
            );
            commander.card_types.push(CardType::Artifact);
            let mut simulation = prepare_game(&[commander], 0, 71).unwrap();
            simulation
                .state
                .cast_commander(simulation.commander, GOLDFISH_PLAYER)
                .unwrap();
            simulation
                .state
                .move_card(simulation.commander, Zone::Command(GOLDFISH_PLAYER))
                .unwrap();
            register_battlefield(&mut simulation, reducer.clone());
            register_battlefield(
                &mut simulation,
                crate::generated::forest::definition().clone(),
            );
            register_battlefield(
                &mut simulation,
                crate::generated::mountain::definition().clone(),
            );
            register_battlefield(
                &mut simulation,
                crate::generated::sol_ring::definition().clone(),
            );
            main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
            assert_eq!(
                simulation.state.zone_of(simulation.commander).unwrap(),
                Zone::Battlefield
            );
            assert_eq!(
                simulation
                    .state
                    .card(simulation.commander)
                    .unwrap()
                    .commander_casts,
                2
            );
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool,
                BTreeMap::from([(Mana::Colorless, 1)])
            );
            assert_eq!(simulation.permanents_cast, 1);
        }
    }

    #[test]
    fn native_fetch_one_life_payment_is_legal_and_halts_before_resolution() {
        for fetch in fetches() {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let source = register_battlefield(&mut simulation, fetch.clone());
            let selected = register_zone(
                &mut simulation,
                fetch_test_land(&fetch),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 1;
            activate_search(&mut simulation, source, 0, GOLDFISH_PLAYER).unwrap();
            assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 0);
            assert!(simulation.state.player(GOLDFISH_PLAYER).unwrap().eliminated);
            assert_eq!(simulation.outcome, GoldfishOutcome::DeckPlayerDefeated);
            assert!(simulation.ability_stack.is_empty());
            assert_eq!(
                simulation.state.zone_of(source).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            assert_eq!(
                simulation.state.zone_of(selected).unwrap(),
                Zone::Library(GOLDFISH_PLAYER)
            );
        }
    }

    #[test]
    fn native_fetch_policy_improves_mana_without_using_land_plays_or_leaking_mana() {
        for fetch in fetches() {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Green])],
                0,
                71,
            )
            .unwrap();
            let source = register_zone(
                &mut simulation,
                fetch.clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            let selected = register_zone(
                &mut simulation,
                fetch_test_land(&fetch),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
            assert_eq!(
                simulation.state.zone_of(source).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            assert_eq!(
                simulation.state.zone_of(selected).unwrap(),
                Zone::Battlefield
            );
            assert!(simulation.state.object(selected).unwrap().tapped);
            assert_eq!(
                simulation.state.zone_of(simulation.commander).unwrap(),
                Zone::Battlefield
            );
            assert_eq!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .land_plays_used,
                1
            );
            assert_eq!(
                simulation
                    .state
                    .card(simulation.commander)
                    .unwrap()
                    .commander_casts,
                1
            );
            assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 39);
            assert!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .mana_pool
                    .values()
                    .all(|amount| *amount == 0)
            );
            transition_to(&mut simulation, Phase::Combat, Step::BeginCombat).unwrap();
            assert!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .mana_pool
                    .is_empty()
            );
        }
    }

    #[test]
    fn native_fetch_choice_prefers_needed_color_and_invalid_resolution_is_atomic() {
        let fetch = crate::generated::wooded_foothills::definition().clone();
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Green])],
            0,
            71,
        )
        .unwrap();
        let source = register_battlefield(&mut simulation, fetch.clone());
        let mountain = register_zone(
            &mut simulation,
            crate::generated::mountain::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        let forest = register_zone(
            &mut simulation,
            crate::generated::forest::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        assert_eq!(
            choose_search_card(&simulation, GOLDFISH_PLAYER, &fetch.abilities[0].effects[0])
                .unwrap(),
            LibrarySearchChoice::Select(vec![forest])
        );
        activate_search(&mut simulation, source, 0, GOLDFISH_PLAYER).unwrap();
        let before = simulation.state.clone();
        assert!(
            resolve_top_ability(
                &mut simulation,
                LibrarySearchChoice::Select(vec![source]),
                false
            )
            .is_err()
        );
        assert_eq!(simulation.state, before);
        assert_eq!(simulation.ability_stack.len(), 1);
        simulation.state.move_card(forest, Zone::Exile).unwrap();
        resolve_top_ability(
            &mut simulation,
            LibrarySearchChoice::Select(vec![mountain]),
            false,
        )
        .unwrap();
        assert_eq!(
            simulation.state.zone_of(mountain).unwrap(),
            Zone::Battlefield
        );
    }

    #[test]
    fn native_fetches_and_existing_four_search_spells_share_real_libraries() {
        for spell in search_spells() {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let fetch = register_battlefield(
                &mut simulation,
                crate::generated::wooded_foothills::definition().clone(),
            );
            register_battlefield(
                &mut simulation,
                crate::generated::forest::definition().clone(),
            );
            let spell_id = register_zone(
                &mut simulation,
                spell,
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            for definition in [
                crate::generated::forest::definition(),
                crate::generated::forest::definition(),
                crate::generated::mountain::definition(),
            ] {
                register_zone(
                    &mut simulation,
                    definition.clone(),
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                );
            }
            main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
            assert_eq!(
                simulation.state.zone_of(fetch).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            assert_eq!(
                simulation.state.zone_of(spell_id).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            assert_eq!(simulation.state.cards_in(Zone::Battlefield).len(), 3);
            assert_eq!(
                simulation
                    .state
                    .cards_in(Zone::Library(GOLDFISH_PLAYER))
                    .len(),
                1
            );
            assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 39);
            assert_eq!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .land_plays_used,
                0
            );
            simulation.state.validate_invariants().unwrap();
        }
    }

    #[test]
    fn native_fetch_entry_replacements_and_creature_sickness_use_shared_resolution() {
        for opponents in 1..=3 {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            for opponent in OPPONENTS.into_iter().take(3 - opponents) {
                simulation.state.player_mut(opponent).unwrap().eliminated = true;
            }
            let fetch = register_battlefield(
                &mut simulation,
                crate::generated::wooded_foothills::definition().clone(),
            );
            let mut spire_entry_fixture = crate::generated::spire_garden::definition().clone();
            // A subtype-bearing fixture exercises entry replacement after subtype search.
            spire_entry_fixture.subtypes.push(Subtype::Forest);
            let land = register_zone(
                &mut simulation,
                spire_entry_fixture,
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            activate_search(&mut simulation, fetch, 0, GOLDFISH_PLAYER).unwrap();
            resolve_top_ability(
                &mut simulation,
                LibrarySearchChoice::Select(vec![land]),
                false,
            )
            .unwrap();
            assert_eq!(simulation.state.object(land).unwrap().tapped, opponents < 2);
        }
        for discard in [false, true] {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let fetch = register_battlefield(
                &mut simulation,
                crate::generated::wooded_foothills::definition().clone(),
            );
            let mut mox_entry_fixture = crate::generated::mox_diamond::definition().clone();
            mox_entry_fixture.subtypes.push(Subtype::Forest);
            let mox = register_zone(
                &mut simulation,
                mox_entry_fixture,
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            let discarded = discard.then(|| {
                register_zone(
                    &mut simulation,
                    crate::generated::forest::definition().clone(),
                    GOLDFISH_PLAYER,
                    Zone::Hand(GOLDFISH_PLAYER),
                )
            });
            activate_search(&mut simulation, fetch, 0, GOLDFISH_PLAYER).unwrap();
            resolve_top_ability(
                &mut simulation,
                LibrarySearchChoice::Select(vec![mox]),
                false,
            )
            .unwrap();
            assert_eq!(
                simulation.state.zone_of(mox).unwrap(),
                if discard {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard(GOLDFISH_PLAYER)
                }
            );
            if let Some(discarded) = discarded {
                assert_eq!(
                    simulation.state.zone_of(discarded).unwrap(),
                    Zone::Graveyard(GOLDFISH_PLAYER)
                );
            }
        }
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Green])],
            0,
            71,
        )
        .unwrap();
        register_battlefield(&mut simulation, bello());
        let fetch = register_battlefield(
            &mut simulation,
            crate::generated::wooded_foothills::definition().clone(),
        );
        assert!(
            !dynamic_characteristics(&simulation, fetch)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        let mut creature_land = crate::generated::forest::definition().clone();
        creature_land.card_types.push(CardType::Creature);
        creature_land.power = 1;
        creature_land.toughness = 1;
        let found = register_zone(
            &mut simulation,
            creature_land,
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        activate_search(&mut simulation, fetch, 0, GOLDFISH_PLAYER).unwrap();
        resolve_top_ability(
            &mut simulation,
            LibrarySearchChoice::Select(vec![found]),
            false,
        )
        .unwrap();
        assert!(!activate_available_mana(&mut simulation).unwrap());
        simulation.state.object_mut(found).unwrap().summoning_sick = false;
        assert!(activate_available_mana(&mut simulation).unwrap());
    }

    #[test]
    fn native_fetch_animation_observes_tap_sickness_haste_and_exact_card_exclusions() {
        for haste in [false, true] {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let mut animation = bello();
            let Effect::AnimatePermanents {
                filter, keywords, ..
            } = &mut animation.abilities[0].effects[0]
            else {
                panic!("expected animation");
            };
            filter.card_types = vec![CardType::Land];
            filter.minimum_mana_value = None;
            keywords.retain(|keyword| *keyword != Keyword::Haste);
            if haste {
                keywords.push(Keyword::Haste);
            }
            register_battlefield(&mut simulation, animation);
            let fetch = register_battlefield(
                &mut simulation,
                crate::generated::wooded_foothills::definition().clone(),
            );
            assert_eq!(
                can_activate_search(&simulation, fetch, 0, GOLDFISH_PLAYER).unwrap(),
                haste
            );
        }
        for fetch in fetches() {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let source = register_battlefield(&mut simulation, fetch);
            let spire = register_zone(
                &mut simulation,
                crate::generated::spire_garden::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            let mox = register_zone(
                &mut simulation,
                crate::generated::mox_diamond::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            activate_search(&mut simulation, source, 0, GOLDFISH_PLAYER).unwrap();
            resolve_top_ability(&mut simulation, LibrarySearchChoice::FirstLegal, false).unwrap();
            assert_eq!(
                simulation.state.zone_of(spire).unwrap(),
                Zone::Library(GOLDFISH_PLAYER)
            );
            assert_eq!(
                simulation.state.zone_of(mox).unwrap(),
                Zone::Library(GOLDFISH_PLAYER)
            );
        }
    }

    #[test]
    fn native_shock_land_and_search_choices_avoid_suicide_and_useless_life_payments() {
        let shock = crate::generated::stomping_ground::definition().clone();
        validate_runtime_capabilities(std::slice::from_ref(&shock)).unwrap();
        for life in [1, 2, 3, 40] {
            for prohibited in [false, true] {
                let mut simulation = prepare_game(
                    &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                    0,
                    71,
                )
                .unwrap();
                simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = life;
                simulation
                    .state
                    .player_mut(GOLDFISH_PLAYER)
                    .unwrap()
                    .life_payments_prohibited = prohibited;
                let source = register_zone(
                    &mut simulation,
                    shock.clone(),
                    GOLDFISH_PLAYER,
                    Zone::Hand(GOLDFISH_PLAYER),
                );
                transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
                play_available_lands(&mut simulation).unwrap();
                let paid = life > 2 && !prohibited;
                assert_eq!(
                    simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
                    life - if paid { 2 } else { 0 }
                );
                assert_eq!(simulation.state.object(source).unwrap().tapped, !paid);
                assert_eq!(simulation.outcome, GoldfishOutcome::TurnLimit);
                assert_eq!(
                    simulation
                        .state
                        .player(GOLDFISH_PLAYER)
                        .unwrap()
                        .land_plays_used,
                    1
                );

                for (spell, forced_tapped) in [
                    (crate::generated::natures_lore::definition(), false),
                    (crate::generated::farseek::definition(), true),
                ] {
                    let mut simulation = prepare_game(
                        &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                        0,
                        71,
                    )
                    .unwrap();
                    simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = life;
                    simulation
                        .state
                        .player_mut(GOLDFISH_PLAYER)
                        .unwrap()
                        .life_payments_prohibited = prohibited;
                    let source = register_zone(
                        &mut simulation,
                        shock.clone(),
                        GOLDFISH_PLAYER,
                        Zone::Library(GOLDFISH_PLAYER),
                    );
                    let spell_id =
                        register_zone(&mut simulation, spell.clone(), GOLDFISH_PLAYER, Zone::Stack);
                    resolve_search_spell(
                        &mut simulation,
                        spell_id,
                        GOLDFISH_PLAYER,
                        &spell.abilities[0].effects,
                        false,
                    )
                    .unwrap();
                    let paid = life > 2 && !prohibited && !forced_tapped;
                    assert_eq!(
                        simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
                        life - if paid { 2 } else { 0 }
                    );
                    assert_eq!(
                        simulation.state.object(source).unwrap().tapped,
                        forced_tapped || !paid
                    );
                    assert_eq!(simulation.state.zone_of(source).unwrap(), Zone::Battlefield);
                    assert_eq!(simulation.outcome, GoldfishOutcome::TurnLimit);
                }
            }
        }
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
            0,
            71,
        )
        .unwrap();
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 3;
        let fetch = register_battlefield(
            &mut simulation,
            crate::generated::wooded_foothills::definition().clone(),
        );
        let source = register_zone(
            &mut simulation,
            shock,
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        activate_search(&mut simulation, fetch, 0, GOLDFISH_PLAYER).unwrap();
        resolve_top_ability(&mut simulation, LibrarySearchChoice::FirstLegal, false).unwrap();
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 2);
        assert!(simulation.state.object(source).unwrap().tapped);
        assert_eq!(simulation.outcome, GoldfishOutcome::TurnLimit);
    }

    #[test]
    fn native_spire_land_play_and_reentry_observe_eliminations() {
        let spire = crate::generated::spire_garden::definition().clone();
        validate_runtime_capabilities(std::slice::from_ref(&spire)).unwrap();
        for remaining in 1..=3 {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let source = register_zone(
                &mut simulation,
                spire.clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            for opponent in OPPONENTS.into_iter().take(3 - remaining) {
                simulation.living_opponents.remove(&opponent);
                simulation.state.player_mut(opponent).unwrap().eliminated = true;
            }
            transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
            play_available_lands(&mut simulation).unwrap();
            assert_eq!(simulation.state.zone_of(source).unwrap(), Zone::Battlefield);
            assert_eq!(
                simulation.state.object(source).unwrap().tapped,
                remaining < 2
            );
            assert_eq!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .land_plays_used,
                1
            );
            if remaining >= 2 {
                assert!(
                    pay_mana_activation_cost(&mut simulation, source, &spire.abilities[1].cost)
                        .unwrap()
                );
                execute_mana_ability(&mut simulation, source, &spire.abilities[1], None).unwrap();
                assert_eq!(
                    simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool[&Mana::Red],
                    1
                );
            }
            let old_object = simulation.state.card(source).unwrap().object_id;
            simulation.state.move_card(source, Zone::Exile).unwrap();
            for opponent in OPPONENTS {
                simulation.state.player_mut(opponent).unwrap().eliminated = true;
            }
            simulation
                .state
                .enter_battlefield(
                    source,
                    GOLDFISH_PLAYER,
                    &simulation.definitions,
                    EntryChoice::FirstLegal,
                    false,
                )
                .unwrap();
            assert_ne!(simulation.state.card(source).unwrap().object_id, old_object);
            assert!(simulation.state.object(source).unwrap().tapped);
        }
    }

    #[test]
    fn native_mox_zero_cost_cast_resolves_replacement_and_taps_for_all_colors() {
        let mox = crate::generated::mox_diamond::definition().clone();
        validate_runtime_capabilities(std::slice::from_ref(&mox)).unwrap();
        for (symbol, mana) in [
            (ManaSymbol::White, Mana::White),
            (ManaSymbol::Blue, Mana::Blue),
            (ManaSymbol::Black, Mana::Black),
            (ManaSymbol::Red, Mana::Red),
            (ManaSymbol::Green, Mana::Green),
        ] {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let source = register_zone(
                &mut simulation,
                mox.clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            let land = register_zone(
                &mut simulation,
                crate::generated::forest::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            assert!(cast_next_permanent(&mut simulation).unwrap());
            assert_eq!(simulation.state.zone_of(source).unwrap(), Zone::Battlefield);
            assert_eq!(
                simulation.state.zone_of(land).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            assert_eq!(simulation.permanents_cast, 1);
            assert!(simulation.state.cards_in(Zone::Stack).is_empty());
            assert!(simulation.ability_stack.is_empty());
            let characteristics = dynamic_characteristics(&simulation, source).unwrap();
            assert!(!characteristics.card_types.contains(&CardType::Creature));
            let demand = register_zone(
                &mut simulation,
                commander_named("Demand", vec![symbol]),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            assert!(activate_available_mana(&mut simulation).unwrap());
            assert!(simulation.state.object(source).unwrap().tapped);
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool,
                BTreeMap::from([(mana, 1)])
            );
            assert_eq!(
                simulation.state.zone_of(demand).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
    }

    #[test]
    fn native_unpayable_mox_cast_is_not_an_additional_cost_or_successful_entry() {
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
            0,
            71,
        )
        .unwrap();
        let source = register_zone(
            &mut simulation,
            crate::generated::mox_diamond::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        assert!(activate_available_mana(&mut simulation).unwrap());
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(source).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(simulation.permanents_cast, 1);
        assert!(simulation.state.cards_in(Zone::Stack).is_empty());
        assert!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .is_empty()
        );
        assert!(!cast_next_permanent(&mut simulation).unwrap());
    }

    #[test]
    fn bello_excludes_zero_mana_value_mox_and_source_entry_remains_typed() {
        let mut simulation = prepare_game(&[bello()], 0, 71).unwrap();
        simulation
            .state
            .move_card(simulation.commander, Zone::Battlefield)
            .unwrap();
        let mox = register_zone(
            &mut simulation,
            crate::generated::mox_diamond::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Exile,
        );
        register_zone(
            &mut simulation,
            crate::generated::forest::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        simulation
            .state
            .enter_battlefield(
                mox,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        assert!(
            !dynamic_characteristics(&simulation, mox)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        let mut malformed = crate::generated::mox_diamond::definition().clone();
        malformed.abilities[0].kind = AbilityKind::Static;
        assert!(validate_runtime_capabilities(&[malformed]).is_err());
    }

    #[test]
    fn modeled_animation_makes_new_mox_obey_tap_symbol_sickness_and_haste() {
        for haste in [false, true] {
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let mut animator = bello();
            let Effect::AnimatePermanents {
                filter, keywords, ..
            } = &mut animator.abilities[0].effects[0]
            else {
                panic!("animation fixture")
            };
            filter.minimum_mana_value = None;
            if !haste {
                keywords.retain(|keyword| *keyword != Keyword::Haste);
            }
            validate_runtime_capabilities(std::slice::from_ref(&animator)).unwrap();
            register_battlefield(&mut simulation, animator);
            let mox = register_zone(
                &mut simulation,
                crate::generated::mox_diamond::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Exile,
            );
            register_zone(
                &mut simulation,
                crate::generated::forest::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            simulation
                .state
                .enter_battlefield(
                    mox,
                    GOLDFISH_PLAYER,
                    &simulation.definitions,
                    EntryChoice::FirstLegal,
                    false,
                )
                .unwrap();
            register_zone(
                &mut simulation,
                commander_named("Demand", vec![ManaSymbol::Red]),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            assert!(
                dynamic_characteristics(&simulation, mox)
                    .unwrap()
                    .card_types
                    .contains(&CardType::Creature)
            );
            assert!(simulation.state.object(mox).unwrap().summoning_sick);
            assert_eq!(activate_available_mana(&mut simulation).unwrap(), haste);
            assert_eq!(simulation.state.object(mox).unwrap().tapped, haste);
            assert_eq!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .mana_pool
                    .values()
                    .sum::<u32>(),
                u32::from(haste)
            );
        }
    }

    #[test]
    fn four_search_spells_pay_cast_resolve_and_preserve_land_allowance() {
        for spell in search_spells() {
            validate_runtime_capabilities(std::slice::from_ref(&spell)).unwrap();
            let mut simulation = prepare_game(
                &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                0,
                71,
            )
            .unwrap();
            let source = register_zone(
                &mut simulation,
                spell.clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            let original = simulation.state.card(source).unwrap().object_id;
            let mut land = basic_land("Dual Forest Mountain", Subtype::Forest, ManaSymbol::Green);
            land.subtypes.push(Subtype::Mountain);
            land.supertypes.push(Supertype::Basic);
            let found = register_zone(
                &mut simulation,
                land,
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            let land_object = simulation.state.card(found).unwrap().object_id;
            simulation
                .state
                .player_mut(GOLDFISH_PLAYER)
                .unwrap()
                .land_plays_used = 1;
            let producer = register_battlefield(
                &mut simulation,
                crate::generated::forest::definition().clone(),
            );
            let second = register_battlefield(
                &mut simulation,
                crate::generated::mountain::definition().clone(),
            );
            assert!(
                activate_available_mana(&mut simulation).unwrap(),
                "{}",
                spell.name
            );
            assert!(cast_next_permanent(&mut simulation).unwrap());
            assert!(simulation.state.object(producer).unwrap().tapped);
            assert!(simulation.state.object(second).unwrap().tapped);
            assert!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .mana_pool
                    .is_empty()
            );
            assert_eq!(
                simulation.state.zone_of(source).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            assert_ne!(simulation.state.card(source).unwrap().object_id, original);
            assert_eq!(simulation.state.zone_of(found).unwrap(), Zone::Battlefield);
            assert_ne!(simulation.state.card(found).unwrap().object_id, land_object);
            assert_eq!(
                simulation.state.object(found).unwrap().tapped,
                matches!(spell.name.as_str(), "Rampant Growth" | "Farseek")
            );
            assert_eq!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .available_land_plays(),
                0
            );
            assert_eq!(simulation.permanents_cast, 0);
            assert!(simulation.state.cards_in(Zone::Stack).is_empty());
            simulation.state.validate_invariants().unwrap();
        }
    }

    #[test]
    fn search_spell_counter_no_match_and_controller_context_use_shared_zones() {
        for spell in search_spells() {
            for (countered, source_departed, has_match) in [
                (true, false, true),
                (false, false, false),
                (false, true, true),
            ] {
                let mut simulation = prepare_game(
                    &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
                    0,
                    5,
                )
                .unwrap();
                let source =
                    register_zone(&mut simulation, spell.clone(), GOLDFISH_PLAYER, Zone::Stack);
                let mut land = basic_land("Eligible", Subtype::Forest, ManaSymbol::Green);
                land.subtypes.push(Subtype::Mountain);
                land.supertypes.push(Supertype::Basic);
                let foreign = register_zone(
                    &mut simulation,
                    land.clone(),
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                );
                let found = if has_match {
                    Some(register_zone(
                        &mut simulation,
                        land,
                        OPPONENTS[0],
                        Zone::Library(OPPONENTS[0]),
                    ))
                } else {
                    None
                };
                if source_departed {
                    simulation.state.move_card(source, Zone::Exile).unwrap();
                }
                let rng = simulation.state.rng.clone();
                resolve_search_spell(
                    &mut simulation,
                    source,
                    OPPONENTS[0],
                    &spell.abilities[0].effects,
                    countered,
                )
                .unwrap();
                assert_eq!(
                    simulation.state.zone_of(foreign).unwrap(),
                    Zone::Library(GOLDFISH_PLAYER)
                );
                if let Some(found) = found {
                    assert_eq!(
                        simulation.state.zone_of(found).unwrap(),
                        if countered {
                            Zone::Library(OPPONENTS[0])
                        } else {
                            Zone::Battlefield
                        }
                    );
                    assert_eq!(
                        simulation.state.object(found).unwrap().controller,
                        OPPONENTS[0]
                    );
                }
                assert_eq!(
                    simulation.state.zone_of(source).unwrap(),
                    if source_departed {
                        Zone::Exile
                    } else {
                        Zone::Graveyard(GOLDFISH_PLAYER)
                    }
                );
                if countered {
                    assert_eq!(simulation.state.rng, rng);
                }
                simulation.state.validate_invariants().unwrap();
            }
        }
    }

    #[test]
    fn exact_four_search_cards_pass_generated_scenarios_and_behavioral_mutations() {
        for spell in search_spells() {
            let scenarios = crate::scenario::generate_scenarios(&spell);
            assert!(scenarios.len() >= 47);
            assert!(crate::verifier::verify_scenarios(&spell, &scenarios).is_empty());
            let behavioral: Vec<_> = scenarios
                .into_iter()
                .filter(|scenario| scenario.expected.definition_json.is_none())
                .collect();
            let mutations = crate::mutation::library_search_mutations(&spell);
            assert!(!mutations.is_empty());
            for mutation in mutations {
                assert!(mutation.requires_behavioral_kill);
                assert!(
                    !crate::verifier::verify_scenarios(&mutation.card, &behavioral).is_empty(),
                    "{} survived {}: {:?}",
                    spell.name,
                    mutation.description,
                    mutation.card.abilities
                );
            }
        }
    }

    fn deterministic_deck() -> Vec<CardDefinition> {
        let mut deck = vec![commander_named(
            "Test Commander",
            vec![ManaSymbol::Generic(2), ManaSymbol::Green],
        )];
        for index in 0..24 {
            deck.push(basic_land(
                &format!("Forest {index}"),
                Subtype::Forest,
                ManaSymbol::Green,
            ));
        }
        for index in 0..35 {
            deck.push(mana_rock(&format!("Rock {index}"), 2));
        }
        deck
    }

    fn compiled_deck(definitions: &[CardDefinition]) -> CompiledDeck {
        CompiledDeck {
            xmage_commit: "test-commit".into(),
            total_cards: definitions.len(),
            supported_cards: definitions.len(),
            unsupported_cards: 0,
            cards: definitions
                .iter()
                .map(|definition| CompiledDeckCard {
                    name: definition.name.clone(),
                    quantity: 1,
                    status: AuditStatus::Supported,
                    detail: None,
                    definition: Some(definition.clone()),
                })
                .collect(),
        }
    }

    fn hand_names(simulation: &Simulation) -> Vec<String> {
        simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .iter()
            .map(|card| simulation.definitions[card].name.clone())
            .collect()
    }

    #[test]
    fn hand_model_table_is_sorted_by_unique_name() {
        // `hand_model_weights` binary-searches the table.
        assert!(
            hand_model::CARD_WEIGHTS
                .windows(2)
                .all(|pair| pair[0].0 < pair[1].0)
        );
    }

    #[test]
    fn deck_metrics_agree_with_the_hashed_results() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/reports/dumpster-dig.compile.json"
        );
        let deck: CompiledDeck = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let definitions = expand_deck(&deck).unwrap();
        let commander = resolve_commander_index(&deck, "Bello, Bard of the Brambles").unwrap();
        for versus_mode in [false, true] {
            for seed in 1..=6 {
                let (result, metrics) =
                    simulate_mode(&definitions, commander, seed, 40, versus_mode).unwrap();
                assert!(metrics.knockout_turns.windows(2).all(|w| w[0] <= w[1]));
                assert!(metrics.knockout_turns.iter().all(|t| *t <= result.turns));
                if result.outcome == GoldfishOutcome::OpponentsDefeated {
                    assert_eq!(metrics.knockout_turns.len(), 3, "seed {seed}");
                    assert_eq!(metrics.knockout_turns[2], result.turns, "seed {seed}");
                }
                assert_eq!(metrics.turns.len(), usize::from(result.turns));
                assert!(metrics.turns.iter().all(|turn| turn.snapshot.is_some()));
                let last = metrics.turns.last().unwrap().snapshot.unwrap();
                assert_eq!(last.cards_drawn as usize, result.cards_drawn);
                assert!(
                    last.lethal_on_board || result.outcome != GoldfishOutcome::OpponentsDefeated
                );
                assert_eq!(
                    metrics.commander_casts > 0,
                    metrics.commander_first_cast_turn.is_some()
                );
            }
        }
    }

    fn bello_simulation() -> Simulation {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/reports/dumpster-dig.compile.json"
        );
        let deck: CompiledDeck = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let definitions = expand_deck(&deck).unwrap();
        let commander = resolve_commander_index(&deck, "Bello, Bard of the Brambles").unwrap();
        prepare_game(&definitions, commander, 1).unwrap()
    }

    /// Distinct instances of the named cards (repeated names take further copies).
    fn instances(
        definitions: &BTreeMap<CardInstanceId, CardDefinition>,
        names: &[&str],
    ) -> Vec<CardInstanceId> {
        let mut taken: Vec<CardInstanceId> = Vec::new();
        for name in names {
            let card = definitions
                .iter()
                .find(|(card, definition)| definition.name == *name && !taken.contains(card))
                .map(|(card, _)| *card)
                .unwrap_or_else(|| panic!("{name} not in the deck"));
            taken.push(card);
        }
        taken
    }

    #[test]
    fn hand_model_keeps_mana_and_bottoms_dead_cards() {
        let simulation = bello_simulation();
        let definitions = definitions_map(&simulation);
        // Bottoming one from seven: the dead Rings of Brighthearth goes, never Sol Ring.
        let hand = instances(
            &definitions,
            &[
                "Forest",
                "Mountain",
                "Command Tower",
                "Sol Ring",
                "Rings of Brighthearth",
                "Etali, Primal Conqueror",
                "Farseek",
            ],
        );
        let bottoms = hand_model_bottoms(&hand, &definitions, 1).unwrap().unwrap();
        assert_eq!(definitions[&bottoms[0]].name, "Rings of Brighthearth");
        let kept: Vec<CardInstanceId> = hand[..4].to_vec();
        assert!(!bottoms.iter().any(|card| kept.contains(card)));
        // Three lands, Sol Ring and Farseek keep at the free mulligan; one land and no
        // mana does not.
        let good = hand_model_ev(&hand, &definitions).unwrap().unwrap();
        assert!(good < HAND_MODEL_THRESHOLDS[0], "good hand {good}");
        let bad = instances(
            &definitions,
            &[
                "Forest",
                "Rings of Brighthearth",
                "Etali, Primal Conqueror",
                "Ghalta, Stampede Tyrant",
                "Abrade",
                "Chaos Warp",
                "Coercive Portal",
            ],
        );
        let bad = hand_model_ev(&bad, &definitions).unwrap().unwrap();
        assert!(bad > HAND_MODEL_THRESHOLDS[1], "bad hand {bad}");
    }

    #[test]
    fn hand_model_does_not_cover_other_decks() {
        // A card outside the fitted deck: the model abstains and the land rule decides.
        let mut simulation = uprising_game(0);
        hand_card(&mut simulation, creature("Beater", 3));
        let definitions = definitions_map(&simulation);
        let hand = simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .to_vec();
        assert!(hand_model_ev(&hand, &definitions).unwrap().is_none());
        assert!(
            hand_model_bottoms(&hand, &definitions, 1)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn london_mulligan_is_deterministic_and_keeps_a_reasonable_land_count() {
        let deck = deterministic_deck();
        let first = prepare_game(&deck, 0, 42).unwrap();
        let second = prepare_game(&deck, 0, 42).unwrap();

        assert_eq!(hand_names(&first), hand_names(&second));
        let first_definitions: BTreeMap<_, _> = first
            .definitions
            .iter()
            .map(|(card, definition)| (card, definition.clone()))
            .collect();
        assert!((2..=5).contains(&count_lands_in_hand(&first.state, &first_definitions)));
        assert_eq!(
            first.state.cards_in(Zone::Command(GOLDFISH_PLAYER)),
            &[first.commander]
        );
    }

    #[test]
    fn first_commander_mulligan_is_free_and_later_mulligans_bottom_cards() {
        let deck = deterministic_deck();
        let (seed, first) = (1..10_000)
            .find_map(|seed| {
                let simulation = prepare_game(&deck, 0, seed).unwrap();
                (simulation.mulligans_taken == 1).then_some((seed, simulation))
            })
            .expect("test deck should produce a one-mulligan seed");
        let repeated = prepare_game(&deck, 0, seed).unwrap();

        assert_eq!(first.mulligans_taken, 1);
        assert_eq!(
            first.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            OPENING_HAND_SIZE
        );
        assert_eq!(hand_names(&first), hand_names(&repeated));

        let paid = (1..10_000)
            .find_map(|seed| {
                let simulation = prepare_game(&deck, 0, seed).unwrap();
                (simulation.mulligans_taken >= 2).then_some(simulation)
            })
            .expect("test deck should produce a paid-mulligan seed");
        assert_eq!(
            paid.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            OPENING_HAND_SIZE - (paid.mulligans_taken - 1)
        );
    }

    #[test]
    fn commander_casting_uses_command_zone_and_increases_tax() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 9).unwrap();
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, 1)
            .unwrap();
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Colorless, 2)
            .unwrap();

        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(simulation.commander),
            Ok(Zone::Battlefield)
        );
        assert_eq!(simulation.state.commander_tax(simulation.commander), Ok(2));

        simulation
            .state
            .move_card_with(
                simulation.commander,
                Zone::Graveyard(GOLDFISH_PLAYER),
                MoveOptions {
                    commander_replacement: true,
                    ..MoveOptions::default()
                },
            )
            .unwrap();
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, 1)
            .unwrap();
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Colorless, 4)
            .unwrap();

        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.commander_tax(simulation.commander), Ok(4));
    }

    #[test]
    fn bello_casts_and_animation_preserves_types_exclusions_and_counter_layering() {
        let mut deck = deterministic_deck();
        deck[0] = bello();
        validate_runtime_capabilities(&deck).unwrap();
        let mut simulation = prepare_game(&deck, 0, 41).unwrap();
        for mana in [Mana::Red, Mana::Green, Mana::Colorless] {
            simulation
                .state
                .player_mut(GOLDFISH_PLAYER)
                .unwrap()
                .add_mana(mana, 1)
                .unwrap();
        }
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(simulation.commander).unwrap(),
            Zone::Battlefield
        );

        let artifact = register_battlefield(&mut simulation, mana_rock("Big artifact", 4));
        let small_artifact = register_battlefield(&mut simulation, mana_rock("Small artifact", 3));
        let enchantment_id =
            register_battlefield(&mut simulation, enchantment("Big enchantment", 5, vec![]));
        let equipment = {
            let mut card = mana_rock("Equipment", 4);
            card.subtypes = vec![Subtype::Equipment];
            register_battlefield(&mut simulation, card)
        };
        let aura =
            register_battlefield(&mut simulation, enchantment("Aura", 4, vec![Subtype::Aura]));
        simulation
            .state
            .add_counter(artifact, "PlusOnePlusOne", 2)
            .unwrap();

        let animated = dynamic_characteristics(&simulation, artifact).unwrap();
        assert!(animated.card_types.contains(&CardType::Artifact));
        assert!(animated.card_types.contains(&CardType::Creature));
        assert!(animated.subtypes.contains(&Subtype::Elemental));
        assert_eq!((animated.power, animated.toughness), (6, 6));
        assert!(animated.haste);
        assert!(animated.indestructible);
        assert_eq!(animated.combat_damage_draw, 1);
        assert!(
            dynamic_characteristics(&simulation, enchantment_id)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        assert!(
            !dynamic_characteristics(&simulation, small_artifact)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        assert!(
            !dynamic_characteristics(&simulation, equipment)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        assert!(
            !dynamic_characteristics(&simulation, aura)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );

        simulation.state.turn.active_player = OPPONENTS[0];
        assert!(
            !dynamic_characteristics(&simulation, artifact)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        simulation.state.turn.active_player = GOLDFISH_PLAYER;
        simulation
            .state
            .move_card(simulation.commander, Zone::Command(GOLDFISH_PLAYER))
            .unwrap();
        assert!(
            !dynamic_characteristics(&simulation, artifact)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
    }

    #[test]
    fn generated_birds_casts_for_green_and_derives_printed_characteristics() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 103).unwrap();
        let bird_definition = birds();
        validate_runtime_capabilities(std::slice::from_ref(&bird_definition)).unwrap();
        for card in simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        let bird = simulation
            .state
            .register_card(
                bird_definition.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(bird, bird_definition);
        let forest = register_battlefield(
            &mut simulation,
            basic_land("Casting Forest", Subtype::Forest, ManaSymbol::Green),
        );

        main_phase(&mut simulation, Phase::PrecombatMain).unwrap();

        assert_eq!(simulation.state.zone_of(bird).unwrap(), Zone::Battlefield);
        assert!(simulation.state.object(forest).unwrap().tapped);
        let characteristics = dynamic_characteristics(&simulation, bird).unwrap();
        assert_eq!((characteristics.power, characteristics.toughness), (0, 1));
        assert!(characteristics.flying);
        assert!(!characteristics.reach);
        assert!(!characteristics.trample);
    }

    #[test]
    fn birds_any_color_planning_produces_each_colored_mana_choice() {
        for (index, (symbol, mana)) in [
            (ManaSymbol::White, Mana::White),
            (ManaSymbol::Blue, Mana::Blue),
            (ManaSymbol::Black, Mana::Black),
            (ManaSymbol::Red, Mana::Red),
            (ManaSymbol::Green, Mana::Green),
        ]
        .into_iter()
        .enumerate()
        {
            let mut simulation =
                prepare_game(&deterministic_deck(), 0, 107 + index as u64).unwrap();
            let bird = register_battlefield(&mut simulation, birds());
            simulation.state.object_mut(bird).unwrap().summoning_sick = false;
            let plan = plan_mana_sources(&simulation, &[symbol], 0)
                .unwrap()
                .unwrap();
            assert_eq!(plan.len(), 1);
            let (source, ability) = &plan[0];
            assert_eq!(*source, bird);
            pay_mana_activation_cost(&mut simulation, *source, &ability.cost).unwrap();
            execute_mana_ability(&mut simulation, *source, ability, Some(&[symbol])).unwrap();
            assert_eq!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .mana_pool
                    .get(&mana),
                Some(&1)
            );
        }
    }

    #[test]
    fn birds_tap_mana_obeys_sickness_haste_removal_and_zone_changes() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 113).unwrap();
        let bird = register_battlefield(&mut simulation, birds());
        assert!(
            plan_mana_sources(&simulation, &[ManaSymbol::Green], 0)
                .unwrap()
                .is_none()
        );

        let mut hasty_bird = birds();
        hasty_bird.abilities.insert(
            1,
            ability(
                AbilityKind::Static,
                Cost::None,
                vec![Effect::StaticSourceKeyword {
                    keyword: Keyword::Haste,
                }],
            ),
        );
        let hasty = register_battlefield(&mut simulation, hasty_bird);
        assert!(
            plan_mana_sources(&simulation, &[ManaSymbol::Green], 0)
                .unwrap()
                .is_some()
        );

        simulation.state.set_abilities_removed(hasty, true).unwrap();
        let removed = dynamic_characteristics(&simulation, hasty).unwrap();
        assert!(!removed.haste);
        assert!(!removed.flying);
        assert!(
            plan_mana_sources(&simulation, &[ManaSymbol::Green], 0)
                .unwrap()
                .is_none()
        );
        simulation
            .state
            .move_card(bird, Zone::Graveyard(GOLDFISH_PLAYER))
            .unwrap();
        assert_eq!(
            simulation.state.zone_of(bird).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        simulation.state.move_card(bird, Zone::Battlefield).unwrap();
        assert!(dynamic_characteristics(&simulation, bird).unwrap().flying);
    }

    #[test]
    fn bello_does_not_animate_mana_value_one_bird() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 127).unwrap();
        register_battlefield(&mut simulation, bello());
        let bird = register_battlefield(&mut simulation, birds());

        let characteristics = dynamic_characteristics(&simulation, bird).unwrap();

        assert_eq!((characteristics.power, characteristics.toughness), (0, 1));
        assert!(characteristics.flying);
        assert!(!characteristics.subtypes.contains(&Subtype::Elemental));
        assert_eq!(characteristics.combat_damage_draw, 0);
    }

    #[test]
    fn bello_haste_combat_draws_and_tapped_creatures_do_not_attack() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 43).unwrap();
        register_battlefield(&mut simulation, bello());
        let attacker = register_battlefield(&mut simulation, mana_rock("Fresh artifact", 4));
        let tapped = register_battlefield(&mut simulation, mana_rock("Tapped artifact", 4));
        simulation.state.set_tapped(tapped, true).unwrap();
        let before_draws = simulation.cards_drawn;
        let before_library = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .len();

        combat_phase(&mut simulation).unwrap();

        assert!(simulation.state.object(attacker).unwrap().tapped);
        assert!(simulation.state.object(tapped).unwrap().tapped);
        assert_eq!(simulation.state.player(OPPONENTS[0]).unwrap().life, 36);
        assert_eq!(simulation.cards_drawn, before_draws + 1);
        assert_eq!(
            simulation
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .len(),
            before_library - 1
        );
    }

    #[test]
    fn minimal_lethal_subset_picks_least_overkill_or_none() {
        let powers = [4, 4, 4, 3, 7];
        let candidates: Vec<usize> = (0..powers.len()).collect();
        let subset = minimal_lethal_subset(&candidates, &powers, 7).unwrap();
        assert_eq!(subset.iter().map(|index| powers[*index]).sum::<u32>(), 7);
        let subset = minimal_lethal_subset(&candidates, &powers, 9).unwrap();
        assert_eq!(subset.iter().map(|index| powers[*index]).sum::<u32>(), 10);
        let mut unique = subset.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), subset.len());
        assert!(minimal_lethal_subset(&candidates, &powers, 23).is_none());
    }

    #[test]
    fn attackers_split_to_kill_the_lowest_opponent_without_overkill() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 43).unwrap();
        register_battlefield(&mut simulation, bello());
        for index in 0..3 {
            register_battlefield(&mut simulation, mana_rock(&format!("Rock {index}"), 4));
        }
        simulation.state.player_mut(OPPONENTS[1]).unwrap().life = 5;

        combat_phase(&mut simulation).unwrap();

        // Two 4/4s finish the 5-life opponent; the third hits the lowest remaining one.
        assert!(simulation.state.player(OPPONENTS[1]).unwrap().eliminated);
        assert_eq!(simulation.state.player(OPPONENTS[1]).unwrap().life, -3);
        assert_eq!(simulation.state.player(OPPONENTS[0]).unwrap().life, 36);
        assert_eq!(simulation.state.player(OPPONENTS[2]).unwrap().life, 40);
        assert!(!simulation.living_opponents.contains(&OPPONENTS[1]));
        assert_eq!(simulation.living_opponents.len(), 2);
    }

    #[test]
    fn attackers_tap_last_for_mana_and_skip_tap_activations_before_combat() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 43).unwrap();
        simulation.state.turn.phase = Phase::PrecombatMain;
        register_battlefield(&mut simulation, bello());
        let rock = register_battlefield(&mut simulation, mana_rock("Animated rock", 4));
        let land = register_battlefield(&mut simulation, forest());
        assert!(could_still_attack(&simulation, rock).unwrap());
        assert!(!could_still_attack(&simulation, land).unwrap());
        let plan = plan_mana_sources(&simulation, &[ManaSymbol::Generic(1)], 0)
            .unwrap()
            .unwrap();
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].0, land);
        assert!(attack_outvalues_tap_activation(&simulation, rock, &Cost::TapSource).unwrap());
        assert!(!attack_outvalues_tap_activation(&simulation, land, &Cost::TapSource).unwrap());
        simulation.state.turn.phase = Phase::PostcombatMain;
        assert!(!attack_outvalues_tap_activation(&simulation, rock, &Cost::TapSource).unwrap());
    }

    #[test]
    fn lethal_attackers_are_never_tapped_for_mana_before_combat() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 43).unwrap();
        simulation.state.turn.phase = Phase::PrecombatMain;
        register_battlefield(&mut simulation, bello());
        let rocks: Vec<_> = (0..3)
            .map(|index| {
                register_battlefield(&mut simulation, mana_rock(&format!("Rock {index}"), 4))
            })
            .collect();
        for opponent in OPPONENTS {
            simulation.state.player_mut(opponent).unwrap().life = 4;
        }
        // Three 4/4s kill three 4-life opponents: no rock pays, even as the last source.
        assert!(attack_would_be_lethal(&simulation).unwrap());
        assert!(
            plan_mana_sources(&simulation, &[ManaSymbol::Generic(1)], 0)
                .unwrap()
                .is_none()
        );
        // One more life point: not lethal, so a rock pays as before (attackers last).
        simulation.state.player_mut(OPPONENTS[2]).unwrap().life = 5;
        assert!(!attack_would_be_lethal(&simulation).unwrap());
        let plan = plan_mana_sources(&simulation, &[ManaSymbol::Generic(1)], 0)
            .unwrap()
            .unwrap();
        assert!(rocks.contains(&plan[0].0));
        // Lethal holdback applies only before combat.
        simulation.state.player_mut(OPPONENTS[2]).unwrap().life = 4;
        simulation.state.turn.phase = Phase::PostcombatMain;
        assert!(!attack_would_be_lethal(&simulation).unwrap());
    }

    #[test]
    fn hanweir_grants_haste_only_when_it_makes_the_attack_lethal() {
        let hanweir = crate::generated::hanweir_battlements::definition().clone();
        let board = |sick_power: i32| {
            let mut simulation = prepare_game(&deterministic_deck(), 0, 43).unwrap();
            simulation.state.turn.phase = Phase::PrecombatMain;
            let battlements = register_battlefield(&mut simulation, hanweir.clone());
            register_battlefield(&mut simulation, mountain());
            let mut attacker = creature("Sick attacker", 2);
            attacker.power = sick_power;
            let attacker = register_battlefield(&mut simulation, attacker);
            simulation
                .state
                .object_mut(attacker)
                .unwrap()
                .summoning_sick = true;
            for opponent in OPPONENTS {
                simulation.state.player_mut(opponent).unwrap().life = 1;
            }
            (simulation, battlements, attacker)
        };
        // A 3/3 can kill only one of three 1-life opponents: no activation.
        let (mut simulation, battlements, attacker) = board(3);
        assert!(!activate_hanweir_haste_for_lethal(&mut simulation).unwrap());
        assert!(!simulation.state.object(battlements).unwrap().tapped);
        // Kill everyone after haste: Mountain pays {R}, Hanweir taps, the attacker hastes.
        simulation.living_opponents = BTreeSet::from([OPPONENTS[0]]);
        assert!(activate_hanweir_haste_for_lethal(&mut simulation).unwrap());
        assert!(simulation.state.object(battlements).unwrap().tapped);
        assert!(
            dynamic_characteristics(&simulation, attacker)
                .unwrap()
                .haste
        );
        assert!(attack_would_be_lethal(&simulation).unwrap());
        // Already lethal or Hanweir tapped: nothing more.
        assert!(!activate_hanweir_haste_for_lethal(&mut simulation).unwrap());
        // Zero power: haste cannot make it lethal.
        let (mut simulation, battlements, _) = board(0);
        simulation.living_opponents = BTreeSet::from([OPPONENTS[0]]);
        assert!(!activate_hanweir_haste_for_lethal(&mut simulation).unwrap());
        assert!(!simulation.state.object(battlements).unwrap().tapped);
    }

    #[test]
    fn cleanup_discards_never_played_cards_before_the_oldest_card() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 73).unwrap();
        while simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len() < 7 {
            let card = simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER))[0];
            simulation
                .state
                .move_card(card, Zone::Hand(GOLDFISH_PLAYER))
                .unwrap();
        }
        let oldest = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER))[0];
        // Burgeoning is held (never cast), so it is the never-played card.
        let held = hand_card(
            &mut simulation,
            crate::generated::burgeoning::definition().clone(),
        );

        cleanup_hand(&mut simulation).unwrap();

        assert_eq!(
            simulation.state.zone_of(held).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(oldest).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn combat_drawn_card_casts_in_postcombat_main() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 71).unwrap();
        register_battlefield(&mut simulation, bello());
        register_battlefield(&mut simulation, mana_rock("Animated attacker", 4));
        let drawn_definition = mana_rock("Postcombat play", 0);
        let drawn = simulation
            .state
            .register_card(
                drawn_definition.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(drawn, drawn_definition);

        combat_phase(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(drawn).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        main_phase(&mut simulation, Phase::PostcombatMain).unwrap();

        assert_eq!(simulation.state.zone_of(drawn).unwrap(), Zone::Battlefield);
    }

    #[test]
    fn cleanup_discards_deterministically_and_preserves_zone_identity() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 73).unwrap();
        for card in simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .iter()
            .take(4)
            .copied()
            .collect::<Vec<_>>()
        {
            simulation
                .state
                .move_card(card, Zone::Hand(GOLDFISH_PLAYER))
                .unwrap();
        }
        simulation
            .state
            .move_card_with(
                simulation.commander,
                Zone::Hand(GOLDFISH_PLAYER),
                MoveOptions {
                    position: ZonePosition::Bottom,
                    commander_replacement: false,
                },
            )
            .unwrap();
        let first = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER))[1];

        cleanup_hand(&mut simulation).unwrap();

        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            7
        );
        assert_eq!(
            simulation.state.zone_of(simulation.commander).unwrap(),
            Zone::Command(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(first).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn mana_drains_at_combat_and_postcombat_boundaries() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 79).unwrap();
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, 3)
            .unwrap();

        combat_phase(&mut simulation).unwrap();
        assert!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .is_empty()
        );
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, 2)
            .unwrap();
        main_phase(&mut simulation, Phase::PostcombatMain).unwrap();
        assert!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .is_empty()
        );
    }

    #[test]
    fn animated_mana_artifact_does_not_tap_without_a_payable_candidate() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 83).unwrap();
        register_battlefield(&mut simulation, bello());
        let dynamo = register_battlefield(&mut simulation, {
            let mut card = mana_rock("Thran Dynamo", 4);
            card.abilities[0].effects = vec![Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 3,
            }];
            card
        });
        simulation
            .state
            .move_card(simulation.commander, Zone::Battlefield)
            .unwrap();
        for card in simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .to_vec()
        {
            if !simulation.definitions[&card]
                .card_types
                .contains(&CardType::Land)
            {
                simulation.state.move_card(card, Zone::Exile).unwrap();
            }
        }

        assert!(!activate_available_mana(&mut simulation).unwrap());
        assert!(!simulation.state.object(dynamo).unwrap().tapped);
    }

    #[test]
    fn mana_effect_draws_partially_before_empty_library_loss_and_stops_casting() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 89).unwrap();
        simulation
            .state
            .move_card(simulation.commander, Zone::Battlefield)
            .unwrap();
        for card in simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        for card in simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        let final_draw_definition = basic_land("Final draw", Subtype::Forest, ManaSymbol::Green);
        let final_draw = simulation
            .state
            .register_card(
                final_draw_definition.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(final_draw, final_draw_definition);
        let candidate_definition = mana_rock("One mana candidate", 1);
        let candidate = simulation
            .state
            .register_card(
                candidate_definition.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(candidate, candidate_definition);
        let mut source_definition = basic_land("Draw land", Subtype::Forest, ManaSymbol::Green);
        source_definition.abilities[0]
            .effects
            .push(Effect::DrawCards { amount: 2 });
        register_battlefield(&mut simulation, source_definition);

        main_phase(&mut simulation, Phase::PrecombatMain).unwrap();

        assert_eq!(simulation.outcome, GoldfishOutcome::EmptyLibrary);
        assert_eq!(
            simulation.state.zone_of(final_draw).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(candidate).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn summoning_sickness_clears_only_when_controller_next_turn_begins() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 47).unwrap();
        let creature = register_battlefield(
            &mut simulation,
            commander_named("Ordinary creature", vec![]),
        );
        assert!(simulation.state.object(creature).unwrap().summoning_sick);

        finish_active_turn(&mut simulation).unwrap();
        assert!(simulation.state.object(creature).unwrap().summoning_sick);
        for _ in 0..3 {
            finish_active_turn(&mut simulation).unwrap();
        }
        assert!(!simulation.state.object(creature).unwrap().summoning_sick);
    }

    #[test]
    fn clock_runs_during_real_surviving_opponent_untap_steps() {
        for with_clock in [false, true] {
            let mut simulation = prepare_game(&deterministic_deck(), 0, 47).unwrap();
            let ring = register_battlefield(
                &mut simulation,
                crate::generated::sol_ring::definition().clone(),
            );
            if with_clock {
                register_battlefield(
                    &mut simulation,
                    crate::generated::unwinding_clock::definition().clone(),
                );
            }
            simulation
                .state
                .player_mut(OPPONENTS[0])
                .unwrap()
                .eliminated = true;
            simulation.living_opponents.remove(&OPPONENTS[0]);
            play_turns(&mut simulation, 1).unwrap();
            assert_eq!(simulation.state.turn.active_player, GOLDFISH_PLAYER);
            assert_eq!(simulation.state.turn.number, 4);
            assert_eq!(simulation.state.object(ring).unwrap().tapped, !with_clock);
            assert!(simulation.ability_stack.is_empty());
            assert!(simulation.state.cards_in(Zone::Stack).is_empty());
            assert!(
                simulation
                    .state
                    .player(GOLDFISH_PLAYER)
                    .unwrap()
                    .mana_pool
                    .is_empty()
            );
        }
    }

    #[test]
    fn every_surviving_opponent_untap_consumes_exactly_one_stun_counter() {
        for eliminated in 0..=2 {
            let mut simulation = prepare_game(&deterministic_deck(), 0, 47).unwrap();
            let ring = register_battlefield(
                &mut simulation,
                crate::generated::sol_ring::definition().clone(),
            );
            register_battlefield(
                &mut simulation,
                crate::generated::unwinding_clock::definition().clone(),
            );
            simulation.state.set_tapped(ring, true).unwrap();
            simulation.state.add_counter(ring, "stun", 4).unwrap();
            for opponent in OPPONENTS.iter().take(eliminated) {
                simulation.state.player_mut(*opponent).unwrap().eliminated = true;
                simulation.living_opponents.remove(opponent);
            }
            play_turns(&mut simulation, 1).unwrap();
            assert_eq!(simulation.state.turn.active_player, GOLDFISH_PLAYER);
            assert_eq!(simulation.state.turn.number, 5 - eliminated as u64);
            let object = simulation.state.object(ring).unwrap();
            assert!(object.tapped);
            assert_eq!(
                object.counters.get("stun").copied().unwrap_or(0),
                eliminated as u32
            );
        }
    }

    #[test]
    fn commander_damage_and_zero_life_eliminate_opponents() {
        let mut commander_simulation = prepare_game(&deterministic_deck(), 0, 53).unwrap();
        commander_simulation
            .state
            .move_card(commander_simulation.commander, Zone::Battlefield)
            .unwrap();
        Arc::make_mut(&mut commander_simulation.definitions)
            .get_mut(&commander_simulation.commander)
            .unwrap()
            .power = 21;
        commander_simulation
            .state
            .object_mut(commander_simulation.commander)
            .unwrap()
            .summoning_sick = false;
        combat_phase(&mut commander_simulation).unwrap();
        assert!(
            !commander_simulation
                .living_opponents
                .contains(&OPPONENTS[0])
        );
        assert_eq!(commander_simulation.commander_damage[&OPPONENTS[0]], 21);
        for opponent in &OPPONENTS[1..] {
            commander_simulation
                .state
                .set_tapped(commander_simulation.commander, false)
                .unwrap();
            combat_phase(&mut commander_simulation).unwrap();
            assert!(!commander_simulation.living_opponents.contains(opponent));
        }
        assert_eq!(
            commander_simulation.outcome,
            GoldfishOutcome::OpponentsDefeated
        );

        let mut life_simulation = prepare_game(&deterministic_deck(), 0, 59).unwrap();
        let mut attacker_definition = commander_named("Forty power", vec![]);
        attacker_definition.supertypes.clear();
        attacker_definition.power = 40;
        let attacker = register_battlefield(&mut life_simulation, attacker_definition);
        life_simulation
            .state
            .object_mut(attacker)
            .unwrap()
            .summoning_sick = false;
        combat_phase(&mut life_simulation).unwrap();
        assert_eq!(life_simulation.state.player(OPPONENTS[0]).unwrap().life, 0);
        assert!(!life_simulation.living_opponents.contains(&OPPONENTS[0]));
    }

    #[test]
    fn empty_library_is_a_terminal_game_outcome() {
        let deck = vec![
            commander_named("Tiny Commander", vec![]),
            basic_land("Only land", Subtype::Forest, ManaSymbol::Green),
        ];
        let result = simulate(&deck, 0, 61, 10).unwrap();

        assert_eq!(result.outcome, GoldfishOutcome::EmptyLibrary);
        assert_eq!(result.turns, 1);
    }

    #[test]
    fn zone_invariants_hold_through_a_complete_game() {
        let deck = deterministic_deck();
        let mut simulation = prepare_game(&deck, 0, 17).unwrap();

        play_turns(&mut simulation, 8).unwrap();

        simulation.state.validate_invariants().unwrap();
        let zone_count = [
            Zone::Library(GOLDFISH_PLAYER),
            Zone::Hand(GOLDFISH_PLAYER),
            Zone::Battlefield,
            Zone::Graveyard(GOLDFISH_PLAYER),
            Zone::Exile,
            Zone::Stack,
            Zone::Command(GOLDFISH_PLAYER),
        ]
        .iter()
        .map(|zone| simulation.state.cards_in(*zone).len())
        .sum::<usize>();
        assert_eq!(zone_count, deck.len());
        assert!(simulation.state.cards_in(Zone::Stack).is_empty());
    }

    #[test]
    fn previous_result_determinism_is_preserved() {
        let deck = deterministic_deck();
        let first = simulate(&deck, 0, 23, 10).unwrap();
        let second = simulate(&deck, 0, 23, 10).unwrap();

        assert_eq!(first, second);
        assert_eq!(first.turns, 10);
        assert_eq!(first.cards_drawn, 17);
    }

    #[test]
    fn explicit_commander_allows_other_legendary_creatures() {
        let mut deck = deterministic_deck();
        deck.push(commander_named(
            "Other Legend",
            vec![ManaSymbol::Generic(1)],
        ));
        let compiled = compiled_deck(&deck);

        assert_eq!(
            resolve_commander_index(&compiled, "Test Commander").unwrap(),
            0
        );
        assert!(
            resolve_commander_index(&compiled, "Missing Commander")
                .unwrap_err()
                .to_string()
                .contains("found 0")
        );

        let mut repeated_commander = compiled_deck(&deck);
        repeated_commander.cards[0].quantity = 2;
        assert!(
            resolve_commander_index(&repeated_commander, "Test Commander")
                .unwrap_err()
                .to_string()
                .contains("quantity 1")
        );
    }

    #[test]
    fn unsupported_static_spell_and_trigger_nodes_fail_preflight_with_paths() {
        let mut static_card = mana_rock("Static card", 0);
        static_card.abilities = vec![ability(
            AbilityKind::Static,
            Cost::None,
            vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            }],
        )];
        let static_error = validate_runtime_capabilities(&[static_card])
            .unwrap_err()
            .to_string();
        assert!(static_error.contains("cards[0] 'Static card'.abilities[0].effects[0]"));

        let mut spell_card = mana_rock("Spell card", 0);
        spell_card.abilities = vec![ability(
            AbilityKind::Spell,
            Cost::None,
            vec![Effect::DrawCards { amount: 1 }],
        )];
        let spell_error = validate_runtime_capabilities(&[spell_card])
            .unwrap_err()
            .to_string();
        assert!(spell_error.contains("cards[0] 'Spell card'.abilities[0].effects[0]"));

        let mut triggered_card = mana_rock("Triggered card", 0);
        triggered_card.abilities = vec![Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::Upkeep,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::DrawCards { amount: 1 }],
        }];
        // Upkeep triggers are a supported family, so the unsupported effect is named.
        let trigger_error = validate_runtime_capabilities(std::slice::from_ref(&triggered_card))
            .unwrap_err()
            .to_string();
        assert!(
            trigger_error.contains("cards[0] 'Triggered card'.abilities[0].effects[0]"),
            "{trigger_error}"
        );
        // Other trigger events still fail on the trigger itself.
        triggered_card.abilities[0].trigger.as_mut().unwrap().event =
            TriggerEvent::BeginningOfCombat;
        let trigger_error = validate_runtime_capabilities(&[triggered_card])
            .unwrap_err()
            .to_string();
        assert!(trigger_error.contains("cards[0] 'Triggered card'.abilities[0].trigger"));
    }

    #[test]
    fn permanent_tapped_trigger_is_queued_once_and_survives_source_departure() {
        let city_definition = city_of_brass();
        validate_runtime_capabilities(std::slice::from_ref(&city_definition)).unwrap();
        let mut wrong_event = city_definition.clone();
        wrong_event.abilities[1].trigger.as_mut().unwrap().event =
            TriggerEvent::PermanentTappedForMana;
        assert!(
            validate_runtime_capabilities(&[wrong_event])
                .unwrap_err()
                .to_string()
                .contains("only unconditional self PermanentTapped")
        );
        let mut simulation = prepare_game(&deterministic_deck(), 0, 97).unwrap();
        let city = register_battlefield(&mut simulation, city_definition);

        assert!(tap_permanent(&mut simulation, city).unwrap());
        assert_eq!(simulation.ability_stack.len(), 1);
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 40);
        assert!(!tap_permanent(&mut simulation, city).unwrap());
        assert_eq!(simulation.ability_stack.len(), 1);
        simulation.state.set_controller(city, OPPONENTS[0]).unwrap();
        simulation
            .state
            .move_card(city, Zone::Graveyard(GOLDFISH_PLAYER))
            .unwrap();

        resolve_pending_abilities(&mut simulation).unwrap();

        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 39);
        assert_eq!(simulation.state.player(OPPONENTS[0]).unwrap().life, 40);
        assert!(simulation.ability_stack.is_empty());
    }

    #[test]
    fn simultaneous_self_tap_triggers_resolve_lifo_in_definition_placement_order() {
        let trigger = |effect| Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::PermanentTapped,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![effect],
        };
        let definition = CardDefinition {
            name: "Ordered tap triggers".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![
                trigger(Effect::DealDamage {
                    player: AffectedPlayer::Controller,
                    amount: 1,
                }),
                trigger(Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 1,
                }),
            ],
            other_face: None,
        };
        validate_runtime_capabilities(std::slice::from_ref(&definition)).unwrap();
        let mut simulation = prepare_game(&deterministic_deck(), 0, 99).unwrap();
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 1;
        let source = register_battlefield(&mut simulation, definition);

        tap_permanent(&mut simulation, source).unwrap();
        assert_eq!(simulation.ability_stack.len(), 2);
        simulation
            .state
            .move_card(source, Zone::Graveyard(GOLDFISH_PLAYER))
            .unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();

        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 1);
        assert_eq!(simulation.outcome, GoldfishOutcome::TurnLimit);
        assert!(simulation.ability_stack.is_empty());
    }

    #[test]
    fn city_mana_resolves_before_separate_tap_damage_and_lethal_stops_casting() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 101).unwrap();
        simulation
            .state
            .move_card(simulation.commander, Zone::Battlefield)
            .unwrap();
        for card in simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        let city_definition = city_of_brass();
        let city = register_battlefield(&mut simulation, city_definition.clone());
        let mana_ability = city_definition.abilities[0].clone();
        pay_mana_activation_cost(&mut simulation, city, &mana_ability.cost).unwrap();
        assert_eq!(simulation.ability_stack.len(), 1);
        execute_mana_ability(
            &mut simulation,
            city,
            &mana_ability,
            Some(&[ManaSymbol::Green]),
        )
        .unwrap();
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .values()
                .sum::<u32>(),
            1
        );
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 40);
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 39);

        simulation.state.set_tapped(city, false).unwrap();
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 1;
        let candidate_definition = mana_rock("Must not cast", 1);
        let candidate = simulation
            .state
            .register_card(
                candidate_definition.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(candidate, candidate_definition);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        main_phase(&mut simulation, Phase::PrecombatMain).unwrap();

        assert_eq!(simulation.outcome, GoldfishOutcome::DeckPlayerDefeated);
        assert_eq!(
            simulation.state.zone_of(candidate).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn benchmark_aggregation_is_deterministic_and_rejects_censored_large_runs() {
        let results = vec![
            GoldfishResult {
                seed: 1,
                turns: 3,
                outcome: GoldfishOutcome::OpponentsDefeated,
                cards_drawn: 10,
                permanents_cast: 2,
                cards_remaining: 80,
            },
            GoldfishResult {
                seed: 2,
                turns: 5,
                outcome: GoldfishOutcome::EmptyLibrary,
                cards_drawn: 99,
                permanents_cast: 4,
                cards_remaining: 0,
            },
            GoldfishResult {
                seed: 3,
                turns: 10,
                outcome: GoldfishOutcome::TurnLimit,
                cards_drawn: 17,
                permanents_cast: 1,
                cards_remaining: 70,
            },
            GoldfishResult {
                seed: 4,
                turns: 2,
                outcome: GoldfishOutcome::DeckPlayerDefeated,
                cards_drawn: 8,
                permanents_cast: 0,
                cards_remaining: 90,
            },
        ];
        let first = aggregate_results(&results).unwrap();
        let second = aggregate_results(&results).unwrap();

        assert_eq!(first, second);
        assert_eq!(first.completed_games, 3);
        assert_eq!(first.outcome_counts.turn_limit, 1);
        assert_eq!(
            first.turn_histogram,
            BTreeMap::from([(2, 1), (3, 1), (5, 1), (10, 1)])
        );
        assert_eq!(first.median_own_turns, 3);
        assert_eq!(first.p95_own_turns, 3);
        assert!(validate_completion_gate(9_999, &first.outcome_counts).is_ok());
        assert!(
            validate_completion_gate(10_000, &first.outcome_counts)
                .unwrap_err()
                .to_string()
                .contains("turn-limit censored")
        );
        let complete = GoldfishOutcomeCounts {
            turn_limit: 0,
            ..first.outcome_counts
        };
        assert!(validate_completion_gate(10_000, &complete).is_ok());
    }

    #[test]
    fn modeled_creature_decks_pass_preflight_with_combat_enabled() {
        let deck = deterministic_deck();
        validate_runtime_capabilities(&deck).unwrap();
    }

    #[test]
    fn mechanical_mana_conditions_and_commander_identity_are_executed() {
        let deck = deterministic_deck();
        let mut simulation = prepare_game(&deck, 0, 31).unwrap();
        let conditional = CardDefinition {
            name: "Conditional land".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Land],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: Some(Condition::OpponentPresent),
                cost: Cost::TapSource,
                targets: vec![],
                effects: vec![Effect::AddMana {
                    mana: ManaSymbol::Green,
                    amount: 1,
                }],
            }],
            other_face: None,
        };
        let command_tower = CardDefinition {
            name: "Command Tower".into(),
            mana_cost: vec![],
            supertypes: vec![],
            card_types: vec![CardType::Land],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![ability(
                AbilityKind::Mana,
                Cost::TapSource,
                vec![Effect::AddManaCommanderIdentity { amount: 1 }],
            )],
            other_face: None,
        };
        validate_runtime_capabilities(&[conditional.clone(), command_tower.clone()]).unwrap();
        let conditional_id = simulation
            .state
            .register_card(
                conditional.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Battlefield,
                false,
            )
            .unwrap();
        let tower_id = simulation
            .state
            .register_card(
                command_tower.name.clone(),
                GOLDFISH_PLAYER,
                Zone::Battlefield,
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(conditional_id, conditional);
        Arc::make_mut(&mut simulation.definitions).insert(tower_id, command_tower);

        activate_available_mana(&mut simulation).unwrap();

        assert!(simulation.state.object(conditional_id).unwrap().tapped);
        assert!(simulation.state.object(tower_id).unwrap().tapped);
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .get(&Mana::Green),
            Some(&2)
        );
    }

    #[test]
    fn compound_mana_costs_are_exact_atomic_and_malformed_shapes_are_rejected() {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 67).unwrap();
        let mut life_land = basic_land("Pain land", Subtype::Forest, ManaSymbol::Green);
        life_land.abilities[0].cost = Cost::Composite(vec![Cost::TapSource, Cost::PayLife(2)]);
        let life_id = register_battlefield(&mut simulation, life_land.clone());

        let mut sacrifice_land =
            basic_land("Sacrifice land", Subtype::Forest, ManaSymbol::Colorless);
        sacrifice_land.abilities[0].cost =
            Cost::Composite(vec![Cost::TapSource, Cost::SacrificeSource]);
        let sacrifice_id = register_battlefield(&mut simulation, sacrifice_land.clone());
        validate_runtime_capabilities(&[life_land, sacrifice_land]).unwrap();

        activate_available_mana(&mut simulation).unwrap();

        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 38);
        assert!(simulation.state.object(life_id).unwrap().tapped);
        assert_eq!(
            simulation.state.zone_of(sacrifice_id).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .values()
                .sum::<u32>(),
            2
        );

        let mut malformed = basic_land("Malformed", Subtype::Forest, ManaSymbol::Green);
        malformed.abilities[0].cost = Cost::Composite(vec![
            Cost::TapSource,
            Cost::PayLife(1),
            Cost::SacrificeSource,
        ]);
        assert!(
            validate_runtime_capabilities(&[malformed])
                .unwrap_err()
                .to_string()
                .contains(".cost")
        );
    }

    #[test]
    fn malformed_metadata_and_empty_runs_are_rejected() {
        assert!(
            validate_benchmark_request(0, 10)
                .unwrap_err()
                .to_string()
                .contains("at least one game")
        );
        assert!(
            validate_benchmark_request(10, 0)
                .unwrap_err()
                .to_string()
                .contains("at least one turn")
        );

        let deck = deterministic_deck();
        let mut malformed = compiled_deck(&deck);
        malformed.total_cards += 1;
        assert!(
            validate_compiled_deck_metadata(&malformed)
                .unwrap_err()
                .to_string()
                .contains("quantities sum")
        );
    }

    fn activated_artifact(
        name: &str,
        cost: Cost,
        targets: Vec<crate::ir::TargetSpec>,
        effect: Effect,
    ) -> CardDefinition {
        let mut card = mana_rock(name, 1);
        card.abilities = vec![Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost,
            targets,
            effects: vec![effect],
        }];
        card
    }

    fn artifact_target() -> crate::ir::TargetSpec {
        crate::ir::TargetSpec {
            zones: vec![crate::ir::Zone::Battlefield],
            filter: crate::ir::ObjectFilter {
                controller: None,
                owner: None,
                card_types: vec![CardType::Artifact],
                subtypes: vec![],
                excluded_card_types: vec![],
                excluded_subtypes: vec![],
                token: None,
                basic: None,
                minimum_mana_value: None,
                maximum_mana_value: None,
                land_alternative_nonbasic: false,
                keyword: None,
                combat: None,
            },
            minimum: 1,
            maximum: 1,
        }
    }

    fn tap_and_mana(amount: u8) -> Cost {
        Cost::Composite(vec![
            Cost::TapSource,
            Cost::Mana(vec![ManaSymbol::Generic(amount)]),
        ])
    }

    fn voltaic_key() -> CardDefinition {
        activated_artifact(
            "Voltaic Key",
            tap_and_mana(1),
            vec![artifact_target()],
            Effect::UntapTarget,
        )
    }

    fn vault() -> CardDefinition {
        let mut card = mana_rock("Vault", 1);
        card.abilities[0].effects = vec![Effect::AddMana {
            mana: ManaSymbol::Colorless,
            amount: 3,
        }];
        card
    }

    fn quicksilver_amulet() -> CardDefinition {
        activated_artifact(
            "Quicksilver Amulet",
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(4)]),
                Cost::TapSource,
            ]),
            vec![],
            Effect::PutFromHandOntoBattlefield {
                filter: crate::ir::SearchLibraryFilter {
                    card_types: vec![CardType::Creature],
                    subtypes_any: vec![],
                    basic: None,
                },
                optional: true,
                tapped: false,
                maximum: Some(1),
            },
        )
    }

    fn nevinyrrals_disk() -> CardDefinition {
        let mut card = activated_artifact(
            "Nevinyrral's Disk",
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::TapSource,
            ]),
            vec![],
            Effect::DestroyAll {
                filter: crate::ir::PermanentFilter {
                    controller: ControllerPredicate::Any,
                    token: false,
                    untapped: false,
                    card_types: vec![
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                    ],
                    excluded_subtypes: vec![],
                    minimum_mana_value: None,
                },
                no_regen: false,
            },
        );
        card.mana_cost = vec![ManaSymbol::Generic(4)];
        card.abilities.insert(
            0,
            ability(
                AbilityKind::Replacement,
                Cost::None,
                vec![Effect::SelfEntry {
                    replacement: crate::ir::EntryReplacement::AlwaysTapped,
                }],
            ),
        );
        card
    }

    fn creature(name: &str, cost: u8) -> CardDefinition {
        let mut card = mana_rock(name, cost);
        card.card_types = vec![CardType::Creature];
        // Reach only matters for blocking, which goldfish never does.
        card.abilities = vec![ability(
            AbilityKind::Static,
            Cost::None,
            vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Reach,
            }],
        )];
        card.power = 3;
        card.toughness = 3;
        card
    }

    fn forest() -> CardDefinition {
        basic_land("Forest", Subtype::Forest, ManaSymbol::Green)
    }

    fn activation_game(commander_cost: u8) -> Simulation {
        prepare_game(
            &[commander_named(
                "Commander",
                vec![ManaSymbol::Generic(commander_cost)],
            )],
            0,
            5,
        )
        .unwrap()
    }

    fn tapped(simulation: &Simulation, card: CardInstanceId) -> bool {
        simulation.state.object(card).unwrap().tapped
    }

    #[test]
    fn activated_preflight_accepts_only_policy_backed_shapes_with_precise_paths() {
        let deck = [voltaic_key(), quicksilver_amulet(), nevinyrrals_disk()];
        validate_runtime_capabilities(&deck).unwrap();
        let graveyard = crate::ir::TargetSpec {
            zones: vec![crate::ir::Zone::Graveyard],
            ..artifact_target()
        };
        for (card, expected) in [
            (
                activated_artifact(
                    "Granter",
                    Cost::TapSource,
                    vec![artifact_target()],
                    Effect::GainAbilityTarget {
                        keyword: Keyword::Haste,
                        duration: crate::ir::Duration::EndOfTurn,
                    },
                ),
                "abilities[0].effects[0]: activated effect GainAbilityTarget",
            ),
            (
                activated_artifact(
                    "Shooter",
                    Cost::TapSource,
                    vec![artifact_target()],
                    Effect::DealDamageToTarget { amount: 1 },
                ),
                "abilities[0].effects[0]: activated effect DealDamageToTarget",
            ),
            (
                activated_artifact(
                    "Raiser",
                    Cost::TapSource,
                    vec![graveyard],
                    Effect::ReturnFromGraveyardToHandTarget,
                ),
                "abilities[0].effects[0]: activated effect ReturnFromGraveyardToHandTarget",
            ),
            (
                // Search-to-hand has a policy (Ring of Three Wishes), but only wish counters
                // are stored by the goldfish runtime.
                activated_artifact(
                    "Plus Tutor",
                    Cost::Composite(vec![
                        Cost::TapSource,
                        Cost::RemoveCounters {
                            counter: crate::ir::CounterType::PlusOnePlusOne,
                            amount: 1,
                        },
                    ]),
                    vec![],
                    Effect::SearchLibraryPutInHand {
                        filter: crate::ir::SearchLibraryFilter {
                            card_types: vec![],
                            subtypes_any: vec![],
                            basic: None,
                        },
                        reveal: false,
                    },
                ),
                "abilities[0].cost: remove-counters cost",
            ),
            (
                activated_artifact(
                    "Double Wish",
                    Cost::Composite(vec![
                        Cost::TapSource,
                        Cost::RemoveCounters {
                            counter: crate::ir::CounterType::Wish,
                            amount: 1,
                        },
                        Cost::RemoveCounters {
                            counter: crate::ir::CounterType::Wish,
                            amount: 1,
                        },
                    ]),
                    vec![],
                    Effect::SearchLibraryPutInHand {
                        filter: crate::ir::SearchLibraryFilter {
                            card_types: vec![],
                            subtypes_any: vec![],
                            basic: None,
                        },
                        reveal: false,
                    },
                ),
                "abilities[0].cost: activated cost",
            ),
            (
                activated_artifact(
                    "Pricey Key",
                    Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)]),
                    vec![artifact_target()],
                    Effect::UntapTarget,
                ),
                "abilities[0].cost: activated cost",
            ),
            (
                activated_artifact(
                    "Tapless Disk",
                    Cost::Mana(vec![ManaSymbol::Generic(1)]),
                    vec![],
                    nevinyrrals_disk().abilities[1].effects[0].clone(),
                ),
                "abilities[0].cost: activated cost",
            ),
        ] {
            let error = validate_runtime_capabilities(std::slice::from_ref(&card))
                .unwrap_err()
                .to_string();
            assert!(error.contains(expected), "{error}");
            assert!(error.contains(&format!("'{}'", card.name)), "{error}");
        }
        let mut land_amulet = quicksilver_amulet();
        let Effect::PutFromHandOntoBattlefield { filter, .. } =
            &mut land_amulet.abilities[0].effects[0]
        else {
            unreachable!()
        };
        filter.card_types = vec![CardType::Land];
        let error = validate_runtime_capabilities(&[land_amulet])
            .unwrap_err()
            .to_string();
        assert!(error.contains("abilities[0].effects[0].filter"), "{error}");
        let mut conditional = voltaic_key();
        conditional.abilities[0].activation_condition = Some(Condition::YourTurn);
        // The IR validator already rejects conditional activated effects.
        let error = format!(
            "{:#}",
            validate_runtime_capabilities(&[conditional]).unwrap_err()
        );
        assert!(
            error.contains("'Voltaic Key': invalid card definition"),
            "{error}"
        );
        assert!(error.contains("unconditional"), "{error}");
    }

    #[test]
    fn voltaic_key_untaps_only_a_net_positive_mana_artifact_while_a_card_waits() {
        let mut simulation = activation_game(9);
        let key = register_battlefield(&mut simulation, voltaic_key());
        let big = register_battlefield(&mut simulation, vault());
        let rock = register_battlefield(&mut simulation, mana_rock("Rock", 1));
        let land = register_battlefield(&mut simulation, forest());
        simulation.state.set_tapped(big, true).unwrap();
        simulation.state.set_tapped(rock, true).unwrap();
        let big_object = simulation.state.card(big).unwrap().object_id;
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert!(!tapped(&simulation, big));
        assert_eq!(simulation.state.card(big).unwrap().object_id, big_object);
        // The one-mana rock is not net-positive; costs were paid with the Forest.
        assert!(tapped(&simulation, rock));
        assert!(tapped(&simulation, key));
        assert!(tapped(&simulation, land));
        assert!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .is_empty()
        );
        // The key is tapped: no further activation, so the loop is bounded.
        assert!(!activate_next_ability(&mut simulation).unwrap());

        for setup in [
            "only-one-mana-target",
            "nothing-waiting",
            "cannot-pay",
            "stunned",
        ] {
            let mut simulation = activation_game(if setup == "nothing-waiting" { 0 } else { 9 });
            register_battlefield(&mut simulation, voltaic_key());
            let target = if setup == "only-one-mana-target" {
                register_battlefield(&mut simulation, mana_rock("Rock", 1))
            } else {
                register_battlefield(&mut simulation, vault())
            };
            simulation.state.set_tapped(target, true).unwrap();
            if setup != "cannot-pay" {
                register_battlefield(&mut simulation, forest());
            }
            if setup == "nothing-waiting" {
                let commander = simulation.commander;
                simulation.state.move_card(commander, Zone::Exile).unwrap();
            }
            if setup == "stunned" {
                simulation.state.add_counter(target, "stun", 1).unwrap();
            }
            let before = simulation.state.clone();
            assert!(!activate_next_ability(&mut simulation).unwrap(), "{setup}");
            assert_eq!(simulation.state, before, "{setup}");
        }
    }

    #[test]
    fn voltaic_key_main_phase_enables_a_cast_and_terminates() {
        for with_key in [false, true] {
            let mut simulation = activation_game(20);
            if with_key {
                register_battlefield(&mut simulation, voltaic_key());
            }
            let big = register_battlefield(&mut simulation, vault());
            register_battlefield(&mut simulation, forest());
            simulation.state.set_tapped(big, true).unwrap();
            let relic = register_zone(
                &mut simulation,
                mana_rock("Relic", 3),
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
            let expected = if with_key {
                Zone::Battlefield
            } else {
                Zone::Hand(GOLDFISH_PLAYER)
            };
            assert_eq!(simulation.state.zone_of(relic).unwrap(), expected);
            simulation.state.validate_invariants().unwrap();
        }
    }

    #[test]
    fn quicksilver_amulet_puts_the_largest_uncastable_creature_from_hand() {
        let mut simulation = activation_game(20);
        let amulet = register_battlefield(&mut simulation, quicksilver_amulet());
        let rocks: Vec<_> = (0..4)
            .map(|index| {
                register_battlefield(&mut simulation, mana_rock(&format!("Rock {index}"), 1))
            })
            .collect();
        let hand = |simulation: &mut Simulation, card| {
            register_zone(
                simulation,
                card,
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            )
        };
        let castable = hand(&mut simulation, creature("Castable", 2));
        let medium = hand(&mut simulation, creature("Medium", 6));
        let titan = hand(&mut simulation, creature("Titan", 9));
        let relic = hand(&mut simulation, mana_rock("Big Relic", 12));
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(titan).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.object(titan).unwrap().controller,
            GOLDFISH_PLAYER
        );
        for card in [castable, medium, relic] {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        assert!(tapped(&simulation, amulet));
        assert!(rocks.iter().all(|rock| tapped(&simulation, *rock)));
        assert_eq!(simulation.permanents_cast, 0);
        assert!(!activate_next_ability(&mut simulation).unwrap());

        // No eligible card, or the {4} cannot be paid: no activation and no state change.
        for setup in ["only-castable", "three-rocks", "noncreature-only"] {
            let mut simulation = activation_game(20);
            register_battlefield(&mut simulation, quicksilver_amulet());
            for index in 0..if setup == "three-rocks" { 3 } else { 4 } {
                register_battlefield(&mut simulation, mana_rock(&format!("Rock {index}"), 1));
            }
            let card = match setup {
                "only-castable" => creature("Castable", 2),
                "noncreature-only" => mana_rock("Big Relic", 12),
                _ => creature("Titan", 9),
            };
            register_zone(
                &mut simulation,
                card,
                GOLDFISH_PLAYER,
                Zone::Hand(GOLDFISH_PLAYER),
            );
            let before = simulation.state.clone();
            assert!(!activate_next_ability(&mut simulation).unwrap(), "{setup}");
            assert_eq!(simulation.state, before, "{setup}");
        }
    }

    #[test]
    fn nevinyrrals_disk_enters_tapped_and_never_wipes_its_own_goldfish_board() {
        let mut simulation = activation_game(20);
        let disk = register_zone(
            &mut simulation,
            nevinyrrals_disk(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        simulation
            .state
            .enter_battlefield(
                disk,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        assert!(tapped(&simulation, disk));
        simulation.state.set_tapped(disk, false).unwrap();
        register_battlefield(&mut simulation, forest());
        register_battlefield(&mut simulation, mana_rock("Rock", 1));
        let before = simulation.state.clone();
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state, before);

        // When opponents control more destroyable permanents, it fires and resolves fully.
        let opponent = |simulation: &mut Simulation, card| {
            register_zone(simulation, card, OPPONENTS[0], Zone::Battlefield)
        };
        let relics: Vec<_> = (0..2)
            .map(|index| opponent(&mut simulation, mana_rock(&format!("Opposing {index}"), 2)))
            .collect();
        let mut sturdy = mana_rock("Sturdy", 2);
        sturdy.abilities.push(ability(
            AbilityKind::Static,
            Cost::None,
            vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Indestructible,
            }],
        ));
        let sturdy = opponent(&mut simulation, sturdy);
        let bear = opponent(&mut simulation, creature("Bear", 2));
        assert!(activate_next_ability(&mut simulation).unwrap());
        for card in relics.iter().chain([&bear]) {
            assert_eq!(
                simulation.state.zone_of(*card).unwrap(),
                Zone::Graveyard(OPPONENTS[0])
            );
        }
        assert_eq!(simulation.state.zone_of(sturdy).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(disk).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        // Lands are outside the filter; the rock paid the {1} and was then destroyed.
        let lands = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| simulation.definitions[*card].name == "Forest")
            .count();
        assert_eq!(lands, 1);
        simulation.state.validate_invariants().unwrap();
    }

    fn ring() -> CardDefinition {
        crate::mutation::mana_tests::ring_of_three_wishes()
    }

    fn wish_counters(simulation: &Simulation, card: CardInstanceId) -> u32 {
        simulation
            .state
            .object(card)
            .unwrap()
            .counters
            .get("wish")
            .copied()
            .unwrap_or_default()
    }

    /// A goldfish game with Ring of Three Wishes entered from hand (through the real entry
    /// path), five untapped Forests, and `library` in the goldfish player's library.
    fn ring_game(
        library: Vec<CardDefinition>,
    ) -> (Simulation, CardInstanceId, Vec<CardInstanceId>) {
        let mut simulation = activation_game(20);
        for card in simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        let ring = register_zone(
            &mut simulation,
            ring(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        simulation
            .state
            .enter_battlefield(
                ring,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        for _ in 0..5 {
            register_battlefield(&mut simulation, forest());
        }
        let library = library
            .into_iter()
            .map(|card| {
                register_zone(
                    &mut simulation,
                    card,
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                )
            })
            .collect();
        (simulation, ring, library)
    }

    fn untap_all(simulation: &mut Simulation) {
        for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
            simulation.state.set_tapped(card, false).unwrap();
        }
    }

    #[test]
    fn ring_of_three_wishes_passes_preflight_and_other_counter_entries_fail_closed() {
        validate_runtime_capabilities(&[ring()]).unwrap();
        let mut plus = ring();
        plus.abilities[0].effects = vec![Effect::SelfEntry {
            replacement: crate::ir::EntryReplacement::WithCounters {
                counter: crate::ir::CounterType::PlusOnePlusOne,
                amount: 3,
            },
        }];
        let error = validate_runtime_capabilities(&[plus])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("unsupported self-entry replacement"),
            "{error}"
        );
    }

    #[test]
    fn ring_of_three_wishes_enters_with_counters_tutors_and_exhausts() {
        let (mut simulation, ring, library) = ring_game(vec![
            creature("Small", 2),
            creature("Titan A", 9),
            forest(),
            creature("Titan B", 9),
            creature("Medium", 6),
        ]);
        // The entry replacement put exactly three wish counters on the fresh object.
        assert_eq!(wish_counters(&simulation, ring), 3);
        assert!(!tapped(&simulation, ring));

        // Highest mana value castable card; Titan A and B tie, so the lower id wins.
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(library[1]).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(wish_counters(&simulation, ring), 2);
        assert!(tapped(&simulation, ring));
        assert_eq!(
            simulation
                .state
                .cards_in(Zone::Battlefield)
                .iter()
                .filter(|card| tapped(&simulation, **card))
                .count(),
            6
        );
        // Tapped: no second activation this untap.
        assert!(!activate_next_ability(&mut simulation).unwrap());

        untap_all(&mut simulation);
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(library[3]).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(wish_counters(&simulation, ring), 1);
        untap_all(&mut simulation);
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(library[4]).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(wish_counters(&simulation, ring), 0);
        assert!(
            !simulation
                .state
                .object(ring)
                .unwrap()
                .counters
                .contains_key("wish")
        );

        // No wish counters left: untapped, funded, and a castable card in the library, but
        // the activation is illegal and nothing changes.
        untap_all(&mut simulation);
        let before = simulation.clone();
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state, before.state);
        assert_eq!(
            simulation.state.zone_of(library[0]).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        assert!(
            activate_goldfish_ability(&mut simulation, ring, 1, ActivationChoice::SearchToHand)
                .unwrap_err()
                .to_string()
                .contains("lacks the counters")
        );
        assert_eq!(simulation.state, before.state);
    }

    #[test]
    fn ring_of_three_wishes_declines_without_a_castable_target_or_mana() {
        // Only lands in the library: the policy declines and pays nothing.
        let (mut simulation, ring, _) = ring_game(vec![forest(), forest()]);
        let before = simulation.clone();
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state, before.state);
        assert_eq!(wish_counters(&simulation, ring), 3);

        // Four untapped Forests cannot pay {5}.
        let (mut simulation, ring, _) = ring_game(vec![creature("Titan", 9)]);
        let forest_card = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .copied()
            .find(|card| simulation.definitions[card].name == "Forest")
            .unwrap();
        simulation.state.set_tapped(forest_card, true).unwrap();
        let before = simulation.clone();
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state, before.state);
        assert_eq!(wish_counters(&simulation, ring), 3);
    }

    #[test]
    fn decks_with_ring_of_three_wishes_simulate_deterministically() {
        let mut deck = vec![commander_named(
            "Test Commander",
            vec![ManaSymbol::Generic(30)],
        )];
        for index in 0..40 {
            deck.push(basic_land(
                &format!("Forest {index}"),
                Subtype::Forest,
                ManaSymbol::Green,
            ));
        }
        for index in 0..6 {
            let mut copy = ring();
            copy.name = format!("Ring {index}");
            deck.push(copy);
        }
        for index in 0..20 {
            deck.push(creature(&format!("Beast {index}"), 7));
        }
        validate_runtime_capabilities(&deck).unwrap();
        let mut activations = 0;
        for seed in 1..=12 {
            let first = simulate(&deck, 0, seed, 14).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 14).unwrap());
            let mut simulation = prepare_game(&deck, 0, seed).unwrap();
            play_turns(&mut simulation, 14).unwrap();
            assert_eq!(simulation.result(), first);
            activations += simulation.policy_activations;
            for card in simulation.state.cards_in(Zone::Battlefield) {
                if simulation.definitions[card].name.starts_with("Ring") {
                    assert!(wish_counters(&simulation, *card) <= 3);
                }
            }
        }
        assert!(
            activations > 0,
            "Ring of Three Wishes never activated in real games"
        );
    }

    #[test]
    fn decks_with_policy_activations_simulate_deterministically() {
        let mut deck = vec![commander_named(
            "Test Commander",
            vec![ManaSymbol::Generic(2), ManaSymbol::Green],
        )];
        for index in 0..30 {
            deck.push(basic_land(
                &format!("Forest {index}"),
                Subtype::Forest,
                ManaSymbol::Green,
            ));
        }
        for index in 0..4 {
            let mut key = voltaic_key();
            key.name = format!("Key {index}");
            deck.push(key);
            let mut amulet = quicksilver_amulet();
            amulet.name = format!("Amulet {index}");
            deck.push(amulet);
            let mut disk = nevinyrrals_disk();
            disk.name = format!("Disk {index}");
            deck.push(disk);
            let mut big = vault();
            big.name = format!("Vault {index}");
            deck.push(big);
        }
        for index in 0..13 {
            deck.push(creature(&format!("Beast {index}"), 7));
        }
        validate_runtime_capabilities(&deck).unwrap();
        let mut activations = 0;
        for seed in 1..=20 {
            let first = simulate(&deck, 0, seed, 12).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 12).unwrap());
            let mut simulation = prepare_game(&deck, 0, seed).unwrap();
            play_turns(&mut simulation, 12).unwrap();
            assert_eq!(simulation.result(), first);
            activations += simulation.policy_activations;
            // Disks never fire without opposing permanents, so no Disk is ever destroyed.
            for card in simulation.state.cards_in(Zone::Graveyard(GOLDFISH_PLAYER)) {
                assert!(!simulation.definitions[card].name.starts_with("Disk"));
            }
        }
        assert!(activations > 0, "the policy never activated in real games");
    }

    /// A goldfish game at the start of the goldfish player's turn (before its untap step),
    /// with a real Mana Vault on the battlefield and `forests` untapped Forests.
    fn vault_game(vault_tapped: bool, forests: usize) -> (Simulation, CardInstanceId) {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 47).unwrap();
        for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        let vault = register_battlefield(&mut simulation, crate::scenario::test_mana_vault());
        simulation.state.object_mut(vault).unwrap().tapped = vault_tapped;
        for _ in 0..forests {
            register_battlefield(&mut simulation, forest());
        }
        // Advance to the goldfish player's next turn so the untap step is a real one.
        for _ in 0..4 {
            finish_active_turn(&mut simulation).unwrap();
        }
        assert_eq!(simulation.state.turn.active_player, GOLDFISH_PLAYER);
        (simulation, vault)
    }

    #[test]
    fn mana_vault_passes_preflight_and_other_step_trigger_shapes_fail_closed() {
        let vault = crate::scenario::test_mana_vault();
        validate_runtime_capabilities(std::slice::from_ref(&vault)).unwrap();
        for (index, mutate) in [
            (|card: &mut CardDefinition| {
                card.abilities[2].trigger.as_mut().unwrap().condition = Some(Condition::YourTurn)
            }) as fn(&mut CardDefinition),
            |card| card.abilities[2].effects = vec![Effect::DrawCards { amount: 1 }],
            |card| {
                card.abilities[1].effects = vec![Effect::DoIfCostPaid {
                    cost: Cost::Mana(vec![ManaSymbol::Generic(3), ManaSymbol::Green]),
                    effect: Box::new(Effect::UntapSource),
                }]
            },
            |card| {
                card.abilities[2].effects = vec![Effect::DealDamage {
                    player: AffectedPlayer::EachOpponent,
                    amount: 1,
                }]
            },
        ]
        .into_iter()
        .enumerate()
        {
            let mut card = vault.clone();
            mutate(&mut card);
            assert!(
                validate_runtime_capabilities(&[card]).is_err(),
                "shape {index} must fail closed"
            );
        }
    }

    #[test]
    fn mana_vault_stays_tapped_through_its_untap_step_and_draw_damages_its_controller() {
        // Three Forests cannot pay {4}: the policy declines, the Vault stays tapped through
        // the untap step and upkeep, and the draw-step trigger deals 1 damage.
        let (mut simulation, vault) = vault_game(true, 3);
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        assert!(beginning_phase(&mut simulation).unwrap());
        assert!(tapped(&simulation, vault));
        assert_eq!(simulation.optional_payments, 0);
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life - 1
        );
        // The Forests untapped normally and were not tapped for a declined payment.
        assert!(
            simulation
                .state
                .cards_in(Zone::Battlefield)
                .iter()
                .filter(|card| **card != vault)
                .all(|card| !tapped(&simulation, *card))
        );
    }

    #[test]
    fn mana_vault_upkeep_payment_untaps_it_and_prevents_draw_damage() {
        let (mut simulation, vault) = vault_game(true, 5);
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        assert!(beginning_phase(&mut simulation).unwrap());
        assert!(!tapped(&simulation, vault));
        assert_eq!(simulation.optional_payments, 1);
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
        let tapped_forests = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| **card != vault && tapped(&simulation, **card))
            .count();
        assert_eq!(tapped_forests, 4, "exactly {{4}} was paid");
        assert!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .values()
                .all(|amount| *amount == 0)
        );
    }

    #[test]
    fn untapped_mana_vault_declines_payment_and_takes_no_draw_damage() {
        let (mut simulation, vault) = vault_game(false, 5);
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        assert!(beginning_phase(&mut simulation).unwrap());
        assert!(!tapped(&simulation, vault));
        assert_eq!(
            simulation.optional_payments, 0,
            "untapped: payment declined"
        );
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
        assert!(
            simulation
                .state
                .cards_in(Zone::Battlefield)
                .iter()
                .all(|card| !tapped(&simulation, *card))
        );
    }

    #[test]
    fn draw_trigger_rechecks_its_intervening_if_on_resolution() {
        let (mut simulation, vault) = vault_game(true, 0);
        transition_to(&mut simulation, Phase::Beginning, Step::Draw).unwrap();
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        let definition = simulation.definitions[&vault].clone();
        let trigger = definition.abilities[2].trigger.clone().unwrap();
        simulation.ability_stack.push(PendingAbility {
            controller: GOLDFISH_PLAYER,
            effects: definition.abilities[2].effects.clone(),
            source: Some(vault),
            intervening_if: trigger.condition,
        });
        simulation.state.object_mut(vault).unwrap().tapped = false;
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
    }

    #[test]
    fn decks_with_mana_vault_goldfish_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..4 {
            let mut vault = crate::scenario::test_mana_vault();
            vault.name = format!("Mana Vault {index}");
            deck[index + 25] = vault;
        }
        validate_runtime_capabilities(&deck).unwrap();
        let mut payments = 0;
        for seed in 1..=20 {
            let first = simulate(&deck, 0, seed, 12).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 12).unwrap());
            let mut simulation = prepare_game(&deck, 0, seed).unwrap();
            play_turns(&mut simulation, 12).unwrap();
            assert_eq!(simulation.result(), first);
            payments += simulation.optional_payments;
        }
        assert!(payments > 0, "the payment policy never paid in real games");
    }

    fn ghalta() -> CardDefinition {
        crate::generated::ghalta_stampede_tyrant::definition().clone()
    }

    /// A nonlegendary creature with Ghalta's ETB trigger for `card_types` cards.
    fn etb_putter(name: &str, cost: u8, card_types: Vec<CardType>) -> CardDefinition {
        let mut card = creature(name, cost);
        let mut trigger = ghalta().abilities[1].clone();
        let Effect::PutFromHandOntoBattlefield { filter, .. } = &mut trigger.effects[0] else {
            unreachable!("Ghalta's ETB puts from hand");
        };
        filter.card_types = card_types;
        card.abilities.push(trigger);
        card
    }

    fn hand_card(simulation: &mut Simulation, card: CardDefinition) -> CardInstanceId {
        register_zone(
            simulation,
            card,
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        )
    }

    #[test]
    fn enters_trigger_preflight_accepts_only_the_any_number_put_shape() {
        validate_runtime_capabilities(&[ghalta()]).unwrap();
        let with = |change: &dyn Fn(&mut Ability)| {
            let mut card = ghalta();
            change(&mut card.abilities[1]);
            card
        };
        let effect =
            |change: &dyn Fn(&mut Effect)| with(&|ability| change(&mut ability.effects[0]));
        for (card, expected) in [
            (
                effect(&|effect| {
                    if let Effect::PutFromHandOntoBattlefield { maximum, .. } = effect {
                        *maximum = Some(1);
                    }
                }),
                "abilities[1].effects",
            ),
            (
                effect(&|effect| {
                    if let Effect::PutFromHandOntoBattlefield { optional, .. } = effect {
                        *optional = false;
                    }
                }),
                "abilities[1].effects",
            ),
            (
                effect(&|effect| {
                    if let Effect::PutFromHandOntoBattlefield { filter, .. } = effect {
                        filter.card_types = vec![CardType::Land];
                    }
                }),
                "abilities[1].effects",
            ),
            (
                effect(&|effect| {
                    if let Effect::PutFromHandOntoBattlefield { filter, .. } = effect {
                        filter.card_types.clear();
                    }
                }),
                "abilities[1].effects",
            ),
            (
                effect(&|effect| *effect = Effect::DrawCards { amount: 0 }),
                "abilities[1].effects",
            ),
            (
                effect(&|effect| {
                    *effect = Effect::ChangeLife {
                        player: AffectedPlayer::Controller,
                        amount: 1,
                    }
                }),
                "abilities[1].effects",
            ),
            (
                with(&|ability| {
                    ability.trigger.as_mut().unwrap().condition =
                        Some(Condition::SourceTapped(false));
                }),
                "abilities[1].trigger",
            ),
        ] {
            let error = format!("{:#}", validate_runtime_capabilities(&[card]).unwrap_err());
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    #[test]
    fn casting_ghalta_puts_every_creature_card_from_hand_untapped() {
        let mut simulation = activation_game(20);
        let tyrant = hand_card(&mut simulation, ghalta());
        let bear = hand_card(&mut simulation, creature("Bear", 2));
        let titan = hand_card(&mut simulation, creature("Titan", 9));
        let relic = hand_card(&mut simulation, mana_rock("Big Relic", 12));
        let land = hand_card(&mut simulation, forest());
        let opponent_creature = register_zone(
            &mut simulation,
            creature("Rival", 2),
            OPPONENTS[0],
            Zone::Hand(OPPONENTS[0]),
        );
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, 8)
            .unwrap();
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert!(simulation.ability_stack.is_empty());
        for card in [tyrant, bear, titan] {
            assert_eq!(simulation.state.zone_of(card).unwrap(), Zone::Battlefield);
            let object = simulation.state.object(card).unwrap();
            assert_eq!(object.controller, GOLDFISH_PLAYER);
            assert!(!object.tapped);
            assert!(object.summoning_sick);
        }
        for card in [relic, land] {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        assert_eq!(
            simulation.state.zone_of(opponent_creature).unwrap(),
            Zone::Hand(OPPONENTS[0])
        );
        // Only Ghalta was cast; the others were put onto the battlefield.
        assert_eq!(simulation.permanents_cast, 1);
        simulation.state.validate_invariants().unwrap();

        // Nothing eligible: the trigger resolves and puts nothing.
        let mut simulation = activation_game(20);
        let tyrant = hand_card(&mut simulation, ghalta());
        let relic = hand_card(&mut simulation, mana_rock("Big Relic", 12));
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, 8)
            .unwrap();
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(tyrant).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(relic).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert!(simulation.ability_stack.is_empty());
    }

    #[test]
    fn ghalta_never_puts_held_creature_cards_from_hand() {
        // Held cards are never cast or put onto the battlefield (`is_castable_card`): Ghalta's
        // put-all must leave a held creature in hand while still putting an ordinary creature
        // and Etali (castable since the Etali slice; its enters trigger resolves).
        let mut simulation = activation_game(20);
        let tyrant = hand_card(&mut simulation, ghalta());
        let bear = hand_card(&mut simulation, creature("Bear", 2));
        let etali = hand_card(&mut simulation, etali_card());
        let held = [crate::generated::tyrranax_rex::definition().clone()].map(|mut card| {
            card.name = "Held Rex".into();
            card.abilities.clear();
            card.card_types = vec![CardType::Creature, CardType::Land];
            assert!(!is_castable_card(&card), "{}", card.name);
            hand_card(&mut simulation, card)
        });
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, 8)
            .unwrap();
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert!(simulation.ability_stack.is_empty());
        for card in [tyrant, bear, etali] {
            assert_eq!(simulation.state.zone_of(card).unwrap(), Zone::Battlefield);
        }
        assert_eq!(simulation.metrics.etali_saga["etali_triggers"], 1);
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn cards_put_by_ghalta_run_their_own_etb_triggers() {
        let mut simulation = activation_game(20);
        let tyrant = hand_card(&mut simulation, ghalta());
        // Put by Ghalta, it then puts the artifact Ghalta could not.
        let putter = hand_card(
            &mut simulation,
            etb_putter("Artifact Herald", 9, vec![CardType::Artifact]),
        );
        let relic = hand_card(&mut simulation, mana_rock("Big Relic", 12));
        let land = hand_card(&mut simulation, forest());
        validate_runtime_capabilities(&[
            simulation.definitions[&tyrant].clone(),
            simulation.definitions[&putter].clone(),
        ])
        .unwrap();
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, 8)
            .unwrap();
        assert!(cast_next_permanent(&mut simulation).unwrap());
        for card in [tyrant, putter, relic] {
            assert_eq!(simulation.state.zone_of(card).unwrap(), Zone::Battlefield);
        }
        assert_eq!(
            simulation.state.zone_of(land).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert!(simulation.ability_stack.is_empty());
    }

    #[test]
    fn quicksilver_amulet_never_puts_held_creature_cards() {
        // Etali (castable since the Etali slice) is put by the Amulet when the colorless rocks
        // can't cast it; its enters trigger resolves.
        let mut simulation = activation_game(20);
        register_battlefield(&mut simulation, quicksilver_amulet());
        for index in 0..4 {
            register_battlefield(&mut simulation, mana_rock(&format!("Rock {index}"), 1));
        }
        let etali = hand_card(&mut simulation, etali_card());
        assert!(is_castable_card(&simulation.definitions[&etali]));
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(etali).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.metrics.etali_saga["etali_triggers"], 1);
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn ghalta_put_by_quicksilver_amulet_still_triggers() {
        let mut simulation = activation_game(20);
        register_battlefield(&mut simulation, quicksilver_amulet());
        for index in 0..4 {
            register_battlefield(&mut simulation, mana_rock(&format!("Rock {index}"), 1));
        }
        let tyrant = hand_card(&mut simulation, ghalta());
        // Bear is castable from the rocks, so the Amulet skips it and puts Ghalta (not
        // castable from colorless mana); Ghalta's trigger then puts Bear.
        let bear = hand_card(&mut simulation, creature("Bear", 2));
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(tyrant).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.state.zone_of(bear).unwrap(), Zone::Battlefield);
        assert!(simulation.ability_stack.is_empty());
    }

    fn garruk() -> CardDefinition {
        crate::generated::garruks_uprising::definition().clone()
    }

    fn big(name: &str, power: i32) -> CardDefinition {
        let mut card = creature(name, 2);
        card.power = power;
        card.toughness = power;
        card
    }

    /// A game whose goldfish library holds `cards` forests, so draws are observable.
    fn uprising_game(cards: usize) -> Simulation {
        let mut simulation = activation_game(20);
        for index in 0..cards {
            let mut land = forest();
            land.name = format!("Library Forest {index}");
            register_zone(
                &mut simulation,
                land,
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
        }
        simulation
    }

    fn library_size(simulation: &Simulation) -> usize {
        simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .len()
    }

    fn add_green(simulation: &mut Simulation, amount: u32) {
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Green, amount)
            .unwrap();
    }

    #[test]
    fn garruk_preflight_accepts_only_its_exact_shapes() {
        validate_runtime_capabilities(&[garruk()]).unwrap();
        let with = |index: usize, change: &dyn Fn(&mut Ability)| {
            let mut card = garruk();
            change(&mut card.abilities[index]);
            card
        };
        for (card, expected) in [
            (
                with(0, &|ability| {
                    ability.trigger.as_mut().unwrap().condition = Some(Condition::YourTurn)
                }),
                "abilities[0].trigger",
            ),
            (
                with(0, &|ability| {
                    ability.effects = vec![Effect::DrawCards { amount: 0 }]
                }),
                "abilities[0]",
            ),
            (
                with(0, &|ability| {
                    ability.effects.push(Effect::DrawCards { amount: 1 })
                }),
                "abilities[0]",
            ),
            (
                with(2, &|ability| {
                    ability.trigger.as_mut().unwrap().condition =
                        Some(Condition::ControlsCreatureWithPowerAtLeast(4))
                }),
                "cards[0]",
            ),
            (
                with(2, &|ability| {
                    ability.trigger.as_mut().unwrap().scope = crate::ir::TriggerScope::EachPlayer
                }),
                "cards[0]",
            ),
            (
                with(2, &|ability| ability.effects = vec![Effect::UntapSource]),
                "cards[0]",
            ),
            (
                with(1, &|ability| {
                    ability.effects = vec![Effect::GrantKeywordToCreatures {
                        keyword: Keyword::Indestructible,
                        controller: ControllerPredicate::You,
                    }]
                }),
                "abilities[1]",
            ),
            (
                with(1, &|ability| {
                    ability.effects = vec![Effect::GrantKeywordToCreatures {
                        keyword: Keyword::Trample,
                        controller: ControllerPredicate::Any,
                    }]
                }),
                "abilities[1]",
            ),
        ] {
            let error = format!("{:#}", validate_runtime_capabilities(&[card]).unwrap_err());
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    #[test]
    fn garruk_ferocious_etb_draws_only_with_a_big_creature() {
        for (power, expected) in [(4, 1), (3, 0)] {
            let mut simulation = uprising_game(5);
            register_battlefield(&mut simulation, big("Own Creature", power));
            let uprising = hand_card(&mut simulation, garruk());
            add_green(&mut simulation, 3);
            assert!(cast_next_permanent(&mut simulation).unwrap());
            assert_eq!(
                simulation.state.zone_of(uprising).unwrap(),
                Zone::Battlefield
            );
            assert!(simulation.ability_stack.is_empty());
            assert_eq!(simulation.cards_drawn, expected, "power {power}");
            assert_eq!(library_size(&simulation), 5 - expected);
        }
        // Opponents' big creatures do not count.
        let mut simulation = uprising_game(5);
        let rival = register_battlefield(&mut simulation, big("Rival", 6));
        simulation.state.object_mut(rival).unwrap().controller = OPPONENTS[0];
        hand_card(&mut simulation, garruk());
        add_green(&mut simulation, 3);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.cards_drawn, 0);
    }

    #[test]
    fn garruk_ferocious_etb_rechecks_on_resolution() {
        let mut simulation = uprising_game(5);
        let titan = register_battlefield(&mut simulation, big("Titan", 5));
        let uprising = hand_card(&mut simulation, garruk());
        let before = battlefield_objects(&simulation).unwrap();
        simulation
            .state
            .move_card(uprising, Zone::Battlefield)
            .unwrap();
        queue_entry_triggers(&mut simulation, &before).unwrap();
        assert_eq!(simulation.ability_stack.len(), 1);
        simulation.state.move_card(titan, Zone::Exile).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.cards_drawn, 0);

        // The source leaving does not matter while its controller is still ferocious.
        let mut simulation = uprising_game(5);
        register_battlefield(&mut simulation, big("Titan", 5));
        let uprising = hand_card(&mut simulation, garruk());
        let before = battlefield_objects(&simulation).unwrap();
        simulation
            .state
            .move_card(uprising, Zone::Battlefield)
            .unwrap();
        queue_entry_triggers(&mut simulation, &before).unwrap();
        simulation.state.move_card(uprising, Zone::Exile).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.cards_drawn, 1);
    }

    #[test]
    fn garruk_draws_for_each_big_creature_entering_by_any_route() {
        // Ghalta (12 power) is cast and puts Titan (5) and Bear (3) at once: two draws.
        let mut simulation = uprising_game(5);
        register_battlefield(&mut simulation, garruk());
        hand_card(&mut simulation, ghalta());
        hand_card(&mut simulation, big("Titan", 5));
        hand_card(&mut simulation, big("Bear", 3));
        add_green(&mut simulation, 8);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert!(simulation.ability_stack.is_empty());
        assert_eq!(simulation.cards_drawn, 2);

        // Two copies double it.
        let mut simulation = uprising_game(5);
        register_battlefield(&mut simulation, garruk());
        let mut second = garruk();
        second.name = "Garruk's Uprising 2".into();
        register_battlefield(&mut simulation, second);
        hand_card(&mut simulation, big("Titan", 5));
        add_green(&mut simulation, 2);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.cards_drawn, 2);

        // A small creature draws nothing; an empty library ends the game.
        let mut simulation = uprising_game(0);
        register_battlefield(&mut simulation, garruk());
        hand_card(&mut simulation, big("Bear", 3));
        add_green(&mut simulation, 2);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.outcome, GoldfishOutcome::TurnLimit);
        let mut simulation = uprising_game(0);
        register_battlefield(&mut simulation, garruk());
        hand_card(&mut simulation, big("Titan", 5));
        add_green(&mut simulation, 2);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.outcome, GoldfishOutcome::EmptyLibrary);
    }

    #[test]
    fn garruk_ignores_opponent_entries_and_removed_abilities() {
        let mut simulation = uprising_game(5);
        let uprising = register_battlefield(&mut simulation, garruk());
        let rival = register_zone(
            &mut simulation,
            big("Rival", 6),
            OPPONENTS[0],
            Zone::Hand(OPPONENTS[0]),
        );
        let before = battlefield_objects(&simulation).unwrap();
        simulation
            .state
            .move_card(rival, Zone::Battlefield)
            .unwrap();
        simulation.state.object_mut(rival).unwrap().controller = OPPONENTS[0];
        queue_entry_triggers(&mut simulation, &before).unwrap();
        assert!(simulation.ability_stack.is_empty());

        simulation
            .state
            .object_mut(uprising)
            .unwrap()
            .abilities_removed = true;
        let titan = hand_card(&mut simulation, big("Titan", 5));
        let before = battlefield_objects(&simulation).unwrap();
        simulation
            .state
            .move_card(titan, Zone::Battlefield)
            .unwrap();
        queue_entry_triggers(&mut simulation, &before).unwrap();
        assert!(simulation.ability_stack.is_empty());
    }

    /// Goldfish combat never has blockers, so the granted trample cannot change damage; the
    /// grant is still computed for the controller's creatures only.
    #[test]
    fn garruk_grants_trample_to_controlled_creatures_only() {
        let mut simulation = uprising_game(0);
        let uprising = register_battlefield(&mut simulation, garruk());
        let own = register_battlefield(&mut simulation, big("Own", 2));
        let rival = register_battlefield(&mut simulation, big("Rival", 2));
        simulation.state.object_mut(rival).unwrap().controller = OPPONENTS[0];
        let trample = |simulation: &Simulation, card| {
            dynamic_characteristics(simulation, card).unwrap().trample
        };
        assert!(trample(&simulation, own));
        assert!(!trample(&simulation, rival));
        assert!(!trample(&simulation, uprising));
        simulation
            .state
            .object_mut(uprising)
            .unwrap()
            .abilities_removed = true;
        assert!(!trample(&simulation, own));
        simulation
            .state
            .object_mut(uprising)
            .unwrap()
            .abilities_removed = false;
        simulation.state.move_card(uprising, Zone::Exile).unwrap();
        assert!(!trample(&simulation, own));
    }

    fn inventors_fair() -> CardDefinition {
        crate::generated::inventors_fair::definition().clone()
    }

    /// The goldfish player's next turn with only Inventors' Fair, `rocks` untapped {1}
    /// artifacts ("Rock N", {T}: Add {C}), and `forests` Forests on the battlefield, and the
    /// library replaced by `library`.
    fn fair_game(
        rocks: usize,
        forests: usize,
        library: Vec<CardDefinition>,
    ) -> (Simulation, CardInstanceId, Vec<CardInstanceId>) {
        let mut simulation = prepare_game(&deterministic_deck(), 0, 47).unwrap();
        for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        for _ in 0..4 {
            finish_active_turn(&mut simulation).unwrap();
        }
        assert_eq!(simulation.state.turn.active_player, GOLDFISH_PLAYER);
        for card in simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        let fair = register_battlefield(&mut simulation, inventors_fair());
        for index in 0..rocks {
            register_battlefield(&mut simulation, mana_rock(&format!("Rock {index}"), 1));
        }
        for _ in 0..forests {
            register_battlefield(&mut simulation, forest());
        }
        let library = library
            .into_iter()
            .map(|card| {
                register_zone(
                    &mut simulation,
                    card,
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                )
            })
            .collect();
        (simulation, fair, library)
    }

    #[test]
    fn inventors_fair_passes_preflight_and_other_metalcraft_shapes_fail_closed() {
        validate_runtime_capabilities(&[inventors_fair()]).unwrap();
        for (index, mutate) in [
            (|card: &mut CardDefinition| {
                card.abilities[0].trigger.as_mut().unwrap().event = TriggerEvent::Draw
            }) as fn(&mut CardDefinition),
            |card| {
                card.abilities[0].effects = vec![Effect::ChangeLife {
                    player: AffectedPlayer::EachOpponent,
                    amount: 1,
                }]
            },
            |card| {
                card.abilities[0].trigger.as_mut().unwrap().condition =
                    Some(Condition::ControlsArtifactsAtLeast(0))
            },
            |card| {
                card.abilities[2].effects = vec![Effect::SearchLibraryPutInHand {
                    filter: crate::ir::SearchLibraryFilter {
                        card_types: vec![CardType::Creature],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: true,
                }]
            },
            |card| card.abilities[2].cost = Cost::Mana(vec![ManaSymbol::Generic(4)]),
        ]
        .into_iter()
        .enumerate()
        {
            let mut card = inventors_fair();
            mutate(&mut card);
            assert!(
                validate_runtime_capabilities(&[card]).is_err(),
                "shape {index} must fail closed"
            );
        }
    }

    #[test]
    fn inventors_fair_upkeep_gains_life_only_with_metalcraft() {
        for (rocks, gained) in [(2, 0), (3, 1), (5, 1)] {
            let (mut simulation, _, _) = fair_game(rocks, 0, vec![creature("Filler", 2)]);
            let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
            assert!(beginning_phase(&mut simulation).unwrap());
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
                life + gained,
                "{rocks} artifacts"
            );
        }
    }

    #[test]
    fn inventors_fair_tutors_the_best_affordable_artifact_with_metalcraft() {
        // Budget from the other permanents: 3 rocks + 4 Forests = 7. The {9} artifact is
        // unaffordable, the creature is not an artifact; the {5} artifact wins over {3}.
        let (mut simulation, fair, library) = fair_game(
            3,
            4,
            vec![
                mana_rock("Cheap artifact", 3),
                mana_rock("Huge artifact", 9),
                creature("Big creature", 6),
                mana_rock("Mid artifact", 5),
            ],
        );
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(library[3]).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(fair).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        for card in [library[0], library[1], library[2]] {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Library(GOLDFISH_PLAYER)
            );
        }
        // Exactly {4} was paid by tapping other permanents.
        let tapped_sources = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| tapped(&simulation, **card))
            .count();
        assert_eq!(tapped_sources, 4);
        // The Fair is gone: nothing more to activate.
        assert!(!activate_next_ability(&mut simulation).unwrap());
    }

    #[test]
    fn inventors_fair_declines_without_metalcraft_mana_or_a_worthwhile_artifact() {
        let declines = |rocks: usize, forests: usize, library: Vec<CardDefinition>| {
            let (mut simulation, fair, _) = fair_game(rocks, forests, library);
            let before = simulation.clone();
            assert!(!activate_next_ability(&mut simulation).unwrap());
            assert_eq!(simulation.state, before.state);
            assert_eq!(simulation.state.zone_of(fair).unwrap(), Zone::Battlefield);
        };
        // Two artifacts: no metalcraft, even with plenty of mana.
        declines(2, 6, vec![mana_rock("Target", 3)]);
        // Metalcraft but only three other mana sources for {4}.
        declines(3, 0, vec![mana_rock("Target", 2)]);
        // Metalcraft and mana, but no artifact in the library.
        declines(3, 4, vec![creature("Big creature", 3), forest()]);
        // Metalcraft and mana, but the only artifact costs more than the remaining base.
        declines(3, 4, vec![mana_rock("Huge artifact", 8)]);
    }

    fn akroma() -> CardDefinition {
        crate::generated::akromas_memorial::definition().clone()
    }

    fn stash() -> CardDefinition {
        crate::generated::bootleggers_stash::definition().clone()
    }

    /// Akroma's Memorial grants every keyword to the goldfish's creatures only; vigilance
    /// keeps an attacker untapped and haste lets a fresh creature attack.
    #[test]
    fn akroma_grants_keywords_and_vigilant_hasty_attackers_stay_untapped() {
        validate_runtime_capabilities(&[akroma()]).unwrap();
        let mut simulation = prepare_game(&deterministic_deck(), 0, 43).unwrap();
        let memorial = register_battlefield(&mut simulation, akroma());
        let own = register_battlefield(&mut simulation, big("Own", 3));
        simulation.state.object_mut(own).unwrap().summoning_sick = true;
        let rival = register_battlefield(&mut simulation, big("Rival", 3));
        simulation.state.object_mut(rival).unwrap().controller = OPPONENTS[0];
        let granted = dynamic_characteristics(&simulation, own).unwrap();
        assert!(
            granted.flying
                && granted.first_strike
                && granted.vigilance
                && granted.trample
                && granted.haste
        );
        assert_eq!(
            granted.protection_from,
            [crate::ir::Color::Black, crate::ir::Color::Red]
        );
        let rival_characteristics = dynamic_characteristics(&simulation, rival).unwrap();
        assert!(
            !rival_characteristics.vigilance && rival_characteristics.protection_from.is_empty()
        );
        assert!(
            !dynamic_characteristics(&simulation, memorial)
                .unwrap()
                .vigilance
        );
        let life_before: i32 = OPPONENTS
            .iter()
            .map(|player| simulation.state.player(*player).unwrap().life)
            .sum();
        combat_phase(&mut simulation).unwrap();
        let life_after: i32 = OPPONENTS
            .iter()
            .map(|player| simulation.state.player(*player).unwrap().life)
            .sum();
        assert_eq!(life_before - life_after, 3);
        assert!(!simulation.state.object(own).unwrap().tapped);
        // Without the Memorial the fresh creature can't attack.
        let mut without = prepare_game(&deterministic_deck(), 0, 43).unwrap();
        let fresh = register_battlefield(&mut without, big("Own", 3));
        without.state.object_mut(fresh).unwrap().summoning_sick = true;
        let before: i32 = OPPONENTS
            .iter()
            .map(|player| without.state.player(*player).unwrap().life)
            .sum();
        combat_phase(&mut without).unwrap();
        let after: i32 = OPPONENTS
            .iter()
            .map(|player| without.state.player(*player).unwrap().life)
            .sum();
        assert_eq!(before, after);
    }

    #[test]
    fn stash_preflight_accepts_only_the_exact_land_treasure_grant() {
        validate_runtime_capabilities(&[stash()]).unwrap();
        let mut free = stash();
        let Effect::GrantAbilityToControlledLands { ability } = &mut free.abilities[0].effects[0]
        else {
            unreachable!()
        };
        ability.cost = Cost::None;
        assert!(validate_runtime_capabilities(&[free]).is_err());
    }

    /// After the postcombat main phase, every untapped land under a Stash makes a Treasure
    /// (the lands would make unused mana otherwise); nothing happens without the Stash, with
    /// its abilities removed, or for tapped lands.
    #[test]
    fn stash_banks_idle_lands_as_treasures_at_end_of_turn() {
        let (mut simulation, _, _) = fair_game(0, 2, vec![]);
        let fair = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .copied()
            .find(|card| simulation.definitions[card].name == "Inventors' Fair")
            .unwrap();
        simulation.state.move_card(fair, Zone::Exile).unwrap();
        let mut without = simulation.clone();
        bank_idle_lands_as_treasure(&mut without).unwrap();
        assert!(
            without
                .state
                .cards_in(Zone::Battlefield)
                .iter()
                .all(|card| !is_treasure(&without, *card))
        );
        let stash_card = register_battlefield(&mut simulation, stash());
        let mut removed = simulation.clone();
        removed
            .state
            .object_mut(stash_card)
            .unwrap()
            .abilities_removed = true;
        bank_idle_lands_as_treasure(&mut removed).unwrap();
        assert!(
            removed
                .state
                .cards_in(Zone::Battlefield)
                .iter()
                .all(|card| !is_treasure(&removed, *card))
        );
        let forests = controlled_lands(&simulation).unwrap();
        assert_eq!(forests.len(), 2);
        simulation.state.set_tapped(forests[0], true).unwrap();
        bank_idle_lands_as_treasure(&mut simulation).unwrap();
        let treasures = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| is_treasure(&simulation, **card))
            .count();
        assert_eq!(treasures, 1);
        assert!(
            forests
                .iter()
                .all(|land| simulation.state.object(*land).unwrap().tapped)
        );
        // A second pass finds no untapped land.
        bank_idle_lands_as_treasure(&mut simulation).unwrap();
        assert_eq!(
            simulation
                .state
                .cards_in(Zone::Battlefield)
                .iter()
                .filter(|card| is_treasure(&simulation, **card))
                .count(),
            1
        );
    }

    #[test]
    fn decks_with_stash_and_memorial_simulate_deterministically() {
        let run = || {
            let mut simulation = prepare_game(&deterministic_deck(), 0, 91).unwrap();
            register_battlefield(&mut simulation, stash());
            register_battlefield(&mut simulation, akroma());
            play_turns(&mut simulation, 12).unwrap();
            simulation.state.validate_invariants().unwrap();
            (
                format!("{:?}", simulation.outcome),
                simulation.state.cards_in(Zone::Battlefield).len(),
                OPPONENTS
                    .iter()
                    .map(|player| simulation.state.player(*player).unwrap().life)
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(run(), run());
    }

    fn coveted_jewel() -> CardDefinition {
        crate::generated::coveted_jewel::definition().clone()
    }

    fn mightstone() -> CardDefinition {
        crate::generated::the_mightstone_and_weakstone::definition().clone()
    }

    #[test]
    fn etb_draw_slice_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&[coveted_jewel(), mightstone()]).unwrap();
        // The attack trigger outside the exact shape: rejected (by IR validation first).
        let mut jewel = coveted_jewel();
        jewel.abilities[2].effects.pop();
        assert!(validate_runtime_capabilities(&[jewel]).is_err());
        // A modal ETB whose modes are swapped is not the supported draw-or-boost shape.
        let mut stone = mightstone();
        if let Effect::Modal { modes } = &mut stone.abilities[0].effects[0] {
            modes.swap(0, 1);
        }
        assert!(validate_runtime_capabilities(&[stone]).is_err());
        // An attack-trigger ability that only draws is rejected by the runtime path itself.
        let mut ability = coveted_jewel().abilities[2].clone();
        ability.effects.truncate(1);
        let error = validate_runtime_ability(&ability, "jewel").unwrap_err();
        assert!(error.to_string().contains("opponent-attack"), "{error}");
        // Restricted mana that is not colorless is rejected.
        let error = validate_runtime_effect(
            &Effect::AddRestrictedMana {
                mana: ManaSymbol::Green,
                amount: 2,
                restriction: crate::ir::ManaRestriction::NoNonartifactSpells,
            },
            "stone",
        )
        .unwrap_err();
        assert!(error.to_string().contains("Powerstone"), "{error}");
    }

    #[test]
    fn coveted_jewel_draws_three_and_mightstone_always_chooses_draw_two() {
        let mut simulation = uprising_game(8);
        let jewel = hand_card(&mut simulation, coveted_jewel());
        add_green(&mut simulation, 6);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(jewel).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.cards_drawn, 3);
        assert!(simulation.ability_stack.is_empty());

        // Even with a creature the boost mode could target, the goldfish draws.
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let stone = hand_card(&mut simulation, mightstone());
        add_green(&mut simulation, 5);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(stone).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.cards_drawn, 2);
        assert_eq!(
            simulation.state.cards_in(Zone::Battlefield).len(),
            2,
            "the own creature was not shrunk to death"
        );
        assert_eq!(
            goldfish_mode_effects(&mightstone().abilities[0]).unwrap(),
            [Effect::DrawCards { amount: 2 }]
        );
    }

    #[test]
    fn powerstone_mana_casts_artifact_spells_but_never_nonartifact_spells() {
        // Only the Mightstone for mana and a two-mana creature in hand: nothing is tapped.
        let mut simulation = activation_game(20);
        let stone = register_battlefield(&mut simulation, mightstone());
        let bear = hand_card(&mut simulation, creature("Bear", 2));
        assert!(!activate_available_mana(&mut simulation).unwrap());
        assert!(!tapped(&simulation, stone));
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(bear).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        // Restricted mana already in the pool still can't cast the creature.
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .restricted_colorless = 2;
        assert!(!cast_next_permanent(&mut simulation).unwrap());

        // A two-mana artifact: the Mightstone is tapped and its mana casts it.
        let mut simulation = activation_game(20);
        let stone = register_battlefield(&mut simulation, mightstone());
        let relic = hand_card(&mut simulation, mana_rock("Relic", 2));
        assert!(activate_available_mana(&mut simulation).unwrap());
        assert!(tapped(&simulation, stone));
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .restricted_colorless,
            2
        );
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(relic).unwrap(), Zone::Battlefield);
        let player = simulation.state.player(GOLDFISH_PLAYER).unwrap();
        assert_eq!(player.restricted_colorless, 0);
        assert!(player.mana_pool.is_empty());

        // Restricted mana pays {C} and generic parts of an artifact, unrestricted the rest.
        let mut simulation = activation_game(20);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .restricted_colorless = 2;
        add_green(&mut simulation, 1);
        pay_cost(
            &mut simulation.state,
            &[
                ManaSymbol::Colorless,
                ManaSymbol::Green,
                ManaSymbol::Generic(1),
            ],
            0,
            true,
        )
        .unwrap();
        let player = simulation.state.player(GOLDFISH_PLAYER).unwrap();
        assert_eq!(player.restricted_colorless, 0);
        assert!(player.mana_pool.is_empty());
        // Without permission it is never spent.
        let mut simulation = activation_game(20);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .restricted_colorless = 2;
        assert!(pay_cost(&mut simulation.state, &[ManaSymbol::Generic(1)], 0, false).is_err());
        // It empties with the pool at the next step.
        transition_to(&mut simulation, Phase::Combat, Step::BeginCombat).unwrap();
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .restricted_colorless,
            0
        );
    }

    #[test]
    fn decks_with_the_etb_draw_slice_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..4 {
            let mut jewel = coveted_jewel();
            jewel.name = format!("Jewel {index}");
            deck.push(jewel);
            let mut stone = mightstone();
            stone.name = format!("Stone {index}");
            deck.push(stone);
        }
        validate_runtime_capabilities(&deck).unwrap();
        let mut drawn = 0;
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
            drawn += first.cards_drawn;
        }
        assert!(drawn > 0);
    }

    fn removal_instants() -> [CardDefinition; 3] {
        [
            crate::generated::beast_within::definition().clone(),
            crate::generated::abrade::definition().clone(),
            crate::generated::chaos_warp::definition().clone(),
        ]
    }

    #[test]
    fn removal_instants_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&removal_instants()).unwrap();
        let [beast, abrade, warp] = removal_instants();
        let mut sorcery = beast.clone();
        sorcery.card_types = vec![CardType::Sorcery];
        assert!(validate_runtime_capabilities(&[sorcery]).is_err());
        let mut reversed = warp.clone();
        reversed.abilities[0].effects.swap(0, 1);
        assert!(validate_runtime_capabilities(&[reversed]).is_err());
        let mut damage_only = abrade.clone();
        if let Effect::Modal { modes } = &mut damage_only.abilities[0].effects[0] {
            modes.pop();
        }
        assert!(validate_runtime_capabilities(&[damage_only]).is_err());
        // A plain targetless instant is still unsupported.
        let mut plain = warp;
        plain.abilities[0].targets.clear();
        plain.abilities[0].effects = vec![Effect::DrawCards { amount: 1 }];
        assert!(validate_runtime_capabilities(&[plain]).is_err());
    }

    #[test]
    fn removal_instants_are_held_never_cast_at_own_permanents() {
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let held: Vec<_> = removal_instants()
            .into_iter()
            .map(|card| {
                assert!(!is_castable_card(&card), "{}", card.name);
                hand_card(&mut simulation, card)
            })
            .collect();
        add_green(&mut simulation, 10);
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        assert_eq!(simulation.state.cards_in(Zone::Battlefield).len(), 1);
    }

    #[test]
    fn decks_with_removal_instants_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in removal_instants() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    fn x_sorceries() -> [CardDefinition; 2] {
        [
            crate::generated::finale_of_devastation::definition().clone(),
            crate::generated::subterranean_tremors::definition().clone(),
        ]
    }

    #[test]
    fn x_sorceries_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&x_sorceries()).unwrap();
        let [finale, tremors] = x_sorceries();
        assert_eq!(mana_value(&finale.mana_cost).unwrap(), 2);
        assert_eq!(mana_value(&tremors.mana_cost).unwrap(), 1);
        let mut instant = finale.clone();
        instant.card_types = vec![CardType::Instant];
        assert!(validate_runtime_capabilities(&[instant]).is_err());
        let mut reversed = tremors.clone();
        reversed.abilities[0].effects.swap(0, 1);
        assert!(validate_runtime_capabilities(&[reversed]).is_err());
        let mut no_x = finale;
        no_x.mana_cost.retain(|symbol| *symbol != ManaSymbol::X);
        assert!(validate_runtime_capabilities(&[no_x]).is_err());
    }

    #[test]
    fn x_sorceries_are_never_ordinary_castables_and_tremors_is_held() {
        let [finale, tremors] = x_sorceries();
        assert!(is_finale_of_devastation(&finale));
        assert!(!is_finale_of_devastation(&tremors));
        assert!(is_held_x_sorcery(&tremors));
        assert!(!is_held_x_sorcery(&finale));
        assert!(is_policy_cast_spell(&finale));
        assert!(!is_policy_cast_spell(&tremors));
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let held: Vec<_> = x_sorceries()
            .into_iter()
            .map(|card| {
                assert!(!is_castable_card(&card), "{}", card.name);
                hand_card(&mut simulation, card)
            })
            .collect();
        add_green(&mut simulation, 12);
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        assert_eq!(simulation.state.cards_in(Zone::Battlefield).len(), 1);
        // The main-phase loop never casts Subterranean Tremors, even with mana to spare.
        let mut simulation = uprising_game(8);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let tremors = hand_card(&mut simulation, tremors);
        untapped_forests(&mut simulation, 12);
        main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
        assert_eq!(
            simulation.state.zone_of(tremors).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    /// A creature card of mana value `cost` and power `power`, with haste if `haste`.
    fn finale_creature(name: &str, cost: u8, power: i32, haste: bool) -> CardDefinition {
        let mut card = creature(name, cost);
        card.power = power;
        card.toughness = power;
        if haste {
            card.abilities = vec![ability(
                AbilityKind::Static,
                Cost::None,
                vec![Effect::StaticSourceKeyword {
                    keyword: Keyword::Haste,
                }],
            )];
        }
        card
    }

    #[test]
    fn x_cost_replaces_x_before_generic_reductions() {
        let mut simulation = uprising_game(1);
        let finale = hand_card(&mut simulation, x_sorceries()[0].clone());
        let cost = |simulation: &Simulation, x| {
            simulation
                .state
                .casting_cost_with_x(
                    finale,
                    GOLDFISH_PLAYER,
                    &simulation.definitions,
                    &crate::game::CostReductionChoice::Maximum,
                    x,
                )
                .unwrap()
                .symbols
        };
        assert_eq!(
            cost(&simulation, None),
            vec![ManaSymbol::X, ManaSymbol::Green, ManaSymbol::Green]
        );
        assert_eq!(
            cost(&simulation, Some(4)),
            vec![ManaSymbol::Generic(4), ManaSymbol::Green, ManaSymbol::Green]
        );
        // The Immortal Sun's "spells cost {1} less" reduces the X part.
        register_battlefield(
            &mut simulation,
            crate::generated::the_immortal_sun::definition().clone(),
        );
        assert_eq!(
            cost(&simulation, Some(4)),
            vec![ManaSymbol::Generic(3), ManaSymbol::Green, ManaSymbol::Green]
        );
    }

    #[test]
    fn finale_tutors_the_best_creature_paying_x_equal_to_its_mana_value() {
        for precombat in [true, false] {
            let mut simulation = uprising_game(3);
            let phase = if precombat {
                Phase::PrecombatMain
            } else {
                Phase::PostcombatMain
            };
            transition_to(&mut simulation, phase, Step::Main).unwrap();
            let [hasty, big, huge] = library_top_first(
                &mut simulation,
                vec![
                    finale_creature("Hasty", 3, 3, true),
                    finale_creature("Big", 4, 7, false),
                    finale_creature("Huge", 6, 9, false),
                ],
            )
            .try_into()
            .unwrap();
            // A held creature (Etali) is never fetched.
            let etali = register_zone(
                &mut simulation,
                crate::generated::etali_primal_conqueror::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            let spell = hand_card(&mut simulation, x_sorceries()[0].clone());
            untapped_forests(&mut simulation, 7);
            // X >= 10 is out of reach: no pump cast.
            assert!(!cast_finale(&mut simulation, FinaleMode::Pump).unwrap());
            assert!(cast_finale(&mut simulation, FinaleMode::Tutor).unwrap());
            assert_eq!(
                simulation.state.zone_of(spell).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            // Precombat the hasty creature attacks this turn; otherwise the biggest power.
            let (fetched, x) = if precombat { (hasty, 3) } else { (big, 4) };
            assert_eq!(
                simulation.state.zone_of(fetched).unwrap(),
                Zone::Battlefield
            );
            for card in [hasty, big, huge, etali] {
                if card != fetched {
                    assert_eq!(
                        simulation.state.zone_of(card).unwrap(),
                        Zone::Library(GOLDFISH_PLAYER)
                    );
                }
            }
            // X is exactly the fetched mana value: X + 2 forests tapped, the rest untapped.
            let untapped = simulation
                .state
                .cards_in(Zone::Battlefield)
                .iter()
                .filter(|card| {
                    simulation.definitions[*card].card_types == [CardType::Land]
                        && !tapped(&simulation, **card)
                })
                .count();
            assert_eq!(untapped, 7 - (x + 2));
            // No pump below X = 10.
            let characteristics = dynamic_characteristics(&simulation, fetched).unwrap();
            assert_eq!(
                characteristics.power,
                simulation.definitions[&fetched].power
            );
            assert_eq!(
                simulation
                    .state
                    .object(fetched)
                    .unwrap()
                    .boost_until_end_of_turn,
                None
            );
            simulation.state.validate_invariants().unwrap();
        }
    }

    #[test]
    fn finale_takes_a_graveyard_creature_without_shuffling_and_fails_to_find_otherwise() {
        let mut simulation = uprising_game(6);
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        let buried = register_zone(
            &mut simulation,
            finale_creature("Buried", 2, 5, false),
            GOLDFISH_PLAYER,
            Zone::Graveyard(GOLDFISH_PLAYER),
        );
        let spell = hand_card(&mut simulation, x_sorceries()[0].clone());
        untapped_forests(&mut simulation, 4);
        let library = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .to_vec();
        assert!(cast_finale(&mut simulation, FinaleMode::Tutor).unwrap());
        assert_eq!(simulation.state.zone_of(buried).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(spell).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        // The library was not searched, so it was not shuffled.
        assert_eq!(
            simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)),
            library.as_slice()
        );
        // Nothing to fetch: the tutor is not cast.
        let mut simulation = uprising_game(6);
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        let spell = hand_card(&mut simulation, x_sorceries()[0].clone());
        untapped_forests(&mut simulation, 4);
        let before = simulation.state.clone();
        assert!(!cast_finale(&mut simulation, FinaleMode::Tutor).unwrap());
        assert_eq!(simulation.state, before);
        assert_eq!(
            simulation.state.zone_of(spell).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn finale_pump_casts_x_ten_only_when_projected_lethal() {
        for opponent_life in [10, 40] {
            let mut simulation = uprising_game(3);
            transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
            for opponent in OPPONENTS {
                simulation.state.player_mut(opponent).unwrap().life = opponent_life;
            }
            let big =
                library_top_first(&mut simulation, vec![finale_creature("Big", 4, 7, false)])[0];
            // A summoning-sick creature: haste from the pump lets it attack.
            let sick = register_battlefield(&mut simulation, creature("Sick", 2));
            let spell = hand_card(&mut simulation, x_sorceries()[0].clone());
            untapped_forests(&mut simulation, 12);
            let before = simulation.state.clone();
            let cast = cast_finale(&mut simulation, FinaleMode::Pump).unwrap();
            if opponent_life == 40 {
                // (7 + 10) + (3 + 10) = 30 < 120: the alpha strike is not lethal.
                assert!(!cast);
                assert_eq!(simulation.state, before);
                continue;
            }
            assert!(cast);
            assert_eq!(
                simulation.state.zone_of(spell).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            assert_eq!(simulation.state.zone_of(big).unwrap(), Zone::Battlefield);
            for (card, power) in [(big, 17), (sick, 13)] {
                let characteristics = dynamic_characteristics(&simulation, card).unwrap();
                assert_eq!(characteristics.power, power);
                assert_eq!(characteristics.toughness, power);
                assert!(characteristics.haste);
                assert!(could_still_attack(&simulation, card).unwrap());
            }
            // The pump ends in cleanup.
            simulation.state.finish_turn().unwrap();
            let characteristics = dynamic_characteristics(&simulation, sick).unwrap();
            assert_eq!(characteristics.power, 3);
            assert!(!characteristics.haste);
        }
    }

    #[test]
    fn finale_fetch_triggers_on_its_power_as_it_entered() {
        // Vaultborn Tyrant triggers for another creature with power 4 or greater: a fetched
        // 1-power creature pumped to 11 by the same Finale does not trigger it.
        let mut simulation = uprising_game(6);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        for opponent in OPPONENTS {
            simulation.state.player_mut(opponent).unwrap().life = 1;
        }
        register_battlefield(&mut simulation, vaultborn());
        let small =
            library_top_first(&mut simulation, vec![finale_creature("Small", 1, 1, false)])[0];
        hand_card(&mut simulation, x_sorceries()[0].clone());
        untapped_forests(&mut simulation, 12);
        let hand_before = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        assert!(cast_finale(&mut simulation, FinaleMode::Pump).unwrap());
        assert_eq!(simulation.state.zone_of(small).unwrap(), Zone::Battlefield);
        assert_eq!(
            dynamic_characteristics(&simulation, small).unwrap().power,
            11
        );
        // Finale left the hand; no card was drawn.
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            hand_before - 1
        );
    }

    #[test]
    fn decks_with_x_sorceries_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in x_sorceries() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }
    fn phase_channel_aura_cards() -> [CardDefinition; 3] {
        [
            crate::generated::aggravated_assault::definition().clone(),
            crate::generated::boseiju_who_endures::definition().clone(),
            crate::generated::wild_growth::definition().clone(),
        ]
    }

    #[test]
    fn phase_channel_aura_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&phase_channel_aura_cards()).unwrap();
        let [assault, boseiju, growth] = phase_channel_aura_cards();
        let mut creature_assault = assault.clone();
        creature_assault.card_types.push(CardType::Creature);
        creature_assault.power = 1;
        creature_assault.toughness = 1;
        assert!(validate_runtime_capabilities(&[creature_assault]).is_err());
        let mut legendary_assault = assault;
        legendary_assault.supertypes.push(Supertype::Legendary);
        assert!(validate_runtime_capabilities(&[legendary_assault]).is_err());
        let mut channel_only = boseiju.clone();
        channel_only.abilities.remove(0);
        assert!(validate_runtime_capabilities(&[channel_only]).is_err());
        let mut artifact_channel = boseiju;
        artifact_channel.card_types = vec![CardType::Artifact];
        assert!(validate_runtime_capabilities(&[artifact_channel]).is_err());
        let mut no_trigger = growth.clone();
        no_trigger.abilities.pop();
        assert!(validate_runtime_capabilities(&[no_trigger]).is_err());
        let mut no_enchant = growth;
        no_enchant.abilities.remove(1);
        assert!(validate_runtime_capabilities(&[no_enchant]).is_err());
    }

    #[test]
    fn wild_growth_waits_for_a_land_and_aggravated_assault_is_cast() {
        let mut simulation = uprising_game(8);
        let [assault, _, growth] = phase_channel_aura_cards();
        assert!(is_castable_card(&assault));
        assert!(is_castable_card(&growth));
        let assault = hand_card(&mut simulation, assault);
        let growth = hand_card(&mut simulation, growth);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, 6)
            .unwrap();
        // 12 mana: enough for both cards, less than the 20-mana test commander.
        add_green(&mut simulation, 6);
        while cast_next_permanent(&mut simulation).unwrap() {}
        assert_eq!(
            simulation.state.zone_of(assault).unwrap(),
            Zone::Battlefield
        );
        // No land of its own to enchant: Wild Growth stays in hand.
        assert_eq!(
            simulation.state.zone_of(growth).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    fn untap_land_for_test(simulation: &mut Simulation, land: CardInstanceId) {
        simulation.state.set_tapped(land, false).unwrap();
        simulation.state.object_mut(land).unwrap().summoning_sick = false;
    }

    /// Tap `source` for its first mana ability through the goldfish's own paths and return the
    /// total mana in the pool afterwards.
    fn tap_for_pool(simulation: &mut Simulation, source: CardInstanceId) -> u32 {
        let ability = simulation.definitions[&source].abilities[0].clone();
        assert!(pay_mana_activation_cost(simulation, source, &ability.cost).unwrap());
        execute_mana_ability(simulation, source, &ability, None).unwrap();
        pool_total(&simulation.state, GOLDFISH_PLAYER).unwrap()
    }

    #[test]
    fn wild_growth_is_cast_on_an_untapped_land_and_adds_green_when_it_taps() {
        let mut simulation = uprising_game(8);
        let first = register_battlefield(&mut simulation, forest());
        let mut other = forest();
        other.name = "Other Forest".into();
        let second = register_battlefield(&mut simulation, other);
        for land in [first, second] {
            untap_land_for_test(&mut simulation, land);
        }
        simulation.state.tap(first).unwrap();
        let growth = hand_card(&mut simulation, phase_channel_aura_cards()[2].clone());
        add_green(&mut simulation, 1);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(growth).unwrap(), Zone::Battlefield);
        // Attached to the still-untapped land, not the tapped one.
        let object = simulation.state.card(second).unwrap().object_id;
        assert_eq!(
            simulation.state.object(growth).unwrap().attached_to,
            Some(object)
        );
        // The cast spent the pool; tapping the enchanted land now adds {G}{G}.
        assert_eq!(pool_total(&simulation.state, GOLDFISH_PLAYER).unwrap(), 0);
        assert_eq!(tap_for_pool(&mut simulation, second), 2);
        // A plan sees the extra mana: the single enchanted Forest pays {G}{G}.
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .mana_pool
            .clear();
        untap_land_for_test(&mut simulation, second);
        let plan = plan_mana_sources(&simulation, &[ManaSymbol::Green; 2], 0)
            .unwrap()
            .unwrap();
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].0, second);
        // The land leaves: the Aura goes to the graveyard (CR 704.5m).
        let owner = simulation.state.card(second).unwrap().owner;
        simulation
            .state
            .move_card(second, Zone::Graveyard(owner))
            .unwrap();
        put_illegal_auras_into_graveyards(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(growth).unwrap(),
            Zone::Graveyard(owner)
        );
    }

    #[test]
    fn mole_module_puts_a_milled_aura_only_attached_to_a_land() {
        for with_land in [false, true] {
            let mut simulation = uprising_game(0);
            let land = with_land.then(|| {
                let land = register_battlefield(&mut simulation, forest());
                untap_land_for_test(&mut simulation, land);
                land
            });
            let growth = register_zone(
                &mut simulation,
                phase_channel_aura_cards()[2].clone(),
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
            resolve_mole_module_trigger(&mut simulation).unwrap();
            match land {
                Some(land) => {
                    assert_eq!(simulation.state.zone_of(growth).unwrap(), Zone::Battlefield);
                    let object = simulation.state.card(land).unwrap().object_id;
                    assert_eq!(
                        simulation.state.object(growth).unwrap().attached_to,
                        Some(object)
                    );
                }
                None => assert_eq!(
                    simulation.state.zone_of(growth).unwrap(),
                    Zone::Graveyard(GOLDFISH_PLAYER)
                ),
            }
        }
    }

    #[test]
    fn utopia_sprawl_needs_a_forest_and_adds_its_chosen_color() {
        let utopia = crate::generated::utopia_sprawl::definition().clone();
        let mut simulation = uprising_game(8);
        let mut mountain = mountain();
        mountain.name = "Plains-like Mountain".into();
        let mountain = register_battlefield(&mut simulation, mountain);
        untap_land_for_test(&mut simulation, mountain);
        let utopia_card = hand_card(&mut simulation, utopia.clone());
        add_green(&mut simulation, 1);
        // Only a Mountain: no legal "enchant Forest" target.
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(utopia_card).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        // A red-heavy hand makes red the chosen color.
        let forest_card = register_battlefield(&mut simulation, forest());
        untap_land_for_test(&mut simulation, forest_card);
        let mut red_spell = mana_rock("Red spell", 3);
        red_spell.mana_cost = vec![ManaSymbol::Red, ManaSymbol::Red];
        hand_card(&mut simulation, red_spell);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        let object = simulation.state.card(forest_card).unwrap().object_id;
        assert_eq!(
            simulation.state.object(utopia_card).unwrap().attached_to,
            Some(object)
        );
        assert_eq!(
            simulation.state.object(utopia_card).unwrap().chosen_color,
            Some(crate::ir::Color::Red)
        );
        assert_eq!(tap_for_pool(&mut simulation, forest_card), 2);
        let pool = &simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool;
        assert_eq!(pool.get(&Mana::Green), Some(&1));
        assert_eq!(pool.get(&Mana::Red), Some(&1));
        // A Mountain made a Forest by Yavimaya would be legal, but a non-Forest land is not.
        assert!(aura_land_target(&simulation, true).unwrap().is_some());
        simulation
            .state
            .move_card(forest_card, Zone::Graveyard(GOLDFISH_PLAYER))
            .unwrap();
        assert!(aura_land_target(&simulation, true).unwrap().is_none());
        put_illegal_auras_into_graveyards(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(utopia_card).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn boseiju_is_played_as_a_land_and_never_channeled() {
        let mut simulation = uprising_game(8);
        let [_, boseiju, _] = phase_channel_aura_cards();
        assert!(!is_castable_card(&boseiju));
        let land = hand_card(&mut simulation, boseiju);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        add_green(&mut simulation, 5);
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        assert!(!simulation.state.object(land).unwrap().tapped);
    }

    #[test]
    fn decks_with_phase_channel_aura_cards_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in phase_channel_aura_cards() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    fn land_trigger_overload_cards() -> [CardDefinition; 3] {
        [
            crate::generated::yavimaya_cradle_of_growth::definition().clone(),
            crate::generated::burgeoning::definition().clone(),
            crate::generated::vandalblast::definition().clone(),
        ]
    }

    #[test]
    fn land_trigger_overload_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&land_trigger_overload_cards()).unwrap();
        let [yavimaya, burgeoning, vandalblast] = land_trigger_overload_cards();
        let mut forest_yavimaya = yavimaya.clone();
        forest_yavimaya.subtypes.push(Subtype::Forest);
        assert!(validate_runtime_capabilities(&[forest_yavimaya]).is_err());
        let mut mountain_yavimaya = yavimaya;
        mountain_yavimaya.abilities[0].effects[0] = Effect::AllLandsHaveBasicLandType {
            subtype: Subtype::Mountain,
        };
        assert!(validate_runtime_capabilities(&[mountain_yavimaya]).is_err());
        let mut artifact_burgeoning = burgeoning.clone();
        artifact_burgeoning.card_types = vec![CardType::Artifact];
        assert!(validate_runtime_capabilities(&[artifact_burgeoning]).is_err());
        let mut tapped_burgeoning = burgeoning;
        if let Effect::PutFromHandOntoBattlefield { tapped, .. } =
            &mut tapped_burgeoning.abilities[0].effects[0]
        {
            *tapped = true;
        }
        assert!(validate_runtime_capabilities(&[tapped_burgeoning]).is_err());
        let mut instant_blast = vandalblast.clone();
        instant_blast.card_types = vec![CardType::Instant];
        assert!(validate_runtime_capabilities(&[instant_blast]).is_err());
        let mut overload_only = vandalblast;
        overload_only.abilities.remove(0);
        assert!(validate_runtime_capabilities(&[overload_only]).is_err());
    }

    #[test]
    fn burgeoning_and_vandalblast_are_held_never_cast() {
        let mut simulation = uprising_game(8);
        let [_, burgeoning, vandalblast] = land_trigger_overload_cards();
        let held: Vec<_> = [burgeoning, vandalblast]
            .into_iter()
            .map(|card| {
                assert!(!is_castable_card(&card), "{}", card.name);
                hand_card(&mut simulation, card)
            })
            .collect();
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, 6)
            .unwrap();
        add_green(&mut simulation, 6);
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        assert!(simulation.state.cards_in(Zone::Battlefield).is_empty());
    }

    #[test]
    fn hybrid_green_white_cost_plans_and_pays_with_either_color() {
        let hybrid = ManaSymbol::HybridGreenWhite;
        let cost = [ManaSymbol::Generic(3), hybrid, hybrid];
        assert_eq!(
            hybrid_readings(&[hybrid, ManaSymbol::Red]),
            vec![
                vec![ManaSymbol::Green, ManaSymbol::Red],
                vec![ManaSymbol::White, ManaSymbol::Red]
            ]
        );
        let island = || basic_land("Island", Subtype::Named("Island".into()), ManaSymbol::Blue);
        // One Plains and four Islands: only one green-or-white source, unplannable.
        let mut short = uprising_game(8);
        register_zone(
            &mut short,
            basic_land("Plains", Subtype::Named("Plains".into()), ManaSymbol::White),
            GOLDFISH_PLAYER,
            Zone::Battlefield,
        );
        for _ in 0..4 {
            register_zone(&mut short, island(), GOLDFISH_PLAYER, Zone::Battlefield);
        }
        assert!(plan_mana_sources(&short, &cost, 0).unwrap().is_none());
        // One Forest, one Plains, three Islands: one hybrid each way.
        let mut split = uprising_game(8);
        for land in [
            basic_land("Plains", Subtype::Named("Plains".into()), ManaSymbol::White),
            basic_land("Forest", Subtype::Forest, ManaSymbol::Green),
            island(),
            island(),
            island(),
        ] {
            register_zone(&mut split, land, GOLDFISH_PLAYER, Zone::Battlefield);
        }
        let plan = plan_mana_sources(&split, &cost, 0)
            .unwrap()
            .expect("G/W split pays both hybrids");
        assert_eq!(plan.len(), 5);
        // Pool payment: the hybrids take the green and the white, generic the blue.
        let player = split.state.player_mut(GOLDFISH_PLAYER).unwrap();
        player.add_mana(Mana::Green, 1).unwrap();
        player.add_mana(Mana::White, 1).unwrap();
        player.add_mana(Mana::Blue, 3).unwrap();
        assert!(can_pay(&split.state, &cost, 0, false).unwrap());
        assert!(!can_pay(&split.state, &cost, 1, false).unwrap());
        pay_cost(&mut split.state, &cost, 0, false).unwrap();
        assert!(
            split
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .values()
                .all(|amount| *amount == 0)
        );
        let mut blue = BTreeMap::new();
        blue.insert(Mana::Blue, 4);
        blue.insert(Mana::White, 1);
        assert!(!mana_pool_can_pay(&blue, &cost, 0).unwrap());
    }

    #[test]
    fn yavimaya_makes_every_land_tap_for_green() {
        let mut simulation = uprising_game(8);
        let [yavimaya, _, _] = land_trigger_overload_cards();
        let mountain = register_zone(
            &mut simulation,
            basic_land("Mountain", Subtype::Mountain, ManaSymbol::Red),
            GOLDFISH_PLAYER,
            Zone::Battlefield,
        );
        let forest = register_zone(
            &mut simulation,
            basic_land("Forest", Subtype::Forest, ManaSymbol::Green),
            GOLDFISH_PLAYER,
            Zone::Battlefield,
        );
        let green = [ManaSymbol::Green, ManaSymbol::Green];
        // Without Yavimaya only the Forest makes {G}.
        assert!(plan_mana_sources(&simulation, &green, 0).unwrap().is_none());
        assert_eq!(
            battlefield_mana_abilities(&simulation, mountain)
                .unwrap()
                .len(),
            1
        );
        let land = hand_card(&mut simulation, yavimaya);
        assert!(!is_castable_card(&simulation.definitions[&land]));
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        // Every land is a Forest: the Mountain also taps for {G}, the Forest gets no second
        // ability, and Yavimaya itself taps for {G}.
        assert!(
            dynamic_characteristics(&simulation, mountain)
                .unwrap()
                .subtypes
                .contains(&Subtype::Forest)
        );
        assert_eq!(
            battlefield_mana_abilities(&simulation, mountain)
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            battlefield_mana_abilities(&simulation, forest)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            battlefield_mana_abilities(&simulation, land).unwrap()[1..],
            [crate::ir::forest_mana_ability()]
        );
        let plan = plan_mana_sources(
            &simulation,
            &[ManaSymbol::Green, ManaSymbol::Green, ManaSymbol::Green],
            0,
        )
        .unwrap()
        .expect("three lands make {G}{G}{G}");
        assert_eq!(plan.len(), 3);
        // Yavimaya without its abilities grants nothing.
        simulation.state.object_mut(land).unwrap().abilities_removed = true;
        assert_eq!(
            battlefield_mana_abilities(&simulation, mountain)
                .unwrap()
                .len(),
            1
        );
        assert!(plan_mana_sources(&simulation, &green, 0).unwrap().is_none());
    }

    #[test]
    fn decks_with_land_trigger_overload_cards_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in land_trigger_overload_cards() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    fn utility_spells() -> [CardDefinition; 3] {
        [
            crate::generated::heroic_intervention::definition().clone(),
            crate::generated::krosan_grip::definition().clone(),
            crate::generated::commune_with_dinosaurs::definition().clone(),
        ]
    }

    #[test]
    fn utility_spells_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&utility_spells()).unwrap();
        let [heroic, grip, commune] = utility_spells();
        let mut one_grant = heroic.clone();
        one_grant.abilities[0].effects.pop();
        assert!(validate_runtime_capabilities(&[one_grant]).is_err());
        let mut sorcery = heroic;
        sorcery.card_types = vec![CardType::Sorcery];
        assert!(validate_runtime_capabilities(&[sorcery]).is_err());
        let mut no_split_second = grip.clone();
        no_split_second.abilities.remove(0);
        // Without split second it is a plain held removal instant (a different valid card).
        validate_runtime_capabilities(&[no_split_second]).unwrap();
        let mut split_second_only = grip;
        split_second_only.abilities.remove(1);
        assert!(validate_runtime_capabilities(&[split_second_only]).is_err());
        let mut instant = commune.clone();
        instant.card_types = vec![CardType::Instant];
        assert!(validate_runtime_capabilities(&[instant]).is_err());
        let mut wrong_count = commune;
        if let Effect::LookAtTopCardsPickToHandRestToBottom { count, .. } =
            &mut wrong_count.abilities[0].effects[0]
        {
            *count = 4;
        }
        assert!(validate_runtime_capabilities(&[wrong_count]).is_err());
    }

    #[test]
    fn utility_spells_are_held_never_cast() {
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let held: Vec<_> = utility_spells()
            .into_iter()
            .map(|card| {
                assert!(!is_castable_card(&card), "{}", card.name);
                hand_card(&mut simulation, card)
            })
            .collect();
        add_green(&mut simulation, 10);
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        assert_eq!(simulation.state.cards_in(Zone::Battlefield).len(), 1);
    }

    #[test]
    fn decks_with_utility_spells_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in utility_spells() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    #[test]
    fn vehicle_historic_preflight_accepts_only_exact_shapes() {
        let mole = crate::generated::mole_module::definition().clone();
        let dinosaurs = crate::generated::displaced_dinosaurs::definition().clone();
        validate_runtime_capabilities(&[mole.clone(), dinosaurs.clone()]).unwrap();
        let mut crew_on_creature = creature("Crewed creature", 3);
        crew_on_creature.abilities.push(mole.abilities[2].clone());
        assert!(validate_runtime_capabilities(&[crew_on_creature]).is_err());
        let mut animation_on_rock = mana_rock("Animating rock", 2);
        animation_on_rock.abilities = dinosaurs.abilities.clone();
        assert!(validate_runtime_capabilities(&[animation_on_rock]).is_err());
    }

    #[test]
    fn cube_rings_preflight_accepts_only_exact_shapes_and_both_are_cast() {
        let cube = crate::generated::cosmic_cube::definition().clone();
        let rings = crate::generated::rings_of_brighthearth::definition().clone();
        validate_runtime_capabilities(&[cube.clone(), rings.clone()]).unwrap();
        assert!(is_castable_card(&cube));
        assert!(is_castable_card(&rings));
        let mut ward_rock = mana_rock("Warded rock", 2);
        ward_rock.abilities.push(cube.abilities[0].clone());
        assert!(validate_runtime_capabilities(&[ward_rock]).is_err());
        let mut copying_creature = creature("Copying creature", 3);
        copying_creature.abilities = rings.abilities.clone();
        assert!(validate_runtime_capabilities(&[copying_creature]).is_err());
    }

    fn lands_family_cards() -> [CardDefinition; 3] {
        [
            crate::generated::command_beacon::definition().clone(),
            crate::generated::horizon_of_progress::definition().clone(),
            crate::generated::forsaken_monument::definition().clone(),
        ]
    }

    #[test]
    fn lands_family_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&lands_family_cards()).unwrap();
        let [beacon, horizon, monument] = lands_family_cards();
        // Command Beacon's activation on another card, and an extra ability, are rejected.
        let mut rock = mana_rock("Commander rock", 2);
        rock.abilities.push(beacon.abilities[1].clone());
        assert!(validate_runtime_capabilities(&[rock]).is_err());
        let mut tapped_beacon = beacon.clone();
        tapped_beacon.abilities[1].cost = Cost::SacrificeSource;
        assert!(validate_runtime_capabilities(&[tapped_beacon]).is_err());
        let mut creature_beacon = beacon;
        creature_beacon.card_types.push(CardType::Creature);
        assert!(validate_runtime_capabilities(&[creature_beacon]).is_err());
        // Horizon's held put and draw abilities exist only on Horizon.
        let mut land_with_draw = forest();
        land_with_draw.abilities.push(horizon.abilities[2].clone());
        assert!(validate_runtime_capabilities(&[land_with_draw]).is_err());
        let mut land_with_put = forest();
        land_with_put.abilities.push(horizon.abilities[1].clone());
        assert!(validate_runtime_capabilities(&[land_with_put]).is_err());
        let mut life_horizon = horizon.clone();
        life_horizon.abilities[0].cost = Cost::Composite(vec![Cost::TapSource, Cost::PayLife(2)]);
        assert!(validate_runtime_capabilities(&[life_horizon]).is_err());
        let mut no_draw = horizon;
        no_draw.abilities.pop();
        // Without the draw it is not Horizon any more, but its remaining parts are valid
        // only on exactly Horizon.
        assert!(validate_runtime_capabilities(&[no_draw]).is_err());
        let mut anthem_rock = mana_rock("Anthem rock", 2);
        anthem_rock.abilities.push(monument.abilities[0].clone());
        assert!(validate_runtime_capabilities(&[anthem_rock]).is_err());
        let mut legend_free = monument;
        legend_free.supertypes.clear();
        assert!(validate_runtime_capabilities(&[legend_free]).is_err());
    }

    #[test]
    fn lands_family_follows_its_documented_policy() {
        let [beacon, horizon, monument] = lands_family_cards();
        // Beacon and Horizon are lands (played like any land); Monument is cast.
        assert!(!is_castable_card(&beacon));
        assert!(!is_castable_card(&horizon));
        assert!(is_castable_card(&monument));
        let mut simulation = uprising_game(8);
        let beacon_card = hand_card(&mut simulation, beacon);
        let held = hand_card(&mut simulation, monument);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(beacon_card).unwrap(),
            Zone::Battlefield
        );
        // With plenty of mana, Monument is cast and no held ability is activated.
        add_green(&mut simulation, 10);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(held).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(beacon_card).unwrap(),
            Zone::Battlefield
        );
        // The Beacon taps for {C} like any colorless land and is never sacrificed.
        assert!(!simulation.state.object(beacon_card).unwrap().tapped);
        // Horizon is played (it is a land) and none of its abilities is activated.
        let mut simulation = uprising_game(8);
        let horizon_card = hand_card(&mut simulation, lands_family_cards()[1].clone());
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(horizon_card).unwrap(),
            Zone::Battlefield
        );
        add_green(&mut simulation, 10);
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(horizon_card).unwrap(),
            Zone::Battlefield
        );
        assert!(!simulation.state.object(horizon_card).unwrap().tapped);
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 40);
    }

    #[test]
    fn horizon_of_progress_adds_a_type_another_land_could_produce_for_one_life() {
        let mut simulation = uprising_game(8);
        let horizon = register_battlefield(&mut simulation, lands_family_cards()[1].clone());
        untap_land_for_test(&mut simulation, horizon);
        // Alone, no other land could produce anything: no legal choice, not a source.
        let ability = simulation.definitions[&horizon].abilities[0].clone();
        assert!(!mana_ability_has_legal_choice(&simulation, &ability));
        let mountain = register_battlefield(&mut simulation, mountain());
        untap_land_for_test(&mut simulation, mountain);
        assert_eq!(
            other_lands_mana_types(&simulation).unwrap(),
            vec![Mana::Red]
        );
        // {R}{R}: the Mountain and Horizon (paying 1 life) together.
        let cost = [ManaSymbol::Red, ManaSymbol::Red];
        assert!(plan_mana_sources(&simulation, &cost, 0).unwrap().is_some());
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        assert_eq!(tap_for_pool(&mut simulation, horizon), 1);
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life - 1
        );
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .mana_pool
                .get(&Mana::Red)
                .copied(),
            Some(1)
        );
    }

    #[test]
    fn forsaken_monument_adds_colorless_mana_boosts_colorless_creatures_and_gains_life() {
        let [beacon, _, monument] = lands_family_cards();
        let mut simulation = uprising_game(8);
        let beacon = register_battlefield(&mut simulation, beacon);
        let forest_card = register_battlefield(&mut simulation, forest());
        for land in [beacon, forest_card] {
            untap_land_for_test(&mut simulation, land);
        }
        // Without Monument: {C} is one mana.
        assert_eq!(tap_for_pool(&mut simulation, beacon), 1);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .mana_pool
            .clear();
        simulation.state.set_tapped(beacon, false).unwrap();
        register_battlefield(&mut simulation, monument);
        // A plan sees the doubled colorless tap: the Beacon alone pays {C}{C}.
        let plan = plan_mana_sources(&simulation, &[ManaSymbol::Generic(2)], 0)
            .unwrap()
            .unwrap();
        assert_eq!(
            plan.iter().map(|(source, _)| *source).collect::<Vec<_>>(),
            vec![beacon]
        );
        // {C} taps add an additional {C} once per activation; {G} taps do not.
        assert_eq!(tap_for_pool(&mut simulation, beacon), 2);
        let pool = &simulation.state.player(GOLDFISH_PLAYER).unwrap().mana_pool;
        assert_eq!(pool.get(&Mana::Colorless), Some(&2));
        assert_eq!(tap_for_pool(&mut simulation, forest_card), 3);
        // Colorless creatures you control get +2/+2; colored ones do not.
        let mut golem = creature("Golem", 3);
        golem.name = "Colorless Golem".into();
        golem.power = 1;
        golem.toughness = 1;
        let golem = register_battlefield(&mut simulation, golem);
        let mut green_bear = creature("Bear", 2);
        green_bear.mana_cost = vec![ManaSymbol::Generic(1), ManaSymbol::Green];
        green_bear.power = 1;
        green_bear.toughness = 1;
        let bear = register_battlefield(&mut simulation, green_bear);
        assert_eq!(
            dynamic_characteristics(&simulation, golem).unwrap().power,
            3
        );
        assert_eq!(
            dynamic_characteristics(&simulation, golem)
                .unwrap()
                .toughness,
            3
        );
        assert_eq!(dynamic_characteristics(&simulation, bear).unwrap().power, 1);
        // Casting a colorless spell gains 2 life; a colored spell gains none.
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        hand_card(&mut simulation, mana_rock("Colorless rock", 2));
        add_green(&mut simulation, 4);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life + 2
        );
        let mut colored = mana_rock("Green rock", 2);
        colored.mana_cost = vec![ManaSymbol::Green, ManaSymbol::Generic(1)];
        hand_card(&mut simulation, colored);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life + 2
        );
    }

    #[test]
    fn hanweir_battlements_is_played_as_a_land_and_its_activations_are_held() {
        let hanweir = crate::generated::hanweir_battlements::definition().clone();
        validate_runtime_capabilities(std::slice::from_ref(&hanweir)).unwrap();
        // Its haste grant and meld ability are held only on exactly Hanweir Battlements.
        let mut haste_land = forest();
        haste_land.abilities.push(hanweir.abilities[1].clone());
        assert!(validate_runtime_capabilities(&[haste_land]).is_err());
        let mut meld_land = forest();
        meld_land.abilities.push(hanweir.abilities[2].clone());
        assert!(validate_runtime_capabilities(&[meld_land]).is_err());
        let mut other_partner = hanweir.clone();
        other_partner.abilities[2].effects = vec![Effect::MeldSourceWith {
            partner: "Gisela, the Broken Blade".into(),
            melded: crate::ir::HANWEIR_MELDED.into(),
        }];
        assert!(validate_runtime_capabilities(&[other_partner]).is_err());
        let mut creature_land = hanweir.clone();
        creature_land.card_types.push(CardType::Creature);
        assert!(validate_runtime_capabilities(&[creature_land]).is_err());
        // Played like any land; with plenty of red mana nothing is activated.
        assert!(!is_castable_card(&hanweir));
        let mut simulation = uprising_game(8);
        let battlements = hand_card(&mut simulation, hanweir);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(battlements).unwrap(),
            Zone::Battlefield
        );
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, 10)
            .unwrap();
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert!(!simulation.state.object(battlements).unwrap().tapped);
    }

    #[test]
    fn decks_with_lands_family_cards_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in lands_family_cards() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    fn upkeep_draw_cards() -> [CardDefinition; 3] {
        [
            crate::generated::bonehoard_dracosaur::definition().clone(),
            crate::generated::coercive_portal::definition().clone(),
            crate::generated::the_immortal_sun::definition().clone(),
        ]
    }

    #[test]
    fn upkeep_draw_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&upkeep_draw_cards()).unwrap();
        let [dracosaur, portal, sun] = upkeep_draw_cards();
        // The Dracosaur's exile trigger on another card, or with another count, is rejected.
        let mut rock = mana_rock("Exile rock", 2);
        rock.abilities.push(dracosaur.abilities[2].clone());
        assert!(validate_runtime_capabilities(&[rock]).is_err());
        let mut small = dracosaur.clone();
        small.power = 4;
        assert!(validate_runtime_capabilities(&[small]).is_err());
        // The Portal's vote on a creature, and an extra ability, are rejected.
        let mut vote_rock = mana_rock("Vote rock", 2);
        vote_rock.abilities.push(portal.abilities[0].clone());
        assert!(validate_runtime_capabilities(&[vote_rock]).is_err());
        let mut double_portal = portal.clone();
        double_portal.abilities.push(portal.abilities[0].clone());
        assert!(validate_runtime_capabilities(&[double_portal]).is_err());
        // The Sun's lock and anthem exist only on the Sun.
        let mut lock_rock = mana_rock("Lock rock", 2);
        lock_rock.abilities.push(sun.abilities[0].clone());
        assert!(validate_runtime_capabilities(&[lock_rock]).is_err());
        let mut anthem_rock = mana_rock("Anthem rock", 2);
        anthem_rock.abilities.push(sun.abilities[3].clone());
        assert!(validate_runtime_capabilities(&[anthem_rock]).is_err());
        let mut nonlegendary = sun;
        nonlegendary.supertypes.clear();
        assert!(validate_runtime_capabilities(&[nonlegendary]).is_err());
    }

    #[test]
    fn upkeep_draw_cards_follow_their_documented_policy() {
        for card in upkeep_draw_cards()
            .into_iter()
            .filter(|card| !is_immortal_sun(card) && !is_bonehoard_dracosaur(card))
        {
            assert!(!is_castable_card(&card), "{}", card.name);
            let mut simulation = uprising_game(8);
            let held = hand_card(&mut simulation, card.clone());
            transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
            // With plenty of mana the card is never cast and nothing is activated.
            add_green(&mut simulation, 12);
            assert!(
                !cast_next_permanent(&mut simulation).unwrap(),
                "{}",
                card.name
            );
            assert!(
                !activate_next_ability(&mut simulation).unwrap(),
                "{}",
                card.name
            );
            assert_eq!(
                simulation.state.zone_of(held).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER),
                "{}",
                card.name
            );
        }
    }

    #[test]
    fn decks_with_upkeep_draw_cards_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in upkeep_draw_cards() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    #[test]
    fn sokenzan_utopia_sprawl_and_tyrranax_rex_follow_their_documented_policy() {
        let sokenzan = crate::generated::sokenzan_crucible_of_defiance::definition().clone();
        let utopia = crate::generated::utopia_sprawl::definition().clone();
        let rex = crate::generated::tyrranax_rex::definition().clone();
        validate_runtime_capabilities(&[sokenzan.clone(), utopia.clone(), rex.clone()]).unwrap();
        // Sokenzan is a land (never channeled); Utopia Sprawl is castable but stays in hand
        // without a Forest to enchant; Tyrranax Rex is cast like any creature.
        assert!(!is_castable_card(&sokenzan));
        assert!(is_castable_card(&utopia));
        assert!(is_castable_card(&rex));

        let mut simulation = uprising_game(8);
        let land = hand_card(&mut simulation, sokenzan);
        let held = hand_card(&mut simulation, utopia);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        add_green(&mut simulation, 5);
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(held).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        assert!(!simulation.state.object(land).unwrap().tapped);
        // 8 more mana pays {4}{G}{G}{G}; nothing else is castable.
        add_green(&mut simulation, 3);
        let rex_card = hand_card(&mut simulation, rex);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(rex_card).unwrap(),
            Zone::Battlefield
        );
    }

    #[test]
    fn tyrranax_rex_attacks_with_haste_and_toxic_is_ignored_conservatively() {
        let mut simulation = uprising_game(0);
        let rex = register_battlefield(
            &mut simulation,
            crate::generated::tyrranax_rex::definition().clone(),
        );
        assert!(simulation.state.object(rex).unwrap().summoning_sick);
        let life = simulation.state.player(OPPONENTS[0]).unwrap().life;
        combat_phase(&mut simulation).unwrap();
        // The turn it entered: haste lets it attack for 8, and the goldfish does not track
        // poison (toxic is ignored, which under-uses the card).
        assert_eq!(
            simulation.state.player(OPPONENTS[0]).unwrap().life,
            life - 8
        );
        assert!(simulation.state.object(rex).unwrap().tapped);
    }

    #[test]
    fn sokenzan_utopia_and_rex_preflight_reject_near_misses() {
        let sokenzan = crate::generated::sokenzan_crucible_of_defiance::definition().clone();
        let utopia = crate::generated::utopia_sprawl::definition().clone();
        let rex = crate::generated::tyrranax_rex::definition().clone();
        let mut channel_only = sokenzan.clone();
        channel_only.abilities.remove(0);
        assert!(validate_runtime_capabilities(&[channel_only]).is_err());
        let mut nonlegendary = sokenzan.clone();
        nonlegendary.supertypes.clear();
        assert!(validate_runtime_capabilities(&[nonlegendary]).is_err());
        let mut artifact_sokenzan = sokenzan;
        artifact_sokenzan.card_types = vec![CardType::Artifact];
        assert!(validate_runtime_capabilities(&[artifact_sokenzan]).is_err());
        let mut no_choice = utopia.clone();
        no_choice.abilities.remove(2);
        assert!(validate_runtime_capabilities(&[no_choice]).is_err());
        let mut fixed_color = utopia;
        fixed_color.abilities[3].effects = vec![Effect::AddManaToEnchantedPermanentController {
            mana: ManaSymbol::Green,
            amount: 1,
        }];
        assert!(validate_runtime_capabilities(&[fixed_color]).is_err());
        let mut no_toxic = rex.clone();
        no_toxic.abilities.pop();
        // Without toxic the card is no longer Rex's exact shape, so can't-be-countered fails.
        assert!(validate_runtime_capabilities(&[no_toxic]).is_err());
        let mut toxic_elsewhere = creature("Toxic bear", 2);
        toxic_elsewhere.abilities.push(rex.abilities[4].clone());
        assert!(validate_runtime_capabilities(&[toxic_elsewhere]).is_err());
        let mut uncounterable_rock = mana_rock("Uncounterable rock", 2);
        uncounterable_rock.abilities.push(rex.abilities[0].clone());
        assert!(validate_runtime_capabilities(&[uncounterable_rock]).is_err());
    }

    /// Register library cards bottom first; the last is the top card.
    fn stack_library(
        simulation: &mut Simulation,
        cards: Vec<CardDefinition>,
    ) -> Vec<CardInstanceId> {
        cards
            .into_iter()
            .map(|card| {
                register_zone(
                    simulation,
                    card,
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                )
            })
            .collect()
    }

    #[test]
    fn cosmic_cube_casts_the_highest_castable_permanent_within_power() {
        let mut simulation = uprising_game(0);
        register_battlefield(
            &mut simulation,
            crate::generated::cosmic_cube::definition().clone(),
        );
        let attacker = register_battlefield(&mut simulation, creature("Attacker", 3));
        simulation
            .state
            .object_mut(attacker)
            .unwrap()
            .summoning_sick = false;
        // Bottom first: the seventh card is never looked at.
        let library = stack_library(
            &mut simulation,
            vec![
                mana_rock("Seventh rock", 1),
                mana_rock("Big rock", 4),
                crate::generated::rings_of_brighthearth::definition().clone(),
                creature("Three drop", 3),
                mana_rock("Two rock", 2),
                forest(),
                mana_rock("Top rock", 1),
            ],
        );
        let cast_before = simulation.permanents_cast;
        let life = simulation.state.player(OPPONENTS[0]).unwrap().life;

        combat_phase(&mut simulation).unwrap();

        // Rings (held) ties at mana value 3 but is never cast; the four-mana rock is too big.
        assert_eq!(
            simulation.state.zone_of(library[3]).unwrap(),
            Zone::Battlefield
        );
        assert_eq!(simulation.permanents_cast, cast_before + 1);
        assert_eq!(
            simulation.state.player(OPPONENTS[0]).unwrap().life,
            life - 3
        );
        // The other five went to the bottom: the unlooked seventh card is now on top.
        let cards = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .to_vec();
        assert_eq!(cards.len(), 6);
        assert_eq!(cards.last(), Some(&library[0]));
        let mut rest = cards[..5].to_vec();
        rest.sort();
        let mut expected = vec![library[1], library[2], library[4], library[5], library[6]];
        expected.sort();
        assert_eq!(rest, expected);
    }

    #[test]
    fn cosmic_cube_casts_nothing_without_a_fitting_permanent_or_attackers() {
        let mut simulation = uprising_game(0);
        register_battlefield(
            &mut simulation,
            crate::generated::cosmic_cube::definition().clone(),
        );
        let attacker = register_battlefield(&mut simulation, creature("Attacker", 3));
        simulation
            .state
            .object_mut(attacker)
            .unwrap()
            .summoning_sick = false;
        let library = stack_library(
            &mut simulation,
            vec![
                mana_rock("Huge rock", 5),
                mana_rock("Big rock", 4),
                forest(),
            ],
        );
        let cast_before = simulation.permanents_cast;
        combat_phase(&mut simulation).unwrap();
        assert_eq!(simulation.permanents_cast, cast_before);
        let cards = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .to_vec();
        assert_eq!(cards.len(), 3);
        // Only three cards: all were looked at and went to the bottom in some order.
        let mut sorted = cards.clone();
        sorted.sort();
        let mut expected = library.clone();
        expected.sort();
        assert_eq!(sorted, expected);

        // No attackers (the only creature is summoning sick): no trigger, library untouched.
        let mut idle = uprising_game(0);
        register_battlefield(
            &mut idle,
            crate::generated::cosmic_cube::definition().clone(),
        );
        register_battlefield(&mut idle, creature("Sick", 3));
        let library = stack_library(&mut idle, vec![mana_rock("A", 1), mana_rock("B", 1)]);
        combat_phase(&mut idle).unwrap();
        assert_eq!(
            idle.state.cards_in(Zone::Library(GOLDFISH_PLAYER)),
            &library[..]
        );
    }

    #[test]
    fn mole_module_crews_with_a_sick_creature_and_puts_the_highest_mana_value_permanent() {
        let mut simulation = uprising_game(0);
        let mole = register_battlefield(
            &mut simulation,
            crate::generated::mole_module::definition().clone(),
        );
        // Registered permanents start summoning sick: the Vehicle has been here since the turn
        // began, the pilot just arrived.
        simulation.state.object_mut(mole).unwrap().summoning_sick = false;
        let pilot = register_battlefield(&mut simulation, creature("Pilot", 2));
        simulation.state.object_mut(pilot).unwrap().summoning_sick = true;
        let mut milled = Vec::new();
        for index in 0..3 {
            let mut land = forest();
            land.name = format!("Milled Forest {index}");
            milled.push(register_zone(
                &mut simulation,
                land,
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            ));
        }
        let rock = register_zone(
            &mut simulation,
            mana_rock("Milled rock", 3),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        let life = simulation.state.player(OPPONENTS[0]).unwrap().life;

        combat_phase(&mut simulation).unwrap();

        // The sick creature (which can't attack anyway) crewed; the Vehicle attacked.
        assert!(tapped(&simulation, pilot));
        assert!(tapped(&simulation, mole));
        assert!(simulation.state.object(mole).unwrap().crewed);
        assert_eq!(
            simulation.state.player(OPPONENTS[0]).unwrap().life,
            life - 6
        );
        // Mill four, put the highest mana value permanent card.
        assert_eq!(library_size(&simulation), 0);
        assert_eq!(simulation.state.zone_of(rock).unwrap(), Zone::Battlefield);
        for card in milled {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
        }
    }

    #[test]
    fn mole_module_never_puts_held_cards() {
        let mut simulation = uprising_game(0);
        let mole = register_battlefield(
            &mut simulation,
            crate::generated::mole_module::definition().clone(),
        );
        simulation.state.object_mut(mole).unwrap().summoning_sick = false;
        let pilot = register_battlefield(&mut simulation, creature("Pilot", 2));
        simulation.state.object_mut(pilot).unwrap().summoning_sick = true;
        // Coercive Portal has a higher mana value but is held, and Urza's Saga (mana value
        // 0) loses to the rock: the rock is put.
        let held = [
            crate::generated::urzas_saga::definition().clone(),
            crate::generated::coercive_portal::definition().clone(),
        ]
        .map(|card| {
            register_zone(
                &mut simulation,
                card,
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            )
        });
        let rock = register_zone(
            &mut simulation,
            mana_rock("Milled rock", 3),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );

        combat_phase(&mut simulation).unwrap();

        assert!(simulation.state.object(mole).unwrap().crewed);
        assert_eq!(library_size(&simulation), 0);
        assert_eq!(simulation.state.zone_of(rock).unwrap(), Zone::Battlefield);
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
        }
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn mole_module_is_not_crewed_while_summoning_sick_or_without_crew() {
        let mut simulation = uprising_game(4);
        let mole = register_battlefield(
            &mut simulation,
            crate::generated::mole_module::definition().clone(),
        );
        simulation.state.object_mut(mole).unwrap().summoning_sick = true;
        let pilot = register_battlefield(&mut simulation, creature("Pilot", 2));
        simulation.state.object_mut(pilot).unwrap().summoning_sick = false;
        let life = simulation.state.player(OPPONENTS[0]).unwrap().life;

        combat_phase(&mut simulation).unwrap();

        // The pilot attacks instead of crewing a Vehicle that couldn't attack.
        assert!(!simulation.state.object(mole).unwrap().crewed);
        assert!(!tapped(&simulation, mole));
        assert!(tapped(&simulation, pilot));
        assert_eq!(
            simulation.state.player(OPPONENTS[0]).unwrap().life,
            life - 3
        );
        assert_eq!(library_size(&simulation), 4);
    }

    #[test]
    fn displaced_dinosaurs_animates_only_entering_historic_permanents() {
        let mut simulation = uprising_game(0);
        let before = register_battlefield(&mut simulation, mana_rock("Earlier rock", 2));
        register_battlefield(
            &mut simulation,
            crate::generated::displaced_dinosaurs::definition().clone(),
        );
        let rock = hand_card(&mut simulation, mana_rock("Entering rock", 2));
        let bear = hand_card(&mut simulation, creature("Entering creature", 2));
        for card in [rock, bear] {
            simulation
                .state
                .enter_battlefield(
                    card,
                    GOLDFISH_PLAYER,
                    &simulation.definitions,
                    EntryChoice::FirstLegal,
                    false,
                )
                .unwrap();
        }
        let animated = dynamic_characteristics(&simulation, rock).unwrap();
        assert!(animated.card_types.contains(&CardType::Creature));
        assert!(animated.card_types.contains(&CardType::Artifact));
        assert!(animated.subtypes.contains(&crate::ir::dinosaur_subtype()));
        assert_eq!((animated.power, animated.toughness), (7, 7));
        let plain = dynamic_characteristics(&simulation, bear).unwrap();
        assert_eq!((plain.power, plain.toughness), (3, 3));
        let earlier = dynamic_characteristics(&simulation, before).unwrap();
        assert!(!earlier.card_types.contains(&CardType::Creature));
    }

    fn random_spells() -> [CardDefinition; 4] {
        [
            crate::generated::tibalts_trickery::definition().clone(),
            crate::generated::reckless_handling::definition().clone(),
            crate::generated::gamble::definition().clone(),
            crate::generated::jeskas_will::definition().clone(),
        ]
    }

    #[test]
    fn two_faced_cards_pass_preflight_and_use_only_their_front_face() {
        let pathway = crate::generated::cragcrown_pathway::definition().clone();
        let manual = crate::generated::monster_manual::definition().clone();
        validate_runtime_capabilities(&[pathway.clone(), manual.clone()]).unwrap();
        let mut creature_back = pathway.clone();
        if let Some(crate::ir::OtherFace::ModalBack(back)) = creature_back.other_face.as_deref_mut()
        {
            back.card_types = vec![CardType::Creature];
        }
        assert!(validate_runtime_capabilities(&[creature_back]).is_err());

        let mut simulation = activation_game(20);
        let land = register_zone(
            &mut simulation,
            pathway,
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.definitions[&land].abilities[0].effects,
            [Effect::AddMana {
                mana: ManaSymbol::Red,
                amount: 1
            }]
        );

        let mut simulation = activation_game(20);
        let book = register_battlefield(&mut simulation, manual);
        for index in 0..2 {
            register_battlefield(
                &mut simulation,
                basic_land(
                    &format!("Forest {index}"),
                    Subtype::Forest,
                    ManaSymbol::Green,
                ),
            );
        }
        let titan = register_zone(
            &mut simulation,
            creature("Titan", 9),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(titan).unwrap(), Zone::Battlefield);
        assert!(tapped(&simulation, book));
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn random_spell_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&random_spells()).unwrap();
        let [trickery, reckless, gamble, jeskas] = random_spells();
        let mut sorcery = trickery.clone();
        sorcery.card_types = vec![CardType::Sorcery];
        assert!(validate_runtime_capabilities(&[sorcery]).is_err());
        let mut three = reckless.clone();
        three.abilities[0].effects[1] =
            Effect::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 3 };
        assert!(validate_runtime_capabilities(&[three]).is_err());
        let mut tutor_only = reckless;
        tutor_only.abilities[0].effects.truncate(1);
        assert!(validate_runtime_capabilities(&[tutor_only]).is_err());
        let mut revealing = gamble;
        revealing.abilities[0].effects[0] = Effect::SearchLibraryPutInHand {
            filter: crate::ir::any_card_search_filter(),
            reveal: true,
        };
        assert!(validate_runtime_capabilities(&[revealing]).is_err());
        let mut exile_two = jeskas;
        if let Effect::Modal { modes } = &mut exile_two.abilities[0].effects[0] {
            modes[1].effects = vec![Effect::ExileTopMayPlayThisTurn { count: 2 }];
        }
        assert!(validate_runtime_capabilities(&[exile_two]).is_err());
    }

    #[test]
    fn random_spells_are_never_cast_as_permanents() {
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let held: Vec<_> = random_spells()
            .into_iter()
            .map(|card| {
                assert!(!is_castable_card(&card), "{}", card.name);
                hand_card(&mut simulation, card)
            })
            .collect();
        add_green(&mut simulation, 10);
        while cast_next_permanent(&mut simulation).unwrap() {}
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        assert!(simulation.state.cards_in(Zone::Exile).is_empty());
    }

    /// A postcombat main phase (no attacker constraints) with `red` red and `green` green mana.
    fn random_spell_game(red: u32, green: u32) -> Simulation {
        let mut simulation = uprising_game(6);
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        add_green(&mut simulation, green);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, red)
            .unwrap();
        simulation
    }

    #[test]
    fn gamble_tutors_a_castable_card_then_discards_one_card_at_random_deterministically() {
        let mut simulation = random_spell_game(1, 3);
        let gamble = hand_card(
            &mut simulation,
            crate::generated::gamble::definition().clone(),
        );
        let land = hand_card(&mut simulation, forest());
        let target = register_zone(
            &mut simulation,
            creature("Library Bear", 3),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        // Gain over the hand {Forest}: discards leave Bear (3) or Forest (2), 5 > 2 x 2.
        let before = simulation.clone();
        assert!(random_spells::cast_random_tutor(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(gamble).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        let graveyard = simulation.state.cards_in(Zone::Graveyard(GOLDFISH_PLAYER));
        let hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER));
        assert_eq!(graveyard.len(), 2);
        assert_eq!(hand.len(), 1);
        assert!(hand[0] == land || hand[0] == target);
        assert_eq!(
            simulation
                .state
                .rng
                .draws(crate::game::RngStream::RandomDiscard),
            1
        );
        assert_eq!(simulation.metrics.random_tutor_casts, 1);
        // Same seed, same decisions: the same discard.
        let mut replay = before;
        assert!(random_spells::cast_random_tutor(&mut replay).unwrap());
        assert_eq!(replay.state, simulation.state);
    }

    #[test]
    fn gamble_is_held_when_the_hand_is_worth_more_than_the_pick_or_nothing_is_castable_now() {
        // A 9-drop in hand outweighs a castable 3-drop: 3 + 9 < 2 x 9.
        let mut simulation = random_spell_game(1, 3);
        let gamble = hand_card(
            &mut simulation,
            crate::generated::gamble::definition().clone(),
        );
        hand_card(&mut simulation, creature("Hand Titan", 9));
        register_zone(
            &mut simulation,
            creature("Library Bear", 3),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        assert!(!random_spells::cast_random_tutor(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(gamble).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        // Only a 5-drop to fetch with one mana left after Gamble: nothing castable now.
        let mut simulation = random_spell_game(1, 1);
        let gamble = hand_card(
            &mut simulation,
            crate::generated::gamble::definition().clone(),
        );
        hand_card(&mut simulation, forest());
        register_zone(
            &mut simulation,
            creature("Library Giant", 5),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        assert!(!random_spells::cast_random_tutor(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(gamble).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        // An empty hand always discards the tutored card: Gamble is held.
        let mut simulation = random_spell_game(1, 3);
        let gamble = hand_card(
            &mut simulation,
            crate::generated::gamble::definition().clone(),
        );
        register_zone(
            &mut simulation,
            creature("Library Bear", 3),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        assert!(!random_spells::cast_random_tutor(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(gamble).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn reckless_handling_with_an_empty_hand_burns_out_low_opponents() {
        let mut simulation = random_spell_game(2, 0);
        let reckless = hand_card(
            &mut simulation,
            crate::generated::reckless_handling::definition().clone(),
        );
        let ring = register_zone(
            &mut simulation,
            crate::generated::sol_ring::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        for opponent in OPPONENTS {
            simulation.state.player_mut(opponent).unwrap().life = 2;
        }
        assert!(random_spells::cast_random_tutor(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(reckless).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(ring).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert!(simulation.living_opponents.is_empty());
        assert_eq!(simulation.outcome, GoldfishOutcome::OpponentsDefeated);
        assert_eq!(simulation.metrics.reckless_damage_triggers, 1);
    }

    #[test]
    fn tibalts_trickery_counters_a_dead_card_and_casts_the_flipped_permanent_free() {
        let mut simulation = random_spell_game(1, 3);
        let trickery = hand_card(
            &mut simulation,
            crate::generated::tibalts_trickery::definition().clone(),
        );
        let fodder = hand_card(
            &mut simulation,
            crate::generated::heroic_intervention::definition().clone(),
        );
        let mut top = Vec::new();
        for index in 0..3 {
            let mut land = forest();
            land.name = format!("Top Forest {index}");
            top.push(land);
        }
        top.push(creature("Flipped Bear", 5));
        let ids = library_top_first(&mut simulation, top);
        let library_before = library_size(&simulation);
        assert!(random_spells::cast_trickery_flip(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(trickery).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(fodder).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        // 1-3 lands milled; the rest were exiled and went to the bottom; the 5-drop was cast.
        assert_eq!(simulation.state.zone_of(ids[3]).unwrap(), Zone::Battlefield);
        let milled = ids[..3]
            .iter()
            .filter(|card| {
                simulation.state.zone_of(**card).unwrap() == Zone::Graveyard(GOLDFISH_PLAYER)
            })
            .count();
        assert!((1..=3).contains(&milled));
        assert_eq!(library_size(&simulation), library_before - milled - 1);
        assert_eq!(
            simulation
                .state
                .rng
                .draws(crate::game::RngStream::RandomNumber),
            1
        );
        assert_eq!(simulation.metrics.trickery_free_casts, 1);
        // Without a dead card to counter, Trickery is held.
        let mut simulation = random_spell_game(1, 3);
        let trickery = hand_card(
            &mut simulation,
            crate::generated::tibalts_trickery::definition().clone(),
        );
        assert!(!random_spells::cast_trickery_flip(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(trickery).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn ring_and_carnosaur_pass_preflight_and_both_are_cast() {
        let ring = crate::generated::the_one_ring::definition().clone();
        let carnosaur = crate::generated::trumpeting_carnosaur::definition().clone();
        validate_runtime_capabilities(&[ring.clone(), carnosaur.clone()]).unwrap();
        // A burden or discover part on any other card fails the preflight.
        let mut changed = ring.clone();
        changed.mana_cost = vec![ManaSymbol::Generic(3)];
        assert!(validate_runtime_capabilities(&[changed]).is_err());
        let mut changed = carnosaur.clone();
        changed.power = 6;
        assert!(validate_runtime_capabilities(&[changed]).is_err());
        let mut simulation = uprising_game(8);
        assert!(is_castable_card(&ring));
        assert!(is_castable_card(&carnosaur));
        let ring = hand_card(&mut simulation, ring);
        let carnosaur = hand_card(&mut simulation, carnosaur);
        add_green(&mut simulation, 4);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, 6)
            .unwrap();
        while cast_next_permanent(&mut simulation).unwrap() {}
        assert_eq!(simulation.state.zone_of(ring).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(carnosaur).unwrap(),
            Zone::Battlefield
        );
        // The library held only lands: discover found nothing and kept all eight.
        assert_eq!(library_size(&simulation), 8);
        assert!(simulation.ability_stack.is_empty());
    }

    /// A game whose goldfish library is, top first, `cards`.
    fn library_top_first(
        simulation: &mut Simulation,
        cards: Vec<CardDefinition>,
    ) -> Vec<CardInstanceId> {
        let ids: Vec<CardInstanceId> = cards
            .into_iter()
            .rev()
            .map(|card| {
                register_zone(
                    simulation,
                    card,
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                )
            })
            .collect();
        ids.into_iter().rev().collect()
    }

    fn carnosaur_card() -> CardDefinition {
        crate::generated::trumpeting_carnosaur::definition().clone()
    }

    #[test]
    fn carnosaur_discover_casts_the_first_cheap_permanent_free_and_bottoms_the_rest() {
        let mut simulation = uprising_game(3);
        let mut forest_a = forest();
        forest_a.name = "Top Forest".into();
        let pricey = mana_rock("Pricey rock", 6);
        let rock = mana_rock("Cheap rock", 5);
        let below = mana_rock("Below rock", 1);
        let [top, pricey, rock, below] =
            library_top_first(&mut simulation, vec![forest_a, pricey, rock, below])
                .try_into()
                .unwrap();
        let carnosaur = hand_card(&mut simulation, carnosaur_card());
        add_green(&mut simulation, 4);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, 2)
            .unwrap();
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(carnosaur).unwrap(),
            Zone::Battlefield
        );
        // The mana value 5 rock is the first nonland card with mana value 5 or less: cast for
        // free (the pool was spent on the Carnosaur alone).
        assert_eq!(simulation.state.zone_of(rock).unwrap(), Zone::Battlefield);
        assert_eq!(pool_total(&simulation.state, GOLDFISH_PLAYER).unwrap(), 0);
        assert_eq!(simulation.permanents_cast, 2);
        // The land and the mana value 6 rock went to the bottom; the card below the hit stays
        // on top.
        let library = simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER));
        assert_eq!(library.len(), 6);
        assert_eq!(*library.last().unwrap(), below);
        let bottom: BTreeSet<_> = library[..2].iter().copied().collect();
        assert_eq!(bottom, BTreeSet::from([top, pricey]));
        assert!(simulation.ability_stack.is_empty());
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn carnosaur_discover_puts_spells_and_held_cards_into_the_hand() {
        for hit in [
            search_spells()[2].clone(),
            crate::generated::coercive_portal::definition().clone(),
            crate::generated::wild_growth::definition().clone(),
        ] {
            let mut simulation = uprising_game(2);
            let [hit] = library_top_first(&mut simulation, vec![hit.clone()])
                .try_into()
                .unwrap();
            let before = battlefield_objects(&simulation).unwrap();
            let carnosaur = hand_card(&mut simulation, carnosaur_card());
            simulation
                .state
                .move_card(carnosaur, Zone::Battlefield)
                .unwrap();
            queue_entry_triggers(&mut simulation, &before).unwrap();
            assert_eq!(simulation.ability_stack.len(), 1);
            resolve_pending_abilities(&mut simulation).unwrap();
            assert_eq!(
                simulation.state.zone_of(hit).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER),
                "{}",
                simulation.definitions[&hit].name
            );
            assert_eq!(library_size(&simulation), 2);
        }
    }

    #[test]
    fn carnosaur_discover_of_the_one_ring_is_a_cast() {
        // The Ring's "if you cast it" protection triggers when discover casts it, and the
        // Ring's entry triggers resolve before anything below the discover.
        let mut simulation = uprising_game(2);
        let [ring] = library_top_first(
            &mut simulation,
            vec![crate::generated::the_one_ring::definition().clone()],
        )
        .try_into()
        .unwrap();
        let before = battlefield_objects(&simulation).unwrap();
        let carnosaur = hand_card(&mut simulation, carnosaur_card());
        simulation
            .state
            .move_card(carnosaur, Zone::Battlefield)
            .unwrap();
        queue_entry_triggers(&mut simulation, &before).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.state.zone_of(ring).unwrap(), Zone::Battlefield);
        assert!(simulation.protected_until_next_turn);
        assert_eq!(simulation.resolving_cast, None);
        // An empty library discovers nothing.
        let mut simulation = uprising_game(0);
        let before = battlefield_objects(&simulation).unwrap();
        let carnosaur = hand_card(&mut simulation, carnosaur_card());
        simulation
            .state
            .move_card(carnosaur, Zone::Battlefield)
            .unwrap();
        queue_entry_triggers(&mut simulation, &before).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.outcome, GoldfishOutcome::TurnLimit);
        assert!(
            simulation
                .state
                .cards_in(Zone::Hand(GOLDFISH_PLAYER))
                .is_empty()
        );
    }

    #[test]
    fn carnosaur_hand_damage_ability_is_never_activated() {
        let mut simulation = uprising_game(2);
        let carnosaur = register_battlefield(&mut simulation, carnosaur_card());
        simulation
            .state
            .object_mut(carnosaur)
            .unwrap()
            .summoning_sick = false;
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .add_mana(Mana::Red, 6)
            .unwrap();
        hand_card(&mut simulation, carnosaur_card());
        assert!(!activate_next_ability(&mut simulation).unwrap());
    }

    fn dracosaur() -> CardDefinition {
        crate::generated::bonehoard_dracosaur::definition().clone()
    }

    fn token_names(simulation: &Simulation) -> Vec<String> {
        simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| simulation.state.is_token(**card))
            .map(|card| simulation.definitions[card].name.clone())
            .collect()
    }

    #[test]
    fn dracosaur_upkeep_exiles_two_makes_tokens_by_kind_and_they_are_played() {
        let mut simulation = uprising_game(2);
        let [land, rock] =
            library_top_first(&mut simulation, vec![forest(), mana_rock("Exiled rock", 2)])
                .try_into()
                .unwrap();
        register_battlefield(&mut simulation, dracosaur());
        let mut hand_land = forest();
        hand_land.name = "Hand Forest".into();
        let hand_land = hand_card(&mut simulation, hand_land);
        transition_to(&mut simulation, Phase::Beginning, Step::Upkeep).unwrap();
        run_step_triggers(&mut simulation, TriggerEvent::Upkeep).unwrap();
        for card in [land, rock] {
            assert_eq!(simulation.state.zone_of(card).unwrap(), Zone::Exile);
            assert!(
                simulation
                    .state
                    .may_play_from_exile(card, GOLDFISH_PLAYER)
                    .unwrap()
            );
        }
        let mut tokens = token_names(&simulation);
        tokens.sort();
        assert_eq!(tokens, ["Dinosaur Token", "Treasure Token"]);
        assert_eq!(library_size(&simulation), 2);

        // The exiled land is the land drop (the hand land keeps); the rock is cast from exile.
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(hand_land).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        add_green(&mut simulation, 2);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(rock).unwrap(), Zone::Battlefield);
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn dracosaur_tokens_depend_on_the_exiled_kinds_and_permission_ends_in_cleanup() {
        for (cards, expected) in [
            (vec![forest(), forest()], vec!["Dinosaur Token"]),
            (
                vec![mana_rock("A", 2), mana_rock("B", 2)],
                vec!["Treasure Token"],
            ),
        ] {
            let mut simulation = uprising_game(0);
            let exiled = library_top_first(&mut simulation, cards);
            register_battlefield(&mut simulation, dracosaur());
            transition_to(&mut simulation, Phase::Beginning, Step::Upkeep).unwrap();
            run_step_triggers(&mut simulation, TriggerEvent::Upkeep).unwrap();
            assert_eq!(token_names(&simulation), expected);
            simulation.state.finish_turn().unwrap();
            for card in exiled {
                assert_eq!(simulation.state.zone_of(card).unwrap(), Zone::Exile);
                assert!(
                    !simulation
                        .state
                        .may_play_from_exile(card, GOLDFISH_PLAYER)
                        .unwrap()
                );
            }
        }
        // An empty library exiles nothing, makes nothing, and does not lose the game.
        let mut simulation = uprising_game(0);
        register_battlefield(&mut simulation, dracosaur());
        transition_to(&mut simulation, Phase::Beginning, Step::Upkeep).unwrap();
        run_step_triggers(&mut simulation, TriggerEvent::Upkeep).unwrap();
        assert!(token_names(&simulation).is_empty());
        assert_eq!(simulation.outcome, GoldfishOutcome::TurnLimit);
    }

    fn alt_cost_modal_instants() -> [CardDefinition; 3] {
        [
            crate::generated::deflecting_swat::definition().clone(),
            crate::generated::force_of_vigor::definition().clone(),
            crate::generated::untimely_malfunction::definition().clone(),
        ]
    }

    #[test]
    fn alt_cost_modal_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&alt_cost_modal_instants()).unwrap();
        let [swat, vigor, malfunction] = alt_cost_modal_instants();
        // Off-shape variants are rejected (by validation or by the preflight).
        let mut sorcery = swat.clone();
        sorcery.card_types = vec![CardType::Sorcery];
        assert!(validate_runtime_capabilities(&[sorcery]).is_err());
        let mut red_exile = vigor.clone();
        red_exile.abilities[0].effects = vec![Effect::AlternativeCost {
            condition: crate::ir::Condition::Not(Box::new(crate::ir::Condition::YourTurn)),
            cost: crate::ir::AlternativeSpellCost::ExileCardFromHand {
                color: crate::ir::Color::Red,
            },
        }];
        assert!(validate_runtime_capabilities(&[red_exile]).is_err());
        let mut no_alternative = vigor;
        no_alternative.abilities.remove(0);
        assert!(validate_runtime_capabilities(&[no_alternative]).is_err());
        let mut two_modes = malfunction;
        if let Effect::Modal { modes } = &mut two_modes.abilities[0].effects[0] {
            modes.pop();
        }
        assert!(validate_runtime_capabilities(&[two_modes]).is_err());
        let mut free_draw = swat;
        free_draw.abilities[1].targets.clear();
        free_draw.abilities[1].effects = vec![Effect::DrawCards { amount: 1 }];
        assert!(validate_runtime_capabilities(&[free_draw]).is_err());
    }

    #[test]
    fn alt_cost_modal_instants_are_held_never_cast() {
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let held: Vec<_> = alt_cost_modal_instants()
            .into_iter()
            .map(|card| {
                assert!(!is_castable_card(&card), "{}", card.name);
                hand_card(&mut simulation, card)
            })
            .collect();
        add_green(&mut simulation, 10);
        while cast_next_permanent(&mut simulation).unwrap() {}
        for card in held {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
        }
        // No alternative cost is ever paid: nothing is exiled.
        assert!(simulation.state.cards_in(Zone::Exile).is_empty());
    }

    #[test]
    fn decks_with_alt_cost_modal_instants_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in alt_cost_modal_instants() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    #[test]
    fn decks_with_random_spells_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in random_spells() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    fn portal_key_forge() -> [CardDefinition; 3] {
        [
            crate::generated::belbes_portal::definition().clone(),
            crate::generated::moonsilver_key::definition().clone(),
            crate::generated::mystic_forge::definition().clone(),
        ]
    }

    #[test]
    fn portal_key_forge_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&portal_key_forge()).unwrap();
        let [portal, key, forge] = portal_key_forge();
        let mut cheap_portal = portal;
        cheap_portal.abilities[1].cost = Cost::Mana(vec![ManaSymbol::Generic(3)]);
        assert!(validate_runtime_capabilities(&[cheap_portal]).is_err());
        let mut kept_key = key;
        kept_key.abilities[0].cost = Cost::Composite(vec![
            Cost::Mana(vec![ManaSymbol::Generic(1)]),
            Cost::TapSource,
        ]);
        assert!(validate_runtime_capabilities(&[kept_key]).is_err());
        let mut no_look = forge;
        no_look.abilities.remove(0);
        assert!(validate_runtime_capabilities(&[no_look]).is_err());
    }

    #[test]
    fn portal_key_forge_are_cast_and_portal_and_forge_are_never_activated() {
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let [portal, key, forge] = portal_key_forge();
        assert!(is_castable_card(&key) && is_castable_card(&portal) && is_castable_card(&forge));
        let cast: Vec<_> = [portal, key, forge]
            .into_iter()
            .map(|card| hand_card(&mut simulation, card))
            .collect();
        // A creature card in hand gives Belbe's Portal something to put if it were used.
        let waiting = hand_card(&mut simulation, creature("Waiting Creature", 30));
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        add_green(&mut simulation, 11);
        while cast_next_permanent(&mut simulation).unwrap() {}
        for card in &cast {
            assert_eq!(simulation.state.zone_of(*card).unwrap(), Zone::Battlefield);
        }
        // Plenty of mana left, yet neither the put nor the exile is ever activated, and the
        // Key finds no legal card (the library's test Forests are not basic) so it is kept.
        add_green(&mut simulation, 10);
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        assert!(!activate_next_ability(&mut simulation).unwrap());
        for card in &cast {
            assert!(!simulation.state.object(*card).unwrap().tapped);
        }
        assert_eq!(
            simulation.state.zone_of(waiting).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
    }

    /// A Moonsilver Key board: the Key and `lands` untapped test Forests on the battlefield,
    /// and in the library a real basic Forest and Mountain plus the given artifacts.
    fn moonsilver_key_board(
        lands: usize,
        library_artifacts: Vec<CardDefinition>,
    ) -> (
        Simulation,
        CardInstanceId,
        [CardInstanceId; 2],
        Vec<CardInstanceId>,
    ) {
        let mut simulation = uprising_game(4);
        let key = register_battlefield(
            &mut simulation,
            crate::generated::moonsilver_key::definition().clone(),
        );
        for index in 0..lands {
            let mut land = forest();
            land.name = format!("Board Forest {index}");
            let land = register_battlefield(&mut simulation, land);
            untap_land_for_test(&mut simulation, land);
        }
        let library = Zone::Library(GOLDFISH_PLAYER);
        let basics = [
            register_zone(
                &mut simulation,
                crate::generated::forest::definition().clone(),
                GOLDFISH_PLAYER,
                library,
            ),
            register_zone(
                &mut simulation,
                crate::generated::mountain::definition().clone(),
                GOLDFISH_PLAYER,
                library,
            ),
        ];
        let artifacts = library_artifacts
            .into_iter()
            .map(|card| register_zone(&mut simulation, card, GOLDFISH_PLAYER, library))
            .collect();
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        (simulation, key, basics, artifacts)
    }

    #[test]
    fn moonsilver_key_fetches_the_needed_basic_for_an_unused_land_drop() {
        let (mut simulation, key, [forest_card, mountain_card], _) =
            moonsilver_key_board(3, vec![mana_rock("Library Rock", 2)]);
        // A red-heavy hand and no land in it: the Mountain is fetched, not the rock.
        let mut red_spell = mana_rock("Red spell", 3);
        red_spell.mana_cost = vec![ManaSymbol::Red, ManaSymbol::Red, ManaSymbol::Generic(5)];
        hand_card(&mut simulation, red_spell);
        let library_before = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .len();
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(mountain_card).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(forest_card).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(key).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .len(),
            library_before - 1
        );
        // Exactly one other land paid the {1}.
        let tapped = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| simulation.state.object(**card).unwrap().tapped)
            .count();
        assert_eq!(tapped, 1);
        // The fetched Mountain is then played as this turn's land.
        play_available_lands(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(mountain_card).unwrap(),
            Zone::Battlefield
        );
    }

    #[test]
    fn moonsilver_key_fetches_the_biggest_affordable_mana_artifact_when_lands_are_covered() {
        let (mut simulation, key, basics, artifacts) = moonsilver_key_board(
            3,
            vec![
                mana_rock("Small Rock", 1),
                mana_rock("Mid Rock", 3),
                mana_rock("Huge Rock", 4),
            ],
        );
        let mut land = forest();
        land.name = "Hand Forest".into();
        hand_card(&mut simulation, land);
        assert!(activate_next_ability(&mut simulation).unwrap());
        // Budget: the three other lands tap for 3, so the 4-drop is skipped.
        assert_eq!(
            simulation.state.zone_of(artifacts[1]).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        for card in [artifacts[0], artifacts[2], basics[0], basics[1]] {
            assert_eq!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Library(GOLDFISH_PLAYER)
            );
        }
        assert_eq!(
            simulation.state.zone_of(key).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn moonsilver_key_is_kept_without_a_useful_card_or_spare_mana() {
        // Land in hand and no affordable mana artifact: kept.
        let (mut simulation, key, _, _) = moonsilver_key_board(1, vec![mana_rock("Huge Rock", 4)]);
        let mut land = forest();
        land.name = "Hand Forest".into();
        hand_card(&mut simulation, land);
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(key).unwrap(), Zone::Battlefield);
        // No other mana source to pay {1}: kept even though a basic is wanted.
        let (mut simulation, key, _, _) = moonsilver_key_board(0, vec![]);
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(key).unwrap(), Zone::Battlefield);
        // Land drop already used but no land in hand: a basic for next turn.
        let (mut simulation, key, basics, _) = moonsilver_key_board(1, vec![]);
        simulation
            .state
            .player_mut(GOLDFISH_PLAYER)
            .unwrap()
            .land_plays_used = 1;
        assert!(activate_next_ability(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(key).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert!(basics.iter().any(|card| simulation.state.zone_of(*card).unwrap()
            == Zone::Hand(GOLDFISH_PLAYER)));
    }

    #[test]
    fn decks_with_portal_key_forge_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in portal_key_forge() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }
    fn flail_fanatic_vaultborn() -> [CardDefinition; 3] {
        [
            crate::generated::conquerors_flail::definition().clone(),
            crate::generated::fanatic_of_rhonas::definition().clone(),
            crate::generated::vaultborn_tyrant::definition().clone(),
        ]
    }

    #[test]
    fn flail_fanatic_vaultborn_preflight_accepts_only_exact_shapes() {
        validate_runtime_capabilities(&flail_fanatic_vaultborn()).unwrap();
        let [flail, fanatic, vaultborn] = flail_fanatic_vaultborn();
        let mut cheap_equip = flail;
        cheap_equip.abilities[2].cost = Cost::Mana(vec![ManaSymbol::Generic(1)]);
        assert!(validate_runtime_capabilities(&[cheap_equip]).is_err());
        let mut free_eternalize = fanatic;
        free_eternalize.abilities[2].cost = Cost::ExileSourceFromGraveyard;
        assert!(validate_runtime_capabilities(&[free_eternalize]).is_err());
        let mut no_trample = vaultborn;
        no_trample.abilities.remove(0);
        assert!(validate_runtime_capabilities(&[no_trample]).is_err());
    }

    #[test]
    fn flail_fanatic_and_vaultborn_are_all_cast() {
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, creature("Own Creature", 2));
        let mut cast = Vec::new();
        for card in flail_fanatic_vaultborn() {
            assert!(is_castable_card(&card), "{}", card.name);
            cast.push(hand_card(&mut simulation, card));
        }
        add_green(&mut simulation, 12);
        while cast_next_permanent(&mut simulation).unwrap() {}
        for card in cast {
            assert_eq!(simulation.state.zone_of(card).unwrap(), Zone::Battlefield);
        }
    }

    fn vaultborn() -> CardDefinition {
        crate::generated::vaultborn_tyrant::definition().clone()
    }

    #[test]
    fn vaultborn_gains_and_draws_for_itself_and_each_big_creature_entering() {
        // Cast: it triggers for itself (6 power).
        let mut simulation = uprising_game(5);
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        let tyrant = hand_card(&mut simulation, vaultborn());
        add_green(&mut simulation, 7);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(tyrant).unwrap(), Zone::Battlefield);
        assert!(simulation.ability_stack.is_empty());
        assert_eq!(simulation.cards_drawn, 1);
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life + 3
        );

        // Another creature with power 4 or greater triggers it; power 3 does not.
        for (power, expected) in [(4, 1), (3, 0)] {
            let mut simulation = uprising_game(5);
            register_battlefield(&mut simulation, vaultborn());
            let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
            hand_card(&mut simulation, big("Other", power));
            add_green(&mut simulation, 2);
            assert!(cast_next_permanent(&mut simulation).unwrap());
            assert_eq!(simulation.cards_drawn, expected, "power {power}");
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
                life + 3 * i32::try_from(expected).unwrap()
            );
        }

        // "This" triggers whatever its own power; an opponent's big creature never does.
        let mut weak = vaultborn();
        weak.power = 1;
        let mut simulation = uprising_game(5);
        let rival = register_battlefield(&mut simulation, big("Rival", 6));
        simulation.state.object_mut(rival).unwrap().controller = OPPONENTS[0];
        hand_card(&mut simulation, weak);
        add_green(&mut simulation, 7);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.cards_drawn, 1);

        // Two Tyrants entering together: each triggers for itself and for the other.
        let mut simulation = uprising_game(5);
        let first = hand_card(&mut simulation, vaultborn());
        let mut second = vaultborn();
        second.name = "Vaultborn Tyrant 2".into();
        let second = hand_card(&mut simulation, second);
        let before = battlefield_objects(&simulation).unwrap();
        for card in [first, second] {
            simulation.state.move_card(card, Zone::Battlefield).unwrap();
        }
        queue_entry_triggers(&mut simulation, &before).unwrap();
        assert_eq!(simulation.ability_stack.len(), 4);
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.cards_drawn, 4);
    }

    #[test]
    fn vaultborn_is_never_destroyed_by_the_disk_policy() {
        let mut simulation = activation_game(20);
        let disk = register_battlefield(&mut simulation, nevinyrrals_disk());
        simulation.state.set_tapped(disk, false).unwrap();
        register_battlefield(&mut simulation, forest());
        register_battlefield(&mut simulation, vaultborn());
        for index in 0..3 {
            register_zone(
                &mut simulation,
                mana_rock(&format!("Opposing {index}"), 2),
                OPPONENTS[0],
                Zone::Battlefield,
            );
        }
        // Without the Tyrant the wipe would fire (3 opposing > 2 own); with it, declined.
        let before = simulation.state.clone();
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert_eq!(simulation.state, before);
        assert!(has_dies_trigger(&vaultborn()));
        assert!(!has_dies_trigger(&garruk()));
    }

    #[test]
    fn fanatic_of_rhonas_taps_for_one_green_or_four_with_a_power_four_creature() {
        let [_, fanatic, _] = flail_fanatic_vaultborn();
        for (power, expected) in [(3u8, 1u32), (4, 4)] {
            let mut simulation = uprising_game(8);
            let fanatic = register_battlefield(&mut simulation, fanatic.clone());
            simulation.state.object_mut(fanatic).unwrap().summoning_sick = false;
            let mut big = creature("Big", 2);
            big.power = i32::from(power);
            register_battlefield(&mut simulation, big);
            let cost = vec![ManaSymbol::Green; 4];
            let plan = plan_mana_sources(&simulation, &cost, 0).unwrap();
            assert_eq!(plan.is_some(), expected == 4, "power {power}");
            // Mana really enters the pool through the goldfish's own execution path.
            let (source, ability) = plan_mana_sources(&simulation, &[ManaSymbol::Green], 0)
                .unwrap()
                .unwrap()
                .remove(0);
            assert_eq!(source, fanatic);
            assert!(pay_mana_activation_cost(&mut simulation, source, &ability.cost).unwrap());
            execute_mana_ability(&mut simulation, source, &ability, None).unwrap();
            assert_eq!(
                pool_total(&simulation.state, GOLDFISH_PLAYER).unwrap(),
                expected
            );
        }
    }

    fn flail_card() -> CardDefinition {
        crate::generated::conquerors_flail::definition().clone()
    }

    fn colored(name: &str, cost: Vec<ManaSymbol>, creature_card: bool) -> CardDefinition {
        let mut card = if creature_card {
            creature(name, 1)
        } else {
            mana_rock(name, 1)
        };
        card.mana_cost = cost;
        card
    }

    fn untapped_forests(simulation: &mut Simulation, count: usize) {
        for index in 0..count {
            let mut land = forest();
            land.name = format!("Pay Forest {index}");
            register_battlefield(simulation, land);
        }
    }

    #[test]
    fn flail_boosts_its_creature_by_the_colors_among_own_permanents() {
        let mut simulation = activation_game(20);
        let flail = register_battlefield(&mut simulation, flail_card());
        let bear = register_battlefield(
            &mut simulation,
            colored("Green Bear", vec![ManaSymbol::Green], true),
        );
        let other = register_battlefield(&mut simulation, creature("Other", 2));
        let base = dynamic_characteristics(&simulation, bear).unwrap().power;
        // Unattached: no boost.
        assert_eq!(
            colors_among_permanents(&simulation, GOLDFISH_PLAYER).unwrap(),
            1
        );
        simulation.state.attach(flail, bear).unwrap();
        let boosted = dynamic_characteristics(&simulation, bear).unwrap();
        assert_eq!(boosted.power, base + 1);
        assert_eq!(
            dynamic_characteristics(&simulation, other).unwrap().power,
            3
        );
        // A red-green permanent adds red once; a second green permanent adds nothing; an
        // opponent's blue permanent does not count.
        register_battlefield(
            &mut simulation,
            colored(
                "Gruul rock",
                vec![ManaSymbol::Red, ManaSymbol::Green],
                false,
            ),
        );
        register_battlefield(
            &mut simulation,
            colored("Green rock", vec![ManaSymbol::Green], false),
        );
        register_zone(
            &mut simulation,
            colored("Blue rock", vec![ManaSymbol::Blue], false),
            OPPONENTS[0],
            Zone::Battlefield,
        );
        let boosted = dynamic_characteristics(&simulation, bear).unwrap();
        assert_eq!(boosted.power, base + 2);
        assert_eq!(boosted.toughness, 3 + 2);
        // A red token's recorded color counts too.
        let token = simulation
            .state
            .create_token("Red Token", GOLDFISH_PLAYER)
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(token, mana_rock("Red Token", 0));
        simulation
            .token_colors
            .insert(token, vec![crate::ir::Color::White]);
        assert_eq!(
            dynamic_characteristics(&simulation, bear).unwrap().power,
            base + 3
        );
    }

    #[test]
    fn flail_equips_an_attack_ready_creature_once_before_combat() {
        let mut simulation = activation_game(20);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let flail = register_battlefield(&mut simulation, flail_card());
        let sick = register_battlefield(
            &mut simulation,
            colored("Sick Bear", vec![ManaSymbol::Green], true),
        );
        simulation.state.object_mut(sick).unwrap().summoning_sick = true;
        let ready = register_battlefield(
            &mut simulation,
            colored("Ready Bear", vec![ManaSymbol::Green], true),
        );
        simulation.state.object_mut(ready).unwrap().summoning_sick = false;
        untapped_forests(&mut simulation, 2);
        assert!(activate_equip(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.object(flail).unwrap().attached_to,
            Some(simulation.state.card(ready).unwrap().object_id)
        );
        assert_eq!(
            dynamic_characteristics(&simulation, ready).unwrap().power,
            3 + 1
        );
        // Already attached to a creature: never moved or re-equipped.
        untapped_forests(&mut simulation, 2);
        assert!(!activate_equip(&mut simulation).unwrap());
        simulation.state.validate_invariants().unwrap();

        // Only a summoning-sick creature: not before combat, but after it.
        let mut simulation = activation_game(20);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let flail = register_battlefield(&mut simulation, flail_card());
        let sick = register_battlefield(&mut simulation, creature("Sick", 1));
        simulation.state.object_mut(sick).unwrap().summoning_sick = true;
        untapped_forests(&mut simulation, 2);
        assert!(!activate_equip(&mut simulation).unwrap());
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        assert!(activate_equip(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.object(flail).unwrap().attached_to,
            Some(simulation.state.card(sick).unwrap().object_id)
        );

        // No mana or no creature: nothing happens.
        let mut simulation = activation_game(20);
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        register_battlefield(&mut simulation, flail_card());
        register_battlefield(&mut simulation, creature("Bear", 1));
        let before = simulation.state.clone();
        assert!(!activate_equip(&mut simulation).unwrap());
        assert_eq!(simulation.state, before);
        let mut simulation = activation_game(20);
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        register_battlefield(&mut simulation, flail_card());
        untapped_forests(&mut simulation, 2);
        assert!(!activate_equip(&mut simulation).unwrap());
    }

    #[test]
    fn flail_never_equips_a_temporary_creature_or_taps_an_attacker_before_combat() {
        // A crewed Vehicle is a creature only until end of turn: never a target.
        let mut simulation = activation_game(20);
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        register_battlefield(&mut simulation, flail_card());
        let mole = register_battlefield(
            &mut simulation,
            crate::generated::mole_module::definition().clone(),
        );
        simulation.state.object_mut(mole).unwrap().crewed = true;
        assert!(
            dynamic_characteristics(&simulation, mole)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        untapped_forests(&mut simulation, 2);
        assert!(!activate_equip(&mut simulation).unwrap());

        // Before combat, a plan that would tap an attacker (a creature with a mana ability)
        // is declined.
        let mut simulation = activation_game(20);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        register_battlefield(&mut simulation, flail_card());
        let mut dork = mana_rock("Dork", 1);
        dork.card_types = vec![CardType::Creature];
        dork.power = 2;
        dork.toughness = 2;
        let mut second = dork.clone();
        second.name = "Dork 2".into();
        for card in [dork, second] {
            let card = register_battlefield(&mut simulation, card);
            simulation.state.object_mut(card).unwrap().summoning_sick = false;
        }
        let before = simulation.state.clone();
        assert!(!activate_equip(&mut simulation).unwrap());
        assert_eq!(simulation.state, before);
    }

    #[test]
    fn flail_becomes_unattached_when_its_creature_leaves() {
        let mut simulation = activation_game(20);
        let flail = register_battlefield(&mut simulation, flail_card());
        let bear = register_battlefield(&mut simulation, creature("Bear", 1));
        simulation.state.attach(flail, bear).unwrap();
        simulation.state.move_card(bear, Zone::Exile).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.state.object(flail).unwrap().attached_to, None);
        assert_eq!(simulation.state.zone_of(flail).unwrap(), Zone::Battlefield);
    }

    fn rings_of_brighthearth() -> CardDefinition {
        crate::generated::rings_of_brighthearth::definition().clone()
    }

    /// A goldfish game with Rings of Brighthearth, one fetch land, `lands` matching lands in the
    /// library, `forests` untapped Forests, and an unaffordable commander.
    fn rings_fetch_game(lands: usize, forests: usize) -> (Simulation, CardInstanceId) {
        let mut simulation = prepare_game(
            &[commander_named("Commander", vec![ManaSymbol::Generic(9)])],
            0,
            71,
        )
        .unwrap();
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let fetch = fetches()[0].clone();
        for index in 0..lands {
            let mut land = fetch_test_land(&fetch);
            land.name = format!("Eligible {index}");
            register_zone(
                &mut simulation,
                land,
                GOLDFISH_PLAYER,
                Zone::Library(GOLDFISH_PLAYER),
            );
        }
        let fetch = register_battlefield(&mut simulation, fetch);
        register_battlefield(&mut simulation, rings_of_brighthearth());
        untapped_forests(&mut simulation, forests);
        (simulation, fetch)
    }

    fn eligible_on_battlefield(simulation: &Simulation) -> usize {
        simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| simulation.definitions[*card].name.starts_with("Eligible"))
            .count()
    }

    #[test]
    fn rings_copies_a_fetch_search_when_two_lands_remain_and_mana_is_spare() {
        let (mut simulation, fetch) = rings_fetch_game(2, 2);
        activate_available_searches(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(fetch).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(simulation.rings_copies, 1);
        assert_eq!(eligible_on_battlefield(&simulation), 2);
        assert!(simulation.ability_stack.is_empty());
        // The {2} was paid by the two Forests; the life was paid once.
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, 39);
        let tapped_forests = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| {
                simulation.definitions[*card].name.starts_with("Pay Forest")
                    && simulation.state.object(**card).unwrap().tapped
            })
            .count();
        assert_eq!(tapped_forests, 2);
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn rings_declines_useless_unpayable_or_costly_fetch_copies() {
        // One eligible land: the copy would leave the original with nothing to find.
        let (mut simulation, _) = rings_fetch_game(1, 2);
        activate_available_searches(&mut simulation).unwrap();
        assert_eq!(simulation.rings_copies, 0);
        assert_eq!(eligible_on_battlefield(&simulation), 1);
        // No mana for the {2}.
        let (mut simulation, _) = rings_fetch_game(2, 1);
        activate_available_searches(&mut simulation).unwrap();
        assert_eq!(simulation.rings_copies, 0);
        assert_eq!(eligible_on_battlefield(&simulation), 1);
        // Paying would make this turn's best castable card unaffordable.
        let (mut simulation, _) = rings_fetch_game(2, 2);
        hand_card(&mut simulation, creature("Bear", 2));
        activate_available_searches(&mut simulation).unwrap();
        assert_eq!(simulation.rings_copies, 0);
        assert_eq!(eligible_on_battlefield(&simulation), 1);
        // Without Rings nothing is copied.
        let (mut simulation, _) = rings_fetch_game(2, 2);
        let rings = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .copied()
            .find(|card| crate::ir::is_rings_of_brighthearth_card(&simulation.definitions[card]))
            .unwrap();
        simulation.state.move_card(rings, Zone::Exile).unwrap();
        activate_available_searches(&mut simulation).unwrap();
        assert_eq!(simulation.rings_copies, 0);
        assert_eq!(eligible_on_battlefield(&simulation), 1);
    }

    #[test]
    fn rings_copies_aggravated_assault_for_a_second_extra_combat() {
        let (mut simulation, _, attacker) = assault_board(2, 5);
        register_battlefield(&mut simulation, rings_of_brighthearth());
        assert!(is_castable_card(&rings_of_brighthearth()));
        simulation.state.set_tapped(attacker, true).unwrap();
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        assert!(activate_aggravated_assault(&mut simulation).unwrap());
        assert_eq!(simulation.rings_copies, 1);
        assert!(!simulation.state.object(attacker).unwrap().tapped);
        assert_eq!(simulation.state.turn.additional_combat_main_pairs, 2);

        // Only the Assault's own {3}{R}{R}: the copy is declined, one extra combat.
        let (mut simulation, _, _) = assault_board(2, 3);
        register_battlefield(&mut simulation, rings_of_brighthearth());
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        assert!(activate_aggravated_assault(&mut simulation).unwrap());
        assert_eq!(simulation.rings_copies, 0);
        assert_eq!(simulation.state.turn.additional_combat_main_pairs, 1);
    }

    #[test]
    fn decks_with_rings_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..4 {
            let mut rings = rings_of_brighthearth();
            rings.name = format!("Rings {index}");
            deck.push(rings);
            for (offset, mut fetch) in fetches().into_iter().enumerate() {
                fetch.name = format!("{} {index} {offset}", fetch.name);
                deck.push(fetch);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    fn commune() -> CardDefinition {
        crate::generated::commune_with_dinosaurs::definition().clone()
    }

    fn jeskas_will() -> CardDefinition {
        crate::generated::jeskas_will::definition().clone()
    }

    #[test]
    fn last_resort_spells_are_exact_and_never_ordinary_castables() {
        assert!(is_commune_with_dinosaurs(&commune()));
        assert!(is_last_resort_spell(&jeskas_will()));
        for card in [commune(), jeskas_will()] {
            assert!(!is_castable_card(&card), "{}", card.name);
            assert!(is_last_resort_spell(&card));
        }
        let mut changed = commune();
        changed.mana_cost = vec![ManaSymbol::Generic(1)];
        assert!(!is_last_resort_spell(&changed));
        assert!(is_dinosaur_card(&vaultborn()));
        assert!(!is_dinosaur_card(&creature("Bear", 2)));
        validate_runtime_capabilities(&[commune(), jeskas_will()]).unwrap();
    }

    #[test]
    fn commune_takes_a_land_without_one_in_hand_otherwise_the_best_dinosaur() {
        for (land_in_hand, expect_land) in [(false, true), (true, false)] {
            let mut simulation = uprising_game(3);
            transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
            let [rock, land, small, big, saga] = library_top_first(
                &mut simulation,
                vec![
                    mana_rock("Rock", 2),
                    forest(),
                    vaultborn(),
                    carnosaur_card(),
                    crate::generated::urzas_saga::definition().clone(),
                ],
            )
            .try_into()
            .unwrap();
            if land_in_hand {
                let mut hand_land = forest();
                hand_land.name = "Hand Forest".into();
                hand_card(&mut simulation, hand_land);
            }
            let spell = hand_card(&mut simulation, commune());
            untapped_forests(&mut simulation, 1);
            assert!(cast_last_resort_spell(&mut simulation).unwrap());
            assert_eq!(
                simulation.state.zone_of(spell).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
            // Vaultborn Tyrant (7) beats Trumpeting Carnosaur (6).
            let (taken, kept_small) = if expect_land {
                (land, big)
            } else {
                (small, land)
            };
            assert_eq!(
                simulation.state.zone_of(taken).unwrap(),
                Zone::Hand(GOLDFISH_PLAYER)
            );
            assert_eq!(
                simulation.state.zone_of(kept_small).unwrap(),
                Zone::Library(GOLDFISH_PLAYER)
            );
            // The rest go to the bottom in the order they were looked at; the three cards
            // below them are now on top.
            let library = simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER));
            assert_eq!(library.len(), 7);
            let expected: Vec<_> = [rock, land, small, big, saga]
                .into_iter()
                .filter(|card| *card != taken)
                .rev()
                .collect();
            assert_eq!(&library[..4], expected.as_slice());
        }
        // Never without its {G}.
        let mut simulation = uprising_game(5);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        hand_card(&mut simulation, commune());
        let before = simulation.state.clone();
        assert!(!cast_last_resort_spell(&mut simulation).unwrap());
        assert_eq!(simulation.state, before);
    }

    #[test]
    fn jeskas_will_exiles_three_playable_this_turn() {
        let mut simulation = uprising_game(2);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let exiled = library_top_first(
            &mut simulation,
            vec![
                forest(),
                mana_rock("Cheap rock", 1),
                mana_rock("Big rock", 9),
            ],
        );
        let spell = hand_card(&mut simulation, jeskas_will());
        for index in 0..3 {
            let mut land = mountain();
            land.name = format!("Pay Mountain {index}");
            register_battlefield(&mut simulation, land);
        }
        untapped_forests(&mut simulation, 1);
        assert!(cast_last_resort_spell(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(spell).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        // The first mode is never chosen: no mana is added.
        assert_eq!(pool_total(&simulation.state, GOLDFISH_PLAYER).unwrap(), 0);
        for card in &exiled {
            assert_eq!(simulation.state.zone_of(*card).unwrap(), Zone::Exile);
            assert!(
                simulation
                    .state
                    .may_play_from_exile(*card, GOLDFISH_PLAYER)
                    .unwrap()
            );
        }
        assert_eq!(library_size(&simulation), 2);
        // The main-phase loop then plays the land and the affordable rock from exile.
        main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
        assert_eq!(
            simulation.state.zone_of(exiled[0]).unwrap(),
            Zone::Battlefield
        );
        assert_eq!(
            simulation.state.zone_of(exiled[1]).unwrap(),
            Zone::Battlefield
        );
        assert_eq!(simulation.state.zone_of(exiled[2]).unwrap(), Zone::Exile);
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn last_resort_spells_wait_for_ordinary_casts_and_survive_cleanup_first() {
        // A castable creature is cast first; Commune only with the mana left over.
        let mut simulation = uprising_game(5);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let spell = hand_card(&mut simulation, commune());
        let bear = hand_card(&mut simulation, creature("Bear", 2));
        untapped_forests(&mut simulation, 2);
        main_phase(&mut simulation, Phase::PrecombatMain).unwrap();
        assert_eq!(simulation.state.zone_of(bear).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(spell).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        // Cleanup discards a held card before a last-resort spell.
        let mut simulation = uprising_game(5);
        let spell = hand_card(&mut simulation, commune());
        for index in 0..6 {
            hand_card(&mut simulation, creature(&format!("Filler {index}"), 2));
        }
        let held = hand_card(
            &mut simulation,
            crate::generated::burgeoning::definition().clone(),
        );
        cleanup_hand(&mut simulation).unwrap();
        assert_eq!(
            simulation.state.zone_of(held).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(spell).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn decks_with_last_resort_spells_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..4 {
            for mut card in [
                commune(),
                jeskas_will(),
                vaultborn(),
                carnosaur_card(),
                dracosaur(),
            ] {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 12).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 12).unwrap());
        }
    }

    #[test]
    fn decks_with_flail_fanatic_vaultborn_simulate_deterministically() {
        let mut deck = deterministic_deck();
        for index in 0..3 {
            for mut card in flail_fanatic_vaultborn() {
                card.name = format!("{} {index}", card.name);
                deck.push(card);
            }
        }
        validate_runtime_capabilities(&deck).unwrap();
        for seed in 1..=10 {
            let first = simulate(&deck, 0, seed, 10).unwrap();
            assert_eq!(first, simulate(&deck, 0, seed, 10).unwrap());
        }
    }

    fn mountain() -> CardDefinition {
        basic_land("Mountain", Subtype::Mountain, ManaSymbol::Red)
    }

    fn assault_board(red: usize, green: usize) -> (Simulation, CardInstanceId, CardInstanceId) {
        let mut simulation = uprising_game(8);
        let [assault, _, _] = phase_channel_aura_cards();
        let assault = register_battlefield(&mut simulation, assault);
        let attacker = register_battlefield(&mut simulation, creature("Attacker", 2));
        // Under the goldfish player's control since before this turn.
        simulation
            .state
            .object_mut(attacker)
            .unwrap()
            .summoning_sick = false;
        for index in 0..red {
            let mut land = mountain();
            land.name = format!("Mountain {index}");
            register_battlefield(&mut simulation, land);
        }
        for index in 0..green {
            let mut land = forest();
            land.name = format!("Forest {index}");
            register_battlefield(&mut simulation, land);
        }
        (simulation, assault, attacker)
    }

    #[test]
    fn aggravated_assault_untaps_attackers_and_adds_one_combat_per_postcombat_main() {
        let (mut simulation, _, attacker) = assault_board(2, 3);
        simulation.state.set_tapped(attacker, true).unwrap();
        // Never in a precombat main phase: untapping there only re-enables the regular combat.
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        assert!(!activate_aggravated_assault(&mut simulation).unwrap());
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        main_phase(&mut simulation, Phase::PostcombatMain).unwrap();
        assert!(!simulation.state.object(attacker).unwrap().tapped);
        assert_eq!(simulation.state.turn.additional_combat_main_pairs, 1);
        // {3}{R}{R} paid from the five lands; at most one activation per main phase.
        let lands_tapped = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| {
                simulation.definitions[*card]
                    .card_types
                    .contains(&CardType::Land)
                    && simulation.state.object(**card).unwrap().tapped
            })
            .count();
        assert_eq!(lands_tapped, 5);
        simulation.state.validate_invariants().unwrap();
    }

    #[test]
    fn aggravated_assault_declines_without_mana_or_a_creature_that_could_attack() {
        // Four lands: {3}{R}{R} is unpayable.
        let (mut simulation, _, attacker) = assault_board(2, 2);
        simulation.state.set_tapped(attacker, true).unwrap();
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        assert!(!activate_aggravated_assault(&mut simulation).unwrap());
        assert!(simulation.state.object(attacker).unwrap().tapped);
        // Enough mana, but the only creature is stunned: untapping it removes the counter
        // instead, so the additional combat would deal no damage.
        let (mut simulation, _, attacker) = assault_board(2, 3);
        simulation.state.set_tapped(attacker, true).unwrap();
        simulation
            .state
            .object_mut(attacker)
            .unwrap()
            .counters
            .insert("stun".into(), 1);
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        assert!(!activate_aggravated_assault(&mut simulation).unwrap());
        assert_eq!(simulation.state.turn.additional_combat_main_pairs, 0);
    }

    #[test]
    fn aggravated_assault_turn_plays_the_additional_combat_and_main_phase() {
        let (mut simulation, _, _) = assault_board(2, 3);
        let life_before: i32 = OPPONENTS
            .iter()
            .map(|opponent| simulation.state.player(*opponent).unwrap().life)
            .sum();
        play_turns(&mut simulation, 1).unwrap();
        let life_after: i32 = OPPONENTS
            .iter()
            .map(|opponent| simulation.state.player(*opponent).unwrap().life)
            .sum();
        // The 3/3 attacks in the regular combat and again in the additional one.
        assert_eq!(life_before - life_after, 6);
        assert_eq!(simulation.metrics.turns[0].attackers, 2);
        assert_eq!(simulation.metrics.turns[0].combat_damage, 6);
        assert_eq!(simulation.state.turn.additional_combat_main_pairs, 0);
        simulation.state.validate_invariants().unwrap();
    }

    fn the_one_ring() -> CardDefinition {
        crate::generated::the_one_ring::definition().clone()
    }

    fn controller_damage(simulation: &mut Simulation, amount: u16) {
        simulation.ability_stack.push(PendingAbility {
            controller: GOLDFISH_PLAYER,
            effects: vec![Effect::DealDamage {
                player: AffectedPlayer::Controller,
                amount,
            }],
            source: None,
            intervening_if: None,
        });
        resolve_pending_abilities(simulation).unwrap();
    }

    #[test]
    fn cast_one_ring_protects_from_damage_until_the_next_turn() {
        let mut simulation = uprising_game(8);
        let ring = hand_card(&mut simulation, the_one_ring());
        add_green(&mut simulation, 4);
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(ring).unwrap(), Zone::Battlefield);
        assert!(simulation.protected_until_next_turn);
        assert_eq!(simulation.resolving_cast, None);
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        controller_damage(&mut simulation, 2);
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
        // Life payments are not damage.
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life -= 1;
        // Protection ends as the goldfish player's next turn begins.
        finish_active_turn(&mut simulation).unwrap();
        while simulation.state.turn.active_player != GOLDFISH_PLAYER {
            finish_active_turn(&mut simulation).unwrap();
        }
        assert!(simulation.protected_until_next_turn);
        assert!(beginning_phase(&mut simulation).unwrap());
        assert!(!simulation.protected_until_next_turn);
        controller_damage(&mut simulation, 2);
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life - 3
        );
    }

    #[test]
    fn one_ring_put_without_casting_gives_no_protection() {
        let mut simulation = uprising_game(8);
        let ring = hand_card(&mut simulation, the_one_ring());
        let before = battlefield_objects(&simulation).unwrap();
        simulation
            .state
            .enter_battlefield(
                ring,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        queue_entry_triggers(&mut simulation, &before).unwrap();
        assert!(simulation.ability_stack.is_empty());
        assert!(!simulation.protected_until_next_turn);
    }

    #[test]
    fn one_ring_upkeep_loses_life_per_burden_counter_and_never_draws() {
        let mut simulation = uprising_game(8);
        let ring = register_battlefield(&mut simulation, the_one_ring());
        simulation.protected_until_next_turn = true;
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        run_step_triggers(&mut simulation, TriggerEvent::Upkeep).unwrap();
        assert_eq!(simulation.state.player(GOLDFISH_PLAYER).unwrap().life, life);
        simulation
            .state
            .object_mut(ring)
            .unwrap()
            .counters
            .insert("burden".into(), 2);
        // Life loss, not damage: protection doesn't stop it.
        run_step_triggers(&mut simulation, TriggerEvent::Upkeep).unwrap();
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life - 2
        );
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let library = library_size(&simulation);
        assert!(!activate_next_ability(&mut simulation).unwrap());
        assert!(!simulation.state.object(ring).unwrap().tapped);
        assert_eq!(library_size(&simulation), library);
    }

    fn mystic_forge() -> CardDefinition {
        crate::generated::mystic_forge::definition().clone()
    }

    fn library_top(simulation: &mut Simulation, card: CardDefinition) -> CardInstanceId {
        let card = register_zone(
            simulation,
            card,
            GOLDFISH_PLAYER,
            Zone::Library(GOLDFISH_PLAYER),
        );
        assert_eq!(
            simulation
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .last(),
            Some(&card)
        );
        card
    }

    fn burden(simulation: &Simulation, ring: CardInstanceId) -> u32 {
        simulation
            .state
            .object(ring)
            .unwrap()
            .counters
            .get("burden")
            .copied()
            .unwrap_or_default()
    }

    #[test]
    fn mystic_forge_casts_an_artifact_from_the_top_of_the_library_with_mana() {
        let mut simulation = uprising_game(8);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let top = library_top(&mut simulation, mana_rock("Top Rock", 2));
        add_green(&mut simulation, 2);
        // Without a Forge the top card is hidden and never playable.
        assert!(!playable_cards(&simulation).unwrap().contains(&top));
        assert!(!cast_next_permanent(&mut simulation).unwrap());
        let forge = register_battlefield(&mut simulation, mystic_forge());
        assert!(playable_cards(&simulation).unwrap().contains(&top));
        assert!(cast_next_permanent(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(top).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.metrics.forge_ring["forge-top-casts"], 1);
        // A Forge whose abilities were removed grants nothing.
        let next = library_top(&mut simulation, mana_rock("Next Rock", 0));
        simulation.state.set_abilities_removed(forge, true).unwrap();
        assert!(!playable_cards(&simulation).unwrap().contains(&next));
        simulation
            .state
            .set_abilities_removed(forge, false)
            .unwrap();
        assert!(playable_cards(&simulation).unwrap().contains(&next));
        // Lands and colored nonartifact cards on top are not castable from there.
        let land = library_top(&mut simulation, forest());
        assert!(!playable_cards(&simulation).unwrap().contains(&land));
        let mut green = creature("Green Bear", 2);
        green.mana_cost = vec![ManaSymbol::Green];
        let green = library_top(&mut simulation, green);
        assert!(!playable_cards(&simulation).unwrap().contains(&green));
        // Not on an opponent's turn (sorcery timing): the cast paths refuse it.
        let rock = library_top(&mut simulation, mana_rock("Late Rock", 0));
        finish_active_turn(&mut simulation).unwrap();
        assert!(!cast_coercive_portal(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(rock).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn mystic_forge_exiles_only_a_dead_top_card_for_one_life() {
        let mut simulation = uprising_game(8);
        let forge = register_battlefield(&mut simulation, mystic_forge());
        finish_active_turn(&mut simulation).unwrap();
        assert_ne!(simulation.state.turn.active_player, GOLDFISH_PLAYER);
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        // A land on top with fewer than two lands in hand is live: kept.
        let top = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .last()
            .copied()
            .unwrap();
        hand_card(&mut simulation, forest());
        assert!(!forge_ring::activate_forge_exile(&mut simulation).unwrap());
        hand_card(&mut simulation, forest());
        assert!(forge_ring::activate_forge_exile(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(top).unwrap(), Zone::Exile);
        assert!(tapped(&simulation, forge));
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life - 1
        );
        // Tapped: no second exile.
        assert!(!forge_ring::activate_forge_exile(&mut simulation).unwrap());
        // A castable artifact on top is never exiled.
        simulation.state.set_tapped(forge, false).unwrap();
        let rock = library_top(&mut simulation, mana_rock("Live Rock", 2));
        assert!(!forge_ring::activate_forge_exile(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(rock).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        // The life floor holds: no payment that leaves 10 or less.
        library_top(&mut simulation, forest());
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 11;
        assert!(!forge_ring::activate_forge_exile(&mut simulation).unwrap());
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 12;
        assert!(forge_ring::activate_forge_exile(&mut simulation).unwrap());
    }

    #[test]
    fn one_ring_draws_per_burden_counter_on_opponent_turns_within_life_and_library() {
        let mut simulation = uprising_game(30);
        let ring = register_battlefield(&mut simulation, the_one_ring());
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        // Never on the goldfish's own turn.
        assert!(!forge_ring::activate_ring_draw(&mut simulation).unwrap());
        assert!(!activate_next_ability(&mut simulation).unwrap());
        finish_active_turn(&mut simulation).unwrap();
        let hand =
            |simulation: &Simulation| simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        let (library, in_hand) = (library_size(&simulation), hand(&simulation));
        assert!(forge_ring::activate_ring_draw(&mut simulation).unwrap());
        assert_eq!(burden(&simulation, ring), 1);
        assert_eq!(hand(&simulation), in_hand + 1);
        assert!(!forge_ring::activate_ring_draw(&mut simulation).unwrap());
        simulation.state.set_tapped(ring, false).unwrap();
        assert!(forge_ring::activate_ring_draw(&mut simulation).unwrap());
        assert_eq!(burden(&simulation, ring), 2);
        assert_eq!(library_size(&simulation), library - 3);
        assert_eq!(simulation.metrics.forge_ring["ring-cards-drawn"], 3);
        assert_eq!(simulation.metrics.forge_ring["ring-draw-activations"], 2);
        // Life: burden 3 over three upkeeps from 19 life would leave 10: refused.
        simulation.state.set_tapped(ring, false).unwrap();
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 19;
        assert!(!forge_ring::activate_ring_draw(&mut simulation).unwrap());
        simulation.state.player_mut(GOLDFISH_PLAYER).unwrap().life = 20;
        // Library: 3 draws + 5 reserve + 1 nonland permanent (the Ring) = 9 cards needed.
        while library_size(&simulation) > 8 {
            draw_cards(&mut simulation, 1).unwrap();
        }
        assert!(!forge_ring::activate_ring_draw(&mut simulation).unwrap());
        library_top(&mut simulation, forest());
        assert!(forge_ring::activate_ring_draw(&mut simulation).unwrap());
        assert_eq!(burden(&simulation, ring), 3);
        assert_eq!(library_size(&simulation), 6);
    }

    #[test]
    fn unwinding_clock_lets_the_ring_draw_on_every_opponent_turn() {
        for with_clock in [false, true] {
            let mut simulation = prepare_game(&deterministic_deck(), 0, 47).unwrap();
            let ring = register_battlefield(&mut simulation, the_one_ring());
            if with_clock {
                register_battlefield(
                    &mut simulation,
                    crate::generated::unwinding_clock::definition().clone(),
                );
            }
            play_turns(&mut simulation, 1).unwrap();
            assert_eq!(simulation.state.turn.active_player, GOLDFISH_PLAYER);
            // The Ring (no Bello: never an attacker) is untapped through the goldfish's turn:
            // one draw without a Clock, one per opponent turn with it.
            assert_eq!(burden(&simulation, ring), if with_clock { 3 } else { 1 });
            assert_eq!(
                simulation.metrics.forge_ring["ring-cards-drawn"],
                if with_clock { 6 } else { 1 }
            );
            // The next upkeep loses one life per burden counter.
            let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
            assert!(beginning_phase(&mut simulation).unwrap());
            let lost = if with_clock { 3 } else { 1 };
            assert_eq!(
                simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
                life - lost
            );
            assert_eq!(
                simulation.metrics.forge_ring["ring-burden-life-lost"],
                lost as usize
            );
        }
    }

    fn immortal_sun() -> CardDefinition {
        crate::generated::the_immortal_sun::definition().clone()
    }

    #[test]
    fn immortal_sun_boosts_own_creatures_after_animation_and_reduces_spell_costs() {
        let mut simulation = uprising_game(8);
        let bear = register_battlefield(&mut simulation, creature("Bear", 2));
        let rock = register_battlefield(&mut simulation, mana_rock("Big Rock", 5));
        register_battlefield(&mut simulation, bello());
        let in_hand = hand_card(&mut simulation, creature("Two Drop", 2));
        let cost = |simulation: &Simulation| {
            simulation
                .state
                .casting_cost(
                    in_hand,
                    GOLDFISH_PLAYER,
                    &simulation.definitions,
                    &crate::game::CostReductionChoice::Maximum,
                )
                .unwrap()
                .symbols
        };
        assert_eq!(cost(&simulation), vec![ManaSymbol::Generic(2)]);
        let sun = register_battlefield(&mut simulation, immortal_sun());
        let power = |simulation: &Simulation, card| {
            let characteristics = dynamic_characteristics(simulation, card).unwrap();
            (characteristics.power, characteristics.toughness)
        };
        assert_eq!(power(&simulation, bear), (4, 4));
        // Bello's animation sets 4/4 (layer 7b); the anthem applies after it (layer 7c).
        assert_eq!(power(&simulation, rock), (5, 5));
        assert_eq!(power(&simulation, sun), (5, 5));
        assert_eq!(cost(&simulation), vec![ManaSymbol::Generic(1)]);
        // Not a creature on an opponent's turn: no boost.
        finish_active_turn(&mut simulation).unwrap();
        assert!(
            !dynamic_characteristics(&simulation, rock)
                .unwrap()
                .card_types
                .contains(&CardType::Creature)
        );
        assert_eq!(power(&simulation, rock), (0, 0));
    }

    #[test]
    fn immortal_sun_draws_an_additional_card_in_the_draw_step() {
        let mut simulation = uprising_game(8);
        register_battlefield(&mut simulation, immortal_sun());
        let hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        assert!(beginning_phase(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            hand + 2
        );
    }

    #[test]
    fn mulligan_land_count_counts_urzas_saga() {
        // Urza's Saga is played as a land since the Saga slice, so it counts.
        let mut simulation = uprising_game(0);
        let saga = crate::generated::urzas_saga::definition().clone();
        assert!(is_playable_land(&saga));
        hand_card(&mut simulation, saga);
        hand_card(&mut simulation, forest());
        let definitions: BTreeMap<_, _> = simulation
            .definitions
            .iter()
            .map(|(card, definition)| (card, definition.clone()))
            .collect();
        assert_eq!(count_lands_in_hand(&simulation.state, &definitions), 2);
    }

    #[test]
    fn bottoming_a_hand_of_only_playable_lands_bottoms_its_first_card() {
        let mut simulation = uprising_game(0);
        let first = hand_card(&mut simulation, forest());
        hand_card(&mut simulation, forest());
        let definitions: BTreeMap<_, _> = simulation
            .definitions
            .iter()
            .map(|(card, definition)| (card, definition.clone()))
            .collect();
        bottom_after_mulligan(&mut simulation.state, &definitions, 1).unwrap();
        assert_eq!(
            simulation.state.zone_of(first).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            1
        );
    }

    fn definitions_map(simulation: &Simulation) -> BTreeMap<CardInstanceId, CardDefinition> {
        simulation
            .definitions
            .iter()
            .map(|(card, definition)| (card, definition.clone()))
            .collect()
    }

    #[test]
    fn weak_opening_hand_is_two_lands_without_cheap_ramp_or_three_never_played_cards() {
        // Two lands and five non-ramp spells: weak; one cheap ramp card makes it keepable.
        let mut simulation = uprising_game(0);
        hand_card(&mut simulation, forest());
        hand_card(&mut simulation, forest());
        for index in 0..4 {
            hand_card(&mut simulation, creature(&format!("Beater {index}"), 3));
        }
        let big_rock = hand_card(&mut simulation, mana_rock("Big Rock", 3));
        assert!(!is_cheap_ramp(&simulation.definitions[&big_rock]).unwrap());
        assert!(is_weak_opening_hand(&simulation.state, &definitions_map(&simulation)).unwrap());
        let sol_ring = crate::generated::sol_ring::definition().clone();
        assert!(is_cheap_ramp(&sol_ring).unwrap());
        hand_card(&mut simulation, sol_ring);
        assert!(!is_weak_opening_hand(&simulation.state, &definitions_map(&simulation)).unwrap());

        // Three lands with three never-played cards (held artifact, sorcery, instant): weak;
        // with two of them it is kept.
        let mut simulation = uprising_game(0);
        for _ in 0..3 {
            hand_card(&mut simulation, forest());
        }
        hand_card(&mut simulation, creature("Beater", 3));
        let held = [
            crate::generated::coercive_portal::definition().clone(),
            crate::generated::gamble::definition().clone(),
        ];
        for card in held {
            assert!(is_never_played_card(&card));
            hand_card(&mut simulation, card);
        }
        assert!(!is_weak_opening_hand(&simulation.state, &definitions_map(&simulation)).unwrap());
        let abrade = crate::generated::abrade::definition().clone();
        assert!(is_never_played_card(&abrade));
        hand_card(&mut simulation, abrade);
        assert!(is_weak_opening_hand(&simulation.state, &definitions_map(&simulation)).unwrap());
        // Playable lands and castable spells are never "never played".
        assert!(!is_never_played_card(&forest()));
        assert!(!is_never_played_card(&creature("Beater", 3)));
        assert!(!is_never_played_card(
            crate::generated::urzas_saga::definition()
        ));
        assert!(!is_never_played_card(
            crate::generated::etali_primal_conqueror::definition()
        ));
    }

    #[test]
    fn selective_mulligans_reject_weak_hands_only_while_cheap() {
        // No cheap ramp anywhere: every two-land hand is weak.
        let mut deck = vec![commander_named(
            "Test Commander",
            vec![ManaSymbol::Generic(2), ManaSymbol::Green],
        )];
        for index in 0..38 {
            deck.push(basic_land(
                &format!("Forest {index}"),
                Subtype::Forest,
                ManaSymbol::Green,
            ));
        }
        for index in 0..61 {
            deck.push(creature(&format!("Beater {index}"), 3));
        }
        let mut late_two_land = false;
        for seed in 1..400 {
            let simulation = prepare_game(&deck, 0, seed).unwrap();
            let lands = count_lands_in_hand(&simulation.state, &definitions_map(&simulation));
            assert!((2..=5).contains(&lands), "seed {seed}: {lands} lands kept");
            if simulation.mulligans_taken < SELECTIVE_MULLIGANS {
                assert_ne!(lands, 2, "seed {seed}: weak hand kept on a cheap mulligan");
            } else if lands == 2 {
                late_two_land = true;
            }
        }
        assert!(
            late_two_land,
            "a two-land hand is kept once mulligans cost cards"
        );
    }

    #[test]
    fn bottoming_prefers_a_never_played_card() {
        let mut simulation = uprising_game(0);
        hand_card(&mut simulation, creature("Beater", 3));
        for _ in 0..3 {
            hand_card(&mut simulation, forest());
        }
        let gamble = hand_card(
            &mut simulation,
            crate::generated::gamble::definition().clone(),
        );
        let definitions = definitions_map(&simulation);
        bottom_after_mulligan(&mut simulation.state, &definitions, 1).unwrap();
        assert_eq!(
            simulation.state.zone_of(gamble).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            4
        );
    }

    // ---- Opponent predictor: Coercive Portal's will-of-the-council vote ----

    fn coercive_portal() -> CardDefinition {
        crate::generated::coercive_portal::definition().clone()
    }

    /// Bello (cast once, so recasting costs {1}{R}{G} + {2}) on the battlefield with a
    /// Coercive Portal and six basic lands, during the goldfish's upkeep.
    fn portal_board(seed: u64) -> (Simulation, CardInstanceId) {
        let mut deck = deterministic_deck();
        deck[0] = bello();
        let mut simulation = prepare_game(&deck, 0, seed).unwrap();
        let commander = simulation.commander;
        simulation
            .state
            .cast_commander(commander, GOLDFISH_PLAYER)
            .unwrap();
        simulation
            .state
            .enter_battlefield(
                commander,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        for _ in 0..3 {
            register_battlefield(&mut simulation, forest());
            register_battlefield(&mut simulation, mountain());
        }
        let portal = register_battlefield(&mut simulation, coercive_portal());
        // Everything has been on the battlefield since an earlier turn.
        simulation
            .state
            .object_mut(commander)
            .unwrap()
            .summoning_sick = false;
        transition_to(&mut simulation, Phase::Beginning, Step::Upkeep).unwrap();
        (simulation, portal)
    }

    /// Three mana value 5 artifacts: Bello makes them indestructible hasty 4/4s on the
    /// goldfish's turn, so carnage leaves them (as noncreature artifacts until Bello returns).
    fn add_indestructible_relics(simulation: &mut Simulation) -> Vec<CardInstanceId> {
        (0..3)
            .map(|index| register_battlefield(simulation, mana_rock(&format!("Relic {index}"), 5)))
            .collect()
    }

    /// Three mana value 5 non-artifact 3/3 creatures: Bello does not animate them, so carnage
    /// destroys them.
    fn add_fragile_creatures(simulation: &mut Simulation) -> Vec<CardInstanceId> {
        (0..3)
            .map(|index| {
                let beast =
                    register_battlefield(simulation, creature(&format!("Beast {index}"), 5));
                simulation.state.object_mut(beast).unwrap().summoning_sick = false;
                beast
            })
            .collect()
    }

    /// Give every opponent four 3/3 creatures and a mana value 3 mana rock.
    fn add_opponent_boards(simulation: &mut Simulation) -> Vec<CardInstanceId> {
        let mut cards = Vec::new();
        for opponent in OPPONENTS {
            for index in 0..4 {
                cards.push(register_zone(
                    simulation,
                    creature(&format!("Opposing bear {index}"), 3),
                    opponent,
                    Zone::Battlefield,
                ));
            }
            cards.push(register_zone(
                simulation,
                mana_rock("Opposing rock", 3),
                opponent,
                Zone::Battlefield,
            ));
        }
        cards
    }

    fn opponent_votes(votes: &[opponent::PortalVote]) -> Vec<bool> {
        votes
            .iter()
            .filter(|vote| vote.player != GOLDFISH_PLAYER)
            .map(|vote| vote.carnage)
            .collect()
    }

    #[test]
    fn predictor_votes_homage_against_indestructible_board_with_easy_bello_recast() {
        // Carnage would kill only Bello (recast for 5 of the 6 lands, the relics then hasty
        // 4/4s again) and the Portal, but it would cost every opponent its own board.
        let (mut simulation, portal) = portal_board(71);
        add_indestructible_relics(&mut simulation);
        add_opponent_boards(&mut simulation);
        let votes = opponent::predict_portal_votes(&simulation, portal).unwrap();
        assert_eq!(votes.len(), 4);
        assert_eq!(votes[0].player, GOLDFISH_PLAYER);
        // The goldfish itself would gladly trade Bello's tempo and the Portal for three
        // opposing boards, but it is outvoted 3-1.
        assert!(votes[0].carnage);
        assert_eq!(opponent_votes(&votes), vec![false, false, false]);
        assert!(!opponent::carnage_wins(&votes));
    }

    #[test]
    fn predictor_votes_carnage_when_the_goldfish_board_is_fragile() {
        // Same opponent boards, but carnage now wipes three 3/3s the goldfish can't recast.
        let (mut simulation, portal) = portal_board(71);
        add_fragile_creatures(&mut simulation);
        add_opponent_boards(&mut simulation);
        let votes = opponent::predict_portal_votes(&simulation, portal).unwrap();
        assert_eq!(opponent_votes(&votes), vec![true, true, true]);
        assert!(opponent::carnage_wins(&votes));
    }

    #[test]
    fn predictor_passive_opponents_vote_carnage_even_against_indestructible_board() {
        // Goldfish opponents have no permanents, so carnage costs them nothing and still
        // removes Bello's tempo and the Portal: carnage is their strictly better vote.
        let (mut simulation, portal) = portal_board(71);
        add_indestructible_relics(&mut simulation);
        let homage = opponent::portal_outcome_state(&simulation, portal, false).unwrap();
        let carnage = opponent::portal_outcome_state(&simulation, portal, true).unwrap();
        assert!(
            opponent::player_value(&carnage, GOLDFISH_PLAYER).unwrap()
                < opponent::player_value(&homage, GOLDFISH_PLAYER).unwrap()
        );
        let votes = opponent::predict_portal_votes(&simulation, portal).unwrap();
        assert!(!votes[0].carnage);
        assert_eq!(opponent_votes(&votes), vec![true, true, true]);
        assert!(opponent::carnage_wins(&votes));
    }

    #[test]
    fn predictor_tie_with_one_opponent_left_is_homage() {
        let (mut simulation, portal) = portal_board(71);
        add_fragile_creatures(&mut simulation);
        for opponent in [OPPONENTS[1], OPPONENTS[2]] {
            simulation.living_opponents.remove(&opponent);
            simulation.state.player_mut(opponent).unwrap().eliminated = true;
        }
        let votes = opponent::predict_portal_votes(&simulation, portal).unwrap();
        assert_eq!(
            votes
                .iter()
                .map(|vote| (vote.player, vote.carnage))
                .collect::<Vec<_>>(),
            vec![(GOLDFISH_PLAYER, false), (OPPONENTS[0], true)]
        );
        // 1-1 is a tie, and a tie is homage.
        assert!(!opponent::carnage_wins(&votes));
    }

    #[test]
    fn portal_carnage_keeps_indestructible_and_lands_and_returns_bello() {
        let (mut simulation, portal) = portal_board(71);
        let relics = add_indestructible_relics(&mut simulation);
        let rock = register_battlefield(&mut simulation, mana_rock("Small rock", 2));
        let opposing = add_opponent_boards(&mut simulation);
        let lands: Vec<CardInstanceId> = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .copied()
            .filter(|card| simulation.definitions[card].card_types == [CardType::Land])
            .collect();
        opponent::apply_portal_outcome(&mut simulation, portal, true).unwrap();
        assert_eq!(
            simulation.state.zone_of(portal).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(simulation.commander).unwrap(),
            Zone::Command(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(rock).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        for relic in relics {
            assert_eq!(simulation.state.zone_of(relic).unwrap(), Zone::Battlefield);
        }
        for land in lands {
            assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Battlefield);
        }
        for card in opposing {
            assert!(matches!(
                simulation.state.zone_of(card).unwrap(),
                Zone::Graveyard(_)
            ));
        }
        // Bello can be recast for {1}{R}{G} + {2} tax from the six lands.
        assert_eq!(simulation.state.commander_tax(simulation.commander), Ok(2));
    }

    #[test]
    fn portal_carnage_runs_vaultborn_tyrant_dies_trigger() {
        let (mut simulation, portal) = portal_board(71);
        let tyrant = register_battlefield(&mut simulation, vaultborn());
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        let hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        let outcome = opponent::portal_outcome_state(&simulation, portal, true).unwrap();
        assert_eq!(
            outcome.state.zone_of(tyrant).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        let copies: Vec<CardInstanceId> = outcome
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .copied()
            .filter(|card| crate::ir::is_vaultborn_tyrant_token_copy(&outcome.definitions[card]))
            .collect();
        assert_eq!(copies.len(), 1);
        assert!(outcome.state.is_token(copies[0]));
        // The copy is a power-6 creature entering: its own trigger gains 3 and draws.
        assert_eq!(
            outcome.state.player(GOLDFISH_PLAYER).unwrap().life,
            life + 3
        );
        assert_eq!(
            outcome.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            hand + 1
        );
    }

    #[test]
    fn portal_upkeep_vote_resolves_through_predictor() {
        let (mut simulation, portal) = portal_board(71);
        let beasts = add_fragile_creatures(&mut simulation);
        run_step_triggers(&mut simulation, TriggerEvent::Upkeep).unwrap();
        assert_eq!(simulation.metrics.portal_carnage, 1);
        assert_eq!(simulation.metrics.portal_homage, 0);
        assert_eq!(
            simulation.state.zone_of(portal).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        for beast in beasts {
            assert_eq!(
                simulation.state.zone_of(beast).unwrap(),
                Zone::Graveyard(GOLDFISH_PLAYER)
            );
        }

        // With one opponent left the tie is homage: the Portal stays and draws.
        let (mut simulation, portal) = portal_board(71);
        for opponent in [OPPONENTS[1], OPPONENTS[2]] {
            simulation.living_opponents.remove(&opponent);
            simulation.state.player_mut(opponent).unwrap().eliminated = true;
        }
        let hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        run_step_triggers(&mut simulation, TriggerEvent::Upkeep).unwrap();
        assert_eq!(simulation.metrics.portal_homage, 1);
        assert_eq!(simulation.state.zone_of(portal).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            hand + 1
        );
    }

    /// Bello and three relics on the battlefield, six lands, Coercive Portal in hand, in a
    /// main phase of the goldfish's turn.
    fn portal_cast_board(phase: Phase) -> (Simulation, CardInstanceId) {
        let (mut simulation, portal) = portal_board(71);
        simulation
            .state
            .move_card(portal, Zone::Hand(GOLDFISH_PLAYER))
            .unwrap();
        add_indestructible_relics(&mut simulation);
        transition_to(&mut simulation, phase, Step::Main).unwrap();
        (simulation, portal)
    }

    #[test]
    fn portal_is_held_when_carnage_is_predicted() {
        let (mut simulation, portal) = portal_cast_board(Phase::PostcombatMain);
        assert!(!cast_coercive_portal(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(portal).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn portal_is_cast_when_homage_is_certain() {
        let (mut simulation, portal) = portal_cast_board(Phase::PostcombatMain);
        for opponent in [OPPONENTS[1], OPPONENTS[2]] {
            simulation.living_opponents.remove(&opponent);
            simulation.state.player_mut(opponent).unwrap().eliminated = true;
        }
        assert!(cast_coercive_portal(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(portal).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.metrics.portal_casts, 1);
    }

    #[test]
    fn portal_is_cast_for_a_lethal_attack_despite_predicted_carnage() {
        // The relics deal 12; the opponents need 4 + 4 + 8 = 16: the hasty Portal's 4 is lethal.
        let (mut simulation, portal) = portal_cast_board(Phase::PrecombatMain);
        for (opponent, life) in OPPONENTS.into_iter().zip([4, 4, 8]) {
            simulation.state.player_mut(opponent).unwrap().life = life;
        }
        assert!(!attack_would_be_lethal(&simulation).unwrap());
        assert!(cast_coercive_portal(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(portal).unwrap(), Zone::Battlefield);
        assert!(attack_would_be_lethal(&simulation).unwrap());
    }

    fn saga_card() -> CardDefinition {
        crate::generated::urzas_saga::definition().clone()
    }

    fn etali_card() -> CardDefinition {
        crate::generated::etali_primal_conqueror::definition().clone()
    }

    fn sol_ring_card() -> CardDefinition {
        crate::generated::sol_ring::definition().clone()
    }

    fn lore_count(simulation: &Simulation, card: CardInstanceId) -> u32 {
        simulation
            .state
            .object(card)
            .unwrap()
            .counters
            .get("lore")
            .copied()
            .unwrap_or_default()
    }

    fn constructs(simulation: &Simulation) -> Vec<CardInstanceId> {
        simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .copied()
            .filter(|card| simulation.definitions[card].name == "Construct Token")
            .collect()
    }

    #[test]
    fn urzas_saga_counts_lore_makes_constructs_tutors_and_is_sacrificed() {
        validate_runtime_capabilities(&[saga_card()]).unwrap();
        let mut simulation = uprising_game(0);
        let [key, sol, petal] = library_top_first(
            &mut simulation,
            vec![
                crate::generated::voltaic_key::definition().clone(),
                sol_ring_card(),
                crate::generated::lotus_petal::definition().clone(),
            ],
        )
        .try_into()
        .unwrap();
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let saga = hand_card(&mut simulation, saga_card());
        assert!(is_playable_land(&simulation.definitions[&saga]));
        play_available_lands(&mut simulation).unwrap();
        // Chapter I: one lore counter and "{T}: Add {C}".
        assert_eq!(simulation.state.zone_of(saga).unwrap(), Zone::Battlefield);
        assert_eq!(lore_count(&simulation, saga), 1);
        assert!(
            battlefield_mana_abilities(&simulation, saga)
                .unwrap()
                .contains(&crate::ir::urzas_saga_mana_ability())
        );
        // Chapter II (next precombat main): the Construct ability, used with leftover mana
        // postcombat only.
        etali_saga::add_precombat_lore(&mut simulation).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(lore_count(&simulation, saga), 2);
        add_green(&mut simulation, 2);
        assert!(!etali_saga::activate_saga_construct(&mut simulation).unwrap());
        transition_to(&mut simulation, Phase::PostcombatMain, Step::Main).unwrap();
        add_green(&mut simulation, 2);
        assert!(etali_saga::activate_saga_construct(&mut simulation).unwrap());
        assert!(simulation.state.object(saga).unwrap().tapped);
        let [construct] = constructs(&simulation).try_into().unwrap();
        // 0/0 plus one per artifact: the Construct itself.
        assert_eq!(
            dynamic_characteristics(&simulation, construct)
                .unwrap()
                .power,
            1
        );
        // Chapter III with no other mana: the Saga floats its {C} in response, then the
        // search puts Sol Ring (the best renewable source) onto the battlefield and the Saga
        // is sacrificed.
        simulation.state.set_tapped(saga, false).unwrap();
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        etali_saga::add_precombat_lore(&mut simulation).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.state.zone_of(sol).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(key).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(petal).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(saga).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(pool_total(&simulation.state, GOLDFISH_PLAYER).unwrap(), 1);
        assert_eq!(simulation.metrics.etali_saga["saga_float_response"], 1);
        assert_eq!(
            dynamic_characteristics(&simulation, construct)
                .unwrap()
                .power,
            2
        );
        // The lost object keeps no gained ability.
        assert!(
            etali_saga::gained_mana_abilities(&simulation, saga)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn urzas_saga_chapter_three_response_makes_a_construct_when_the_mana_is_spare() {
        let mut simulation = uprising_game(0);
        library_top_first(&mut simulation, vec![sol_ring_card()]);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let saga = hand_card(&mut simulation, saga_card());
        play_available_lands(&mut simulation).unwrap();
        etali_saga::add_precombat_lore(&mut simulation).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        // {2} floating and nothing to cast: the response makes a Construct.
        add_green(&mut simulation, 2);
        etali_saga::add_precombat_lore(&mut simulation).unwrap();
        resolve_pending_abilities(&mut simulation).unwrap();
        assert_eq!(simulation.metrics.etali_saga["saga_construct_response"], 1);
        let [construct] = constructs(&simulation).try_into().unwrap();
        assert_eq!(
            simulation.state.zone_of(saga).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        // Construct + the fetched Sol Ring.
        assert_eq!(
            dynamic_characteristics(&simulation, construct)
                .unwrap()
                .power,
            2
        );
    }

    fn sarkhan_card() -> CardDefinition {
        crate::generated::sarkhan_unbroken::definition().clone()
    }

    /// Sarkhan Unbroken owned by an opponent (as an Etali hit is), entered under the goldfish's
    /// control in its precombat main phase.
    fn goldfish_sarkhan(simulation: &mut Simulation) -> CardInstanceId {
        let sarkhan = register_zone(simulation, sarkhan_card(), OPPONENTS[0], Zone::Exile);
        simulation.state.move_card(sarkhan, Zone::Stack).unwrap();
        simulation.state.object_mut(sarkhan).unwrap().controller = GOLDFISH_PLAYER;
        simulation
            .state
            .enter_battlefield(
                sarkhan,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        sarkhan
    }

    fn loyalty_of(simulation: &Simulation, card: CardInstanceId) -> u32 {
        simulation
            .state
            .object(card)
            .unwrap()
            .counters
            .get("loyalty")
            .copied()
            .unwrap_or_default()
    }

    fn dragon_tokens(simulation: &Simulation) -> usize {
        simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| simulation.definitions[*card].name == "Dragon Token")
            .count()
    }

    #[test]
    fn planeswalker_predictor_picks_the_dragon_then_the_card_and_keeps_sarkhan_alive() {
        validate_runtime_capabilities(&[sarkhan_card()]).unwrap();
        let mut simulation = uprising_game(3);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let sarkhan = goldfish_sarkhan(&mut simulation);
        assert_eq!(loyalty_of(&simulation, sarkhan), 4);
        // At 4 loyalty the -2's 4/4 flier (4 next turn) beats the +1's card (3).
        assert!(planeswalker::activate_planeswalkers(&mut simulation).unwrap());
        assert_eq!(loyalty_of(&simulation, sarkhan), 2);
        assert_eq!(dragon_tokens(&simulation), 1);
        // One loyalty ability per planeswalker per turn.
        assert!(!planeswalker::activate_planeswalkers(&mut simulation).unwrap());
        // Next goldfish turn: a -2 would leave 0 loyalty and lose Sarkhan, so the +1.
        simulation.state.turn.number += 4;
        let hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        assert!(planeswalker::activate_planeswalkers(&mut simulation).unwrap());
        assert_eq!(loyalty_of(&simulation, sarkhan), 3);
        assert_eq!(dragon_tokens(&simulation), 1);
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            hand + 1
        );
        assert_eq!(pool_total(&simulation.state, GOLDFISH_PLAYER).unwrap(), 1);
        assert_eq!(simulation.metrics.etali_saga["planeswalker_minus_two"], 1);
        assert_eq!(simulation.metrics.etali_saga["planeswalker_plus_one"], 1);
        // Never on an opponent's turn or outside a main phase.
        simulation.state.turn.number += 4;
        transition_to(&mut simulation, Phase::Combat, Step::BeginCombat).unwrap();
        assert!(!planeswalker::activate_planeswalkers(&mut simulation).unwrap());
    }

    #[test]
    fn planeswalker_loyalty_abilities_are_forbidden_by_the_immortal_sun() {
        let mut simulation = uprising_game(3);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let sarkhan = goldfish_sarkhan(&mut simulation);
        let sun = register_zone(
            &mut simulation,
            crate::generated::the_immortal_sun::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        simulation
            .state
            .enter_battlefield(
                sun,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        assert!(!planeswalker::activate_planeswalkers(&mut simulation).unwrap());
        assert_eq!(loyalty_of(&simulation, sarkhan), 4);
    }

    #[test]
    fn planeswalker_minus_eight_puts_every_dragon_and_sarkhan_dies() {
        let mut simulation = uprising_game(2);
        let mut dragon = forest();
        dragon.name = "Library Dragon".into();
        dragon.card_types = vec![CardType::Creature];
        dragon.subtypes = vec![Subtype::Named("DRAGON".into())];
        dragon.abilities.clear();
        dragon.mana_cost = vec![ManaSymbol::Generic(6)];
        dragon.power = 5;
        dragon.toughness = 5;
        let dragons: Vec<_> = (0..2)
            .map(|_| {
                register_zone(
                    &mut simulation,
                    dragon.clone(),
                    GOLDFISH_PLAYER,
                    Zone::Library(GOLDFISH_PLAYER),
                )
            })
            .collect();
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let sarkhan = goldfish_sarkhan(&mut simulation);
        simulation
            .state
            .object_mut(sarkhan)
            .unwrap()
            .counters
            .insert("loyalty".into(), 8);
        // Two 5/5s (10 next turn) outweigh a Dragon token and Sarkhan's own value.
        assert!(planeswalker::activate_planeswalkers(&mut simulation).unwrap());
        for dragon in dragons {
            assert_eq!(simulation.state.zone_of(dragon).unwrap(), Zone::Battlefield);
        }
        assert_eq!(
            simulation.state.zone_of(sarkhan).unwrap(),
            Zone::Graveyard(OPPONENTS[0])
        );
        assert_eq!(simulation.metrics.etali_saga["planeswalker_minus_eight"], 1);
        assert_eq!(simulation.metrics.etali_saga["planeswalker_died"], 1);
    }

    fn etali_enters(simulation: &mut Simulation) -> CardInstanceId {
        let etali = hand_card(simulation, etali_card());
        let before = battlefield_objects(simulation).unwrap();
        simulation
            .state
            .enter_battlefield(
                etali,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        queue_entry_triggers(simulation, &before).unwrap();
        resolve_pending_abilities(simulation).unwrap();
        etali
    }

    #[test]
    fn etali_exiles_until_nonland_from_every_library_and_casts_supported_hits_free() {
        validate_runtime_capabilities(&[etali_card()]).unwrap();
        let mut simulation = uprising_game(0);
        let [land, ring, below] =
            library_top_first(&mut simulation, vec![forest(), sol_ring_card(), forest()])
                .try_into()
                .unwrap();
        // The opponents took two turns (7 + 2 cards drawn each).
        for opponent in OPPONENTS {
            etali_saga::opponent_draws(&mut simulation, opponent, 2);
        }
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        etali_enters(&mut simulation);
        assert_eq!(simulation.state.zone_of(land).unwrap(), Zone::Exile);
        assert_eq!(simulation.state.zone_of(ring).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(below).unwrap(),
            Zone::Library(GOLDFISH_PLAYER)
        );
        assert_eq!(simulation.metrics.etali_saga["etali_own_free_casts"], 1);
        // Each opponent exiled from position 9 down to its first nonland card.
        assert_eq!(simulation.opponent_libraries.len(), 3);
        for (index, library) in simulation.opponent_libraries.iter().enumerate() {
            let profile = &etali_saga::OPPONENT_PROFILES[index];
            assert!(library.position > 9);
            let exiled = &library.order[9..library.position];
            let (last, lands) = exiled.split_last().unwrap();
            assert!(!profile.library[usize::from(*last)].land);
            assert!(
                lands
                    .iter()
                    .all(|card| profile.library[usize::from(*card)].land)
            );
        }
        // Opponent cards cast for free are owned by the opponent, controlled by the goldfish,
        // and leave the game with their owner.
        let stolen: Vec<CardInstanceId> = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .copied()
            .filter(|card| simulation.state.card(*card).unwrap().owner != GOLDFISH_PLAYER)
            .collect();
        assert_eq!(
            stolen.len(),
            simulation
                .metrics
                .etali_saga
                .get("etali_opponent_free_casts")
                .copied()
                .unwrap_or_default()
        );
        for card in &stolen {
            let owner = simulation.state.card(*card).unwrap().owner;
            assert_eq!(
                simulation.state.object(*card).unwrap().controller,
                GOLDFISH_PLAYER
            );
            simulation.state.player_mut(owner).unwrap().eliminated = true;
            simulation.living_opponents.remove(&owner);
        }
        etali_saga::remove_cards_of_eliminated_owners(&mut simulation).unwrap();
        for card in &stolen {
            assert_eq!(simulation.state.zone_of(*card).unwrap(), Zone::Exile);
        }
    }

    #[test]
    fn free_demonic_tutor_puts_its_pick_into_hand_and_goes_to_the_graveyard() {
        let tutor_card = crate::generated::demonic_tutor::definition().clone();
        validate_runtime_capabilities(std::slice::from_ref(&tutor_card)).unwrap();
        let mut simulation = uprising_game(0);
        let library = library_top_first(&mut simulation, vec![forest(), sol_ring_card(), forest()]);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let hand_before = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        let library_before = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .len();
        let pick = random_spells::choose_free_tutor_target(&simulation)
            .unwrap()
            .unwrap();
        assert!(library.contains(&pick));
        let tutor = hand_card(&mut simulation, tutor_card.clone());
        simulation.state.move_card(tutor, Zone::Stack).unwrap();
        random_spells::resolve_free_tutor(&mut simulation, tutor).unwrap();
        assert_eq!(
            simulation.state.zone_of(pick).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(tutor).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            hand_before + 1
        );
        assert_eq!(
            simulation
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .len(),
            library_before - 1
        );
        assert_eq!(simulation.metrics.etali_saga["etali_free_tutors"], 1);
        // An empty library: nothing is found, the tutor still resolves.
        for card in simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation.state.move_card(card, Zone::Exile).unwrap();
        }
        let second = hand_card(&mut simulation, tutor_card);
        simulation.state.move_card(second, Zone::Stack).unwrap();
        random_spells::resolve_free_tutor(&mut simulation, second).unwrap();
        assert_eq!(
            simulation.state.zone_of(second).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            hand_before + 1
        );
    }

    #[test]
    fn opponent_libraries_are_seed_pure_and_skip_eliminated_opponents() {
        let order = |extra_shuffles: usize, eliminate: bool| {
            let mut simulation = uprising_game(1);
            for _ in 0..extra_shuffles {
                simulation.state.shuffle_library(GOLDFISH_PLAYER).unwrap();
            }
            if eliminate {
                simulation
                    .state
                    .player_mut(OPPONENTS[1])
                    .unwrap()
                    .eliminated = true;
                simulation.living_opponents.remove(&OPPONENTS[1]);
            }
            transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
            etali_enters(&mut simulation);
            simulation.opponent_libraries
        };
        let base = order(0, false);
        // Other streams (library shuffles) do not move the opponent library order.
        let shuffled = order(3, false);
        assert_eq!(base, shuffled);
        let eliminated = order(0, true);
        assert_eq!(eliminated[1].position, 7);
        assert_eq!(eliminated[0], base[0]);
        assert_eq!(eliminated[1].order, base[1].order);
    }

    #[test]
    fn etali_transforms_for_a_poison_kill() {
        let mut simulation = uprising_game(0);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let etali = etali_enters(&mut simulation);
        simulation.state.object_mut(etali).unwrap().summoning_sick = false;
        // 7 damage kills nobody at 40 life.
        assert!(attack_kills(&simulation).unwrap().is_empty());
        let pool = simulation.state.player_mut(GOLDFISH_PLAYER).unwrap();
        pool.mana_pool.clear();
        pool.add_mana(Mana::Colorless, 9).unwrap();
        pool.add_mana(Mana::Green, 1).unwrap();
        assert!(etali_saga::activate_etali_transform(&mut simulation).unwrap());
        let definition = &simulation.definitions[&etali];
        assert_eq!(definition.name, "Etali, Primal Sickness");
        assert_eq!(mana_value(&definition.mana_cost).unwrap(), 7);
        assert_eq!(
            permanent_colors(&simulation, etali),
            vec![crate::ir::Color::Red, crate::ir::Color::Green]
        );
        assert_eq!(attack_kills(&simulation).unwrap().len(), 1);
        combat_phase(&mut simulation).unwrap();
        let poisoned: Vec<PlayerId> = OPPONENTS
            .into_iter()
            .filter(|opponent| simulation.state.player(*opponent).unwrap().poison == 11)
            .collect();
        assert_eq!(poisoned.len(), 1);
        assert!(simulation.state.player(poisoned[0]).unwrap().eliminated);
        assert_eq!(simulation.state.player(poisoned[0]).unwrap().life, 29);
        assert_eq!(simulation.living_opponents.len(), 2);
        // Without {G}, the {G/P} costs 2 life.
        let mut simulation = uprising_game(0);
        transition_to(&mut simulation, Phase::PrecombatMain, Step::Main).unwrap();
        let etali = etali_enters(&mut simulation);
        simulation.state.object_mut(etali).unwrap().summoning_sick = false;
        let pool = simulation.state.player_mut(GOLDFISH_PLAYER).unwrap();
        pool.mana_pool.clear();
        pool.add_mana(Mana::Colorless, 9).unwrap();
        let life = simulation.state.player(GOLDFISH_PLAYER).unwrap().life;
        assert!(etali_saga::activate_etali_transform(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.player(GOLDFISH_PLAYER).unwrap().life,
            life - 2
        );
    }

    #[test]
    fn opponent_profiles_load_99_card_libraries_with_their_castable_cards() {
        let castable: Vec<Vec<String>> = etali_saga::OPPONENT_PROFILES
            .iter()
            .map(|profile| {
                assert_eq!(profile.library.len(), 99);
                let mut names: Vec<String> = profile
                    .library
                    .iter()
                    .filter(|card| card.castable)
                    .map(|card| card.name.clone())
                    .collect();
                names.dedup();
                names
            })
            .collect();
        // Ur-Dragon and Atraxa: Demonic Tutor, then the land-search sorceries (Ur-Dragon's
        // Sarkhan Unbroken, a planeswalker, comes just before them in decklist order).
        let ramp = ["Demonic Tutor", "Farseek", "Nature's Lore", "Three Visits"];
        let expected: [Vec<&str>; 3] = [
            [
                &[
                    "Arcane Signet",
                    "Sol Ring",
                    "Birds of Paradise",
                    "Garruk's Uprising",
                    "Sarkhan Unbroken",
                ][..],
                &ramp[..],
            ]
            .concat(),
            vec![
                "Arcane Signet",
                "Lotus Petal",
                "Sol Ring",
                "Talisman of Dominance",
                "Mist-Cloaked Herald",
                "Ornithopter",
                "Slither Blade",
                "Triton Shorestalker",
                "Demonic Tutor",
            ],
            [
                &[
                    "Arcane Signet",
                    "Rings of Brighthearth",
                    "Sol Ring",
                    "Birds of Paradise",
                ][..],
                &ramp[..],
            ]
            .concat(),
        ];
        assert_eq!(castable, expected);
        let nonland: Vec<usize> = etali_saga::OPPONENT_PROFILES
            .iter()
            .map(|profile| profile.library.iter().filter(|card| !card.land).count())
            .collect();
        assert_eq!(nonland, vec![64, 68, 64]);
    }
}
