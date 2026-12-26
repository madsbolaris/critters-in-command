//! Oracle (full-information) line search over the goldfish decision tape (`oracle`).
//!
//! A line is a script prefix of decision overrides; everything after the prefix follows the
//! policy. Lines are evaluated by deterministic replay from the seed, so the search "knows"
//! the library order and every future draw exactly as a full-information player would.
//!
//! Search: beam search over discrepancies from the policy line (limited discrepancy search).
//! Depth 1 evaluates every single deviation from the policy line at every decision made before
//! the incumbent's win turn (exhaustive at depth 1). Each deeper level expands the best
//! `beam` lines of the previous level at every decision after their last deviation. Every
//! evaluation is capped at the incumbent's win turn (a line that cannot win earlier only needs
//! a tiebreak score). Result: the best line found within the budget; it is proven optimal only
//! within the searched neighbourhood, never over the full game tree.

use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use super::{
    GoldfishOutcome, GoldfishResult, expand_deck, oracle, play_turns, prepare_game,
    resolve_commander_index, simulate_with_metrics, validate_compiled_deck_metadata,
    validate_runtime_capabilities,
};
use crate::{importer::CompiledDeck, ir::CardDefinition};

/// Policy line and lines past it are played to this horizon.
const HORIZON: u8 = 100;

#[derive(Clone, Debug)]
pub struct OracleConfig {
    pub first_seed: u64,
    pub seeds: usize,
    pub beam: usize,
    pub depth: usize,
    /// Evaluations per seed (the depth-1 sweep always completes).
    pub budget: usize,
    pub threads: usize,
    /// Library resamples per checked deviation (`expected_gain`).
    pub salts: u64,
}

/// One evaluated line.
#[derive(Clone, Debug)]
struct Line {
    script: Vec<u16>,
    /// Position of the last deviation from the policy (None for the policy line).
    last_deviation: Option<usize>,
    result: GoldfishResult,
    decisions: Vec<oracle::Decision>,
    progress: Vec<u32>,
    shuffles: Vec<u64>,
    #[cfg_attr(not(test), allow(dead_code))]
    libraries: Vec<Vec<u64>>,
}

impl Line {
    /// Library shuffle counts at the ends of the own turns before `turn` match `other`'s
    /// (opening shuffle and mulligans included): the two lines drew from identically ordered
    /// libraries (keyed shuffles), apart from the cards each removed itself.
    fn same_shuffles_before(&self, other: &Line, turn: u8) -> bool {
        let turns = usize::from(turn.saturating_sub(1));
        let mine = &self.shuffles[..turns.min(self.shuffles.len())];
        let theirs = &other.shuffles[..turns.min(other.shuffles.len())];
        mine == theirs
    }

    fn win_turn(&self) -> u8 {
        if self.result.outcome == GoldfishOutcome::OpponentsDefeated {
            self.result.turns
        } else {
            u8::MAX
        }
    }

    /// Lower is better: earliest win, then most damage progress by the end of the turn
    /// before `reference`, then the most cumulative progress over those turns (earlier damage).
    fn key(&self, reference: u8) -> (u8, std::cmp::Reverse<u32>, std::cmp::Reverse<u64>) {
        let turns = usize::from(reference.saturating_sub(1)).min(self.progress.len());
        let last = turns
            .checked_sub(1)
            .and_then(|index| self.progress.get(index))
            .copied()
            .unwrap_or(0);
        let total = self.progress[..turns]
            .iter()
            .map(|value| u64::from(*value))
            .sum();
        (
            self.win_turn(),
            std::cmp::Reverse(last),
            std::cmp::Reverse(total),
        )
    }

