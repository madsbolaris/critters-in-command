# Benchmarking

[Simulator](../README.md) · [Reports](../reports/README.md)

## Goldfish PR reports

Goldfish runs on pushes to `main` and owner-authored PRs from this repository
touching simulator inputs, the two decklists or reporting code. Open **Actions → Goldfish → Summary**
to read the results or download the artifact. **Actions → Goldfish → Run workflow**
also runs it manually on `main`. Main runs update the [benchmark history](../reports/oracle/benchmarks.jsonl).
The personal macOS runner plays Bello and Baylen against
passive opponents with the verified planner, seeds 1 through 9,999, capped at
40 own turns. The report uses the checked-out revision's compiled decks and
rejects stale decklists. Regenerate changed decks with [compile-deck](verification.md).

The report runs `benchmark-planner --report-p59`. Every seed is attempted.
Only the three [documented P59 failures](../reports/research/baylen/baylen-oracle-audit.md)
(Baylen seeds 2048, 4904 and 8291, with their exact Harvestrite Host stack
errors) can be reported separately. If they succeed, they count normally.
`games`, win rates, turn statistics, deck metrics and result hashes cover
valid games only. `failed_seeds` lists excluded seeds and reasons when present.
Wall time includes all attempts. Any other failure stops the job. Without
the flag, `benchmark-planner` still fails on every simulation error.

The runner caches each deck independently under
`~/Library/Caches/critters-in-command/goldfish`. Identical release executable,
compiler, compiled deck and planner arguments reuse the original measurements
(including timings). The planner runs with default policies and no inherited
`CIC_*` overrides. A changed executable invalidates both decks: even the
Baylen helpers participate in shared card coverage. Formatting the Python
report again costs no games.

The report compares against cached measurements for the PR base, the previous
`main` tip on push, or the first parent for manual runs. It includes each
available `*.base.json` in the artifact.
Cargo's release dependency list identifies source and embedded data inputs
for this lookup. Missing baselines are reported, never simulated separately.
For local reuse, add `--cache /path/to/cache --base <commit>` to the command
below after a clean build and checkout. Omit both for a fresh measurement.

The artifact contains `report.md` and the complete `benchmark-planner` outputs
`dumpster-dig.json` and `baylen.json`, including histograms, by-turn rates,
cards held by policy, timings and result hashes. To reproduce from the repo
root with a new output directory:

```bash
(cd simulation && cargo build --release --locked)
python3 scripts/goldfish_report.py goldfish-results --games 9999
```

## Legacy goldfish performance gate

Run the deterministic goldfish performance gate only after every card compiled:

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  benchmark-goldfish simulation/reports/dumpster-dig.compile.json \
  --commander "Bello, Bard of the Brambles" \
  --games 10000 --max-turns 100
```

The commander is selected explicitly; other legendary creatures remain in the
library. The command refuses any deck containing unsupported cards or compiled
semantics not yet executable by the goldfish runtime. Compiler acceptance alone
does not prove a complete game. Unsupported behavior is never avoided by silently
leaving its cards uncast. It reports median and p95 game latency, games per
second, a deterministic result hash, terminal outcome counts, completed-game
counts, and a histogram plus median/p95 of completed-game turn counts.
Runs of 10,000 or more games fail if any game reaches the turn limit: censored
games cannot satisfy the complete-game performance gate.

## Metric definitions

The verified planner reports passive games. The [historical metrics study](../reports/archive/metrics.md)
also measured legacy versus games. Turn distributions count games that reached
the event; `never` counts those that did not. Live averages exclude finished games.

| Group | Measured here |
|---|---|
| Pressure | knockout turns (first, second, third), opponent life lost by turn, combat damage by turn, board power by turn, % of games lethal on board by turn N |
| Resources | mana produced and spent on spells by turn (per turn and cumulative), lands on the battlefield, land-drop hit rate |
| Access | cards drawn by turn, Bello's first-cast turn distribution, mulligan steps and keep rate |
| Interaction (versus) | interaction spells cast by each side, permanents they removed, times Bello left the battlefield (removals suffered), versus-minus-goldfish deltas |
| Resilience (basics) | deck-out rate, commander recasts per game |
