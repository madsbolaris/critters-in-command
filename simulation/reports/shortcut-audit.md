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
silently skipped. Coverage at slice 34: Bello 65/92 supported + 27 held, Baylen 69/86 + 17 held, both full (slice 32: Bello 65+27, Baylen 63+17, 6 unsupported; slices 14-27: 64+24, 62+11; slice 7: 51+20, 44+3; slice 6: 47+20, 44+3; slice 5: 42+19, 42+3; slice 4: 39+19, 42+3; slice 3: 36+17, 39+3; slice 2: 25/92, 29/86)
(`reports/planner-coverage.md`): both decks run on the planner.

| # | Approximation | Where | Direction | Size | Removal |
|---|---|---|---|---|---|
| P1 | Passive opponents: they untap and resolve beginning-of-step triggers, and that is all (since slice 18 the planner itself may act at instant speed after each opponent's upkeep: Forge exile P31, Ring draw P30). No libraries, draws, lands, spells or blocks. Same as the old passive goldfish (#1–#3) except that opponents have no libraries (the old runtime gave them libraries only for Etali; the planner's Etali exiles only from its own library, P42) | `Planner::opponent_turns`, `combat` | **faster** | same as old #1 | versus profiles on the planner (later slice) |
| P2 | Instants and sorceries: since slice 3 the planner casts those with one spell ability, no own cost, no targets, no X / Phyrexian / alternative cost and only answered resolutions (Rampant Growth, Farseek, Nature's Lore, Three Visits, ...), at sorcery timing in its own main phase (instants are never held for an opponent's turn; exact against passive opponents). Every other instant/sorcery is *unsupported* (fail closed, named reason) or held (P10), never silently skipped | `coverage::spell_cast_gap`, `Planner::cast_with_plan` | instants at sorcery speed: ~0 vs passive opponents | blocks Bello 5 cards (Finale of Devastation, Gamble, Jeska's Will, Reckless Handling, Tibalt's Trickery), Baylen 16 | targets, modes, X and alternative costs in the planner |
| P3 | Cast order (slice 36: the old runtime's A/B-tested order, `planner/cast_order.rs`): when the commander is affordable it is cast first unless a before-commander card (Thran Dynamo, Blinkmoth Urn, Coveted Jewel, Bonehoard Dracosaur) is affordable; otherwise engine-first cards (Immortal Sun, Forsaken Monument, Cosmic Cube, Blinkmoth Urn, Mole Module, Stone Calendar, Etali), then ramp (sorceries, Aura ramp, mana-ability permanents), then highest mana value; Ghalta just before Etali; Rings of Brighthearth never cast. The first spell the mana solver can pay is cast. No lookahead. The named lists are Bello-tuned; Baylen runs the same order (its cards are simply ranked by ramp/mana value). `CIC_PLANNER_CAST=generic` restores the slice 2-35 order for A/B only | `Planner::cast_next`, `cast_order::cast_priority` | ± (slower than perfect) | measured: Bello 40 paired seeds, slice-35 order +1.18 turns vs old runtime, ported order (with P7/P4 port) +0.375 | rollout/lookahead policy |
| P4 | Search choice: land searches (slice 36, old `choose_search_card`) rank enters untapped, makes any colour, colour symbols the castable hand + commander need, number of colours; the old runtime also skipped colours floating in the pool, the planner ignores floating mana (searches resolve with an empty pool except after a mana ability's trigger). Other searches take the highest mana value. Ties go by registration order (hidden library order never read). `CIC_PLANNER_LAND=generic` restores slice 2-35 `land_score` for A/B | `Planner::search_choice`, `land_policy::ported_search_key` | ± | small (floating-mana difference only) | value model per deck |
| P5 | Attacks: every creature with positive power attacks, except printed creatures with a mana ability (Birds of Paradise, Fanatic of Rhonas) when the attack is not lethal. Since slice 36 a permanent that is a creature only by an effect (Bello's animated 4/4 mana rocks, which have a mana ability) always attacks, as in the old runtime (before, the hold kept them home: fewer attackers and fewer Bello combat draws). Defenders: P57 (since slice 41; before, largest attacker first to the living opponent with the least unassigned life). The old runtime also attacked with 0-power creatures (no damage; no supported card has an attack trigger that counts them except Warren Warleader P49) | `Planner::combat` | ± (exact versus passive opponents except the mana-creature hold) | small | lethal/next-turn lookahead |
| P6 | Cleanup discard to 7 is a direct `move_card` to the graveyard: no discard event, and the hand size is fixed at 7 (no-max-hand-size statics are ignored). Exact today because no supported card has a discard trigger or a hand-size static (such triggers are not in `trigger_driven`, so they fail closed). The missing static must be added to coverage before a deck with one runs | `Planner::cleanup` | exact today; would be wrong for hand-size statics | 0 | engine discard action + hand-size query |
| P7 | Land choice (slice 36, old `best_land_drop`, `planner/land_policy.rs`): an exile-playable land first; else rank hand lands (each MDFC land face) by enters untapped now (engine clone probe; pay-life lands pay while life > 0, `EntryChoice::ConserveLife`, as the old runtime), a first Forest while no Forest is controlled and Utopia Sprawl is in hand/library, new colour symbols for castable hand + commander, number of colours; Urza's Saga first; fetch lands count colours they can find now (library contents, never order). Ties keep hand order. `CIC_PLANNER_LAND=generic` restores the slice 2-35 `land_score` + one-ply `entry_pays` for A/B | `Planner::play_land`, `land_policy::ported_land_drop` | ± (slower: ignores next-turn value) | small | multi-turn lookahead |
| P7a | Mana for spells before combat (slice 36, old runtime `plan_mana_sources`): a creature that could still attack this turn carries a penalty above any plan without it, so it pays only when nothing else can; when the creatures that could attack are lethal now (total power against the living opponents' total life, opponents never block), none of them is tapped to pay for a spell (`Planner::spend_groups`, ported cast order only). Tap-tokens costs keep their own spare-token rule (P24) | `mana::probe`, `Planner::spend_groups` | ± (greedy: a needed attacker is still tapped when not lethal) | small | lookahead on attack value |
| P8 | Additional combat phases: **removed in slice 20** — each pending combat-and-main pair is played (P32) | `Planner::own_turn` | n/a | 0 | – |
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
| P21 | Discover (slice 10, old runtime `resolve_discover`): the hit is cast free if it is a permanent the planner casts (no `{X}`, no Aura, no other face), else put into the hand; the rest go to the bottom in a keyed random order (`RngStream::BottomOrder`). Since slice 27 the engine uses a two-faced card's front-face mana value outside the stack (CR 712.8a, 715.4, XMage `getManaValue`); a two-faced hit goes to the hand (casting it would fail closed) | `discover::discover_choice` | ± (free-cast always taken; a two-faced hit never cast: slower, tiny) | small (1 card) | face choice for a free cast |
| P22 | `{X}` token makers (slice 11, new policy, no old counterpart): Awaken the Woods, Secure the Wastes, Grand Crescendo, March of the Multitudes, Springleaf Parade, Farmer Cotton, Jacked Rabbit are cast only after every other cast (incl. Finale tutor), in either main phase, the card with the largest payable X (≥ 1; ties hand order). Precombat neither mana nor convoke may come from a would-be attacker. Convoke taps own untapped creatures without mana abilities (lowest power, then card id) and pays generic only — never a coloured symbol (slower, small); Secure the Wastes is cast at sorcery timing in the planner's main phase, never at instant speed (end of an opponent's turn would be better: slower, small) | `xtokens::cast_x_token_card`, `convoke_creatures` | **slower** (convoke generic only, instant at sorcery speed, no end-of-turn X) | unmeasured | value-based X timing; coloured convoke |
| P23 | Chord of Calling (slice 12, new policy): in the Finale tutor slot, X = mana value of the best library creature the largest payable X reaches (same ranking as P20), convoke as P22, cast at sorcery timing in the planner's main phase | `finale::cast_chord` | **slower** (no instant-speed use) | small (1 card) | instant-speed policy |
| P24 | Tap-tokens abilities (slice 13, new policy: Baylen, the Haymaker; **revised by the Baylen oracle audit, Dec 31, 2026**, `reports/baylen-oracle-audit.md`). Spare tokens: own untapped tokens matching the filter without their own mana ability, precombat none that could attack — **except for a draw, which may tap would-be attackers (lowest power first) unless the attack already kills every living opponent, double strike counted twice (`draw-guard`, critic round 2, Jan 1, 2027; `attack_damage_kills_all`)**; noncreature first, then lowest power, then card id. Mana ability: one solver group per disjoint chunk of spare tokens, penalty of a tapped creature per creature token (used after other sources). Pump: precombat only, while Baylen could attack, **and only when the three counters make the attack kill every living opponent under the planner's per-opponent defender assignment (`tokens::pump_allowed`, `attack_kills_all`)**. Draw: whenever the activation pass is reached with enough spare tokens. Convoke never taps a token a Baylen mana option would tap. **Goldfish only:** head-to-head seats keep the slice-13 rule (`duel::play` pins `TokensPolicy::P24`, D5). `CIC_PLANNER_TOKENS=p24` restores the slice-13 rule (Baylen 1..2000 hash 00325caa on the engine with the pump fix; slice 43's 0d4904a4 was measured with the pump's counters lost, see the report's §0) | `tokens::spare_tokens`, `activate_tap_tokens`, `tap_tokens_once`, `attack_kills_all`, `attack_damage_kills_all`, `mana::options`, `duel::play` | ± (greedy; one-step rules, no lookahead) | slice-13 rule (working pump) cost **+0.24 turns** (paired, fresh seeds 401..2400: adopted −0.244 ± 0.024, t −10.0, of which the draw guard −0.016 ± 0.003, t −5.2; see report §4, §4a). Adopted default, Baylen 9,999: 9.6934 / 9 / 13 (paired n = 9,998, seed 7729 missing from the slice-43 log: slice 43 10.0301, −0.337 ± 0.010; slice 43's 9,999 headline is 10.0300; 3 fail closed, P59; no hash, report §5) | value-based token allocation (draw vs attack vs mana with lookahead) |
| P25 | Scry 1 (slice 14, new policy: Valley Questcaller): the top card goes to the bottom only if the planner values it 0 (`card_value`: a land is worth 2 while the hand holds fewer than 2 other lands, else 0; a card the planner casts its mana value + 1; anything else 0). The player looks at that card, so reading it is legal | `choices::scry_to_bottom`, `card_value` | ± (greedy one-card value) | small (1 card) | value-based look-ahead |
| P26 | Sylvan Library (slice 14, new policy): always draws the two extra cards; of the cards drawn this turn the two with the lowest value (`card_value`, ties the later drawn) are the chosen ones; each is kept for 4 life only if its value is positive and life stays at least 20, else it goes back on top (the higher-value one on top) | `choices::sylvan_choice` | ± (greedy, fixed life floor) | unmeasured | value-based life/card trade |
| P27 | Reviewed no-choice effects (slice 15): Second Harvest, Craterhoof Behemoth, Hare Apparent, offspring copies (Warren Warleader), Raise the Past, Vaultborn Tyrant's and Enduring Vitality's dies triggers, The One Ring's protection and burden loss resolve with `resolve_top` (the engine leaves no controller answer; an entering creature that needs an entry choice fails closed). Cast guards (new policy): Second Harvest waits for 2 own tokens, Raise the Past for 1 qualifying creature card in the graveyard. Removal and protection with only own targets against passive opponents (Path to Exile, Swords to Plowshares, Generous Gift, Clever Concealment, Eiganjo's channel) are held like P10 (exact); Horizon Canopy's sacrifice-to-draw is held like P11 (**slower**, small) | `effects::resolution_choice`, `spell_worth_casting`, `coverage::HELD_BY_POLICY` | ± (holds exact vs passive opponents; cast guards greedy) | small | value-based timing for token copies |
| P28 | Ghalta, Stampede Tyrant (slice 16): its "put any number of creature cards from your hand" puts every creature card in hand the planner casts | `Planner::search_choice` | ± (always all; never holds a creature back) | small (1 card) | – |
| P29 | Play from exile (slice 17, old runtime `playable_cards`): exiled cards the planner may play this turn (Jeska's Will, Bonehoard Dracosaur) are land and cast candidates like hand cards, first on ties (the permission ends this turn). An exiled instant or sorcery is not cast: the engine fails closed on spells from exile (**slower**, small). Jeska's Will is a last-resort spell (before Commune, old runtime `cast_last_resort_spell`) with only its exile mode (passive opponents hold no cards, so the mana mode adds nothing; exact). Engine addition: `cast_jeskas_will_paying_mana` (pays the cost like `cast_spell_paying_mana`, then the verified `cast_jeskas_will`) | `Planner::exile_playable`, `cast_candidates`, `play_land`, `cast_last_resort` | **slower** (exiled spells not cast) | small (2 cards) | engine: cast instants/sorceries from exile |
| P30 | The One Ring (slice 18, old runtime `forge_ring::activate_ring_draw`): draws only in the opponents' turns after their upkeep (a new planner window, `opponent_window`; P1 otherwise unchanged), while the projected burden loss over 3 upkeeps leaves more than 10 life and the library keeps 5 + one card per own nonland permanent after the draw | `ring::opponent_window` | ± (old runtime's measured policy) | small (1 card) | multi-turn life/card trade |
| P31 | Mystic Forge (slice 19, old runtime `forge_ring`): with a Forge the planner reads its top card; a top card that is a castable artifact/colorless permanent is a cast candidate (first on ties); a top instant or sorcery is not cast (engine fails closed: **slower**, tiny). The `{T}, pay 1 life` exile is used only on a dead top card (never played, or a land with 2 lands in hand), not by a Forge that could attack now, with more than 10 life after paying; first in each own main phase step and in the opponents' turns | `forge::forge_candidate`, `activate_forge_exile` | ± | small (1 card) | – |
| P32 | Aggravated Assault (slice 20, old runtime `activate_aggravated_assault`): once per main phase, only postcombat (regular or additional), before that phase's casts, kept only if a creature could attack with positive power afterwards (engine clone). Each pending additional combat-and-main pair is played (combat, then a postcombat main phase); P8's fail-closed bail is replaced by this loop. Rings of Brighthearth copies are not driven (Rings stays unsupported) | `assault::activate_assault`, `Planner::own_turn` | ± (single-turn greedy, as old #16) | small (1 card) | – |
| P33 | Hanweir Battlements haste (slice 21, old runtime `activate_hanweir_haste_for_lethal`): precombat, only when it makes this turn's attack lethal (engine clone: pay, grant haste to the strongest creature that can't attack, keep only if attacking power reaches the opponents' summed life) | `haste::activate_haste_for_lethal` | ± (lethal only, as old #16) | tiny (1 card) | – |
| P34 | Urza's Saga (slice 22, old runtime `etali_saga` Saga half): lore counters and chapters are the engine's (`begin_step(BeginningOfFirstMain)`). Chapter III takes, since slice 40, the old runtime's key (`resolve_saga_search`): renewable {T} mana per activation, then no sacrifice-for-mana ability, then mana value (Sol Ring, then Voltaic Key, then Lotus Petal; slices 22-39 put any mana ability first and took Lotus Petal over Voltaic Key, Bello seed 145; `CIC_PLANNER_SAGA=generic` restores that for A/B). Constructs (and any `<mana>, {T}: create a token` ability) are made only postcombat from leftover mana, as the last main-phase step. The old runtime's Construct in response to chapter III is not ported | `saga::saga_search_choice`, `activate_token_maker` | **slower** (no chapter III response) | tiny | respond to chapter III |
| P35 | Equip (slice 23, old runtime `activate_equip`, Conqueror's Flail): an unattached Equipment onto the own printed creature with the lowest card id (precombat one that can attack now), mana precombat not from would-be attackers | `equip::activate_equip` | ± | small (1 card) | value-based target |
| P36 | Cosmic Cube's attack trigger (slice 24, old runtime `resolve_cosmic_cube_trigger`): casts the looked-at free-castable permanent with the highest mana value the engine accepts (≤ greatest attacking power), ties nearest the top; keyed random bottom order | `cube::resolve_cube` | ± | small (1 card) | – |
| P37 | Rings of Brighthearth (slice 25, old runtime `brighthearth_rings`): pays {2} only to copy a library search or Aggravated Assault; the mana is activated without resolving the stack, and a mana activation that would add a trigger declines the copy | `rings::resolve_rings` | ± (same as old; decline on mana triggers: slower, tiny) | small (1 card) | value-based copy choice |
| P38 | Modal instants/sorceries (slice 26, new policy: Cabaretti Charm, Pawpatch Formation): only untargeted answered modes; a pump-only mode precombat only when it makes the attack lethal, otherwise the first other answered mode; none: not cast | `modal::answered_modes`, `modal_mode` | ± (targeted modes never chosen: exact vs passive opponents) | small (2 cards) | – |
| P39 | Adventure halves never cast (slice 27, old runtime #11): Monster Manual, Pollen-Shield Hare cast only their main face | `coverage::HELD_BY_POLICY` | **slower** | tiny | adventure casting policy |
| P40 | Mole Module (slice 28, old runtime `resolve_mole_module_trigger`): of the milled cards, the permanent card with the highest mana value (ties: the first milled) goes onto the battlefield; Coercive Portal never (P43). Crew is never used (with Bello the Module is already a creature on the planner's turns) | `Planner::search_choice`, `coverage::HELD_BY_POLICY` | ± (no crew without Bello: **slower**, tiny) | small (1 card) | crew policy |
| P41 | Tibalt's Trickery flip (slice 29, old runtime `random_spells::cast_trickery_flip`): once nothing else uses the mana, cast the cheapest held fodder spell (first mode/target the engine accepts), then Trickery on it; random 1-3 on `RngStream::RandomNumber`; the hit is cast free if the planner casts that permanent, else declined; keyed random bottom order. Never held up as a counterspell (P1). Payment (slice 41): Trickery's mana sources are reserved first, the fodder is paid from the others and cast, then Trickery's mana is made with the fodder still on the stack (one combined pool is the fallback). Before slice 41 both costs went into one pool and the engine's fixed generic order (W, U, B, R, G, C) could spend Trickery's {R} on the fodder's {1}, so with mixed colours the flip silently never happened (Bello seed 578). A mana ability that would put a trigger above the fodder rolls the split back | `trickery::cast_trickery_flip`, `resolve_trickery` | ± (same as old #7) | small (1 card) | – |
| P42 | Etali, Primal Conqueror (slice 30, old runtime #8): casts every exiled nonland hit the planner free-casts. Passive opponents have no libraries (P1), so only the planner's own library is exiled from (the old runtime exiled from pinned opponent decklists): **slower**. The `{9}{G/P}` transform is never used (old runtime used it for lethal): **slower**. Engine: an exiled two-faced card no longer fails closed (front-face types, CR 712.8a/715.4); casting one does | `Planner::etali_cast`, `coverage::HELD_BY_POLICY` | **slower** | measured in the Bello before/after (old runtime #8 measured Etali + Saga at -0.07 mean) | opponent libraries; transform policy |
| P43 | Coercive Portal is never cast, put or free-cast (slice 31; old runtime #12 never put/free-cast it and cast it late only when its predictor expected homage): its upkeep vote needs the opponents' votes | `coverage::NEVER_CAST`, `castable_permanent` | **slower** (small) | small | opponent vote predictor on the planner |
| P44 | Baylen held cards (slice 29): Aura Shards never cast (its only targets would be own permanents vs passive opponents: exact); mana abilities with a mana cost (filter lands, Nykthos, Three Tree City, Wooded Bastion) never used, the plain {T} ones are; Crop Rotation never cast. Baylen's pump trample (`GrantKeywordToSource`) is classified as a no-choice effect | `coverage::HELD_BY_POLICY`, `effects::resolution_choice` | costed mana / Crop Rotation: **slower** | small | costed mana abilities in the mana solver |
| P45 | Simultaneous combat-damage triggers of one attacker (slice 33): Bello's granted draw resolves before the attacker's own trigger (Mole Module's mill-then-put), the old runtime's order | `Planner::combat`, `engine::CombatTriggerOrder` | ± (draw-then-mill vs mill-then-draw: same distribution of seen cards, tiny) | tiny (1 card) | value-based order |
| P46 | "As this enters, choose a creature type" (Belbe's Portal, slice 33): the commander's first creature type (Bello: Raccoon) is kept queued. The Portal's activation is held (P10), so the type is never used | `Planner::type_answer`, `resolve_stack` | exact (the type is never read) | – | value-based type if the activation is used |
| P47 | A policy activation's pre-chosen tutor pick (slice 33 fix): it answers only the first search it is still legal for, then is cleared. Before, it stayed set for the whole stack and was offered to other searches (a Rings copy, Ghalta's put) and refused by the engine. A search that matches nothing is made and finds nothing (CR 701.19b) instead of being declined | `Planner::search_choice`, `forced_pick_legal` | ± (a Rings copy of a tutor takes the pick, the original falls back to the highest-mana-value policy) | tiny | – |
| P48 | Targeted triggers with one own-permanent target (Harvestrite Host's +1/+0, Caretaker's Talent level 2's token copy; slice 34): the engine takes the first legal permanent in the planner's standing ranking (`GameState::trigger_target_ranking`), refreshed before every resolution and attack: creatures that can still attack this turn, then highest power, then object id; permanents newer than the ranking by object id. An empty queue with no ranking still fails closed | `baylen::refresh_trigger_ranking`, `engine::resolve_targeted_trigger` | ± (greedy: pumps the best attacker, copies whatever ranks first among tokens) | small | value-based target per trigger |
| P49 | Warren Warleader's "whenever you attack" mode: +1/+1 to attackers with `WARLEADER_PUMP_MINIMUM` or more attackers, otherwise a 1/1 Rabbit tapped and attacking. Same mode for every copy of the trigger | `baylen::queue_attack_modes`, `Planner::combat` | ± (ignores the token's later value) | small | lookahead on token value |
| P50 | Skullclamp: equipped only to a creature token of toughness 1 (it dies, draw two), never as a pump; precombat only to a token that cannot attack this turn; repeated while `{1}` is payable from idle mana | `baylen::activate_clamp` | ± (never clamps a non-token or a token that could attack precombat) | small | value model for clamp targets |
| P51 | Class level-ups (Caretaker's Talent): each level is bought as soon as its mana is payable once nothing more is cast (precombat without an attacker's mana) | `baylen::activate_level_up` | ± (may spend mana a later spell wanted) | small | sequencing lookahead |
| P52 | Halo Fountain: postcombat main only, the best affordable ability (win > draw two > token); the untapped creatures are tapped own creatures with a mana ability first, then lowest card id | `baylen::activate_fountain` | ± (never used precombat or at instant speed) | small | timing lookahead |
| P53 | For the Common Good: cast like the X token makers (P-xtokens), largest payable X (≥1), copying the planner's highest-power creature token (ties: lowest id) | `baylen::cast_common_good` | ± (no hold for a larger X) | small | X/target lookahead |
| P54 | Lethal first (slice 38): in a goldfish game's precombat main phase, once the creatures that could attack have at least the living opponents' total life in power, the planner stops casting and attacks (postcombat casts still happen). Found on Bello seeds 452/755/1018/1144/1166, which decked by casting draw-trigger creatures (Garruk's Uprising, Vaultborn Tyrant) precombat with lethal already on board. Off in head-to-head (D5) | `Planner::lethal_first`, `main_phase` | **faster** (never slower: the attack is lethal against passive opponents, P1) | 5 of the first 1300 Bello seeds | – |
| P55 | Burgeoning is never cast (slice 38, the old runtime's `is_held_land_trigger_overload_card`): its only trigger needs an opponent to play a land, which passive opponents never do (exact); casting it only spent {G} and, on turn 1 before Exploration, the extra land drop | `coverage::NEVER_CAST`, `coverage::HELD_BY_POLICY` | exact vs passive opponents (the old planner cast was **slower**) | small | – (head-to-head: Baylen never plays a land in Bello's turn either) |
| P56 | Untapped ramp before the commander (slice 40): when the commander is affordable, a land-search sorcery in hand (Three Visits, Nature's Lore, Farseek, Rampant Growth) is cast first if the commander is still affordable after it resolves (engine probe on the real state; the cast is rolled back otherwise). The old runtime reached this line only through a gap in its greedy mana planner (Bello seed 18, turn 2: Stomping Ground tapped for {R} left no {G} for Bello, so Three Visits went first and its untapped Taiga paid for Bello). Weakly dominant: the commander is still cast this turn, plus the land. `CIC_PLANNER_CAST=commander-first` restores the slice 36-39 order (A/B) | `Planner::ramp_before_commander`, `cast_order::land_search_sorcery` | **faster** than slices 36-39; exact under the rules (a legal cast order) | see slice 40 A/B | – |
| P57 | Attack assignment (slice 41, the old runtime's `assign_attack_targets`): opponents from the lowest life up (ties: seat); each one the still-unassigned attackers can kill gets the smallest lethal subset (minimal overkill, the old `minimal_lethal_subset`); the rest attack the lowest-life opponent no subset could kill. Slices 2-40 sent the largest attacker first to the opponent with the least unassigned life, which overkilled (a 10-power attacker on an opponent at 5 while a 4 and a 1 would do) and spent damage the next knockout needed. Not ported: the old poison-attacker pass (an Etali Primal Sickness attacker sent alone to the opponent its poison finishes); the planner assigns every attacker by life. Commander damage (21) is not planned for, as in the old runtime. `CIC_PLANNER_ASSIGN=greedy` restores slices 2-40 (A/B) | `planner::assign::assign_defenders`, `Planner::combat` | exact vs old runtime except the poison pass (**slower** only when a poison attacker would finish an opponent) | see slice 41 A/B | poison-attacker pass |
| P58 | **Fixed in slice 43 (Dec 31, 2026; was a known planner bug found in the slice-41 Bello 9,999 run):** first strike / double strike gained after attackers are declared was not seen. `Planner::combat` read each attacker's first strike / double strike before the declare-attackers triggers resolved. Bello: Cosmic Cube cast Akroma's Memorial for free, every attacker gained first strike, the planner skipped the first-strike damage step, and in the regular step the engine correctly had first strikers deal nothing (CR 510.4), so the whole attack dealt 0 (seed 8956: 146 power vs 18 life, decked on turn 10). Baylen: Jacked Rabbit's attack trigger makes Rabbits, Jetmir, Nexus of Revels then gives double strike (nine or more creatures), and the attackers dealt damage once instead of twice (seed 32 turn 8: 20 instead of 28, same win turn); invisible to the zero-damage scan. Now the flags are read from the attackers' characteristics as combat damage begins (after the triggers and blocks); test `first_strike_granted_by_an_attack_trigger_deals_first_strike_damage` (fails with the refresh disabled) | `Planner::combat` (flags refreshed at the start of the combat damage step) | was **slower** | **measured, slice 43:** Bello 152 signature seeds −0.702 turns vs slice 41 (106 faster, 45 same, 0 slower; seed 8956 now wins), signature 152 → 0; Bello seeds 1..400: 394 identical, the 6 changed are signature seeds; Bello 2,000 −0.0055 (11 faster, 0 slower), 9,999 see goldfish-rebuild.md; Baylen seeds 1..200: same win turn on 200/200, 199 identical (seed 32 metrics only) | done |
| P59 | **Open (runtime limit, found by the Baylen oracle audit, Dec 31, 2026; tracked follow-up):** a Rabbit-entry trigger storm exceeds `Planner::resolve_stack`'s guard (`ACTION_LIMIT`, 500 stack objects per call) and the game fails closed ("stack resolution exceeded 500 objects", the message names the waiting objects, e.g. 398 Harvestrite Host triggers). With Parallel Lives and Anointed Procession out every token maker creates four times its tokens, and the adopted P24 draw policy reaches such boards more often. Raising the guard does not help: each resolution answers choices over the whole, growing board with per-object state clones, so a single such game did not finish in 10 minutes at 20,000. The failed seeds count as non-wins (turn 41) in every Baylen figure and are listed in `reports/baylen-oracle-audit.md` ("Known limitation"); the default 9,999 Baylen benchmark therefore exits 1 with no summary or hash, and its rows are rebuilt from the per-seed checkpoints | `Planner::resolve_stack` (guard), Harvestrite Host trigger resolution | fail closed (never a silent result); **slower** (a won game counts as turn 41) | 3 of 9,999 Baylen seeds (0.03%) under the adopted default | batch identical Rabbit-entry triggers, or resolve them without per-object state clones; then restore the 9,999 hash |

Engine additions used by the planner (verified-engine API, slice 2): commander casting from
the command zone with tax (`CastOrigin::Command`, `Event::CastFromCommandZone`, CR 903.8),
`casting_cost_for` (read-only cost query), `empty_mana_pools` (CR 500.4) and
`check_player_losses` (CR 704.5a–c). One rules limit: CR 800.4a (a departed player's objects
leave the game) is not modelled, which is irrelevant while the opponents have no objects (P1).

Slice 37b engine addition: commander damage (CR 903.10a / 704.5u, `GameState.commander_damage`,
21 from one commander loses at `check_player_losses`). It closes a rules gap against the old
runtime (which had it). It is not an approximation.

### Head-to-head approximations (slice 38, `goldfish/planner/duel.rs`, `cic-sim head-to-head`)

Two compiled decks, each played by its own planner, in one two-player game on the verified
engine (40 life each, the first player skips its first draw, commander damage is lethal at 21,
and the first seat alternates with the seed). Each seat plays its own turns exactly like its
goldfish (P1–P53 apply to it). These rows are the limits that apply only between the seats:

| # | Approximation | Where | Direction | Size | Removal |
|---|---|---|---|---|---|
| D1 | Blocks (defending seat): first, every block where the blocker survives (prefer one that also kills the attacker, then the smallest such blocker). Then, while the unblocked damage is lethal (life, or 21 commander damage), the smallest remaining blocker chumps the largest unblocked attacker. One blocker per attacker. Menace attackers are never blocked. No double blocks, no blocks for trades, and no chump blocks to protect the commander-damage clock below lethal | `duel::blocks` | ± (conservative blocker: fewer trades than a human) | unmeasured | combat search over block assignments |
| D2 | Attack holds (attacking seat, non-lethal attacks only): a creature is held back when one untapped creature of the defender could block it, kill it and survive. Menace attackers are never held. Combat tricks, the defender's other blockers, and the crack-back are ignored | `duel::attack_worthwhile`, `Planner::combat` | ± | counted per game (`attackers_held`) | attack search with crack-back |
| D3 | Combat the engine's blocked damage refuses (first strike, double strike, protection, a granted combat-damage draw on a trampler) fails closed in the engine (`UnsupportedCombat`). The block policy therefore **declines** such blocks, and every declined block is counted (`blocks_declined_unsupported`), never silently skipped. That attacker deals its damage unblocked | `duel::fighter`, `engine::deal_blocked_combat_damage` | **favours the attacker** | counted per game; named in the head-to-head report | first-strike / protection blocked damage in the engine |
| D4 | The non-active seat acts only (a) in its instant-speed window after the active seat's upkeep (the planner's P30/P31 window: Ring draw, Forge exile) and (b) by resolving its own triggers and declaring blocks. It casts no instants and activates nothing else in the other seat's turn. Spells never aim at the other seat: the planner targets only its own objects (Tibalt's Trickery counters its own fodder, whose targets are its own permanents, `trickery.rs`). Cards whose value is interaction (removal, counterspells, opponent-targeted effects) are held by policy (P10) or unsupported in both decks. So the seats interact through combat, blocks and each other's symmetric/global effects only. This is the largest head-to-head limit | `duel::play`, `ring::opponent_window` | ± (both decks are proactive) | unmeasured | interaction policy and priority passes for both seats |
| D5 | Each seat's planner keeps its goldfish policy, which assumes passive opponents: e.g. the P7a "lethal now" test and P3's cast order ignore the opponent's blockers and board, and the lethal check in `combat` counts raw power against life. Exception: Baylen's tap-tokens rules of the Baylen oracle audit (P24 revised: draws with would-be attackers, pump only for lethal) are goldfish-only; head-to-head seats keep the slice-13 P24 rule (`duel::play` pins `TokensPolicy::P24`), because the audit's lethal test ignores blockers and was measured only against passive opponents | `Planner::combat`, `cast_order`, `duel::play` | ± (over-aggressive when blockers exist) | unmeasured | opponent-aware policy |
| D6 | No mulligan interaction: each seat takes its own London mulligan with its goldfish keep policy, seat 0 first, from one seeded generator | `Planner::seat` | exact under the rules (mulligans are simultaneous but independent) | 0 | — |
| D7 | Protection from everything on a player (The One Ring, slice 39): unblocked combat damage to that player is prevented exactly (CR 702.16b/615: no life loss, no combat-damage triggers, lifelink, toxic or commander damage; `Event::DamageToPlayerPrevented`). A **blocked trampler's** excess to a protected player still fails closed in the engine (`damage_player_in_combat`, `UnsupportedCombat`); the game then counts as a failure, never a silent result. The attacking seat's policy does not skip attacks into a protected player (attack triggers still happen) | `engine::deal_unblocked_damage_once`, `damage_player_in_combat` | exact (unblocked); fail closed (trample over a block) | counted in `failures` | trample prevention with blockers |
| D8 | Combat damage in one step is simultaneous (slice 41, CR 510.2): in a head-to-head combat with blocks, each blocked attacker's damage is marked with the creature state-based actions and dies triggers deferred (`deal_blocked_combat_damage_deferring_sba`), every unblocked attacker deals its damage, then `combat_damage_state_based_actions` runs once. Before, the engine ran them after each blocked attacker, so a blocked Bello that died switched off his animated artifacts before their damage (head-to-head seeds 34, 37, 96, 187 failed closed, `IllegalSelection`). Trigger order: every combat-damage trigger is queued before the dies triggers (both are the active seat's or APNAP-ordered by the engine as before). Goldfish games have no blocks and are unchanged | `engine::deal_blocked_combat_damage_deferring_sba`, `combat_damage_state_based_actions`, `Planner::combat` | exact under the rules | 4 of 200 head-to-head games (slice 40) | — |
| D9 | Claim Jumper's repeated search (slice 41): head-to-head only (passive goldfish opponents have no lands, so it cannot fire there, coverage `CANNOT_FIRE`). The first pick is tried alone; if the engine asks for the repeat (an opponent still controls more lands), the second pick is the same land policy over the library without the first card (`Planner::resolve_repeated_search`). Before, the planner failed closed (`RepeatPreviousSearchIf`, 11 of 200 head-to-head games) | `Planner::resolve_repeated_search`, `effects::resolution_choice` | exact (a legal choice; the same policy as any land search) | 11 of 200 head-to-head games (slice 40) | — |
