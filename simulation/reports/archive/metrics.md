# Bello deck metrics: knockouts, pressure, resources, interaction, resilience (Dec 27, 2026)

**Answer first.** Bello knocks out its **first opponent on own turn 6.67 on average (median 7,
p95 8)**, the second on 7.75 (median 8), and the third, which is the win, on 8.36 (median 8)
in the passive goldfish (9,999 games). Against the opponent agents (versus) the numbers are
the same within noise: first knockout 6.62, second 7.73, win 8.365, with 9,998 of 9,999 games
won. Bello is cast by turn 3 in 87.5% of games. The board is lethal by the end of turn 8 in
83.5% of goldfish games (83.7% versus).

| 9,999 games, same seeds | Goldfish | Versus |
|---|---:|---:|
| First knockout, mean / median / p95 | 6.6745 / 7 / 8 | 6.6247 / 7 / 8 |
| Second knockout, mean / median / p95 | 7.7477 / 8 / 10 | 7.7269 / 8 / 9 |
| Third knockout (win), mean / median / p95 | 8.3644 / 8 / 10 | 8.3650 / 8 / 10 |
| Win rate | 100.00% | 99.99% (1 deck-out) |
| Bello first cast, mean / median | 2.8687 / 3 | 2.8575 / 3 |
| First lethal-on-board turn, mean / median | 7.6966 / 8 | 7.6812 / 8 |
| Kept seven (no mulligan) | 30.9% | 30.9% |

Regenerate the numbers with:

```
cargo run --release --manifest-path simulation/Cargo.toml -- metrics-report \
  simulation/reports/dumpster-dig.compile.json --games 2000 --games 9999 \
  --json simulation/reports/metrics.json --markdown <file>
```

`metrics.json` is the machine-readable output. It holds both full benchmark reports for each
game count, each with a `deck_metrics` section, plus `deltas`. `benchmark-goldfish` and
`benchmark-versus` now also print `deck_metrics` in their JSON. These metrics only observe
the games. They are not part of the result hash, and all four hashes are unchanged:
goldfish 2k `500161e1`, 9,999 `817f89cc`; versus 2k `4ad209ed`, 9,999 `9a94c5e3`.

## What this is, and what it is not

DeckCheck's Threat Index uses AI to score 12 benchmarks in 5 groups: resources, access,
pressure, interaction, and resilience. This report uses the same five headings, but every
number here is **measured from simulated games** of the policy. Nothing is scored or rated.
It is **not** DeckCheck's index, and it does not try to reproduce it or map onto its scale.

| Group | Measured here |
|---|---|
| Pressure | knockout turns (first, second, third), opponent life lost by turn, combat damage by turn, board power by turn, % of games lethal on board by turn N |
| Resources | mana produced and spent on spells by turn (per turn and cumulative), lands on the battlefield, land-drop hit rate |
| Access | cards drawn by turn, Bello's first-cast turn distribution, mulligan steps and keep rate |
| Interaction (versus) | interaction spells cast by each side, permanents they removed, times Bello left the battlefield (removals suffered), versus-minus-goldfish deltas |
| Resilience (basics) | deck-out rate, commander recasts per game |

Not in this slice: a **board-wipe recovery scenario mode** (wipe the board on turn N and
measure the turns lost). It needs a new scenario mode and is the follow-up for resilience.
Resilience against real interaction also needs opponents who cast interaction (approximation
V3, below).

## Approximations in these metrics (shortcut audit)

- **M1 Knockout timing.** A knockout is credited to Bello's own turn number. A knockout during
  the opponents' turns after own turn *n* counts as turn *n*. In the passive goldfish, every
  knockout comes from Bello's own damage against opponents who never block, so the goldfish
  turns are the **optimistic** bound. In versus, opponents can also die to their own life
  payments or by decking (`opponents_dead_to_own_payments`, `opponents_decked`). Neither
  happened in these runs (0 at 2,000 and at 9,999).
- **M2 Opponent life lost** is 40 minus life, capped at 40 for each opponent, net of any life
  gain. In versus it **includes opponents' own shockland and fetch payments**, which is why
  versus already shows 0.97 life lost on turn 2 with 0 combat damage. This is the most likely
  reason, though not verified by an A/B, that versus first knockouts come about 0.05 turns
  *earlier* than in goldfish. "Combat damage (cum.)" is Bello's combat damage only, without
  the cap, so it includes overkill.
