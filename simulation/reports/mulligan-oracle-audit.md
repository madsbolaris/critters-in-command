# Mulligan oracle audit and oracle-driven decision review (Dec 22, 2026)

Bello goldfish (dumpster-dig deck). Lower is better everywhere: "EV" and "V" are mean own win
turns. Benchmarks: `benchmark-goldfish` 2,000 games `--max-turns 20` and 9,999 games
`--max-turns 25` (seeds 1..N, same seeds for every A/B arm).

## Headline

| | 2k mean | 2k median | 2k p95 | 9,999 mean | 9,999 median | 9,999 p95 | hash 2k / 9,999 |
|---|---|---|---|---|---|---|---|
| before (HEAD c77908a) | 8.7885 | 9 | 11 | 8.8031 | 9 | 11 | e1ebcce3 / 11e127f1 |
| + opening-hand model (mulligan + bottoms) | 8.5950 | 8 | 10 | 8.5976 | 8 | 10 | 45848c5d / da46e58c |
| + Horizon of Progress makes mana | 8.5550 | 8 | 10 | 8.5610 | 8 | 10 | 280d57f4 / 1da45a30 |
| + Moonsilver Key: Forsaken Monument over Coveted Jewel (baa4e87) | 8.5390 | 8 | 10 | 8.5460 | 8 | 10 | db82eeeb / 8c17d9d6 |
| + oracle-fit cleanup-discard table (75ac182) | 8.5320 | 8 | 10 | 8.5357 | 8 | 10 | efed5fb1 / 4a893e99 |
| + first Forest while Utopia Sprawl is unplayed (117e026) | 8.5165 | 8 | 10 | 8.5237 | 8 | 10 | 4eef9282 / eee36771 |
| + four artifact engines join the engine-first tier (318a94d) | 8.4520 | 8 | 10 | 8.4593 | 8 | 10 | f7cddeeb / 29ca5281 |
| + mana planner taps Lotus Petal and Urza's Saga last (1fe3c3f) | 8.4440 | 8 | 10 | 8.4534 | 8 | 10 | 89c6b75b / fa1ad806 |
| + every tutor takes Forsaken Monument, else The Immortal Sun (Critic B round 2, 2a12dfa) | 8.4125 | 8 | 10 | 8.4101 | 8 | 10 | 3a5f8462 / 084b1856 |
| + Etali, Primal Conqueror joins the engine-first cast tier (0dfb39e) | 8.4030 | 8 | 10 | 8.4023 | 8 | 10 | 7310c7d5 / ae58384b |
| + Thran Dynamo / Blinkmoth Urn before Bello (Critic B round 3), Mole Module first in the engine tier (Critic A round 4) (62a2812) | 8.3895 | 8 | 10 | 8.3862 | 8 | 10 | 2bb39f00 / e8478f72 |
| + Rings of Brighthearth never cast, Ghalta before Etali, Coveted Jewel and Bonehoard Dracosaur before Bello (Critic B round 4) (final) | **8.3625** | **8** | **10** | **8.3644** | **8** | **10** | 500161e1 / 817f89cc |

Mads's suspicion was right: the mulligan was the biggest leak. The opening-hand model alone
took 0.19-0.21 turns off the mean and one turn off both the median and p95. In total the mean
fell 0.43 turns (2k: 8.7885 → 8.3625) / 0.44 turns (9,999: 8.8031 → 8.3644). Wins by turn 10: 92.6% → 96.3% (2k),
93.05% → 96.13% (9,999). `CIC_MULL=off` reproduces the old mulligan rule exactly and `CIC_DISCARD=off` the old
discard rule (db82eeeb / 8c17d9d6); with the
other two changes the hashes are the e1ebcce3 / 11e127f1 baseline plus those changes.

## 1. Mulligan audit

### Method (`cic-sim mulligan-audit`, `src/goldfish/mulligan_audit.rs`)

A keep/mulligan decision is made from the hand alone. The unseen library order is uniform
over the remaining cards, so the honest value of "keep this hand with these bottoms" is the
mean result over fresh samples of that library. The audit draws the hand from the seed as
usual, reshuffles the library with salt *s* (`rng.set_salt`, which re-keys every later
shuffle) and lets the policy play on. One JSON line per (seed, step) records:

