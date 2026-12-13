# Krosan Grip: {2}{G} instant. Split second. Destroy target artifact or enchantment.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedKrosanGripTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`; methods use
`setStopAt(1, PhaseStep.END_TURN)`. Never move, tap, untap, or edit permanents,
mana, life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1. A always has Krosan Grip in hand and exactly 3 Forest on
the battlefield; cast it on turn 1 precombat main with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Krosan Grip", "<target name>")`, then
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)` for methods 1-3 and 6.
"Sol Ring" is an artifact, "Glorious Anthem" an enchantment, "Darksteel Relic"
an indestructible artifact, "Shock" a {R} instant dealing 2 damage to any
target, "Bottle Gnomes" a 1/3 artifact creature with "Sacrifice Bottle Gnomes:
You gain 3 life." and "Mountain" gives {R}.

## Split second testing pattern (XMage's own `SplitSecondTest`)

`checkPlayableAbility` does not reflect split second in the pinned checkout.
XMage's own test shows the pattern: queue the forbidden action for the other
player while Krosan Grip is still on the stack (do NOT call `waitStackResolved`
before it), then wrap `execute()` as

```java
try {
    execute();
    throw new AssertionError("expected the forbidden action to fail");
} catch (AssertionError e) {
    Assert.assertTrue(e.getMessage().contains("Can't find ability to activate command: Cast Shock"));
}
```

(`import org.junit.Assert;`). Do not make any assertion about the game state
after such a failed `execute()` (it aborts). The failing message to expect for
an activation is `Can't find ability to activate command: Sacrifice`. A's
`castSpell` for Krosan Grip is listed first and the other player's forbidden
action second, both on turn 1 precombat main. In methods 4 and 5 call
`setStrictChooseMode(true)` and `setStopAt(1, PhaseStep.END_TURN)` before the
`try`.

## Methods

1. `destroysTargetArtifact`: B battlefield Sol Ring. Cast targeting Sol Ring,
   resolve. Assert Sol Ring in B's graveyard (permanent count 0) and Krosan Grip
   in A's graveyard.
2. `destroysTargetEnchantment`: B battlefield Glorious Anthem. Cast targeting
   Glorious Anthem, resolve. Assert Glorious Anthem in B's graveyard and Krosan
   Grip in A's graveyard.
3. `indestructibleArtifactSurvives`: B battlefield Darksteel Relic. Cast
   targeting it, resolve. Assert Darksteel Relic permanent count 1 for B,
   graveyard count 0, and Krosan Grip in A's graveyard.
4. `splitSecondBlocksCastingSpells`: B battlefield Sol Ring and Mountain, B has
   Shock in hand. A casts Krosan Grip targeting Sol Ring; B then queues
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Shock", playerA)`. The
   try/catch above must see `Can't find ability to activate command: Cast
   Shock`.
5. `splitSecondBlocksActivatedAbilities`: B battlefield Sol Ring and Bottle
   Gnomes. A casts Krosan Grip targeting Sol Ring; B then queues
   `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Sacrifice")`. The
   try/catch must see `Can't find ability to activate command: Sacrifice`.
6. `splitSecondEndsAfterResolution`: same setup as method 4 (Sol Ring, Mountain,
   Shock for B). A casts Krosan Grip targeting Sol Ring and
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`; then B casts
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Shock", playerA)` with no
   try/catch (it must now succeed). Assert A's life is 18, Sol Ring in B's
   graveyard, Shock in B's graveyard, Krosan Grip in A's graveyard.
