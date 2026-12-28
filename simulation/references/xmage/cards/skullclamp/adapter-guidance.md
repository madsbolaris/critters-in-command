# Skullclamp: {1} artifact — Equipment. "Equipped creature gets +1/-1. Whenever equipped creature dies, draw two cards. Equip {1}"

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedSkullclampTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`setStopAt(1, PhaseStep.END_TURN)`, and `execute()`. Never move, tap, untap,
attach, destroy, draw, or edit permanents, mana, life, hands, or the stack
directly after setup. Player A's turn is 1 and A does not draw on turn 1, so
A's hand size changes only by casting and by Skullclamp's draws. Do not clear
A's library (the default library supplies the draws).

Pinned source facts: `SimpleStaticAbility(new BoostEquippedEffect(1, -1))`,
`DiesAttachedTriggeredAbility(new DrawCardSourceControllerEffect(2),
"equipped creature")`, `EquipAbility(Outcome.AddAbility, new
GenericManaCost(1), false)`.

## Setup facts

"Skullclamp" is always put on A's battlefield with
`addCard(Zone.BATTLEFIELD, playerA, "Skullclamp")` (unattached). Equip is
activated with

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "<creature name>");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
```

and paid by "Wastes" (colorless basic land). A second equip or a spell uses
`PhaseStep.POSTCOMBAT_MAIN` (then `waitStackResolved` on that step).

Card facts: "Grizzly Bears" {1}{G} 2/2; "Hill Giant" {3}{R} 3/3; "Savannah
Lions" {W} 2/1; "Raise the Alarm" {1}{W} instant, create two 1/1 white
Soldier creature tokens; "Doom Blade" {1}{B} instant, destroy target
nonblack creature; "Swords to Plowshares" {W} instant, exile target
creature, its controller gains life equal to its power; "Plains",
"Swamp", "Wastes".

If a test fails on a token name, look up Raise the Alarm's token class in
Mage.Sets (`SoldierToken`, name "Soldier Token").

## Methods

1. `equipGivesPlusOneMinusOne`: A battlefield: Skullclamp, Grizzly Bears,
   Wastes. Equip Grizzly Bears. Assert
   `assertPowerToughness(playerA, "Grizzly Bears", 3, 1)`,
   `assertTappedCount("Wastes", true, 1)`, `assertHandCount(playerA, 0)`.
2. `equippedOneToughnessCreatureDiesAndDrawsTwo`: A battlefield: Skullclamp,
   Savannah Lions, Wastes. Equip Savannah Lions. Assert
   `assertGraveyardCount(playerA, "Savannah Lions", 1)`,
   `assertPermanentCount(playerA, "Skullclamp", 1)`,
   `assertHandCount(playerA, 2)`.
3. `equippedTokenDiesAndDrawsTwo`: A battlefield: Skullclamp, 2 Plains,
   Wastes; A hand: Raise the Alarm. Cast Raise the Alarm in PRECOMBAT_MAIN
   (wait), then equip "Soldier Token" in POSTCOMBAT_MAIN (wait). Assert
   `assertPermanentCount(playerA, "Soldier Token", 1)`,
   `assertHandCount(playerA, 2)`.
4. `destroyedEquippedCreatureDrawsTwo`: A battlefield: Skullclamp, Hill
   Giant, Wastes, 2 Swamp; A hand: Doom Blade. Equip Hill Giant
   (PRECOMBAT_MAIN, wait), then cast Doom Blade targeting Hill Giant in
   POSTCOMBAT_MAIN (wait). Assert `assertGraveyardCount(playerA, "Hill
   Giant", 1)`, `assertPermanentCount(playerA, "Skullclamp", 1)`,
   `assertHandCount(playerA, 2)`.
5. `unequippedCreatureDyingDrawsNothing`: A battlefield: Skullclamp, Hill
   Giant, Grizzly Bears, Wastes, 2 Swamp; A hand: Doom Blade. Equip Hill
   Giant (wait), then cast Doom Blade targeting Grizzly Bears in
   POSTCOMBAT_MAIN (wait). Assert `assertGraveyardCount(playerA, "Grizzly
   Bears", 1)`, `assertPowerToughness(playerA, "Hill Giant", 4, 2)`,
   `assertHandCount(playerA, 0)`.
6. `exiledEquippedCreatureDrawsNothing`: A battlefield: Skullclamp, Hill
   Giant, Wastes, Plains; A hand: Swords to Plowshares. Equip Hill Giant
   (wait), then cast Swords to Plowshares targeting Hill Giant in
   POSTCOMBAT_MAIN (wait). Assert `assertExileCount(playerA, "Hill Giant",
   1)`, `assertHandCount(playerA, 0)`, `assertLife(playerA, 24)`.
7. `reEquipMovesSkullclamp`: A battlefield: Skullclamp, Grizzly Bears, Hill
   Giant, 2 Wastes, 2 Swamp; A hand: Doom Blade. Equip Grizzly Bears
   (PRECOMBAT_MAIN, wait), equip Hill Giant in POSTCOMBAT_MAIN (wait), then
   cast Doom Blade targeting Grizzly Bears in POSTCOMBAT_MAIN (wait). Assert
   `assertGraveyardCount(playerA, "Grizzly Bears", 1)`,
   `assertPowerToughness(playerA, "Hill Giant", 4, 2)`,
   `assertHandCount(playerA, 0)`.
