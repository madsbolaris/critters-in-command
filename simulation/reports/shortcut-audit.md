# Bello goldfish: shortcut audit (Dec 21, 2026)

Scope: every place where the goldfish runtime (`simulation/src/goldfish.rs`,
`simulation/src/goldfish/opponent.rs`) does something other than play the best legal
line against real opponents. Each entry says where it lives, why it exists, which way it
pushes the win-turn numbers, and what removing it would take.

Direction key:
- **faster**: the shortcut makes Bello look faster than in a real game (optimistic).
- **slower**: the shortcut makes Bello look slower (pessimistic: it under-uses a card).
- **±**: a heuristic that may be right or wrong. Its error makes Bello *slower* than
  perfect play, but by an unknown amount.

Baseline numbers (2k same seeds) were mean 9.2065 before the audit slice and 9.2025 after it.
Current (Dec 21, after the Etali / Urza's Saga slice): 2k mean 8.815, 9,999 mean 8.831.
Current (Dec 22, after the Mystic Forge / One Ring slice): 2k mean 8.7890, 9,999 mean 8.8037.
Current (Dec 22, after the planeswalker / Sarkhan Unbroken slice): 2k mean 8.7885, 9,999 mean 8.8031.
"Measured" means an A/B on the same 2k seeds. Every other estimate is labelled as one.

## Summary table

| # | Shortcut | Where | Direction | Estimated size | Removal cost |
|---|----------|-------|-----------|----------------|--------------|
| 1 | Passive opponents: no permanents, spells, blocks, attacks, or turns of their own (since Dec 21 they have libraries, opening hands and draws, used only by Etali's exile). **Since Dec 22 a separate versus mode exists** (`benchmark-versus`, `goldfish/versus.rs`, `reports/opponent-turns.md`): opponents take turns, play lands, cast their supported cards, attack, and block. The passive benchmark keeps this shortcut by design (hash unchanged) | passive: whole runtime (`OPPONENTS`, `combat_phase`, `living_opponents`); versus: approximations V1 to V9 below | **faster** (passive) | measured with stage-1 opponents: versus mean win turn 8.8105 vs passive 8.8031 (9,999, same seeds); small because 76.9% of opponent draws are unsupported (V1). Stage 1b (Bello's interaction, opponent Island/Swamp/Watery Grave): versus 8.8031, V1 67.3% | versus mode: opponent-card semantics (V1), opponent interaction with a stack (V3, #19) |
| 2 | No blockers: attacks are split assuming every point of damage connects | passive: `assign_attack_targets`, `minimal_lethal_subset`, `combat_phase` | **faster** | part of #1 | **versus mode: done** (predictor blocks, damage exchange) except V6 (single blocks) and V9 (planning) |
| 3 | No interaction: no removal, counters, wipes, or theft against Bello's board (Coveted Jewel never stolen, ward never triggers, The One Ring's protection only prevents the goldfish's own self-damage) | throughout; docs on each card | **faster** | part of #1 | opponent spells + predictor for targets |
| 4 | Opponents at 40 life each, no life gain beyond Grove of the Burnwillows, no poison loss | `prepare_game`, `GameState::new` | ± (40 is correct for Commander) | – | none needed |
| 5 | Toxic (Tyrranax Rex) poison not tracked (poison counters and the 10-counter loss exist since Dec 21, for Etali, Primal Sickness only) | `DynamicCharacteristics::add_keyword` | **slower** | tiny (one card, poison 10 is rarely the faster kill) | add toxic's counters in `combat_phase` (the counters, `attack_kills` and the SBA already exist) |
| 6 | Held interaction cards: Abrade, Beast Within, Chaos Warp, Krosan Grip, Deflecting Swat, Force of Vigor, Untimely Malfunction, Heroic Intervention, Vandalblast, Burgeoning, Subterranean Tremors | `is_held_removal_instant`, `is_held_alt_cost_modal_card`, `is_held_utility_spell`, `is_held_land_trigger_overload_card`, `is_held_x_sorcery` | **slower**, but exact vs passive opponents (no legal useful target) | ~0 in goldfish; they matter only once #1 is removed | **versus mode: done** (stage 1b, predictor targeting, I1 to I4) except Deflecting Swat, Heroic Intervention, Trickery as a counterspell (need V3 / #19); the passive benchmark keeps them held by design |
| 7 | Random spells (policy since Dec 21; was "held, never cast"): Gamble / Reckless Handling cast only for a target castable the same turn, after the turn's other casts, when the expected hand-value gain over the exact random-discard distribution is positive (mana value per nonland card, 2 per land for the first two lands, 0 for never-played cards); Tibalt's Trickery only counters the goldfish's own dead card to flip a free permanent | `random_spells::cast_random_tutor`, `random_spells::cast_trickery_flip` | ± (Trickery: **slower**, it is never held up as a counterspell, which only matters with #1) | measured: 2k mean 9.107 -> 9.055, 9,999 mean 9.113 -> 9.059 (`reports/random-spells.md`) | a rollout-based hand evaluation instead of mana-value card values; Trickery as interaction needs opposing spells (#1) |
| 8 | Etali, Primal Conqueror (policy since Dec 21; was "never cast"): cast like any castable permanent. Its enters trigger exiles until nonland from every library; the opponents' libraries are their pinned decklists, shuffled from a seeded stream, with opening hands and draws taken. It casts the hits whose compiled definition passes the runtime preflight (free-castable permanents, land-search sorceries, Demonic Tutor) and leaves the rest exiled; supported instants it could only aim at its own board or spells (Counterspell, Negate, Swords to Plowshares, Path to Exile) stay exiled by policy. Since Dec 22, 82% of opponent hits still have no supported definition (`reports/etali-opponent-cards.md`). It transforms for {9}{G/P} only when the 11/11 poison attack kills more opponents this turn | `etali_saga::resolve_etali_trigger`, `etali_saga::activate_etali_transform`, `attack_kills` | **slower** (unsupported opponent hits stay exiled; single-turn transform gate) | measured with item 9: 2k mean 9.055 -> 8.815, 9,999 9.059 -> 8.831; Etali alone -0.14 (2k) (`reports/etali-saga.md`) | compiled semantics for the opponent cards (list in `reports/etali-saga.md` §4) |
| 9 | Urza's Saga (policy since Dec 21; was "never played"): full Saga model (lore counters, chapters I-III, gained abilities per object, chapter III {0}/{1} artifact search, sacrifice) and the Construct token. Policy: the first land played; Constructs from leftover mana postcombat; at chapter III, a Construct if it keeps the turn's best castable play, otherwise the Saga floats {C} | `etali_saga` (Saga half), `best_land_drop`, `dynamic_characteristics` | ± (Rings of Brighthearth never copies the Construct activation: **slower**) | measured with item 8; Saga alone -0.07 (2k); play-first -0.029; response, timing and reservation variants flat | Rings copy of the Construct activation |
| 10 | Unused activations: Horizon of Progress (all three), Command Beacon, Hanweir Battlements meld, Belbe's Portal put, Trumpeting Carnosaur hand damage, Fanatic of Rhonas eternalize, Boseiju / Sokenzan channel. **Since Dec 22, Mystic Forge and The One Ring are used** (`forge_ring`): the Forge casts castable artifact or colorless top cards with mana (preferred on cast-priority ties) and exiles a dead top card (a never-played card, or a land with 2 lands in hand) for 1 life. The Ring draws at instant speed on opponents' turns (with Unwinding Clock once per opponent turn) while 3 upkeeps of burden leave more than 10 life and the library keeps 5 plus one card per nonland permanent. Remaining Forge/Ring approximations: the dead-card rule and the Ring thresholds are measured heuristics, not a hand evaluation (they still allow 1 extra empty-library loss in 9,999); Voltaic Key never untaps the Ring or the Forge; in oracle mode only, a library resample reshuffles a top card the Forge has shown | `is_held_lands_part`, `activate_next_ability` filters, `is_cast_only_portal_forge_card` (Portal put); `forge_ring` | **slower** (each optional, so legal) | small each (<0.05 estimated). Measured: Forge + Ring 2k 8.8135 -> 8.7890, 9,999 8.8301 -> 8.8037; Forge only -0.015, Ring only -0.009 (9,999) (`reports/forge-ring.md`) | per-card policies for the rest; a hand-value evaluation for the Forge exile and the Ring's stopping rule; Voltaic Key untap targets beyond mana sources |
| 11 | Two-faced cards: Cragcrown Pathway always the {R} face; Monster Manual's adventure never cast | `validate_runtime_capabilities` docs | **slower** | tiny | face choice by colour demand (`color_demand` already exists); a mill-five choice policy |
| 12 | Coercive Portal is never tutored, put, or free-cast (Cosmic Cube, discover, Mole Module, Quicksilver Amulet, Finale, Ring of Three Wishes skip it) | `is_castable_card` (Portal excluded); cast only by `cast_coercive_portal` | **slower** (tiny) | tiny: the predictor makes it a late-game card | route every put/free-cast path through the same predictor gate |
| 13 | Coercive Portal counts as never-played for mulligans and bottoming | `is_never_played_card` | ± | measured: mean 9.2025 counted vs 9.2095 not counted | – (a measured policy choice) |
| 14 | Mulligan heuristic: free mulligan plus one to six for 2-land/no-cheap-ramp or 3+ never-played hands | `is_weak_opening_hand`, `SELECTIVE_MULLIGANS` | ± | measured +0.22 mean gain over always-keep | a hand evaluator (simulate N goldfish turns per candidate hand; costly) |
| 15 | Cast order: commander first, then ramp, then highest mana value; exile-permission cards first on ties | `cast_priority_order`, `cast_next_permanent` | ± | unknown; mana use is already ~95% of mana produced | search over cast sequences per turn (expensive), or a rollout policy |
| 16 | Single-turn greedy policies: Finale only when the pump is lethal, otherwise as a tutor; Hanweir haste only for lethal; lethal holdback; Aggravated Assault once per main phase; Nevinyrral's Disk only when it hits more opposing permanents | `cast_finale`, `activate_hanweir_haste_for_lethal`, `attack_would_be_lethal`, `activate_aggravated_assault`, `choose_activation` | ± | each A/B measured at <0.05 | a multi-turn lookahead |
| 17 | Choice policies: Mole Module puts the highest mana value; Cosmic Cube casts the highest mana value it can; discover casts free; Commune takes a land only if none is in hand; Mightstone always draws; first legal entry choice; Rings of Brighthearth copies only searches and Aggravated Assault | `resolve_mole_module_trigger`, `resolve_cosmic_cube_trigger`, `resolve_discover`, `resolve_commune`, `goldfish_mode_effects`, `brighthearth_rings` | ± | unknown, likely small | per-choice evaluation (the predictor's `player_value` could score options) |
| 18 | Discard: never-played cards first, then the oldest card | `cleanup_hand` | ± | tiny | a hand-value ranking |
| 19 | No stack and no priority: triggers resolve at once and nothing responds | `resolve_pending_abilities` | **faster** (part of #1) | part of #1 | opponent responses (#1, #3) |
| 21 | Planeswalker ability choice (new Dec 22): an Etali-cast planeswalker (today only Sarkhan Unbroken) activates one loyalty ability per main phase, chosen by the opponent predictor's value function over full-activation outcome clones plus the status quo. The value ignores the loyalty count itself (future activations) and the +1's added mana; the +1's color is the hand's most-demanded color; the -8 puts every Dragon; the other 19 opponent planeswalkers stay unsupported (fail closed) | `goldfish/planeswalker.rs` (`activate_planeswalkers`) | ± | measured: 2k 8.7890 -> 8.7885, 9,999 8.8037 -> 8.8031 (model + policy together; `reports/etali-opponent-cards.md` slice 5) | a loyalty-aware multi-turn value; exact shapes (and an emblem model) for the other planeswalkers |
| 20 | Vaultborn Tyrant's dies trigger runs only under Coercive Portal carnage; Nevinyrral's Disk still declines any wipe that would kill it | `opponent::apply_portal_outcome`, `choose_activation` | **slower** (tiny) | tiny | route the Disk through `apply_portal_outcome`'s dies-trigger code |

## Versus-mode approximations (Dec 22, `goldfish/versus.rs`)

Only `benchmark-versus` runs these; the passive benchmark never does. Details and
measurements: `reports/opponent-turns.md`.

- **V1. Unsupported opponent cards are dead** in hand (never played or cast, discarded
  first): 67.3% of opponent draws (9,999 games, since stage 1b; 76.9% in 1a). **faster**,
  dominant.
- **V2. Verified opponent cards outside the agent's shapes are held** (Sarkhan Unbroken,
  Garruk's Uprising): 0.6% of draws. **faster**.
- **V3. Opponent instants are held** (Counterspell, Negate, Swords to Plowshares, Path to
  Exile, Heroic Intervention): no stack or priority yet (#19). 3.0% of draws. **faster**.
- **V4. Searches find only supported cards** (fetches, land searches, Demonic Tutor).
  **faster**.
- **V5. Opponents never mulligan, have no commanders, act only in their first main phase.**
  **faster**.
- **V6. Single blocks only**, greedy per attacker (menace attackers are never blocked).
  **faster**.
- **V7. Opponents attack only the Bello player** and do not value holding back blockers. ±.
- **V8. Versus value function:** life is worth half a point per point above 20 and a full
  point at or below 20; a creature is worth at least its mana value; opponents' hand sizes
  count. ±.
- **V9. Bello's attack planning** assumes each untapped potential blocker stops one of its
  largest unassigned attackers; other lethal checks (`attack_would_be_lethal`,
  `attack_kills`) still ignore blockers. ±.
- Item 6 (Bello's held interaction cards) is **resolved in versus mode since stage 1b (Dec
  22)**, with these approximations (`goldfish/versus/interaction.rs`):
  - **I1.** Instants are cast only at sorcery speed in Bello's main phase; Force of Vigor's
    alternative cost is never used. **slower**.
  - **I2.** Bello never targets its own permanents. **slower**.
  - **I3.** A permanent card revealed by Chaos Warp without an agent definition stays on
    top. **faster**.
  - **I4.** Chaos Warp's target is chosen without the (hidden) reveal. ±.
  - Deflecting Swat, Heroic Intervention, and Tibalt's Trickery as a counterspell stay held:
    no opposing spell or ability ever targets or is worth countering until V3 is removed.

## Opponent predictor approximations (new this slice, `goldfish/opponent.rs`)

Each of these is a named approximation in the predictor:

- **P1. Value function.** Each player's position is a damage-equivalent number over a
  two-turn horizon (`HORIZON_TURNS = 2`):
  - each creature counts its power once for each turn in which it can attack;
  - each noncreature nonland permanent counts its mana value;
  - each card in hand counts `CARD_WEIGHT = 3`;
  - a Coercive Portal on the battlefield counts +`CARD_WEIGHT`;
  - the goldfish's commander in the command zone counts max(0, recast board gain − cost
    including tax).
  Life totals, tapped state, and what is actually in the hand are ignored. Hidden
  information is respected: the predictor never reads hand contents or library order.
- **P2. Position score.** A voter's score is its own value minus its share of every
  other living player's value, with each threat split evenly over that player's
  opponents. This symmetric threat split ignores politics and who is closest to dying.
- **P3. Sincere voting.** Each player votes for the outcome it scores higher (homage on
  ties), even when its vote cannot change the result. There is no strategic voting and
  no deal-making.
- **P4. Commander recast only for the goldfish's commander.** Opponents have no
  commanders in the goldfish runtime.
- **P5. Portal cast gate.** The cast-time prediction is evaluated on the board right
  after the cast, not on the unknown board at the next upkeep.

Sensitivity: against passive opponents the vote does **not** depend on these weights.
An opponent's score change from carnage is exactly minus the goldfish's value change,
because the opponents have nothing to lose. So opponents vote carnage whenever carnage
lowers the goldfish's value at all, which it always does: carnage sacrifices the Portal
and kills or taxes Bello. The weights only matter in head-to-head play, when opponents
have boards.

## What the predictor concluded about Coercive Portal

Mads asked whether opponents would refuse carnage when the goldfish has a board of
indestructible artifacts and can easily recast Bello. The predictor's answer depends on
the opponents' own boards:

- **Opponents with boards (head-to-head):** they vote **homage**. This is unit-tested
  (`predictor_votes_homage_against_indestructible_board_with_easy_bello_recast`): carnage
  would cost each opponent its four 3/3s and a rock, and the goldfish only loses Bello's
  tempo and the Portal. The goldfish itself would vote carnage there, but it is outvoted
  3–1. With a fragile goldfish board, the same opponents vote **carnage**
  (`predictor_votes_carnage_when_the_goldfish_board_is_fragile`).
- **Passive goldfish opponents (no boards):** carnage costs them nothing, so they always
  vote carnage (`predictor_passive_opponents_vote_carnage_even_against_indestructible_board`).
  Carnage needs strictly more votes, so it wins with 3 or 2 opponents alive. With one
  opponent left the vote is 1–1, and a tie is homage.

As a result, `cast_coercive_portal` casts the Portal only:

- when homage is certain (one opponent left); or
- when the Portal, a hasty 4/4 under Bello, turns the attack lethal.

In 2k games it was cast 234 times. Its upkeep vote resolved 81 times, all homage. Carnage
never resolved, because the goldfish never walks into a vote it would lose.

## Measured delta (this slice)

| Run | Mean | Median | p95 | By turn 10 | Hash |
|-----|------|--------|-----|------------|------|
| 2k before (656818c) | 9.2065 | 9 | 12 | 88.55% | 9a43ba9c |
| 2k after | 9.2025 | 9 | 12 | 88.55% | b15995ea |
| 9,999 before | 9.224 | 9 | 12 | 88.0% | – |
| 9,999 after | 9.2169 | 9 | 12 | 88.16% | 83a647cb |

In the 9,999-game run, the Portal was cast 1,193 times and its vote resolved 404 times,
all homage, 0 carnage. That run took 57.1 s. The gain is small (−0.004 to −0.007 mean)
because, against passive opponents, the predictor correctly turns Coercive Portal into a
late-game card.

## Remaining shortcuts ranked by impact

1. **Passive opponents (#1–#3, #19):** the dominant optimism. Removal cost is very high:
   opponent agents or head-to-head play. The predictor interface (`choose_option` over
   outcome states) is the hook for blockers and removal targeting once opponents have
   permanents.
2. **Cast order and choice heuristics (#15–#17):** a rollout-based policy would replace
   most of them. It is costly at 10k games under the 60-second gate.
3. **Everything else (#5, #10, #11, #12, #18, #20):** tiny (Mystic Forge and the Ring draw,
   the largest part of #10, are done since Dec 22: −0.026 mean on 9,999). Etali's unsupported opponent hits
   (#8) need opponent-card semantics, not a policy change.

## Metric approximations (Dec 27, `goldfish/metrics.rs`, `reports/metrics.md`)

The knockout, pressure, resource, interaction and resilience metrics only observe the games.
They do not change any policy decision or result hash. Their approximations are M1 to M8 in
`reports/metrics.md`:

- M1: passive-goldfish knockout timing is the optimistic bound, because no opponent ever
  blocks.
- M2: opponent life lost includes the versus opponents' own shock and fetch payments.
- M3: lethal on board is board power against remaining life. It ignores blockers, evasion,
  commander damage, and whether the damage can be split across opponents.
- M4: mana spent covers spells only.
- M5: cards drawn does not count mulligan redraws.
- M6: removals suffered is commander casts minus "on the battlefield at game end".
- M7: opponents cast no interaction (V3).
- M8: columns marked "alive" average only the games still running.

Open follow-up: a board-wipe recovery scenario mode for resilience.

## Baylen compile: XMage oracle discrepancies (Dec 28, 2026)

Not a simulator shortcut: the simulator follows the card's oracle text where the
pinned XMage engine diverges. Mads's decision (Dec 27, 2026 18:35 GMT): keep the
real rule, count the card toward the compile, no waiver needed.

- **Parallel Lives** (`references/xmage/cards/parallel-lives/`). Oracle: "If an
  effect would create one or more *creature* tokens under your control, it creates
  twice that many of those tokens instead." Pinned XMage 9baa6fdd
  `ParallelLives` adds `new CreateTwiceThatManyTokensEffect()`, whose
  `applies` checks only `event.getPlayerId().equals(source.getControllerId())`
  on `CREATE_TOKEN` and calls `multiplyTokens(2)` with no creature filter, so it
  also doubles Food (Farmer Cotton) and other noncreature tokens.
  - Location: simulator doubles creature tokens only (engine token-doubling
    replacement); the live adapter (`adapter-guidance.md` "Scope") asserts only
    creature-token counts and never a Food count, so the divergence is not
    tested against XMage.
  - Skew: XMage would create more noncreature tokens (Food, Treasure, Clue) than
    the simulator under Parallel Lives. The simulator is rules-correct; versus
    XMage it is lower by the noncreature tokens created while Parallel Lives is
    out (Baylen: Farmer Cotton's X Food, any Food/Treasure maker).
  - Size: small; Parallel Lives is one card and noncreature tokens feed only
    Baylen's mana/food lines.
  - Removal cost: none needed (simulator is correct). If upstream XMage adds the
    creature filter, the adapter could add a Food-count assertion.

- **Enduring Vitality** (`references/xmage/cards/enduring-vitality/`). Rule: the
  dies trigger returns "it", the card that died, only if it is still that object
  in the graveyard (CR 400.7, 603.6c-style "it" tracking). Pinned XMage 9baa6fdd
  `EnduringGlimmerReturnEffect.apply` does `game.getCard(source.getSourceId())`
  and `moveCards` it to the battlefield with no zone-change-counter check, so a
  card exiled (or otherwise moved) from the graveyard in response would still be
  returned, from wherever it now is.
  - Location: engine `resolve_enduring_glimmer` returns the card only if it is
    still in its owner's graveyard as the object it became on dying
    (`DiedPermanent::graveyard_object`); statics case
    `enduring-vitality-exiled-from-graveyard-in-response-stays-exiled`. The live
    adapter never moves the card out of the graveyard in response, so the
    divergence is not tested against XMage.
  - Skew: none in Baylen goldfish/versus play (nothing in the deck or the
    opponent profiles removes a card from a graveyard at instant speed).
  - Size: negligible.
  - Removal cost: none needed (simulator is correct).

- **Jetmir, Nexus of Revels** (`references/xmage/cards/jetmir-nexus-of-revels/`).
  Double strike (CR 702.4) is modeled only for unblocked attackers dealing
  damage to a player, through the explicit two-step API
  `GameState::deal_unblocked_combat_damage_in_step` (first-strike step, stack
  resolves, regular step). Not an approximation: every other combat path fails
  closed for a double striker (`UnsupportedCombat`): the single-step
  `deal_unblocked_combat_damage`, blocked combat (`deal_blocked_combat_damage`,
  attacker or blocker with double strike), and damage to a planeswalker.
  - Location: `engine.rs` combat functions; statics case
    `jetmir-double-striker-single-step-fails-closed`. The goldfish runtime fails
    closed on `Effect::TieredControlledCreatureAnthem` (validate_runtime_effect).
  - Skew: none silently; a versus/goldfish game reaching level 3 (nine
    creatures) with a blocked double striker stops with an error rather than
    mis-simulating.
  - Size: affects only Baylen boards with Jetmir and nine or more creatures.
  - Removal cost: medium - split blocked combat damage into first-strike and
    regular steps (first strike is currently also fail-closed there), then wire
    the runtime combat loop to call both steps.

- **Warren Warleader** (`references/xmage/cards/warren-warleader/`). Offspring
  (CR 702.175) is modeled as an explicit cast entry point
  `GameState::cast_permanent_paying_mana_with_offspring` (whether to pay is the
  caller's policy) plus a per-object "offspring paid" record read by the ETB
  trigger's intervening-if. Not an approximation; three paths fail closed:
  the 1/1 token copy when the Warleader left the battlefield before the
  trigger resolves (XMage copies its last known information;
  `UnsupportedSourceLastKnownInformation`), the copy under a creature-token
  doubler (Parallel Lives / Anointed Procession would make two copies; `create_token_copy` refuses multiplied card copies,
  `UnsupportedTokenCopy`, shared with Second Harvest / For the Common Good),
  and a Warleader whose definition is temporarily rewritten.
  "Tapped and attacking" Rabbit tokens join `GameState::attacking`; which
  defender they attack is chosen with the other attackers at block time.
  - Location: `engine.rs` (`Effect::CreateOneOneTokenCopyOfSource`,
    `Condition::OffspringPaid`); statics case
    `warren-warleader-offspring-copy-under-a-doubler-fails-closed`. The
    goldfish runtime fails closed on all four Warleader effects
    (validate_runtime_effect) and on `Condition::OffspringPaid`.
  - Skew: none silently; a game paying offspring with a doubler out stops
    with an error.
  - Size: Baylen runs two token doublers, so offspring + doubler is a
    realistic line once the goldfish runtime supports this card.
  - Removal cost: small-medium - let `create_token_copy` create
    `token_multiplier` copies (one creation event, CR 111.1/614.1) and
    re-verify Second Harvest / For the Common Good live cases under doublers.

- **Caretaker's Talent** (`references/xmage/cards/caretakers-talent/`). Class
  levels (CR 716) are a per-object record `GameState::class_levels` (level 1
  unless a level-up resolved for that battlefield object; a Class that leaves
  and returns is level 1 again). Level-ups are sorcery-speed activated
  abilities gated by `Condition::ClassLevelIs(n-1)`, evaluated against the
  source permanent (`GameState::can_activate_from`). Becoming level 2 queues
  the targeted copy trigger (no token to target: the trigger is removed, CR
  603.3d); level 3's +2/+2 applies in layer 7c while the record says level 3.
  The draw is once per batch of entering permanents containing a token its
  controller controls, at most once each turn per source object. Not an
  approximation; two paths fail closed:
  the once-each-turn draw when Panharmonicon would add a trigger instance
  (how XMage's per-turn limit counts the extra instance is not modeled;
  `UnsupportedTriggerLimit`), and the level-2 copy of a token that is itself a
  copy of a card (e.g. Warren Warleader's offspring) under a token doubler
  (`UnsupportedTokenCopy`, shared with Second Harvest / For the Common Good).
  - Location: `engine.rs` (`Effect::GainClassLevel`,
    `Effect::CreateTokenCopyOfTarget`,
    `TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn`,
    `create_token_copies_of`). The goldfish runtime fails closed on all three
    Class effects and on `Condition::ClassLevelIs` (validate_runtime_effect /
    validate_runtime_condition).
  - Skew: none silently; Panharmonicon + Caretaker's Talent with a token entry
    stops with an error.
  - Size: Baylen runs Panharmonicon, so the draw + Panharmonicon line is
    realistic once the goldfish runtime supports this card.
  - Removal cost: small - establish how XMage's `TriggersLimitEachTurn`
    counts a Panharmonicon additional instance (live case: Panharmonicon +
    Caretaker's Talent + a token entering, count draws), model exactly that,
    and keep the live case.

- **Clever Concealment** (`references/xmage/cards/clever-concealment/`).
  Phasing (CR 702.26) is a pseudo-zone `game::Zone::PhasedOut`: the card keeps
  its battlefield object (`ObjectId`), status, counters, and controller, drops
  out of every battlefield query (statics, targets, wraths, mana), and phases
  in at its battlefield position during its controller's next untap step,
  before untapping, without entering (no ETB, not summoning sick). Not an
  approximation; these paths fail closed (`UnsupportedPhasing`, nothing
  phases out): a target with an attachment either way (indirect phasing, CR
  702.26g), an attacking or blocking target (removal from combat), marked
  damage, crewed status, or an until-end-of-turn / until-your-next-turn effect
  on it (keyword grants, boosts, can't-block, legacy trample).
  - Location: `game.rs` (`phase_out`, `phase_in_controlled_by`), `engine.rs`
    (`phase_out_permanents`, `Effect::PhaseOutTarget`). The goldfish runtime
    fails closed on `Effect::PhaseOutTarget` (validate_runtime_effect).
  - Skew: none silently; such a cast stops with an error.
  - Size: in Baylen the realistic use is protecting the board from a wrath;
    enchanted/equipped targets (Skullclamp) and pumped creatures are the
    common fail-closed lines once the goldfish runtime supports the card.
  - Removal cost: medium - phase attachments with their host (indirect
    phasing), keep duration effects keyed by object across phasing, and
    remove phased-out creatures from combat; each needs live cases.

## Planner (engine rebuild) approximations (Dec 28, 2026, `goldfish/planner/`)

The rebuilt goldfish (`cic-sim benchmark-planner`) plays every action on the verified engine
(`engine::GameState`). The planner only chooses. Every place where it plays something other
than the best legal line, or does not drive the engine, is listed here. Anything it can't
drive **fails closed**. `coverage::coverage` refuses the deck before any game, and an
unclassified resolution stops the run with the seed (`effects::resolution_choice`). Nothing is
silently skipped. Coverage at slice 7: Bello 51/92 supported + 20 held, Baylen 44/86 + 3 held (slice 6: 47+20, 44+3; slice 5: 42+19, 42+3; slice 4: 39+19, 42+3; slice 3: 36+17, 39+3; slice 2: 25/92, 29/86)
(`reports/planner-coverage.md`), so neither deck runs yet.

| # | Approximation | Where | Direction | Size | Removal |
|---|---|---|---|---|---|
| P1 | Passive opponents: they untap and resolve beginning-of-step triggers, and that is all. No libraries, draws, lands, spells or blocks. Same as the old passive goldfish (#1–#3) except that opponents have no libraries (the old runtime gave them libraries only for Etali; Etali is unsupported in the planner) | `Planner::opponent_turns`, `combat` | **faster** | same as old #1 | versus profiles on the planner (later slice) |
| P2 | Instants and sorceries: since slice 3 the planner casts those with one spell ability, no own cost, no targets, no X / Phyrexian / alternative cost and only answered resolutions (Rampant Growth, Farseek, Nature's Lore, Three Visits, ...), at sorcery timing in its own main phase (instants are never held for an opponent's turn; exact against passive opponents). Every other instant/sorcery is *unsupported* (fail closed, named reason) or held (P10), never silently skipped | `coverage::spell_cast_gap`, `Planner::cast_with_plan` | instants at sorcery speed: ~0 vs passive opponents | blocks Bello 5 cards (Finale of Devastation, Gamble, Jeska's Will, Reckless Handling, Tibalt's Trickery), Baylen 16 | targets, modes, X and alternative costs in the planner |
| P3 | Cast order: mana producers first (cheapest first; since slice 3 a spell that searches a land onto the battlefield counts as a producer), then the commander, then the rest by highest mana value. The first spell the mana solver can pay is cast. No sequencing lookahead beyond that | `Planner::cast_next` | ± (slower than perfect) | unmeasured | rollout/lookahead policy |
| P4 | Search choice: land searches take the best `land_score` against the colour demand. Other searches take the highest mana value. Ties go by registration order (the hidden library order is never read) | `Planner::search_choice` | ± | unmeasured | value model per deck |
| P5 | Attacks: every creature with positive power attacks, except mana creatures when the attack is not lethal. Defenders are assigned largest attacker first to the living opponent with the least unassigned life | `Planner::combat` | ± (exact versus passive opponents except the mana-creature hold) | small | lethal/next-turn lookahead |
| P6 | Cleanup discard to 7 is a direct `move_card` to the graveyard: no discard event, and the hand size is fixed at 7 (no-max-hand-size statics are ignored). Exact today because no supported card has a discard trigger or a hand-size static (such triggers are not in `trigger_driven`, so they fail closed). The missing static must be added to coverage before a deck with one runs | `Planner::cleanup` | exact today; would be wrong for hand-size statics | 0 | engine discard action + hand-size query |
| P7 | Land choice: the hand land with the best `land_score` against the colour demand of hand + commander. A modal double-faced land offers each land face, scored separately (slice 6) Tapped-land choice: a land with "tapped unless you pay life" is played untapped only if that raises the best castable mana value this turn (a one-ply engine lookahead on a cloned state) | `Planner::play_land`, `entry_pays` | ± (slower: ignores next-turn value) | small | multi-turn lookahead |
| P8 | Additional combat phases (`additional_combat_main_pairs > 0`) are not driven, so the game errors (fail closed). Aggravated Assault is already refused by coverage | `Planner::own_turn` | n/a | 0 | extra combat loop |
| P9 | **Removed in slice 3.** Fetch lands whose filter names only land subtypes (Arid Mesa, Bloodstained Mire, Misty Rainforest, Scalding Tarn, Verdant Catacombs, Windswept Heath, Wooded Foothills) were refused; `coverage::is_land_search` now accepts a filter of land subtypes only (land types appear only on lands, CR 205.3i). The engine resolves the search; the planner only picks the card (P4) | `coverage::is_land_search` | n/a | 0 | done |
| P10 | Held interaction (old runtime #6, same list): Abrade, Beast Within, Chaos Warp, Krosan Grip, Deflecting Swat, Force of Vigor, Untimely Malfunction, Heroic Intervention, Vandalblast, Subterranean Tremors are never cast. Triggers whose event cannot occur against passive opponents are held (slice 3: Burgeoning, opponents play no lands; slice 4: Coveted Jewel #2, unblocked opponent attacks; Cosmic Cube #0 and Tyrranax Rex #2, opponent targeting). If the engine ever raised one, its unanswered resolution would still fail closed. Exact against passive opponents (no legal useful target, P1) | `coverage::HELD_BY_POLICY` | **slower**, ~0 in goldfish | same as old #6 | versus profiles on the planner (goal 5) |
| P11 | Unused optional activations (old runtime #10, same list minus the Forge and the Ring, which stay unsupported until driven): Horizon of Progress #1/#2, Command Beacon #1, Hanweir Battlements #2 (meld; slice 5), Belbe's Portal #1, Trumpeting Carnosaur #2, Fanatic of Rhonas #2, Boseiju #1, Sokenzan #1 | `coverage::HELD_BY_POLICY` | **slower** (each optional, so legal) | small each, as old #10 | per-card activation policies |
| P12 | Triggers raised while the planner pays for a spell (slice 4: City of Brass `PermanentTapped`, Forsaken Monument `YouTapPermanentForColorlessMana`) resolve before the spell is cast, because `cast_with_plan` empties the stack between the mana activations and the cast. By the rules they would go on the stack above the spell. Damage to self and extra mana are the same either way, so this is exact for the goldfish except that Forsaken Monument's extra {C} is not in the mana solver's plan (it floats, and is lost if unused) | `Planner::cast_with_plan`, `mana::solve` | **slower** (Monument mana unplanned) | small (1 card) | plan triggered mana abilities in `mana::options` |
| P13 | Idle-mana tutors (slice 5, ported from the old runtime's policies): Ring of Three Wishes, Inventors' Fair and Moonsilver Key are activated only once the main phase can cast nothing more, paid by sources other than the activating permanent. Ring: the castable matching card with the highest mana value. Fair: a castable artifact with mana value at most the other permanents' plain {T} mana. Key: a basic land if a land play is left and the hand has none, else a castable mana artifact within that budget (Forsaken Monument ranked just above 6), else a basic if the hand has no land. One activation per main-phase pass; ties go to the lowest card id (hidden order never read) | `activations::tutor_target`, `Planner::activate_idle_tutor` | ± (greedy; same choices as the old runtime) | unmeasured | value-based tutor choice |
| P14 | Modal self-entry triggers (slice 6, old runtime #17): the planner queues the first untargeted mode whose effects resolve without an answer (The Mightstone and Weakstone: draw two, never the exile mode, which needs a target the passive opponents lack). Modal triggers on other events fail closed (Warren Warleader) | `coverage::modal_entry_mode`, `modal_entry_choice` | ± (draw two is the old choice) | small (1 card) | value-based mode choice |
| P15 | Commune with Dinosaurs (slice 6, old runtime `cast_last_resort_spell`): cast only when nothing else can be cast or activated, never counted as castable by the tutors. Pick: a land if the hand has none, else the castable Dinosaur with the highest mana value (ties: nearest the top), else the other kind; the rest go to the bottom in the order looked at | `Planner::cast_last_resort`, `look_pick_choice` | **slower** (cast late) | small (1 card) | value-based sequencing |
| P16 | Aura ramp (slice 6, old runtime `aura_land_target` / `choose_utopia_color`): Wild Growth / Utopia Sprawl enchant a land the planner controls (a Forest for Sprawl), preferring an untapped plain-{T} land, then the most plain {T} mana; Sprawl's colour is the hand + commander demand leader (ties G, R, W, U, B). The Aura is not cast without a legal land. The engine adds the mana when the land taps (no stack, CR 605.1b), so the mana solver sees it | `Planner::aura_land_target`, `utopia_color` | ± (greedy colour) | small (2 cards) | multi-turn colour demand |
| P17 | Nevinyrral's Disk held (slice 6, old runtime #16): its wipe is used only when it destroys more opposing permanents than own ones, and passive opponents have none (P1) | `coverage::HELD_BY_POLICY` | ~0 in goldfish | 1 card | versus profiles on the planner (goal 5) |
| P18 | Policy activations (slice 7, old runtime `activate_next_ability` / `choose_costed_activation`), tried in battlefield and ability order once nothing more can be cast, in the same pass as the tutors (P13). Voltaic Key: untaps the own tapped permanent without activated abilities that makes the most plain {T} mana above the Key's cost, only while a cast candidate is waiting for mana. Quicksilver Amulet: puts the castable creature card in hand with the highest mana value that the mana sources can't pay for now. Trading Post: discard-for-life only postcombat with more than seven cards in hand; Goat for life only while life stays above 10 and no other Post mode would activate; return only a castable artifact card (highest mana value); draw only with an expendable token to sacrifice. Hammer of Purphoros: Golem for a land only if more than max(6, largest pending cost) lands stay (tapped first, then basic). Sacrifices and discards are chosen before paying and excluded from the mana plan | `activations::policy_kind`, `policy_choice`, `costed_choice`, `spare_land`, `expendable_token` | ± (greedy; same choices as the old runtime) | unmeasured | value-based activation policy |
| P19 | Random-discard tutors (slice 8, old runtime `random_spells::cast_random_tutor`): Gamble / Reckless Handling are cast only once nothing else can be cast, for the library card with the greatest positive expected hand-value gain (exact enumeration over the actual hand; castable lands count 2 for the next two land drops, castable cards their mana value, everything else 0) that is castable with the mana left; no positive pick: not cast, except Reckless Handling with an empty hand when an artifact's damage defeats an opponent. Before combat the mana may not come from a would-be attacker. The random discard is a keyed draw on `RngStream::RandomDiscard`, the engine discards it (`resolve_top_with_random_discard`) | `random::cast_random_tutor`, `random_tutor_pick`, `resolve_random_tutor` | ± (greedy hand value) | small (2 cards) | value-based tutor targets |
| P20 | Finale of Devastation (slice 9, old runtime `cast_finale`): pump mode precombat before `cast_next` (largest X ≥ 10 paid without tapping any creature, kept only if projected lethal: attack-capable power ≥ summed opponent life, else rolled back); tutor mode after the random tutors (precombat no would-be attacker taps; largest payable X if it reaches 10, else X = mana value of the best creature that X reaches: haste precombat, then power, then mana value; ties library first, then card id). The X choice reads which creature cards remain in library/graveyard (decklist knowledge, never order). The old runtime's tutor affordability rule ("Finale counts as castable at X = 0" for the tutors) is not ported: the planner's tutors don't count Finale as castable (slower, tiny) | `finale::cast_finale`, `finale_creature`, `finale_choice` | ± | small (1 card) | value-based X |
| P21 | Discover (slice 10, old runtime `resolve_discover`): the hit is cast free if it is a permanent the planner casts (no `{X}`, no Aura, no other face), else put into the hand; the rest go to the bottom in a keyed random order (`RngStream::BottomOrder`). Engine limit (fail closed, not an approximation): a nonland two-faced card exiled by Discover (Etali, Monster Manual) stops the game with `UnsupportedRandomSpellShape` — reached only once those cards are supported | `discover::discover_choice` | ± (free-cast always taken) | small (1 card) | engine: front-face mana value for two-faced cards in exile (CR 712.8a, 715.4), XMage-verified |
| P22 | `{X}` token makers (slice 11, new policy, no old counterpart): Awaken the Woods, Secure the Wastes, Grand Crescendo, March of the Multitudes, Springleaf Parade, Farmer Cotton, Jacked Rabbit are cast only after every other cast (incl. Finale tutor), in either main phase, the card with the largest payable X (≥ 1; ties hand order). Precombat neither mana nor convoke may come from a would-be attacker. Convoke taps own untapped creatures without mana abilities (lowest power, then card id) and pays generic only — never a coloured symbol (slower, small); Secure the Wastes is cast at sorcery timing in the planner's main phase, never at instant speed (end of an opponent's turn would be better: slower, small) | `xtokens::cast_x_token_card`, `convoke_creatures` | **slower** (convoke generic only, instant at sorcery speed, no end-of-turn X) | unmeasured | value-based X timing; coloured convoke |
| P23 | Chord of Calling (slice 12, new policy): in the Finale tutor slot, X = mana value of the best library creature the largest payable X reaches (same ranking as P20), convoke as P22, cast at sorcery timing in the planner's main phase | `finale::cast_chord` | **slower** (no instant-speed use) | small (1 card) | instant-speed policy |
| P24 | Tap-tokens abilities (slice 13, new policy: Baylen, the Haymaker). Spare tokens: own untapped tokens matching the filter without their own mana ability, precombat none that could attack; noncreature first, then lowest power, then card id. Mana ability: one solver group per disjoint chunk of spare tokens, penalty of a tapped creature per creature token (used after other sources). Pump: precombat only, while Baylen could attack. Draw: whenever the activation pass is reached with enough spare tokens. Convoke never taps a token a Baylen mana option would tap | `tokens::spare_tokens`, `activate_tap_tokens`, `mana::options` | ± (greedy) | unmeasured | value-based token allocation |

Engine additions used by the planner (verified-engine API, slice 2): commander casting from
the command zone with tax (`CastOrigin::Command`, `Event::CastFromCommandZone`, CR 903.8),
`casting_cost_for` (read-only cost query), `empty_mana_pools` (CR 500.4) and
`check_player_losses` (CR 704.5a–c). One rules limit: CR 800.4a (a departed player's objects
leave the game) is not modelled, which is irrelevant while the opponents have no objects (P1).
