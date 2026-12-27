# Raise the Past: {2}{W}{W} sorcery. Return all creature cards with mana value 2 or less from your graveyard to the battlefield.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedRaiseThePastTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A has Raise the Past in hand and exactly four "Plains" on the
battlefield. Graveyard cards are added with
`addCard(Zone.GRAVEYARD, playerA, "<name>")`. Cast it with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Past")` (no
target, no choices) and `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN,
playerA)`; stop at `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)` unless stated.
Cards: "Memnite" (0-mana 1/1 artifact creature), "Llanowar Elves" ({G} 1/1),
"Grizzly Bears" ({1}{G} 2/2), "Ornithopter" ({0} 0/2 artifact creature),
"Centaur Courser" ({2}{G} 3/3), "Sol Ring" ({1} noncreature artifact),
"Forest" (land), "Elvish Visionary" ({1}{G} 1/1, "When this creature enters,
draw a card.").

## Methods

1. `returnsCreatureCardsWithManaValueTwoOrLess`: A graveyard Memnite, Llanowar
   Elves, Grizzly Bears. Cast, resolve. Assert each has permanent count 1 for
   A, `assertGraveyardCount(playerA, "Raise the Past", 1)`, total A graveyard
   count 1, and `assertTapped("Grizzly Bears", false)`.
2. `manaValueThreeStaysInGraveyard`: A graveyard Grizzly Bears and Centaur
   Courser. Assert Grizzly Bears on the battlefield, Centaur Courser
   permanent count 0 and `assertGraveyardCount(playerA, "Centaur Courser", 1)`.
3. `noncreatureCardsStayInGraveyard`: A graveyard Sol Ring, Forest,
   Ornithopter. Assert Ornithopter permanent count 1, Sol Ring and Forest
   still in A's graveyard (count 1 each), `assertPermanentCount(playerA,
   "Sol Ring", 0)`.
4. `opponentGraveyardUntouched`: A graveyard Grizzly Bears; B graveyard
   `addCard(Zone.GRAVEYARD, playerB, "Llanowar Elves")`. Assert A Grizzly
   Bears permanent count 1, `assertPermanentCount(playerB, "Llanowar Elves",
   0)`, `assertPermanentCount(playerA, "Llanowar Elves", 0)`,
   `assertGraveyardCount(playerB, "Llanowar Elves", 1)`.
5. `returnedCreatureEntersTriggers`: A graveyard Elvish Visionary; A library
   (after `skipInitShuffling()` and `removeAllCardsFromLibrary(playerA)`) has
   exactly one "Island". Cast, resolve (also `waitStackResolved` again for the
   trigger, or stop at POSTCOMBAT_MAIN). Assert Elvish Visionary permanent
   count 1 and `assertHandCount(playerA, "Island", 1)`.
6. `cannotBeCastInCombat`: A battlefield also "Silvercoat Lion"; A graveyard
   Grizzly Bears. `attack(1, playerA, "Silvercoat Lion")` and
   `checkPlayableAbility("during combat", 1, PhaseStep.DECLARE_ATTACKERS,
   playerA, "Cast Raise the Past", false)`; no cast command;
   `setStopAt(1, PhaseStep.END_COMBAT)`. Assert Raise the Past still in hand
   and Grizzly Bears still in the graveyard.
