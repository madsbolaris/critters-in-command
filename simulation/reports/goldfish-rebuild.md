# Goldfish rebuild on the verified engine (started Dec 28, 2026)

Decision (Mads, Dec 28, 2026 21:49): rebuild the goldfish loop on the verified main engine
(`engine.rs`) with a planning layer (option 2 of `baylen-goldfish-runtime-gaps.md`), instead of
extending the old runtime (`goldfish.rs`) family by family.

This report tracks the rebuild slice by slice. Every number below is reproducible from the
command next to it; nothing is estimated unless labelled.

## 1. Bello baseline before the rebuild (old runtime, HEAD 59e6286)

Re-run on Dec 28, 2026 with the HEAD binary (frozen copy, release build of 59e6286). All four
result hashes match the committed reports exactly (`metrics.json`, `metrics.md`), so the
baseline is the same games the earlier reports describe.

Commands (seeds 1..N, `--max-turns 40`):

```
cic-sim benchmark-goldfish simulation/reports/dumpster-dig.compile.json --games 2000 --max-turns 40
cic-sim benchmark-versus   simulation/reports/dumpster-dig.compile.json --games 2000 --max-turns 40
cic-sim benchmark-goldfish simulation/reports/dumpster-dig.compile.json --games 9999 --max-turns 40
cic-sim benchmark-versus   simulation/reports/dumpster-dig.compile.json --games 9999 --max-turns 40
```

### Win turn (own turn of the third knockout)

| Run | Games | Mean | Median | p95 | Outcomes | Result hash |
|---|---:|---:|---:|---:|---|---|
| goldfish | 2,000 | 8.3625 | 8 | 10 | 2,000 wins | `500161e1` |
| goldfish | 9,999 | 8.3644 | 8 | 10 | 9,999 wins | `817f89cc` |
| versus | 2,000 | 8.3697 | 8 | 10 | 1,999 wins, 1 deck-out | `4ad209ed` |
| versus | 9,999 | 8.3650 | 8 | 10 | 9,998 wins, 1 deck-out | `9a94c5e3` |

Versus mean / median / p95 are over wins only.

### Knockouts and other metrics (`deck_metrics`)

| Run | First KO mean / med / p95 | Second KO | Third KO (win) | Bello first cast (mean) | First lethal on board (mean) | Kept seven |
|---|---|---|---|---:|---:|---:|
| goldfish 2,000 | 6.6740 / 7 / 8 | 7.7400 / 8 / 10 | 8.3625 / 8 / 10 | 2.8490 | 7.6870 | 31.95% |
| goldfish 9,999 | 6.6745 / 7 / 8 | 7.7477 / 8 / 10 | 8.3644 / 8 / 10 | 2.8687 | 7.6966 | 30.93% |
| versus 2,000 | 6.6265 / 7 / 8 | 7.7200 / 8 / 10 | 8.3697 / 8 / 10 | 2.8375 | 7.6765 | 31.95% |
| versus 9,999 | 6.6247 / 7 / 8 | 7.7269 / 8 / 9 | 8.3650 / 8 / 10 | 2.8575 | 7.6812 | 30.93% |

The full per-turn pressure, resource and interaction tables are in `metrics.md` / `metrics.json`
(unchanged: same hashes). The per-seed win turns of the 9,999-game goldfish run
(`CIC_GAME_LOG`) are kept outside the repository for the paired before/after comparison.

## 2. Architecture (slice 2, in progress)

See section 2 once committed.
