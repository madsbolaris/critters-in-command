# Craterhoof Behemoth: {5}{G}{G}{G} creature — Beast 5/5. Haste. When this creature enters, creatures you control gain trample and get +X/+X until end of turn, where X is the number of creatures you control.

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCraterhoofBehemothTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... A has 8
Forest on the battlefield and Craterhoof Behemoth in hand; cast it on
turn 1 precombat main with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth")`.
The ETB trigger has no choices and no targets. "Grizzly Bears" is a
{1}{G} 2/2, "Hill Giant" a {3}{R} 3/3, "Lightning Bolt" an {R} instant
dealing 3 damage to any target. Check trample with
`assertAbility(playerA, "<name>", TrampleAbility.getInstance(), true/false)`
(import `mage.abilities.keyword.TrampleAbility`). Stop at
`setStopAt(1, PhaseStep.END_TURN)` unless stated (the end step, before
cleanup, so "until end of turn" effects are still active).

## Methods

1. `castPumpsAndGrantsTrample`: A battlefield 8 Forest, Grizzly Bears,
   Hill Giant. Cast Craterhoof. X = 3. Assert
   `assertPowerToughness(playerA, "Grizzly Bears", 5, 5)`, Hill Giant
   6/6, Craterhoof Behemoth 8/8, and trample true for all three.
2. `opponentCreaturesUnaffected`: A battlefield 8 Forest, Grizzly Bears;
   B battlefield Grizzly Bears and Hill Giant. Cast Craterhoof. X = 2 (B's
   creatures don't count). Assert A's Grizzly Bears 4/4 with trample
   (`assertPowerToughness(playerA, ...)`, `assertAbility(playerA, ...)`),
   Craterhoof 7/7; B's Grizzly Bears 2/2 and Hill Giant 3/3 without
   trample (`assertPowerToughness(playerB, ...)`, `assertAbility(playerB, ..., false)`).
3. `hasteAttacksTheTurnItEnters`: A battlefield 8 Forest only. Cast
   Craterhoof, then `attack(1, playerA, "Craterhoof Behemoth")`. X = 1, so
   it is 6/6. Stop `setStopAt(1, PhaseStep.END_TURN)`. Assert
   `assertLife(playerB, 14)` and `assertLife(playerA, 20)`.
4. `trampleAssignsExcessDamage`: A battlefield 8 Forest only; B
   battlefield Grizzly Bears. Cast Craterhoof, attack with it, and B
   blocks: `block(1, playerB, "Grizzly Bears", "Craterhoof Behemoth")`.
   Craterhoof is 6/6 trample; it assigns lethal 2 to the Bears and 4 to B.
   Assert `assertLife(playerB, 16)`,
   `assertGraveyardCount(playerB, "Grizzly Bears", 1)`.
5. `effectsEndAtCleanup`: A battlefield 8 Forest, Grizzly Bears. Cast
   Craterhoof. Stop `setStopAt(2, PhaseStep.PRECOMBAT_MAIN)`. Assert
   Grizzly Bears 2/2 and Craterhoof 5/5, both trample false.
6. `countedOnResolution`: A battlefield 8 Forest, 1 Mountain, Grizzly
   Bears, Hill Giant; A hand Craterhoof and Lightning Bolt. Cast
   Craterhoof; then `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true)`
   (resolves only the creature spell, leaving its ETB trigger on the
   stack); then cast Lightning Bolt targeting Grizzly Bears
   (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", "Grizzly Bears")`).
   The Bolt resolves first and kills the Bears; the trigger then counts 2
   creatures. Assert Grizzly Bears in A's graveyard, Hill Giant 5/5,
   Craterhoof 7/7, both with trample.
7. `laterCreatureNotAffected`: A battlefield 10 Forest; A hand
   Craterhoof Behemoth and Grizzly Bears. Cast Craterhoof; then
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)` (the creature
   spell and its ETB trigger both resolve); then
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears")`.
   X = 1 when the trigger resolves, and the affected creatures are fixed
   then. Assert Craterhoof 6/6 with trample; Grizzly Bears 2/2 with trample
   false.
