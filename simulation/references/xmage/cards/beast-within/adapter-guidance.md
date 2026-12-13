# Beast Within: {2}{G} instant. Destroy target permanent. Its controller creates a 3/3 green Beast creature token.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBeastWithinTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`,
and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turn is 1. A always has 3 Forest on the battlefield (plus extra
lands where stated) and Beast Within in hand. Cast it on turn 1 precombat main
with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within",
"<target name>")`. The token is named "Beast Token". "Grizzly Bears" is a
{1}{G} 2/2 creature, "Darksteel Myr" a 0/1 indestructible artifact creature,
"Sol Ring" an artifact, "Lightning Bolt" a {R} instant dealing 3 damage to any
target. To respond to Beast Within, cast Bolt with the stack overload
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", "Grizzly
Bears", "Beast Within", StackClause.WHILE_ON_STACK)` (`StackClause` is the nested enum
`CardTestPlayerAPIImpl.StackClause`, inherited by `CardTestPlayerBase`: use it
unqualified and do NOT import it; there is no `mage.constants.StackClause`).

## Methods

1. `destroyOpponentCreatureGivesBeast`: B battlefield Grizzly Bears. Target
   Grizzly Bears. Assert Grizzly Bears in B's graveyard (graveyard count 1),
   `assertPermanentCount(playerB, "Beast Token", 1)`,
   `assertPermanentCount(playerA, "Beast Token", 0)`, Beast Within in A's
   graveyard.
2. `beastTokenIsThreeThreeGreenBeast`: same setup and cast. Assert
   `assertPowerToughness(playerB, "Beast Token", 3, 3)`, `assertType("Beast
   Token", CardType.CREATURE, SubType.BEAST)`, `assertColor(playerB, "Beast
   Token", ObjectColor.GREEN, true)` and `ObjectColor.RED` false.
3. `destroyOwnLandGivesYouBeast`: A battlefield 3 Forest and 1 Island. Target
   A's Island. Assert Island in A's graveyard, `assertPermanentCount(playerA,
   "Beast Token", 1)`, `assertPermanentCount(playerB, "Beast Token", 0)`.
4. `indestructibleSurvivesTokenStillCreated`: B battlefield Darksteel Myr.
   Target Darksteel Myr. Assert `assertPermanentCount(playerB, "Darksteel
   Myr", 1)` and `assertPermanentCount(playerB, "Beast Token", 1)`.
5. `destroyOpponentArtifactGivesBeast`: B battlefield Sol Ring. Target Sol
   Ring. Assert Sol Ring in B's graveyard and B Beast Token count 1.
6. `targetGoneSpellDoesNothing`: A battlefield 3 Forest and 1 Mountain; A hand
   Beast Within and Lightning Bolt; B battlefield Grizzly Bears. Cast Beast
   Within targeting Grizzly Bears, then (while it is on the stack) Lightning
   Bolt targeting Grizzly Bears; Bolt resolves first. Assert Grizzly Bears in
   B's graveyard, Beast Token count 0 for both players, Beast Within in A's
   graveyard.
