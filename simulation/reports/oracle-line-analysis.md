# Bello goldfish: oracle optimal-line analysis (Dec 21, 2026)

Matthew's request: replay each seed with full information (known library order, every
future draw), search for the fastest line, and use the gap to the policy to find
behaviors the policy is missing. No behavior is adopted on oracle evidence alone: each
candidate is written as a policy rule and kept only if a same-seed A/B shows a gain.

**Headline.** On 200 pilot seeds the full-information oracle wins **1.375 own turns
earlier** than the policy (mean 9.03 -> 7.655). Gains are 1 turn on 84 seeds and 2+ on 72.
Almost all of that gap comes from **foresight**, not skill. When each oracle deviation is
re-scored with the unseen library resampled (no future knowledge), the positive part
adds up to at most **~0.38 turns per seed**, and most behaviors average +0.05 to +0.15
per decision. Two of the candidate rules passed the A/B and are now policy:

| Rule (adopted) | 2k same seeds | 9,999 same seeds | Held-out seeds 2001-9999 |
|---|---|---|---|
| Baseline (new seed-pure RNG, no rule change) | 9.204, hash 7d6db03d | 9.223, by t10 87.55%, hash e542f6e2 | 9.228 |
| + land-drop ranking | 9.146 | 9.144 | 9.144 |
| + Immortal Sun / Forsaken Monument first | 9.166 | 9.188 | 9.194 |
| **Both (committed)** | **9.107, by t10 88.4%, hash 105b3e8f** | **9.113, by t10 88.96%, median 9, p95 12, hash 4165446b, 56.6 s** | **9.114** |

Two candidates were rejected because the gain was noise: library-search ranking against
battlefield colors (2k +0.009, 9,999 −0.002) and casting The Mightstone and Weakstone
after other ramp (2k −0.001). These two hashes changed from the previous report for a
known reason: the RNG redesign below changes every game's shuffles. It is not a policy
change. Old 2k b15995ea (9.2025) became 7d6db03d (9.204). Old 9,999 83a647cb (9.2169)
became e542f6e2 (9.223). Both are the same policy on fresh shuffles.

## 1. Determinism: randomness is a pure function of the seed

### Audit (before this slice)

`GameState.rng` was a single sequential xorshift stream. Every random outcome took the
next value from it, so one extra or missing draw anywhere changed every later shuffle.
For example, cracking a fetch land instead of playing a basic changed every draw for the
rest of the game, through all later shuffles. A counterfactual branch therefore
re-randomized the whole future. Every use of randomness:

