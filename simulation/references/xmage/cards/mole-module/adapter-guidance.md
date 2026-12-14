# Mole Module: {5} artifact — Vehicle 6/6. "Menace. Whenever this Vehicle deals combat damage to a player, mill four cards. You may put a permanent card from among them onto the battlefield. Crew 2"

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedMoleModuleTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `removeAllCardsFromLibrary(playerA)`
during setup (then adds A's library cards as stated), and `execute()`. Never
move, tap, untap, or edit permanents, mana, life, the library, or the stack
directly after setup.

## Setup facts

Player A's turn is 1 (no draw step for A on turn 1). Mole Module and the crew
creatures start on A's battlefield (`addCard(Zone.BATTLEFIELD, ...)`), so they
are not summoning sick and Mole Module can attack on turn 1 once crewed.

**The pinned test game shuffles every library at game start unless the method
calls `skipInitShuffling()`**: every method with library cards (3-7) must call
`skipInitShuffling()` during setup, or the milled four are random. With it, the
pinned test setup puts each `addCard(Zone.LIBRARY, playerA, ...)` on top of
the library in call order, so **the last card added is the top card**. This
guidance lists every library top card first; add them in the reverse order.
Libraries contain only the cards listed.

**Crew** (pinned `CrewAbility` / `CrewCost`): activate with
`activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crew 2")`. The cost
picks creatures with a not-target `TargetPermanent(0, MAX)` through
`target.choose`, which the pinned `TestPlayer.makeChoose` answers **from the
choices queue: `setChoice(playerA, "<name>")`, never `addTarget`**. Several
creatures go in one record joined by `^`, e.g. `setChoice(playerA,
"Memnite^Memnite")` (the pinned `CrewTest.crewBasicTest` pattern). In every
method below the chosen creatures are all of A's other untapped creatures, so
the choice completes without a skip. Then `waitStackResolved(1,
PhaseStep.PRECOMBAT_MAIN, playerA)`.

**Combat**: `attack(1, playerA, "Mole Module")`; blocks with
`block(1, playerB, "<blocker>", "Mole Module")`. Menace (`MenaceAbility`) sets
the attacker's `getMinBlockedBy()` to 2. The pinned
`TestPlayer.checkMultipleBlockers` (called while B declares blockers) reads that
value from the game and throws `UnsupportedOperationException("Mole Module is
blocked by 1 creature(s). It has to be blocked by 2 or more.")` for a
single-creature block command; this exception propagates out of `execute()`.
**Do not drop the block command to make a menace test pass**: method 6 must
declare the single block and assert the rejection, method 7 must declare two
blocks. Two blockers make the attacker's controller assign combat damage
(a multi-amount prompt), so method 7 stops before the combat damage step.

**Trigger**: `MoleModuleEffect` mills four, then calls
`player.choose(outcome, cards, new TargetCard(0, 1, Zone.ALL,
FILTER_CARD_PERMANENT), ...)` — a card *choice*, answered from the choices
queue with `setChoice(playerA, "<card name>")`, **never `addTarget`**. There
is no yes/no question. Decline with `setChoice(playerA, TestPlayer.CHOICE_SKIP)`.
If no milled card is a permanent card nothing is asked: queue nothing.
Queue the crew `setChoice` first, then the trigger's `setChoice`, all before
`execute()`.

Card facts: "Grizzly Bears" (2/2 creature), "Memnite" ({0} 1/1 artifact
creature), "Llanowar Elves" (1/1 creature), "Lightning Bolt" (instant),
"Ichor Wellspring" ({2} artifact: "When this enters or is put into a graveyard
from the battlefield, draw a card"), "Thornwood Falls" (land, enters tapped,
"When this enters, you gain 1 life"), "Giant Spider" (2/4 creature). Mole
Module is 6/6.

## Methods

1. `crewMakesArtifactCreature`: A battlefield: Mole Module, Grizzly Bears.
   Crew 2 with `setChoice(playerA, "Grizzly Bears")`. `setStopAt(1,
   PhaseStep.BEGIN_COMBAT)`. Assert Grizzly Bears tapped, Mole Module
   untapped, `assertPowerToughness(playerA, "Mole Module", 6, 6)`,
   `assertType("Mole Module", CardType.CREATURE, SubType.VEHICLE)`,
   `assertType("Mole Module", CardType.ARTIFACT, true)`.
2. `crewSumsPowerOfSeveralCreatures`: A battlefield: Mole Module, Memnite x2.
   Crew 2 with `setChoice(playerA, "Memnite^Memnite")`. `setStopAt(1,
   PhaseStep.BEGIN_COMBAT)`. Assert `assertTappedCount("Memnite", true, 2)`
   and `assertType("Mole Module", CardType.CREATURE, SubType.VEHICLE)`.
3. `combatDamageMillsFourPutsChosenArtifact`: A battlefield: Mole Module,
   Grizzly Bears. A library top first: Lightning Bolt, Ichor Wellspring,
   Thornwood Falls, Giant Spider, then Memnite (fifth). Crew with Grizzly
   Bears, attack with Mole Module (B has no creatures). Trigger:
   `setChoice(playerA, "Ichor Wellspring")`; its enters trigger draws Memnite.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert B life 14, Ichor Wellspring on
   A's battlefield (count 1), A graveyard count 3 (Lightning Bolt, Thornwood
   Falls, Giant Spider each count 1), A library count 0, Memnite in A's hand
   (hand count 1).
4. `putLandUsesItsEntryReplacement`: same setup and library as method 3;
   trigger: `setChoice(playerA, "Thornwood Falls")`. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Thornwood Falls on A's battlefield and tapped,
   A life 21, B life 14, Ichor Wellspring in A's graveyard, A graveyard count 3,
   A library count 1, A hand count 0.
5. `mayDeclineThePut`: same setup and library as method 3; trigger:
   `setChoice(playerA, TestPlayer.CHOICE_SKIP)`. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert B life 14, A graveyard count 4, 0 Ichor
   Wellspring, 0 Thornwood Falls, and 0 Giant Spider on A's battlefield, A
   library count 1.
6. `menaceRejectsSingleBlocker`: A battlefield: Mole Module, Grizzly Bears.
   B battlefield: Llanowar Elves. A library: Lightning Bolt x4. Crew with
   Grizzly Bears, attack with Mole Module, `block(1, playerB, "Llanowar
   Elves", "Mole Module")`. `setStopAt(1, PhaseStep.END_TURN)`. Wrap
   `execute()` in try/catch: the test passes only if an
   `UnsupportedOperationException` whose message contains "has to be blocked
   by 2 or more" is thrown (`Assert.fail` if `execute()` returns normally;
   assert the message with `Assert.assertTrue`). Do not use
   `@Test(expected = ...)`, which would not check the message.
7. `menaceAllowsTwoBlockers`: A battlefield: Mole Module, Grizzly Bears. B
   battlefield: Llanowar Elves, Elvish Mystic (1/1 creature). A library:
   Lightning Bolt x4. Crew with Grizzly Bears, attack with Mole Module,
   `block(1, playerB, "Llanowar Elves", "Mole Module")`, `block(1, playerB,
   "Elvish Mystic", "Mole Module")`, `checkBlockers("x2 blockers", 1,
   playerB, "Llanowar Elves", "Elvish Mystic")`. `setStopAt(1,
   PhaseStep.COMBAT_DAMAGE)` (stops before damage; no damage assignment is
   asked). Assert B life 20, A graveyard count 0, A library count 4, Llanowar Elves and
   Elvish Mystic on B's battlefield.