    fn deviations(&self) -> Vec<Deviation> {
        self.decisions
            .iter()
            .enumerate()
            .filter(|(_, decision)| decision.chosen != 0)
            .map(|(index, decision)| Deviation::new(index, decision))
            .collect()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Deviation {
    pub index: usize,
    pub kind: oracle::DecisionKind,
    pub turn: u8,
    pub policy: String,
    pub oracle: String,
    pub options: usize,
}

impl Deviation {
    fn new(index: usize, decision: &oracle::Decision) -> Self {
        Self {
            index,
            kind: decision.kind,
            turn: decision.turn,
            policy: decision.options[0].clone(),
            oracle: decision.options[usize::from(decision.chosen)].clone(),
            options: decision.options.len(),
        }
    }
}

/// A deviation evaluated without future knowledge: the library the player cannot see is
/// resampled right after the decision (`salts` independent samples, the same samples for the
/// policy's choice and the deviation: common random numbers), and both continue with the
/// policy. `expected_gain` = mean own turns saved by the deviation (positive = better).
#[derive(Clone, Debug, Serialize)]
pub struct Checked {
    pub deviation: Deviation,
    /// Own turns saved in the oracle's known-draws game.
    pub known_gain: i32,
    pub expected_gain: f64,
    pub better: u32,
    pub worse: u32,
    pub same: u32,
}

/// Turn count used for averaging: the win turn, or the horizon reached without a win.
const NO_WIN_TURNS: u8 = 30;

fn scored_turns(line: &Line) -> i32 {
    if line.result.outcome == GoldfishOutcome::OpponentsDefeated {
        i32::from(line.result.turns)
    } else {
        i32::from(NO_WIN_TURNS)
    }
}

fn expected_gain(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    line: &Line,
    position: usize,
    salts: u64,
) -> Result<Checked> {
    let decision = &line.decisions[position];
    let option = decision.chosen;
    let mut prefix: Vec<u16> = line.decisions[..position]
        .iter()
        .map(|decision| decision.chosen)
        .collect();
    let base_script = {
        let mut script = prefix.clone();
        script.push(0);
        script
    };
    prefix.push(option);
    let (mut total, mut better, mut worse, mut same) = (0i64, 0, 0, 0);
    for salt in 1..=salts {
        let resample = Some((position, salt));
        let base = run_line_resampled(
            deck,
            commander_index,
            seed,
            base_script.clone(),
            NO_WIN_TURNS,
            None,
            resample,
        )?;
        let deviated = run_line_resampled(
            deck,
            commander_index,
            seed,
            prefix.clone(),
            NO_WIN_TURNS,
            None,
            resample,
        )?;
        let saved = scored_turns(&base) - scored_turns(&deviated);
        total += i64::from(saved);
        match saved.cmp(&0) {
            std::cmp::Ordering::Greater => better += 1,
            std::cmp::Ordering::Less => worse += 1,
            std::cmp::Ordering::Equal => same += 1,
        }
    }
    Ok(Checked {
        deviation: Deviation::new(position, decision),
        known_gain: 0,
        expected_gain: total as f64 / salts.max(1) as f64,
        better,
        worse,
        same,
    })
}

/// A single deviation from the policy line that wins earlier on its own (depth-1 sweep).
#[derive(Clone, Debug, Serialize)]
pub struct SingleGain {
    pub deviation: Deviation,
    pub win_turn: u8,
    pub gain: u8,
    /// Same library shuffle counts as the policy line through the turn before the win.
    pub shuffle_preserving: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SeedReport {
    pub seed: u64,
    pub policy_turns: u8,
    pub policy_outcome: GoldfishOutcome,
    pub oracle_turns: u8,
    pub oracle_outcome: GoldfishOutcome,
    pub gain: u8,
    pub policy_decisions: usize,
    /// Policy decisions before its win turn with more than one option (depth-1 sweep size).
    pub branch_points: usize,
    pub evaluations: usize,
    pub depth_reached: usize,
    /// Depth 1 (every single deviation) was swept completely.
    pub depth1_complete: bool,
    /// The search stopped on the budget before exhausting the beam.
    pub budget_exhausted: bool,
    pub elapsed_ms: u128,
    /// Same library shuffle counts as the policy through the oracle's turn before the win.
    pub oracle_shuffle_preserving: bool,
    /// Deviations of the full best line (before minimization).
    pub raw_deviations: usize,
    /// Deviations of the minimized best line (each one needed for its win turn).
    pub oracle_deviations: Vec<Deviation>,
    /// Each minimized oracle deviation re-evaluated without future knowledge.
    pub oracle_checks: Vec<Checked>,
    /// The best single deviations (up to `CHECKED_SINGLES`) re-evaluated likewise.
    pub single_checks: Vec<Checked>,
    pub oracle_script: Vec<u16>,
    pub single_gains: Vec<SingleGain>,
    pub policy_progress: Vec<u32>,
    pub oracle_progress: Vec<u32>,
}

/// Run one line: install the script, play, collect the decision log.
fn run_line(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    script: Vec<u16>,
    max_turns: u8,
    last_deviation: Option<usize>,
) -> Result<Line> {
    run_line_resampled(
        deck,
        commander_index,
        seed,
        script,
        max_turns,
        last_deviation,
        None,
    )
}

fn run_line_resampled(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    script: Vec<u16>,
    max_turns: u8,
    last_deviation: Option<usize>,
    resample: Option<(usize, u64)>,
) -> Result<Line> {
    oracle::install_resampled(script.clone(), resample);
    let played = (|| {
        let mut simulation = prepare_game(deck, commander_index, seed)?;
        // Diagnostic: `CIC_ORACLE_VERSUS=1` plays every oracle line against the opponent
        // agents (`benchmark-versus` mode) instead of passive opponents.
        if std::env::var("CIC_ORACLE_VERSUS").is_ok_and(|value| value == "1") {
            super::versus::setup(&mut simulation)?;
        }
        play_turns(&mut simulation, max_turns)?;
        Ok::<_, anyhow::Error>(simulation.result())
    })();
    let recording = oracle::take().context("oracle tape disappeared")?;
    Ok(Line {
        script,
        last_deviation,
        result: played?,
        decisions: recording.decisions,
        progress: recording.progress,
        shuffles: recording.shuffles,
        libraries: recording.libraries,
    })
}

fn script_with(parent: &Line, position: usize, option: u16) -> Vec<u16> {
    let mut script: Vec<u16> = parent.decisions[..position]
        .iter()
        .map(|decision| decision.chosen)
        .collect();
    script.push(option);
    script
}

pub(super) fn search_seed(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    config: &OracleConfig,
) -> Result<SeedReport> {
    let started = Instant::now();
    let policy = run_line(deck, commander_index, seed, Vec::new(), HORIZON, None)?;
    // Hook transparency: the recorded policy line is the benchmark game.
    let (benchmark, _) = simulate_with_metrics(deck, commander_index, seed, HORIZON)?;
    if benchmark != policy.result {
        bail!("seed {seed}: oracle-mode policy line differs from the benchmark game");
    }
    let mut incumbent = policy.clone();
    let mut evaluations = 1usize;
    let mut seen: HashSet<Vec<u16>> = HashSet::new();
    let mut single_gains = Vec::new();
    let mut beam = vec![policy.clone()];
    let mut depth_reached = 0;
    let mut budget_exhausted = false;
    let branch_points = policy
        .decisions
        .iter()
        .filter(|decision| decision.turn < policy.win_turn() && decision.options.len() > 1)
        .count();
    'depth: for depth in 1..=config.depth {
        let mut children: Vec<Line> = Vec::new();
        for parent in &beam {
            let start = parent.last_deviation.map_or(0, |position| position + 1);
            // Depth 1 sweeps every decision before the policy's win turn, capped there, so
            // every single deviation that wins earlier on its own is measured.
            let limit = if depth == 1 {
                policy.win_turn()
            } else {
                incumbent.win_turn()
            };
            for position in start..parent.decisions.len() {
                let decision = &parent.decisions[position];
                if decision.turn >= limit {
                    break;
                }
                for option in 0..decision.options.len() {
                    if option == usize::from(decision.chosen) {
                        continue;
                    }
                    if depth > 1 && evaluations >= config.budget {
                        budget_exhausted = true;
                        break 'depth;
                    }
                    let option = u16::try_from(option).context("option index overflow")?;
                    let script = script_with(parent, position, option);
                    if !seen.insert(script.clone()) {
                        continue;
                    }
                    let cap = limit.min(HORIZON);
                    let child = run_line(deck, commander_index, seed, script, cap, Some(position))?;
                    evaluations += 1;
                    if depth == 1 && child.win_turn() < policy.win_turn() {
                        single_gains.push(SingleGain {
                            deviation: Deviation::new(position, &child.decisions[position]),
                            win_turn: child.win_turn(),
                            gain: policy.win_turn() - child.win_turn(),
                            shuffle_preserving: child
                                .same_shuffles_before(&policy, child.win_turn()),
                        });
                    }
                    let reference = incumbent.win_turn();
                    if child.key(reference) < incumbent.key(reference) {
                        incumbent = child.clone();
                    }
                    children.push(child);
                }
            }
        }
        depth_reached = depth;
        if children.is_empty() {
            break;
        }
        let reference = incumbent.win_turn();
        children.sort_by_key(|line| line.key(reference));
        children.truncate(config.beam);
        beam = children;
    }
    let raw_deviations = incumbent.deviations().len();
    let (incumbent, minimize_evaluations) =
        minimize(deck, commander_index, seed, incumbent, &policy)?;
    evaluations += minimize_evaluations;
    let gain = i32::from(policy.win_turn().saturating_sub(incumbent.win_turn()));
    let mut oracle_checks = Vec::new();
    for deviation in incumbent.deviations() {
        let mut checked = expected_gain(
            deck,
            commander_index,
            seed,
            &incumbent,
            deviation.index,
            config.salts,
        )?;
        checked.known_gain = gain;
        evaluations += 2 * config.salts as usize;
        oracle_checks.push(checked);
    }
    let mut ranked_singles = single_gains.clone();
    ranked_singles.sort_by_key(|single| std::cmp::Reverse(single.gain));
    let mut single_checks = Vec::new();
    for single in ranked_singles.iter().take(CHECKED_SINGLES) {
        let script = script_with(
            &policy,
            single.deviation.index,
            option_index(&policy, &single.deviation),
        );
        let line = run_line(deck, commander_index, seed, script, HORIZON, None)?;
        let mut checked = expected_gain(
            deck,
            commander_index,
            seed,
            &line,
            single.deviation.index,
            config.salts,
        )?;
        checked.known_gain = i32::from(single.gain);
        evaluations += 1 + 2 * config.salts as usize;
        single_checks.push(checked);
    }
    Ok(SeedReport {
        seed,
        policy_turns: policy.result.turns,
        policy_outcome: policy.result.outcome,
        oracle_turns: incumbent.result.turns,
        oracle_outcome: incumbent.result.outcome,
        gain: policy.win_turn().saturating_sub(incumbent.win_turn()),
        policy_decisions: policy.decisions.len(),
        branch_points,
        evaluations,
        depth_reached,
        depth1_complete: depth_reached >= 1,
        budget_exhausted,
        elapsed_ms: started.elapsed().as_millis(),
        oracle_shuffle_preserving: incumbent.same_shuffles_before(&policy, incumbent.win_turn()),
        raw_deviations,
        oracle_deviations: incumbent.deviations(),
        oracle_checks,
        single_checks,
        oracle_script: incumbent.script.clone(),
        single_gains,
        policy_progress: policy.progress,
        oracle_progress: incumbent.progress,
    })
}

/// Single deviations re-evaluated without future knowledge per seed.
const CHECKED_SINGLES: usize = 6;

/// The option index of `deviation` in the policy line's decision at its position.
fn option_index(policy: &Line, deviation: &Deviation) -> u16 {
    policy.decisions[deviation.index]
        .options
        .iter()
        .position(|label| *label == deviation.oracle)
        .and_then(|index| u16::try_from(index).ok())
        .unwrap_or(0)
}

/// Greedy deviation minimization of the best line: revert each deviation to the policy's choice
/// (later script entries kept) and keep the reverted line whenever it still wins as early;
/// repeat until no single reversion holds. Every deviation left is needed for the win turn,
/// and a no-gain line reverts to the policy line.
fn minimize(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    mut line: Line,
    policy: &Line,
) -> Result<(Line, usize)> {
    let mut evaluations = 0;
    if line.win_turn() >= policy.win_turn() {
        return Ok((policy.clone(), 0));
    }
    loop {
        let mut improved = false;
        let script: Vec<u16> = line
            .decisions
            .iter()
            .map(|decision| decision.chosen)
            .collect();
        for (position, choice) in script.iter().enumerate().rev() {
            if *choice == 0 {
                continue;
            }
            let mut candidate = script.clone();
            candidate[position] = 0;
            while candidate.last() == Some(&0) {
                candidate.pop();
            }
            let reverted = run_line(
                deck,
                commander_index,
                seed,
                candidate,
                line.win_turn(),
                None,
            )?;
            evaluations += 1;
            if reverted.win_turn() <= line.win_turn()
                && reverted.deviations().len() < line.deviations().len()
            {
                line = reverted;
                improved = true;
                break;
            }
        }
        if !improved {
            return Ok((line, evaluations));
        }
    }
}

/// Search `config.seeds` seeds in parallel and write one JSON line per seed to `output`.
pub fn oracle_compiled_deck(
    compiled_deck: &Path,
    commander_name: &str,
    config: &OracleConfig,
    output: &Path,
) -> Result<()> {
    let deck: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(compiled_deck)
            .with_context(|| format!("read {}", compiled_deck.display()))?,
    )?;
    if deck.unsupported_cards != 0 {
        bail!(
            "compiled deck has {} unsupported cards",
            deck.unsupported_cards
        );
    }
    validate_compiled_deck_metadata(&deck)?;
    let definitions = Arc::new(expand_deck(&deck)?);
    validate_runtime_capabilities(&definitions)?;
    let commander_index = resolve_commander_index(&deck, commander_name)?;
    let writer = Arc::new(Mutex::new(
        fs::File::create(output).with_context(|| format!("create {}", output.display()))?,
    ));
    let next = Arc::new(AtomicUsize::new(0));
    let threads = config.threads.max(1);
    let mut handles = Vec::new();
    for _ in 0..threads {
        let definitions = Arc::clone(&definitions);
        let writer = Arc::clone(&writer);
        let next = Arc::clone(&next);
        let config = config.clone();
        handles.push(std::thread::spawn(move || -> Result<()> {
            loop {
                let index = next.fetch_add(1, Ordering::SeqCst);
                if index >= config.seeds {
                    return Ok(());
                }
                let seed = config.first_seed + index as u64;
                let report = search_seed(&definitions, commander_index, seed, &config)?;
                let line = serde_json::to_string(&report)?;
                let mut file = writer
                    .lock()
                    .map_err(|_| anyhow::anyhow!("writer poisoned"))?;
                writeln!(file, "{line}")?;
                file.flush()?;
                eprintln!(
                    "seed {seed}: policy {} oracle {} evals {} {} ms",
                    report.policy_turns, report.oracle_turns, report.evaluations, report.elapsed_ms
                );
            }
        }));
    }
    for handle in handles {
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("oracle worker panicked"))??;
    }
    Ok(())
}

