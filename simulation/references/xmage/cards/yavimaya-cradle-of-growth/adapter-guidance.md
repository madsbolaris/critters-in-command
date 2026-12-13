# Yavimaya, Cradle of Growth: legendary land. "Each land is a Forest in addition to its other land types." (It has no mana ability of its own; it is a Forest through its own effect, so it taps for {G}.)

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedYavimayaCradleOfGrowthTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move,
tap, untap, or edit permanents, mana, life, the library, or the stack directly
after setup.

## Setup facts

Player A's turn is 1, B's turn is 2. Yavimaya's card name is "Yavimaya, Cradle
of Growth". XMage's `AddBasicLandTypeAllLandsEffect(SubType.FOREST)` adds the
Forest subtype and the `GreenManaAbility` ("{T}: Add {G}.") to every land on the
battlefield, both players' and Yavimaya itself. Check types with
`assertSubtype(cardName, SubType.FOREST)` / `assertNotSubtype(cardName,
SubType.FOREST)` (`import mage.constants.SubType;`). Pay green costs by casting
with `castSpell(...)` and letting XMage's normal payment tap the lands, then
`waitStackResolved(turn, step, player)`; do not use `activateManaAbility`
(several lands share the text "{T}: Add {G}"). Card facts: "Llanowar Elves"
({G} 1/1 creature), "Grizzly Bears" ({1}{G}), "Stone Rain" ({2}{R} sorcery:
destroy target land), "Sol Ring" (artifact), "Mountain", "Plains".

## Methods

1. `yavimayaItselfTapsForGreen`: A battlefield: Yavimaya, Cradle of Growth
   (only). A hand: Llanowar Elves. Cast Llanowar Elves on turn 1, wait.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Llanowar Elves on A's
   battlefield, Yavimaya tapped, `assertSubtype("Yavimaya, Cradle of Growth",
   SubType.FOREST)`.
2. `yourMountainIsAlsoAForest`: B battlefield: Yavimaya, Cradle of Growth. A
   battlefield: Mountain. A hand: Llanowar Elves. A casts Llanowar Elves on
   turn 1 (the only source is A's Mountain, which taps for {G} because B's
   Yavimaya makes it a Forest), wait. `setStopAt(1, PhaseStep.END_TURN)`.
   Assert Llanowar Elves on A's battlefield, Mountain tapped,
   `assertSubtype("Mountain", SubType.FOREST)` and `assertSubtype("Mountain",
   SubType.MOUNTAIN)`.
3. `opponentLandTapsForGreen`: A battlefield: Yavimaya, Cradle of Growth. B
   battlefield: Plains. B hand: Llanowar Elves. B casts Llanowar Elves on turn
   2 (`castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Llanowar Elves")`), wait
   for playerB. `setStopAt(2, PhaseStep.END_TURN)`. Assert Llanowar Elves on
   B's battlefield, `assertSubtype("Plains", SubType.FOREST)`.
4. `nonlandIsNotAForest`: A battlefield: Yavimaya, Cradle of Growth, Sol Ring,
   Mountain. `setStopAt(1, PhaseStep.END_TURN)`. Assert
   `assertNotSubtype("Sol Ring", SubType.FOREST)`, `assertSubtype("Mountain",
   SubType.FOREST)`, `assertSubtype("Yavimaya, Cradle of Growth",
   SubType.FOREST)`.
5. `noGreenAfterYavimayaLeaves`: A battlefield: Yavimaya, Cradle of Growth, 4
   Mountain. A hand: Stone Rain, Llanowar Elves. Cast Stone Rain targeting
   "Yavimaya, Cradle of Growth" on turn 1 precombat main, wait. Then
   `checkPlayableAbility("no green", 1, PhaseStep.POSTCOMBAT_MAIN, playerA,
   "Cast Llanowar Elves", false)`. `setStopAt(1, PhaseStep.END_TURN)`. Assert
   Yavimaya in A's graveyard, Stone Rain in A's graveyard, Llanowar Elves still
   in A's hand, `assertNotSubtype("Mountain", SubType.FOREST)`. (Whichever
   lands XMage taps for Stone Rain, the remaining Mountain makes no {G} once
   Yavimaya is gone.)
6. `landPlayedLaterIsAForest`: B battlefield: Yavimaya, Cradle of Growth. A
   hand: Plains, Llanowar Elves. `playLand(1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "Plains")`, then cast Llanowar Elves in the same step, wait.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Llanowar Elves on A's
   battlefield, Plains tapped, `assertSubtype("Plains", SubType.FOREST)`.
