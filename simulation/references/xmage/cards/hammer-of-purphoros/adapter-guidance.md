# Hammer of Purphoros: {1}{R}{R} legendary enchantment artifact. Creatures you control have haste. {2}{R}, {T}, Sacrifice a land: Create a 3/3 colorless Golem enchantment artifact creature token.

Use this exact header, JUnit 4, and all 11 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHammerOfPurphorosTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, ...; life starts at 20. Put Hammer of Purphoros on
A's battlefield with `addCard(Zone.BATTLEFIELD, playerA, "Hammer of
Purphoros")`. "Grizzly Bears" is a {1}{G} 2/2 creature, "Shatter" a {1}{R}
instant: destroy target artifact. Haste is checked with
`assertAbility(player, "<name>", HasteAbility.getInstance(), true/false)`.
The Golem ability's text starts with `{2}{R}, {T}, Sacrifice a land`; use that
prefix for `activateAbility` and `checkPlayableAbility`. In XMage the
sacrifice is a cost CHOICE, not a target: pick the land with
`setChoice(playerA, "<land name>")` right after `activateAbility`
(`addTarget` leaves the choice undefined and strict mode fails). XMage pays
the mana before the sacrifice, so a land tapped for mana can still be chosen. Pay {2}{R} with
Mountains and sacrifice a different named land (Forest) unless stated.

## Methods

1. `creaturesYouControlHaveHaste`: A battlefield Hammer, 2 Forest; A hand
   Grizzly Bears. Cast Bears turn 1 precombat main, attack with Bears turn 1.
   Assert B life 18 and `assertAbility(playerA, "Grizzly Bears", haste, true)`.
2. `withoutHammerNoHaste`: A battlefield 2 Forest; A hand Grizzly Bears. Cast
   Bears turn 1. Assert `assertAbility(playerA, "Grizzly Bears", haste,
   false)`. Do not attack.
3. `opponentCreaturesNoHaste`: A battlefield Hammer; B battlefield Grizzly
   Bears. Assert B's Bears do NOT have haste.
4. `hasteEndsWhenHammerLeaves`: A battlefield Hammer, Grizzly Bears, 2
   Mountain; A hand Shatter. Cast Shatter on Hammer turn 1 precombat main.
   Assert Hammer in A's graveyard and Bears do NOT have haste.
5. `golemTokenCharacteristics`: A battlefield Hammer, 3 Mountain, Forest.
   Activate the Golem ability sacrificing Forest. Assert `assertPowerToughness(
   playerA, "Golem Token", 3, 3)`, types CREATURE, ARTIFACT, ENCHANTMENT,
   subtype GOLEM, colorless (`assertColor` false for W, U, B, R, G), Golem
   Token permanent count exactly 1.
6. `golemSacrificesChosenLand`: A battlefield Hammer, 3 Mountain, Forest,
   Plains. Activate sacrificing Forest. Assert Forest in A's graveyard, Plains
   and 3 Mountain permanent counts intact (1 and 3).
7. `golemCanSacrificeTappedLand`: A battlefield Hammer, 3 Mountain only. Pay
   with all three, sacrifice a Mountain. Assert 2 Mountain permanents, 1
   Mountain in graveyard, Golem Token count 1.
8. `golemUnavailableWithoutRedMana`: A battlefield Hammer, 3 Forest. Check
   the Golem ability is NOT playable. Assert Golem Token count 0.
9. `golemTapCostAllowsOneActivationPerTurn`: A battlefield Hammer, 6
   Mountain. Activate once, then check a second activation is NOT playable.
   Assert Golem Token count 1, Mountain permanent count 5.
10. `golemTokenHasHasteFromHammer`: A battlefield Hammer, 3 Mountain, Forest.
    Activate turn 1 precombat main sacrificing Forest, then attack with the
    Golem Token turn 1. Assert B life 17 and the Golem has haste.
11. `hammerActivatesTurnItIsCast`: A hand Hammer; A battlefield 6 Mountain,
    Forest. Cast Hammer turn 1 precombat main (3 Mountain), activate with the
    other 3 Mountain, sacrificing Forest, same turn. Assert Golem Token count 1.
