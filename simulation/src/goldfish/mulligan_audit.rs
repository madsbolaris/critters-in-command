//! Mulligan audit: the expected value of keeping a specific opening hand, without foresight.
//!
//! A London mulligan decision is made looking only at the hand. The library order the player
//! cannot see is uniformly random over the remaining cards, so the honest value of "keep this
//! hand (with these bottoms)" is the mean result over fresh samples of that unseen library:
//! the hand is drawn from the seed as usual, then the library is reshuffled with salt `s`
//! (`GameState::rng.set_salt`, re-keying every later shuffle too) before the bottomed cards go
//! to the bottom, and the policy plays on.
//!
//! The value of mulliganing at step `k` does not depend on the hand: the hand is shuffled back
//! and a fresh hand is drawn from the same full library, so it is the constant
//! `V(k + 1)` = mean result of the game from step `k + 1` on. The information-state optimal
//! mulligan rule is therefore: keep at step `k` iff `EV(keep | hand, best bottoms) < V*(k + 1)`
//! (lower = faster win), with `V*` by backward induction.
//!
//! A plan installed on this thread (`install`) overrides the policy's mulligan decisions and
//! bottoms; with no plan (the benchmark) every hook is a no-op.
//!
//! The same harness also measures the full-knowledge oracle (no resample: the seed's real
//! library order), i.e. what knowing the next draws would be worth.

