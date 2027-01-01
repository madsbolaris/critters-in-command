# Baylen oracle audit: when to draw, pump, or tap tokens for mana (Dec 31, 2026; revised Jan 1, 2027)

Baylen, the Haymaker planner goldfish (`baylen.compile.json`, `benchmark-planner --commander
"Baylen, the Haymaker" --max-turns 40`). Lower is better everywhere: numbers are own win
turns. Every A/B is **paired on the same seeds** (`CIC_SEED_OFFSET`, per-seed game logs) and
reports delta ± SE, t, and changed / faster / slower seeds. Method follows
`oracle-line-analysis.md` and `mulligan-oracle-audit.md`: no rule is adopted on hindsight;
it is screened on one seed set, the winner is picked there, and it is then **re-measured on
fresh disjoint seeds** before adoption, to guard against the winner's curse.

> **Revision (Jan 1, 2027).** A review of the first version found that **Baylen's pump did
> nothing**: the three +1/+1 counters were added only to the engine's legacy permanent entry,
> and the next zone sync rebuilt that entry from the shared game object without them (131 of
> 131 same-turn pump pairs showed no power change; 0 of 7 "lethal" pumps won the turn). Every
> pump figure in the first version therefore measured "stop tapping four tokens for nothing".
> This revision fixes the engine (§0), makes the lethal test per opponent, keeps the new rules
> out of head-to-head games, re-screens the pump arms with a working pump (§3) and re-measures
> the finalists and the final rows on the fixed binary (§4, §5). Superseded figures are kept
> only where marked.

## Headline

| | 2,000 mean / median / p95 | 9,999 mean / median / p95 | hash 2k / 9,999 |
|---|---|---|---|
| slice 43 (broken pump; `CIC_PLANNER_TOKENS=p24`) | 10.0120 / 10 / 13 | 10.0300 / 10 / 13 | 0d4904a4 / 93e440ad |
| engine fix only (`CIC_PLANNER_TOKENS=p24`, working pump) | 9.9640 / 10 / 13 | not run | 00325caa / – |
| round-1 default (working pump, no draw guard; superseded) | 9.7025 / 9 / 13 | 9.7131 / 9 / 13 | none |
| **after (adopted default with draw guard, working pump)** | **9.6845 / 9 / 13** | **9.6934 / 9 / 13** | none (see below) |

No hash for the adopted default: 3 of 9,999 seeds (2048, 4904, 8291; none in 1..2000) fail
closed on the stack guard (Known limitation, §5a), so the 9,999 benchmark exits 1 with no
summary. The 9,999 row is rebuilt from the per-seed checkpoints (9,996 seeds) plus the 3
failed seeds counted as turn 41. The 1..2000 row has no failures, but it comes from the same
checkpointed 9,999 run (1..2000 is its first block), so it has no separate hash either.

**Adopted rule (P24 revised, goldfish only):** a precombat Baylen draw may tap tokens that could
attack, lowest power first, and the pump (+3 counters, trample) fires only when the three
counters turn an attack that does not kill every living opponent into one that does, under
the planner's own per-opponent attack assignment. Since critic round 2 (§4a), a precombat draw
also keeps the would-be attackers while the attack (double strike counted twice) already kills
every opponent. On fresh seeds 401..2400 (not used for
screening), paired against the same binary with the slice-13 rule (`p24`, working pump), the
delta is **−0.244 ± 0.024 turns (t −10.0)**, 476 seeds faster and 162 slower; against slice 43
it is −0.285 ± 0.025 (t −11.4). Seed 2048 fails closed under the adopted rule and counts as
turn 41 (see "Known limitation"); without it the delta against `p24` is −0.260 ± 0.019
(t −13.8). (Without the draw guard, the round-1 rule: −0.228 ± 0.025, t −9.3; §4.)