/// Per-decision information-state gap (`gap_compiled_deck`): sampled decisions of the policy
/// line, each option scored with the unseen library resampled right after the decision.
#[derive(Clone, Debug)]
pub struct GapConfig {
    pub first_seed: u64,
    pub seeds: usize,
    /// Decisions sampled per kind per seed (spread evenly over the policy line).
    pub per_kind: usize,
    /// Options evaluated per decision (the policy's first; a cast's "hold" always included).
    pub max_options: usize,
    pub salts: u64,
    pub threads: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct GapReport {
    pub seed: u64,
    pub position: usize,
    pub kind: oracle::DecisionKind,
    pub turn: u8,
    pub policy_turns: u8,
    /// (option index, label, result per salt)
    pub options: Vec<(u16, String, Vec<u8>)>,
}

fn gap_seed(
    deck: &[CardDefinition],
    commander_index: usize,
    seed: u64,
    config: &GapConfig,
) -> Result<Vec<GapReport>> {
    let policy = run_line(deck, commander_index, seed, Vec::new(), NO_WIN_TURNS, None)?;
    let win = policy.win_turn();
    let mut by_kind: std::collections::BTreeMap<oracle::DecisionKind, Vec<usize>> =
        std::collections::BTreeMap::new();
    for (position, decision) in policy.decisions.iter().enumerate() {
        if decision.options.len() > 1 && decision.turn < win {
            by_kind.entry(decision.kind).or_default().push(position);
        }
    }
    // Diagnostic: `CIC_GAP_KINDS=cast,land` measures only the listed kinds.
    let only = std::env::var("CIC_GAP_KINDS").ok();
    let mut reports = Vec::new();
    for (kind, positions) in &by_kind {
        if let Some(only) = &only {
            let name = serde_json::to_string(kind)?;
            if !only
                .split(',')
                .any(|wanted| name.trim_matches('"') == wanted)
            {
                continue;
            }
        }
        let take = config.per_kind.min(positions.len());
        let picked: Vec<usize> = (0..take)
            .map(|index| positions[index * positions.len() / take.max(1)])
            .collect();
        for position in picked {
            let decision = &policy.decisions[position];
            let count = decision.options.len();
            let mut indices: Vec<usize> = (0..count.min(config.max_options)).collect();
            if decision.kind == oracle::DecisionKind::Cast && !indices.contains(&(count - 1)) {
                indices.push(count - 1);
            }
            let prefix: Vec<u16> = policy.decisions[..position]
                .iter()
                .map(|decision| decision.chosen)
                .collect();
            let mut options = Vec::new();
            for index in indices {
                let option = u16::try_from(index).context("option index overflow")?;
                let mut script = prefix.clone();
                script.push(option);
                let mut results = Vec::new();
                for salt in 1..=config.salts {
                    let line = run_line_resampled(
                        deck,
                        commander_index,
                        seed,
                        script.clone(),
                        NO_WIN_TURNS,
                        None,
                        Some((position, salt)),
                    )?;
                    results.push(u8::try_from(scored_turns(&line)).unwrap_or(u8::MAX));
                }
                options.push((option, decision.options[index].clone(), results));
            }
            reports.push(GapReport {
                seed,
                position,
                kind: decision.kind,
                turn: decision.turn,
                policy_turns: policy.result.turns,
                options,
            });
        }
    }
    Ok(reports)
}

/// Sample decisions per kind on `config.seeds` seeds; one JSON line per decision.
pub fn gap_compiled_deck(
    compiled_deck: &Path,
    commander_name: &str,
    config: &GapConfig,
    output: &Path,
) -> Result<()> {
    let deck: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(compiled_deck)
            .with_context(|| format!("read {}", compiled_deck.display()))?,
    )?;
    validate_compiled_deck_metadata(&deck)?;
    let definitions = Arc::new(expand_deck(&deck)?);
    validate_runtime_capabilities(&definitions)?;
    let commander_index = resolve_commander_index(&deck, commander_name)?;
    let writer = Arc::new(Mutex::new(
        fs::File::create(output).with_context(|| format!("create {}", output.display()))?,
    ));
    let next = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..config.threads.max(1) {
        let (definitions, writer, next, config) = (
            Arc::clone(&definitions),
            Arc::clone(&writer),
            Arc::clone(&next),
            config.clone(),
        );
        handles.push(std::thread::spawn(move || -> Result<()> {
            loop {
                let index = next.fetch_add(1, Ordering::SeqCst);
                if index >= config.seeds {
                    return Ok(());
                }
                let seed = config.first_seed + index as u64;
                let reports = gap_seed(&definitions, commander_index, seed, &config)?;
                let mut file = writer
                    .lock()
                    .map_err(|_| anyhow::anyhow!("writer poisoned"))?;
                for report in reports {
                    writeln!(file, "{}", serde_json::to_string(&report)?)?;
                }
                file.flush()?;
            }
        }));
    }
    for handle in handles {
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("gap worker panicked"))??;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bello_deck() -> (Vec<CardDefinition>, usize) {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/reports/dumpster-dig.compile.json"
        );
        let deck: CompiledDeck = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let definitions = expand_deck(&deck).unwrap();
        let commander = resolve_commander_index(&deck, "Bello, Bard of the Brambles").unwrap();
        (definitions, commander)
    }

    fn line(deck: &[CardDefinition], commander: usize, seed: u64, script: Vec<u16>) -> Line {
        run_line(deck, commander, seed, script, 14, None).unwrap()
    }

    /// Same seed + same decisions = identical game (result, decision log, per-turn progress,
    /// shuffle counts and libraries), for the policy line and for deviating lines.
    #[test]
    fn oracle_replay_is_a_pure_function_of_seed_and_script() {
        let (deck, commander) = bello_deck();
        for seed in 1..=3 {
            let policy = line(&deck, commander, seed, vec![]);
            let again = line(&deck, commander, seed, vec![]);
            assert_eq!(policy.result, again.result);
            assert_eq!(policy.decisions, again.decisions);
            assert_eq!(policy.progress, again.progress);
            assert_eq!(policy.libraries, again.libraries);
            let position = policy
                .decisions
                .iter()
                .position(|decision| decision.options.len() > 1)
                .unwrap();
            let script = script_with(&policy, position, 1);
            let first = line(&deck, commander, seed, script.clone());
            let second = line(&deck, commander, seed, script);
            assert_eq!(first.result, second.result);
            assert_eq!(first.decisions, second.decisions);
            assert_eq!(first.libraries, second.libraries);
            assert_eq!(first.decisions[position].chosen, 1);
            assert_eq!(first.decisions[..position], policy.decisions[..position]);
        }
    }

    /// The tape is transparent: the oracle-mode policy line is the benchmark game, and every
    /// recorded decision took the policy's option.
    #[test]
    fn oracle_policy_line_matches_the_benchmark_game() {
        let (deck, commander) = bello_deck();
        // Seeds 48, 137, 363 and 605 diverged when option 0 forced the spell tapped for by name
        // (the policy cast a different spell that the floating mana made affordable).
        for seed in [1, 2, 3, 4, 48, 137, 363, 605] {
            let policy = line(&deck, commander, seed, vec![]);
            let (benchmark, _) = simulate_with_metrics(&deck, commander, seed, 14).unwrap();
            assert_eq!(policy.result, benchmark);
            assert!(policy.decisions.iter().all(|decision| decision.chosen == 0));
            assert!(!policy.decisions.is_empty());
        }
    }

    fn longest_common_subsequence(left: &[u64], right: &[u64]) -> usize {
        let mut row = vec![0usize; right.len() + 1];
        for value in left {
            let mut diagonal = 0;
            for (index, other) in right.iter().enumerate() {
                let above = row[index + 1];
                row[index + 1] = if value == other {
                    diagonal + 1
                } else {
                    above.max(row[index])
                };
                diagonal = above;
            }
        }
        row[right.len()]
    }

    /// Branch isolation: two lines that diverge at a decision but have shuffled their library
    /// the same number of times hold the cards they share in the same relative order (keyed
    /// shuffles per stream index), apart from the few cards a decision placed itself, so a counterfactual choice never re-randomizes the draws it does not itself
    /// cause.
    #[test]
    fn oracle_branches_share_library_order_at_equal_shuffle_counts() {
        let (deck, commander) = bello_deck();
        let mut compared = 0;
        for seed in 1..=3 {
            let policy = line(&deck, commander, seed, vec![]);
            let branch_points: Vec<usize> = policy
                .decisions
                .iter()
                .enumerate()
                .filter(|(_, decision)| decision.options.len() > 1)
                .map(|(position, _)| position)
                .take(10)
                .collect();
            for position in branch_points {
                let child = line(&deck, commander, seed, script_with(&policy, position, 1));
                for turn in 0..policy.libraries.len().min(child.libraries.len()) {
                    if policy.shuffles[turn] != child.shuffles[turn] {
                        continue;
                    }
                    let theirs: HashSet<u64> = child.libraries[turn].iter().copied().collect();
                    let mine: HashSet<u64> = policy.libraries[turn].iter().copied().collect();
                    let shared = |library: &[u64], other: &HashSet<u64>| -> Vec<u64> {
                        library
                            .iter()
                            .copied()
                            .filter(|card| other.contains(card))
                            .collect()
                    };
                    let ours = shared(&policy.libraries[turn], &theirs);
                    let other = shared(&child.libraries[turn], &mine);
                    // Cards a decision placed itself (mulligan bottoms, "put the rest on the
                    // bottom") may differ between the lines; every shuffled card keeps its
                    // relative order. A re-randomized library of ~70 cards shares a longest
                    // common subsequence of only ~2*sqrt(70) = 17 cards with the original.
                    let common = longest_common_subsequence(&ours, &other);
                    assert!(
                        ours.len() == other.len() && common + 10 >= ours.len(),
                        "seed {seed} decision {position} turn {}: {common} of {} in order",
                        turn + 1,
                        ours.len()
                    );
                    compared += 1;
                }
            }
        }
        assert!(compared > 20, "too few comparisons: {compared}");
    }

    /// Resampling after a decision keeps everything up to that decision, is itself a pure
    /// function of (seed, script, position, salt), and gives the policy's own choice an
    /// expected gain of exactly zero (common random numbers).
    #[test]
    fn oracle_resampling_changes_only_the_unseen_future() {
        let (deck, commander) = bello_deck();
        let policy = line(&deck, commander, 1, vec![]);
        let position = policy
            .decisions
            .iter()
            .position(|decision| decision.turn >= 2)
            .unwrap();
        let turn = usize::from(policy.decisions[position].turn);
        let mut differed = false;
        for salt in 1..=4 {
            let resampled = run_line_resampled(
                &deck,
                commander,
                1,
                vec![],
                14,
                None,
                Some((position, salt)),
            )
            .unwrap();
            let again = run_line_resampled(
                &deck,
                commander,
                1,
                vec![],
                14,
                None,
                Some((position, salt)),
            )
            .unwrap();
            assert_eq!(resampled.decisions, again.decisions);
            assert_eq!(resampled.result, again.result);
            assert_eq!(
                resampled.decisions[..=position],
                policy.decisions[..=position]
            );
            assert_eq!(
                resampled.libraries[..turn - 1],
                policy.libraries[..turn - 1]
            );
            differed |= resampled.libraries[turn - 1..] != policy.libraries[turn - 1..];
        }
        assert!(differed, "resampling never changed the library");
        let checked = expected_gain(&deck, commander, 1, &policy, position, 4).unwrap();
        assert_eq!(checked.expected_gain, 0.0);
        assert_eq!(checked.same, 4);
    }
    /// The decision kinds added for the remaining policy choices (Dec 26, 2026) fire on the
    /// Bello deck, every option of each replays deterministically, and the policy line still
    /// takes option 0 everywhere (so it is the benchmark game).
    #[test]
    fn remaining_decision_kinds_fire_and_replay() {
        use oracle::DecisionKind::*;
        let (deck, commander) = bello_deck();
        let wanted = [Force, Target, Timing, Payment];
        let mut seen = std::collections::BTreeSet::new();
        for seed in 1..=12 {
            let policy = line(&deck, commander, seed, vec![]);
            assert!(policy.decisions.iter().all(|decision| decision.chosen == 0));
            for (position, decision) in policy.decisions.iter().enumerate() {
                if !wanted.contains(&decision.kind) || seen.contains(&decision.kind) {
                    continue;
                }
                seen.insert(decision.kind);
                assert!(decision.options.len() > 1, "{decision:?}");
                let last = u16::try_from(decision.options.len() - 1).unwrap();
                let script = script_with(&policy, position, last);
                let first = line(&deck, commander, seed, script.clone());
                let second = line(&deck, commander, seed, script);
                assert_eq!(first.result, second.result);
                assert_eq!(first.decisions, second.decisions);
                assert_eq!(first.decisions[position].chosen, last);
                assert_eq!(first.decisions[..position], policy.decisions[..position]);
            }
        }
        assert_eq!(seen.len(), wanted.len(), "kinds seen: {seen:?}");
    }
}
