# Farmer Cotton: {X}{G}{W} legendary creature — Halfling Peasant 1/1. When Farmer Cotton enters, create X 1/1 white Halfling creature tokens and X Food tokens.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedFarmerCottonTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... A has Farmer
Cotton in hand and exactly the lands stated: 1 Forest, 1 Plains, and X
Wastes (each Wastes taps for {C}). Cast it on turn 1 precombat main with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton")` and
announce X with `setChoice(playerA, "X=<n>")` right after the cast command.
The enters trigger has no choices and no targets. Token names are
"Halfling Token" and "Food Token". A Food's ability is activated with
`activateAbility(<turn>, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}, Sacrifice")`
(it needs 2 more untapped lands on that turn). Life totals start at 20.
"Lightning Bolt" is an {R} instant dealing 3 damage to any target. Stop at
`setStopAt(1, PhaseStep.END_TURN)` unless stated.

## Methods

1. `xZeroCreatesNothing`: A battlefield Forest, Plains; X=0. Assert
   `assertPermanentCount(playerA, "Farmer Cotton", 1)`, Halfling Token count
   0 and Food Token count 0.
2. `xTwoCreatesTwoHalflingsAndTwoFood`: Forest, Plains, 2 Wastes; X=2.
   Assert Halfling Token count 2, Food Token count 2,
   `assertPowerToughness(playerA, "Halfling Token", 1, 1)`,
   `assertType("Halfling Token", CardType.CREATURE, SubType.HALFLING)`,
   `assertColor(playerA, "Halfling Token", ObjectColor.WHITE, true)` and
   `ObjectColor.GREEN` false, `assertType("Food Token", CardType.ARTIFACT, SubType.FOOD)`,
   and `assertNotType("Food Token", CardType.CREATURE)`.
3. `xThreeTokensGoToTheCasterOnly`: Forest, Plains, 3 Wastes; B battlefield
   Grizzly Bears; X=3. Assert A Halfling Token count 3 and Food Token count
   3; B Halfling Token count 0 and Food Token count 0; all of A's lands tapped
   is implied by the cast (do not assert tapped state).
4. `sourceLeftKeepsX`: Forest, Plains, 2 Wastes; B battlefield 1 Mountain and
   hand Lightning Bolt; X=2. After the cast command and X choice use
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true)` and
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB, true)` (only the
   creature spell resolves; its enters trigger stays on the stack), then
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Farmer Cotton")`.
   The Bolt resolves first and Farmer Cotton dies; then the trigger
   resolves. Assert Farmer Cotton in A's graveyard
   (`assertGraveyardCount(playerA, "Farmer Cotton", 1)`), Halfling Token count
   2 and Food Token count 2 for A.
5. `foodGainsThreeLife`: Forest, Plains, 3 Wastes; X=1 on turn 1 (it taps 3
   lands). On turn 3 activate the Food (`activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}, Sacrifice")`);
   `setStopAt(3, PhaseStep.END_TURN)`. Assert `assertLife(playerA, 23)`,
   Food Token count 0, Halfling Token count 1.
6. `twoFoodsGainSixLife`: Forest, Plains, 4 Wastes; X=2 on turn 1. On turn 3
   activate the first Food, `waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA)`,
   then activate the second the same way (6 lands pay 4); `setStopAt(3, PhaseStep.END_TURN)`.
   Assert `assertLife(playerA, 26)` and Food Token count 0.