Mads's question has a short answer. **Draw more (but never with the attackers of an attack that
already kills everyone), and pump only for the kill.** With a working
pump, the slice-13 policy pumped 334 times on 400 seeds; only 7 of those pumps turned the
attack lethal (all 7 won that turn). The other 327 put three counters and trample on Baylen
without ending the game that turn. Spent on draws instead, the same tokens dig toward
Craterhoof Behemoth and the token engines, which is what wins. Pumping only for lethal beats
pumping whenever Baylen can attack by −0.08 turns on the screen and −0.05 to −0.06 on fresh
seeds; against never pumping it is a tie on the screen (2 seeds faster, t −1.4), so it is
kept because it is weakly dominant by construction (it fires only when it wins the combat),
not because it measured better than `pump=never`.

## 0. Engine fix: the pump's counters now land

`Effect::AddCountersToSource` (`engine.rs`, `{tap four tokens}: put three +1/+1 counters on
Baylen…`) incremented only the legacy `permanents` entry. For a registered source (every
planner permanent), `sync_zone_counts` rebuilds that entry from the shared game object, so the
counters vanished at the next sync. Now the counters are also added to the game object
(`game.add_counter`, checked addition that fails closed on overflow). The same engine test
also pins the `RemoveCounters` +1/+1 cost on a registered source (game object and legacy entry
agree after the sync). A source that has left the battlefield
still gets no counters (CR 608.2b; documented, not silent for a present source).

- Tests: `plus_one_counters_on_a_registered_source_survive_the_sync` (engine; power 4 after a
  3-counter activation and a sync) and `baylen_pump_adds_three_power_on_the_verified_engine`
  (planner; Baylen's power +3 after one pump). Both fail on the old code.
- Census check on the fixed binary: 118 of 118 same-turn pump pairs show +3 power (was 0 of
  131); 7 of 7 pumps that made the attack lethal by total power under `p24` win that turn (was
  0 of 9).
- Effect on the slice-13 rule: `p24` on the fixed binary is −0.0575 (t −4.7, 24 faster / 1
  slower) on seeds 1..400 and −0.048 ± 0.005 (t −9.8, 96 faster / 1 slower) on 1..2000 against slice 43. That is the
  engine fix alone.
- Other counter effects: this was the only engine path that added +1/+1 counters to the
  legacy entry alone; the other +1/+1 sources already call `game.add_counter`, and wish,
  burden, lore and loyalty counters live only on the game object (an unregistered source
  fails closed).

## 1. What this audit's machinery covers (and doesn't)

The Bello analysis had an oracle tape: a full-knowledge search over the real library
order. The Baylen planner has none. There is no oracle search for the planner runtime, so
"oracle gap" here means a **policy-variant screen**. Each tap-tokens decision rule is
replaced by an alternative, and the whole game is replayed on the same seeds. That measures
how much the *rule* costs. It does not measure the gap to an optimal line, and it cannot
find a better line that no screened rule describes. In particular:

- it does not look ahead (no "draw now because next turn's Craterhoof needs X");
- it does not value individual cards (which token, which drawn card);
- mulligan, cast order, token makers and convoke were **not** screened (see §6).

Instrumentation is `CIC_BAYLEN_CENSUS=path` (`planner/census.rs`, observation only, no game or
hash change). It writes one JSON line per own turn: tap-tokens activations and casts in
order, spare tokens at each decision, at combat and at end of turn, the cards each draw
found, and for every pump the power and the opponents' life. Token mana in casts counts the
mana-solver payments only (convoke taps and activated-ability payments are not counted; this
affects only the descriptive tables). The analysis scripts are `census.py`, `chain.py`,
`pumpcheck.py` and `ab.py`, kept under the coordinator's `claude-resume/baylen-wip/` (not in
the repository).

## 2. Census: the slice-13 policy with a working pump (seeds 1..400)

| | per game | games with ≥1 |
|---|---|---|
| draw activations | 0.51 | 128 / 400 |
| pump activations | 0.84 | 149 / 400 |
| casts paid partly with token mana | 0.82 | 185 / 400 |

- **Draws are rare and late.** 272 of 400 games never drew. There were 2,861 turns with Baylen
  on the battlefield, and 2,694 of them had no draw. Spare tokens before a draw: mean 4.4,
  mostly exactly 3. Draws fell mostly on own turns 7–8. Precombat 108, postcombat 96.