- **M3 Board power and lethal on board.** Board power is the sum of the positive power of
  Bello's creatures at the end of the turn. Tapped and summoning-sick creatures count,
  because they can all attack next turn. Lethal on board means board power is at least the
  living opponents' total remaining life. This ignores double strike, evasion, pump,
  blockers (versus has blockers), commander damage, and whether the damage can be split
  exactly across three opponents. It is a goldfish-style indicator, not a proof of a kill.
  Games already won count as lethal.
- **M4 Mana.** "Produced" is mana added by mana abilities (the existing instrumentation).
  "Spent on spells" is the mana value of spells cast plus commander tax and additional
  generic costs. It excludes activated-ability costs, so spent can be lower than produced
  even when no mana was wasted.
- **M5 Cards drawn** counts the kept opening seven plus every later draw, including turn 1
  (Commander multiplayer: the first player draws). It does not count mulligan redraws.
- **M6 Removals suffered** is commander casts minus "Bello is on the battlefield at game
  end". It counts any departure (combat death, sacrifice, the deck's own symmetric
  interaction) and misses a flicker that returns Bello directly. It is 0 in the passive
  goldfish and 0.0008 per game in versus at 9,999 games (8 departures). Opponents never cast
  removal (V3), so the only causes are combat and the deck's own symmetric interaction.
- **M7 Interaction is one-sided.** Opponents cast **0** interaction spells by construction
  (versus approximation V3: Counterspell, Swords to Plowshares, Path to Exile and the rest are
  drawn and held). The table shows how many they drew. Bello's interaction counts exclude
  Burgeoning, a ramp enchantment cast by the same chooser, which is listed separately.
- **M8 Survivor bias in "alive" columns.** Columns marked "alive" (and the per-turn mana,
  lands, and land-drop figures) average only the games still running at that turn. Late
  turns are the slow games, which is why board power falls after turn 9. Cumulative columns
  and "by turn" rates cover all games, and a finished game carries its final value forward.

The rest of this report is generated by `metrics-report`.

## 2000 games (seeds 1..2000, --max-turns 40)

Result hashes (unchanged by the metrics): goldfish `500161e1`, versus `4ad209ed`.

### Knockouts (own turn of each opponent's knockout)

| Mode | Knockout | Mean | Median | p95 | Games without |
|---|---|---:|---:|---:|---:|
| goldfish | first | 6.6740 | 7 | 8 | 0 |
| goldfish | second | 7.7400 | 8 | 10 | 0 |
| goldfish | third (win) | 8.3625 | 8 | 10 | 0 |
| versus | first | 6.6265 | 7 | 8 | 0 |
| versus | second | 7.7200 | 8 | 10 | 0 |
| versus | third (win) | 8.3697 | 8 | 10 | 1 |

Share of games with the knockout done by the end of own turn N:

| Mode | Knockout | T3 | T4 | T5 | T6 | T7 | T8 | T9 | T10 | T11 | T12 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| goldfish | first | 0.0% | 0.1% | 4.9% | 46.1% | 87.7% | 96.0% | 99.0% | 99.5% | 99.8% | 99.8% |
| goldfish | second | 0.0% | 0.0% | 0.1% | 6.2% | 43.9% | 83.7% | 94.8% | 98.5% | 99.4% | 99.7% |
| goldfish | all three | 0.0% | 0.0% | 0.1% | 0.9% | 18.9% | 60.9% | 89.0% | 96.3% | 98.5% | 99.6% |
| goldfish | lethal on board | 0.0% | 0.0% | 0.3% | 8.6% | 46.8% | 84.0% | 94.7% | 98.3% | 99.2% | 99.7% |
| versus | first | 0.0% | 0.1% | 5.9% | 48.8% | 88.5% | 96.2% | 98.9% | 99.5% | 99.8% | 99.8% |
| versus | second | 0.0% | 0.0% | 0.1% | 7.0% | 45.1% | 83.5% | 95.0% | 98.5% | 99.4% | 99.7% |
| versus | all three | 0.0% | 0.0% | 0.1% | 1.1% | 19.0% | 60.5% | 88.8% | 96.1% | 98.5% | 99.4% |
| versus | lethal on board | 0.0% | 0.0% | 0.2% | 9.6% | 47.2% | 83.9% | 94.7% | 98.2% | 99.2% | 99.7% |

### Pressure by own turn, goldfish (mean / median)

