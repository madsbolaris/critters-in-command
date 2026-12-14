# Forsaken Monument: legendary artifact {5}. "Colorless creatures you control get +2/+2. Whenever you tap a permanent for {C}, add an additional {C}. Whenever you cast a colorless spell, you gain 2 life."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedForsakenMonumentTest`. Implement all 9 manifest methods. Every method calls `setStrictChooseMode(true)` and `execute()`; no direct edits after setup. Forsaken Monument has NO mana ability of its own; the extra {C} is a triggered mana ability that fires once per tap activation of a mana ability with a {T} cost that produced colorless mana.

Setup: A's turn 1, B's turn 2. Monument via `addCard(Zone.BATTLEFIELD, playerA, "Forsaken Monument")`. Taps via `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}")` plus `checkManaPool("c", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", n)` in the same step; Sol Ring's ability text is "{T}: Add {C}{C}". Use Upwelling in A's battlefield only if the pool must persist across steps. Cards: "Wastes", "Sol Ring" ({1} artifact), "Forest", "Ornithopter" (0/2 colorless artifact creature), "Grizzly Bears", "Mountain".

Methods:
1. `colorlessLandTapAddsExtraColorless`: Wastes tapped -> pool colorless 2.
2. `colorlessPairAddsOneExtraColorless`: Sol Ring on battlefield, tap -> pool colorless 3.
3. `coloredTapAddsNothingExtra`: Forest tapped -> green 1, colorless 0.
4. `opponentsTapDoesNotTrigger`: B has Wastes; B taps on turn 2 -> B's pool colorless 1 and A's pool colorless 0.
5. `anthemBoostsOnlyYourColorlessCreatures`: A: Ornithopter, Grizzly Bears; B: Ornithopter. `assertPowerToughness(playerA, "Ornithopter", 2, 4)`, Grizzly Bears 2/2, B's Ornithopter 0/2 (select by player).
6. `colorlessSpellGainsTwoLife`: hand Sol Ring, battlefield Forest + Monument; cast Sol Ring (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring")`), resolve; `assertLife(playerA, 22)`.
7. `coloredSpellGainsNothing`: cast Grizzly Bears with two Forests; life 20.
8. `opponentsColorlessSpellGainsNothing`: B casts Sol Ring on turn 2; A's life stays 20.
9. `monumentCastDoesNotTriggerItself`: hand Forsaken Monument with Wastes x5 (or equivalent colorless mana) on battlefield and NO Monument on battlefield; cast it; life remains 20 and Monument is on the battlefield. Pay with explicit pre-produced mana so Sol Ring is not needed.