- **Chains are short.** Draws per Baylen turn: 147 turns with 1, 10 with 2, 7 with 3,
  2 with 4, 1 with 8. After a draw, the next action was the end of the phase 139 times, a cast
  49 times and another draw 16 times. 46 drawn cards were cast the same turn, and 20 of those
  casts led to a further draw. Of 204 drawn cards: 73 lands, 47 nonland cast or left the hand
  the same turn, 84 kept.
- **Tokens sit idle.** At combat, a mean 2.2 untapped tokens could attack, but the spare pool
  for a draw was only 0.45, because precombat attackers were excluded from it. At end of turn,
  0.83 tokens were untapped on average (46 turns ended with 10+ untapped).
- **Pumps rarely matter, even when they work.** Of 334 pumps, only **7** turned an attack
  lethal (by total power; all 7 won that turn). The margin (opponents' life − power before the
  pump) had a median far above 3. Games with a pump won on turn 10.23 on average, against 9.85
  without.
- **Token mana helps.** 327 casts took 470 mana from tokens (top: Hare Apparent 76,
  Eladamri's Call 16, Craterhoof 15). Games with a token-mana cast won on turn 9.65, against
  10.28 without. This correlation is confounded with board size, but the `no-mana` screen arm
  below agrees in direction.

Win turn with ≥1 draw was 9.77 (n 128), against 10.10 without. Again, this is a correlation;
the A/B arms below measure the causal effect.

### The round-1 policy on the same seeds (catt, 1..400, working pump; pre-guard, superseded by §4a)

| | slice 13 (P24) | round-1 catt |
|---|---|---|
| draws / game | 0.51 | **3.47** (273 games ≥1) |
| pumps / game | 0.84 | **0.005** (2 pumps, both lethal, both won that turn) |
| casts with token mana / game | 0.82 | 1.30 |
| spare tokens before a draw (mean) | 4.4 | 8.2 |
| Baylen turns with ≥2 draws | 20 | 326 |
| drawn cards cast the same turn | 46 | 391 (238 → another draw) |
| precombat / postcombat draws | 108 / 96 | 1,351 / 37 |
| tokens that could attack at combat (mean) | 2.18 | 1.10 |

The chain Mads asked about does happen under the round-1 rule (the adopted default adds only
the §4a draw guard): draw, cast the drawn token
maker, then draw again with the new tokens. It happened 238 times on 400 seeds, against 20
before. Attacks are smaller (1.1 token attackers, down from 2.2), yet games end 0.32 turns
sooner on these seeds than under the slice-13 rule with a working pump.

## 3. Screen (seeds 1..400)

### 3a. Re-screen with a working pump (fixed binary; base = `p24` on the same binary)

Base mean 9.9900 (`p24`); slice 43 on these seeds 10.0475. Each arm is a
`CIC_PLANNER_TOKENS` value on top of `p24` (the switches are applied to the current default
otherwise, so `p24,` is needed to reproduce an arm exactly).

| arm | switches | vs `p24` (working pump) | t | changed (faster / slower) | vs slice 43 |
|---|---|---|---|---|---|
| p24 | `p24` | 0 | | 0 | −0.0575 ± 0.012 (t −4.7) |
| pnever | `p24,pump=never` | −0.075 ± 0.020 | −3.70 | 51 (39 / 12) | −0.133 |
| plethal | `p24,pump=lethal` | −0.080 ± 0.020 | −4.01 | 49 (39 / 10) | −0.138 |
| dattalways | `p24,draw-attackers` | −0.245 ± 0.045 | −5.42 | 105 (78 / 27) | −0.303 |
| dattnever | `p24,draw-attackers,pump=never` | −0.320 ± 0.049 | −6.48 | 126 (97 / 29) | −0.378 |
| **catt** | **`p24,draw-attackers,pump=lethal`** (round-1 default, pre-guard; superseded by §4a) | **−0.320 ± 0.049** | **−6.48** | 126 (97 / 29) | **−0.378 ± 0.052 (t −7.3)** |

- **A working pump is still mostly a waste.** Pumping whenever Baylen can attack loses to both
  `pump=never` and `pump=lethal` by about 0.08 turns, alone or with `draw-attackers` (catt vs
  dattalways −0.075 ± 0.018, t −4.2).
- **`lethal` vs `never`** is a near-tie: plethal is 2 seeds faster than pnever (−0.005 ± 0.0035,
  t −1.4); catt and dattnever are identical on all 400 seeds (the 2 lethal pumps under catt won
  a turn the draws would also have won). `pump=lethal` is kept because it can only fire when
  the pump makes the combat kill everyone; it was not separately re-measured against `never` on
  fresh seeds (§4 measures it against always-pump).
- **The lethal test is per opponent** (`tokens::attack_kills_all`): the attackers are assigned
  with the planner's own `assign_defenders` and every living opponent must receive at least
  their life. The first version compared total power with total life, which a split attack can
  pass without killing anyone (test `baylen_default_pumps_only_when_every_opponent_dies`).

### 3b. First screen (broken pump; superseded for every pump arm)

Kept for the draw and mana arms, whose conclusions do not depend on the pump (the pump arms
here measured "tap four tokens for nothing" and are superseded by 3a). Base slice 43, mean
10.0475. The screening-only switches (`draw-first=N`, `draw-empty`, `draw-reserve=N`,
`draw-post`, `draw-before-pump`) were removed from the source before any commit; their
"rule" column is a description from the switch names, not a code reference.

| arm | rule | delta ± SE | t | changed (faster / slower) |
|---|---|---|---|---|
| df3 | draw interleaved earlier (before remaining casts) with ≥3 spare | −0.085 ± 0.033 | −2.58 | 84 (55 / 29) |
| df6 | same, threshold 6 | −0.045 ± 0.017 | −2.74 | 32 (23 / 9) |
| dempty | draw first when the hand is empty | −0.013 ± 0.006 | −2.25 | 5 (5 / 0) |
| dr2 | keep 2 tokens in reserve (mana) | +0.058 ± 0.019 | +3.02 | 39 (10 / 29) |
| dr4 | keep 4 tokens in reserve (pump) | +0.065 ± 0.019 | +3.34 | 42 (10 / 32) |
| datt | draw may tap would-be attackers | −0.248 ± 0.047 | −5.30 | 113 (82 / 31) |
| dpost | draw postcombat only | −0.003 ± 0.009 | −0.28 | 10 (5 / 5) |
| mp0 | token-mana penalty 0 (tap tokens for mana freely) | +0.003 ± 0.008 | +0.30 | 11 (5 / 6) |
| mp20 | token-mana penalty 20 (tap tokens last) | +0.000 ± 0.006 | 0.00 | 3 (1 / 2) |
| nomana | never tap tokens for mana | +0.045 ± 0.032 | +1.40 | 69 (23 / 46) |
| cattdf3 | datt + lethal pump + df3 | −0.195 ± 0.054 | −3.64 | 156 (91 / 65) |
| cattdf6 | datt + lethal pump + df6 | −0.295 ± 0.053 | −5.57 | 144 (99 / 45) |

- **Reserving tokens is wrong in both directions.** Holding 2 tokens for mana (dr2) or 4 for
  a pump (dr4) costs +0.06 turns each (dr4 was measured with the broken pump; with a working
  pump that is rarely worth it, §3a, reserving for it is not expected to help).
- **The token-mana penalty is flat.** mp0 and mp20 change nothing measurable; nomana is
  +0.045 (t +1.4). The slice-13 penalty stays.
- **Drawing earlier, in the middle of the casts, loses to drawing with the attackers.** df3
  and df6 help alone, but on top of datt + lethal pump they make it worse. The likely reason,
  not isolated, is that an earlier draw spends tokens the turn's casts would otherwise have
  tapped for mana or convoke. On fresh seeds the first version's cattdf6 also emptied its
  library on 2 of 2,000 seeds (787, 1149).
- The **hand-empty** and **postcombat** variants are noise-level.

## 4. Finalists on fresh disjoint seeds 401..2400 (2,000 / arm, fixed binary)

Seeds 401..2400 were never used for screening, but they did pick the round-1 finalist (catt
over datt and cattdf6, measured with the broken pump; `out/f-catt.ab.txt` for catt, `finals.txt`
for datt and cattdf6, whose catt line is blank), so they are not untouched
for the catt-vs-datt comparison. Seeds 2401..9999 (§5) are untouched. Base `p24` on the fixed
binary, mean 9.9475 (slice 43: 9.9885).

| arm | vs `p24` (working pump) | t | changed (faster / slower) | vs slice 43 | non-wins |
|---|---|---|---|---|---|
| p24 (engine fix only) | 0 | | 0 | −0.041 ± 0.005 (t −9.1), 81 faster / 0 slower | 0 |
| datt (`p24,draw-attackers`, always pump) | −0.181 ± 0.017 | −10.62 | 573 (396 / 177) | −0.222 ± 0.018 (t −12.5) | 0 |
| **catt (round-1 default, pre-guard; superseded by §4a)** | **−0.228 ± 0.025** | **−9.28** | 653 (468 / 185) | **−0.269 ± 0.025 (t −10.7)** | 1 (seed 2048 fails closed, turn 41) |

catt against datt on the same seeds: **−0.048 ± 0.017 (t −2.7)**, 168 faster / 62 slower;
without seed 2048 −0.063 ± 0.009 (t −7.3). Both halves of the round-1 rule replicate out of
sample with a working pump: drawing with would-be attackers (−0.18) and pumping only for the
kill instead of whenever possible (−0.05). The screen estimate for catt was −0.320 against
`p24`; the fresh estimate −0.228 is the expected winner's-curse shrinkage, still at t −9.
(The first version's finalists, measured with the broken pump: catt −0.262, datt −0.178,
cattdf6 −0.168 vs slice 43. Superseded.)

## 4a. Draw guard (critic round 2, Jan 1, 2027): no draw with attackers while the attack is lethal

A second review found that catt sometimes draws with a lethal attack on the board. On seed 8,
three precombat draws tapped 9, then 6, then 3 would-be attackers of an attack that already
killed every opponent; the win slipped from turn 9 to turn 10. On the screen, 29 seeds are
slower under catt than under `p24`, and their summed losses are 0.080 turns per game (0.099 on
fresh seeds 401..2400, 184 slower seeds, seed 2048 excluded). That is a ceiling on what any
fix to the draw rule could recover.

**Rule (`draw-guard`):** a precombat draw taps no would-be attacker while the creatures that
could attack now already kill every living opponent (`attack_damage_kills_all`: each deals its
power, twice with double strike, assigned by the same per-opponent `attack_kills_all` test as
the pump). Without double strike this can never fire in the main phase, because P54
(`lethal_first`, total power against total life) has already ended it. So in this deck it is
the Jetmir, Nexus of Revels case (double strike with nine or more creatures), where the printed
power is below the total life but the damage is not. Like `pump=lethal`, it is meant to keep
only an attack that already wins, but its test uses the planner's `assign_defenders`, which is
not the assignment combat makes later, so it can keep attackers for an attack that then does
not kill everyone that turn. Against the round-1 default on all 9,999 seeds this happened on
8 slower seeds (e.g. 4095), summed loss about 0.0008 turns per game against the −0.020 gain
(§5). It was screened and then re-measured on fresh seeds, against catt on
the same binary (`cic-sim-v7`, where catt without the guard is identical to the §4 catt):

| seeds | vs catt | t | changed (faster / slower) | vs `p24` | slower seeds vs `p24` (summed loss / game) |
|---|---|---|---|---|---|
| screen 1..400 | **−0.030 ± 0.009** | −3.51 | 12 (12 / 0) | −0.350 ± 0.049 (t −7.2) | 21 (0.058; catt 29, 0.080) |
| fresh 401..2400 | **−0.016 ± 0.003** | −5.23 | 38 (35 / 3) | −0.244 ± 0.024 (t −10.0) | 161 (0.088; catt 184, 0.099), 2048 excluded |

It replicates, so **`draw-guard` is part of the default** (`no-draw-guard` turns it off). Seed
2048 still fails closed under the guard (turn 41 in both arms). The guard recovers about a
fifth to a third of the ceiling. In the rest of the slower seeds, the attack before the draws was not
lethal by the guard's test on the current board (otherwise the guard would have kept it), yet
`p24` won that turn with the kept attackers. The mechanism (attack triggers, casts between the
draws, and so on) was not isolated seed by seed. A rule for that needs lookahead (§6).

## 5. Final rows (adopted default, fixed binary)

Paired same-seed deltas (adopted default minus reference, win turn; failed seeds = turn 41).
The slice-43 9,999 seed log lacks seed 7729, so the 9,999 pairings use n = 9,998.

| run | n | mean (reference → adopted) | delta ± SE | t | changed (faster / slower) | non-wins (ref / adopted) |
|---|---|---|---|---|---|---|
| Baylen 1..2000 vs slice 43 | 2,000 | 10.0120 → 9.6845 | **−0.328 ± 0.021** | −15.9 | 668 (525 / 143) | 0 / 0 |
| Baylen 1..2000 vs `p24` (engine fix only) | 2,000 | 9.9640 → 9.6845 | **−0.280 ± 0.020** | −14.1 | 633 (479 / 154) | 0 / 0 |
| Baylen 1..9999 vs slice 43 | 9,998 | 10.0301 → 9.6934 | **−0.337 ± 0.010** | −32.9 | 3,353 (2,721 / 632) | 0 / 3 |
| Baylen 2401..9999 vs slice 43 (never used for screening or finalists) | 7,598 | 10.0401 → 9.6936 | **−0.347 ± 0.011** | −30.3 | 2,553 (2,093 / 460) | 0 / 2 |
| Baylen 1..9999 vs round-1 default (no draw guard) | 9,999 | 9.7131 → 9.6934 | −0.020 ± 0.001 | −13.6 | 213 (205 / 8) | 3 / 3 |
| Baylen 2401..9999 vs round-1 default (no draw guard) | 7,599 | 9.7136 → 9.6935 | −0.020 ± 0.002 | −12.1 | 163 (158 / 5) | 2 / 2 |
| Baylen 401..2400, 9,999 run vs the §4a guard re-measure | 2,000 | 9.7035 → 9.7035 | 0 | | 0 | 1 / 1 |
| Baylen `CIC_PLANNER_TOKENS=p24` 1..2000 (engine fix only) vs slice 43 | 2,000 | 10.0120 → 9.9640 | −0.048 ± 0.005 | −9.8 | 97 (96 / 1) | 0 / 0 (hash 00325caa) |
| Bello 1..2000 vs slice 43 | 2,000 | 8.5865 → 8.5865 | 0 | | 0 | identical, hash 76f325a7 |

The final binary (`cic-sim-v8`, draw guard in the default) reproduces the §4a fresh guard arm
seed for seed on 401..2400, so the 9,999 run and the re-measured rule are the same policy. On
seeds never used for screening (2401..9999) the guard's gain holds at −0.020 (t −12.1),
consistent with the fresh −0.016. The failed seeds are the same three as without the guard
(2048, 4904, 8291; each re-run alone on the final binary: 398, 155 and 85 Harvestrite Host
triggers waiting). On the same binary, `CIC_PLANNER_TOKENS=p24` 1..2000 (hash 00325caa) and Bello
1..2000 (hash 76f325a7) are unchanged. Bello does not use Baylen or the pump.

## 5a. Head-to-head games (goldfish-only rule)

The audit's rules assume passive opponents (the lethal test ignores blockers; a draw taps
would-be attackers although blockers exist). They were measured only in goldfish games, so
head-to-head seats keep the slice-13 rule: `duel::play` sets every seat's `tokens_policy` to
`TokensPolicy::P24` (shortcut audit D5). The engine fix applies everywhere, so the
Bello-vs-Baylen head-to-head (`head-to-head dumpster-dig baylen --games 200 --max-turns 40`)
was re-run (seeds 1..200, seat 0 Bello):

