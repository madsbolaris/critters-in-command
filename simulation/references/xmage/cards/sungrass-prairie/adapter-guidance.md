# Sungrass Prairie: land. "{1}, {T}: Add {G}{W}."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedSungrassPrairieTest`. Implement all 8 manifest methods. Every method calls `setStrictChooseMode(true)` and `execute()`; never edit game objects directly after setup, never tap or untap directly.

Oracle facts (from the pinned source, which wins): one `SimpleManaAbility(Zone.BATTLEFIELD, new Mana(1, 0, 0, 0, 1, 0, 0, 0), new ManaCostsImpl<>("{1}"))` with an added `TapSourceCost`. `Mana(white, blue, black, red, green, generic, any, colorless)`, so one activation adds exactly one {W} and one {G}. It is a mana ability (no stack). The {1} is generic: any type of mana pays it. No life is paid (life stays 20).

Setup: A's turn is 1, all in `PhaseStep.PRECOMBAT_MAIN`. Activate the paying land first with its exact prefix (`"{T}: Add {C}"` for Wastes, `"{T}: Add {R}"` for Mountain, `"{T}: Add {G}"` for Forest) via `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ...)`, then Prairie with prefix `"{1}, {T}: Add "` (do not rely on the exact color order of the rule text), then `checkManaPool(...)` in the same step for every relevant type. Never issue an activation that is expected to fail; use `checkPlayableAbility(label, 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}: Add ", false)` instead. Never use `getAvailableManaTest`.

Methods:
1. `colorlessPaysTheGenericCost`: A: Sungrass Prairie + Wastes. Activate Wastes, then Prairie. Pool green 1, white 1, colorless 0; `assertLife(playerA, 20)`; Prairie and Wastes tapped.
2. `coloredManaPaysTheGenericCost`: A: Prairie + Mountain. Activate Mountain, then Prairie. Pool green 1, white 1, red 0.
3. `forestFundsPrairie`: A: Prairie + Forest. Activate Forest, then Prairie. Pool green 1 (not 2), white 1.
4. `cannotActivateWithoutMana`: A: only Prairie. `checkPlayableAbility` false; Prairie untapped at the end.
5. `tappedPrairieCannotActivate`: A: Prairie added tapped (`addCard(Zone.BATTLEFIELD, playerA, "Sungrass Prairie", 1, true)`) + Wastes. `checkPlayableAbility` false; Wastes untapped.
6. `prairieTapsOncePerTurn`: A: Prairie + 2 Wastes. Activate one Wastes, then Prairie, then `checkPlayableAbility` false with one Wastes still untapped; pool green 1, white 1.
7. `prairieManaCastsGreenWhiteSpell`: A: Prairie + Wastes; hand: "Watchwolf" ({G}{W} 3/3 creature). Activate Wastes, then Prairie, then `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Watchwolf")`, `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`; stop at `PhaseStep.POSTCOMBAT_MAIN`; `assertPermanentCount(playerA, "Watchwolf", 1)`.
8. `opponentsPrairieNotPlayable`: B: Sungrass Prairie; A: Wastes. Activate A's Wastes, then `checkPlayableAbility` for playerA `"{1}, {T}: Add "` false; B's Prairie untapped.
