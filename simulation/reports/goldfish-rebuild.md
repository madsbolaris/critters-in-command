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

## 3. Coverage slice 3: fetch lands, audited holds, untargeted spells

Three coverage widenings. Each one is driven by engine calls; none is a stub.

- **Fetch lands (P9 removed).** `coverage::is_land_search` also accepts a search filter made
  only of land subtypes ("Mountain or Plains card"). Land types appear only on lands
  (CR 205.3i). This adds Arid Mesa, Bloodstained Mire, Misty Rainforest, Scalding Tarn,
  Verdant Catacombs, Windswept Heath, Wooded Foothills (Bello). For Baylen it adds Arid Mesa, Flooded Strand, Misty Rainforest, Windswept Heath and Wooded Foothills.
- **Holds by policy (P10, P11).** These are the same cards the old runtime held (its audit
  items #6 and #10), so this adds no new skew relative to the before baseline:
  - interaction with no legal useful target against passive opponents;
  - Burgeoning's trigger, which cannot fire because opponents play no lands;
  - the unused optional activations.

  The Forge and the Ring are *not* held, because the old runtime used them. They stay
  unsupported until the planner drives them.
- **Untargeted instants and sorceries (P2 narrowed).** A spell is cast with
  `cast_spell_paying_mana` (mode 0, no targets) if it meets all of these:
  - exactly one spell ability, with no cost of its own and no targets;
  - no X, Phyrexian or alternative cost;
  - every effect is in the answered resolution list.

  Land-search spells count as mana producers in the P3 cast order (ramp first). Unit test:
  `untargeted_ramp_sorcery_is_cast_and_resolved_on_the_verified_engine`.

| Deck | Slice 2 supported | Slice 3 supported | Held by policy | Unsupported |
|---|---:|---:|---:|---:|
| Bello (92 distinct) | 25 | 36 | 17 | 39 |
| Baylen (86 distinct) | 29 | 39 | 3 | 44 |

Both decks are still refused by `benchmark-planner` (fail closed). The full per-card list is
in `reports/planner-coverage.md`.

## 4. Coverage slice 4: engine-raised trigger families

`coverage::trigger_driven` now accepts these trigger events. The engine raises each one inside
an action the planner already takes, so none of them can be silently missed:

- **Creature-entry families:** `ControlledCreatureEnters`, `ThisOrAnotherControlledCreatureEnters`,
  `CreatureEntersUnderYourControl`, `NontokenCreatureEntersUnderYourControl`,
  `OneOrMoreControlledTokensEnterOncePerTurn` and the two Rabbit families. All are raised in
  `engine::queue_entry_triggers`, the same pass as `EntersBattlefield`.
- **`YouAttack`:** raised in `attackers_declared`.
- **`PermanentTapped`:** raised in `activate` for a {T} cost.
- **`YouTapPermanentForColorlessMana` and `YouCastColorlessSpell`:** raised in the engine's
  mana and cast paths.

Two new no-choice effects: `DealDamage` to a fixed player and
`PutPlusOneCounterOnEnteredPermanent`. Triggers whose event cannot occur against passive
opponents are held (P10). The trigger order while paying is recorded as P12.

Unit test: `engine_raised_tap_and_enter_triggers_resolve_in_planner_games`.

| Deck | Slice 3 supported + held | Slice 4 supported + held | Unsupported |
|---|---:|---:|---:|
| Bello (92) | 36 + 17 | 39 + 19 | 34 |
| Baylen (86) | 39 + 3 | 42 + 3 | 41 |

## 5. Coverage slice 5: idle-mana tutors

`activations.rs` drives the three tutor activations on the engine (shortcut audit P13). The
policy is the same as the old runtime's, so the before/after comparison keeps the same choices:

- **Ring of Three Wishes** (`{5}, {T}, remove a wish counter`): the castable matching card with
  the highest mana value.
- **Inventors' Fair** (`{4}, {T}, sacrifice`, needs three artifacts): a castable artifact with
  mana value at most the plain `{T}` mana of the player's other permanents.
- **Moonsilver Key** (`{1}, {T}, sacrifice`): a basic land, or a mana artifact.

The planner picks the card and pays with the mana solver, using sources other than the
activating permanent. The engine then activates the ability, pays every cost, checks
metalcraft and resolves the search with the chosen card (`forced_search`). Tutors run only
once the main phase can cast nothing more, so the mana would otherwise go unused.
`cast_with_plan`'s mana loop is now `pay_plan`, shared by the casts and the tutors.
Hanweir Battlements' meld ability is held. It is one of the old runtime's unused activations
(#10), and its haste ability is still unsupported.

Unit test: `idle_mana_tutor_activation_is_paid_and_resolved_on_the_verified_engine`.

| Deck | Slice 4 supported + held | Slice 5 supported + held | Unsupported |
|---|---:|---:|---:|
| Bello (92) | 39 + 19 | 42 + 19 | 31 |
| Baylen (86) | 42 + 3 | 42 + 3 | 41 |

## 6. Coverage slice 6: modal faces, Aura ramp, modal entry triggers, Commune

The policies are ported from the old runtime, so the choices stay comparable:

- **Modal double-faced lands** (Cragcrown, Branchloft Pathway): `play_land` scores each land
  face against the colour demand and plays the better one with `play_land_face` (P7).
  Coverage checks the back face like any land. A nonland back still fails closed.
- **Wild Growth, Utopia Sprawl**: cast on one of the player's lands (a Forest by current
  characteristics for Sprawl, so Yavimaya counts). The planner prefers an untapped land with
  plain {T} mana, then the most plain {T} mana. Sprawl's colour is the colour with the most
  coloured symbols in the hand and the commander (ties go green, red, white, blue, black). The
  engine adds the Aura mana when the land is tapped, so the mana solver already sees it (P16).
- **Modal self-entry triggers** (The Mightstone and Weakstone): the first untargeted mode whose
  effects resolve without an answer (draw two), queued before the cast (P14). Modal triggers
  on other events still fail closed (Warren Warleader's attack trigger).
- **Commune with Dinosaurs**: cast only as a last resort, as in the old runtime, and never
  counted as castable by the tutors. The planner takes a land if the hand has none, else the
  castable Dinosaur with the highest mana value. The rest go to the bottom in the order looked
  at (P15).
- **Nevinyrral's Disk**: held. The old runtime (#16) activated it only when it destroyed more
  opposing permanents than own ones, and passive opponents have none (P1).

Unit tests: `modal_faces_modal_entry_and_look_pick_resolve_on_the_verified_engine`,
`aura_ramp_is_cast_on_a_land_and_its_mana_is_used`.

| Deck | Slice 5 supported + held | Slice 6 supported + held | Unsupported |
|---|---:|---:|---:|
| Bello (92) | 42 + 19 | 47 + 20 | 25 |
| Baylen (86) | 42 + 3 | 44 + 3 | 39 |

## 7. Coverage slice 7: policy activations

The tutor pass (P13) is now `activate_policy_ability`. It tries each policy activation of
the player's permanents, in battlefield and ability order, once nothing more can be cast. The
choices are the old runtime's (shortcut audit P18):

- **Voltaic Key**: untaps the best own mana permanent, only while a castable card is waiting
  for mana.
- **Quicksilver Amulet**: puts the most expensive creature card that can't be paid for now.
  The engine resolves the put-from-hand with the planner's pick (`forced_search`).
- **Trading Post, Hammer of Purphoros**: costed modes with the old guards (life floor 10, at
  least six lands kept, only expendable tokens sacrificed, a castable artifact returned).
  The discard and sacrifice choices are made before paying and kept out of the mana plan.

The planner also counts policy activations per card (`Planner::policy_activations`).

Unit test: `policy_activations_are_paid_and_resolved_on_the_verified_engine`.

| Deck | Slice 6 supported + held | Slice 7 supported + held | Unsupported |
|---|---:|---:|---:|
| Bello (92) | 47 + 20 | 51 + 20 | 21 |
| Baylen (86) | 44 + 3 | 44 + 3 | 39 |


## 8. Coverage slices 8-13: random tutors, Finale, Discover, X token makers, Chord, tap-tokens

One gate run covers these six policy families, which were drafted as patch scripts while
slice 7 was gated. Each family has its own planner module and shortcut-audit row:

| Slice | Family | Module | Audit | Old runtime |
|---|---|---|---|---|
| 8 | Gamble, Reckless Handling (tutor then a keyed random discard) | `random.rs` | P19 | ported (`random_spells::cast_random_tutor`) |
| 9 | Finale of Devastation (pump before casting, tutor after) | `finale.rs` | P20 | ported (`cast_finale`) |
| 10 | Discover (Trumpeting Carnosaur) | `discover.rs` | P21 | ported (`resolve_discover`) |
| 11 | `{X}` token makers + convoke (Baylen) | `xtokens.rs` | P22 | new policy |
| 12 | Chord of Calling (X tutor + convoke) | `finale.rs` | P23 | new policy |
| 13 | Tap-N-tokens abilities (Baylen: mana, draw, pump) | `tokens.rs` | P24 | new policy |

The engine resolves every one of these. Each family uses an existing verified-engine choice API
(`resolve_top_with_random_discard`, `resolve_top_with_library_or_graveyard_choice`,
`resolve_top_with_discover_choice`, `cast_*_paying_mana(_with_x)` with `ConvokeTap`s, and
`activate` with selected permanents). There are no engine changes.

**Fail-closed fix (slice 11):** the mana probe activated every mana ability with no selected
permanents, so a mana ability that taps other permanents (Baylen's "tap two untapped
tokens: one mana of any colour") was never offered, yet coverage reported it as supported.
No game ever ran with it, because Baylen was already unsupported for its other two abilities.
Coverage now refuses such an ability unless the planner drives it, which slice 13 does
(`tokens::tap_tokens_cost`).

**Known engine limit (P21):** Discover fails closed when it exiles a nonland two-faced card
(Etali, Monster Manual). This only matters once those cards are supported. The fix would be
an engine change verified against XMage (front-face mana value in exile).

Unit tests: `random_discard_tutor_is_cast_and_resolved_on_the_verified_engine`,
`finale_of_devastation_fetches_a_creature_on_the_verified_engine`,
`discover_is_answered_and_resolved_on_the_verified_engine`,
`x_token_makers_are_cast_and_resolved_on_the_verified_engine` . Chord of Calling and Baylen's
tap-tokens abilities have no dedicated unit test yet; they run in the Baylen benchmark.

| Deck | Slice 7 supported + held | Slices 8-13 supported + held | Unsupported |
|---|---:|---:|---:|
| Bello (92) | 51 + 20 | 54 + 21 | 17 |
| Baylen (86) | 44 + 3 | 53 + 3 | 30 |

## 9. Coverage slices 14-27: look choices, no-choice families, exile play, Ring, Forge, extra combats, Saga, equip, Cube, Rings, modal spells

One gate run covers these families, drafted as patch scripts while slices 8-13 were gated.
Each has a planner module (or a few lines in one) and a shortcut-audit row:

| Slice | Family | Module | Audit | Old runtime |
|---|---|---|---|---|
| 14 | Scry 1 (Valley Questcaller), Sylvan Library | `choices.rs` | P25, P26 | new policy |
| 15 | Reviewed no-choice effects (Second Harvest, Craterhoof, Hare Apparent, offspring, Raise the Past, dies triggers, Ring protection/burden) with cast guards; Baylen holds | `effects.rs`, `mod.rs`, `coverage.rs` | P27 | new policy (holds as P10/P11) |
| 16 | Ghalta's put-any-number | `mod.rs` | P28 | new policy |
| 17 | Play from exile (Jeska's Will, Bonehoard Dracosaur) | `mod.rs` | P29 | ported (`playable_cards`, `cast_last_resort_spell`) |
| 18 | The One Ring (opponent-turn draws) | `ring.rs` | P30 | ported (`forge_ring`) |
| 19 | Mystic Forge (top-card casts, dead-card exile) | `forge.rs` | P31 | ported (`forge_ring`) |
| 20 | Aggravated Assault + additional combats | `assault.rs` | P32 | ported (`activate_aggravated_assault`) |
| 21 | Hanweir Battlements haste for lethal | `haste.rs` | P33 | ported |
| 22 | Urza's Saga (chapters, chapter III search, Constructs) | `saga.rs` | P34 | ported in part (no chapter III response) |
| 23 | Equip (Conqueror's Flail) | `equip.rs` | P35 | ported (`activate_equip`) |
| 24 | Cosmic Cube's attack trigger | `cube.rs` | P36 | ported |
| 25 | Rings of Brighthearth (copies searches and Assault) | `rings.rs` | P37 | ported |
| 26 | Modal instants/sorceries (Cabaretti Charm, Pawpatch Formation) | `modal.rs` | P38 | new policy |
| 27 | Adventure halves held (Monster Manual, Pollen-Shield Hare) | `coverage.rs` | P39 | ported (#11) |

**Engine changes (two, both small):** `cast_jeskas_will_paying_mana` pays the cost from the
pool and then calls the verified `cast_jeskas_will` (same pattern as
`cast_spell_paying_mana`). Discover no longer fails closed when it merely exiles a two-faced
card: outside the stack a two-faced card's mana value is its front face's (CR 712.8a, CR 715.4,
XMage `getManaValue`), which is the definition's own; casting a two-faced hit still fails
closed. No card definition changed, so no live XMage run was needed.

**New planner window:** after each passive opponent's upkeep the planner may act at instant
speed (`opponent_window`: Forge exile, Ring draw). P1 is otherwise unchanged.

Unit tests: `scry_and_sylvan_library_are_answered_on_the_verified_engine`,
`no_choice_families_resolve_on_the_verified_engine`,
`ghalta_puts_creatures_from_hand_on_the_verified_engine`,
`exile_ring_forge_assault_haste_on_the_verified_engine` (asserts Ring draws and Assault
activations happen), `urzas_saga_chapters_are_driven_on_the_verified_engine` (asserts
Constructs), `equip_cube_and_rings_on_the_verified_engine` (asserts Flail equips),
`modal_spells_are_cast_with_an_answered_mode_on_the_verified_engine`. Each checks full
coverage of its test deck and seed purity over 10 seeds.

| Deck | Slices 8-13 supported + held | Slices 14-27 supported + held | Unsupported |
|---|---:|---:|---:|
| Bello (92) | 54 + 21 | 64 + 24 | 4 (Coercive Portal, Etali, Mole Module, Tibalt's Trickery) |
| Baylen (86) | 53 + 3 | 62 + 11 | 13 |

Baylen, the Haymaker itself is still unsupported: its pump ability's `GrantKeywordToSource`
(trample) was never classified (the slice 8-13 report already showed it; P24 drives the
activation, coverage refuses it). Fixed in the next slice.

## Slices 28-32: Mole Module, Tibalt's Trickery, Etali, Coercive Portal, Baylen holds (Dec 29, 2026)

| Slice | Family | Where | Audit | Kind |
|---|---|---|---|---|
| 28 | Mole Module mill-then-put (highest mana value permanent); crew held | `mod.rs` `search_choice` | P40 | ported |
| 29 | Tibalt's Trickery flip of held fodder | `trickery.rs` | P41 | ported (#7) |
| 30 | Etali, Primal Conqueror's exile-and-cast; transform held | `mod.rs` `etali_cast` | P42 | ported (#8) |
| 31 | Coercive Portal never cast (vote predictor not ported) | `coverage.rs` `NEVER_CAST` | P43 | held, slower |
| 32 | Baylen: pump trample classified; Aura Shards never cast; costed mana abilities, Crop Rotation held | `coverage.rs`, `effects.rs` | P44 | held |

**Engine change (one, small):** Etali's exile no longer fails closed on a two-faced card it
merely exiles: a two-faced card is a land or not by its front face outside the stack (CR
712.8a, 715.4). Casting a two-faced Etali hit still fails closed. No card definition changed.
The verified scenario `two-faced-card-exiled-fails-closed` is replaced by
`two-faced-card-exiled-not-cast` (exile succeeds, the card stays exiled) and
`two-faced-card-cast-fails-closed` (casting it is still `UnsupportedRandomSpellShape`).

Unit test: `mole_module_and_trickery_flip_on_the_verified_engine` (asserts Trickery flips).

| Deck | Slices 14-27 supported + held | Slices 28-32 supported + held | Unsupported |
|---|---:|---:|---:|
| Bello (92) | 64 + 24 | 65 + 27 | 0 |
| Baylen (86) | 62 + 11 | 63 + 17 | 6 (Caretaker's Talent, For the Common Good, Halo Fountain, Harvestrite Host, Skullclamp, Warren Warleader) |

Bello now passes the planner's coverage preflight. Its first full game (seed 1) then stopped
fail-closed in the engine: an animated artifact's granted "deals combat damage to a player:
draw a card" (Bello) was refused by `deal_unblocked_damage_once`. Fixed in slice 33.

## Slice 33: Bello's granted combat-damage draw, every draw counted, failure diagnostic (Dec 29, 2026)

**Engine change (rules, small):** `deal_unblocked_damage_once` used to fail closed on any
attacker with a granted "whenever this creature deals combat damage to a player, draw a card"
(Bello's animated artifacts and enchantments). The trigger now goes on the stack after the
damage (CR 510.2, 603.2), with the amount from the layered characteristics. If the attacker
*also* has its own combat-damage-to-a-player trigger (Mole Module, a Vehicle Bello animates),
the controller orders the two (CR 603.3b). The new `deal_unblocked_combat_damage_in_step_ordered`
takes that order (`CombatTriggerOrder`), and the old calls still fail closed when both trigger.
The planner resolves the draw first, as the old runtime did (P45). No card definition changed.

**Planner metric fix:** before this slice, `cards_drawn` (the result field and the
per-turn `TurnSnapshot`) counted only draw-step and One Ring draws, via hand-size deltas.
Draws from resolving effects (Bello's trigger, Blinkmoth Urn, Sylvan Library, ...) were
missed. It now sums the engine's own per-turn draw list (`Game::drawn_this_turn`, every
`draw_card`) for the planner's cards at each turn end. Mulligan redraws are excluded, as the
old runtime does. No planner game had been published, so no earlier number changes.

**Diagnostic:** `cic-sim planner-failures <deck> --games N` lists every seed whose game stops
fail-closed, grouped by error. It reports no benchmark numbers; `benchmark-planner` still
refuses on the first failing game.

Unit test: `bello_granted_combat_damage_draw_on_the_verified_engine` (Bello commander,
animated Coveted Jewels; asserts extra draws beyond the draw step and seed purity).

**First 100-game diagnostic (exp build, before the fixes below):** 67 of 100 seeds stopped
fail-closed: Belbe's Portal's creature type (30), Mole Module with the granted draw (24 + 3
first-strike), stale tutor picks (Ring of Three Wishes, Ghalta: 4), The Mightstone and
Weakstone's entry mode from a non-hand entry (2), mandatory searches that found nothing (2),
ten poison from Tyrranax Rex (2).

Fixes in this slice:
- Belbe's Portal: a creature type is always queued (P46).
- Modal entry triggers (P14) for entries other than hand casts (free casts, Mole Module's
  put): the policy mode is queued when the permanent resolves.
- Tutor picks used once and only while legal; a search with nothing to find finds nothing
  (P47).
- **Engine:** toxic poison reaching 10 no longer fails closed. The player loses at the next
  state-based action check (CR 704.5c, `check_player_losses`, which already handled
  poison). The verified scenario `poison-that-would-end-the-game-fails-closed` became
  `ten-poison-is-left-to-the-loss-check` (40/16 life, 0/12 poison, no error).

After these fixes, `planner-failures` on seeds 1-100 reports 0 of 100 games stopped
fail-closed. Gates (slice 33): fmt, clippy -D warnings, cargo test (814 lib + all suites),
adapter and repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical,
Baylen 100/100); old-runtime metrics hashes unchanged (`500161e1` goldfish, `4ad209ed` versus).

## Slice 34: Baylen's last six families (Dec 29, 2026)

New planner module `planner/baylen.rs` (new policies; the old runtime never ran Baylen):
standing trigger-target ranking (P48: Harvestrite Host, Caretaker's Talent level 2), Warren
Warleader's attack mode (P49), Skullclamp kills only (P50), Class level-ups (P51), Halo
Fountain postcombat (P52) and For the Common Good as an X token copy spell (P53).

**Engine changes (rules):**
- `trigger_target_ranking`: a targeted trigger with no queued target takes the first legal
  permanent of the controller's standing ranking (then by object id). With no ranking the old
  behaviour stays: a missing target fails closed. The legality and protection checks are the
  engine's own.
- **Bug fix:** a "tap N untapped creatures you control" cost (Baylen's pump and the other
  tap-tokens costs) tapped only the engine's permanent view, not the game object, so the
  tokens were untapped again at the next sync. Baylen could pump off the same tokens until
  the main phase hit `ACTION_LIMIT`. The game object is now tapped too (CR 701.26a). Bello
  has no such cost; no Bello game changes.
- **Once-each-turn limit with Panharmonicon:** Caretaker's Talent's "whenever one or more
  tokens you control enter, draw a card; triggers only once each turn" used to fail closed
  (`UnsupportedTriggerLimit`) when Panharmonicon would add a trigger. XMage caps the number
  of triggers at the remaining limit (`TriggeredAbilities.checkTrigger`:
  `numTriggers = min(limit, numberOfTriggersEvent.getAmount())`), so the ability triggers
  once. The engine now does the same. This rule is taken from the pinned XMage source, not
  a new live scenario (no card definition changed). First 40-seed Baylen diagnostic, before
  this fix: 2 of 40 seeds (15, 19) stopped there, the other 38 ran clean.
- `Planner::combat`: creatures put onto the battlefield attacking (Warleader's Rabbits,
  CR 508.4) join the damage assignment after the declared attackers; the attacker metric
  counts them.

Coverage: Bello 65 + 27 held / 92 (unchanged), Baylen 69 + 17 held / 86, 0 unsupported.

Unit tests: `baylen_last_families_on_the_verified_engine` (every family resolves at least
once), `baylen_tapped_tokens_stay_tapped_on_the_verified_engine` (its deck now has Mountains:
Baylen costs {R}{G}{W}, and without a red source it was never cast, so the test failed
"Baylen never pumped") and
`panharmonicon_with_caretakers_talent_triggers_once_on_the_verified_engine`.

Gates (slice 34): fmt, clippy -D warnings, cargo test (817 lib + all suites), adapter and
repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100);
old-runtime metrics hashes unchanged (`500161e1` goldfish, `4ad209ed` versus). No card
definition changed, so no live XMage run.

## Slice 35: parallel seeds and the per-seed game log (Dec 29, 2026)

`benchmark-planner` and `planner-failures` now play seeds on worker threads (`CIC_THREADS`,
default the available parallelism) and sort the outcomes back into seed order, so every
result, hash and metric is identical to a serial run (verified: 40 Bello games, 1 vs 4
threads, hash `e5018d85`, identical per-seed log and JSON apart from timings). `CIC_GAME_LOG=path`
writes one `seed<TAB>outcome<TAB>own_turns` line per game, the same format as the old
runtime's, for the paired before/after comparison. Diagnostics only; no game changes.

First paired look (40 seeds, not a published number): Bello on the planner won in 9.3 own
turns on average against 8.36 on the old runtime, +1.18 turns paired (95% CI +0.79 to
+1.56). Traced in slice 36 (policy, not rules): see below.

Gates (slice 35): fmt, clippy -D warnings, cargo test (817 lib + all suites), adapter and
repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100);
old-runtime metrics hashes unchanged (`500161e1` goldfish, `4ad209ed` versus).

## Slice 36: the old runtime's cast, land and attacker-mana policy on the planner (Dec 29, 2026)

The slice-35 paired look (+1.18 turns over 40 seeds) was traced per seed with an action log of
both runtimes (diagnostic `CIC_TURN_LOG=path`: one line per own turn with land drop, lands,
mana made and spent, spells, commander out, attackers, combat damage, board power, cards
drawn, hand size and opponent life lost; no effect on any result or hash). The worst seeds
showed **policy** differences, not rules differences: the planner cast in a different order,
played different lands, and tapped Bello's animated 4/4 mana rocks for mana before combat,
so they could not attack (and did not draw from Bello's granted combat-damage draw). Three
old-runtime policies are now ported, each named in the shortcut audit:

- **Cast order (P3, `planner/cast_order.rs`):** the old `cast_next_permanent` /
  `cast_priority_order` (commander first unless a before-commander mana engine is
  affordable; engine-first cards, then ramp, then highest mana value; Ghalta before Etali;
  Rings of Brighthearth never cast). `CIC_PLANNER_CAST=generic` restores the slice 2-35 order
  for A/B only.
- **Land drop and land searches (P7, P4, `planner/land_policy.rs`):** the old
  `best_land_drop` / `choose_search_card` ranking (untapped now, first Forest for Utopia
  Sprawl, new colour symbols for the castable hand and commander, number of colours).
  `CIC_PLANNER_LAND=generic` restores the slice 2-35 ranking.
- **Attackers last for mana (P7a, `planner/mana.rs`, `Planner::spend_groups`):** before
  combat, a creature that could still attack costs the mana solver more than any plan
  without it (old `plan_mana_sources`), and when the creatures that could attack are lethal
  now, none of them is tapped to pay for a spell (old `attack_would_be_lethal` holdback).
- **Metrics fix:** the winning turn is now recorded at its end like every other turn (old
  `record_turn_end` on a win). Before, the planner's last turn kept only a snapshot, so its
  hand size, lands in hand, opponents alive and commander-on-battlefield were zero. Game
  results and hashes do not change; only the per-turn tables do.

Paired evidence (seeds 1..40, Bello, old runtime per-seed log of the 9,999-game baseline):

| Planner policy | Mean delta vs old runtime | 95% CI | Same / faster / slower |
|---|---:|---|---|
| slice 35 (generic cast + land) | +1.175 | +0.79 to +1.56 | 7 / 2 / 31 |
| ported cast order only | +0.750 | +0.35 to +1.15 | 18 / 2 / 20 |
| ported cast order + land policy | +0.375 | +0.10 to +0.65 | 19 / 5 / 16 |
| + attackers last for mana (this slice) | +0.375 | +0.10 to +0.65 | 22 / 4 / 14 |

Rules deltas left after this slice are the planner's documented policy rows (P1-P7a) and the
rules fixes of slices 33-34 (every draw counted, granted combat-damage draw, ten poison);
the remaining +0.375 is examined in the 2,000/9,999 rebaseline (next slice).

Gates (slice 36): fmt, clippy -D warnings, cargo test (817 lib + all suites, 874 total),
adapter and repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical,
Baylen 100/100), audit-decks (207 supported); old-runtime metrics hashes unchanged
(`500161e1` goldfish, `4ad209ed` versus).

## Slice 37a: resumable planner benchmarks (Dec 30, 2026)

A planner game takes ~16 s of wall clock under this VM's load (median of 20 Bello seeds,
4 worker threads), so a 9,999-game run takes hours, longer than the runtime is guaranteed to
live. New diagnostic plumbing `CIC_CHECKPOINT_DIR=dir` (`planner/checkpoint.rs`) makes
`benchmark-planner` resumable: every finished seed is stored as one JSON file (its hashed
`GoldfishResult`, its `GameMetrics`, its duration; written then renamed, so a killed run
leaves no partial seed), and a rerun loads the stored seeds instead of replaying them.

- **Determinism:** each seed is a pure function of binary, deck, commander, turn limit and the
  A/B policy switches, so a resumed run's result, hash and metrics equal an uninterrupted run's.
  Only timing fields (`elapsed_ms`, `games_per_second`, `median_game_ns`, `p95_game_ns`) differ.
- **Fail closed:** the directory records that identity (sha256 of the running binary and the
  compiled deck, commander, max turns, `CIC_PLANNER_CAST` / `CIC_PLANNER_LAND`) and refuses a
  run made for anything else. Errored seeds are never stored, so they replay and fail again.
- No approximation: nothing a game does changes, so the shortcut audit has no new row.

Gates (slice 37a): fmt, clippy -D warnings, cargo test (875 passed, 0 failed), adapter and repository
Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100), audit-decks
(207 supported); old-runtime metrics hashes unchanged (`500161e1` goldfish, `4ad209ed` versus).

Evidence (Bello, seeds 1..20, release binary of this slice): an uninterrupted 20-game run and a
run checkpointed at 10 then resumed to 20 both give `4decb9fe`, with identical JSON apart
from the four timing fields. The same directory under `CIC_PLANNER_CAST=generic` is refused
(exit 1, "made for another run; refusing to mix results"). Unit test:
`stored_seed_round_trips_result_and_metrics`. Bello `planner-failures` on seeds 1..200
(slice 36 binary): 0 of 200 games stopped.

## Slice 37b: seat-generic planner, commander damage on the engine (Dec 30, 2026)

Preparation for the head-to-head seat (goal 5), plus one rules gap closed.

- **Seat-generic planner.** The planner's fixed seat constant became a `Planner.me` field
  (`Planner::seat(state, deck, commander, me)` registers a deck for any seat of a shared
  `GameState`), opponents are "every other seat", and the London mulligan / keep policy /
  bottom choice take the player (`london_mulligan_for` and friends in `goldfish.rs`; the old
  seat-0 functions are thin wrappers, so the old runtime is unchanged). Identity evidence
  (release binaries, seeds 1..N, same deck/turn limit): Bello 40 seeds `9a003495` before
  and after; Baylen 20 seeds `7f0e45c6` before and after.
- **Commander damage (rules gap, CR 903.10a / 704.5u).** The verified engine had no
  commander-damage loss, but the old runtime has one. `GameState.commander_damage` now
  accumulates combat damage each commander deals to each player, and `check_player_losses`
  eliminates a player dealt 21 or more by one commander. Unit test:
  `twenty_one_commander_damage_loses_the_game`. This is a rules correction, not a policy
  change: it lets the planner knock out a passive opponent with Bello's (or Baylen's) combat
  damage before that opponent reaches 0 life, exactly as the old runtime did. The Bello
  before/after comparison (section "Bello rebaseline") is measured with it.
- No new approximation: the shortcut audit has no new row.

Gates (slice 37b): fmt, clippy -D warnings, cargo test (876 passed, 0 failed), adapter and repository
Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100), audit-decks
(207 supported); old-runtime metrics hashes unchanged (`500161e1` goldfish, `4ad209ed` versus).

## Slice 38: head-to-head seat, lethal-first, Burgeoning held, turn-end metrics (Dec 30, 2026)

- **Head-to-head (goal 5)**, `planner/duel.rs`, `cic-sim head-to-head SEAT0 SEAT1`: two
  compiled decks, each played by its own seat-generic planner (slice 37b), in one two-player
  game on the verified engine. 40 life each, the first player skips its first draw
  (CR 103.8c), commander damage is lethal at 21 (slice 37b), the first seat alternates with
  the seed. The defending seat declares blocks (value blocks, then chump blocks only against
  lethal), the attacking seat holds attackers a single untapped blocker would eat. Every
  limit is a D-row in the shortcut audit (D1-D6); blocks the engine cannot resolve (first
  strike, protection, a granted draw on a trampler) are declined and **counted**, never
  silently skipped. Tests: `head_to_head_vanilla_games_finish_with_blocks_and_are_pure`,
  `head_to_head_blocks_value_first_then_chump_only_when_lethal`.
- **Engine (rules):** `deal_blocked_combat_damage` no longer fails closed for a blocked
  attacker with Bello's granted combat-damage draw unless it has trample: without trample a
  blocked attacker deals no damage to a player, so the draw cannot trigger (CR 510.1c). With
  trample it still fails closed.
- **P54 lethal first (policy fix, A/B evidence):** Bello seeds 452, 755, 1018, 1144 and 1166
  lost to an empty library on the slice-37 planner: lethal was already on board, and the
  planner kept casting draw-trigger creatures precombat (Garruk's Uprising, Vaultborn
  Tyrant) until it decked. The old runtime won all five. With P54 the precombat main phase
  ends once the attack is lethal; all five now win. Goldfish only (head-to-head has blockers).
- **P55 Burgeoning never cast (policy fix):** the old runtime holds it
  (`is_held_land_trigger_overload_card`); its trigger needs an opponent's land drop, which
  passive opponents never make. The planner cast it, spending {G} (turn 1: before
  Exploration, losing the extra land drop). Exact against passive opponents.
- **Metrics fix:** the planner's `policy_dead_in_hand_end` and `castable_unaffordable_end`
  were always 0 (never filled). They are now counted at turn end like the old runtime's
  `record_turn_end`. Observation only: no game result or result hash changes from this.
- Diagnostics: `cic-sim planner-seeds DECK --seeds 1,2,…` (result + turn log per seed) and
  `CIC_ZONE_LOG=1` (battlefield and hand by name per turn in the turn log; never serialized,
  no effect on results).
- Instrumentation: `potential_attackers_tapped` (own creatures that could attack, untapped
  after the untap step and tapped for mana or a cost before combat; old runtime
  `record_tapped_potential_attackers`) is now counted by the planner. Observation only.

Gates (slice 38): fmt, clippy -D warnings, cargo test (878 passed, 0 failed), adapter and
repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100),
audit-decks (207 supported); old-runtime metrics hashes unchanged (`500161e1` goldfish,
`4ad209ed` versus).

## Slice 39: protection from everything in combat; first head-to-head numbers (Dec 30, 2026)

- **Engine (rules gap, found by the head-to-head):** on slice 38, head-to-head seeds 5 and 20
  (of 20) failed closed with `UnsupportedCombat`. Bello had cast The One Ring (protection from
  everything until its next turn) and Baylen's unblocked attackers hit a protected player,
  which the engine refused ("combat prevention is not modeled"). That damage is now prevented
  as the rules say (CR 702.16b, 615): no life loss, nothing triggers, no lifelink, toxic or
  commander damage, and a `DamageToPlayerPrevented` event. A blocked trampler's excess to a
  protected player still fails closed (shortcut audit D7). Test:
  `unblocked_combat_damage_to_a_protected_player_is_prevented`.
- Goldfish games are unaffected (passive opponents never have protection; identity below).
- Head-to-head, seeds 1..20, slice 39: 20/20 games complete, Bello 19 - Baylen 1, all by life
  total. Blocks declined as unsupported (D3): Baylen 3. Hash `1ed99c37`.

## Slice 40: tracing the remaining Bello delta: Urza's Saga pick, untapped ramp before Bello (Dec 30, 2026)

The slice-39 planner was still +0.33 turns slower than the old runtime per paired seed
(Bello, 406 seeds). Worst seeds were traced with a battlefield/hand dump of both runtimes per
turn (scratch diagnostic build, not committed). Findings:

- **Rejected hypothesis: mana creatures attacking (P5).** The old runtime attacks with
  Birds of Paradise / Fanatic of Rhonas, the planner holds them from non-lethal attacks.
  Porting the old behaviour matched the old turn-3 attacker counts (seeds 5, 29, 61, 97, 151),
  but over 183 paired seeds the result was **+0.000** turns (181 same, 1 faster, 1 slower).
  Not adopted; P5 unchanged.
- **Urza's Saga chapter III (policy, P34):** the old runtime ranks the {0}/{1} artifacts by
  renewable {T} mana, then no sacrifice, then mana value (Sol Ring, then Voltaic Key, then
  Lotus Petal). The planner put "has any mana ability" first and took Lotus Petal over
  Voltaic Key (seed 145). Ported; `CIC_PLANNER_SAGA=generic` keeps the old planner key for A/B.
  Test: `saga_chapter_three_ranks_renewable_mana_then_no_sacrifice`.
- **Untapped ramp before the commander (policy, new P56):** on seed 18, turn 2 (Stomping
  Ground, Mountain, Sol Ring; Three Visits and Bello castable) the old runtime cast Three
  Visits, then Bello with the untapped Taiga it found. The planner cast Bello first and could
  not pay for Three Visits afterwards. The old line came from a **gap in the old runtime's
  greedy mana planner**, not a policy: it tapped Stomping Ground for {R} first, found no {G}
  for Bello, and fell through to Three Visits. The planner's exact mana solver pays for Bello
  correctly. But the old line is strictly better (Bello is still cast this turn, plus a
  land), so the planner now does it on purpose: with the commander affordable, a land-search
  sorcery is cast first if an engine probe shows the commander is still affordable after it
  resolves (otherwise the cast is rolled back). `CIC_PLANNER_CAST=commander-first` keeps the
  slice 36-39 order for A/B.

Paired A/B (release binary of this slice vs slice 39, which has the same goldfish as 38f;
seeds 1..N; per-seed win turns from the checkpoints):

| Deck | Seeds | Mean delta (slice 40 − 39) | 95% CI | Changed seeds |
|---|---:|---:|---|---|
| Bello | 416 | −0.0120 | −0.028 to +0.004 | 8: 18 (8→6), 145 (8→7), 25, 139, 180, 260 faster by 1; 7, 43 slower by 1 |
| Baylen | 238 | +0.0084 | −0.008 to +0.025 | 1: 125 (8→10) |

The slower seeds are reshuffles: Three Visits shuffles the library, so the draws after it differ.
Against the old runtime on the same 416 seeds: slice 39 +0.327, slice 40 +0.315 turns.
The rest of that gap is what the planner rows P1–P56 name. The largest are the **slower**
rows: P42 Etali exiles only the planner's own library (the old runtime also cast the
opponents' cards from pinned decklists, e.g. Mist-Cloaked Herald on seed 18), P10/P17/P43
holds, P29/P31 spells from exile or the Forge top, and P34's missing chapter III response.
None is tuned away: they are rules or information limits of passive opponents on the verified
engine.

Gates (slice 40): fmt, clippy -D warnings, cargo test (880 passed, 0 failed), adapter and
repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100),
audit-decks (207 supported); old-runtime metrics hashes unchanged (`500161e1` goldfish,
`4ad209ed` versus).

## Slice 41: minimal-overkill attack assignment, Tibalt's Trickery payment, simultaneous combat damage (Dec 30, 2026)

The slice-40 Bello rebaseline (2000 seeds: mean 8.705, median 9, p95 11, hash `6d59e584`) was
+0.3425 turns slower than the old runtime per paired seed (95% CI +0.307 to +0.378; 1084 same,
158 faster, 758 slower). The knockout means located it: old 6.674 / 7.740 / 8.363 against
new 6.764 / 7.970 / 8.705 for the first / second / third opponent. The gap grows between
knockouts, so attack damage was being wasted, not developed late.

- **Attack assignment (policy, new P57):** the old runtime's `assign_attack_targets` gives each
  opponent it can kill (lowest life first) the smallest lethal subset of the unassigned
  attackers. The planner sent the largest attacker first to the opponent with the least
  unassigned life, which overkilled (a 10-power attacker on an opponent at 5 while a 4 and a 1
  would do). Ported in `planner/assign.rs`; `CIC_PLANNER_ASSIGN=greedy` keeps slices 2-40 for
  A/B. Not ported: the old poison-attacker pass (named in P57). Test:
  `attackers_are_assigned_with_minimal_overkill`.
- **Tibalt's Trickery payment (planner bug, P41):** on Bello seed 578 (old 9 turns, new 15) the
  flip never happened. Both costs went into one mana pool and the engine pays generic costs
  from a fixed W, U, B, R, G, C order, so the fodder's {1} took Trickery's {R} and the cast
  failed (`CannotPayMana`), silently each turn. Trickery's sources are now reserved, the fodder
  is paid and cast from the others, then Trickery's mana is made (one combined pool is the
  fallback). Test: `trickery_flips_with_mixed_colours_on_the_verified_engine`. Seed 578: 15 → 14.