| Use | Where | Now |
|---|---|---|
| Opening library shuffle | `prepare_game` -> `GameState::shuffle_library` | `RngStream::LibraryShuffle(player)`, keyed |
| Mulligan reshuffles | `london_mulligan` | same stream, keyed |
| Library searches then shuffle (fetches, Farseek/Nature's Lore/Three Visits, Finale, Moonsilver Key, metalcraft tutor, engine searches) | `shuffle_library` everywhere | same stream, keyed |
| Discover: rest on the bottom in a random order | `resolve_discover` | `RngStream::BottomOrder`, keyed |
| Cosmic Cube: rest on the bottom in a random order | `resolve_cosmic_cube_trigger` | `RngStream::BottomOrder`, keyed |
| Mulligan bottoming | `bottom_after_mulligan` | deterministic policy rule (no randomness) |
| Random discards (Gamble, Reckless Handling) | `random_spells::cast_random_tutor` | `RngStream::RandomDiscard`, keyed pick (`choose_keyed`; added Dec 21 in the random-spells slice) |
| Tibalt's Trickery: 1, 2, or 3 at random; exiled cards to the bottom | `random_spells::resolve_trickery` | `RngStream::RandomNumber`; `RngStream::BottomOrder`, keyed |
| Chaos Warp | — | never cast (`is_held_removal_instant`), so it draws no randomness |
| Bounded random choice | `DeterministicRng::choose_index` | `RngStream::Choice`. The goldfish never calls it; it exists for engine/tests |
| Opponent predictor, every policy choice | `opponent.rs`, `goldfish.rs` | deterministic (no sampling anywhere) |

### Design (`simulation/src/game.rs`)

- `DeterministicRng` holds only the seed and a draw counter for each `RngStream`. There is
  no hidden state. Outcome *k* of stream *s* comes from `mix64(seed, s, k)` (SplitMix64
  finalizer), so drawing from one stream never moves another.
- **Keyed shuffles** (`shuffle_keyed`): each card gets the key
  `hash(seed, stream, index, card id)` and the cards are sorted by key. This gives a
  uniform permutation. Two branches that both reach library shuffle number *k* keep every
  card they share in the same relative order, even if they hold different card sets
  (because one fetched a Forest and the other a Mountain). A counterfactual changes only
  the draws it actually causes.
- Policy and oracle use the same streams. With the same seed and the same decisions the
  game is identical and can be replayed. The decision tape (below) stores decisions
  only, never random state.
- Counterfactual resampling (oracle analysis only): `set_salt` re-keys every later
  library shuffle from `(seed, salt)`. This draws a fresh sample of the library the
  player cannot see, and leaves everything before that point unchanged.

### Tests (all pass)

- `game::tests::rng_streams_are_split_and_keyed_shuffles_are_branch_isolated`: replay
  equality; drawing from the BottomOrder and Choice streams leaves library shuffles
  unchanged; a shuffle of a subset keeps the subset's relative order; seeds and players
  differ.
- `goldfish::oracle_search::tests::oracle_replay_is_a_pure_function_of_seed_and_script`:
  replaying the same seed and script gives an identical result, decision log, per-turn
  progress and library order, both for the policy line and for a deviating line.
- `…::oracle_policy_line_matches_the_benchmark_game`: the tape is transparent. In oracle
  mode the policy line is the benchmark game, and every recorded decision is the policy's
  option. The search re-checks this on every seed: `search_seed` bails if the oracle-mode
  policy line differs from `simulate_with_metrics`. All 200 pilot seeds passed.
- `…::oracle_branches_share_library_order_at_equal_shuffle_counts`: real Bello games.
  10 deviations × 3 seeds, compared at every turn end where the two lines have shuffled
  equally often. Shared cards keep their relative order (branch isolation), apart from
  at most 10 cards a decision placed itself: the longest common subsequence must cover
  all but 10 of the ~70 cards, where a re-randomized library would share only about 17.
- `…::oracle_resampling_changes_only_the_unseen_future`: a resample keeps the game up to
  the decision, can be replayed, changes the later library, and gives the policy's own
  choice an expected gain of exactly 0.
- With no tape installed, the benchmark is unchanged: before and after the tape hooks
  were added, 2k hash 7d6db03d was reproduced exactly.

## 2. Oracle search (`simulation/src/goldfish/oracle.rs`, `oracle_search.rs`)

**Decision tape.** The policy now routes its choices through `oracle::decide` at seven
decision kinds. At each one it lists its options with its own choice first:

| Kind | Options offered to the oracle |
|---|---|
| mulligan | keep / mulligan (every non-forced mulligan step) |
| bottom | each distinct card name in hand |
| land | each distinct playable land name (a land playable from exile keeps priority) |
| cast | each distinct affordable spell (commander included), or **hold** (cast nothing more this main phase) |
| search | the policy's pick or up to 8 other distinct matching library cards |
| discard | each distinct card name in hand at cleanup |
| gate | do / skip, for the rest of the phase: Aggravated Assault, Hanweir haste, Finale pump/tutor, Coercive Portal, equip, last-resort spells, policy activations |

With no tape (the benchmark), `decide` returns 0 and builds no labels, so the policy runs
unchanged and at no extra cost. A gate first probes the action on a clone with the tape
suspended. The decision is recorded only if the policy would actually take the action.

**Line = script prefix.** A line is a list of override indices; every decision after the
list follows the policy. A line is evaluated by deterministic replay from the seed, which
is how the oracle "knows" the library order and every future draw.

**Search.** Beam search over discrepancies from the policy line (limited discrepancy
search). Pilot settings: depth 4, beam 8, budget 3,000 evaluations per seed.

- Depth 1 is **exhaustive**: every alternative option at every decision before the
  policy's win turn, each played out to that turn. This always completes.
- Each deeper level expands the 8 best lines at every decision after their last
  deviation, capped at the incumbent's win turn.
- Objective: earliest win turn first. Ties go to more damage progress by the end of the
  turn before (a defeated opponent counts 1,000; otherwise max(life lost,
  commander damage scaled to 40)), then to cumulative progress.
- Minimization: deviations in the best line are reverted greedily as long as the win turn
  holds. Every deviation that remains is needed for that win turn. Mean raw deviations
  per gaining line: 2.77, minimized: 1.86.

**Completeness (stated honestly).** The result is the **best line found** within the
instrumented decision space. It is **not proven optimal**:

- Depth 1 was exhaustive on all 200 seeds. Depth 4 was reached on 199 seeds; one seed
  hit the budget at depth 3.
- Lines needing 5+ deviations, or deviations outside the beam's top 8, are not explored.
- Outside the search space entirely:
  - casting cards the policy never casts (held interaction, Etali, Urza's Saga, random
    spells);
  - attack/no-attack choices and attacker allocation (combat follows the policy);
  - tapping for mana differently (the oracle can only pick among cards payable from the
    pool the policy tapped for its own pick);
  - X values;
  - activation targets.

The oracle's gains are therefore a **lower bound** on what perfect information is worth,
and the no-foresight estimates below are a lower bound on what perfect *play* is worth
inside this space.

**Compute (pilot).** The VM's CPU quota allows about 1.4 cores for this work: CPU
pressure stays near 70% with 4 runnable processes and about half the CPU idle. Measured
on the 80 seeds that finished before a parallel build started:

- 18.0 s wall per seed (median 17.0 s, p95 32.3 s, max 85.8 s);
- 991 evaluations per seed at about 18 ms each. Oracle-mode games cost about 3× a
  benchmark game, because of gate probes and labels;
- 200 seeds took about 80 min wall, as 4 single-threaded processes.

The in-process threads only reached about 1.4 cores, the same as the processes, so the
quota is the limit, not lock contention. **Scaling:**

- At pilot settings, 2k seeds would take about 13 h and 10k about 67 h. Neither was run.
- The cheap mode would be depth 1 only, with 8 resample salts: about 3 s CPU per seed,
  so 2k in about 1.2 h. See §6.

## 3. Results (200 pilot seeds, policy before this slice's rules)

- Policy mean 9.03, oracle mean 7.655, gain 1.375. Gain by seed:
  - 0 turns: 44 seeds
  - 1 turn: 84
  - 2 turns: 46
  - 3 turns: 16
  - 4 turns: 4
  - 5 turns: 3
  - 6 turns: 1
  - 7 turns: 2
- The gain grows with how slow the policy was:

  | Policy win turn | Seeds | Mean gain |
  |---|---|---|
  | 7 | 9 | 0.33 |
  | 8 | 63 | 0.76 |
  | 9 | 76 | 1.16 |
  | 10 | 33 | 1.94 |
  | 11 | 7 | 2.86 |
  | 12 | 5 | 3.6 |
  | 13–14 | 6 | 5–6 |

  The oracle mostly rescues bad-luck games, the same thing perfect mulligans would do.
- **Only 13 of 156 gaining lines shuffle the library as often as the policy.** In the
  other 143, the oracle's line shuffles at a different time (a fetch instead of a basic, a
  search spell cast earlier, a mulligan), so it draws a different future. That future is
  *known* to the oracle. If the oracle's gain is counted only on shuffle-preserving
  seeds, the oracle mean is 8.955, a gain of just 0.075.

