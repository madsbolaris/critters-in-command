# Inventors' Fair: legendary land. At the beginning of your upkeep, if you control three or more artifacts, you gain 1 life. {T}: Add {C}. {4}, {T}, Sacrifice Inventors' Fair: Search your library for an artifact card, reveal it, put it into your hand, then shuffle. Activate only if you control three or more artifacts.

Use this exact header, JUnit 4, and all 10 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedInventorsFairTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... Life starts at
20. "Ornithopter" is a {0} 0/2 artifact creature, "Memnite" a {0} 1/1
artifact creature, "Sol Ring" a {1} artifact, "Grizzly Bears" a {1}{G} 2/2
creature (not an artifact), "Shatter" a {1}{R} instant: destroy target
artifact. The tutor's ability text starts with `{4}, {T}, Sacrifice`; use that
prefix for `activateAbility` and `checkPlayableAbility`.

Upkeep scenarios deliberately start with only TWO artifacts and cast the
third ({0}) artifact in turn 1's precombat main phase, so turn 1's upkeep
(whether or not the harness runs it) can never gain life; the first upkeep
that can trigger is turn 3's. Stop those methods at turn 3
`PhaseStep.PRECOMBAT_MAIN` (after the upkeep trigger resolved). Do not assert
hand counts in methods that reach turn 3 (A draws on turn 3).

For the tutor, put "Sol Ring" into A's library with
`addCard(Zone.LIBRARY, playerA, "Sol Ring")` and choose it with
`addTarget(playerA, "Sol Ring")`. Pay {4} with four Islands (never with the
Fair itself, which is tapped as part of the cost).

## Methods

1. `metalcraftUpkeepGainsOneLife`: A battlefield Inventors' Fair and 2
   Ornithopter; A hand Memnite. Cast Memnite turn 1 precombat main. Turn 3
   upkeep: three artifacts (Memnite is an artifact creature), so A gains 1.
   Assert A life 21, B life 20, Memnite permanent count 1. Stop turn 3
   PRECOMBAT_MAIN.
2. `noMetalcraftNoLifeGain`: A battlefield Inventors' Fair, 2 Ornithopter,
   and Grizzly Bears. No casts. Assert A life 20, B life 20. Stop turn 3
   PRECOMBAT_MAIN.
3. `opponentArtifactsDoNotCount`: A battlefield Inventors' Fair and 2
   Ornithopter; B battlefield 2 Ornithopter. No casts. Assert A life 20,
   B life 20. Stop turn 3 PRECOMBAT_MAIN.
4. `opponentUpkeepNoLifeGain`: A battlefield Inventors' Fair and 2
   Ornithopter; A hand Memnite. Cast Memnite turn 1 precombat main. Turn 2
   is B's upkeep: no trigger even though A controls three artifacts. Assert
   A life 20, B life 20, Memnite permanent count 1. Stop turn 2
   PRECOMBAT_MAIN.
5. `artifactDestroyedInResponseNoLifeGain`: A battlefield Inventors' Fair,
   2 Ornithopter, 2 Mountain; A hand Memnite and Shatter. Cast Memnite turn
   1 precombat main. At turn 3 upkeep, with the Fair's trigger on the stack,
   A casts Shatter targeting Memnite (e.g. `castSpell(3, PhaseStep.UPKEEP,
   playerA, "Shatter", "Memnite")`, which is cast while the trigger waits).
   Shatter resolves first; the intervening-if is false on resolution, so no
   life. Assert Memnite in A's graveyard, A life 20, B life 20. Stop turn 3
   PRECOMBAT_MAIN.
6. `tapsForColorless`: A battlefield Inventors' Fair only; A hand Sol Ring.
   Cast Sol Ring turn 1 precombat main (paid by the Fair's {C}). Assert Sol
   Ring permanent count 1 for A, Inventors' Fair permanent count 1 and
   tapped. Stop turn 1 END_TURN.
7. `tutorFindsArtifactWithMetalcraft`: A battlefield Inventors' Fair, 3
   Ornithopter, 4 Island; A library Sol Ring. Activate the tutor turn 1
   precombat main, choose Sol Ring. Assert Sol Ring in A's hand
   (`assertHandCount(playerA, "Sol Ring", 1)`), Inventors' Fair in A's
   graveyard and not on the battlefield, Ornithopter permanent count 3.
   Stop turn 1 END_TURN.
8. `tutorUnavailableWithoutMetalcraft`: A battlefield Inventors' Fair, 2
   Ornithopter, Grizzly Bears, 4 Island; A library Sol Ring. Check the
   tutor is NOT playable turn 1 precombat main
   (`checkPlayableAbility("no metalcraft", 1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "{4}, {T}, Sacrifice", false)`). Assert Inventors' Fair
   permanent count 1, Sol Ring hand count 0 for A. Stop turn 1 END_TURN.
9. `tutorIgnoresOpponentArtifacts`: A battlefield Inventors' Fair, 2
   Ornithopter, 4 Island; B battlefield 2 Ornithopter; A library Sol Ring.
   Check the tutor is NOT playable turn 1 precombat main (as in 8). Assert
   Inventors' Fair permanent count 1, Sol Ring hand count 0 for A. Stop
   turn 1 END_TURN.
10. `tutorResolvesAfterArtifactLeaves`: A battlefield Inventors' Fair, 3
    Ornithopter, 4 Island, 2 Mountain; A hand Shatter; A library Sol Ring.
    Activate the tutor turn 1 precombat main; with the ability on the stack,
    A casts Shatter targeting an Ornithopter in response (e.g. the
    `castSpell(turn, step, player, cardName, targetName, spellOnStack)`
    overload naming the Fair's ability, or the equivalent harness ordering).
    Shatter resolves first; the ability still resolves (the restriction is
    only checked on activation). Choose Sol Ring. Assert Ornithopter
    permanent count 2, Sol Ring in A's hand, Inventors' Fair in A's
    graveyard. Stop turn 1 END_TURN.
