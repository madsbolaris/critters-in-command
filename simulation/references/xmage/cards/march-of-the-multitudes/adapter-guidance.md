# March of the Multitudes: {X}{G}{W}{W} instant. Convoke. Create X 1/1 white Soldier creature tokens with lifelink.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedMarchOfTheMultitudesTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... A has March of
the Multitudes in hand. Cast it on turn 1 precombat main with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "March of the Multitudes")`
and announce X with `setChoice(playerA, "X=<n>")` right after the cast
command. The tokens are named "Soldier Token". When A has only creatures and
no lands, XMage pays with convoke: each creature tapped is answered with
`addTarget(playerA, "<creature name>")`, in order, right after the X choice
(XMage's own `ConvokeTest` casts this card that way). "Grizzly Bears" is a
{1}{G} 2/2 green creature, "Silvercoat Lion" a {1}{W} 2/2 white creature.
Life totals start at 20. Stop at `setStopAt(1, PhaseStep.END_TURN)` unless
stated.

## Methods

1. `xZeroCreatesNothing`: A battlefield 1 Forest, 2 Plains; X=0. Assert
   Soldier Token count 0 and March of the Multitudes in A's graveyard.
2. `xThreeCreatesThreeSoldiers`: 1 Forest, 2 Plains, 3 Wastes; X=3. Assert
   `assertPermanentCount(playerA, "Soldier Token", 3)`,
   `assertPowerToughness(playerA, "Soldier Token", 1, 1)`,
   `assertType("Soldier Token", CardType.CREATURE, SubType.SOLDIER)`,
   `assertColor(playerA, "Soldier Token", ObjectColor.WHITE, true)` and
   `ObjectColor.GREEN` false, and
   `assertAbility(playerA, "Soldier Token", LifelinkAbility.getInstance(), true)`.
3. `convokeWithCreatures`: A battlefield 2 Silvercoat Lion and 2 Grizzly
   Bears, no lands; X=1; convoke targets "Silvercoat Lion", "Silvercoat
   Lion", "Grizzly Bears", "Grizzly Bears". Assert Soldier Token count 1,
   `assertTappedCount("Silvercoat Lion", true, 2)` and
   `assertTappedCount("Grizzly Bears", true, 2)`.
4. `convokeGreenCannotPayWhite`: A battlefield 4 Grizzly Bears only. Assert
   `checkPlayableAbility("cast", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast March of the Multitudes", false)`
   (green creatures can't pay {W}{W}); no cast command. Assert March of the
   Multitudes still in hand.
5. `soldierLifelinkUnblocked`: 1 Forest, 2 Plains, 1 Wastes; X=1 on turn 1.
   On turn 3 `attack(3, playerA, "Soldier Token")`, no blockers;
   `setStopAt(3, PhaseStep.END_TURN)`. Assert `assertLife(playerA, 21)` and
   `assertLife(playerB, 19)`.
6. `soldierLifelinkBlocked`: 1 Forest, 2 Plains, 1 Wastes; B battlefield
   Grizzly Bears; X=1 on turn 1. On turn 3 `attack(3, playerA, "Soldier Token")`
   and `block(3, playerB, "Grizzly Bears", "Soldier Token")`;
   `setStopAt(3, PhaseStep.END_TURN)`. Assert `assertLife(playerA, 21)`,
   `assertLife(playerB, 20)`, Soldier Token count 0 (it died), and B's
   Grizzly Bears permanent count 1.
