# Trumpeting Carnosaur: {4}{R}{R} Creature — Dinosaur 7/6. "Trample. When Trumpeting Carnosaur enters, discover 5. {2}{R}, Discard Trumpeting Carnosaur: It deals 3 damage to target creature or planeswalker."

Use this exact header, JUnit 4, and all 9 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedTrumpetingCarnosaurTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `setStopAt(1, PhaseStep.END_TURN)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. No `runCode`. Every choice is an
explicit `setChoice`; never rely on AI defaults.

## Discover and randomness (read first)

The pinned `DiscoverEffect(5)` exiles cards from the top of A's library one at
a time until it exiles a nonland card with mana value 5 or less. If it finds
one, `CardUtil.castSpellWithAttributesForFree` asks exactly one `chooseUse`
("Cast spell without paying its mana cost (...)?"): answer it with
`setChoice(playerA, true)` (cast it free) or `setChoice(playerA, false)` (it
then goes to A's hand). If nothing is found no choice is asked: queue nothing.
The other exiled cards go to the bottom with `putCardsOnBottomOfLibrary(...,
false)`: a RANDOM order. Nothing may be queued for that order and it must NOT
be pinned with `RandomUtil.setSeed` or any trick. Every library below is
designed so the assertions hold for every library order and every random
bottom order: never assert library order, only counts and names
(`assertLibraryCount(playerA, n)` / `assertLibraryCount(playerA, "<name>",
n)`, or the library size from `currentGame.getPlayer(playerA.getId())
.getLibrary()` with `assertEquals`).

## Setup facts

Player A's turn is 1 (no draw for A on turn 1). A casts the Carnosaur with
exactly 6 "Mountain" on the battlefield: `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Trumpeting Carnosaur")`. The discovered
card's free cast spends no mana. Library cards: "Mountain" (land), "Grizzly
Bears" {1}{G} 2/2 (mana value 2), "Air Elemental" {3}{U}{U} 4/4 flying (mana
value 5), "Craw Wurm" {4}{G}{G} 6/4 (mana value 6). Player B's creatures for
the damage ability: "Hill Giant" {3}{R} 3/3, "Air Elemental" 4/4.

The hand ability: with exactly 3 "Mountain" on A's battlefield and the
Carnosaur in A's hand, `activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA,
"{2}{R}, Discard", "<target name>")` ("{2}{R}, Discard" is a prefix of the
ability's rule text; the target is a permanent name). Check playability with
`checkPlayableAbility("<name>", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}{R},
Discard", <bool>)`.

## Methods

1. `discoverPutsTheCardIntoHand`: A battlefield 6 Mountain; hand Trumpeting
   Carnosaur; library 3 "Mountain" and 1 "Grizzly Bears". Cast the Carnosaur;
   `setChoice(playerA, false)`. Assert `assertPermanentCount(playerA,
   "Trumpeting Carnosaur", 1)`, `assertHandCount(playerA, "Grizzly Bears",
   1)`, `assertHandCount(playerA, 1)`, `assertPermanentCount(playerA, "Grizzly
   Bears", 0)`, library size 3 (all Mountains), `assertExileCount(playerA, 0)`.
2. `discoverCastsTheCardForFree`: same setup; `setChoice(playerA, true)`.
   Assert `assertPermanentCount(playerA, "Grizzly Bears", 1)`,
   `assertPermanentCount(playerA, "Trumpeting Carnosaur", 1)`,
   `assertHandCount(playerA, 0)`, library size 3, `assertExileCount(playerA,
   0)`, `assertTappedCount("Mountain", true, 6)`.
3. `discoverSkipsManaValueAboveFive`: A battlefield 6 Mountain; hand
   Trumpeting Carnosaur; library 1 "Craw Wurm", 1 "Grizzly Bears", 1
   "Mountain". Cast; `setChoice(playerA, false)`. Grizzly Bears is the only
   card discover 5 can find (Craw Wurm, if exiled first, is skipped and goes to
   the bottom). Assert `assertHandCount(playerA, "Grizzly Bears", 1)`,
   `assertHandCount(playerA, "Craw Wurm", 0)`, `assertPermanentCount(playerA,
   "Craw Wurm", 0)`, `assertLibraryCount(playerA, "Craw Wurm", 1)`, library
   size 2, `assertExileCount(playerA, 0)`.
4. `discoverTakesManaValueFive`: A battlefield 6 Mountain; hand Trumpeting
   Carnosaur; library 2 "Mountain" and 1 "Air Elemental". Cast;
   `setChoice(playerA, false)`. Assert `assertHandCount(playerA, "Air
   Elemental", 1)`, library size 2, `assertExileCount(playerA, 0)`.
5. `discoverWithOnlyLandsFindsNothing`: A battlefield 6 Mountain; hand
   Trumpeting Carnosaur; library 3 "Mountain". Cast; queue no choice. Assert
   `assertPermanentCount(playerA, "Trumpeting Carnosaur", 1)`,
   `assertHandCount(playerA, 0)`, library size 3, `assertExileCount(playerA,
   0)`.
6. `handAbilityKillsAThreeToughnessCreature`: A battlefield 3 Mountain; hand
   Trumpeting Carnosaur. B battlefield 1 "Hill Giant". Activate targeting "Hill
   Giant". Assert `assertGraveyardCount(playerA, "Trumpeting Carnosaur", 1)`,
   `assertHandCount(playerA, 0)`, `assertGraveyardCount(playerB, "Hill Giant",
   1)`, `assertPermanentCount(playerB, "Hill Giant", 0)`,
   `assertTappedCount("Mountain", true, 3)`, `assertLife(playerB, 20)`.
7. `handAbilityLeavesAFourToughnessCreature`: A battlefield 3 Mountain; hand
   Trumpeting Carnosaur. B battlefield 1 "Air Elemental". Activate targeting
   "Air Elemental". Assert `assertGraveyardCount(playerA, "Trumpeting
   Carnosaur", 1)`, `assertPermanentCount(playerB, "Air Elemental", 1)`,
   `assertGraveyardCount(playerB, "Air Elemental", 0)`.
8. `handAbilityIsNotUsableFromTheBattlefield`: A battlefield Trumpeting
   Carnosaur and 3 Mountain; A hand empty. B battlefield 1 "Hill Giant".
   `checkPlayableAbility("from battlefield", 1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "{2}{R}, Discard", false)`. Never activate. Assert
   `assertPermanentCount(playerA, "Trumpeting Carnosaur", 1)`,
   `assertPermanentCount(playerB, "Hill Giant", 1)`,
   `assertTappedCount("Mountain", false, 3)`.
9. `carnosaurIsASevenSixTrampler`: A battlefield Trumpeting Carnosaur. Do
   nothing. Assert `assertPowerToughness(playerA, "Trumpeting Carnosaur", 7,
   6)` and `assertAbility(playerA, "Trumpeting Carnosaur",
   TrampleAbility.getInstance(), true)`.

Imports: `mage.abilities.keyword.TrampleAbility`, `mage.constants.PhaseStep`,
`mage.constants.Zone`, `org.junit.Test`, plus `static
org.junit.Assert.assertEquals` if you use the library-size form.
