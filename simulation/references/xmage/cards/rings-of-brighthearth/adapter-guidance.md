# Rings of Brighthearth: {3} artifact. "Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you do, copy that ability. You may choose new targets for the copy."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedRingsOfBrighthearthTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move,
tap, untap, or edit permanents, mana, life, the library, or the stack directly
after setup. With strict choose mode, any question that is asked but not
queued fails the test — this is how "no trigger" is observed, so never queue
an extra choice "just in case".

## Setup facts

Player A's turn is 1 (no draw step for A on turn 1); player B's turn is 2.
Permanents added with `addCard(Zone.BATTLEFIELD, ...)` are not summoning sick.
Methods that draw (1, 2, 7) call `removeAllCardsFromLibrary(playerA)` and then
add exactly `addCard(Zone.LIBRARY, playerA, "Lightning Bolt", 3)`; library
order does not matter there (only counts are asserted), so
`skipInitShuffling()` is not needed.

**Activations**: `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA,
"<ability text prefix>")`, or with the target name as the extra argument
(`activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Prodigal Sorcerer
deals 1 damage", "Llanowar Elves")`) — the original ability's target is given
in the activation command, **not** with `addTarget`. Mana costs are paid
automatically from untapped Wastes ("{T}: Add {C}."); those mana abilities do
not trigger Rings. Follow each activation with `waitStackResolved(1,
PhaseStep.PRECOMBAT_MAIN, playerA)` (or the player/turn that activated).

**The trigger** (`ActivateAbilityTriggeredAbility(new DoIfCostPaid(new
CopyStackObjectEffect(), new ManaCostsImpl<>("{2}")), filter,
SetTargetPointer.SPELL)`): it has no target. On resolution the pinned
`DoIfCostPaid` asks A the yes/no question "Pay {2}...?" — answer with
`setChoice(playerA, true)` or `setChoice(playerA, false)`. If A pays, the
pinned `CopyStackObjectEffect` copies the activated ability (from the stack, or
its last known information if it already left) with `chooseNewTargets = true`:
- **Targeted ability**: for each target the pinned
  `StackObjectImpl.chooseNewTarget` asks A the yes/no question "Change this 1
  of 1 target: ...?" — `setChoice(playerA, false)` keeps the target;
  `setChoice(playerA, true)` then picks the new target through
  `chooseTarget`, which the pinned `TestPlayer` answers **from the targets
  queue: `addTarget(playerA, "<name>")`**.
- **Untargeted ability**: nothing more is asked.
Queue A's choices in that order (pay, then change-target) before `execute()`.
Copies are not activated, so they never trigger Rings.

Card facts: "Pyrite Spellbomb" ({1} artifact: "{R}, Sacrifice Pyrite
Spellbomb: It deals 2 damage to any target." and "{1}, Sacrifice Pyrite
Spellbomb: Draw a card." — use the prefix `"{1}, Sacrifice"`), "Prodigal
Sorcerer" (1/1 creature: "{T}: Prodigal Sorcerer deals 1 damage to any
target."), "Llanowar Elves" and "Elvish Mystic" (1/1 creatures), "Wastes"
(basic land: "{T}: Add {C}."), "Lightning Bolt" (instant).

## Methods

1. `payCopiesTheActivatedAbility`: A battlefield: Rings of Brighthearth,
   Pyrite Spellbomb, Wastes x3. Activate `"{1}, Sacrifice"` (Spellbomb is
   sacrificed as a cost). Queue `setChoice(playerA, true)`. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert A hand count 2 (both draws: the copy resolves
   from last known information), Pyrite Spellbomb in A's graveyard (count 1),
   `assertTappedCount("Wastes", true, 3)`, A library count 1.
2. `declineMakesNoCopy`: same setup; queue `setChoice(playerA, false)`.
   Assert A hand count 1, Pyrite Spellbomb in A's graveyard,
   `assertTappedCount("Wastes", true, 1)` and `assertTappedCount("Wastes",
   false, 2)`, A library count 2.
3. `manaAbilityDoesNotTrigger`: A battlefield: Rings of Brighthearth, Wastes
   x2. `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add
   {C}")`. Queue nothing (strict mode fails if Rings asks). `setStopAt(1,
   PhaseStep.BEGIN_COMBAT)`. Assert `assertTappedCount("Wastes", true, 1)` and
   `assertTappedCount("Wastes", false, 1)`, A graveyard count 0.
4. `copyKeepsTheOriginalTarget`: A battlefield: Rings of Brighthearth,
   Prodigal Sorcerer, Wastes x2. B battlefield: Llanowar Elves, Elvish Mystic.
   Activate `"{T}: Prodigal Sorcerer deals 1 damage"` targeting "Llanowar
   Elves". Queue `setChoice(playerA, true)` (pay), `setChoice(playerA, false)`
   (keep the target). The copy kills Llanowar Elves; the original then has an
   illegal target. `setStopAt(1, PhaseStep.END_TURN)`. Assert Llanowar Elves
   in B's graveyard (count 1), Elvish Mystic on B's battlefield (count 1), B
   life 20, `assertTappedCount("Wastes", true, 2)`.
5. `copyMayChooseANewTarget`: same setup as method 4. Queue
   `setChoice(playerA, true)` (pay), `setChoice(playerA, true)` (change the
   target), `addTarget(playerA, "Elvish Mystic")`. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Llanowar Elves and Elvish Mystic each in B's
   graveyard (count 1 each), B battlefield has neither, B life 20.
6. `opponentActivationDoesNotTrigger`: A battlefield: Rings of Brighthearth,
   Wastes x2, Llanowar Elves. B battlefield: Prodigal Sorcerer.
   `activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Prodigal
   Sorcerer deals 1 damage", "Llanowar Elves")`, then `waitStackResolved(2,
   PhaseStep.PRECOMBAT_MAIN, playerB)`. Queue nothing for A (strict mode fails
   if Rings asks). `setStopAt(2, PhaseStep.END_TURN)`. Assert Llanowar Elves in
   A's graveyard (count 1), `assertTappedCount("Wastes", false, 2)`,
   `assertTapped("Prodigal Sorcerer", true)`.
7. `twoRingsCopyTwice`: A battlefield: Rings of Brighthearth x2
   (`addCard(..., "Rings of Brighthearth", 2)`), Pyrite Spellbomb, Wastes x5.
   Activate `"{1}, Sacrifice"`. Queue `setChoice(playerA, true)` twice (one per
   trigger; no further question, since copies do not trigger Rings).
   `setStopAt(1, PhaseStep.END_TURN)`. Assert A hand count 3, A library count
   0, `assertTappedCount("Wastes", true, 5)`, Pyrite Spellbomb in A's
   graveyard.
