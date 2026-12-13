# Aggravated Assault: {2}{R} enchantment. "{3}{R}{R}: Untap all creatures you control. After this main phase, there is an additional combat phase followed by an additional main phase. Activate only as a sorcery."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedAggravatedAssaultTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move, tap,
untap, or edit permanents, mana, life, the library, or the stack directly after
setup.

## Setup facts

Player A's turn is 1 and 3, player B's turn is 2. Both start at 20 life.
Aggravated Assault always starts on A's battlefield (never cast it). Creatures
added to the battlefield during setup can attack on turn 1. "Grizzly Bears" is a
2/2, "Llanowar Elves" a 1/1 with "{T}: Add {G}.", "Mountain" gives {R}.

Activate with `activateAbility(<turn>, <step>, playerA, "{3}{R}{R}: Untap")`
(the rule text starts with the cost) and then
`waitStackResolved(<turn>, <step>, playerA)`. The ability uses the stack.

Additional combats follow XMage's own `WorldAtWarTest` pattern: queue one
`attack(1, playerA, "Grizzly Bears")` per combat the creature should attack in,
all before `execute()`; each declare-attackers step consumes one. Use
`checkPlayableAbility("<name>", <turn>, <step>, playerA, "{3}{R}{R}: Untap",
<true|false>)` for timing checks (it is evaluated when A has priority in that
step).

## Methods

1. `postcombatActivationGivesSecondCombat`: A battlefield: Aggravated Assault, 5
   Mountain, Grizzly Bears. Queue `attack(1, playerA, "Grizzly Bears")`, then
   activate at `(1, PhaseStep.POSTCOMBAT_MAIN)` and wait for it to resolve,
   then queue a second `attack(1, playerA, "Grizzly Bears")`.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert B's life is 16 (two hits), 5
   Mountain tapped (`assertTappedCount("Mountain", true, 5)`), and Grizzly Bears
   tapped (it attacked again after being untapped).
2. `precombatActivationUntapsManaCreature`: A battlefield: Aggravated Assault, 4
   Mountain, Llanowar Elves, Grizzly Bears. These five mana sources are exactly
   {3}{R}{R}, so paying taps all of them. Activate at `(1,
   PhaseStep.PRECOMBAT_MAIN)` and wait. Queue `attack(1, playerA, "Grizzly
   Bears")` twice (first combat and the additional combat). `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Llanowar Elves is untapped
   (`assertTapped("Llanowar Elves", false)`), 4 Mountain tapped, B's life 16.
3. `cannotActivateDuringCombat`: A battlefield: Aggravated Assault, 5 Mountain.
   `checkPlayableAbility("main", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "{3}{R}{R}: Untap", true)` and `checkPlayableAbility("combat", 1,
   PhaseStep.BEGIN_COMBAT, playerA, "{3}{R}{R}: Untap", false)`. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert 0 Mountain tapped (nothing was activated).
4. `cannotActivateOnOpponentsTurn`: A battlefield: Aggravated Assault, 5
   Mountain. `checkPlayableAbility("opponent main", 2, PhaseStep.PRECOMBAT_MAIN,
   playerA, "{3}{R}{R}: Untap", false)`. `setStopAt(2, PhaseStep.END_TURN)`.
   Assert 0 Mountain tapped.
5. `opponentsTappedCreatureStaysTapped`: A battlefield: Aggravated Assault, 4
   Mountain, Llanowar Elves. B battlefield: Grizzly Bears. B attacks on turn 2
   with `attack(2, playerB, "Grizzly Bears")` (A does not block). On turn 3 A
   activates at `(3, PhaseStep.PRECOMBAT_MAIN)` and waits (paying taps the 4
   Mountains and the Elves). `setStopAt(3, PhaseStep.BEGIN_COMBAT)`. Assert A's
   life is 18, B's Grizzly Bears is still tapped (`assertTapped("Grizzly Bears",
   true)`; it is the only Grizzly Bears), Llanowar Elves is untapped.
6. `twoActivationsGiveThreeCombats`: A battlefield: Aggravated Assault, 10
   Mountain, Grizzly Bears. Activate at `(1, PhaseStep.PRECOMBAT_MAIN)`, wait,
   activate again at `(1, PhaseStep.PRECOMBAT_MAIN)`, wait (the stack must be
   empty before the second sorcery-speed activation). Queue `attack(1, playerA,
   "Grizzly Bears")` three times. `setStopAt(1, PhaseStep.END_TURN)`. Assert B's
   life is 14 and 10 Mountain tapped.