- **Simultaneous combat damage (engine, head-to-head only, audit D8):** with blocks, the engine
  ran state-based actions after each blocked attacker, so a blocked Bello that died switched
  off his animated artifacts before they dealt damage (head-to-head seeds 34, 37, 96, 187 failed
  closed, `IllegalSelection`). CR 510.2: damage is now marked for every attacker, then
  state-based actions run once (`deal_blocked_combat_damage_deferring_sba`,
  `combat_damage_state_based_actions`). Test: `combat_damage_is_simultaneous_when_bello_dies_blocked`.
- **Claim Jumper's repeat search (head-to-head only, audit D9):** the planner failed closed on
  `RepeatPreviousSearchIf` (11 of 200 head-to-head games); the second pick now uses the same
  land policy without the first card. Test: `claim_jumper_repeats_its_search_on_the_verified_engine`.

Goldfish games have no blocks and passive opponents have no lands, so D8 and D9 cannot change a
goldfish game; the release binary with P57 and the Trickery fix (before D8/D9 were added) was
used for the A/B. Paired A/B against slice 40 (seeds 1..N, per-seed win turns from the
checkpoints):

| Deck | Seeds | Mean delta (slice 41 − 40) | 95% CI | Changed seeds |
|---|---:|---:|---|---|
| Bello | 414 | −0.1111 | −0.145 to −0.077 | 48 faster (47 by 1, 1 by 2), 2 slower: 131 (11→13), 295 (8→9) |
| Baylen | 246 | −0.0488 | −0.076 to −0.022 | 12 faster by 1, 0 slower |

