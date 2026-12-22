# Opponent turns and blocks, stage 1 (Dec 22, 2026)

Goal (Matthew, Dec 22, 2026): remove shortcut #1 (passive opponents) in stages. Stage 1:
the three pinned opponent profiles (The Ur-Dragon, Yuriko, Atraxa; `opponents/`) take real
turns, cast their supported cards, attack the Bello player when it pays, and block Bello's
attackers when it pays, with the opponent predictor choosing. Unsupported cards are named
and counted. The passive goldfish stays as its own benchmark.

Status: **stage 1a landed** (opponent turns, casting, attacks, blocks, Coveted Jewel in both
directions). **Stage 1b (Bello's interaction cards castable with predictor targeting) is
not in this commit**; see section 6.

## 1. How to run

```bash
cargo run --release --manifest-path simulation/Cargo.toml -- \
  benchmark-versus simulation/reports/dumpster-dig.compile.json --games 2000
```

`benchmark-versus` uses the same seeds as `benchmark-goldfish` (game `n` = seed `n`), so the
two are paired. It reports wins, win rate, losses (to damage), deck-outs, turn-limit games,
the win-turn histogram (own turns of the win) with mean / median / p95, a loss-turn
histogram, a result hash, and the agents' event counts (`mana_utilization.versus_counts`).
`benchmark-goldfish` is unchanged: its result hash is identical before and after this
change (2k `e1ebcce3`, 9,999 `11e127f1`, `--max-turns 40`).

## 2. What the opponents do (`src/goldfish/versus.rs`)

Each opponent has 40 life, its profile's library shuffled from its own seeded stream (the
same stream Etali already used, so Etali exiles the same top cards), and a 7-card opening
hand. On its turn: untap, draw (an empty library loses), the goldfish's "each player's first
main phase" triggers and instant-speed window (The One Ring, Mystic Forge) as before, then:

1. **Land drop:** the supported land adding the most colors its castable hand needs that it
   does not already make, then untapped, then most colors. Shocklands pay 2 life only above
   10 life and only if the untapped land lets it cast a card it otherwise could not this
   turn. Fetchlands are cracked at once for the best supported land.
2. **Casts:** repeatedly, the first payable card in the generic cast priority (ramp first,
   then highest mana value, hand order on ties): mana rocks, Birds of Paradise, the small
   Yuriko creatures, Rings of Brighthearth, land-search sorceries, Demonic Tutor (finds the
   highest-mana-value castable card, or a land if the hand has none). Mana is paid by a
   legal assignment of its untapped sources (no sacrifice or life payment unless needed).
3. **Attacks:** creatures are added one at a time while each addition improves the
   attacker's predicted position, with the Bello player's blocks predicted by the same
   block policy and the combat resolved on a clone by the real combat code.
4. **Cleanup:** discard to 7, dead (unsupported) cards first.

On Bello's turn, each defending opponent picks, per attacker aimed at it (largest first), no
block or one of its legal blockers, whichever gives it the best predicted outcome. Blocked
pairs exchange damage (first strike, trample, protection, indestructible); lethal damage
destroys. Coveted Jewel's "attack you and aren't blocked" trigger works both ways: an
opponent's unblocked attacker steals it (and draws three), Bello's takes it back. When an
opponent leaves the game, a Jewel it controls returns to Bello.

### Predictor changes (versus mode only)

The predictor's value (`opponent::player_value`) gains, in versus mode only:

- **Life:** each life point above 20 is worth half a point of the damage-equivalent value,
  each point at or below 20 a full point. Losing the game is worse than any position.
- **Creatures:** a creature is worth at least its mana value (otherwise Birds of Paradise,
  0 power, is a free chump blocker).
- **Opponent hands:** opponents' hand sizes count (`CARD_WEIGHT` each), as for the goldfish.

Passive mode keeps the old value exactly (Coercive Portal votes and planeswalker choices are
unchanged; the passive hash proves it).

## 3. Named approximations (V1 to V9)

