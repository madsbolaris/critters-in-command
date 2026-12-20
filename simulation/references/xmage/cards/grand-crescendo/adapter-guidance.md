# Grand Crescendo: {X}{W}{W} instant. Create X 1/1 green and white Citizen creature tokens. Creatures you control gain indestructible until end of turn.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedGrandCrescendoTest extends CardTestPlayerBase {
```

Also `import mage.abilities.keyword.IndestructibleAbility;` for the ability
assertions (`assertAbility(player, "<name>", IndestructibleAbility.getInstance(),
true/false)`). Every method calls `setStrictChooseMode(true)` and `execute()`;
use `setStopAt(1, PhaseStep.END_TURN)` (before cleanup, so the until-end-of-turn
grant is still visible) unless a method says otherwise. Never move, tap, untap,
or edit permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A has Grand Crescendo in hand and exactly X + 2 Plains on the
battlefield (more where a method says so). Cast it on turn 1 precombat main
with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grand Crescendo")`,
announce X with `setChoice(playerA, "X=<n>")`, and follow with
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)` unless a method says
otherwise. The tokens are named "Citizen Token". "Grizzly Bears" is a {1}{G}
2/2 creature, "Hill Giant" a 3/3 creature, "Savannah Lions" a {W} 2/1 creature,
"Lightning Bolt" a {R} instant dealing 3 damage to any target.

## Methods

1. `xZeroStillGrantsIndestructible`: 2 Plains; A battlefield Grizzly Bears.
   X=0. Assert Citizen Token count 0 for A, Grizzly Bears has Indestructible
   (`assertAbility(..., true)`), Grand Crescendo in A's graveyard.
2. `xTwoCreatesCitizensThatAreIndestructible`: 4 Plains; A battlefield Grizzly
   Bears. X=2. Assert `assertPermanentCount(playerA, "Citizen Token", 2)`,
   `assertPowerToughness(playerA, "Citizen Token", 1, 1)`,
   `assertType("Citizen Token", CardType.CREATURE, SubType.CITIZEN)`,
   `assertColor(playerA, "Citizen Token", ObjectColor.GREEN, true)` and
   `ObjectColor.WHITE` true, `ObjectColor.RED` false, Indestructible on both
   Grizzly Bears and "Citizen Token" (the tokens just created are creatures
   you control).
3. `opponentCreaturesUnaffected`: 3 Plains; A battlefield Grizzly Bears; B
   battlefield Hill Giant. X=1. Assert Grizzly Bears has Indestructible, Hill
   Giant (B) does not (`assertAbility(playerB, ..., false)`), Citizen Token
   count 1 for A and 0 for B.
4. `indestructibleSurvivesLethalDamage`: Turn 2 is B's. A battlefield 2 Plains
   and Grizzly Bears; B has Lightning Bolt in hand and a Mountain. On turn 2
   precombat main B casts Lightning Bolt targeting Grizzly Bears
   (`castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Grizzly
   Bears")`) and A responds with `castSpell(2, PhaseStep.PRECOMBAT_MAIN,
   playerA, "Grand Crescendo")` with X=0 (B's action is listed first, A's
   second); `setStopAt(2, PhaseStep.END_TURN)`. Assert Grizzly Bears permanent
   count 1 for A with `assertDamageReceived(playerA, "Grizzly Bears", 3)`,
   Lightning Bolt in B's graveyard, Grand Crescendo in A's graveyard.
5. `grantEndsAtCleanup`: 4 Plains; A battlefield Grizzly Bears. X=2, cast and
   resolve on turn 1, then `setStopAt(2, PhaseStep.UPKEEP)`. Assert Grizzly
   Bears and "Citizen Token" both lack Indestructible, Citizen Token count 2.
6. `laterEnteringCreatureUnaffected`: 3 Plains; A hand Grand Crescendo and
   Savannah Lions. Cast Grand Crescendo with X=0 and resolve it, then cast
   Savannah Lions (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Savannah
   Lions")`) after `waitStackResolved`. Assert Savannah Lions permanent count 1
   for A and that it does NOT have Indestructible (the set of affected
   creatures is fixed when the spell resolves), Grand Crescendo in A's
   graveyard.