The two slower Bello seeds are random, not policy: on seed 131 Trickery now flips on turn 4
(Abrade as fodder), which the slice-40 build could not pay for, and the random hit and the
bottom order change every later draw. Against the old runtime on the same 414 seeds: slice 40
+0.316, slice 41 +0.205 turns.

Gates (slice 41): fmt, clippy -D warnings, cargo test (884 passed, 0 failed), adapter and
repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100),
audit-decks (207 supported); old-runtime metrics hashes unchanged (`500161e1` goldfish,
`4ad209ed` versus).

## Bello rebaseline on the verified engine (slice 41 binary, Dec 30, 2026)

`cic-sim benchmark-planner simulation/reports/dumpster-dig.compile.json --games 2000 --max-turns 40`
(release build of 7cb16d0; resumable checkpoints, `CIC_THREADS=2`; a checkpointed run is
hash-identical to an uninterrupted one, slice 37a). Same seeds 1..2000 as the old runtime's
baseline (section 1).

| Run | Games | Mean | Median | p95 | Outcomes | Result hash | First KO mean / med / p95 | Second KO | Third KO (win) | Bello first cast | First lethal on board | Kept seven |
|---|---:|---:|---:|---:|---|---|---|---|---|---:|---:|---:|
| old runtime goldfish | 2,000 | 8.3625 | 8 | 10 | 2,000 wins | `500161e1` | 6.6740 / 7 / 8 | 7.7400 / 8 / 10 | 8.3625 / 8 / 10 | 2.8490 | 7.6870 | 31.95% |
| planner, slice 40 | 2,000 | 8.7050 | 9 | 11 | 2,000 wins | `6d59e584` | 6.7635 | 7.9695 | 8.7050 | – | – | – |
| planner, slice 41 | 2,000 | 8.5920 | 8 | 10 | 2,000 wins | `2e836304` | 6.7645 / 7 / 8 | 7.9340 / 8 / 10 | 8.5920 / 8 / 10 | 2.7725 | 7.8450 | 31.95% |
| **planner, slice 43** (P58 fixed, see below) | 2,000 | **8.5865** | **8** | **10** | 2,000 wins | `76f325a7` | 6.7610 / 7 / 8 | 7.9255 / 8 / 10 | 8.5865 / 8 / 10 | 2.7725 | 7.8430 | 31.95% |

