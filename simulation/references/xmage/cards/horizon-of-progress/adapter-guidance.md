# Horizon of Progress: land. "{T}, Pay 1 life: Add one mana of any type that a land you control could produce. {3}, {T}: You may put a land card from your hand onto the battlefield tapped. {1}, {T}, Sacrifice Horizon of Progress: Draw a card."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedHorizonOfProgressTest`. Implement all 8 manifest methods. Every method calls `setStrictChooseMode(true)` and `execute()`; never edit game objects directly after setup.

Oracle facts (from the pinned source, which wins): the mana types are those produced by the mana abilities of lands you control OTHER than Horizon itself (tapped or untapped, costs ignored). Any-color lands give the five colors only. If exactly one type is possible it is chosen automatically (do NOT queue a choice); with several, queue `setChoice(playerA, "<Color name>")` ("Green", "Colorless", "Blue"). Life is 20 at start; mana ability costs 1 life.

Setup: A's turn is 1. Activate mana: `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life: Add one mana of any type that a land you control could produce")` and in the same step `checkManaPool(...)`. Never use `getAvailableManaTest`. Lands: "Forest", "Wastes", "Mountain", "City of Brass" ({T}: any color), "Yavimaya, Cradle of Growth".

Methods:
1. `singleLandTypeIsAutomatic`: A: Horizon + Forest. Activate; pool green 1; `assertLife(playerA, 19)`; Horizon tapped; Forest untapped.
2. `colorlessIsOfferedWhenALandProducesIt`: A: Horizon + Forest + Wastes. `setChoice(playerA, "Colorless")`; pool colorless 1, green 0; life 19.
3. `anyColorLandOffersAnyColor`: A: Horizon + City of Brass. `setChoice(playerA, "Blue")`; pool blue 1; City of Brass untapped (not tapped); life 19 (City of Brass is not activated).
4. `opponentsLandsDoNotCount`: A: Horizon + Forest; B: Mountain + Wastes. Activate with no choice; pool green 1, red 0, colorless 0.
5. `yavimayaMakesEveryLandAForest`: A: Horizon + Yavimaya, Cradle of Growth. Verify live: with only Yavimaya the possible type is green (Yavimaya itself is a Forest). Activate without a choice; pool green 1. If Yavimaya's own taps matter, still only assert the pool and life 19.
6. `putsLandFromHandOntoBattlefieldTapped`: A battlefield: Horizon + 3 Forest; hand: Mountain. `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}, {T}:")`; `setChoice(playerA, true)` for the optional put, then the card choice `setChoice(playerA, "Mountain")` as the pinned harness requires; `waitStackResolved`. Assert Mountain on battlefield and tapped, hand empty of Mountain.
7. `mayDeclineToPutLand`: same setup; `setChoice(playerA, false)`; after resolution the Mountain is still in hand, Horizon tapped, Forests tapped.
8. `sacrificeToDrawACard`: A: Horizon + Forest; library has cards. Activate `"{1}, {T}, Sacrifice {this}:"`, resolve; hand count +1 (assert exact `assertHandCount(playerA, 1)` with an empty starting hand), Horizon in graveyard.