| Turn | Games alive | Opponent life lost (cum., capped 40 each) | Combat damage (cum.) | Board power (alive) | Lethal on board by turn |
|---:|---:|---:|---:|---:|---:|
| 1 | 2000 | 0.00 / 0 | 0.00 / 0 | 0.00 / 0 | 0.0% |
| 2 | 2000 | 0.00 / 0 | 0.00 / 0 | 1.20 / 0 | 0.0% |
| 3 | 2000 | 1.75 / 0 | 1.78 / 0 | 3.70 / 3 | 0.0% |
| 4 | 2000 | 8.08 / 7 | 8.15 / 7 | 7.94 / 7 | 0.0% |
| 5 | 2000 | 19.51 / 18 | 19.62 / 18 | 15.22 / 14 | 0.3% |
| 6 | 1999 | 39.94 / 37 | 40.60 / 37 | 27.23 / 23 | 8.6% |
| 7 | 1982 | 70.92 / 67 | 79.32 / 68 | 46.94 / 39 | 46.8% |
| 8 | 1622 | 97.91 / 111 | 128.00 / 119 | 66.57 / 56 | 84.0% |
| 9 | 782 | 108.23 / 120 | 155.19 / 145 | 75.27 / 62 | 94.7% |
| 10 | 220 | 111.14 / 120 | 162.75 / 150 | 72.95 / 57.5 | 98.3% |
| 11 | 74 | 112.04 / 120 | 164.87 / 151 | 61.78 / 49 | 99.2% |
| 12 | 30 | 112.40 / 120 | 165.63 / 152 | 54.90 / 51.5 | 99.7% |
| 13 | 8 | 112.54 / 120 | 165.78 / 152 | 48.62 / 45.5 | 99.9% |
| 14 | 5 | 112.61 / 120 | 165.94 / 152 | 72.40 / 57 | 100.0% |

### Pressure by own turn, versus (mean / median)

| Turn | Games alive | Opponent life lost (cum., capped 40 each) | Combat damage (cum.) | Board power (alive) | Lethal on board by turn |
|---:|---:|---:|---:|---:|---:|
| 1 | 2000 | 0.00 / 0 | 0.00 / 0 | 0.00 / 0 | 0.0% |
| 2 | 2000 | 0.97 / 1 | 0.00 / 0 | 1.25 / 0 | 0.0% |
| 3 | 2000 | 3.44 / 3 | 1.77 / 0 | 3.76 / 3 | 0.0% |
| 4 | 2000 | 9.80 / 9 | 7.95 / 7 | 8.03 / 7 | 0.0% |
| 5 | 2000 | 21.37 / 20 | 19.40 / 18 | 15.30 / 14 | 0.2% |
| 6 | 1999 | 41.75 / 39 | 40.32 / 37 | 27.36 / 23 | 9.6% |
| 7 | 1979 | 72.17 / 68 | 78.06 / 67 | 46.58 / 39 | 47.2% |
| 8 | 1619 | 98.44 / 111 | 125.88 / 118 | 66.22 / 56 | 83.9% |
| 9 | 789 | 108.81 / 120 | 153.68 / 144 | 76.41 / 63 | 94.7% |
| 10 | 224 | 111.70 / 120 | 161.67 / 149 | 76.47 / 57.5 | 98.2% |
| 11 | 77 | 112.62 / 120 | 163.80 / 150 | 59.53 / 52 | 99.2% |
| 12 | 29 | 113.01 / 120 | 164.46 / 150 | 51.52 / 50 | 99.7% |
| 13 | 12 | 113.16 / 120 | 164.73 / 150 | 55.67 / 57.5 | 99.8% |
| 14 | 6 | 113.25 / 120 | 165.06 / 150 | 116.33 / 54 | 100.0% |

### Resources and access by own turn, goldfish (mean / median)

