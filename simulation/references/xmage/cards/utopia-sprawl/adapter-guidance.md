# Utopia Sprawl: {G} enchantment — Aura. Enchant Forest. "As Utopia Sprawl enters, choose a color. Whenever enchanted Forest is tapped for mana, its controller adds an additional one mana of the chosen color."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedUtopiaSprawlTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move, tap,
untap, or edit permanents, mana, life, the library, or the stack directly after
setup.

## Setup facts

Player A's turn is 1, B's turn is 2. Cast Utopia Sprawl with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Utopia Sprawl", "<target name>")` then
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. The color choice is
made as it enters: `setChoice(playerA, "Red")` (or "Blue"/"Green") before the
cast resolves (the pinned `TestPlayer.choose` reads the choices queue; verify the
exact string the pinned `ChooseColorEffect` choice accepts). Tap explicitly with
`activateManaAbility` and read the pool with `checkManaPool` in the same step
(as the Wild Growth bundle does); never use `getAvailableManaTest`. When two
lands share a name target the Aura by a unique name; the methods below avoid
ambiguity. Card facts: "Forest" ({G}), "Mountain" ({R}), "Stomping Ground"
(nonbasic land, Mountain Forest), "Dryad Arbor" (land creature — Forest Dryad,
"{T}: Add {G}", 1/1), "Yavimaya, Cradle of Growth" (legendary land: "Each land
is a Forest in addition to its other land types."), "Stone Rain" ({2}{R}
sorcery: destroy target land), "Grizzly Bears".

## Methods

1. `enchantedForestAddsChosenColor`: A battlefield: Forest, Stomping Ground. A
   hand: Utopia Sprawl. `setChoice(playerA, "Red")`. Cast targeting "Forest"
   (paid by Stomping Ground), wait. Then tap the enchanted Forest with
   `activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}")`
   and, in the same step, `checkManaPool("green", 1, PhaseStep.POSTCOMBAT_MAIN,
   playerA, "G", 1)` and `checkManaPool("red", 1, PhaseStep.POSTCOMBAT_MAIN,
   playerA, "R", 1)`. `setStopAt(1, PhaseStep.END_TURN)`. Assert Utopia Sprawl on
   A's battlefield (count 1) and Forest tapped.
2. `opponentsEnchantedForestGivesOpponentMana`: A battlefield: Forest. A hand:
   Utopia Sprawl. B battlefield: Stomping Ground. `setChoice(playerA, "Blue")`. A
   casts targeting "Stomping Ground" on turn 1 (paid by the Forest), wait. On
   turn 2 B taps it: `activateManaAbility(2, PhaseStep.PRECOMBAT_MAIN, playerB,
   "{T}: Add {R}")`, and in the same step `checkManaPool("red", 2,
   PhaseStep.PRECOMBAT_MAIN, playerB, "R", 1)` and `checkManaPool("blue", 2,
   PhaseStep.PRECOMBAT_MAIN, playerB, "U", 1)`. `setStopAt(2,
   PhaseStep.END_TURN)`. Assert Utopia Sprawl on A's battlefield (A controls the
   Aura).
3. `mountainIsNotAValidTarget`: A battlefield: Mountain, Grizzly Bears, Llanowar
   Elves (1/1, "{T}: Add {G}", the {G} source). A hand: Utopia Sprawl. No
   Forest-subtype permanent exists: `checkPlayableAbility("no forest", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Utopia Sprawl", false)`.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Utopia Sprawl still in A's hand.
4. `nonbasicForestIsAValidTarget`: A battlefield: 2 Forest, Stomping Ground, Dryad
   Arbor. A hand: 2 Utopia Sprawl. `setChoice(playerA, "Green")` then
   `setChoice(playerA, "Red")`. Cast the first targeting "Stomping Ground" and
   wait, then cast the second targeting "Dryad Arbor" and wait. The two Forests pay (the {G} cost
   is paid from an untargeted Forest each time). `setStopAt(1, PhaseStep.END_TURN)`. Assert 2
   Utopia Sprawl on A's battlefield.
5. `yavimayaMakesMountainEnchantable`: A battlefield: Yavimaya, Cradle of Growth,
   Mountain. A hand: Utopia Sprawl. Choose "Blue". Cast targeting "Mountain"
   (paid by Yavimaya). Then tap the Mountain with `activateManaAbility(1,
   PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}")` and, in the same step,
   `checkManaPool("red", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "R", 1)` and
   `checkManaPool("blue", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "U", 1)`.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Utopia Sprawl on A's battlefield.
6. `auraGoesToGraveyardWhenForestIsLost`: A battlefield: 3 Mountain, Yavimaya,
   Cradle of Growth. A hand: Utopia Sprawl, Stone Rain. Choose "Red". Cast Utopia
   Sprawl targeting "Mountain", wait; cast Stone Rain targeting "Yavimaya,
   Cradle of Growth", wait. `setStopAt(1, PhaseStep.END_TURN)`. Assert Yavimaya
   in A's graveyard, Utopia Sprawl in A's graveyard (it is no longer attached to
   a Forest), Mountain still on A's battlefield.
7. `auraGoesToGraveyardWhenLandDestroyed`: A battlefield: Forest, Stomping
   Ground, 3 Mountain. A hand: Utopia Sprawl, Stone Rain. Choose "Red". Cast
   Utopia Sprawl targeting "Stomping Ground", wait; cast Stone Rain targeting
   "Stomping Ground", wait. `setStopAt(1, PhaseStep.END_TURN)`. Assert Stomping
   Ground in A's graveyard, Utopia Sprawl in A's graveyard, Stone Rain in A's
   graveyard.
