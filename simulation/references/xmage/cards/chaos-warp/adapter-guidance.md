# Chaos Warp: {2}{R} instant. The owner of target permanent shuffles it into their library, then reveals the top card of their library. If it's a permanent card, they put it onto the battlefield.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedChaosWarpTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`,
and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

The shuffle is random, so every library is built during setup so the outcome
does not depend on it: call `removeAllCardsFromLibrary(player)` during setup
and then `addCard(Zone.LIBRARY, player, "<name>", n)` as stated. Player A's
turn is 1 (no draw). A always has 3 Mountain on the battlefield and Chaos Warp
in hand; cast it on turn 1 precombat main with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Chaos Warp", "<target name>")`. Where a
method first gives B a Beast token, A also has 3 Forest and Beast Within
({2}{G} instant: destroy target permanent, its controller creates a 3/3 green
"Beast Token"): cast Beast Within on B's Grizzly Bears, then
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`, then cast Chaos
Warp targeting "Beast Token". "Grizzly Bears" is a 2/2 creature, "Elvish
Visionary" a 1/1 creature with "When this enters, draw a card.", "Lightning
Bolt" a {R} instant dealing 3 damage to any target. To respond to Chaos Warp,
cast Bolt with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning
Bolt", "Grizzly Bears", "Chaos Warp", StackClause.WHILE_ON_STACK)` (`StackClause` is the nested enum
`CardTestPlayerAPIImpl.StackClause`, inherited by `CardTestPlayerBase`: use it
unqualified and do NOT import it; there is no `mage.constants.StackClause`).

## Methods

1. `onlyCardInLibraryReturns`: B library emptied; B battlefield Grizzly Bears.
   Target Grizzly Bears. Assert `assertPermanentCount(playerB, "Grizzly
   Bears", 1)`, `assertLibraryCount(playerB, 0)`, Chaos Warp in A's graveyard.
2. `landRevealedFromAllLandLibrary`: B library exactly 3 Island; B battlefield
   1 Forest (B's only permanent). Target Forest. Whatever is on top is a land
   and enters. Assert `assertPermanentCount(playerB, 1)` and
   `assertLibraryCount(playerB, 3)`.
3. `nonpermanentRevealedStaysInLibrary`: B library exactly 3 Lightning Bolt; B
   battlefield Grizzly Bears; A gives B a Beast token (see above), then Chaos
   Warp targets "Beast Token". Assert `assertPermanentCount(playerB, 0)`,
   `assertLibraryCount(playerB, "Lightning Bolt", 3)`,
   `assertLibraryCount(playerB, 3)`, `assertHandCount(playerB, 0)`.
4. `ownPermanentGoesToOwnLibrary`: A library exactly 3 Island; A battlefield 3
   Mountain and Sol Ring. Target A's Sol Ring. Assert
   `assertPermanentCount(playerA, 4)` (3 Mountain plus the revealed permanent)
   and `assertLibraryCount(playerA, 3)`.
5. `revealedCreatureEntersAndTriggers`: B library exactly 2 Elvish Visionary; B
   battlefield Grizzly Bears; A gives B a Beast token (see above), then Chaos
   Warp targets "Beast Token". Assert `assertPermanentCount(playerB, "Elvish
   Visionary", 1)`, `assertPermanentCount(playerB, "Beast Token", 0)`,
   `assertHandCount(playerB, 1)`, `assertLibraryCount(playerB, 0)`.
6. `targetGoneSpellDoesNothing`: B library exactly 3 Island; B battlefield
   Grizzly Bears; A battlefield 4 Mountain; A hand Chaos Warp and Lightning
   Bolt. Cast Chaos Warp targeting Grizzly Bears, then (while it is on the
   stack) Lightning Bolt targeting Grizzly Bears; Bolt resolves first. Assert
   Grizzly Bears in B's graveyard, `assertPermanentCount(playerB, 0)`,
   `assertLibraryCount(playerB, 3)`, Chaos Warp in A's graveyard.
