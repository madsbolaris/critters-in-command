# Hare Apparent: {1}{W} creature — Rabbit Noble 2/2. When this creature enters, create a number of 1/1 white Rabbit creature tokens equal to the number of other creatures you control named Hare Apparent. A deck can have any number of cards named Hare Apparent.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHareApparentTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... Put
"other" Hare Apparents directly onto the battlefield in setup with
`addCard(Zone.BATTLEFIELD, playerA, "Hare Apparent", n)`. Cast one from
A's hand with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent")`
paying with Plains (2 Plains per cast). The ETB trigger has no choices and
no targets. The tokens are named "Rabbit Token". "Grizzly Bears" is a
{1}{G} 2/2 creature. Stop at `setStopAt(1, PhaseStep.END_TURN)` unless
stated.

## Methods

1. `aloneCreatesNoRabbits`: A battlefield 2 Plains; A hand 1 Hare Apparent.
   Cast it. Assert `assertPermanentCount(playerA, "Hare Apparent", 1)` and
   `assertPermanentCount(playerA, "Rabbit Token", 0)`.
2. `oneOtherCreatesOneRabbit`: A battlefield 2 Plains and 1 Hare Apparent;
   A hand 1 Hare Apparent. Cast it. Assert Hare Apparent count 2, Rabbit
   Token count 1, `assertPowerToughness(playerA, "Rabbit Token", 1, 1)`,
   `assertType("Rabbit Token", CardType.CREATURE, SubType.RABBIT)`,
   `assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true)` and
   `ObjectColor.GREEN` false.
3. `threeOthersCreateThreeRabbits`: A battlefield 2 Plains and 3 Hare
   Apparent; A hand 1 Hare Apparent. Cast it. Assert Hare Apparent count
   4, Rabbit Token count 3.
4. `opponentsAndOtherCreaturesNotCounted`: A battlefield 2 Plains and
   Grizzly Bears; B battlefield 2 Hare Apparent; A hand 1 Hare Apparent.
   Cast it. Assert A Rabbit Token count 0, B Rabbit Token count 0, B Hare
   Apparent count 2, A Hare Apparent count 1.
5. `castThreeInSequence`: A battlefield 6 Plains; A hand 3 Hare Apparent.
   Cast one, `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`,
   cast the second, wait again, cast the third. The triggers create 0,
   then 1, then 2 tokens. Assert A Hare Apparent count 3 and A Rabbit
   Token count 3.
6. `noTriggerWhileAlreadyOnBattlefield`: A battlefield 2 Hare Apparent;
   no casts. Stop at `setStopAt(3, PhaseStep.END_TURN)`. Assert A Rabbit
   Token count 0 and Hare Apparent count 2.
