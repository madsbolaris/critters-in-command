# Reflecting Pool: land. "{T}: Add one mana of any type that a land you control could produce."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedReflectingPoolTest`. Implement all 8 manifest methods. Every method calls `setStrictChooseMode(true)` and `execute()`; never edit game objects directly after setup.

Oracle facts (from the pinned source, which wins): the card is exactly `new AnyColorLandsProduceManaAbility(TargetController.YOU, false)` with no added cost (unlike Horizon of Progress, no life is paid). The mana types are those produced by the mana abilities of lands you control OTHER than Reflecting Pool itself (tapped or untapped, costs ignored). Any-color lands give the five colors only. If exactly one type is possible it is chosen automatically (do NOT queue a choice); with several, queue `setChoice(playerA, "<Color name>")` ("Green", "Colorless", "Blue", "Red"). Life is 20 at start and stays 20.

Setup: A's turn is 1. Activate mana: `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any type that a land you control could produce")` and in the same step `checkManaPool(...)`. Never use `getAvailableManaTest`. Never issue an activation that is expected to fail; use `checkPlayableAbility` instead. Lands: "Forest", "Wastes", "Mountain", "City of Brass" ({T}: any color), "Yavimaya, Cradle of Growth". Nonland source: "Manalith" (artifact, {T}: Add one mana of any color).

Methods:
1. `singleLandTypeIsAutomatic`: A: Reflecting Pool + Forest. Activate; pool green 1; `assertLife(playerA, 20)`; Reflecting Pool tapped; Forest untapped.
2. `colorlessIsOfferedWhenALandProducesIt`: A: Reflecting Pool + Forest + Wastes. `setChoice(playerA, "Colorless")`; pool colorless 1, green 0; life 20.
3. `anyColorLandOffersAnyColor`: A: Reflecting Pool + City of Brass. `setChoice(playerA, "Blue")`; pool blue 1; City of Brass untapped (not activated); life 20.
4. `tappedLandStillCounts`: A: Reflecting Pool + Wastes + City of Brass added tapped (`addCard(Zone.BATTLEFIELD, playerA, "City of Brass", 1, true)`). `setChoice(playerA, "Red")`; pool red 1.
5. `opponentsLandsDoNotCount`: A: Reflecting Pool + Forest; B: Mountain + Wastes. Activate with no choice; pool green 1, red 0, colorless 0.
6. `nonlandManaSourceDoesNotCount`: A: Reflecting Pool + Forest + Manalith (artifact). Activate with no choice (green is the only land type); pool green 1, every other type 0; Manalith untapped.
7. `yavimayaMakesEveryLandAForest`: A: Reflecting Pool + Yavimaya, Cradle of Growth. Verify live: with only Yavimaya the possible type is green (Yavimaya taps for {G} and makes every land a Forest). Activate without a choice; pool green 1; life 20.
8. `tappedPoolCannotActivateAgain`: A: Reflecting Pool + Forest. Activate once (automatic green); then in the same step `checkPlayableAbility("after", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any type", false)`; pool green 1; Reflecting Pool tapped.
