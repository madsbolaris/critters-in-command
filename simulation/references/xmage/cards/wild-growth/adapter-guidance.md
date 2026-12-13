# Wild Growth: {G} enchantment — Aura. Enchant land. "Whenever enchanted land is tapped for mana, its controller adds an additional {G}."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedWildGrowthTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move, tap,
untap, or edit permanents, mana, life, the library, or the stack directly after
setup.

## Setup facts

Player A's turn is 1 and 3, B's turn is 2. Cast Wild Growth with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Wild Growth", "<land
name>")` then `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. When
two lands share a name, target the land by a unique name instead (the methods
below avoid ambiguity). XMage's own `TappedForManaRelatedTest` checks Wild
Growth through `playerA.getAvailableManaTest(currentGame)` and
`assertManaOptions("{G}{G}", manaOptions)` (with `import
mage.abilities.mana.ManaOptions;` and `import org.junit.Assert;`) at a stop
where all lands are untapped, but that is a mana-options estimate; the methods
below instead tap explicitly with `activateManaAbility` and read the pool with
`checkManaPool` in the same step. Card
facts: "Grizzly Bears" ({1}{G} 2/2), "Centaur Courser" ({2}{G} 3/3), "Llanowar
Elves" (1/1, "{T}: Add {G}."), "Stone Rain" ({2}{R} sorcery: destroy target
land), "Gaea's Cradle" (legendary land, "{T}: Add {G} for each creature you
control."), "Forest" ({G}), "Mountain" ({R}).

## Methods

1. `enchantedLandAddsAdditionalGreen`: A battlefield: Forest, Mountain. A hand:
   Wild Growth, Grizzly Bears. Cast Wild Growth targeting "Mountain" (paid by the
   Forest), wait; then `castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA,
   "Grizzly Bears")` and wait: the only untapped source is the enchanted
   Mountain, which now gives {R} plus an additional {G}. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Wild Growth on A's battlefield attached to
   Mountain (permanent count 1), Grizzly Bears on A's battlefield, Mountain
   tapped.
2. `opponentsEnchantedLandGivesOpponentMana`: A battlefield: Forest. A hand:
   Wild Growth. B battlefield: Mountain. B hand: Grizzly Bears. A casts Wild
   Growth targeting B's "Mountain" on turn 1. On turn 2 B casts `castSpell(2,
   PhaseStep.PRECOMBAT_MAIN, playerB, "Grizzly Bears")` and waits: B's
   enchanted Mountain gives B {R} plus the additional {G}. `setStopAt(2,
   PhaseStep.END_TURN)`. Assert Wild Growth on A's battlefield (A controls the
   Aura), Grizzly Bears on B's battlefield.
3. `cannotEnchantCreature`: A battlefield: Llanowar Elves, Grizzly Bears (no
   lands anywhere; B has no permanents). A hand: Wild Growth.
   `checkPlayableAbility("no land", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast
   Wild Growth", false)`. `setStopAt(1, PhaseStep.END_TURN)`. Assert Wild Growth
   still in A's hand.
4. `auraGoesToGraveyardWhenLandDestroyed`: A battlefield: Forest, 3 Mountain.
   A hand: Wild Growth, Stone Rain. B battlefield: Stomping Ground. Cast Wild
   Growth targeting "Stomping Ground", wait; cast Stone Rain targeting "Stomping
   Ground", wait. `setStopAt(1, PhaseStep.END_TURN)`. Assert Stomping Ground in
   B's graveyard, Wild Growth in A's graveyard (A permanent count 0), Stone Rain
   in A's graveyard.
5. `twoWildGrowthsAddTwoAdditionalGreen`: A battlefield: 2 Forest, Mountain. A
   hand: 2 Wild Growth. Cast Wild Growth targeting "Mountain", wait; cast the
   second Wild Growth targeting "Mountain", wait (each paid by a Forest). Then
   `activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}")`
   and, in the same step, `checkManaPool("red", 1, PhaseStep.POSTCOMBAT_MAIN,
   playerA, "R", 1)` and `checkManaPool("green", 1, PhaseStep.POSTCOMBAT_MAIN,
   playerA, "G", 2)`. `setStopAt(1, PhaseStep.END_TURN)`. Assert 2 Wild Growth
   on A's battlefield, Mountain tapped, 2 Forest tapped.
6. `landProducingNoManaDoesNotTrigger`: A battlefield: Gaea's Cradle, Forest
   (no creatures anywhere). A hand: Wild Growth. Cast Wild Growth targeting
   "Gaea's Cradle" (paid by the Forest), wait. Then
   `activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G} for
   each")` and, in the same step, `checkManaPool("nothing produced", 1,
   PhaseStep.POSTCOMBAT_MAIN, playerA, "G", 0)`. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Wild Growth on A's battlefield and Gaea's
   Cradle tapped. Rules and pinned-source fact: in real play XMage's
   `ManaEffect` fires TAPPED_FOR_MANA only when the produced mana count is
   positive, so the Cradle producing nothing does not trigger Wild Growth. Do
   NOT use `getAvailableManaTest`/`assertManaOptions` here: the mana-options
   estimate (`ManaOptions`) fires the event regardless and reports `{G}{G}`
   (that is what XMage's own `TappedForManaRelatedTest` asserts), which is not
   actual mana production.