## 4. Diff mining: behaviors, frequency, and the foresight test

Each deviation is classified into a named behavior. "Known gain" is the turn gain in the
oracle's own game. "Expected gain" re-scores the same decision with no foresight: the
library the player cannot see is reshuffled right after the decision with 16 independent
salts, the policy's choice and the deviation share each sample (common random numbers),
and both continue with the policy afterwards. The checks cover each minimized oracle
deviation and the 6 best single deviations per seed. The expected gain is the honest
estimate of what a policy rule could capture at that decision.

| Behavior | Oracle-line seeds | Mean known gain | Single-deviation gain seeds | Checked decisions | **Expected gain (no foresight)** | +/− decisions | Verdict |
|---|---|---|---|---|---|---|---|
| cast: a different affordable spell first | 59 | 1.75 | 51 | 128 | **+0.152** | 74/30 | real; engine-first rule **adopted** |
| mulligan: mulligan a hand the policy keeps | 49 | 2.47 | 45 | 60 | +0.001 | 31/29 | **foresight** (knows the next 7) |
| land: fetch instead of a non-fetch | 28 | 1.64 | 41 | 75 | +0.087 | 38/28 | mostly foresight (re-rolls the draws) |
| land: non-fetch instead of a fetch | 21 | 1.81 | 33 | 60 | +0.032 | 29/20 | mostly foresight |
| land: other non-fetch land | 20 | 1.65 | 27 | 58 | **+0.141** | 40/14 | real; land-ranking rule **adopted** |
| cast: hold (cast nothing more this phase) | 19 | 1.47 | 37 | 57 | +0.052 | 24/29 | mixed; card-specific (see below) |
| search: find a different card | 16 | 1.94 | 18 | 27 | +0.174 | 14/10 | small sample; ranking rule **rejected** by A/B |
| cleanup: discard a different card | 15 | 1.47 | 23 | 54 | +0.148 | 30/11 | candidate, not yet tested (§6) |
| mulligan: keep a hand the policy mulligans | 12 | 1.92 | 19 | 27 | **−0.382** | 12/15 | **foresight**; the policy's mulligans are right |
| mulligan: bottom a different card | 10 | 2.40 | 14 | 38 | −0.087 | 18/19 | **foresight** |
| land: other fetch | 3 | 1.33 | 4 | 8 | +0.109 | 6/1 | too rare |
| skip a gated action (last resort, activation, Finale tutor, Assault) | 5 | 2.0 | 12 | 10 | ~0 | 5/3 | too rare |

