# Hop to It: {2}{W} sorcery. Create three 1/1 white Rabbit creature tokens.

Use this exact header, JUnit 4, and all 4 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHopToItTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`,
and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turn is 1. A has Hop to It in hand and exactly 3 Plains on the
battlefield. Cast it on turn 1 precombat main with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Hop to It")` (no target, no choices). The
tokens are named "Rabbit Token". "Grizzly Bears" is a {1}{G} 2/2 creature,
"Counterspell" a {U}{U} instant countering target spell.

## Methods

1. `createsThreeRabbits`: Cast Hop to It. Assert
   `assertPermanentCount(playerA, "Rabbit Token", 3)`, Rabbit Token count 0 for
   B, and Hop to It in A's graveyard.
2. `rabbitTokenIsOneOneWhiteRabbit`: same setup and cast. Assert
   `assertPowerToughness(playerA, "Rabbit Token", 1, 1)`,
   `assertType("Rabbit Token", CardType.CREATURE, SubType.RABBIT)`,
   `assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true)` and
   `ObjectColor.GREEN` false.
3. `tokensGoToTheCasterOnly`: B battlefield Grizzly Bears. Cast Hop to It.
   Assert A Rabbit Token count 3, B Rabbit Token count 0, and Grizzly Bears
   permanent count 1 for B.
4. `counteredCreatesNoRabbits`: B battlefield 2 Island and hand Counterspell.
   A casts Hop to It; B responds with Counterspell targeting Hop to It
   (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Hop to
   It", "Hop to It", StackClause.WHILE_ON_STACK)`; `StackClause` is the nested enum
   `CardTestPlayerAPIImpl.StackClause`, inherited by `CardTestPlayerBase`: use it
   unqualified and do NOT import it). Assert Rabbit Token count 0 for both
   players, Hop to It in A's graveyard, Counterspell in B's graveyard.
