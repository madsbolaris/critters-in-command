# Conqueror's Flail: {2} artifact — Equipment. "Equipped creature gets +1/+1 for each color among permanents you control. As long as Conqueror's Flail is attached to a creature, your opponents can't cast spells during your turn. Equip {2}"

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedConquerorsFlailTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`setStopAt(1, PhaseStep.END_TURN)` (methods 5 and 6: `setStopAt(2,
PhaseStep.END_TURN)`), and `execute()`. Never move, tap, untap, attach, or
edit permanents, mana, life, or the stack directly after setup. Player A's
turn is 1; player B's turn is 2. Do not clear player B's library (B draws on
turn 2).

## Setup facts

"Conqueror's Flail" is always put on A's battlefield with
`addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail")` (unattached).
Equip is activated with

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "<creature name>");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
```

and paid by "Wastes" (colorless basic land, "{T}: Add {C}"), so lands never
add colors. A second equip (method 4) uses `PhaseStep.POSTCOMBAT_MAIN`.

Card facts: "Grizzly Bears" {1}{G} green 2/2; "Watchwolf" {G}{W} green and
white 3/3; "Silvercoat Lion" {1}{W} white 2/2; "Ornithopter" {0} colorless
artifact creature 0/2; "Rhystic Study" {2}{U} blue enchantment (it only
triggers when an opponent casts a spell; no opponent casts in method 3);
"Shock" {R} instant, 2 damage to any target; "Mountain".

The cast prohibition is checked with `checkPlayableAbility(checkName, turn,
step, playerB, "Cast Shock", expected)` (pinned `GrandAbolisherTest` checks a
non-active player's playable spells the same way; `PlayerImpl.getPlayable`
consults CAST_SPELL rule-modifying effects).

## Methods

1. `equipBoostsPerColorAmongYourPermanents`: A battlefield: Flail, Grizzly
   Bears, Watchwolf, 2 Wastes. Equip Grizzly Bears. Colors among A's
   permanents: green, white (Watchwolf adds both, Bears green again) = 2.
   Assert `assertPowerToughness(playerA, "Grizzly Bears", 4, 4)`,
   `assertPowerToughness(playerA, "Watchwolf", 3, 3)`,
   `assertTappedCount("Wastes", true, 2)`.
2. `colorlessAndOpponentsPermanentsDoNotCount`: A battlefield: Flail, Grizzly
   Bears, Ornithopter, 2 Wastes. B battlefield: Silvercoat Lion. Equip
   Grizzly Bears. Assert `assertPowerToughness(playerA, "Grizzly Bears", 3,
   3)`, `assertPowerToughness(playerA, "Ornithopter", 0, 2)`.
3. `coloredNoncreaturePermanentsCount`: A battlefield: Flail, Grizzly Bears,
   Rhystic Study, 2 Wastes. Equip Grizzly Bears. Assert
   `assertPowerToughness(playerA, "Grizzly Bears", 4, 4)` (green + blue).
4. `reEquipMovesTheFlail`: A battlefield: Flail, Grizzly Bears, Silvercoat
   Lion, 4 Wastes. Equip Grizzly Bears in precombat main (wait), then equip
   Silvercoat Lion in postcombat main (wait). Assert
   `assertPowerToughness(playerA, "Silvercoat Lion", 4, 4)`,
   `assertPowerToughness(playerA, "Grizzly Bears", 2, 2)`,
   `assertTappedCount("Wastes", true, 4)`.
5. `equipOnlyAsASorcery`: A battlefield: Flail, Grizzly Bears, 2 Wastes. Do
   not equip. `checkPlayableAbility("upkeep", 1, PhaseStep.UPKEEP, playerA,
   "Equip", false)`, `checkPlayableAbility("main", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", true)`,
   `checkPlayableAbility("opponent's turn", 2, PhaseStep.PRECOMBAT_MAIN,
   playerA, "Equip", false)`. Stop at turn 2 END_TURN. Assert
   `assertPowerToughness(playerA, "Grizzly Bears", 2, 2)`.
6. `opponentsCantCastDuringYourTurnWhileAttached`: A battlefield: Flail,
   Grizzly Bears, 2 Wastes. B battlefield: Mountain; B hand: Shock. Equip
   Grizzly Bears (wait). `checkPlayableAbility("attached, A's turn", 1,
   PhaseStep.POSTCOMBAT_MAIN, playerB, "Cast Shock", false)`, then
   `checkPlayableAbility("B's own turn", 2, PhaseStep.PRECOMBAT_MAIN,
   playerB, "Cast Shock", true)`. B never casts Shock. Stop at turn 2
   END_TURN. Assert `assertHandCount(playerB, "Shock", 1)`,
   `assertPowerToughness(playerA, "Grizzly Bears", 3, 3)`.
7. `unattachedFlailProhibitsNothing`: A battlefield: Flail, Grizzly Bears.
   B battlefield: Mountain; B hand: Shock. Do not equip.
   `checkPlayableAbility("unattached", 1, PhaseStep.POSTCOMBAT_MAIN, playerB,
   "Cast Shock", true)`. B never casts Shock. Assert
   `assertPowerToughness(playerA, "Grizzly Bears", 2, 2)`,
   `assertHandCount(playerB, "Shock", 1)`.
8. `controllerCanStillCastSpells`: A battlefield: Flail, Grizzly Bears, 2
   Wastes; A hand: Ornithopter. Equip Grizzly Bears (wait), then
   `castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Ornithopter")` and
   wait. Assert `assertPermanentCount(playerA, "Ornithopter", 1)`,
   `assertPowerToughness(playerA, "Grizzly Bears", 3, 3)`.