### Named behaviors

1. **Engine before threat (adopted).** The policy cast the highest mana value first, so
   Tyrranax Rex, Ghalta or Coveted Jewel went down ahead of The Immortal Sun or Forsaken
   Monument. The oracle cast the engines first: Tyrranax Rex -> Forsaken Monument
   (×3, +1.06 expected in the first check), Ghalta/Coveted Jewel/Mightstone -> The
   Immortal Sun. The Immortal Sun makes every later spell cost {1} less and pumps every
   creature. Monument pumps the colorless creatures Bello animates and doubles {C}. Rule:
   `is_engine_first_card` sorts them ahead of everything in `cast_priority_order`.
   - Measured: 2k 9.204 -> 9.166, 9,999 9.223 -> 9.188.
   - The Immortal Sun alone: 2k 9.1825.
   - Needs no future knowledge.
2. **Color-aware land drop (adopted).** The policy played the first land in hand order. The
   oracle played the land that unlocks the colors the hand needs: Inventors' Fair ->
   Mana Confluence, Mountain -> Forest on turn 1, Boseiju -> Taiga, Horizon of Progress
   -> Mountain. Rule: `best_land_drop` ranks by (1) enters untapped, (2) colored symbols
   needed by castable hand cards (and the commander) that no permanent already makes,
   (3) number of colors, with hand order as the tiebreak. A fetch counts the colors it
   can find in the library now. A land playable from exile still goes first.
   - Measured: 2k 9.204 -> 9.146, 9,999 9.223 -> 9.144, held-out 9.228 -> 9.144.
   - Needs no future knowledge: the hand, the battlefield and the library contents a
     fetch would search are all visible.
3. **Mightstone demotion (rejected).** "The Mightstone and Weakstone -> X" is the most
   frequent single cast deviation (Mole Module, Monument, Stone Calendar, Cosmic Cube,
   Farseek). Demoting it below other ramp measured 2k 9.204 -> 9.203. The oracle's
   choices among these depend on the draws that follow, so there is no reliable rule.
4. **Search target by battlefield colors (rejected).** The oracle searched for a basic
   (Forest/Mountain) instead of Taiga or Stomping Ground. Ranking search targets by colors
   not yet on the battlefield measured 2k +0.009 and 9,999 −0.002, which is noise.
