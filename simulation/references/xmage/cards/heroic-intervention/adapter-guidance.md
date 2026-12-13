# Heroic Intervention: {1}{G} instant. Permanents you control gain hexproof and indestructible until end of turn.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHeroicInterventionTest extends CardTestPlayerBase {
```

Also `import mage.abilities.keyword.HexproofAbility;` and
`import mage.abilities.keyword.IndestructibleAbility;` for the ability
assertions (`assertAbility(player, "<name>", HexproofAbility.getInstance(),
true/false)`). Every method calls `setStrictChooseMode(true)` and `execute()`;
methods 1-5 use `setStopAt(1, PhaseStep.END_TURN)` or the turn stated below
(before cleanup, so the until-end-of-turn grants are still visible). Never
move, tap, untap, or edit permanents, mana, life, the library, or the stack
directly after setup.

## Setup facts

Player A has Heroic Intervention in hand and exactly 2 Forest on the battlefield
(3 lands: 2 Forest + 1 Mountain where a method says Lightning Bolt). Cast it
with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention")`
(no target, no choices) and follow with `waitStackResolved(1,
PhaseStep.PRECOMBAT_MAIN, playerA)` unless a method says otherwise. "Grizzly
Bears" is a 2/2 creature, "Hill Giant" a 3/3 creature, "Sol Ring" an
artifact, "Lightning Bolt" a {R} instant dealing 3 damage to any target.

## Methods

1. `grantsHexproofAndIndestructibleToControlledCreature`: A battlefield
   Grizzly Bears. Cast, resolve. Assert Grizzly Bears has Hexproof and
   Indestructible (both `assertAbility(..., true)`) and Heroic Intervention is
   in A's graveyard.
2. `grantsToEveryControlledPermanentType`: A battlefield Grizzly Bears and Sol
   Ring (plus the 2 Forest). Cast, resolve. Assert Hexproof and Indestructible
   on Grizzly Bears, on Sol Ring (an artifact), and on "Forest" (a land;
   `assertAbility` with the card name checks a Forest permanent A controls).
3. `opponentPermanentsUnaffected`: A battlefield Grizzly Bears; B battlefield
   Hill Giant and Forest. Cast, resolve. Assert Grizzly Bears has both
   abilities and B's Hill Giant and B's Forest have neither
   (`assertAbility(playerB, ..., false)`).
4. `hexproofFizzlesOpponentSpellCastBeforeIt`: Turn 2 is B's. A battlefield
   Grizzly Bears (2 Forest untapped on B's turn); B has Lightning Bolt in hand
   and a Mountain. On turn 2 precombat main B casts Lightning Bolt targeting
   Grizzly Bears (`castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning
   Bolt", "Grizzly Bears")`) and A responds with `castSpell(2,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention")` (B's action is
   listed first, A's second, as in XMage's `HexproofTest`). Use
   `setStopAt(2, PhaseStep.END_TURN)`. Assert Grizzly Bears permanent count 1
   for A with `assertDamageReceived(playerA, "Grizzly Bears", 0)`, Lightning
   Bolt in B's graveyard (it fizzled), Heroic Intervention in A's graveyard.
5. `indestructibleSurvivesLethalDamage`: A has 2 Forest, 1 Mountain, Heroic
   Intervention and Lightning Bolt in hand, battlefield Grizzly Bears. A casts
   Lightning Bolt targeting its own Grizzly Bears and then, as a response,
   casts Heroic Intervention (two `castSpell` calls in the same step by player
   A, Bolt first); `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`
   afterwards. Assert Grizzly Bears permanent count 1 for A,
   `assertDamageReceived(playerA, "Grizzly Bears", 3)`, graveyard count 0 for
   Grizzly Bears, Lightning Bolt and Heroic Intervention in A's graveyard (A
   can target its own hexproof creature).
6. `grantsEndAtCleanup`: A battlefield Grizzly Bears. Cast, resolve on turn 1,
   then `setStopAt(2, PhaseStep.UPKEEP)`. Assert Grizzly Bears has neither
   Hexproof nor Indestructible.
