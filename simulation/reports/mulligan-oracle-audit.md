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
| + four artifact engines join the engine-first tier (final) | **8.4520** | **8** | **10** | **8.4593** | **8** | **10** | f7cddeeb / 29ca5281 |

Matthew's suspicion was right: the mulligan was the biggest leak. The opening-hand model alone
took 0.19-0.21 turns off the mean and one turn off both the median and p95. In total the mean
fell 0.34 turns (2k: 8.7885 → 8.4520) / 0.34 turns (9,999: 8.8031 → 8.4593). Wins by turn 10: 92.6% → 96.1% (2k),
93.05% → 95.68% (9,999). `CIC_MULL=off` reproduces the old mulligan rule exactly and `CIC_DISCARD=off` the old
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

### Decision points not oracled, and why

Each of these was checked against the code. They are either single-option in the goldfish,
dominated, or a feasibility solver rather than a choice.

| decision | where | why not oracled |
|---|---|---|
| Which creatures attack | `combat_phase` | Goldfish opponents never block, so attacking with every untapped creature is dominant. The one trade-off, a creature whose `{T}` ability outvalues its attack (`attack_outvalues_tap_activation`), is a measured rule; the per-activation gate lets the oracle decline the activation but not force it over the attack. |
| Blocks | `versus::choose_blocks` | Versus mode only; the passive goldfish has no opposing attackers. |
| Mana payment (which sources tap) and any-color choices | `plan_mana_sources`, `choose_mana_for_cost`, `choose_mana_for_playable_card` | A constraint solver that finds a payment and keeps the most flexible sources untapped. A spell that is castable either way is decided by the Cast oracle; a different payment can only matter through a second spell the same phase, which the Cast oracle also sees. The alternatives are combinatorial and mostly equivalent. |
| Finale of Devastation X | `cast_finale` (`largest_payable_x`) | X is the mana value of the chosen creature (the minimum that fetches it); larger X only matters at X ≥ 10, which is the gated "finale-pump" option. The creature itself is now a Tutor decision. |
| Modal ETB: The Mightstone and Weakstone | `goldfish_mode_effects` | The only supported modal trigger. The boost mode can only target the goldfish's own creatures (opponents have none), so it never advances a goldfish game. Draw is dominant. |
| Discover / Cosmic Cube free cast | `resolve_discover`, `is_free_castable_permanent` | Cast it free versus put it in hand: casting a permanent the policy would cast anyway, for free, dominates. Non-permanents go to hand (the only legal use). |
| Rings of Brighthearth copies | `copy_search_with_rings`, Aggravated Assault (line ~5364) | Paid only for fetch searches (when the best affordable play survives the {2}) and Aggravated Assault copies; every other copy is declined. Not separately oracled. Rings is rarely in play: its opening-hand weight is the worst in the deck (+0.46), so it is bottomed or discarded. |
| Equip target (Conqueror's Flail) | `equip_target` | Do/skip is gated ("equip"). The target must stay a creature and be able to attack. No goldfish creature is ever blocked, so every attacker's power counts the same and the choice among eligible targets cannot change damage. |
| Aura land target (Utopia Sprawl, Wild Growth) | `aura_land_target` | Any untapped land of the right type is equivalent; the color is now oracled. |
| Planeswalker ability choice (Sarkhan Unbroken) | `planeswalker::activate_planeswalkers` | Already chosen by the predictor over clone resolutions of each loyalty ability versus none, and gated ("planeswalker"). |
| Opponent choices (opponents' votes, opponent free casts) | `opponent.rs`, `etali_saga.rs` | Not the goldfish player's decisions. |
| The goldfish's own Coercive Portal vote | `opponent::predict_portal_votes` | Chosen by the predictor over the outcomes; rare (Portal is cast about 0.023 times per game). |
| Etali's "cast any number of the revealed cards" | `etali_saga.rs` (free casts) | The policy casts every free hit, which is dominant in a goldfish game (free mana value, no downside). |
| Cragcrown Pathway face | goldfish land play | Always the red face. Critic A measured forcing green: 9,999 8.5955 vs 8.5976 (−0.002, noise). |
| Belbe's Portal activation, Zoological Study (Monster Manual adventure), held cards (Beast Within/Chaos Warp on own permanents, Burgeoning, Vandalblast, Heroic Intervention, Subterranean Tremors, Abrade, Krosan Grip, Force of Vigor, Deflecting Swat, Tibalt's Trickery as a counterspell) | `is_never_played_card`, `is_policy_cast_spell` | Never useful against goldfish opponents (no opposing permanents, spells or attackers), or documented under-uses. Monster Manual and Quicksilver Amulet put-from-hand together happen about 0.017 times per game, under 0.01. |
| Urza's Saga chapter III target | `etali_saga.rs` (renewable yield first) | Sol Ring 1,829, Voltaic Key 349, Lotus Petal 79 of 2,257 (Critic A run); the yield rule is dominant. |
| Cosmic Cube top-six pick, Mole Module put, crew, Voltaic Key untap target | `resolve_cosmic_cube_trigger`, `choose_activation`, `crew_vehicles` | Each takes the highest mana value or yield; do/skip of the activations is gated per activation. These are rare (Voltaic Key about 0.29 per game) and look dominant; not measured individually. |
| Shocklands pay 2 life; fetch lands crack at once | `ConserveLife`, `activate_available_searches` | Life is irrelevant against goldfish opponents (no damage is dealt to the goldfish), so untapped is dominant; cracking at once shuffles before any draw and enables landfall now. |
| Skip-only gates (finale-pump below X ≥ 10, Coercive Portal casts, Rings copies) | `gated` | The oracle can skip these but not force them. Measured policy thresholds: Finale ungated pump 9.474 vs 9.472, and fetch thresholds in the `cast_finale` docs. Portal is an end-game card by design. Rings copies are paid only where they add a land or a combat. Hanweir haste, the one force case Critic A flagged as plausible, now has an oracle force option. |
| Random discard (Gamble, Reckless Handling) | `random_spells` | Random by the card's text; whether to cast is gated ("random-tutor") and the tutor target is oracled. |
| Mulligan steps 3+ | `london_mulligan` | The land rule decides, but the Mulligan oracle covers every step (the gap rows include them); reached in under 5% of games. |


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

The discard table is fit on seeds 400001.. and 500001.., disjoint from every benchmark seed. It
only applies when every card in hand has an opening-hand model weight (the Bello deck), so
other decks keep the old rule. Paired A/B runs use the new diagnostic
`CIC_SEED_OFFSET` / `CIC_GAME_LOG` benchmark variables (seeds n+1..n+games, one line per game).

The rest of the tutor gap has no stable structure. Akroma's Memorial, Monster Manual and
Belbe's Portal picks each lose to a different card on each seed (see the per-pick table in
the analysis). A first discard rule (highest mana value) failed, but a shrunk per-card score table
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
- Round 3 (both critics on the final code): pending.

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
```