| Turn | Mana produced | Mana spent on spells | Mana produced (cum.) | Mana spent (cum.) | Cards drawn (cum.) | Lands on battlefield | Land drop made |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.55 / 0 | 0.54 / 0 | 0.55 / 0 | 0.54 / 0 | 8.00 / 8 | 1.06 / 1 | 100.0% |
| 2 | 2.06 / 2 | 1.96 / 2 | 2.60 / 2 | 2.50 / 2 | 9.00 / 9 | 2.29 / 2 | 98.4% |
| 3 | 3.54 / 3 | 3.34 / 3 | 6.14 / 6 | 5.83 / 5 | 10.18 / 10 | 3.20 / 3 | 88.4% |
| 4 | 4.67 / 5 | 4.48 / 5 | 10.82 / 10 | 10.31 / 10 | 12.10 / 12 | 4.15 / 4 | 81.8% |
| 5 | 6.46 / 6 | 6.13 / 6 | 17.27 / 17 | 16.44 / 16 | 15.09 / 15 | 5.15 / 5 | 82.8% |
| 6 | 8.61 / 8 | 7.83 / 7 | 25.88 / 25 | 24.26 / 24 | 19.46 / 19 | 6.29 / 6 | 88.3% |
| 7 | 10.57 / 10 | 9.67 / 9 | 36.36 / 36 | 33.85 / 33 | 24.78 / 24 | 7.55 / 8 | 92.9% |
| 8 | 10.95 / 11 | 10.53 / 10 | 45.24 / 45 | 42.38 / 42 | 28.71 / 28 | 8.67 / 9 | 94.0% |
| 9 | 10.55 / 11 | 10.71 / 10.5 | 49.37 / 49 | 46.57 / 46 | 30.30 / 29 | 9.40 / 9 | 93.4% |
| 10 | 10.59 / 10 | 10.20 / 10 | 50.53 / 50 | 47.69 / 47 | 30.77 / 30 | 9.18 / 9 | 88.2% |
| 11 | 9.69 / 10 | 9.28 / 8.5 | 50.89 / 50 | 48.04 / 47 | 30.91 / 30 | 8.99 / 9 | 85.1% |
| 12 | 8.37 / 9 | 7.60 / 7.5 | 51.02 / 50 | 48.15 / 47.5 | 30.95 / 30 | 9.13 / 9 | 80.0% |
| 13 | 11.12 / 9.5 | 9.38 / 8.5 | 51.06 / 50 | 48.19 / 48 | 30.96 / 30 | 8.25 / 8 | 75.0% |
| 14 | 10.60 / 12 | 12.40 / 12 | 51.09 / 50.5 | 48.22 / 48 | 30.97 / 30 | 9.60 / 10 | 80.0% |

### Resources and access by own turn, versus (mean / median)

| Turn | Mana produced | Mana spent on spells | Mana produced (cum.) | Mana spent (cum.) | Cards drawn (cum.) | Lands on battlefield | Land drop made |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.57 / 0 | 0.56 / 0 | 0.57 / 0 | 0.56 / 0 | 8.00 / 8 | 1.06 / 1 | 100.0% |
| 2 | 2.10 / 2 | 2.00 / 2 | 2.67 / 2 | 2.56 / 2 | 9.00 / 9 | 2.32 / 2 | 97.6% |
| 3 | 3.58 / 3 | 3.37 / 3 | 6.25 / 6 | 5.93 / 6 | 10.18 / 10 | 3.23 / 3 | 87.2% |
| 4 | 4.72 / 5 | 4.52 / 5 | 10.97 / 10 | 10.46 / 10 | 12.07 / 12 | 4.17 / 4 | 80.3% |
| 5 | 6.49 / 6 | 6.14 / 6 | 17.46 / 17 | 16.60 / 16 | 15.05 / 15 | 5.19 / 5 | 82.2% |
| 6 | 8.63 / 8 | 7.83 / 7 | 26.09 / 25 | 24.42 / 24 | 19.40 / 19 | 6.34 / 6 | 88.2% |
| 7 | 10.58 / 10 | 9.70 / 9 | 36.56 / 36 | 34.02 / 33 | 24.73 / 24 | 7.60 / 8 | 92.3% |
| 8 | 10.98 / 11 | 10.62 / 10 | 45.45 / 45 | 42.62 / 42 | 28.74 / 28 | 8.75 / 9 | 93.4% |
| 9 | 10.85 / 11 | 11.05 / 11 | 49.73 / 49 | 46.98 / 46 | 30.44 / 29 | 9.48 / 10 | 92.8% |
| 10 | 10.67 / 10 | 10.41 / 10 | 50.92 / 50 | 48.14 / 47.5 | 30.91 / 30 | 9.28 / 9 | 88.8% |
| 11 | 9.66 / 10 | 9.55 / 10 | 51.29 / 51 | 48.51 / 48 | 31.05 / 30 | 9.16 / 9 | 84.4% |
| 12 | 8.76 / 9 | 7.62 / 8 | 51.42 / 51 | 48.62 / 48 | 31.09 / 30 | 9.07 / 9 | 79.3% |
| 13 | 11.50 / 12.5 | 10.83 / 12.5 | 51.49 / 51 | 48.69 / 48 | 31.11 / 30 | 9.17 / 9 | 75.0% |
| 14 | 10.33 / 12.5 | 13.33 / 14.5 | 51.52 / 51 | 48.73 / 48 | 31.12 / 30 | 10.50 / 11.5 | 83.3% |