Paired per seed (win turn, planner − old runtime): **+0.2295** turns, 95% CI +0.195 to +0.264;
1198 seeds the same, 199 faster, 603 slower. Slice 41 against slice 40: −0.1130 (CI −0.128 to
−0.098; 234 faster, 9 slower).

What the deltas are:

- **Kept seven, 31.95% in both:** the planner uses the same London mulligan model and keep
  policy on the same seeded stream, so the opening hands are the same.
- **Bello first cast −0.08 turns (faster):** P56 (untapped ramp before the commander; the old
  runtime only found that line by a gap in its mana planner) and the exact mana solver, which
  pays for Bello where the old greedy planner sometimes could not.
- **First knockout +0.09, win turn +0.23 (slower):** these are what the rows in
  `shortcut-audit.md` marked **slower** cost, i.e. limits of the verified engine against passive
  opponents plus held cards, not tuning. The largest: P42 Etali exiles only the planner's own
  library (the old runtime also cast opponents' cards from pinned decklists) and never
  transforms; P10/P17/P43/P55 cards the planner holds or never casts; P29/P31 spells from exile
  or the top of the library; P34's missing chapter III response; P39 adventure halves; and the
  poison-attacker pass left out of P57. No single row was isolated by A/B (several, such as
  opponent libraries, cannot be switched on in the planner), so their shares are not measured.
- **Rejected or kept rules differences, not policy:** P5's mana-creature hold was A/B-tested
  at +0.000 (slice 40) and kept; D-rows apply to head-to-head only.
- **Largest single-seed regression:** seed 578, old 9 → 14. Since slice 41 the Trickery flip
  happens; the remaining gap is a draw difference (one or two cards in hand from turn 5, no
  mana spent on turns 8-9), not a failed action.

The 9,999-game run continues in the same checkpoint directory (resumable; its first 2,000 seeds
are these games).

## Head-to-head: Bello vs Baylen, 200 games (slice 41 binary, Dec 30, 2026)

`cic-sim head-to-head simulation/reports/dumpster-dig.compile.json simulation/reports/baylen.compile.json --games 200 --max-turns 40`
(both compiled decks, 100/100 supported; seeds 1..200; seat 0 Bello, the seat on the play
alternates by seed). Rules and policy limits between two seats are rows D1-D9 of
`shortcut-audit.md` (named, never silent): blocks and attack holds are a simple value policy
(D1, D2), blocks the engine cannot resolve are declined and counted (D3), the non-active seat
casts no instants and activates nothing except its upkeep window and its own triggers (D4),
each planner keeps its goldfish policy (D5), and failures are reported per seed, never counted
as results.

| Build | Completed | Bello wins | Baylen wins | On the play (B / Y) | On the draw (B / Y) | Mean winner own turns (B / Y) | Blocks (B / Y) | Blocks declined, unsupported (B / Y) | Failed closed | Result hash |
|---|---:|---:|---:|---|---|---|---|---|---|---|
| slice 40 | 184 / 200 | 156 | 28 | 81 / 14 | 75 / 14 | 6.82 / 7.32 | 94 / 443 | 11 / 53 | 16: Claim Jumper repeat search ×11, combat `IllegalSelection` ×4, seed 179 | `dfebb68f` |
| **slice 41** | **199 / 200** | **167** | **32** | 86 / 18 | 81 / 14 | 6.85 / 7.44 | 101 / 484 | 14 / 53 | 1: seed 179 | `0c18e745` |

All 199 completed games ended by life. Slice 41 removed 15 of the 16 failures (D8, D9). The one
left, seed 179, is the D7 limit: a blocked trampler's excess damage to a player under The One
Ring's protection fails closed in the engine (`UnsupportedCombat`). Lifting it needs trample
prevention with blockers in the engine; it is named, not approximated.

Reading the result: Bello wins 84% (167 of 199). Bello wins faster (mean own turn 6.85 against
Baylen's 7.44 when Baylen wins), which is in line with the goldfish gap (Bello 8.59 against
Baylen ~10 for three opponents). Baylen blocks far more (484 against 101): its tokens are
chump and value blockers under D1. D4 leaves both decks' instant-speed interaction unused
(e.g. Bello's Deflecting Swat, Heroic Intervention, Beast Within; Baylen's combat tricks), so this
is a proactive-race comparison, not a full interactive one; the effect of D4 is unmeasured.

**Note (Jan 1, 2027, Baylen oracle audit):** Baylen's pump (`{tap four tokens}`: three +1/+1
counters) put its counters only on the engine's legacy permanent entry, which the next zone
sync rebuilt without them, so the pump never grew Baylen in any slice up to 43, here included.
The engine now also puts the counters on the game object. The audit's new tap-tokens rules are
goldfish-only (head-to-head seats keep the slice-13 rule, audit D5). Re-run on the fixed
binary: 199 / 200 completed, **Bello 165 - Baylen 34** (slice-43 behaviour on the same seeds:
167 - 32; seed 179 still fails closed, D7), hash `f182e920`. Details in
`baylen-oracle-audit.md` §5a. The audit's adopted goldfish default moves the Baylen planner
goldfish from the slice-42b row below (10.0300 / 10 / 13, `93e440ad`) to **9.6934 / 9 / 13 on
9,999 seeds** (1..2000: 9.6845 / 9 / 13). Three seeds (2048, 4904, 8291) fail closed on the
stack guard (shortcut audit P59) and count as turn 41, so that run has no hash; the row is
rebuilt from its per-seed checkpoints (audit §5). Bello is unchanged (76f325a7).

