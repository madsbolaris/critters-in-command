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

## 2. Architecture (slice 2): planner layer on the verified engine

New module `simulation/src/goldfish/planner/` (commands `benchmark-planner`, `planner-coverage`):

- **Engine drives every rule.** Each land play, mana activation, cast (including the
  commander from the command zone with tax, CR 903.8), resolution, trigger, combat damage
  and state-based player loss is an `engine::GameState` call. The planner only chooses: land,
  mana sources (`mana::solve`, an exact cover of the engine's probed mana abilities), spell,
  search result, attackers and defenders. No card is re-implemented.
- **Fail closed.** `coverage::coverage` classifies every distinct card before any game.
  Supported means every ability's trigger event is one the turn loop raises and every resolving
  effect is in the reviewed `effects::resolution_choice` list. Anything else is *unsupported*,
  and `benchmark-planner` refuses the deck, naming each gap. Deliberate holds need an entry in
  `HELD_BY_POLICY` and in the shortcut audit (none yet). At run time, unclassified
  resolutions, engine refusals of a planned action, extra combat phases and loops beyond 500
  actions stop the run with the seed.
- **Determinism and seed purity.** A game is a pure function of (deck, seed). The engine RNG is
  seeded per game, and cards are registered in deck order exactly like `goldfish::prepare_game`.
  The same `london_mulligan` is used, so the library order and opening hand are identical to
  the old runtime for every seed (unit test
  `opening_library_and_hand_match_the_old_runtime_for_the_same_seed`), which makes the
  before/after deltas paired per seed.
- **Mulligan model:** shared with the old runtime (unchanged).
- **Metrics:** the same `GameMetrics` / `deck_metrics` instrumentation (knockouts, pressure,
  resources) is filled from engine state.
- **Opponent predictor / versus profiles:** not yet ported. The planner's opponents are
  passive (audit P1). Porting them is a later slice (goal 5).
- **Approximations:** P1–P9 in `shortcut-audit.md` ("Planner (engine rebuild)").

Smoke result at this commit (`reports/planner-coverage.md`):

| Deck | Distinct cards | Supported | Unsupported | `benchmark-planner` |
|---|---:|---:|---:|---|
| Bello (Dumpster Dig) | 92 | 25 | 67 | refused (fail closed, lists all 67) |
| Baylen | 86 | 29 | 57 | refused |

Biggest gap families for Bello: 18 instants/sorceries (no spell casting yet), activated
abilities (Belbe's Portal, Quicksilver Amulet, equipment and the like), fetch lands (P9, a
false negative), untriggered events (saga chapters, beginning of combat, tapped-for-mana
variants), and choice resolutions (Discover, vote, modal, exile-and-cast). Bello on the new
engine (goal 3) means closing these families one by one. Each one is driven by engine calls;
none is stubbed.

Unit tests (`planner/tests.rs`): a vanilla deck is fully supported and wins every game;
games are pure functions of the seed; the opening library and hand match the old runtime;
the commander is cast from the command zone with tax on the engine; coverage refuses
unsupported cards by name; and the Bello and Baylen coverage reports name every gap.