### Commander, mulligans, resilience

| Metric | Goldfish | Versus |
|---|---:|---:|
| Commander first cast, mean turn | 2.8490 | 2.8375 |
| Commander first cast, median turn | 3 | 3 |
| Commander cast by turn 2 | 36.9% | 38.4% |
| Commander cast by turn 3 | 88.3% | 88.2% |
| Commander cast by turn 4 | 95.1% | 95.1% |
| Games commander never cast | 0 | 0 |
| Commander casts per game | 1.0000 | 1.0020 |
| Commander recasts per game | 0.0000 | 0.0020 |
| Commander left the battlefield per game (removals suffered) | 0.0000 | 0.0020 |
| Games where the commander left the battlefield | 0.0% | 0.2% |
| Kept seven (no mulligan) | 31.9% | 31.9% |
| Mulligans per game | 1.1010 | 1.1010 |
| Mulligan steps (steps: games) | 0: 639, 1: 738, 2: 445, 3: 143, 4: 31, 5: 3, 6: 1 | 0: 639, 1: 738, 2: 445, 3: 143, 4: 31, 5: 3, 6: 1 |
| Deck-out rate | 0.0% | 0.1% |
| Win rate | 100.0% | 100.0% |
| Losses (deck player defeated) | 0 | 0 |

### Interaction (versus only)

| Metric | Value |
|---|---:|
| Bello-deck interaction spells cast | 44 (0.0220 per game) |
| &nbsp;&nbsp;subterranean tremors | 11 |
| &nbsp;&nbsp;abrade | 10 |
| &nbsp;&nbsp;untimely malfunction | 10 |
| &nbsp;&nbsp;vandalblast | 7 |
| &nbsp;&nbsp;chaos warp | 5 |
| &nbsp;&nbsp;force of vigor | 1 |
| &nbsp;&nbsp;of which precombat | 42 |
| Opponent permanents destroyed or removed by Bello-deck interaction | 35 (0.0175 per game) |
| Bello-deck permanents destroyed by its own interaction (symmetric effects) | 22 (0.0110 per game) |
| Burgeoning cast (ramp; cast by the same chooser, not counted above) | 385 (0.1925 per game) |
| Opponent interaction spells cast | 0 (approximation V3: held, never cast) |
| Damage dealt to the Bello player | 2410 (1.2050 per game) |
| Bello-deck creatures died in combat | 2 (0.0010 per game) |
| Opponent creatures died in combat | 565 (0.2825 per game) |
| Opponent blocks | 566 (0.2830 per game) |
| Opponent interaction cards drawn (held) | 1266 (0.6330 per game) |
| Opponent spells cast | 5948 (2.9740 per game) |
| Opponent attacks | 2292 (1.1460 per game) |

### Versus minus goldfish (same seeds)

| Metric | Delta |
|---|---:|
| Win rate | -0.05 pp |
| Mean win turn | +0.0072 |
| Mean first-knockout turn | -0.0475 |
| Mean second-knockout turn | -0.0200 |
| Commander left the battlefield per game | +0.0020 |

## 9999 games (seeds 1..9999, --max-turns 40)

Result hashes (unchanged by the metrics): goldfish `817f89cc`, versus `9a94c5e3`.

### Knockouts (own turn of each opponent's knockout)

| Mode | Knockout | Mean | Median | p95 | Games without |
|---|---|---:|---:|---:|---:|
| goldfish | first | 6.6745 | 7 | 8 | 0 |
| goldfish | second | 7.7477 | 8 | 10 | 0 |
| goldfish | third (win) | 8.3644 | 8 | 10 | 0 |
| versus | first | 6.6247 | 7 | 8 | 0 |
| versus | second | 7.7269 | 8 | 9 | 0 |
| versus | third (win) | 8.3650 | 8 | 10 | 1 |

Share of games with the knockout done by the end of own turn N:

| Mode | Knockout | T3 | T4 | T5 | T6 | T7 | T8 | T9 | T10 | T11 | T12 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| goldfish | first | 0.0% | 0.0% | 5.4% | 46.0% | 87.8% | 96.2% | 98.6% | 99.3% | 99.6% | 99.8% |
| goldfish | second | 0.0% | 0.0% | 0.2% | 7.0% | 43.5% | 83.6% | 94.9% | 98.0% | 99.0% | 99.5% |
| goldfish | all three | 0.0% | 0.0% | 0.0% | 1.5% | 19.5% | 61.0% | 88.9% | 96.1% | 98.3% | 99.2% |
| goldfish | lethal on board | 0.0% | 0.0% | 0.3% | 9.2% | 46.7% | 83.5% | 94.8% | 97.9% | 98.9% | 99.4% |
| versus | first | 0.0% | 0.0% | 6.5% | 49.0% | 88.6% | 96.3% | 98.6% | 99.3% | 99.6% | 99.8% |
| versus | second | 0.0% | 0.0% | 0.2% | 7.5% | 44.9% | 83.7% | 95.0% | 97.9% | 99.0% | 99.5% |
| versus | all three | 0.0% | 0.0% | 0.0% | 1.4% | 19.7% | 61.1% | 88.6% | 96.1% | 98.3% | 99.1% |
| versus | lethal on board | 0.0% | 0.0% | 0.3% | 9.8% | 47.7% | 83.7% | 94.7% | 97.9% | 98.9% | 99.4% |

### Pressure by own turn, goldfish (mean / median)

| Turn | Games alive | Opponent life lost (cum., capped 40 each) | Combat damage (cum.) | Board power (alive) | Lethal on board by turn |
|---:|---:|---:|---:|---:|---:|
| 1 | 9999 | 0.00 / 0 | 0.00 / 0 | 0.00 / 0 | 0.0% |
| 2 | 9999 | 0.00 / 0 | 0.00 / 0 | 1.20 / 0 | 0.0% |
| 3 | 9999 | 1.76 / 0 | 1.79 / 0 | 3.70 / 3 | 0.0% |
| 4 | 9999 | 8.06 / 7 | 8.13 / 7 | 8.07 / 7 | 0.0% |
| 5 | 9999 | 19.77 / 18 | 19.89 / 18 | 15.50 / 14 | 0.3% |
| 6 | 9998 | 40.37 / 37 | 41.27 / 37 | 27.66 / 24 | 9.2% |
| 7 | 9854 | 71.56 / 68 | 80.28 / 70 | 47.35 / 40 | 46.7% |
| 8 | 8050 | 98.59 / 113 | 130.40 / 121 | 68.91 / 57 | 83.5% |
| 9 | 3902 | 109.03 / 120 | 158.11 / 146 | 76.86 / 63 | 94.8% |
| 10 | 1114 | 111.79 / 120 | 165.58 / 151 | 71.94 / 57 | 97.9% |
| 11 | 387 | 112.69 / 120 | 167.75 / 152 | 61.64 / 50 | 98.9% |
| 12 | 169 | 113.08 / 120 | 168.56 / 152 | 55.28 / 46 | 99.4% |
| 13 | 82 | 113.33 / 120 | 168.97 / 153 | 58.65 / 53.5 | 99.8% |
| 14 | 47 | 113.45 / 120 | 169.22 / 153 | 61.02 / 59 | 99.9% |

### Pressure by own turn, versus (mean / median)

| Turn | Games alive | Opponent life lost (cum., capped 40 each) | Combat damage (cum.) | Board power (alive) | Lethal on board by turn |
|---:|---:|---:|---:|---:|---:|
| 1 | 9999 | 0.00 / 0 | 0.00 / 0 | 0.00 / 0 | 0.0% |
| 2 | 9999 | 0.98 / 1 | 0.00 / 0 | 1.24 / 0 | 0.0% |
| 3 | 9999 | 3.42 / 3 | 1.77 / 0 | 3.74 / 3 | 0.0% |
| 4 | 9999 | 9.81 / 9 | 7.93 / 7 | 8.13 / 7 | 0.0% |
| 5 | 9999 | 21.63 / 20 | 19.64 / 18 | 15.56 / 14 | 0.3% |
| 6 | 9998 | 42.15 / 39 | 40.89 / 37 | 27.77 / 24 | 9.8% |
| 7 | 9855 | 72.90 / 70 | 79.60 / 69 | 47.39 / 40 | 47.7% |
| 8 | 8028 | 99.21 / 115 | 129.13 / 120 | 68.69 / 56 | 83.7% |
| 9 | 3889 | 109.59 / 120 | 156.37 / 144 | 76.18 / 63 | 94.7% |
| 10 | 1134 | 112.33 / 120 | 163.96 / 149 | 72.48 / 58 | 97.9% |
| 11 | 391 | 113.26 / 120 | 165.99 / 150 | 57.68 / 50 | 98.9% |
| 12 | 173 | 113.66 / 120 | 166.79 / 151 | 54.42 / 47 | 99.4% |
| 13 | 89 | 113.91 / 120 | 167.27 / 151 | 61.69 / 54 | 99.7% |
| 14 | 45 | 114.03 / 120 | 167.53 / 151 | 65.89 / 57 | 99.9% |

