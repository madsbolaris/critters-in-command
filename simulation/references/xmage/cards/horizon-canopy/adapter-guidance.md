Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Horizon Canopy is a nonbasic land with NO subtypes and three abilities:
`{T}, Pay 1 life: Add {G}` and `{T}, Pay 1 life: Add {W}` (two separate mana
abilities, NOT a color-choice menu; never call setChoice for them), and
`{1}, {T}, Sacrifice Horizon Canopy: Draw a card.` (a normal activated ability
that uses the stack). Use the exact activation prefixes
`{T}, Pay 1 life: Add {G}`, `{T}, Pay 1 life: Add {W}`, and
`{1}, {T}, Sacrifice`. Life is a COST, not damage and not a trigger, so a
non-mana tap (Twiddle) costs no life and makes no mana.
Use Upwelling, strict choices, and `assertManaPool(playerA, ManaType.GREEN, 1)`
(ManaType enum, never a String). Each normal mana activation leaves life exactly
19, exactly one mana of that color, every other pool zero, Canopy tapped.
checkPlayableAbility takes six arguments: description, turn, phase, player,
ability prefix, expected boolean. Use player-specific waitStackResolved only.

Methods (all required, no waivers):
- green / white: activate the named prefix once in PRECOMBAT_MAIN; assert the
  pool, life 19, Canopy tapped, and zero other colors. Stop at POSTCOMBAT_MAIN.
- tapped: activate green once, then check (same turn, after it resolved) that
  both mana prefixes are unplayable for playerA; assert life 19, exactly one
  green, no white, Canopy tapped.
- non-mana-tap: playerB casts Twiddle (funded by B's Island) targeting the
  untapped Canopy with `setChoice(playerB, true)` (Twiddle's optional choice:
  true applies the tap/untap toggle, which taps an untapped permanent). Assert
  Canopy tapped, life 20, all pools zero.
- exact-life: Platinum Angel on playerA's battlefield, setLife(playerA, 1),
  activate green; assert life 0, green 1, A still in the game.
- zero-life: Platinum Angel on A's battlefield, setLife(playerA, 1), Upwelling.
  DO NOT use setLife(playerA, 0). Activate green once in PRECOMBAT_MAIN to
  reach ZERO life, verify with checkLife, then playerB casts Twiddle in
  BEGIN_COMBAT with boolean true to untap Canopy. In POSTCOMBAT_MAIN both mana
  prefixes must be unplayable. Assert life zero, Canopy untapped, green pool
  still exactly ONE.
- control: Canopy under A's sole control; for playerB check all three prefixes
  unplayable; assert Canopy untapped, both lives 20, no pools.
- needle: playerA pre-produces blue from a separate Island, casts Pithing
  Needle in its own main phase naming Horizon Canopy (setChoice(playerA,
  "Horizon Canopy")), resolves it, then activates BOTH mana abilities (with a
  real funded Twiddle untap, fund from B's Island and boolean true, between
  them): green 1, white 1, life 18. Then, with Mountain available, check
  `{1}, {T}, Sacrifice` is unplayable. Do not let Canopy pay for Needle.
- sacrifice-draw: A has Canopy and a separate Mountain on the battlefield and
  at least two known cards in the library (`removeAllCardsFromLibrary(playerA)`,
  `addCard(Zone.LIBRARY, playerA, "Swamp", 3)`, `skipInitShuffling()`). Activate
  the sacrifice prefix at PRECOMBAT_MAIN, waitStackResolved. Assert Canopy in
  graveyard 1 and absent from battlefield, Mountain tapped, hand count 1 and
  library 2, life 20 (no life paid).
- draw-needs-mana: Canopy alone; checkPlayableAbility false for the sacrifice
  prefix; assert Canopy still on battlefield untapped, hand 0.
- draw-needs-untapped: A has Canopy and a Mountain; first activate green mana
  (tapping Canopy, Upwelling preserves the mana), then check the sacrifice
  prefix unplayable; assert Canopy on battlefield tapped, Mountain untapped,
  hand 0, life 19.
- draw-uses-stack: A has Canopy, a Mountain, and playerA holds Stifle with an
  Island on A's battlefield (Stifle {U}, counter target activated or triggered
  ability). Activate the sacrifice prefix in PRECOMBAT_MAIN and respond with
  Stifle targeting the ability (`castSpell(1, PhaseStep.PRECOMBAT_MAIN,
  playerA, "Stifle", "{1}, {T}, Sacrifice")`-style stack-ability target using
  the pinned harness's ability-target API). Waits are player-specific. Assert
  Canopy in graveyard (costs not refunded), hand 0 (no card drawn), Stifle in
  graveyard, Mountain and Island tapped.
Use Platinum Angel only where stated. Use only SDK-supplied exact pinned API
signatures; do not change the engine or harness.