use std::{
    cell::RefCell,
    collections::BTreeSet,
    fs,
    io::Write,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use super::{
    GoldfishOutcome, expand_deck, is_cheap_ramp, is_never_played_card, is_playable_land,
    is_ramp_card, mana_value, play_turns, prepare_game, resolve_commander_index,
    validate_compiled_deck_metadata, validate_runtime_capabilities,
};
use crate::{importer::CompiledDeck, ir::CardDefinition};

/// Mulligan-decision override for one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Plan {
    /// Mulligan every hand before this step (unless the mulligan is forced to keep).
    pub mull_until: usize,
    /// Keep the hand at step `mull_until` whatever the policy says.
    pub force_keep: bool,
    /// Card names to bottom (in order) instead of the policy's choice.
    pub bottoms: Option<Vec<String>>,
    /// Resample the unseen library with this salt right after the keep.
    pub salt: Option<u64>,
    /// Recorded: the hand and the policy's call at `mull_until`.
    pub seen: Option<Seen>,
    /// Recorded: what was bottomed (policy or override).
    pub bottomed: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Seen {
    pub step: usize,
    pub hand: Vec<String>,
    pub policy_keep: bool,
    pub forced: bool,
}

thread_local! {
    static PLAN: RefCell<Option<Plan>> = const { RefCell::new(None) };
}

pub(super) fn install(plan: Plan) {
    PLAN.with(|slot| *slot.borrow_mut() = Some(plan));
}

pub(super) fn take() -> Option<Plan> {
    PLAN.with(|slot| slot.borrow_mut().take())
}

/// The keep decision at `step` under the installed plan (None: no plan, policy decides).
pub(super) fn override_keep(
    step: usize,
    forced: bool,
    policy_keep: bool,
    hand: impl FnOnce() -> Vec<String>,
) -> Option<bool> {
    PLAN.with(|slot| {
        let mut slot = slot.borrow_mut();
        let plan = slot.as_mut()?;
        if step == plan.mull_until {
            plan.seen = Some(Seen {
                step,
                hand: hand(),
                policy_keep,
                forced,
            });
        }
        if forced {
            return Some(true);
        }
        if step < plan.mull_until {
            Some(false)
        } else if step == plan.mull_until && plan.force_keep {
            Some(true)
        } else {
            None
        }
    })
}

/// Resample salt due right after the keep.
pub(super) fn keep_salt() -> Option<u64> {
    PLAN.with(|slot| slot.borrow().as_ref().and_then(|plan| plan.salt))
}

/// Bottom override (card names, in order).
pub(super) fn bottoms() -> Option<Vec<String>> {
    PLAN.with(|slot| slot.borrow().as_ref().and_then(|plan| plan.bottoms.clone()))
}

pub(super) fn record_bottom(name: &str) {
    PLAN.with(|slot| {
        if let Some(plan) = slot.borrow_mut().as_mut() {
            plan.bottomed.push(name.to_owned());
        }
    });
}

#[derive(Clone, Debug)]
pub struct MulliganAuditConfig {
    pub first_seed: u64,
    pub seeds: usize,
    pub steps: Vec<usize>,
    pub salts: u64,
    /// Evaluate every distinct bottom choice at steps with at most this many bottoms.
    pub max_alternative_bottoms: usize,
    pub threads: usize,
    pub max_turns: u8,
}

/// One card's features, for the analysis.
#[derive(Clone, Debug, Serialize)]
pub struct CardFeatures {
    pub name: String,
    pub land: bool,
    pub mv: u32,
    pub ramp: bool,
    pub cheap_ramp: bool,
    pub never_played: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct BottomChoice {
    pub bottoms: Vec<String>,
    pub policy: bool,
    /// Result per salt (own win turn, or `max_turns + 5` without a win).
    pub resampled: Vec<u8>,
    pub mean: f64,
    /// Result in the seed's real library order (full knowledge).
    pub known: u8,
}

#[derive(Clone, Debug, Serialize)]
pub struct HandReport {
    pub seed: u64,
    pub step: usize,
    pub bottoms_needed: usize,
    pub forced: bool,
    pub policy_keep: bool,
    pub hand: Vec<CardFeatures>,
    /// The game from this step on, all policy (a sample of `V(step)`).
    pub policy_from_step: u8,
    /// Keep evaluations: the policy's bottoms first, then every other distinct choice.
    pub keep: Vec<BottomChoice>,
}

fn score(result: &super::GoldfishResult, max_turns: u8) -> u8 {
    if result.outcome == GoldfishOutcome::OpponentsDefeated {
        result.turns
    } else {
        max_turns.saturating_add(5)
    }
}

fn run(
    deck: &[CardDefinition],
    commander: usize,
    seed: u64,
    plan: Plan,
    max_turns: u8,
) -> Result<(u8, Plan)> {
    install(plan);
    let played = (|| {
        let mut simulation = prepare_game(deck, commander, seed)?;
        play_turns(&mut simulation, max_turns)?;
        Ok::<_, anyhow::Error>(simulation.result())
    })();
    let plan = take().context("mulligan plan disappeared")?;
    Ok((score(&played?, max_turns), plan))
}

fn features(card: &CardDefinition) -> Result<CardFeatures> {
    Ok(CardFeatures {
        name: card.name.clone(),
        land: is_playable_land(card),
        mv: mana_value(&card.mana_cost)?,
        ramp: is_ramp_card(card),
        cheap_ramp: is_cheap_ramp(card)?,
        never_played: is_never_played_card(card),
    })
}

/// Distinct bottom multisets of size `count` from `hand` (sorted name lists).
fn bottom_sets(hand: &[String], count: usize) -> Vec<Vec<String>> {
    fn extend(
        hand: &[String],
        start: usize,
        count: usize,
        current: &mut Vec<String>,
        seen: &mut BTreeSet<Vec<String>>,
    ) {
        if current.len() == count {
            let mut names = current.clone();
            names.sort();
            seen.insert(names);
            return;
        }
        for index in start..hand.len() {
            current.push(hand[index].clone());
            extend(hand, index + 1, count, current, seen);
            current.pop();
        }
    }
    let mut seen = BTreeSet::new();
    extend(hand, 0, count, &mut Vec::new(), &mut seen);
    seen.into_iter().collect()
}

fn audit_hand(
    deck: &[CardDefinition],
    by_name: &std::collections::BTreeMap<String, CardDefinition>,
    commander: usize,
    seed: u64,
    step: usize,
    config: &MulliganAuditConfig,
) -> Result<Option<HandReport>> {
    let (policy_from_step, plan) = run(
        deck,
        commander,
        seed,
        Plan {
            mull_until: step,
            ..Plan::default()
        },
        config.max_turns,
    )?;
    let Some(seen) = plan.seen else {
        // The game kept earlier (forced) or never reached this step.
        return Ok(None);
    };
    let bottoms_needed = step.saturating_sub(1).min(seen.hand.len());
    let evaluate = |bottoms: Option<Vec<String>>| -> Result<(Vec<String>, Vec<u8>, u8)> {
        let mut resampled = Vec::new();
        let mut bottomed = Vec::new();
        for salt in 1..=config.salts {
            let (result, plan) = run(
                deck,
                commander,
                seed,
                Plan {
                    mull_until: step,
                    force_keep: true,
                    bottoms: bottoms.clone(),
                    salt: Some(salt),
                    ..Plan::default()
                },
                config.max_turns,
            )?;
            resampled.push(result);
            bottomed = plan.bottomed;
        }
        let (known, plan) = run(
            deck,
            commander,
            seed,
            Plan {
                mull_until: step,
                force_keep: true,
                bottoms,
                ..Plan::default()
            },
            config.max_turns,
        )?;
        if config.salts == 0 {
            bottomed = plan.bottomed;
        }
        Ok((bottomed, resampled, known))
    };
    let mean = |values: &[u8]| {
        values.iter().map(|value| f64::from(*value)).sum::<f64>() / values.len().max(1) as f64
    };
    let (policy_bottoms, resampled, known) = evaluate(None)?;
    let mut keep = vec![BottomChoice {
        bottoms: policy_bottoms.clone(),
        policy: true,
        mean: mean(&resampled),
        resampled,
        known,
    }];
    if bottoms_needed > 0 && bottoms_needed <= config.max_alternative_bottoms {
        let mut policy_sorted = policy_bottoms.clone();
        policy_sorted.sort();
        for set in bottom_sets(&seen.hand, bottoms_needed) {
            if set == policy_sorted {
                continue;
            }
            let (_, resampled, known) = evaluate(Some(set.clone()))?;
            keep.push(BottomChoice {
                bottoms: set,
                policy: false,
                mean: mean(&resampled),
                resampled,
                known,
            });
        }
    }
    let hand = seen
        .hand
        .iter()
        .map(|name| features(&by_name[name]))
        .collect::<Result<Vec<_>>>()?;
    Ok(Some(HandReport {
        seed,
        step,
        bottoms_needed,
        forced: seen.forced,
        policy_keep: seen.policy_keep,
        hand,
        policy_from_step,
        keep,
    }))
}

/// Audit `config.seeds` seeds at each step in parallel; one JSON line per (seed, step).
pub fn mulligan_audit_compiled_deck(
    compiled_deck: &Path,
    commander_name: &str,
    config: &MulliganAuditConfig,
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
    let by_name = Arc::new(
        definitions
            .iter()
            .map(|card| (card.name.clone(), card.clone()))
            .collect::<std::collections::BTreeMap<_, _>>(),
    );
    let commander = resolve_commander_index(&deck, commander_name)?;
    let writer = Arc::new(Mutex::new(
        fs::File::create(output).with_context(|| format!("create {}", output.display()))?,
    ));
    let jobs: Vec<(u64, usize)> = (0..config.seeds as u64)
        .flat_map(|index| {
            config
                .steps
                .iter()
                .map(move |step| (config.first_seed + index, *step))
        })
        .collect();
    let jobs = Arc::new(jobs);
    let next = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..config.threads.max(1) {
        let (definitions, by_name, writer, next, jobs, config) = (
            Arc::clone(&definitions),
            Arc::clone(&by_name),
            Arc::clone(&writer),
            Arc::clone(&next),
            Arc::clone(&jobs),
            config.clone(),
        );
        handles.push(std::thread::spawn(move || -> Result<()> {
            loop {
                let index = next.fetch_add(1, Ordering::SeqCst);
                let Some((seed, step)) = jobs.get(index).copied() else {
                    return Ok(());
                };
                if let Some(report) =
                    audit_hand(&definitions, &by_name, commander, seed, step, &config)?
                {
                    let line = serde_json::to_string(&report)?;
                    let mut file = writer
                        .lock()
                        .map_err(|_| anyhow::anyhow!("writer poisoned"))?;
                    writeln!(file, "{line}")?;
                    file.flush()?;
                }
            }
        }));
    }
    for handle in handles {
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("mulligan audit worker panicked"))??;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_sets_are_distinct_multisets() {
        let hand: Vec<String> = ["A", "B", "B", "C"].iter().map(|s| s.to_string()).collect();
        assert_eq!(bottom_sets(&hand, 1).len(), 3);
        // AB, AC, BB, BC
        assert_eq!(bottom_sets(&hand, 2).len(), 4);
        assert_eq!(bottom_sets(&hand, 4).len(), 1);
        assert!(bottom_sets(&hand, 5).is_empty());
    }
}
