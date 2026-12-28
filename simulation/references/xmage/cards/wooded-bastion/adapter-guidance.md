# Wooded Bastion: land. "{T}: Add {C}. {G/W}, {T}: Add {G}{G}, {G}{W}, or {W}{W}."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedWoodedBastionTest`. Implement all 10 manifest methods. Every method calls `setStrictChooseMode(true)` and `execute()`; never edit game objects directly after setup, never tap or untap directly.

Pinned source facts (the source wins): `ColorlessManaAbility`, then three `SimpleManaAbility(Zone.BATTLEFIELD, <mana>, new ManaCostsImpl<>("{G/W}"))`, each with an added `TapSourceCost`: `Mana.GreenMana(2)`, `new Mana(1, 0, 0, 0, 1, 0, 0, 0)` (one white and one green; `Mana(white, blue, black, red, green, generic, any, colorless)`), and `Mana.WhiteMana(2)`. They are mana abilities (no stack). `{G/W}` is hybrid: only green or white mana pays it.

Ability text: activate the paying land first with its exact prefix (`"{T}: Add {G}"` Forest, `"{T}: Add {W}"` Plains, `"{T}: Add {R}"` Mountain, `"{T}: Add {C}"` Wastes) via `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ...)`, then the Bastion ability. The Bastion's colorless ability is `"{T}: Add {C}"`; its filter abilities' rules start `"{G/W}, {T}: Add "` followed by the mana text from XMage `Mana.toString()` (colors in WUBRG-pair order, so expect `{G}{G}`, `{G}{W}`, `{W}{W}`). Use the full prefix including the mana symbols (`"{G/W}, {T}: Add {G}{G}"`, `"{G/W}, {T}: Add {G}{W}"`, `"{G/W}, {T}: Add {W}{W}"`) so each names exactly one ability; if the engine reports the mixed ability's text differently, use the text it reports. Never issue an activation that is expected to fail. Check pools with `checkManaPool(...)` in the same step. Never use `getAvailableManaTest`. A's turn is 1, all in `PhaseStep.PRECOMBAT_MAIN` unless stated. Wastes is "Wastes" (basic, `{T}: Add {C}`).

Methods:
1. `tapsForColorless`: A: Wooded Bastion. Activate `"{T}: Add {C}"` on it. Pool colorless 1; Bastion tapped.
2. `whitePaysForGreenGreen`: A: Bastion + Plains. Activate Plains, then `{G}{G}` filter. Pool green 2, white 0; both tapped.
3. `greenPaysForGreenWhite`: A: Bastion + Forest. Activate Forest, then `{G}{W}` filter. Pool green 1, white 1.
4. `greenPaysForWhiteWhite`: A: Bastion + Forest. Activate Forest, then `{W}{W}` filter. Pool white 2, green 0.
Negative checks: the pinned harness lists a `{G/W}, {T}` filter ability as playable even when it cannot be paid or the Bastion is tapped, so NEVER `checkPlayableAbility` a Bastion ability with `false`. Check spell castability instead: put "Kalonian Tusker" ({G}{G} 3/3 creature) in A's hand and use `checkPlayableAbility(label, 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Kalonian Tusker", false)`; never activate any mana ability in these methods.

5. `redCannotPayHybrid`: A: Bastion + Mountain, hand Kalonian Tusker. Tusker not castable; Bastion and Mountain untapped at the end; `assertHandCount(playerA, "Kalonian Tusker", 1)`.
6. `colorlessCannotPayHybrid`: A: Bastion + Wastes, hand Kalonian Tusker. Tusker not castable; Bastion untapped.
7. `cannotFilterWithoutMana`: A: only Bastion, hand Kalonian Tusker. Tusker not castable; Bastion untapped.
8. `filterTapsTheBastion`: A: Bastion + Forest. Activate Forest, then the `{G}{G}` filter. Pool green 2; `assertTapped("Wooded Bastion", true)`, `assertTapped("Forest", true)`.
9. `filteredManaCastsWhiteWhiteSpell`: A: Bastion + Forest; hand: "Benalish Marshal" ({W}{W}{W} 3/3 creature) and one Plains on the battlefield. Activate Forest, then the `{W}{W}` filter, then Plains, then `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Benalish Marshal")`, `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`; stop at `PhaseStep.POSTCOMBAT_MAIN`; `assertPermanentCount(playerA, "Benalish Marshal", 1)`.
10. `opponentsBastionNotPlayable`: B: Wooded Bastion; A: Forest, hand Kalonian Tusker. No mana ability is activated. `checkPlayableAbility` for playerA `"Cast Kalonian Tusker"` false (A's one Forest cannot pay {G}{G}; B's Bastion is not A's); B's Bastion untapped.
