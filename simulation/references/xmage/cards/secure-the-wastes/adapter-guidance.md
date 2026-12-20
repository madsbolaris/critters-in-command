# Secure the Wastes: {X}{W} instant. Create X 1/1 white Warrior creature tokens.

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedSecureTheWastesTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`; methods 1-3 and 5
use `setStopAt(1, PhaseStep.END_TURN)`. Never move, tap, untap, or edit
permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A has Secure the Wastes in hand and exactly X + 1 Plains on the
battlefield. Cast it on turn 1 precombat main with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Secure the Wastes")` and announce X with
`setChoice(playerA, "X=<n>")`. The tokens are named "Warrior Token".
"Grizzly Bears" is a {1}{G} 2/2 creature, "Counterspell" a {U}{U} instant
countering target spell.

## Methods

1. `xZeroCreatesNoTokens`: 1 Plains, X=0. Assert Warrior Token count 0 for both
   players and Secure the Wastes in A's graveyard.
2. `xThreeCreatesThreeWarriors`: 4 Plains, X=3. Assert
   `assertPermanentCount(playerA, "Warrior Token", 3)`,
   `assertPowerToughness(playerA, "Warrior Token", 1, 1)`,
   `assertType("Warrior Token", CardType.CREATURE, SubType.WARRIOR)`,
   `assertColor(playerA, "Warrior Token", ObjectColor.WHITE, true)` and
   `ObjectColor.GREEN` false.
3. `xFiveTokensGoToTheCasterOnly`: 6 Plains, X=5; B battlefield Grizzly Bears.
   Assert A Warrior Token count 5, B Warrior Token count 0, and Grizzly Bears
   permanent count 1 for B.
4. `castOnOpponentTurnAtInstantSpeed`: 3 Plains, X=2. Turn 2 is B's. On turn 2
   precombat main A casts Secure the Wastes (`castSpell(2,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Secure the Wastes")`, X=2); use
   `setStopAt(2, PhaseStep.END_TURN)`. Assert A Warrior Token count 2.
5. `counteredCreatesNoTokens`: 3 Plains, X=2; B battlefield 2 Island and hand
   Counterspell. A casts Secure the Wastes; B responds with Counterspell
   targeting Secure the Wastes (`castSpell(1, PhaseStep.PRECOMBAT_MAIN,
   playerB, "Counterspell", "Secure the Wastes", "Secure the Wastes",
   StackClause.WHILE_ON_STACK)`; `StackClause` is the nested enum
   `CardTestPlayerAPIImpl.StackClause`, inherited by `CardTestPlayerBase`: use it
   unqualified and do NOT import it). Assert Warrior Token count 0 for both
   players, Secure the Wastes in A's graveyard, Counterspell in B's graveyard.
