# Baylen compile: XMage oracle discrepancies (Dec 28, 2026)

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
