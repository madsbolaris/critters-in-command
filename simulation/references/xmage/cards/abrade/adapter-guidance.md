# Abrade: {1}{R} instant. Choose one — Abrade deals 3 damage to target creature; or destroy target artifact.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedAbradeTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`
(before cleanup, so marked damage is still visible), and `execute()`. Never
move, tap, untap, or edit permanents, mana, life, the library, or the stack
directly after setup.

## Setup facts

Player A's turn is 1. A always has 2 Mountain on the battlefield and Abrade in
hand. Choose the mode before the cast with `setModeChoice(playerA, "1")`
(damage) or `setModeChoice(playerA, "2")` (destroy artifact), then cast on
turn 1 precombat main with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA,
"Abrade", "<target name>")`. "Hill Giant" is a 3/3 creature, "Giant Spider" a
2/4 creature, "Darksteel Myr" a 0/1 indestructible artifact creature, "Sol
Ring" an artifact, "Ornithopter" a 0/2 artifact creature, "Darksteel Relic" an
indestructible noncreature artifact. Damage is checked with
`assertDamageReceived(playerB, "<name>", amount)`.

## Methods

1. `damageModeKillsThreeToughness`: B battlefield Hill Giant. Mode 1 targeting
   Hill Giant. Assert Hill Giant in B's graveyard, Abrade in A's graveyard.
2. `damageModeDealsExactlyThree`: B battlefield Giant Spider. Mode 1 targeting
   Giant Spider. Assert Giant Spider permanent count 1 for B and
   `assertDamageReceived(playerB, "Giant Spider", 3)`.
3. `damageModeIndestructibleSurvives`: B battlefield Darksteel Myr. Mode 1
   targeting Darksteel Myr. Assert Darksteel Myr permanent count 1 for B and
   graveyard count 0.
4. `destroyModeDestroysArtifact`: B battlefield Sol Ring. Mode 2 targeting Sol
   Ring. Assert Sol Ring in B's graveyard and permanent count 0.
5. `destroyModeDestroysArtifactCreature`: B battlefield Ornithopter. Mode 2
   targeting Ornithopter. Assert Ornithopter in B's graveyard.
6. `destroyModeIndestructibleArtifactSurvives`: B battlefield Darksteel Relic.
   Mode 2 targeting Darksteel Relic. Assert Darksteel Relic permanent count 1
   for B.