5. **Hold specific cheap permanents (candidate, not tested).** Holding Lotus Petal
   (×3, +1.19 total), Birds of Paradise (×2, +1.25) and Trumpeting Carnosaur (×2, +1.0)
   shows a positive expected gain. Holding Bello itself (−1.12) or Rampant Growth/Farseek
   (−1.0, −0.31) is negative. The likely mechanism is keeping Petal's one-shot mana for
   the Bello turn. That needs a per-card rule plus a "would this unlock a cast now"
   check; see §6.
6. **Mulligans and bottoming (foresight, flagged).** Every gain from flipping a mulligan
   decision or choosing a different card to bottom depends on knowing the next 7 cards or
   the order of the bottomed cards. Expected gains are +0.001, −0.382 and −0.087. The
   current mulligan rule (`london_mulligan`) is confirmed: keeping hands it mulligans is
   strongly negative without foresight.
7. **Fetch timing (mostly foresight, flagged).** Fetch vs non-fetch flips gain because
   the shuffle re-rolls a future the oracle has already seen. Expected gains are +0.087
   and +0.032, and their +/− split is close to even.

### Behaviors that secretly need future knowledge

- mulligan keep/mulligan flips;
- bottom choice;
- fetch-vs-basic timing;
- most "different spell first" choices among ramp of similar value, such as the
  Mightstone alternatives;
- "hold" on search spells.

In each of these, the known gain comes from drawing a different (known) card, not from
the decision's own value. The resampled expected gain separates the two, and §4 lists it
for every behavior.

## 5. Gates for this slice

- `cargo fmt --check`: passed.
- `cargo clippy --all-targets -D warnings`: passed.
- `cargo test`: passed (677 lib tests plus integration suites). The first full run on
  resume found 38 failures, fixed in this slice: the per-stream RNG counters were a map
  with enum keys and could not be serialized to JSON (35 scenario snapshot tests); the
  replay assertion in the RNG test cloned the generator after drawing from it; the
  branch-isolation test assumed exact relative order, which cards a decision places
  itself (mulligan bottoms, "rest on the bottom") break; and a latent Mana Vault bug: the
  untap payment resolved pending abilities mid-payment, so a second Vault's upkeep trigger
  tapped sources the first plan still needed. The new shuffles exposed that bug on test
  seed 12. Mana-ability triggers now wait until the payment is complete. Bello hashes are
  unchanged.
- Python tests: 35/35 passed; `scripts/oracle_analysis.py` compiles.
- verify-phase1: passed (no failures).
- 2k and 9,999 hashes reproduced exactly between the experiment build and the committed
  build: 105b3e8f (`--games 2000 --max-turns 20`) and 4165446b (`--games 9999
  --max-turns 25`).
- The 9,999 run took 56.6 s, under the 60 s gate (that gate applies to 10,000 games).
  The 9,999 run had 4 empty-library games (baseline 3) and no turn-limit runs.

Reproduce:

```
simulation/target/release/cic-sim oracle-goldfish simulation/reports/dumpster-dig.compile.json \
  --first-seed 1 --seeds 50 --depth 4 --beam 8 --budget 3000 --threads 1 --salts 16 \
  --output /tmp/oracle/p200-0.jsonl     # x4 processes: first seeds 1, 51, 101, 151
python3 scripts/oracle_analysis.py /tmp/oracle/pilot200.jsonl --json analysis.json
```

## 6. Next steps (not done in this slice)

1. **Residual oracle on the new policy at 2k**, depth 1 + checks (about 1.2 h at this
   VM's quota). This measures what is left after the two rules and gives larger samples
   for the hold, discard and search behaviors.
2. **Lotus Petal / Birds hold rule.** Cast them only when their mana completes a payment
   this phase, or when no other cast is affordable. Validate on 2k.
3. **Discard ranking** at cleanup (+0.148 expected, 30/11). Discard surplus lands and
   high-MV uncastables before castable spells. Validate on 2k.
4. **Widen the oracle.** Add combat (attack / hold back / allocation), mana-source choice,
   X values and held cards to the search space. Today's oracle gain is only a lower bound.