- the hand and its features;
- the policy's call;
- the game from that step on under the policy (a sample of V(k));
- for every distinct bottom choice (the policy's first): the per-salt results and the
  full-knowledge result in the seed's real library order.

The mulligan value at step *k* does not depend on the hand (it is shuffled back), so it is the
constant V(k+1). The information-state optimum is therefore to keep iff
EV(keep | hand, best bottoms) < V*(k+1), with V* computed by backward induction.

**Honest estimates.** Picking the best of several noisy estimates flatters the oracle
(winner's curse). The first run's "oracle keeps 18%" figure came from that: it used a V(2)
measured from n=2 games. Every oracle figure below therefore chooses on half the salts and is
scored on the other half (`scripts/mulligan_analysis.py audit|gap`).

### Correctness checks

- **London rules.** The first mulligan is free (CR 103.5c): steps 0 and 1 are seven-card
  hands. Each later step bottoms `mulligans_taken - 1` cards, and the hand after
  `MAX_PAID_MULLIGANS` is forced. Audited steps: 0, 1, 2 with every distinct bottom, plus V(2..5).
- **The oracle tries the mulligan.** `oracle::decide(Mulligan, 2)` runs at every unforced
  step: 2.10 multi-option mulligan decisions per game (`oracle-gap --salts 0` census, 300 seeds).
- **Bottoming bug (fixed).** For a 3-5 land hand with no never-played card,
  `bottom_after_mulligan` fell through to `hand.first()`, an arbitrary card. In the audit it
  bottomed Sol Ring (regret +1.69 turns when bottomed), fetch lands, Fanatic of Rhonas and
  other ramp. Honest oracle gain over policy bottoms at six cards: +0.079 ± 0.016 per keep.
- **Keep rule too lenient (fixed).** The rule was "2-5 lands, not weak". With a free mulligan
  to a fresh seven, many 2-4 land hands without fast mana are worse than V(1). Pre-fix keep
  rates were policy 63.0% vs honest oracle 39.7% at step 0, and 62.0% vs 51.4% at step 1.
- **Full-knowledge oracle** (true library order, min over keep step and bottoms): 8.494 vs
  policy 8.846 on 344 seeds, i.e. knowing the next draws is worth 0.35 turns. That is
  foresight, not a policy error.

### Pre-fix vs post-fix (honest split-salt estimates)

Pre-fix audit: seeds 100001.., 2,000 seeds × steps 0/1 × 24 salts, 891 six-card hands × 16 salts.
Post-fix audit: fresh seeds 300001.., 400 seeds × steps 0/1/2 × 12 salts, re-run on the
baa4e87 code. V(3) = 9.65 (measured).

| step | pre: keep policy / oracle | pre: policy − oracle per hand | post: keep policy / oracle | post: policy − oracle per hand |
|---|---|---|---|---|
| 0 (7 cards, free) | 0.630 / 0.397 | **+0.125 ± 0.008** | 0.310 / 0.393 | +0.001 ± 0.015 |
| 1 (7 cards) | 0.620 / 0.514 | **+0.062 ± 0.008** | 0.535 / 0.600 | −0.002 ± 0.012 |
| 2 (6 cards, 1 bottom) | 0.747 / 0.736 | **+0.112 ± 0.019** | 0.693 / 0.785 | −0.024 ± 0.024 |
| step-2 bottoms | | **+0.079 ± 0.016** | | −0.009 ± 0.020 |

After the fix the honest oracle no longer beats the policy at any step. Measured continuation
values, policy from step k: V(0..5) pre-fix = 8.80, 8.93, 9.20, 9.65, 10.28, 10.98;
post-fix V(0..2) = 8.65, 8.78, 9.08.

### EV by hand type (pre-fix, step 0; lands L, cheap ramp R, never-played N)

The full table is in the audit output. Representative rows, where "loss" is the EV cost per
hand of the policy's call versus the oracle's:

| (L,R,N) | n | EV keep | policy keep | oracle keep | loss/hand |
|---|---|---|---|---|---|
| (2,1,1) | 117 | 8.94 | 100% | 26% | +0.64 |
| (3,0,1) | 109 | 9.11 | 100% | 10% | +0.73 |
| (3,0,2) | 70 | 9.26 | 100% | 9% | +0.88 |
| (4,0,1) | 82 | 8.96 | 100% | 7% | +0.58 |
| (3,1,0) | 80 | 8.36 | 100% | 54% | +0.18 |
| (3,2,0) | 37 | 8.17 | 100% | 68% | +0.11 |
| (1,2,0) | 23 | 9.05 | 0% | 35% | +0.14 |

The old rule kept every 3-4 land hand without fast mana. With a free mulligan available,
those hands should mostly be shipped.

### The fix: opening-hand model (`src/goldfish/hand_model.rs`, adopted)

- **Model.** EV(kept cards) = μ + six-card offset + grid[mana lands 0..6][cheap mana 0..3]
  + Σ per-card weight. It is a ridge fit (λ=10) on 4,000 seven-card keeps and 6,150 six-card
  keeps (every distinct bottom). Cross-fit R² is 0.824 against a noise ceiling of 0.93.
  Generated by `scripts/mulligan_analysis.py fit`; the cards with the best weights are Sol
  Ring (−1.04), Urza's Saga, Birds, Fanatic, Thran Dynamo, and fetches/duals.
- **Keep.** At steps 0, 1 and 2, keep iff the predicted EV after the model's bottoms is below
  8.80 / 9.20 / 9.65 (`HAND_MODEL_THRESHOLDS`, tuned offline by backward induction). Steps 3+
  keep the land rule; they are reached in under 5% of games.
- **Bottom.** Greedily bottom the card whose removal leaves the lowest predicted EV.
- **Fallback.** The model abstains (land rule plus old bottoms) when any card in the hand is
  not in the table, so other decks and synthetic test decks are unaffected.

**A/B (same seeds; the model's fitting seeds 100001.. are disjoint from the benchmark seeds):**

| arm | 2k mean / med / p95 | 9,999 mean / med / p95 |
|---|---|---|
| old rule (`CIC_MULL=off`) | 8.7885 / 9 / 11 | 8.8031 / 9 / 11 |
| model 8.80/9.20/9.65 (adopted) | 8.5950 / 8 / 10 | 8.5976 / 8 / 10 |

Threshold sweep, 2k only: every arm is within the ±0.02 noise, so the offline thresholds were
kept and the optimum is flat.

| thresholds | 2k mean |
|---|---|
| 8.70 / 9.20 / 9.65 | 8.6020 |
| 8.90 / 9.20 / 9.65 | 8.5985 |
| 8.60 / 9.20 / 9.65 | 8.6080 |
| 8.80 / 9.10 / 9.65 | 8.6105 |
| 8.80 / 9.30 / 9.65 | 8.5950 |
| 8.80 / 9.20 / 9.50 | 8.5905 |
| 8.80 / 9.20 / 9.80 | 8.6030 |
| 8.80 / 9.20 / 10.0 | 8.6070 |

## 2. Every policy decision point: oracle coverage and gap

**Gap method.** `cic-sim oracle-gap` (`oracle_search::gap_compiled_deck`) samples 2 decisions
per kind per seed along the policy line. For each sampled decision it tries the policy's
option plus up to 5 alternatives (a cast decision always includes "hold"). The unseen library
is resampled right after the decision (12 salts), and everything afterwards is policy. Each
gap is the honest split-salt estimate per decision; per game = gap × decisions per game. Runs:
seeds 400001.. (150) and 500001.. (200).

Gap table on the baa4e87 code (gap1 + gap2, 350 seeds; decisions per game from a 300-seed
census). Negative rows mean the honest oracle does not beat the policy (the split-salt
estimate is biased slightly against the oracle).

| kind | n | honest gap per decision | decisions per game | gap per game |
|---|---|---|---|---|
| attack-target | 700 | +0.003 ± 0.002 | 4.85 | +0.016 ± 0.007 |
| bottom | 115 | −0.054 ± 0.046 | 0.41 | −0.022 ± 0.019 |
| cast | 700 | +0.001 ± 0.007 | 11.42 | +0.008 ± 0.084 |
| color | 100 | +0.000 ± 0.005 | 0.31 | +0.000 ± 0.001 |
| discard | 482 | +0.015 ± 0.004 | 3.64 | +0.054 ± 0.015 |
| gate | 524 | +0.015 ± 0.005 | 2.73 | +0.042 ± 0.015 |
| land | 677 | +0.031 ± 0.010 | 4.55 | +0.142 ± 0.045 |
| mulligan | 582 | −0.039 ± 0.019 | 2.10 | −0.082 ± 0.040 |
| search | 651 | +0.004 ± 0.004 | 3.43 | +0.014 ± 0.015 |
| tutor | 239 | +0.106 ± 0.028 | 0.60 | +0.064 ± 0.017 |

A per-game gap is an upper bound on what a rule can recover: each decision is scored with
everything after it played by the policy, and gaps from different decisions overlap.

**Gap table on 318a94d, turn-stratified** (`final/gap3.jsonl`: seeds 800001.., 200 seeds,
12 salts; per game from the 300-seed census, seeds 900001..). Critic B round 2 found that the
earlier per-game column (mean gap × decisions per game) was biased. `oracle-gap` samples lean
to early turns: 51% of sampled land decisions are on turn 1 against 21% in the census. Each turn
bucket's honest mean is now weighted by that bucket's census rate
(`scripts/mulligan_analysis.py gap`). Fresh data on the final code follows in "Gap on the final
code" below.

| kind | n | honest gap per decision | decisions per game | gap per game (turn-stratified) |
|---|---|---|---|---|
| attack-target | 400 | +0.004 ± 0.002 | 4.85 | +0.022 ± 0.012 |
| bottom | 79 | +0.002 ± 0.036 | 0.46 | +0.001 ± 0.017 |
| cast | 400 | +0.027 ± 0.010 | 11.55 | +0.415 ± 0.204 |
| color | 67 | +0.010 ± 0.010 | 0.31 | +0.003 ± 0.003 |
| discard | 277 | +0.033 ± 0.012 | 4.06 | +0.145 ± 0.066 |
| gate | 301 | +0.016 ± 0.009 | 3.06 | +0.042 ± 0.028 |
| land | 386 | +0.024 ± 0.010 | 4.70 | +0.026 ± 0.042 (was +0.114 unstratified) |
| mulligan | 323 | −0.059 ± 0.025 | 2.13 | −0.127 ± 0.054 |
| search | 373 | +0.008 ± 0.005 | 3.61 | +0.023 ± 0.016 |
| tutor | 136 | +0.169 ± 0.104 | 0.65 | +0.114 ± 0.073 |

The cast gap is concentrated late. Turns 7-8 contribute about +0.20 of it, and decisions on
the turn before the policy's kill turn average +0.051 ± 0.012 per decision (Critic B, n = 437).
The winning alternatives there are diffuse: "hold" in 29 cases, a different card in 40.

### Gap on the final code

Fresh data on the final code (8dcf5bb, pinned binary `r10/cic-sim-8dcf5bb`), generated by Critic B
round 5: `critic-b/r5/gapall.jsonl`, every kind, seeds 3010001.., 300 seeds, ≤ 3 decisions per kind
per seed, 12 salts, 7,542 decisions; per game turn-stratified against `critic-b/r5/census.jsonl`
(seeds 3000001.., 300 seeds, 13,107 rows). Table `critic-b/r5/gap-table.txt`.

| kind | n | honest gap per decision | decisions per game | gap per game (turn-stratified) |
|---|---|---|---|---|
| attack-target | 887 | −0.000 ± 0.000 | 4.70 | +0.000 ± 0.002 |
| bottom | 132 | −0.008 ± 0.030 | 0.41 | −0.003 ± 0.012 |
| cast | 891 | +0.018 ± 0.005 | 10.97 | +0.191 ± 0.066 |
| color | 76 | −0.007 ± 0.010 | 0.25 | −0.002 ± 0.002 |
| discard | 582 | +0.009 ± 0.003 | 3.99 | +0.031 ± 0.010 |
| finale-x | 26 | +0.019 ± 0.017 | 0.07 | +0.002 ± 0.002 |
| force | 185 | +0.070 ± 0.047 | 0.83 | +0.059 ± 0.038 |
| free-cast | 31 | +0.000 ± 0.000 | 0.11 | +0.000 ± 0.000 |
| gate | 640 | +0.005 ± 0.008 | 3.15 | +0.008 ± 0.025 |
| land | 801 | +0.009 ± 0.008 | 4.63 | +0.057 ± 0.039 |
| mulligan | 614 | −0.050 ± 0.015 | 2.08 | −0.105 ± 0.032 |
| payment | 850 | +0.008 ± 0.003 | 6.03 | +0.044 ± 0.015 |
| search | 606 | +0.007 ± 0.005 | 2.09 | +0.018 ± 0.011 |
| target | 446 | +0.013 ± 0.006 | 1.68 | +0.022 ± 0.010 |
| timing | 553 | +0.009 ± 0.004 | 1.97 | +0.016 ± 0.007 |
| tutor | 222 | +0.065 ± 0.015 | 0.73 | +0.049 ± 0.012 |

The cast-only run on the same code (`critic-b/r5/gapcast.jsonl`, seeds 3020001.., 300 seeds, ≤ 6
per seed, 1,789 decisions) gives cast +0.256 ± 0.044 per game (pooled with `r10/gapcast.jsonl`
+0.257 ± 0.033). Critic A round 5's independent HEAD run (seeds 2000001..2000149, 147 seeds,
pooled with Critic B's to 422 seeds) agrees: cast +0.180 ± 0.054, tutor +0.057 ± 0.012, force
+0.053, payment +0.045, discard +0.041, everything else about +0.04 or less. Search decisions per
game are now 2.09 (3.67 before the phantom fetch-crack Search was suspended). Cast is still most of
the remaining gap; tutor, payment and force are each slightly above +0.04. The structure screens on
this data (fixed pairs, `critic-b/r5/pairsum-fresh.txt` / `pairsum-pooled.txt`, and contribution
by policy pick) find no rule above 0.01 per game:
- Cast: no pair reaches |t| = 2.5; the top pooled pairs (Bello → The One Ring, Nature's Lore, Three
  Visits) are each about −0.008 to −0.010 per game, and One Ring / Three Visits already failed
  replicated A/Bs. "Cast the first offered green ramp card (Nature's Lore, Three Visits, Wild
  Growth, Utopia Sprawl, Rampant Growth, Farseek, Exploration) instead of Bello on turns 2-3",
  scored as one fixed rule, is −0.0065 ± 0.0083 per game pooled (n = 106): screened, not A/B-tested.
- Tutor: mostly Forsaken Monument picks; Monument → Sol Ring as a fixed pair is −0.0010 ± 0.0122
  (n = 35), so situational. Payment: "keep Birds of Paradise untapped" −0.0120 ± 0.0080 (t −1.5).
  Discard, force, timing, target: every fixed pair favours the policy or is under |t| 2.1.

Earlier data on 2a12dfa (the code before the Etali tier, which changed 4.5% of games):
`r8/gapall.jsonl`, every kind, seeds 962001.., 300 seeds, ≤ 3 decisions per kind per seed,
12 salts, 7,741 decisions; per game turn-stratified against `r6/census.jsonl` (seeds 960001..,
300 seeds). Per sub-decision rows are in `r8/subgap.txt`, the fixed-category screen in
`r8/screen-all.txt` (analysis dir).

| kind | n | honest gap per decision | decisions per game | gap per game (turn-stratified) |
|---|---|---|---|---|
| attack-target | 899 | +0.001 ± 0.000 | 4.88 | +0.005 ± 0.003 |
| bottom | 122 | −0.012 ± 0.029 | 0.42 | −0.005 ± 0.012 |
| cast | 900 | +0.034 ± 0.007 | 11.53 | +0.486 ± 0.096 |
| color | 72 | +0.035 ± 0.026 | 0.30 | +0.028 ± 0.016 |
| discard | 572 | +0.006 ± 0.003 | 3.97 | +0.025 ± 0.012 |
| finale-x | 20 | −0.017 ± 0.016 | 0.06 | −0.001 ± 0.001 |
| force | 213 | +0.013 ± 0.010 | 0.87 | +0.015 ± 0.009 |
| free-cast | 24 | +0.000 ± 0.000 | 0.09 | +0.000 ± 0.000 |
| gate | 640 | +0.010 ± 0.007 | 3.18 | +0.029 ± 0.027 |
| land | 819 | +0.008 ± 0.006 | 4.60 | +0.020 ± 0.021 |
| mulligan | 605 | −0.045 ± 0.018 | 2.08 | −0.093 ± 0.038 |
| payment | 885 | +0.003 ± 0.002 | 6.37 | +0.019 ± 0.010 |
| search | 772 | +0.008 ± 0.005 | 3.67 | +0.031 ± 0.022 |
| target | 449 | +0.023 ± 0.012 | 1.77 | +0.044 ± 0.022 |
| timing | 540 | −0.006 ± 0.004 | 2.04 | −0.012 ± 0.009 |
| tutor | 209 | +0.053 ± 0.022 | 0.70 | +0.035 ± 0.018 |

On 2a12dfa cast was almost all of the remaining one-deviation gap. Every other kind was at most about
+0.04 per game, below 2 SE or close to it. The discard gap fell from +0.145 to +0.025 and the
tutor gap from +0.114 to +0.035 after the discard table and the Monument/Sun tutor rule. The mulligan stays negative (the
policy is not beaten). The fixed-category screen finds nothing past its Bonferroni bound
(|t| about 3) in any kind. The strongest cast lead was Etali, Primal Conqueror as the
alternative (t = −1.41, n = 89, on the 2,697 cast decisions of `r6/gapcast.jsonl` +
`r8/gapall.jsonl`), most of it against The Immortal Sun (−0.260 ± 0.120, n = 8) and The
Mightstone and Weakstone (−0.139 ± 0.067, n = 9) picks. It was below the bound, so it was only
adopted after a paired A/B on two separate fresh seed blocks (next table). The two later
rules came from leads these screens could not see: Critic B round 3 summed each row's per-game
contribution by the policy's pick (Bello first, against Thran Dynamo / Blinkmoth Urn, n = 5-7),
and Critic A round 4's fresh 0dfb39e data showed Mole Module first within the engine tier.

**Fresh cast data on f4f52a9** (the four Critic B round 4 rules): `r10/gapcast.jsonl`, cast only,
seeds 1310001.., 400 seeds, ≤ 6 decisions per seed, 12 salts, 2,386 decisions; census
`r10/census.jsonl` (seeds 1300001.., 300 seeds). Cast gap +0.022 ± 0.004 per decision, 10.93 per
game, **+0.252 ± 0.046 per game** turn-stratified (+0.295 on 62a2812, +0.486 on 2a12dfa). The
fixed-pair screen (`critic-b/r4/pairsum.py`, census-weighted, n ≥ 5; output `r10/pairsum.txt`) was
re-run on it before this report update. Its top entries were Bello → The One Ring −0.0125 ± 0.0042
per game (n = 13, t −3.0) and Bello → Sol Ring −0.0106 ± 0.0069 (n = 5); both were A/B-tested
(next table). No other pair reaches −0.008 per game. This data was generated before the
oracle-line fix below, so 1.3% of its seeds followed a slightly different option-0 line; the passive
policy is the same.

**Oracle line fix (oracle only).** The oracle-mode policy line did not always reproduce the
benchmark game: 6 of 1,000 seeds on 62a2812 and 13 of 1,000 on f4f52a9 (found by Critic A round 5's
killed run, `critic-a/r5/linediff.txt`; check in `r10/linediff.log`). The Cast decision is made
before mana is tapped (`activate_available_mana`) and handed to `cast_next_permanent` by name. The
passive policy, after tapping for its planned spell, casts the first affordable candidate, which
can be a different spell that the floating mana made affordable (more often with the 5-6 mana
Jewel / Dracosaur before Bello). Option 0 now hands over "the policy's own pick" instead of a name
(`oracle::set_cast_pick(None)`), so the line is the benchmark game on all 1,000 seeds (was 987;
the post-fix 1,000-seed output was not saved, but Critic A round 5 independently found the oracle
line's win turn equal to the benchmark game's on all 151 HEAD seeds it checked).
Passive hashes are unchanged; `oracle_policy_line_matches_the_benchmark_game` now also covers
seeds 48, 137, 363 and 605. Earlier gap data had the same small option-0 deviation on 0.6-1.3% of
seeds; every adopted rule was confirmed by a passive paired A/B, so no conclusion depends on it.

### Oracled decision points

- **Mulligan** (`london_mulligan`): keep/mulligan at every unforced step.
- **Bottom** (`bottom_after_mulligan`): which card, at every bottom.
- **Land** (`play_available_lands`): which land for the drop, including fetch vs. basic and
  Urza's Saga.
- **Cast** (`cast_spells`): which plannable spell next (commander included), or hold for the
  phase. Since 117e026 the decision is made before any mana is tapped (Critic A round 2 found
  it was made after the policy's sources were tapped, which hid alternatives and made "hold"
  waste mana), so it covers spell choice, cast order and pre/post-combat timing.
- **Search** (`choose_search_card`): the target of every library search (fetch lands, ramp
  spells, Three Visits, Rings copies), up to 8 alternatives by name.
- **Discard** (`cleanup_hand`): which card at cleanup.
- **Gate** (`gated`, 16 named actions): do or skip each policy action this main phase. The
  actions are forge-exile, ring-draw, equip, finale-pump, finale-tutor, coercive-portal,
  random-tutor, last-resort, activation, versus-interaction, trickery-flip,
  aggravated-assault, etali-transform, hanweir-haste, planeswalker, saga-construct.
- **New this run:**
  - **Gate per activation** (`oracle_skips_activation`): skip one specific approved
    activation so the next one is tried. This gives activation choice and order, not just
    all-or-nothing.
  - **Tutor** (`oracle_tutor_pick`): the target of Demonic Tutor cast free by Etali, Gamble,
    Moonsilver Key, Inventors' Fair, search-to-hand activations, Finale of Devastation's
    creature, and the graveyard-return target of sacrifice-for-return activations.
  - **AttackTarget** (`oracle_attack_targets`): the policy's split, or every attacker at one
    living opponent.
  - **Color** (Utopia Sprawl's as-enters color).
- **Added after Critic A, round 1:**
  - **Tutor** now also covers Commune with Dinosaurs' pick (`resolve_commune`): any land or
    castable Dinosaur among the five. The resample runs after the looked-at cards are placed.
  - **Forcing gate "force-hanweir-haste"** (`oracle_force_hanweir_haste`): when the policy
    declines Hanweir Battlements' haste because the attack would not be lethal, the oracle
    may force it on the highest-power eligible creature. This is the first "force" option,
    since every other gate can only skip.
  - **Horizon of Progress** was not a missed oracle point but a missed mana source: its
    pay-1-life ability was held, so it never made mana. It is now a planned mana source
    (`other_lands_mana_types`), which was adopted (see Headline).

All new hooks are no-ops outside oracle mode. Passive hashes were unchanged with them
(45848c5d).

### Remaining steps oracled (Dec 26, 2026, 065e4e8)

Every step on the previous not-oracled list now has an oracle hook. Where enumerating every
alternative was infeasible, the hook offers a bounded set (the bound is given below). All hooks
are no-ops outside oracle mode: the passive hashes stayed f7cddeeb / 29ca5281 with them. Test:
`remaining_decision_kinds_fire_and_replay`.

| step | hook (kind) | alternatives offered (bound) |
|---|---|---|
| Attackers: a `{T}` ability over the source's attack | `force-tap-activation` (Force), outside the "activation" gate's probe | the first approved activation the attack rule declines, once per main phase |
| Mana payment | `oracle_payment` (Payment), every cast through `activate_available_mana` | the planner's plan, or the plan that keeps one of its sources untapped, one per distinct source name, ≤ 4 (`PAYMENT_ALTERNATIVES`); activation payments not covered |
| Finale of Devastation X (tutor) | FinaleX | X = mana value of each distinct creature an affordable X reaches, ≤ 4 below the policy's |
| Finale pump below lethal | `force-finale-pump` (Force) | cast the X ≥ 10 pump even when it is not projected lethal |
| Coercive Portal | `force-coercive-portal` (Force) | cast when the homage/lethal rule declines |
| Rings of Brighthearth copies | Force, both ways | fetch copy: pay when declined / decline when paid; Aggravated Assault copy: decline |
| Crew | Force, both ways | crew when the policy declines (lost attack ≥ vehicle power) or skip a crew |
| Equip target | Target | other eligible creatures, ≤ 4 names |
| Aura land target | Target | other lands, ≤ 4 (name + tapped state) |
| Urza's Saga chapter III | Target | other eligible artifacts by key, ≤ 5 |
| Voltaic Key untap / put-from-hand | Target | other ranked targets, ≤ 4 |
| Discover hit | FreeCast | cast free or put into the hand |
| Cosmic Cube top six | Target | other eligible cards (≤ 4) or cast nothing |
| Fetch crack timing | Timing | hold the crack for the rest of the main phase |
| Shock land | Timing | enter tapped instead of paying 2 life |
| Mole Module's milled-card put (added after Critic A round 3) | Target (`resolve_mole_module_trigger`, after the mill: no leak) | other eligible milled cards, ≤ 4 names |
| Versus blocks | Block (`CIC_ORACLE_VERSUS=1` runs oracle lines in versus mode) | predicted blocks, none, or one dropped (≤ 3); when the predictor blocks nothing, one block per attacker by its first legal blocker (≤ 3) |

**Measured gap** (`r4/gapnew.jsonl`: seeds 910001.., 400 seeds, ≤ 3 decisions per kind per
seed, 12 salts, honest split-salt; per game from the 300-seed census):

| step | n | honest gap per decision | per game | gap per game (unstratified; stratified) |
|---|---|---|---|---|
| payment | 1,174 | +0.005 ± 0.002 | 6.21 | **+0.032 ± 0.011**; +0.024 ± 0.009 |
| Cube top six | 177 | +0.038 ± 0.014 | 0.56 | **+0.021 ± 0.008**; +0.020 ± 0.007 |
| Coercive Portal force | 103 | +0.034 ± 0.035 | 0.35 | +0.012 ± 0.012; +0.017 ± 0.017 |
| Saga chapter III | 66 | +0.068 ± 0.053 | 0.15 | +0.010 ± 0.008; +0.002 ± 0.003 |
| force tap-activation | 188 | +0.020 ± 0.010 | 0.38 | +0.008 ± 0.004 |
| Rings fetch copy | 30 | +0.056 ± 0.038 | 0.10 | +0.005 ± 0.004 |
| equip target | 42 | +0.036 ± 0.032 | 0.10 | +0.004 ± 0.003 |
| Aura land | 151 | +0.006 ± 0.004 | 0.44 | +0.002 ± 0.002 |
| Finale X | 19 | +0.026 ± 0.019 | 0.04 | +0.001 ± 0.001 |
| shock tapped | 53 | +0.003 ± 0.016 | 0.15 | +0.001 ± 0.002 |
| Finale pump force | 4 | +0.125 ± 0.125 | 0.003 | +0.000 |
| Rings Aggravated Assault copy | 2 | 0 | 0.007 | 0 |
| Voltaic Key untap | 34 | −0.005 ± 0.005 | 0.04 | −0.000 |
| discover hit | 43 | 0.000 (casting free always as good or better) | 0.08 | 0 |
| fetch timing | 698 | −0.012 ± 0.009 | 1.92 | −0.023 ± 0.017 (cracking at once is right) |
| versus blocks | 0 decisions | single-option | 0 in 300 versus games | 0 |

Only payment and the Cube pick exceed 2 SE and about 0.01 per game, and both were A/B-tested
(below). Versus blocks: in 300 versus games (seeds 930001..; 2,000-game benchmark
`goldfish_blocks` = 0) the goldfish never had an untapped creature that could block an
attacker. Its creatures are tapped from attacking, or are artifacts whose Bello animation has
ended, so blocking is single-option in practice.

Put-from-hand (Quicksilver Amulet, Monster Manual): the Target hook offers only creatures the
goldfish cannot pay for, as the policy does. Critic A round 3 measured the missing option,
putting an affordable big creature (mana value ≥ 6) instead of casting it, as a policy arm:
paired fresh seeds +0.0278 ± 0.0016, i.e. worse. Mole Module's put was missing from the first
version of this table. Critic A measured it at +0.014 ± 0.006 per game (0.62 decisions per
game) and it now has a hook (row above; measured below).

### Decision points still not oracled, and why

| decision | where | why not oracled |
|---|---|---|
| Blocks in passive goldfish | – | Passive opponents never attack. |
| Modal ETB: The Mightstone and Weakstone | `goldfish_mode_effects` | The boost mode can only target the goldfish's own creatures, so it never advances a goldfish game. Draw is dominant. |
| Planeswalker ability choice | `planeswalker::activate_planeswalkers` | Already chosen by the predictor over clone resolutions of each loyalty ability, and gated. |
| Opponent choices, the goldfish's own Portal vote | `opponent.rs`, `etali_saga.rs` | Not the goldfish's decisions, or chosen by the predictor over the outcomes. |
| Etali's "cast any number" | `etali_saga.rs` | Casting every free hit is dominant (free mana value, no downside), the same as the measured discover hit (0 gap, n = 43). |
| Cragcrown Pathway face | land play | Measured by Critic A: forcing green −0.002 (9,999), noise. |
| Held cards (Beast Within, Vandalblast, ...) | `is_never_played_card` | No opposing permanents or spells in the goldfish. |
| Random discard (Gamble, Reckless Handling) | `random_spells` | Random by the card's text; the cast is gated and the tutor target oracled. |
| Payment of activation costs and other spells | `plan_mana_sources` callers | Bounded out: the cast-path payment gap is +0.005 per decision; activations are rarer (Gate kind 3.1 per game). |
| Belbe's Portal's put | never activated (`is_cast_only_portal_forge_card`) | Critic A round 3: an untapped Portal with a Dinosaur in hand and {3} payable at cleanup happened 5 times in 2,000 games, i.e. under 0.003 per game. |
| Trading Post's discard-for-life card | `goldfish.rs` Trading Post modes | Discards the first non-commander card; all Trading Post activations: 13 in 300 games. |
| Hammer of Purphoros's land sacrifice; sacrifice costs | `spare_land`, `expendable_token` | Only a plain spare land or an expendable token is sacrificed; the alternatives are near-identical or worse (a real card). |
| Monster Manual's adventure, Sokenzan's channel | `shortcut-audit.md` row 10 | Never used (documented under-uses), and not measured. The alternatives are weak (two 1/1 Spirits; mill five and take a creature instead of a hasty 4/4 artifact) and rare: Critic A round 4 judges each below 0.01 per game. |
| Ghalta's "put any number"; Bootleggers' Stash Treasure banking | `goldfish.rs` | Dominant: every eligible creature is put; only lands idle after the last main phase are tapped (Critic A round 4). |
| Fanatic of Rhonas eternalize, Command Beacon, Trumpeting Carnosaur's discard damage, Boseiju's channel, Hanweir's meld | `shortcut-audit.md` row 10 | Documented under-uses there; never chosen, irrelevant or dominated in goldfish. |
| Colour of excess mana from any-colour sources | `choose_mana_for_cost`, `choose_mana_for_playable_card` | The planner pays exact costs, so the excess colour almost never matters. |

### Changes tried from the gap data

Every arm ran on the same seeds as its baseline; benchmark lines and hashes are in the
analysis notes. The baseline is shown in each row.

| change | evidence | baseline 2k / 9,999 | arm 2k / 9,999 | verdict |
|---|---|---|---|---|
| Moonsilver Key: rank mana artifacts by `{T}` yield, then lowest mana value | Key tutor gap +0.135 ± 0.075 per decision (gap2) | 8.5950 / 8.5976 | 8.6020 / 8.6036 | rejected |
| Discard fallback: highest mana value nonland card instead of the oldest card | discard gap +0.017 ± 0.006 per decision | 8.5950 / 8.5976 | 8.6000 / 8.6097 | rejected |
| Horizon of Progress as a mana source (Critic A, round 1) | Critic A's deck proxy: −0.043 (9,999) | 8.5950 / 8.5976 | 8.5550 / 8.5610 | **adopted** |
| Tutor picks (Key, Inventors' Fair, search-to-hand) ranked by the hand model's card weight | combined tutor gap +0.152 ± 0.031 per decision (gap2+gap3, n=178) | 8.5550 / 8.5610 | 8.5575 / 8.5627 | rejected |
| Key: Forsaken Monument ranks above Coveted Jewel | when the Key took the Jewel (n=38) Monument was the most common better pick; Monument picks (n=6) were never beaten | 8.5550 / 8.5610 | 8.5390 / 8.5460 | **adopted** |
| Land: play Urza's Saga first only when no land is in play (`CIC_SAGA_ARM` experiment) | land gap +0.142 ± 0.045 per game; Saga-first was the most common policy land pick the oracle beat | 8.5390 / – | 8.5460 / – | rejected (worse at 2k) |
| Cleanup discard: per-card score table fit on the gap discard decisions (`scripts/discard_table.py`, `src/goldfish/discard_table.rs`; shrunk mean, k = 5, of each card's centred win turn when discarded); discard the lowest score when below the default pick | discard gap +0.054 ± 0.015 per game | 8.5390 / 8.5460 | 8.5320 / 8.5357 | **adopted**: paired on fresh seeds 20001..40000, −0.0133 ± 0.0019 per game (1,340 of 19,998 games changed) |
| Yavimaya counts {G} in the land ranking (Critic B 4a, `land_mana_profile` read only the card's own mana abilities) | Critic B: Yavimaya the oracle's recurring better turn-1/2 land | 8.5320 / 8.5357 | paired −0.0011 ± 0.0009 | superseded by the next row (Yavimaya is a first Forest there) |
| Land drop: first Forest (Forest-typed land, Yavimaya, or a fetch that finds one) just below "enters untapped" while no Forest is controlled and Utopia Sprawl is in hand or library | land gap; "Forest" / "Yavimaya" the most common better picks | 8.5320 / 8.5357 | 8.5165 / 8.5237 | **adopted** (117e026): paired −0.0125 ± 0.0028 (Sprawl-in-hand only −0.0063 ± 0.0010; below needed colours −0.0087 ± 0.0026) |
| Cast oracle hook moved before mana is tapped (Critic A round 2, finding 1) | hidden cast gap +0.17 ± 0.07 per game (Critic A) | oracle only | fixed-hook cast gap, seeds 600001.. (300 × 4): +0.030 ± 0.007 per decision | **fixed** (117e026); passive hashes unchanged |
| Jeska's Will / Commune cast early (Critic A round 2, finding 2) | new oracle forcing gate `force-early-last-resort` | 8.5320 / – | as a policy rule +0.0030 ± 0.0017; Critic A's naive arm +0.0477 ± 0.0036 | rejected (oracle option kept) |
| Finale of Devastation as tutor: hold for min X 3 / 5 (Critic B finding 5) | finale-tutor skip gap +0.127 ± 0.052 per decision, ~0.1 per game | 8.5165 | +0.0001 ± 0.0016 / −0.0033 ± 0.0019 | rejected (under 2 SE / under 0.01) |
| Engine-first tier: Cosmic Cube, Blinkmoth Urn, Mole Module, Stone Calendar cast before ramp (with Immortal Sun / Forsaken Monument) | fixed-hook cast gaps (seeds 600001.., 700001.., 2,399 cast decisions): these were the alternatives that most often beat the ramp-first pick | 8.5165 / 8.5237 | 8.4520 / 8.4593 | **adopted**: paired fresh seeds 20001..40000: Cube −0.0099 ± 0.0015, + Urn −0.0200 ± 0.0020, + Mole Module −0.0537 ± 0.0025, all four −0.0601 ± 0.0027 (2,561 games changed); Cube + Urn + Calendar −0.0259; all four + Belbe's Portal + Ring of Three Wishes −0.0354 (worse than four). `CIC_ENGINE=old` reproduces 4eef9282 |
| Mana planner: sacrifice-for-mana sources (Lotus Petal) and Urza's Saga planned after the other renewable sources | payment gap +0.032 ± 0.011 per game; "keep Urza's Saga untapped" (−0.045, n = 22) and "keep Lotus Petal untapped" (−0.092, n = 10) were the best fixed alternatives | 8.4520 / 8.4593 | 8.4440 / 8.4534 | **adopted** (final): paired fresh seeds 20001..40000, −0.0061 ± 0.0009 (183 games changed). Petal alone −0.0049 ± 0.0008, Saga alone −0.0013 ± 0.0004. Also every source with a non-mana activated ability last: +0.0082 ± 0.0014 (rejected), and that plus Petal: +0.0031 ± 0.0016 (rejected). `CIC_PAY=old` reproduces f7cddeeb |
| Cosmic Cube top six: the best opening-hand-model weight instead of the highest mana value | Cube gap +0.021 ± 0.008 per game, with no recurring better card (most decisions are "pick vs nothing", where the pick wins) | 8.4440 / 8.4534 (paired) | paired +0.0016 ± 0.0010 | rejected |
| Every tutor (Moonsilver Key, free Demonic Tutor, Inventors' Fair, search-to-hand, Gamble, Finale's pick, ...) takes Forsaken Monument whenever it is a candidate, else The Immortal Sun (`preferred_tutor_pick`; Gamble's lethal-burn pick exempt) | Critic B round 2: on `gap3` (318a94d), Monument as an alternative beat the policy's pick by −0.362 ± 0.080 per decision (n = 23, t = −4.5); every alternative to a Monument pick was worse. The signal appeared once 318a94d put Monument in the engine-first tier; the baa4e87 data had shown none. | 8.4440 / 8.4534 | 8.4125 / 8.4101 | **adopted** (final): paired fresh seeds 20001..40000, Monument −0.0326 ± 0.0025, + Sun −0.0404 ± 0.0026 (1,745 games changed). Rejected extensions: + Mole Module −0.0406 (same), Monument + Mole −0.0365, Monument + Mystic Forge −0.0342. Key only: −0.0047. `CIC_TUTOR_PREF=old` reproduces 89c6b75b |
| Etali, Primal Conqueror joins the engine-first cast tier (`is_engine_first_card`; mana value 7, so it was cast first within the tier until Mole Module was moved ahead of it in 62a2812) | cast screen on 2a12dfa (2,697 cast decisions, seeds 961001.. and 962001..): Etali the strongest alternative card, t = −1.41 (n = 89), mostly against The Immortal Sun, The Mightstone and Weakstone and Coveted Jewel picks; below the Bonferroni bound, so replicated before adoption | 8.4125 / 8.4101 | 8.4030 / 8.4023 | **adopted** (final): paired seeds 20001..40000 −0.0108 ± 0.0015 (900 games changed); replicated on fresh seeds 40001..60000 −0.0113 ± 0.0015 (818 changed). Rejected: a tier of its own below the engines, above ramp, −0.0065 ± 0.0012 (+0.0048 ± 0.0009 against the adopted arm). `CIC_ETALI=old` reproduces 3a5f8462 (game logs identical to the 2a12dfa baseline) |
| Thran Dynamo and Blinkmoth Urn cast before Bello while Bello is in the command zone (`is_before_commander_card`, both cast sites; in oracle mode they lead the candidates, so option 0 stays the policy's pick) | Critic B round 3: per-game gap contributions summed by policy pick put the Bello pick on top (+0.064 ± 0.020 per game); against it Blinkmoth Urn −0.283 ± 0.094 (n = 5), Thran Dynamo −0.274 ± 0.102 (n = 7). Too rare for the n ≥ 8 screens | 8.4030 / 8.4023 | 8.3965 / 8.3931 (alone) | **adopted** (final): Critic B paired seeds 20001..40000 −0.0119 ± 0.0011, fresh 70001..90000 −0.0090 ± 0.0010; replicated here on fresh 40001..60000 −0.0088 ± 0.0011 (game logs identical to Critic B's arm). Rejected: Dynamo only (+0.0015 ± 0.0006 against both), + Three Visits and + Exploration + Wild Growth (better on the selection block, −0.0011 / −0.0009 on fresh seeds: winner's curse), every engine-first card + Dynamo −0.0083. `CIC_COMMANDER=old` restores the commander always first |
| Mole Module first within the engine-first tier (before the higher mana value engines) | Critic A round 4, fresh cast gap on 0dfb39e (seeds 980001..): Mole Module as the alternative to another engine-tier pick −0.292 ± 0.083 per decision (n = 6), post hoc | 8.4030 / 8.4023 | – | **adopted** (final): paired seeds 20001..40000 −0.0060 ± 0.0009, fresh 40001..60000 −0.0055 ± 0.0009; on top of the commander rule −0.0056 ± 0.0009 / fresh −0.0053 ± 0.0009. Both rules together against 0dfb39e: −0.0175 ± 0.0014, fresh −0.0141 ± 0.0013. Under the 0.01 bar alone, adopted because it replicated at t ≈ 6 on disjoint seeds, as the Petal/Saga planner change was. `CIC_MOLE_FIRST=old` restores mana-value order; with `CIC_COMMANDER=old` too it reproduces 7310c7d5 |
| Four cast-order rules: Rings of Brighthearth never cast (`cast_priority_order` drops it); Ghalta, Stampede Tyrant moved just before Etali when Etali would come first; Coveted Jewel and Bonehoard Dracosaur join Thran Dynamo / Blinkmoth Urn in `is_before_commander_card` | Critic B round 4, first gap data on 62a2812 (`critic-b/r4/gapcast.jsonl`, 2,387 cast decisions, seeds 1010001..; fixed-pair screen `critic-b/r4/pairsum.py`): Etali → Ghalta −0.383 per decision (n = 10, t −3.7), Bello → Coveted Jewel −0.733 (n = 5, t −4.2), Rings → hold −0.050 (n = 42; in every dataset, pooled n = 94, t ≈ −3), Bello → Bonehoard Dracosaur −0.433 (n = 5; pooled with r6/r8 n = 9) | 8.3895 / 8.3862 | 8.3625 / 8.3644 | **adopted** (final): Critic B paired seeds 20001..40000 −0.0189 ± 0.0018, fresh 1100001..1119999 −0.0199 ± 0.0017 (pooled −0.0194 ± 0.0012, 1,938 games changed); replicated here on fresh 1200001..1219999 −0.0218 ± 0.0017 (996 of 19,998 games changed; headline hashes identical to Critic B's arm). Components (selection block): Rings never cast −0.0078 ± 0.0015 (postcombat-only −0.0069 ± 0.0012, rejected as no better and more complex), Ghalta −0.0057 ± 0.0006, Jewel −0.0017 ± 0.0006 (fresh increment −0.0026 ± 0.0005), Dracosaur −0.0030 ± 0.0006 (fresh increment −0.0030 ± 0.0007). Jewel and Dracosaur are each under the 0.01 bar; kept because each replicated at t ≥ 4 on a disjoint block. Off switches: `CIC_RINGS=old`, `CIC_GHALTA=old`, `CIC_BELLO_LATE=old` (Jewel and Dracosaur); all three reproduce 2bb39f00 / e8478f72. The oracle no longer offers casting Rings (it is not a castable candidate); its value was measured directly by this A/B instead |
| The One Ring and / or Sol Ring cast before Bello (`is_before_commander_card`) | fixed-pair screen on fresh f4f52a9 data (`r10/pairsum.txt`): Bello → The One Ring −0.0125 ± 0.0042 per game (n = 13, t −3.0), Bello → Sol Ring −0.0106 ± 0.0069 (n = 5) | 8.3625 / 8.3644 (paired) | – | rejected: paired 1400001..1419999 One Ring −0.0019 ± 0.0010, Sol Ring −0.0026 ± 0.0006, both −0.0044 ± 0.0012; both did not replicate on fresh 1420001..1439999 (−0.0014 ± 0.0012). Results `r10/ab-ring-sol-all.txt` |

The discard table is fit on seeds 400001.. and 500001.., disjoint from every benchmark seed. It
only applies when every card in hand has an opening-hand model weight (the Bello deck), so
other decks keep the old rule. Paired A/B runs use the new diagnostic
`CIC_SEED_OFFSET` / `CIC_GAME_LOG` benchmark variables (seeds n+1..n+games, one line per game).

The tutor structure claim was wrong on the final code (Critic B round 2). On the baa4e87 data
(gap1/gap2) the per-pick table showed no stable pattern: Akroma's Memorial, Monster Manual and
Belbe's Portal picks each lost to a different card on each seed, and the Monument delta was
noise (+0.031 ± 0.127, n = 19). After the engine tier raised Monument's value in hand, the
`gap3` screen showed it clearly. The cast pair screen is now re-run on fresh current-code gap
data after each adopted cast change, and every kind is re-run on fresh current-code data in each
critic round (for f4f52a9 only the cast screen was re-run; the all-kinds HEAD data came from Critic
B round 5). A first discard rule (highest mana value) failed, but a shrunk per-card score table
captured part of the discard gap (above).

## 3. Critic review

Critics are fresh-context Claude runs given the repo, this report and the analysis data, not the
implementer's summary. Verdict files are in `~/workspace/cic-goldfish-analysis/critic-*-round*.md`.

- **Critic A round 1 (coverage), FAIL**: findings folded into section 2 (Commune pick, Hanweir
  forcing gate, Horizon of Progress mana).
- **Critic A round 2 (coverage, HEAD 75ac182), FAIL**: "the Cast decision point is hooked, but
  the hook does not offer the real alternatives, so the gap it reports for the most frequent
  decision (11.4 per game) is understated by about 0.17 turns per game, measured." Also listed
  Jeska's Will / Commune early timing, put-from-hand (Monster Manual, Quicksilver Amulet), the
  finale-tutor and etali-transform gates, single-card search hooks and small Horizon/Hanweir
  items. Acted on: hook fixed and Jeska forcing gate added (117e026), engine-first tier adopted
  from the fixed-hook gap data (final).
- **Critic B round 1 (optimization, HEAD 75ac182), PASS (marginal)**: "The two leftover leads
  below are each bounded at about 0.01 turns per game at most, with weak evidence ... I did not
  find a methodological error that changes any conclusion." Leads: Yavimaya land ranking
  (subsumed by the first-Forest rule) and Finale tutor hold (min X 3 / 5 rejected).
- **Critic A round 3 (coverage, HEAD 1fe3c3f), FAIL (narrow)**: Mole Module's milled-card put
  had no hook and was missing from section 2 (+0.014 ± 0.006 per game). Also put-from-hand of an
  affordable creature (measured +0.0278, worse) and Belbe's Portal's put (under 0.003 per game).
  Acted on in 2a12dfa: Mole Module Target hook, both items documented in section 2.
- **Critic B round 2 (optimization, HEAD 1fe3c3f), FAIL**: the Forsaken Monument tutor rule was in
  the `gap3` data but untried (−0.0326 ± 0.0025 paired), and the per-game gap was weighted
  wrongly (land overstated about 4×). Acted on in 2a12dfa: Monument, else The Immortal Sun, adopted
  (−0.0404); per-game gaps turn-stratified.
- **Critic A round 4 (coverage, HEAD 0dfb39e), PASS**: "Each real choice is either oracled with
  real alternatives or has a valid reason in section 2. I found no unoracled point with a
  plausible gain above about 0.01 turns per game, and no hook that is broken enough to hide a
  gain." It replicated the Etali A/B (−0.0129 ± 0.0022, seeds 70001..80000) and the "Gap on the
  final code" table, and ran fresh cast/tutor/target gaps on 0dfb39e (cast +0.40 ± 0.12 per game).
  Measurement findings, acted on: (1) a pending resample salt could be taken inside a suspended
  probe (4 of about 340 search rows): `take_resample` now ignores suspended tapes; (2) the fetch
  emptiness check recorded a phantom Search decision on every crack: now suspended (the search
  decisions per game in the tables above, about 3.7, include those phantoms; the real count is
  about 2.2, and the per-game search gap was unbiased since phantom rows have 0 gap); (3) the
  resample reshuffles cards the player put on the bottom (Commune, Cosmic Cube, mulligan
  bottoms), which flatters "send a better card to the bottom" alternatives: those gaps are upper
  bounds, consistent with the Cube rule failing its A/B; documented, not changed. Its lead,
  Mole Module first in the engine tier, was A/B-tested and adopted (section 2). Documentation
  gaps added to the not-oracled table.
- **Critic B round 3 (optimization, HEAD 0dfb39e), FAIL**: "When Bello is still in the command
  zone, cast Thran Dynamo or Blinkmoth Urn first if either is castable" was untested, pooled
  −0.0105 ± 0.0007 over 39,996 paired games. Found by summing the per-game gap contribution by
  the policy's pick; the n ≥ 8 screens could not see pairs with n = 5-7. The Etali adoption, the
  round-2 fixes and the stratification (re-stratified by turn × kill turn: cast +0.509 against
  +0.486) were judged sound; mulligan: no exploitable disagreement. Acted on: the rule adopted
  (section 2, replicated on fresh seeds 40001..60000), and the contribution-sum screen added to
  the method (section 4).
- **Critic A round 5 (coverage, HEAD 62a2812)**: killed by a VM restart before a verdict; re-run on
  8dcf5bb (below).
- **Critic B round 4 (optimization, HEAD 62a2812), FAIL**: the first gap data on 62a2812 showed four
  untested cast-order rules (never cast Rings of Brighthearth; Ghalta before Etali; Coveted Jewel
  and Bonehoard Dracosaur before Bello), found with a census-weighted fixed-pair screen
  (`critic-b/r4/pairsum.py`); together −0.0194 ± 0.0012 pooled over 39,996 paired games, with no
  winner's curse. Also: the Bello pair screen had not been re-run after 62a2812, so section 2/4's
  "re-run after every change" was false for that commit, and two stale lines (the section 4 cast gap,
  Etali "first within the tier"). The round-3 rule, the Mole Module adoption, the oracle-only fixes
  and the A/B method were judged correct; mulligan unchanged. Acted on: all four rules adopted
  (section 2, replicated on fresh 1200001..1219999).
- **Critic A round 5 (coverage, HEAD 8dcf5bb), PASS**: "Every policy decision point on HEAD 8dcf5bb
  is either oracled with its real alternatives or left out for a valid reason, and no oracle hook is
  broken." Since round 4 the code adds no new decision kind. It verified the oracle-line fix (oracle
  line = benchmark win turn on 151/151 HEAD seeds), that dropping Rings of Brighthearth as a Cast
  option is valid (casting it was +0.04 to +0.22 worse per decision in every older dataset), and
  that the round-4 resample guard and phantom-Search fixes are in place (search decisions per game
  3.67 → 2.05). Findings: (1) Rings is still treated as a live card outside the cast order (Mystic
  Forge exile, Tibalt's Trickery fodder, Gamble's mana-value count); a dead-card arm measured
  −0.0008 ± 0.0006 per game on fresh 2100001..2109999 (29 of 9,998 games changed), negligible, not
  adopted (that arm also hit an "unaffordable mana cost" panic on seed 2108691, a path only in the
  arm); (2) the all-kinds gap table was still on 2a12dfa: replaced with HEAD data in section 2;
  (3) round-4 finding 3 (the resample reshuffles known-bottom cards) stays open, an upper-bound
  bias only; (4) the post-fix "0 of 1,000" line check had no saved output: noted in section 2;
  (5) the alternative bounds are reasonable. Leftover leads all under 0.01 per game (Birds of
  Paradise → Exploration on turn 1, −0.0083, n = 9). Report: `critic-a-round5.md`, scratch
  `critic-a/r5b/`.
- **Critic B round 5 (optimization, HEAD 8dcf5bb), PASS**: "On fresh data from the HEAD binary, no
  decision kind has a fixed category, pair or pick-level rule with evidence of a gain above about
  0.01 turns per game." The four round-4 rules match its tested arm 29 line for line, and the HEAD
  binary's 9,999 games at offset 20000 are byte-identical to the arm's log. No leakage, weighting
  error, winner's curse or confounding; the One Ring / Sol Ring rejection is consistent with the
  replication rule (pooled −0.0029 ± 0.0008). Mulligan: the oracle does not beat the policy
  (−0.105 ± 0.032 per game). It generated the first all-kinds gap data on the final code (section
  2) and judged section 4's conclusion right: the remaining cast gap (+0.256 ± 0.044 per game) is
  state-specific; the best simple cast rule, green ramp before Bello on turns 2-3, screens at
  −0.0065 ± 0.0083 per game. Non-blocking documentation fixes (stale table, section 4 figures, an
  over-broad "every screen re-run" claim) are applied in this update. Report: `critic-b-round5.md`,
  scratch `critic-b/r5/`.

**Final state: both critics PASS on the same code, HEAD 8dcf5bb** (the commit that records these
verdicts changes only this report). Mean 8.3625 / median 8 / p95 10 (2,000 games, max-turns 20,
hash 500161e1); mean 8.3644 / median 8 / p95 10 (9,999 games, max-turns 25, hash 817f89cc).

## 4. Scalability: what the current method can and cannot find

### What the current method is

`oracle-gap` is a **one-deviation rollout test**. For a sampled decision on the policy's line it
replays the game to that decision, takes one alternative, resamples the unseen library
(12 salts), and plays the rest with the policy. The honest split-salt estimate of
Q^π(s, a) − Q^π(s, π(s)) is a one-step policy-improvement gap. Every adopted change in this audit
was found this way and then confirmed by a paired A/B.

### Its limits, measured on this code

| limit | consequence | evidence here |
|---|---|---|
| **One deviation only** | A gain that needs two coordinated changes, such as holding mana now *and* spending it differently next turn, scores as a loss, because the policy plays the continuation. | Jeska's Will / Commune early: Critic A round 2 found it as an oracle gain, but as a policy rule it measured +0.0030 ± 0.0017 (worse), because the follow-up play did not change. |
| **Policy continuation bias** | The gap measures how good an action is *for this policy*. After a rule changes, every other gap is stale. | The discard gap moved from +0.054 to +0.134 per game between baa4e87 and 318a94d as other rules changed. |
| **Cost** | Each option at each sampled decision costs 12 full replays from turn 0. The final-code all-kinds run (2,742 decisions, about 99k rollouts) took about 10 min on 4 CPUs. Detecting 0.01 turns per game for a kind seen 4 times per game needs a per-decision SE of about 0.0025, i.e. about 10,000 sampled decisions. | The new-kind run: 2,784 decisions in about 45 min. |
| **Bounded alternatives** | The oracle sees only the alternatives a hook lists: top-k by name, "keep one source untapped" payments, one force option per phase. | The bounds are stated per hook in section 2. |
| **Gaps overlap; a gap is not a rule** | A per-game gap is an upper bound on what any rule can recover. Converting a gap into a rule is manual feature-finding: of 14 arms, 6 were adopted. | The cast gap is mostly diffuse. In Critic B rounds 3 and 4 a census-weighted fixed-pair screen on fresh current-code data still found label-level rules worth 0.01-0.02; in round 5 (8dcf5bb) it found none above 0.01 in any kind; see "Gap on the final code". |

On 318a94d the remaining one-deviation gap (turn-stratified, overlapping upper bounds) was
mostly cast (+0.42 ± 0.20; +0.36 ± 0.05 pooled with the 117e026 cast runs), discard (+0.15)
and tutor (+0.11). Land is +0.03 ± 0.04 once stratified. On 2a12dfa it was cast +0.49 ± 0.10 and
every other kind at most about +0.04. On the final code 8dcf5bb ("Gap on the final code") it is cast
+0.19-0.26 per game, tutor +0.049 ± 0.012, payment +0.044 ± 0.015, force +0.059 ± 0.038 and every
other kind under +0.06, with no fixed rule above 0.01 per game in any kind. Until this round simple rules were not exhausted:
Critic B round 2 found the Monument/Sun tutor rule (−0.040) with a cheap fixed-category screen
on the current code's gap data, and Critic B round 3 the Dynamo/Urn-before-Bello rule (−0.0105)
with a contribution sum by policy pick. Those screens are re-run on fresh current-code data in
every critic round; on 8dcf5bb they found nothing left (both critics, round 5). The late-turn cast and the discard gaps show no fixed category with |t| > 2.5
across 55-64 categories. Those gaps are state-specific, and that is where hand-written rules
stop paying.

### Better methods

| method | what it fixes | cost / fit here | verdict |
|---|---|---|---|
| **Determinized MCTS / ISMCTS over the decision tape** (sample libraries, search several decisions deep, UCT) | Coordinated deviations, i.e. a multi-step lookahead. | About 60 decisions per game and about 4 ms per rollout. 1,000 rollouts per decision is about 4 s per decision, or about 4 min per game: about 4 CPU-days per 9,999-game benchmark. It is too slow as the benchmarked policy, but usable as an offline teacher on a few hundred seeds. The tape (`oracle::decide`, deterministic replay) is already the right interface. Plain per-determinization search overestimates (strategy fusion); resampling at each node, as `oracle-gap` does for one step, avoids that. | Useful as a **teacher / two-deviation gap measure**, not as the policy. |
| **Beam search over decisions** (keep the best k partial lines by a heuristic score) | Cheaper lookahead. | Needs a mid-game value estimate to rank partial lines. The per-turn damage progress is too crude: the existing full-knowledge line search uses it and finds foresight, not policy errors (0.35 turns from the library order alone). | A weaker ISMCTS; **not recommended** on its own. |
| **Learned value / policy from oracle data** (approximate policy iteration): label states with the rollout-best action (the honest gap data is exactly that), fit a per-kind scorer on state features, make it the policy, re-measure, repeat (DAgger-style) | Turns diffuse, state-specific gaps into a policy. Each iteration is one policy-improvement step. Cheap at play time. | Already proven twice here: the opening-hand model (a ridge value model, R² 0.82, −0.19 turns) and the cleanup-discard table (−0.013) are one-iteration instances, and the hand model gave the largest single gain of the audit. Needs feature extraction per decision kind and about 10k labelled decisions per kind (about 1-2 h of `oracle-gap` per kind on 4 CPUs). Every iteration still gets a paired A/B. | **Recommended.** |
| **Counterfactual regret minimization** | Equilibrium strategies in adversarial imperfect-information games. | The goldfish is a single-agent problem with chance (the library order) and no adversary. Versus opponents are fixed scripted agents, so the best response is also single-agent. CFR's regret matching reduces to expected-value maximization here, at much higher cost (the information sets are whole hand/board/library-knowledge states). | **Not applicable**; not recommended. |

### Recommendation

1. Keep the **cheap fixed-category screen**, plus a **contribution-sum table** (the per-game gap
   contribution summed by policy pick and by (pick, alternative), Critic B round 3's
   `critic-b/r3/contrib.py`, which finds rare pairs with a large delta), on fresh current-code gap data after every
   change; it found the largest late gain. Then replace hand-written rules with **learned
   per-kind scorers trained on rollout labels**, in order of remaining stratified gap: cast
   choice first (about +0.19-0.26 per game on 8dcf5bb, concentrated in the turns before the
   kill), then tutor, payment and force (about +0.04-0.06 each). Start with a linear or gradient-boosted scorer over the hand-model card weights,
   mana available and needed, lands in play, and turn. Data: `oracle-gap` on fresh seed ranges
   (CIC_GAP_KINDS per kind). Adopt only with a paired fresh-seed A/B, as now.
2. Use **ISMCTS on a few hundred seeds** as a teacher for the cases one-deviation tests cannot
   score (cast-vs-hold sequencing, Jeska's Will timing). Its two-deviation gap tells whether a
   learned scorer needs lookahead features.
3. Keep `oracle-gap` as the **measurement** tool: honest split-salt, per-kind, with every new
   hook a no-op outside oracle mode (passive hashes pinned).
4. Do not pursue CFR for goldfish or versus-vs-scripted-agents.

## Reproduce

```
cic-sim mulligan-audit reports/dumpster-dig.compile.json --first-seed 100001 --seeds 2000 --steps 0,1 --salts 24 --output s01.jsonl
cic-sim mulligan-audit reports/dumpster-dig.compile.json --first-seed 100001 --seeds 1000 --steps 2 --salts 16 --max-alternative-bottoms 1 --output s2.jsonl   # 891 seeds used
cic-sim mulligan-audit reports/dumpster-dig.compile.json --first-seed 100001 --seeds 2000 --steps 2,3,4,5 --salts 0 --max-alternative-bottoms 0 --output vk.jsonl
python3 scripts/mulligan_analysis.py fit s01.jsonl s2.jsonl --rust src/goldfish/hand_model.rs
cic-sim mulligan-audit reports/dumpster-dig.compile.json --first-seed 300001 --seeds 400 --steps 0,1,2 --salts 12 --max-alternative-bottoms 1 --output post.jsonl
python3 scripts/mulligan_analysis.py audit post.jsonl --v3 9.65
cic-sim oracle-gap reports/dumpster-dig.compile.json --first-seed 400001 --seeds 150 --per-kind 2 --max-options 6 --salts 12 --output gap.jsonl
python3 scripts/mulligan_analysis.py gap gap.jsonl
python3 ../scripts/discard_table.py gap1.jsonl gap2.jsonl --rust src/goldfish/discard_table.rs
CIC_MULL=off cic-sim benchmark-goldfish ...   # the old land rule, for A/B
CIC_DISCARD=off cic-sim benchmark-goldfish ...   # the old discard rule, for A/B
CIC_SEED_OFFSET=20000 CIC_GAME_LOG=g.tsv cic-sim benchmark-goldfish ... --games 9999   # paired A/B on fresh seeds
cic-sim oracle-gap reports/dumpster-dig.compile.json --first-seed 900001 --seeds 300 --per-kind 1000 --salts 0 --output census.jsonl   # census
CIC_GAP_KINDS=force,target,free-cast,finale-x,timing,payment cic-sim oracle-gap reports/dumpster-dig.compile.json --first-seed 910001 --seeds 400 --per-kind 3 --max-options 6 --salts 12 --output gapnew.jsonl
CIC_ORACLE_VERSUS=1 cic-sim oracle-gap reports/dumpster-dig.compile.json --first-seed 930001 --seeds 300 --per-kind 1000 --salts 0 --output vcensus.jsonl   # versus blocks
python3 r4/subgap.py census.jsonl 300 gapnew.jsonl   # per sub-decision (analysis dir)
CIC_PAY=old cic-sim benchmark-goldfish ...   # the old mana-planner order, for A/B
CIC_ETALI=old cic-sim benchmark-goldfish ...   # the tier without Etali, for A/B
CIC_COMMANDER=old CIC_MOLE_FIRST=old cic-sim benchmark-goldfish ...   # commander always first, engine tier by mana value (0dfb39e)
CIC_RINGS=old CIC_GHALTA=old CIC_BELLO_LATE=old cic-sim benchmark-goldfish ...   # the four Critic B round 4 rules off (62a2812)
python3 critic-b/r4/pairsum.py cast census.jsonl 300 5 gapcast.jsonl   # fixed-pair screen (analysis dir)
```
