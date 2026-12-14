# Command Beacon: land. "{T}: Add {C}. {T}, Sacrifice Command Beacon: Put your commander into your hand from the command zone."

Extend `org.mage.test.serverside.base.CardTestCommanderDuelBase` (supplied in metadata), package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedCommandBeaconTest`. Implement all 6 manifest methods (no waivers). Every method calls `setStrictChooseMode(true)` and `execute()`; never move/tap/edit game objects directly after setup.

CRITICAL: the base loads CommanderDuel.dck with a default commander. Define a public no-argument constructor that calls `super()` then sets `deckNameA = "RB Aggro.dck"` and `deckNameB = "RB Aggro.dck"` BEFORE players are created. Register each scenario's commander with `addCard(Zone.COMMAND, playerA, "Bello, Bard of the Brambles", 1)` (opponent: `addCard(Zone.COMMAND, playerB, "Balduvian Bears", 1)`).

Setup facts: A's turn is 1, B's turn is 2. Command Beacon on A's battlefield via `addCard(Zone.BATTLEFIELD, playerA, "Command Beacon")`. Activate with `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice {this}:")`, then `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. Mana ability: `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}")` with `checkManaPool("c", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1)`. Use `assertCommandZoneCount`, `assertHandCount`, `assertGraveyardCount`, `assertPermanentCount`, `assertTapped`.

Methods:
1. `sacrificeReturnsCommanderToHand`: Bello in command zone. Activate sacrifice. Assert Bello in hand 1 (hand count of "Bello, Bard of the Brambles" is 1), command zone count 0, Command Beacon in graveyard 1, not on battlefield.
2. `manaAbilityAddsColorless`: tap for mana, check pool colorless 1, Beacon tapped, still on battlefield, Bello still in command zone.
3. `noCommanderInCommandZoneDoesNothing`: commander already on the battlefield (`addCard(Zone.BATTLEFIELD, playerA, "Bello, Bard of the Brambles")`) and nothing in command zone. Activate sacrifice: Beacon sacrificed (graveyard 1), Bello stays on battlefield, hand has no Bello.
4. `opponentsCommanderIsNotReturned`: only B has a commander (Balduvian Bears in B's command zone). A activates: Beacon sacrificed, B's command zone count still 1, B's hand has no Balduvian Bears, A's hand has none.
5. `returnsCommanderOnOpponentsTurn`: A's Bello in command zone. Activate on turn 2 (`PhaseStep.PRECOMBAT_MAIN`, playerA) during B's turn; after resolution Bello in A's hand, command zone 0. `setStopAt(2, PhaseStep.END_TURN)`.
6. `tappedBeaconCannotActivate`: first `activateManaAbility` to tap it, then `checkPlayableAbility("tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice", false)` in the same step; Bello remains in command zone, Beacon still on battlefield and tapped.