| # | Approximation | Direction |
|---|---------------|-----------|
| V1 | Opponent cards without a verified definition are dead in hand: never played or cast, discarded first. **76.9% of opponent draws** (9,999 games: 161,244 / 209,592). | **faster** (dominant) |
| V2 | Verified cards outside the agent's shapes (Sarkhan Unbroken, Garruk's Uprising) are held, never cast. 0.6% of draws. | faster |
| V3 | Opponent instants (Counterspell, Negate, Swords to Plowshares, Path to Exile, Heroic Intervention) are held, never cast: there is no stack or priority yet (shortcut #19). 3.0% of draws. | **faster** |
| V4 | Fetches, land searches, and Demonic Tutor only find supported cards. An unsupported land is invisible to them. A search that found nothing, though an unsupported match existed: 10 in 9,999 games. | faster |
| V5 | Opponents never mulligan, have no commanders (all three are unsupported), and act only in their first main phase. | faster |
| V6 | Single blocks only (no double blocks), chosen greedily per attacker. A menace attacker is therefore never blocked. | faster |
| V7 | Opponents attack only the Bello player, never each other, and do not value keeping a creature back to block. | ± |
| V8 | The versus value function (life half-points above 20; creatures worth at least their mana value) is a heuristic. | ± |
| V9 | Bello's attack planning (`assign_attack_targets`) assumes each untapped potential blocker stops one of its largest unassigned attackers. Lethal checks used by other policies (`attack_would_be_lethal`, `attack_kills`) still ignore blockers. | ± |

Unsupported opponent cards also leave the land drops thin: with only supported lands
playable, Ur-Dragon makes a land drop on 42% of its turns, Atraxa on 30%, and Yuriko on 1.9%
(its only supported land is Command Tower: Island, Swamp, and Watery Grave have no
verification bundle yet). Measured from the 2k run:

| Opponent | Turns | Land drops | Spells cast |
|----------|-------|------------|-------------|
| The Ur-Dragon | 12,417 | 5,197 (42%) | 1,640 |
| Yuriko | 14,837 | 281 (1.9%) | 870 |
| Atraxa | 14,447 | 4,359 (30%) | 1,734 |

## 4. Results (same seeds, `--max-turns 40`)

| Run | Passive mean | Versus mean win turn | Versus wins | Losses | Deck-outs | Versus hash |
|-----|--------------|----------------------|-------------|--------|-----------|-------------|
| 2k | 8.7885 | 8.7925 (median 9, p95 11) | 2,000 (100%) | 0 | 0 | `f72abc21` |
| 9,999 | 8.8031 | 8.8105 (median 9, p95 11) | 9,997 (99.98%) | 0 | 2 | `7adfa0e9` |

Wall time (both modes re-run Dec 22 with the debug test suite running alongside, so slow and
noisy): 2k versus 49.4 s, 9,999 versus 275.0 s; passive 2k 86.0 s, 9,999 278.7 s. An earlier
quieter run measured 2k versus 20.0 s, 9,999 versus 93.5 s. Hashes were identical in both runs.

Event counts, 9,999 versus games:

| Event | Count |
|-------|-------|
| Opponent spells cast | 20,972 (4,808 creatures, 8,086 other permanents, 6,351 land searches, 1,727 tutors) |
| Opponent lands played / fetched / searched | 49,030 / 13,588 / 19,929 |
| Opponent blocks (all chump blocks in practice) | 2,844; opponent creatures died 2,835 |
| Opponent attacks / attackers | 3,212 / 3,384; damage to Bello 3,359 |
| Bello blocks | 0 (its creatures attacked and are tapped on the opponents' turns; its animated artifacts are creatures only on its own turn) |
| Bello creatures died in combat | 2 |
| Coveted Jewel stolen / taken back | 257 / 257 |

Reading: stage-1 opponents barely slow Bello down (+0.004 to +0.007 mean win turn). Their
supported creatures are 0/1 and 0/2 fliers and 1-power unblockable Yuriko creatures, so
their blocks are chump blocks that deny an animated artifact's card draw, and their attacks
deal about 0.3 damage per game. The fetch, shock, Mana Confluence, and Talisman life
payments partly offset the chump blocks. The gap to a real game is now dominated by V1 and
V3 (unsupported and held opponent cards), not by the opponents' turn structure.

## 5. Shortcut audit

`reports/shortcut-audit.md` item 1 now distinguishes the passive benchmark (unchanged) from
versus mode, item 2 (no blockers) is resolved in versus mode except V6/V9, and the
approximations V1 to V9 are listed there.

## 6. Not done in this stage (next)

- **Stage 1b: Bello's interaction cards** (Abrade, Beast Within, Chaos Warp, Krosan Grip,
  Deflecting Swat, Force of Vigor, Heroic Intervention, Vandalblast, Untimely Malfunction,
  Subterranean Tremors, Burgeoning, Tibalt's Trickery as a counterspell) are still held in
  both modes. The goldfish runtime resolves effects itself (the rules engine in
  `engine.rs` is the verification model, not the goldfish runtime), so each needs a
  goldfish-side resolution plus predictor targeting. Burgeoning matters most in versus mode:
  opponents now play lands, so it would put Bello's extra lands onto the battlefield.
  Deflecting Swat, Heroic Intervention, and Trickery-as-counterspell only have targets once
  opponents cast interaction (V3).
- **Opponent land bundles:** Island, Swamp, and Watery Grave extract already but lack
  verification bundles (live XMage suites). Adding them would let Yuriko play lands.
