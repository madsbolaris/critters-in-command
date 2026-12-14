# Coercive Portal: {4} artifact. "Will of the council — At the beginning of your upkeep, starting with you, each player votes for carnage or homage. If carnage gets more votes, sacrifice Coercive Portal and destroy all nonland permanents. If homage gets more votes or the vote is tied, draw a card."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedCoercivePortalTest`. Implement all 6 manifest methods (no waivers). Every method calls `setStrictChooseMode(true)` and `execute()`; never move/tap/edit game objects directly after setup.

Setup facts: A's turn is 1 (A skips the turn-1 draw), B's turn is 2. Portal on A's battlefield via `addCard(Zone.BATTLEFIELD, playerA, "Coercive Portal")`. Give A a known library: `skipInitShuffling()`, `removeAllCardsFromLibrary(playerA)`, `addCard(Zone.LIBRARY, playerA, "Island", 5)`. XMage's `TwoChoiceVote` asks each player `chooseUse` in turn order starting with the Portal's controller: answer with `setChoice(playerA, true|false)` then `setChoice(playerB, true|false)` — `true` is carnage ("Carnage (sacrifice and destroy)"), `false` is homage. Unless stated, `setStopAt(1, PhaseStep.PRECOMBAT_MAIN)`. Use `assertHandCount`, `assertPermanentCount`, `assertGraveyardCount`.

Methods:
1. `unanimousHomageDraws`: A votes false, B votes false. Assert A's hand 1, Portal on battlefield 1, library 4.
2. `unanimousCarnageWipesNonlandPermanents`: A's battlefield also "Grizzly Bears", "Forest"; B's battlefield "Grizzly Bears", "Sol Ring", "Mountain". Both vote true. Assert A graveyard "Coercive Portal" 1 and "Grizzly Bears" 1, B graveyard "Grizzly Bears" 1 and "Sol Ring" 1, Forest and Mountain still on the battlefield, A's hand 0.
3. `tieWithControllerCarnageDraws`: A's battlefield also "Grizzly Bears". A votes true, B votes false. Assert A's hand 1, Portal and Grizzly Bears still on the battlefield.
4. `tieWithControllerHomageDraws`: same board; A votes false, B votes true. Assert A's hand 1, Portal and Grizzly Bears still on the battlefield.
5. `indestructibleSurvivesCarnage`: A's battlefield also "Darksteel Myr" (indestructible) and "Grizzly Bears". Both vote true. Assert Darksteel Myr on the battlefield 1, Grizzly Bears in A's graveyard 1, Portal in A's graveyard 1.
6. `opponentsUpkeepDoesNotVote`: both vote false on turn 1 only (exactly two choices); `setStopAt(2, PhaseStep.END_TURN)`. Assert A's hand 1, Portal on battlefield 1 (no vote on B's upkeep; strict mode would fail on an unanswered vote).
