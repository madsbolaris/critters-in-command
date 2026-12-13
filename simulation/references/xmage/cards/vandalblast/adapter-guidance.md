# Vandalblast: {R} sorcery. "Destroy target artifact you don't control. Overload {4}{R} (You may cast this spell for its overload cost. If you do, change its text by replacing all instances of "target" with "each.")"

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedVandalblastTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1,
PhaseStep.END_TURN)` and `execute()`. Never move, tap, untap, or edit
permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1; Vandalblast is in A's hand in every method. Cast it
normally with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vandalblast",
"<target name>")`; cast it overloaded with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Vandalblast with overload")` and **no**
target (XMage's own `OverloadTest` does exactly this; the overload ability's
name is "Vandalblast with overload"). Then `waitStackResolved(1,
PhaseStep.PRECOMBAT_MAIN, playerA)`. For playability checks the ability texts
are "Cast Vandalblast" (matches both, `startsWith`) and "Cast Vandalblast with
overload". Card facts: "Sol Ring" and "Mind Stone" (artifacts), "Ornithopter"
(0/2 artifact creature), "Darksteel Relic" (indestructible artifact), "Grizzly
Bears" (creature, not an artifact), "Mountain".

## Methods

1. `destroysTargetArtifactYouDontControl`: A battlefield: Mountain. B
   battlefield: Sol Ring, Mind Stone. Cast Vandalblast targeting "Sol Ring",
   wait. Assert Sol Ring in B's graveyard, Mind Stone on B's battlefield,
   Vandalblast in A's graveyard, Mountain tapped.
2. `cannotTargetOwnArtifact`: A battlefield: Mountain, Sol Ring. B
   battlefield: Grizzly Bears (no artifacts). With only one Mountain the
   overload is unaffordable and the normal cast has no legal target:
   `checkPlayableAbility("no target", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "Cast Vandalblast", false)`. Assert Vandalblast still in A's hand, Sol Ring
   on A's battlefield, Grizzly Bears on B's battlefield.
3. `overloadDestroysEachArtifactYouDontControl`: A battlefield: 5 Mountain,
   Mind Stone (A's own). B battlefield: Sol Ring, Ornithopter, Grizzly Bears.
   Cast "Vandalblast with overload", wait. Assert Sol Ring and Ornithopter in
   B's graveyard, Grizzly Bears on B's battlefield, Mind Stone on A's
   battlefield, Vandalblast in A's graveyard, 5 Mountain tapped
   (`assertTappedCount("Mountain", true, 5)`).
4. `overloadIndestructibleSurvives`: A battlefield: 5 Mountain. B battlefield:
   Darksteel Relic, Sol Ring. Cast "Vandalblast with overload", wait. Assert
   Darksteel Relic on B's battlefield, Sol Ring in B's graveyard, Vandalblast
   in A's graveyard.
5. `overloadNeedsFullCost`: A battlefield: 4 Mountain. B battlefield: Sol Ring.
   `checkPlayableAbility("overload too expensive", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Vandalblast with overload",
   false)` then, in the same step, `checkPlayableAbility("normal affordable", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Vandalblast", true)`. Then cast
   Vandalblast normally targeting "Sol Ring", wait. Assert Sol Ring in B's
   graveyard and exactly 1 Mountain tapped (`assertTappedCount("Mountain",
   true, 1)`).
6. `indestructibleTargetSurvives`: A battlefield: Mountain. B battlefield:
   Darksteel Relic. Cast Vandalblast targeting "Darksteel Relic", wait. Assert
   Darksteel Relic on B's battlefield, Vandalblast in A's graveyard.
