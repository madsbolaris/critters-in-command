# Awaken the Woods: {X}{G}{G} sorcery. Create X 1/1 green Forest Dryad land creature tokens.

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedAwakenTheWoodsTest extends CardTestPlayerBase {
```

Also `import mage.abilities.mana.GreenManaAbility;` for the ability assertion.
Every method calls `setStrictChooseMode(true)`, `setStopAt(1, PhaseStep.END_TURN)`,
and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A has Awaken the Woods in hand and exactly X + 2 Forest on the
battlefield. Cast it on turn 1 precombat main with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Awaken the Woods")` and announce X with
`setChoice(playerA, "X=<n>")`, then `waitStackResolved(1,
PhaseStep.PRECOMBAT_MAIN, playerA)`. The tokens are named "Forest Dryad
Token". "Grizzly Bears" is a {1}{G} 2/2 creature, "Llanowar Elves" a {G} 1/1
creature.

## Methods

1. `xZeroCreatesNoTokens`: 2 Forest, X=0. Assert Forest Dryad Token count 0 for
   both players and Awaken the Woods in A's graveyard.
2. `xTwoCreatesTwoForestDryadLandCreatures`: 4 Forest, X=2. Assert
   `assertPermanentCount(playerA, "Forest Dryad Token", 2)`,
   `assertPowerToughness(playerA, "Forest Dryad Token", 1, 1)`,
   `assertType("Forest Dryad Token", CardType.LAND, true)` and
   `assertType("Forest Dryad Token", CardType.CREATURE, true)`,
   `assertType("Forest Dryad Token", CardType.CREATURE, SubType.DRYAD)` and
   `assertType("Forest Dryad Token", CardType.LAND, SubType.FOREST)`,
   `assertColor(playerA, "Forest Dryad Token", ObjectColor.GREEN, true)` and
   `ObjectColor.WHITE` false.
3. `tokenHasGreenManaAbility`: 3 Forest, X=1. Assert
   `assertAbility(playerA, "Forest Dryad Token", new GreenManaAbility(), true)`.
4. `summoningSickDryadCannotPayForSpells`: 3 Forest, X=1; A hand also Llanowar
   Elves. After Awaken the Woods resolves (all 3 Forest are tapped for it, the
   Dryad is summoning sick), use `checkPlayableAbility("elves not castable", 1,
   PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Llanowar Elves", false)`. Assert
   Forest Dryad Token count 1 for A.
5. `tokensGoToTheCasterOnly`: 5 Forest, X=3; B battlefield Grizzly Bears. Assert
   A Forest Dryad Token count 3, B Forest Dryad Token count 0, and Grizzly Bears
   permanent count 1 for B.
