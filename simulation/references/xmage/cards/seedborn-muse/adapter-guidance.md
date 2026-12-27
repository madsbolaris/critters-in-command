# Seedborn Muse: {3}{G}{G} creature - Spirit 2/4. Untap all permanents you control during each other player's untap step.

Use this exact header, JUnit 4, and all 4 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedSeedbornMuseTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... Life totals start
at 20. Cast creature spells with `castSpell(<turn>, PhaseStep.PRECOMBAT_MAIN,
playerX, "<name>")`. If the pinned engine asks the controller to choose the
order of simultaneous identical triggers or identical replacement effects,
queue exactly the choice it asks for with `setChoice` (strict mode reports
the missing choice); do not queue choices it never asks for.

Seedborn Muse is set up with `addCard(Zone.BATTLEFIELD, playerA, "Seedborn Muse")`
(or `Zone.HAND` for method 4). Permanents added to the battlefield at setup
can attack on turn 1. Tap permanents only through real game actions:
attacking (`attack(1, playerA, "Grizzly Bears")`), paying for a real spell,
or activating a real mana ability as part of a cast. Giant Growth ({G}
instant, target creature gets +3/+3 until end of turn) is a cheap real spell
to tap a Forest. Check tapped state with
`checkPermanentTapped(<turn>, <step>, <player>, "<name>", <tapped>, <count>)`
in the step named below (never during UNTAP), and finish with
`setStopAt(...)` + `execute()`. No priority or spells during UNTAP.

## Methods

1. `untapsAllYourPermanentsOnOpponentsUntap`: A battlefield Seedborn Muse,
   Grizzly Bears, and exactly one Forest; A hand Giant Growth. Turn 1
   PRECOMBAT_MAIN: cast Giant Growth targeting Grizzly Bears (paid by the
   Forest), `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`; turn 1
   attack with Grizzly Bears (B takes 5). In turn 1 END_TURN check Grizzly
   Bears and Forest tapped (true). In turn 2 UPKEEP check both untapped
   (false). `setStopAt(2, PhaseStep.PRECOMBAT_MAIN)`. Assert B life 15.
2. `tappedSeedbornStillUntaps`: A battlefield Seedborn Muse and Grizzly Bears.
   Turn 1 attack with both Seedborn Muse and Grizzly Bears. In turn 1
   END_TURN check both tapped; in turn 2 UPKEEP check both untapped.
   `setStopAt(2, PhaseStep.PRECOMBAT_MAIN)`.
3. `opponentsPermanentsStayTapped`: A battlefield Seedborn Muse; B battlefield
   Grizzly Bears. Turn 2 B attacks with Grizzly Bears (`attack(2, playerB,
   "Grizzly Bears")`; A does not block). In turn 2 END_TURN check B's Grizzly
   Bears tapped; in turn 3 UPKEEP check B's Grizzly Bears still tapped (true).
   `setStopAt(3, PhaseStep.PRECOMBAT_MAIN)`. Assert A life 18.
4. `seedbornInHandDoesNothing`: A hand Seedborn Muse (never cast); A
   battlefield Grizzly Bears. Turn 1 attack with Grizzly Bears. In turn 2
   UPKEEP check Grizzly Bears tapped (true). `setStopAt(2,
   PhaseStep.PRECOMBAT_MAIN)`. Assert `assertHandCount(playerA, "Seedborn Muse", 1)`.
