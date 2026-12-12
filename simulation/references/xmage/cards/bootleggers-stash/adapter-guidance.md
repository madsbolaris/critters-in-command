# Bootleggers' Stash: {5}{G} artifact. Lands you control have "{T}: Create a Treasure token."

Use this exact header, JUnit 4, and all 9 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBootleggersStashTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, ...; life starts at 20. Put the Stash on A's
battlefield with `addCard(Zone.BATTLEFIELD, playerA, "Bootleggers' Stash")`
unless stated. The granted ability's text starts with `{T}: Create a Treasure
token`; activate it with `activateAbility(turn, PhaseStep.PRECOMBAT_MAIN,
playerA, "{T}: Create a Treasure token")`. With several lands of the same name
XMage picks one; use differently named lands (Forest, Mountain, Plains) when a
method needs to know which land was used. A Treasure is a permanent named
"Treasure Token" (count with `assertPermanentCount(player, "Treasure Token",
n)`); its mana ability is "{T}, Sacrifice this artifact: Add one mana of any
color." and XMage uses it automatically to pay costs (pick the color with
`setChoice(playerA, "Red")` etc. if strict mode asks). Cards: "Lightning Bolt"
{R} instant, 3 damage to any target; "Shatter" {1}{R} instant, destroy target
artifact. Playability: `checkPlayableAbility("<check name>", turn,
PhaseStep.<step>, player, "{T}: Create a Treasure token", true/false)`.
Tapped state: `assertTapped("<name>", true/false)`.

## Methods

1. `landTapCreatesTreasure`: A battlefield Stash, Forest. Activate the granted
   ability turn 1 precombat main. Stop at turn 1 postcombat main. Assert
   Treasure Token count 1 for A and Forest tapped.
2. `treasureSacrificesForAnyColor`: A battlefield Stash, Forest; A hand
   Lightning Bolt. Activate the granted ability on Forest turn 1 precombat
   main, then cast Lightning Bolt targeting playerB in the same main phase
   (only the Treasure can pay {R}). Stop at turn 1 end. Assert B life 17,
   Treasure Token count 0, Lightning Bolt in A's graveyard.
3. `opponentLandsLackAbility`: A battlefield Stash; B battlefield Mountain. On
   turn 2 precombat main check B's "{T}: Create a Treasure token" is NOT
   playable. Stop at turn 2 end. Assert B has Treasure Token count 0.
4. `stashItselfLacksAbility`: A battlefield Stash only (no lands). On turn 1
   precombat main check "{T}: Create a Treasure token" is NOT playable for A.
   Assert Treasure Token count 0.
5. `abilityEndsWhenStashLeaves`: A battlefield Stash, Forest, 2 Mountain; A
   hand Shatter. Cast Shatter targeting the Stash turn 1 precombat main
   (paying with the two Mountains), then (after it resolves, still turn 1
   precombat main) check "{T}: Create a Treasure token" is NOT playable. Stop
   at turn 1 end. Assert Stash in A's graveyard and Treasure Token count 0.
6. `tapCostAllowsOneActivationPerLand`: A battlefield Stash, Forest. Activate
   once turn 1 precombat main, then (turn 1 postcombat main) check the ability
   is NOT playable. Stop at turn 1 end. Assert Treasure Token count 1.
7. `twoLandsTwoTreasures`: A battlefield Stash, Forest, Plains. Activate the
   granted ability twice turn 1 precombat main (once per land). Stop at turn 1
   end. Assert Treasure Token count 2, Forest and Plains tapped.
8. `treasureCreatedIfStashLeavesInResponse`: A battlefield Stash, Forest; B
   battlefield 2 Mountain; B hand Shatter. A activates the granted ability
   turn 1 precombat main; B casts Shatter targeting Bootleggers' Stash while
   the ability is on the stack (`castSpell(1, PhaseStep.PRECOMBAT_MAIN,
   playerB, "Shatter", "Bootleggers' Stash", "{T}: Create a Treasure token",
   StackClause.WHILE_ON_STACK)`). Stop at turn 1 end. Assert Stash in A's
   graveyard and A Treasure Token count 1.
9. `landPlayedThisTurnCanActivate`: A battlefield Stash; A hand Forest. Play
   Forest turn 1 precombat main (`playLand`), then activate the granted
   ability the same main phase. Stop at turn 1 end. Assert Treasure Token
   count 1 and Forest tapped.