### Resources and access by own turn, goldfish (mean / median)

| Turn | Mana produced | Mana spent on spells | Mana produced (cum.) | Mana spent (cum.) | Cards drawn (cum.) | Lands on battlefield | Land drop made |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.54 / 0 | 0.53 / 0 | 0.54 / 0 | 0.53 / 0 | 8.00 / 8 | 1.05 / 1 | 100.0% |
| 2 | 2.08 / 2 | 1.98 / 2 | 2.63 / 2 | 2.51 / 2 | 9.00 / 9 | 2.29 / 2 | 98.3% |
| 3 | 3.57 / 3 | 3.35 / 3 | 6.19 / 6 | 5.86 / 5 | 10.18 / 10 | 3.19 / 3 | 88.8% |
| 4 | 4.77 / 5 | 4.54 / 5 | 10.97 / 10 | 10.40 / 10 | 12.13 / 12 | 4.14 / 4 | 82.5% |
| 5 | 6.57 / 6 | 6.17 / 6 | 17.53 / 17 | 16.58 / 16 | 15.15 / 15 | 5.14 / 5 | 83.3% |
| 6 | 8.67 / 8 | 7.95 / 8 | 26.20 / 26 | 24.53 / 24 | 19.60 / 19 | 6.30 / 6 | 89.0% |
| 7 | 10.51 / 10 | 9.66 / 9 | 36.56 / 36 | 34.04 / 33 | 24.98 / 24 | 7.54 / 8 | 92.6% |
| 8 | 10.97 / 11 | 10.60 / 10 | 45.38 / 45 | 42.58 / 42 | 28.97 / 28 | 8.66 / 9 | 93.5% |
| 9 | 10.65 / 11 | 10.73 / 10 | 49.54 / 49 | 46.77 / 46 | 30.64 / 30 | 9.35 / 9 | 92.1% |
| 10 | 10.17 / 10 | 9.97 / 10 | 50.67 / 50 | 47.88 / 47 | 31.10 / 30 | 9.14 / 9 | 88.2% |
| 11 | 9.94 / 10 | 9.41 / 9 | 51.06 / 50 | 48.24 / 48 | 31.25 / 30 | 8.63 / 9 | 86.0% |
| 12 | 9.96 / 10 | 9.64 / 10 | 51.23 / 50 | 48.41 / 48 | 31.32 / 30 | 8.48 / 8 | 84.6% |
| 13 | 10.96 / 11 | 10.07 / 10 | 51.31 / 50 | 48.49 / 48 | 31.35 / 30 | 8.20 / 8 | 79.3% |
| 14 | 10.13 / 10 | 9.51 / 9 | 51.36 / 50 | 48.53 / 48 | 31.37 / 30 | 8.47 / 8 | 83.0% |

### Resources and access by own turn, versus (mean / median)

| Turn | Mana produced | Mana spent on spells | Mana produced (cum.) | Mana spent (cum.) | Cards drawn (cum.) | Lands on battlefield | Land drop made |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.57 / 0 | 0.56 / 0 | 0.57 / 0 | 0.56 / 0 | 8.00 / 8 | 1.05 / 1 | 100.0% |
| 2 | 2.12 / 2 | 2.02 / 2 | 2.69 / 2 | 2.57 / 2 | 9.00 / 9 | 2.31 / 2 | 97.2% |
| 3 | 3.60 / 3 | 3.38 / 3 | 6.29 / 6 | 5.95 / 6 | 10.18 / 10 | 3.21 / 3 | 87.6% |
| 4 | 4.81 / 5 | 4.58 / 5 | 11.09 / 11 | 10.52 / 10 | 12.11 / 12 | 4.16 / 4 | 81.3% |
| 5 | 6.60 / 6 | 6.20 / 6 | 17.69 / 17 | 16.72 / 16 | 15.12 / 15 | 5.17 / 5 | 82.6% |
| 6 | 8.70 / 8 | 7.99 / 8 | 26.40 / 26 | 24.71 / 24 | 19.56 / 19 | 6.34 / 6 | 88.5% |
| 7 | 10.57 / 10 | 9.70 / 9 | 36.81 / 37 | 34.27 / 34 | 24.93 / 24 | 7.59 / 8 | 92.0% |
| 8 | 11.02 / 11 | 10.68 / 10 | 45.66 / 46 | 42.85 / 42 | 28.95 / 28 | 8.72 / 9 | 93.0% |
| 9 | 10.82 / 11 | 10.88 / 11 | 49.87 / 49 | 47.08 / 47 | 30.67 / 30 | 9.41 / 10 | 91.9% |
| 10 | 10.37 / 11 | 10.26 / 10 | 51.05 / 50 | 48.24 / 48 | 31.15 / 30 | 9.18 / 9 | 87.5% |
| 11 | 9.69 / 10 | 9.25 / 9 | 51.42 / 51 | 48.60 / 48 | 31.31 / 30 | 8.71 / 9 | 87.5% |
| 12 | 9.89 / 10 | 9.44 / 9 | 51.60 / 51 | 48.76 / 48 | 31.38 / 30 | 8.49 / 9 | 83.8% |
| 13 | 11.10 / 11 | 10.43 / 11 | 51.69 / 51 | 48.86 / 48 | 31.41 / 30 | 8.46 / 8 | 80.9% |
| 14 | 10.27 / 11 | 9.89 / 10 | 51.74 / 51 | 48.90 / 48 | 31.44 / 30 | 8.56 / 9 | 84.4% |