| build | completed | Bello / Baylen wins | on the play (B / Y) | on the draw (B / Y) | mean winner own turns (B / Y) | blocks (B / Y) | blocks declined (B / Y) | attackers held (B / Y) | failed closed | hash |
|---|---|---|---|---|---|---|---|---|---|---|
| slice-43 behaviour (pre-fix binary, `p24`) | 199 / 200 | 167 / 32 | 86 / 18 | 81 / 14 | 6.84 / 7.44 | 101 / 484 | 14 / 53 | 75 / 447 | seed 179 (D7) | ceaff8cf |
| fixed binary (duel seats pinned to P24) | 199 / 200 | 165 / 34 | 85 / 19 | 80 / 15 | 6.85 / 7.38 | 102 / 486 | 16 / 67 | 79 / 485 | seed 179 (D7) | f182e920 |

The draw guard (§4a) does not reach duel seats (P24 has it off): the head-to-head re-run on the
final binary with the guard in the default is identical (hash f182e920, same summary).

So in head-to-head the only change is the working pump (same slice-13 rule): Baylen wins 2
more of 199 games, and it declines more unsupported blocks (67 against 53; D3, counted),
because pumped Baylen now has trample and more power. The slice-41 table in
`goldfish-rebuild.md` (167 / 32, hash 0c18e745) predates slices 42–43 and this fix; a dated
note there points here. The mana solver still reads the process-wide policy
(`tokens::policy()`, default) for `no-mana` / `mana-penalty`; DEFAULT and P24 have the same
mana fields, so duel seats are unaffected (a mana A/B switch set by environment would apply
to duel seats too).

