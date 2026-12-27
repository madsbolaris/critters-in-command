# Head of the Homestead: {3}{G/W}{G/W} creature — Rabbit Citizen 3/2. "When Head of the Homestead enters, create two 1/1 white Rabbit creature tokens."

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import mage.ObjectColor;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHeadOfTheHomesteadTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. Never issue an action that is
expected to fail; use `checkPlayableAbility(label, 1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Head of the Homestead", false)`
instead. Put Head of the Homestead in A's hand with `addCard(Zone.HAND,
playerA, "Head of the Homestead")` and the lands on A's battlefield. Cast with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead")`
(let XMage pay the cost from the lands automatically), then
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN)` once for the spell and once
more for the ETB trigger (or stop at `PhaseStep.END_TURN`). The tokens are
named "Rabbit Token".

## Methods

1. `castWithWhiteCreatesTwoRabbits`: A has 5 Plains. Cast and resolve.
   `assertPermanentCount(playerA, "Head of the Homestead", 1)`,
   `assertPowerToughness(playerA, "Head of the Homestead", 3, 2)`,
   `assertPermanentCount(playerA, "Rabbit Token", 2)`,
   `assertPowerToughness(playerA, "Rabbit Token", 1, 1)`,
   `assertTappedCount("Plains", true, 5)`.
2. `castWithGreenPaysHybrid`: A has 5 Forest. Cast and resolve.
   `assertPermanentCount(playerA, "Head of the Homestead", 1)`,
   `assertPermanentCount(playerA, "Rabbit Token", 2)`,
   `assertTappedCount("Forest", true, 5)`.
3. `castWithGreenAndWhite`: A has 3 Island, 1 Forest, 1 Plains. Cast and
   resolve. `assertPermanentCount(playerA, "Head of the Homestead", 1)`,
   `assertPermanentCount(playerA, "Rabbit Token", 2)`,
   `assertTappedCount("Forest", true, 1)`, `assertTappedCount("Plains", true,
   1)`, `assertTappedCount("Island", true, 3)`.
4. `cannotCastWithOneGreenOrWhiteSource`: A has 4 Island and 1 Plains. Only
   `checkPlayableAbility("head", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast
   Head of the Homestead", false)`; stop at `PhaseStep.END_TURN`.
   `assertHandCount(playerA, "Head of the Homestead", 1)`,
   `assertPermanentCount(playerA, "Rabbit Token", 0)`.
5. `headIsGreenAndWhite`: A has 5 Plains. Cast and resolve.
   `assertColor(playerA, "Head of the Homestead", ObjectColor.GREEN, true)`,
   `assertColor(playerA, "Head of the Homestead", ObjectColor.WHITE, true)`,
   `assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true)`,
   `assertColor(playerA, "Rabbit Token", ObjectColor.GREEN, false)`.