## Baylen goldfish on the verified engine, 2,000 seeds (slice 41 binary, Dec 30, 2026)

`cic-sim benchmark-planner simulation/reports/baylen.compile.json --commander "Baylen, the Haymaker" --games 2000 --max-turns 40`
(release build of 7cb16d0, checkpointed, seeds 1..2000). The old runtime never ran Baylen
(`baylen-goldfish-runtime-gaps.md`), so there is no before number; slices 40 → 41 is the only
paired comparison.

| Run | Games | Mean | Median | p95 | Outcomes | Result hash | First KO mean / med / p95 | Second KO | Third KO (win) | Baylen first cast (mean) | First lethal on board | Kept seven | Mean mulligans |
|---|---:|---:|---:|---:|---|---|---|---|---|---:|---:|---:|---:|
| planner, slice 40 | 2,000 | 10.0725 | 10 | 13 | 2,000 wins | `8b985173` | 8.1070 / 8 / 11 | 9.3200 / 9 / 12 | 10.0725 / 10 / 13 | 3.6418 | 9.2240 | 57.25% | 0.672 |
| **planner, slice 41** | 2,000 | **10.0120** | **10** | **13** | 2,000 wins | `0d4904a4` | 8.1070 / 8 / 11 | 9.2815 / 9 / 12 | 10.0120 / 10 / 13 | 3.6352 | 9.1925 | 57.25% | 0.672 |

