# Opponent turns and blocks, stage 1 (Dec 22, 2026)

Goal (Matthew, Dec 22, 2026): remove shortcut #1 (passive opponents) in stages. Stage 1:
the three pinned opponent profiles (The Ur-Dragon, Yuriko, Atraxa; `opponents/`) take real
turns, cast their supported cards, attack the Bello player when it pays, and block Bello's
attackers when it pays, with the opponent predictor choosing. Unsupported cards are named
and counted. The passive goldfish stays as its own benchmark.

Status: **stage 1a landed** (opponent turns, casting, attacks, blocks, Coveted Jewel in both
directions). **Stage 1b landed Dec 22, 2026** (Bello's interaction cards castable in versus
mode with predictor targeting, Burgeoning on opponent land plays, Island / Swamp / Watery
Grave verified so Yuriko plays lands); see section 6.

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
| V1 | Opponent cards without a verified definition are dead in hand: never played or cast, discarded first. **67.3% of opponent draws** since stage 1b (9,999 games: 142,421 / 211,774; stage 1a 76.9%). | **faster** (dominant) |
| V2 | Verified cards outside the agent's shapes (Sarkhan Unbroken, Garruk's Uprising) are held, never cast. 0.6% of draws. | faster |
| V3 | Opponent instants (Counterspell, Negate, Swords to Plowshares, Path to Exile, Heroic Intervention) are held, never cast: there is no stack or priority yet (shortcut #19). 3.0% of draws. | **faster** |
| V4 | Fetches, land searches, and Demonic Tutor only find supported cards. An unsupported land is invisible to them. A search that found nothing, though an unsupported match existed: 10 in 9,999 games. | faster |
| V5 | Opponents never mulligan, have no commanders (all three are unsupported), and act only in their first main phase. | faster |
| V6 | Single blocks only (no double blocks), chosen greedily per attacker. A menace attacker is therefore never blocked. | faster |
| V7 | Opponents attack only the Bello player, never each other, and do not value keeping a creature back to block. | ± |
| V8 | The versus value function (life half-points above 20; creatures worth at least their mana value) is a heuristic. | ± |
| V9 | Bello's attack planning (`assign_attack_targets`) assumes each untapped potential blocker stops one of its largest unassigned attackers. Lethal checks used by other policies (`attack_would_be_lethal`, `attack_kills`) still ignore blockers. | ± |

Unsupported opponent cards also left the land drops thin. In stage 1a Yuriko's only
supported land was Command Tower (a land drop on 1.9% of its turns). Stage 1b verifies
Island, Swamp, and Watery Grave (live XMage 6/6, 6/6, 26/26), which every profile runs.
Measured from the 2k runs:

| Opponent | Land drops 1a | Spells cast 1a | Turns 1b | Land drops 1b | Spells cast 1b |
|----------|---------------|----------------|----------|---------------|----------------|
| The Ur-Dragon | 5,197 / 12,417 (42%) | 1,640 | 12,459 | 6,439 (51.7%) | 1,792 |
| Yuriko | 281 / 14,837 (1.9%) | 870 | 14,757 | 5,236 (35.5%) | 2,419 |
| Atraxa | 4,359 / 14,447 (30%) | 1,734 | 14,432 | 6,090 (42.2%) | 2,040 |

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

## 6. Stage 1b: Bello's interaction cards (Dec 22, 2026)

`src/goldfish/versus/interaction.rs` (`cast_interaction`) runs only when
`Simulation::versus` is set, so the passive benchmark never calls it. The passive hashes are
unchanged: 2k `e1ebcce3`, 9,999 `11e127f1`. The passive policies that hold these cards
(`is_held_removal_instant`, `is_held_alt_cost_modal_card`,
`is_held_land_trigger_overload_card`, `is_held_x_sorcery`) are also unchanged.

**When:** at the end of each main phase of Bello's own turn, once nothing else can be cast
or activated, and before Tibalt's Trickery's self-flip. Instants are cast at sorcery speed.
That is legal, but there is no stack or priority model yet (#19), so Force of Vigor is hard
cast for {2}{G}{G}.

**Predictor targeting:** each option (card, mode, targets, X) is applied to a clone through
the same resolution code the real cast uses. Each outcome is scored as three times Bello's
`player_value` minus the opponents' values; a won game scores best and a lost game worst. In
the precombat main phase, each outcome and the status quo first run through Bello's real
combat on the clone. That way, removing a blocker or stopping a creature from blocking is
valued by the damage it lets through. The best option is cast only if it beats not casting,
which keeps the card in hand (`CARD_WEIGHT`). Payments never tap a creature that could still
attack.

| Card | Options |
|------|---------|
| Abrade | 3 damage to a creature, or destroy an artifact |
| Beast Within | destroy a permanent; its controller gets a 3/3 Beast |
| Chaos Warp | an opponent-owned permanent is shuffled into its virtual library; the top card is revealed and a playable permanent card enters |
| Krosan Grip | destroy an artifact or enchantment |
| Force of Vigor | one or two artifacts/enchantments (best single, then best pair) |
| Vandalblast | one artifact, or overloaded: each artifact the opponents control |
| Untimely Malfunction | destroy an artifact, or (precombat) one or two creatures can't block |
| Subterranean Tremors | each payable X: X damage to each non-flier (both sides), all artifacts at X>=4, an 8/8 Lizard at X>=8 |
| Burgeoning | cast whenever payable; each opponent land play puts Bello's best land from hand onto the battlefield (shocklands decline the life payment) |

Approximations (also listed in `shortcut-audit.md` item 6):

- **I1 Timing:** instants are cast only at sorcery speed in Bello's main phase. Force of
  Vigor's alternative cost (usable only on another player's turn) is never used. **slower**
- **I2 Own permanents:** Bello never targets its own permanents (for example, Beast Within
  on its own permanent to get a Beast). **slower**
- **I3 Chaos Warp reveal:** a revealed permanent card without an agent definition (V1/V2)
  stays on top instead of entering. **faster**
- **I4 Chaos Warp choice:** the target is chosen on a clone that reveals nothing, because
  the library is hidden; the real cast reveals the real top card. ±

**Deflecting Swat, Heroic Intervention, and Tibalt's Trickery as a counterspell stay held.**
They need an opposing spell or ability on the stack. Opponents cast only permanents, land
searches, and Demonic Tutor, all at sorcery speed (V3: their instants are held). Nothing
they cast targets Bello's permanents. A minimal stack response window would therefore have
nothing to redirect, protect against, or profitably counter. It is deferred until opponents
cast interaction (V3). Trickery keeps its self-flip policy.

**Opponent lands:** Island, Swamp, and Watery Grave now have live-verified bundles and
generated definitions, so all three profiles play them (table in section 3). The basic lands
come from `generate_basic_land_bundles.py` (template: Plains). Watery Grave comes from
`generate_dual_land_bundles.py` as the ninth shockland.

**Fix found while finishing:** Chaos Warp failed on a land an opponent had searched for. A
searched card leaves the library order entirely rather than moving into the drawn prefix, so
the returned index was not found. It is now returned either way (test
`chaos_warp_returns_a_searched_land_to_the_virtual_library`). Game seed 8 hit this before
the fix.

### Stage 1b results

Same seeds, `--max-turns 40`. Passive hashes are unchanged (2k `e1ebcce3` 8.7885, 9,999
`11e127f1` 8.8031).

| Run | Versus mean 1a | Versus mean 1b | Wins 1b | Losses | Deck-outs 1b | Hash 1b |
|-----|----------------|----------------|---------|--------|--------------|---------|
| 2k | 8.7925 | 8.7875 (median 9, p95 11) | 2,000 (100%) | 0 | 0 | `8a344a24` |
| 9,999 | 8.8105 | 8.8031 (median 9, p95 11) | 9,995 (99.96%) | 0 | 4 (1a: 2) | `7ecf4652` |

Event counts, 9,999 versus games:

| Event | Count |
|-------|-------|
| Interaction spells cast (excluding Burgeoning) | 160 (155 precombat): Abrade 27, Beast Within 3, Chaos Warp 29, Krosan Grip 7, Force of Vigor 6, Vandalblast 12, Untimely Malfunction 32, Subterranean Tremors 44 |
| Permanents destroyed by them | opponents' 142, Bello's own 101 (Tremors' "each creature" / "all artifacts", accepted by the predictor) |
| Chaos Warp reveals | 7 permanents entered, 9 nonpermanents, 13 unsupported permanents left on top (I3) |
| Burgeoning cast / lands put | 1,862 / 2,006 (3,292 triggers with no land in hand) |
| Opponent lands played | 89,086 (1a: 49,030) |
| Opponent draws unsupported (V1) | 142,421 / 211,774 = 67.3% (1a: 76.9%) |

Reading: with the interaction cards and more opponent lands, Bello is slightly faster
(-0.005 mean win turn at 2k, -0.007 at 9,999), back to the passive mean. Burgeoning's extra
lands and removal of chump blockers outweigh the opponents' extra land drops and casts. The
interaction cards are rarely worth casting (160 casts in 9,999 games): stage-1 opponents
still have few relevant permanents (V1). Deck-outs rose from 2 to 4 games out of 9,999. This
is not separately attributed; Burgeoning's extra lands may thin the library faster in long
games.

## 7. Not done (next)

- A stack and priority model (#19), so that opponents cast their instants (V3) and Bello's
  Deflecting Swat, Heroic Intervention, and Trickery have something to answer.
- V1 still dominates: most opponent cards are unsupported.