### Commander, mulligans, resilience

| Metric | Goldfish | Versus |
|---|---:|---:|
| Commander first cast, mean turn | 2.8687 | 2.8575 |
| Commander first cast, median turn | 3 | 3 |
| Commander cast by turn 2 | 36.8% | 38.1% |
| Commander cast by turn 3 | 87.5% | 87.5% |
| Commander cast by turn 4 | 94.7% | 94.7% |
| Games commander never cast | 1 | 1 |
| Commander casts per game | 0.9999 | 1.0007 |
| Commander recasts per game | 0.0000 | 0.0008 |
| Commander left the battlefield per game (removals suffered) | 0.0000 | 0.0008 |
| Games where the commander left the battlefield | 0.0% | 0.1% |
| Kept seven (no mulligan) | 30.9% | 30.9% |
| Mulligans per game | 1.1260 | 1.1260 |
| Mulligan steps (steps: games) | 0: 3093, 1: 3701, 2: 2304, 3: 703, 4: 157, 5: 33, 6: 8 | 0: 3093, 1: 3701, 2: 2304, 3: 703, 4: 157, 5: 33, 6: 8 |
| Deck-out rate | 0.0% | 0.0% |
| Win rate | 100.0% | 100.0% |
| Losses (deck player defeated) | 0 | 0 |

### Interaction (versus only)

| Metric | Value |
|---|---:|
| Bello-deck interaction spells cast | 191 (0.0191 per game) |
| &nbsp;&nbsp;abrade | 50 |
| &nbsp;&nbsp;subterranean tremors | 41 |
| &nbsp;&nbsp;untimely malfunction | 35 |
| &nbsp;&nbsp;chaos warp | 26 |
| &nbsp;&nbsp;vandalblast | 22 |
| &nbsp;&nbsp;force of vigor | 9 |
| &nbsp;&nbsp;krosan grip | 6 |
| &nbsp;&nbsp;beast within | 2 |
| &nbsp;&nbsp;of which precombat | 183 |
| Opponent permanents destroyed or removed by Bello-deck interaction | 159 (0.0159 per game) |
| Bello-deck permanents destroyed by its own interaction (symmetric effects) | 64 (0.0064 per game) |
| Burgeoning cast (ramp; cast by the same chooser, not counted above) | 1942 (0.1942 per game) |
| Opponent interaction spells cast | 0 (approximation V3: held, never cast) |
| Damage dealt to the Bello player | 12451 (1.2452 per game) |
| Bello-deck creatures died in combat | 7 (0.0007 per game) |
| Opponent creatures died in combat | 2863 (0.2863 per game) |
| Opponent blocks | 2872 (0.2872 per game) |
| Opponent interaction cards drawn (held) | 6023 (0.6024 per game) |
| Opponent spells cast | 29950 (2.9953 per game) |
| Opponent attacks | 11547 (1.1548 per game) |

### Versus minus goldfish (same seeds)

| Metric | Delta |
|---|---:|
| Win rate | -0.01 pp |
| Mean win turn | +0.0005 |
| Mean first-knockout turn | -0.0498 |
| Mean second-knockout turn | -0.0208 |
| Commander left the battlefield per game | +0.0008 |