Paired slice 41 − 40: −0.0605 turns (95% CI −0.071 to −0.050; 1879 same, 121 faster, 0 slower).
The first knockout is unchanged and the later ones are faster: this is P57 (minimal-overkill
assignment). Mulligans: 1145 keep seven, 477 one, 294 two, 65 three, 13 four, 5 five, 1 seven
(the same seat-generic London mulligan model as Bello; the keep-seven rate differs by deck). Baylen is cast in 97.6% of games (mean 0.976
casts), never recast, and never leaves the battlefield (passive opponents). No deck-outs.
Baylen-specific policy is named in the audit: P22 `{X}` token makers, P23 Chord of Calling, P24 tap-tokens abilities (Baylen's own), P44 held cards, P48-P53.

Baylen (2,000 games), per own turn, live games:

| Turn | Games alive | Opponent life lost (cum.) | Board power | Lethal on board | Mana produced | Mana spent on spells | Lands | Cards drawn (cum.) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 2000 | 0.0 | 0.07 | 0.0% | 0.33 | 0.33 | 1.00 | 8.0 |
| 2 | 2000 | 0.0 | 1.50 | 0.0% | 1.94 | 1.92 | 2.07 | 9.0 |
| 3 | 2000 | 0.9 | 4.53 | 0.0% | 2.93 | 2.90 | 3.02 | 10.1 |
| 4 | 2000 | 2.9 | 7.64 | 0.0% | 3.75 | 3.69 | 3.84 | 11.3 |
| 5 | 2000 | 7.8 | 12.16 | 0.1% | 4.48 | 4.34 | 4.58 | 12.7 |
| 6 | 2000 | 18.9 | 21.66 | 2.9% | 5.03 | 4.79 | 5.34 | 14.4 |
| 7 | 1992 | 39.0 | 34.47 | 15.8% | 5.36 | 4.99 | 6.12 | 16.3 |
| 8 | 1924 | 64.8 | 55.44 | 38.9% | 4.94 | 4.49 | 6.80 | 18.2 |
| 9 | 1607 | 87.9 | 69.98 | 63.0% | 4.31 | 3.93 | 7.39 | 19.8 |
| 10 | 1133 | 103.3 | 75.94 | 80.3% | 3.59 | 3.28 | 7.89 | 20.8 |
| 11 | 663 | 111.5 | 63.74 | 89.8% | 3.16 | 2.82 | 8.40 | 21.4 |
| 12 | 350 | 115.5 | 186.34 | 95.0% | 3.48 | 3.11 | 8.84 | 21.7 |
| 13 | 175 | 117.4 | 62.62 | 97.4% | 3.43 | 3.17 | 9.13 | 21.8 |

Bello (2,000 games), per own turn, live games:

| Turn | Games alive | Opponent life lost (cum.) | Board power | Lethal on board | Mana produced | Mana spent on spells | Lands | Cards drawn (cum.) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 2000 | 0.0 | 0.00 | 0.0% | 0.55 | 0.54 | 1.06 | 8.0 |
| 2 | 2000 | 0.0 | 1.22 | 0.0% | 2.08 | 2.00 | 2.30 | 9.0 |
| 3 | 2000 | 1.7 | 3.79 | 0.0% | 3.46 | 3.33 | 3.23 | 10.2 |
| 4 | 2000 | 8.0 | 8.14 | 0.0% | 4.65 | 4.54 | 4.19 | 12.1 |
| 5 | 2000 | 19.3 | 15.22 | 0.2% | 6.35 | 6.22 | 5.21 | 15.1 |
| 6 | 1999 | 38.8 | 26.97 | 6.7% | 8.35 | 8.15 | 6.34 | 19.4 |
| 7 | 1979 | 69.7 | 43.35 | 40.7% | 9.71 | 9.56 | 7.48 | 24.9 |
| 8 | 1741 | 99.6 | 54.55 | 78.5% | 7.40 | 7.35 | 8.31 | 28.9 |
| 9 | 975 | 113.8 | 53.82 | 93.5% | 4.42 | 4.41 | 8.85 | 30.5 |
| 10 | 324 | 117.8 | 50.25 | 97.8% | 4.15 | 4.06 | 9.17 | 31.0 |
| 11 | 100 | 119.0 | 46.22 | 98.8% | 4.63 | 4.28 | 9.10 | 31.2 |
| 12 | 40 | 119.6 | 45.52 | 99.6% | 6.25 | 5.88 | 9.50 | 31.3 |
| 13 | 18 | 119.8 | 59.78 | 99.9% | 5.00 | 4.89 | 9.22 | 31.3 |

The per-turn rows count only games still running on that turn, which is why the late rows
jump (e.g. Baylen turn 12 board power 186: the 350 slow games include token runaways).
Bello turns faster because its mana is higher from turn 4 on (6.35 against 4.48 mana on turn 5)
and it draws far more (Bello's combat draws: 31 against 22 cards by turn 10); Baylen's board
power catches up from turn 7 but it starts later.

The 9,999-game runs of both decks continue in the same checkpoint directories.

## Slice 42: two Baylen 9,999 blockers fixed, result-preserving (Dec 31, 2026)

The Baylen 9,999-game run on the slice-41 binary stopped at 9,996 seeds; 4 seeds never finished.

- **Mana solver blow-up (planner bug, seed 9138):** the exact mana solver (`planner/mana.rs`
  `Search`) stops at its node limit only once it has a plan, and it prunes on unit counts
  alone. A cost that no choice can pay for color (Baylen's {R}{G}{W} with 27 source groups and
  no red one) therefore visited every subset: hours, no answer. New `feasible`: an exact,
  color-aware check (branch and bound on the per-color maximum the remaining groups can add)
  runs first and answers `None` only where the full search would also have found no plan, so
  every plan the solver returns is unchanged. Test:
  `a_color_no_source_makes_is_refused_without_searching_every_subset`.
- **Counter overflow (engine bug, seeds 4540, 5381, 7729):** Harvestrite Host's per-turn
  resolution count (`GameState::ability_resolutions_this_turn`) was a `u8`. A token-doubled
  board had more than 255 Rabbits enter in one turn, and the count failed with
  `ArithmeticOverflow`. Errored seeds are never checkpointed, so they replayed and failed on
  every resume. Now a `u32`. Test: `harvestrite_host_counts_past_255_resolutions_in_a_turn`.

Neither fix changes a finished game: the solver change only answers early where the old search
answered "no plan", and a finished game never counted past 255. Measured (release build of this
slice against the slice-41 checkpoints, result and metrics per seed): Baylen seeds 1..137
**137/137 identical**, Bello seeds 1..80 **80/80 identical**. The 9,999 runs therefore carry over:
the slice-41 checkpoints are reused and the slice-42 binary plays only the missing seeds
(a copy of the checkpoint directory, stamped with the new binary's identity). Seed 9138 now
finishes: a win on turn 14.

Gates (slice 42): fmt, clippy -D warnings, cargo test (886 passed, 0 failed), adapter and
repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen 100/100),
audit-decks (207 supported); old-runtime metrics hashes unchanged (`500161e1` goldfish,
`4ad209ed` versus).

## Slice 42b: Baylen's Rabbit boards made playable, result-preserving (Dec 31, 2026)

After slice 42 the three Rabbit-runaway seeds (4540, 5381, 7729) still needed about an hour each
on the slice-42 binary, and the VM was replaced twice before 7729 finished. Profiled with
thread-local timers in a scratch copy: almost all time went to the mana solver's option probes
(`mana::options` activates each mana ability on a copy of the state), each of which ran the
planeswalker state-based check, which computed characteristics for every permanent, and each
lookup scanned all card definitions linearly (`registered_card_for`: 158 million object-id
lookups per 60 s on a board of several hundred Rabbits). Changes, all on hot paths, none in rules:

- `game.rs`: `ObjectCardIndex`, a verified cache from object to card (rebuilt when stale, not
  serialized, ignored by state equality), used by `card_for_object`; engine
  `registered_card_for` and `registered_card_on_battlefield` use it (scan kept as fallback).
- Planeswalker state-based check reads the permanent's printed card types (continuous effects
  only add Creature here) and skips the second, idempotent sync after an activation;
  `characteristics_with_cda` skips sources with no static ability before looking them up;
  `all_land_types` checks the effect first and no longer builds a list.
- Mana probes activate on the probe's own copy (`activate_on_scratch_copy`, no second clone) and
  hoist the source list; `mana::options` remembers its last 8 answers per thread, keyed on the
  full state (over half the calls on Rabbit boards repeat an unchanged state), so a remembered
  answer is exactly the recomputed one.
- Checkpoint store syncs the file before the rename: a VM reset had left an empty
  `seed-7019.json` (renamed but never written), which would have made the 9,999 run fail to
  parse. That seed was replayed on this slice (win on turn 10; 3 s).

Measured (release builds, 1 thread): seed 5381 3,617 s on slice 42 → 84 s on the development
build of this slice → 50 s on the committed build; seed 4540 1,778 s on the first half of this
slice → 397 s; seed 7729 finished for the first time (1,755 s; win on turn 9). Identity (result
and metrics per seed): development build vs the slice-41/42 checkpoints, Baylen seeds 1..200
**200/200 identical** and Bello seeds 1..200 **200/200 identical**, seeds 5381 and 4540 identical
to their earlier stored results; the committed build vs the development build, Baylen 1..200 and
Bello 1..200 200/200 identical (hashes `fc92286f` / `b283b8d1` both), seed 5381 identical to slice
42. Test: `card_for_object_follows_moves_tokens_and_an_unindexed_state`.

Gates (slice 42b): fmt, clippy -D warnings, cargo test (887 passed, 0 failed, 1 ignored), adapter
and repository Python suites, verify-phase1, compile-deck (Dumpster Dig identical, Baylen
100/100), audit-decks (207 supported); old-runtime metrics hashes unchanged (`500161e1` goldfish,
`4ad209ed` versus).

## 9,999-game runs on the verified engine (Dec 31, 2026)

`cic-sim benchmark-planner ... --games 9999 --max-turns 40` (seeds 1..9,999; checkpointed;
Bello on the slice-41 binary; Baylen on slice 41 plus 4 seeds on slice 42 plus 4540, 5381, 7019
and 7729 on slice 42b, all result-identical, see above). The first 2,000 seeds of each are the
2,000-game runs above (paired check: identical, 2,000/2,000 same win turn for both decks).

| Run | Games | Mean | Median | p95 | Outcomes | Result hash | First KO mean / med / p95 | Second KO | Third KO (win) | Commander first cast | First lethal on board | Kept seven |
|---|---:|---:|---:|---:|---|---|---|---|---|---:|---:|---:|
| Bello, old runtime goldfish | 9,999 | 8.3644 | 8 | 10 | 9,999 wins | `817f89cc` | 6.6745 / 7 / 8 | 7.7477 / 8 / 10 | 8.3644 / 8 / 10 | 2.8687 | 7.6966 | 30.93% |
| Bello, planner (slice 41) | 9,999 | 8.6087 | 8 | 11 | 9,998 wins, 1 empty library | `0ad66e84` | 6.7565 / 7 / 8 | 7.9493 / 8 / 10 | 8.6085 / 8 / 11 | 2.7794 | 7.8573 | 30.93% |
| **Bello, planner (slice 43, P58 fixed)** | 9,999 | **8.5974** | **8** | **11** | 9,999 wins | `936851fe` | 6.7531 / 7 / 8 | 7.9413 / 8 / 10 | 8.5974 / 8 / 11 | 2.7794 | 7.8527 | 30.93% |
| **Baylen, planner (slices 41 + 42 + 42b)** | 9,999 | **10.0300** | **10** | **13** | 9,999 wins | `93e440ad` | 8.1079 / 8 / 11 | 9.3157 / 9 / 12 | 10.0300 / 10 / 13 | 3.6945 | 9.2285 | 57.19% |

Baylen has no old-runtime baseline (the old runtime never played it); its 2,000-seed mean was
10.0120, so 9,999 seeds move it by +0.018. No Baylen seed shows the zero-damage attack signature
of P58 below (0 of 9,999).

Bello paired per seed (win turn, planner − old runtime, 9,999 seeds): **+0.2441** turns
(95% CI +0.229 to +0.260); 5,881 the same, 1,016 faster, 3,101 slower. The 2,000-seed figure was
+0.2295; the 9,999-seed figure confirms it. The deltas are the same rows as for 2,000 seeds
(see "Bello rebaseline" above).

**The one slice-41 Bello loss, and a planner bug it exposed (shortcut audit P58, fixed in slice 43, below):** seed 8956
(old runtime: win on turn 9) decked on turn 10. On turn 9, 15 attackers with 146 power against
the last opponent at 18 life dealt 0 damage. Cause: a declare-attackers trigger cast Akroma's
Memorial for free from the top of the library, so every attacker gained first strike *after*
the planner had read the first-strike flags. The planner then skipped the first-strike damage
step, and in the regular step the engine (correctly) had the first strikers deal nothing. The
checkpoints show the same signature (a turn with attackers and 0 combat damage) on **152 of the
9,999 Bello seeds and 0 Baylen seeds**; seeds 40, 153, 467 and 8956 were traced and have the
same cause. The fix (recompute first strike at the start of the combat damage step,
CR 510.4) changes results, so it is queued as slice 43 with its own paired A/B, not folded
into slice 42. Until then the Bello numbers above include this defect: it can only make Bello
**slower**, by at most about +0.015 turns on the mean (152 seeds, roughly one turn each,
unmeasured).

## Slice 43: first strike gained mid-combat, shortcut audit P58 fixed (Dec 31, 2026)

`Planner::combat` read each attacker's first strike / double strike when the attackers were
declared. Now it reads them from the attackers' characteristics as the combat damage step
begins (CR 510.4: the first-strike step exists if any attacker has first or double strike
then), after the declare-attackers triggers and blocks. Commit `5a0b024`. New test
`first_strike_granted_by_an_attack_trigger_deals_first_strike_damage`: Cosmic Cube casts
Akroma's Memorial during the attack and every attack still deals damage. It fails with the
refresh disabled (seed 1 turn 7: 3 attackers, 0 damage). Gates all green (fmt, clippy,
831 lib tests and every test binary, adapter and repo Python tests, verify-phase1, compiled
decks and old-runtime hashes unchanged).

Paired A/B against the slice-41 checkpoints (`cic-sim-43` = the committed build):

| Sample | Seeds | Identical | Win turn vs slice 41 | Faster / same / slower | P58 signature |
|---|---:|---:|---|---|---|
| Bello, signature seeds (attackers, 0 damage) | 152 | 0 | **−0.702** (CI −0.775 to −0.629; 151 both won) | 106 / 45 / 0; seed 8956 empty library → win turn 9 | 152 → 0 |
| Bello, seeds 1..400 | 400 | 394 (the 6 changed are signature seeds) | −0.0125 | 5 / 395 / 0 | 6 → 0 |
| Baylen, seeds 1..200 (vs `ckpt-baylen-42`) | 200 | 199 | **+0.000** | 0 / 200 / 0 | 0 → 0 |

Baylen's one changed seed (32) is the same bug in another form. Jacked Rabbit's attack trigger
makes Rabbits, Jetmir, Nexus of Revels then gives every creature double strike (nine or more
creatures), and the three attackers dealt their damage once instead of twice (turn 8: 20
damage, now 28; the last opponent dies either way, same win turn). The zero-damage scan does
not catch this case, so the Baylen 9,999 row above (slice 42b) may include a few such turns;
it was not rerun in this slice.

Bello rebaseline on the slice-43 build (fresh checkpoint directory, `CIC_THREADS=2`; the
2,000-game run is the first 2,000 seeds of the 9,999, identical per seed). Rows are in the
tables above.

| Bello, paired win turn | 2,000 seeds | 9,999 seeds |
|---|---|---|
| slice 43 − old runtime | **+0.2240** (CI +0.190 to +0.259); 1,206 same, 199 faster, 595 slower | **+0.2329** (CI +0.218 to +0.248); 5,953 same, 1,027 faster, 3,019 slower |
| slice 43 − slice 41 | **−0.0055** (CI −0.009 to −0.002); 11 faster, 0 slower | **−0.0112** (CI −0.013 to −0.009); 112 faster, 0 slower, plus seed 8956 now won |

Over 9,999 seeds, 180 differ from slice 41 (9,819 identical). 152 are the signature seeds (107
now win sooner). The other 28 had first-strike damage missing without a whole attack dealing 0
(for example seed 476, same win turn 8: now the game ends in its first combat, 11 attackers
for 71 damage, where slice 41 needed 24 attackers and the second main phase's 6 spells).
6 of those 28 win a turn sooner. No seed is slower, and the
zero-damage signature is gone (0 of 9,999). The fix removed about 0.011 turns, inside the
+0.015 upper bound estimated before the fix.

