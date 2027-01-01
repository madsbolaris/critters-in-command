//! Resumable planner benchmarks (`CIC_CHECKPOINT_DIR=dir`, diagnostic plumbing only).
//!
//! A 9,999-game planner run takes hours, longer than this VM's runtime is guaranteed to live.
//! With a checkpoint directory every finished seed is stored as one JSON file (its hashed
//! `GoldfishResult`, its `GameMetrics` and its wall-clock duration). A rerun of the same
//! command loads the stored seeds instead of replaying them and plays only the missing ones.
//! Each seed is a pure function of (binary, deck, commander, max turns, policy switches), so
//! the final result, hash and metrics are identical to an uninterrupted run; only the
//! timings differ.
//!
//! Fail closed: the directory records the identity it was made for (sha256 of the running
//! binary and of the compiled deck file, the commander, the turn limit and the A/B policy
//! switches). A directory made for anything else is refused, never mixed in. Seeds whose game
//! stopped with an error are never stored, so they are replayed (and fail again).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::super::GoldfishResult;
use super::super::metrics::GameMetrics;

/// Environment switches that change planner policy (A/B only); part of the identity.
const POLICY_SWITCHES: [&str; 5] = [
    "CIC_PLANNER_CAST",
    "CIC_PLANNER_TOKENS",
    "CIC_PLANNER_LAND",
    "CIC_PLANNER_SAGA",
    "CIC_PLANNER_ASSIGN",
];

pub(super) struct Checkpoint {
    dir: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct StoredSeed {
    result: GoldfishResult,
    metrics: GameMetrics,
    duration_ns: u64,
}

impl Checkpoint {
    /// The checkpoint named by `CIC_CHECKPOINT_DIR`, if set, after checking (or recording) its
    /// identity.
    pub fn from_env(compiled_deck: &Path, commander: &str, max_turns: u8) -> Result<Option<Self>> {
        let Ok(dir) = std::env::var("CIC_CHECKPOINT_DIR") else {
            return Ok(None);
        };
        let dir = PathBuf::from(dir);
        let exe = std::env::current_exe().context("locate the running binary")?;
        let mut identity = format!(
            "binary sha256 {}\ndeck sha256 {}\ncommander {commander}\nmax_turns {max_turns}\n",
            file_sha256(&exe)?,
            file_sha256(compiled_deck)?,
        );
        for switch in POLICY_SWITCHES {
            identity.push_str(&format!(
                "{switch} {}\n",
                std::env::var(switch).unwrap_or_default()
            ));
        }
        fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
        let identity_path = dir.join("identity.txt");
        match fs::read_to_string(&identity_path) {
            Ok(recorded) if recorded == identity => {}
            Ok(recorded) => bail!(
                "checkpoint {} was made for another run; refusing to mix results\n\
                 recorded:\n{recorded}this run:\n{identity}",
                dir.display()
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::write(&identity_path, &identity)
                    .with_context(|| format!("write {}", identity_path.display()))?;
            }
            Err(error) => {
                return Err(error).with_context(|| format!("read {}", identity_path.display()));
            }
        }
        Ok(Some(Self { dir }))
    }

    fn path(&self, seed: u64) -> PathBuf {
        self.dir.join(format!("seed-{seed}.json"))
    }

    /// The stored outcome of `seed`, if it finished in an earlier run.
    pub fn load(&self, seed: u64) -> Result<Option<(GoldfishResult, GameMetrics, Duration)>> {
        let path = self.path(seed);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error).with_context(|| format!("read {}", path.display())),
        };
        let stored: StoredSeed =
            serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
        if stored.result.seed != seed {
            bail!("{} holds seed {}", path.display(), stored.result.seed);
        }
        Ok(Some((
            stored.result,
            stored.metrics,
            Duration::from_nanos(stored.duration_ns),
        )))
    }

    /// Store a finished seed (written to a temporary file, synced, then renamed: a run killed
    /// mid-write, or a machine reset, leaves no partial seed file. Without the sync a VM reset
    /// once left an empty `seed-7019.json` behind the rename, which no later run could parse).
    pub fn store(
        &self,
        result: &GoldfishResult,
        metrics: &GameMetrics,
        duration: Duration,
    ) -> Result<()> {
        let path = self.path(result.seed);
        let partial = self.dir.join(format!("seed-{}.json.partial", result.seed));
        let stored = StoredSeed {
            result: result.clone(),
            metrics: metrics.clone(),
            duration_ns: u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX),
        };
        let mut file =
            fs::File::create(&partial).with_context(|| format!("create {}", partial.display()))?;
        file.write_all(&serde_json::to_vec(&stored)?)
            .and_then(|()| file.sync_all())
            .with_context(|| format!("write {}", partial.display()))?;
        drop(file);
        fs::rename(&partial, &path).with_context(|| format!("rename to {}", path.display()))
    }
}

fn file_sha256(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(format!("{:x}", Sha256::digest(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goldfish::GoldfishOutcome;

    #[test]
    fn stored_seed_round_trips_result_and_metrics() {
        let dir = std::env::temp_dir().join(format!("cic-checkpoint-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let checkpoint = Checkpoint { dir: dir.clone() };
        let result = GoldfishResult {
            seed: 7,
            turns: 8,
            outcome: GoldfishOutcome::OpponentsDefeated,
            cards_drawn: 15,
            permanents_cast: 12,
            cards_remaining: 70,
        };
        let mut metrics = GameMetrics {
            knockout_turns: vec![6, 7, 8],
            ..Default::default()
        };
        metrics.etali_saga.insert("etali_cast", 2);
        metrics.turns.push(crate::goldfish::metrics::TurnMetrics {
            spells_cast: 3,
            snapshot: Some(crate::goldfish::metrics::TurnSnapshot {
                board_power: 9,
                ..Default::default()
            }),
            ..Default::default()
        });
        checkpoint
            .store(&result, &metrics, Duration::from_millis(5))
            .unwrap();
        let (loaded, loaded_metrics, duration) = checkpoint.load(7).unwrap().unwrap();
        assert_eq!(loaded, result);
        assert_eq!(loaded_metrics, metrics);
        assert_eq!(duration, Duration::from_millis(5));
        assert!(checkpoint.load(8).unwrap().is_none());
        fs::remove_dir_all(&dir).unwrap();
    }
}
