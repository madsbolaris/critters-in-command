# Generous Gift: {2}{W} instant. Destroy target permanent. Its controller creates a 3/3 green Elephant creature token.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedGenerousGiftTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`,
and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turn is 1. A always has 3 Plains on the battlefield (plus extra
lands where stated) and Generous Gift in hand. Cast it on turn 1 precombat main
with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Generous Gift",
"<target name>")`. The token is named "Elephant Token". "Grizzly Bears" is a
{1}{G} 2/2 creature, "Darksteel Myr" a 0/1 indestructible artifact creature,
"Sol Ring" an artifact, "Swords to Plowshares" a {W} instant exiling target
creature. To respond to Generous Gift, cast Swords with the stack overload
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Swords to Plowshares", "Grizzly
Bears", "Generous Gift", StackClause.WHILE_ON_STACK)` (`StackClause` is the nested enum
`CardTestPlayerAPIImpl.StackClause`, inherited by `CardTestPlayerBase`: use it
unqualified and do NOT import it; there is no `mage.constants.StackClause`).

## Methods

1. `destroyOpponentCreatureGivesElephant`: B battlefield Grizzly Bears. Target
   Grizzly Bears. Assert Grizzly Bears in B's graveyard (graveyard count 1),
   `assertPermanentCount(playerB, "Elephant Token", 1)`,
   `assertPermanentCount(playerA, "Elephant Token", 0)`, Generous Gift in A's
   graveyard.
2. `elephantTokenIsThreeThreeGreenElephant`: same setup and cast. Assert
   `assertPowerToughness(playerB, "Elephant Token", 3, 3)`, `assertType("Elephant
   Token", CardType.CREATURE, SubType.ELEPHANT)`, `assertColor(playerB, "Elephant
   Token", ObjectColor.GREEN, true)` and `ObjectColor.RED` false.
3. `destroyOwnLandGivesYouElephant`: A battlefield 3 Plains and 1 Island. Target
   A's Island. Assert Island in A's graveyard, `assertPermanentCount(playerA,
   "Elephant Token", 1)`, `assertPermanentCount(playerB, "Elephant Token", 0)`.
4. `indestructibleSurvivesTokenStillCreated`: B battlefield Darksteel Myr.
   Target Darksteel Myr. Assert `assertPermanentCount(playerB, "Darksteel
   Myr", 1)` and `assertPermanentCount(playerB, "Elephant Token", 1)`.
5. `destroyOpponentArtifactGivesElephant`: B battlefield Sol Ring. Target Sol
   Ring. Assert Sol Ring in B's graveyard and B Elephant Token count 1.
6. `targetGoneSpellDoesNothing`: A battlefield 4 Plains; A hand Generous Gift
   and Swords to Plowshares; B battlefield Grizzly Bears. Cast Generous Gift
   targeting Grizzly Bears, then (while it is on the stack) Swords to
   Plowshares targeting Grizzly Bears; Swords resolves first and exiles the
   Bears. Assert Grizzly Bears in B's exile zone (`assertExileCount(playerB,
   "Grizzly Bears", 1)`), Elephant Token count 0 for both players, Generous
   Gift in A's graveyard.