### Known limitation found (not fixed: runtime, not policy; shortcut audit P59)

**Seed 2048** fails closed under the adopted policy on turn 10 with "stack resolution
exceeded 500 objects". The stack still held 398 Harvestrite Host triggers
(`Planner::resolve_stack`'s guard is `ACTION_LIMIT`, 500 per call). This is not a policy
loop. With Parallel Lives and Anointed Procession both out, each token maker creates four
times its tokens, and three Hare Apparents plus the extra draws put about 900 Rabbit
entries into one resolution. The trigger count is finite, but the runtime cannot handle it:
with the guard raised to 20,000 as a debug run, the single game did not finish within 10
minutes, because each resolution answers choices over the whole, growing board. Under P24
the same seed wins on turn 10. This audit does not change the guard or the runtime. The
failure message names the objects still waiting on the stack (diagnostic only;
`resolve_stack`), and the seed counts as a non-win in every figure above. Tracked follow-up
(shortcut audit P59): batch identical Rabbit-entry triggers, or resolve them without
per-object state clones; then restore a 9,999 hash for the default. Until then the default
9,999 Baylen benchmark exits 1 with no summary or hash, and its rows are rebuilt from the
per-seed checkpoints.

**Failed seeds under the adopted default (1..9999):** 2048 (398 Harvestrite Host triggers
waiting), 4904 (155) and 8291 (85), all on the same stack guard. Each fails again when rerun
alone (2048 after 668 s, 4904 after 13 s, 8291 after 8 s), so the failures are
deterministic. In slice 43 all three win (turns 10, 21 and 9).
Under `p24` on the fixed binary, 2048 wins on turn 10; 4904 and 8291 were not run under `p24`.
(The slice-43 log has no row for seed 7729, which is a separate gap.) The benchmark names
only the first failure in its error output, so 4904 and 8291 were found because their
checkpoints are missing and then confirmed by single-seed reruns.

## 6. Not covered (flagged, not screened)

- **Mulligan** (Baylen keeps by the generic planner rule; no Baylen-specific audit).
- **Cast order and token makers** (P3/P22 untouched): the census shows Hare Apparent is the top
  token-mana consumer, and the chain draw → maker → draw is now common, so the order in which
  makers and Baylen draws interleave is the next candidate.
- **Which tokens a draw taps**: `spare_tokens` orders by (creature, power, card id), so a
  summoning-sick 1/1 and a ready 1/1 tie on card id and a draw can tap an attacker while a
  non-attacking token of the same power stays untapped. "Non-attackers first, then attackers
  by lowest power" is at least as good on paper; not screened.
- **Convoke** vs Baylen mana (P24's "convoke never taps a token a Baylen mana option would
  tap" unchanged).
- **Lookahead**: all rules are one-step; no rule values a drawn card or holds tokens for next
  turn's known play. This includes the rest of the draw rule's cost (§4a): after the guard,
  161 fresh seeds are still slower than `p24` (summed loss 0.088 turns per game). In those,
  the draws tapped attackers whose attack was not yet lethal on the current board, but would
  have been at combat.
- **Pump gate limits** (conservative, not screened): `pump_allowed` counts each attacker's
  power once and ignores double strike, so it can skip a pump that would be lethal with
  double strike, but never fires one that is not. It considers a single pump (+3) only, so a
  double pump for lethal is never tried (in the `p24` census, 8 of 334 pumps had a life-minus-power
  margin of 4 to 6). And `lethal_first` (P54, total power against total life) ends the main
  phase before the pump is tried, so in practice the pump fires only when total power is below
  total life.
- **Head-to-head**: the rules are goldfish-only (§5a); an opponent-aware pump/draw rule is
  not built.

## 7. Code

- `engine.rs`: `AddCountersToSource` puts +1/+1 counters on the registered source's game
  object too (checked addition); test `plus_one_counters_on_a_registered_source_survive_the_sync`.
- `planner/tokens.rs`: `TokensPolicy` (`DEFAULT` adopted, `P24` off-switch; kept A/B arms
  `pump=always|never|lethal`, `draw-attackers`/`no-draw-attackers`,
  `draw-guard`/`no-draw-guard`, `mana-penalty=N`, `no-mana`; unknown switches fail loudly),
  `attack_kills_all` (per-opponent lethal under `assign_defenders`), `pump_allowed`,
  `attack_damage_kills_all` (the draw guard's test, double strike counted twice),
  `tap_tokens_once`.
- `planner/duel.rs`: head-to-head seats pin `TokensPolicy::P24`.
- `planner/mana.rs`: `mana-penalty` / `no-mana` arms.
- `planner/checkpoint.rs`: `CIC_PLANNER_TOKENS` is part of the checkpoint identity.
- `planner/mod.rs`: `CIC_SEED_OFFSET` (paired runs on fresh seeds), census hooks, failure
  message naming the waiting stack objects.
- `planner/census.rs`: the census (observation only).
- Tests: `tap_tokens_policy_switches_parse_and_p24_is_the_off_switch`,
  `pump_lethal_only_when_three_counters_kill_every_opponent`,
  `baylen_pump_adds_three_power_on_the_verified_engine`,
  `baylen_default_pumps_only_when_every_opponent_dies`,
  `baylen_default_draw_taps_would_be_attackers_and_p24_does_not`,
  `baylen_default_draws_more_and_pumps_less_than_p24`,
  `baylen_draw_guard_keeps_attackers_when_the_attack_already_kills_all`; the slice-13 tapped-tokens test pins
  `P24` (it exercises the pump cost).

**Gates (final source, Jan 1, 2027).** `gates4`: clippy -D warnings OK, cargo test OK (839
lib tests passed, 0 failed, plus all suites); its fmt check failed on whitespace in
`planner/tests.rs`, fixed by `cargo fmt` (whitespace only) and rechecked OK. `gates5` and
`gates6` (no clippy or cargo test): fmt OK, adapter and repository Python suites OK (106
tests), verify-phase1 OK, compile-deck (Dumpster Dig identical, Baylen 100/100), metrics
hashes 500161e1 / 4ad209ed, audit-decks 207 supported cards.
