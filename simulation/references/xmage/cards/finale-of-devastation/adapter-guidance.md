# Finale of Devastation: {X}{G}{G} sorcery. Search your library and/or graveyard for a creature card with mana value X or less and put it onto the battlefield. If you search your library this way, shuffle. If X is 10 or more, creatures you control get +X/+X and gain haste until end of turn.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedFinaleOfDevastationTest extends CardTestPlayerBase {
```

Also `import mage.abilities.keyword.HasteAbility;` for haste assertions. Every
method calls `setStrictChooseMode(true)` and `execute()`; methods 1-5 use
`setStopAt(1, PhaseStep.END_TURN)` (before cleanup, so the until-end-of-turn
pump is still visible). Never move, tap, untap, or edit permanents, mana,
life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1 (no draw). A has Finale of Devastation in hand and the
stated number of Forest on the battlefield (exactly X + 2). Every method calls
`removeAllCardsFromLibrary(playerA)` during setup and then adds A's library
cards as stated. Cast on turn 1 precombat main with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Finale of Devastation")` and announce X
with `setChoice(playerA, "X=<n>")`. On resolution XMage asks, in order:
"Search your library ...?" (answer with `setChoice(playerA, true)` or
`setChoice(playerA, false)`); if searched, the card is picked with
`addTarget(playerA, "<card name>")`; only if no library card was found, it asks
"Search your graveyard ...?" (`setChoice(playerA, true/false)`) and the
graveyard card is picked with `setChoice(playerA, "<card name>")`. Queue the
choices in exactly that order after the X choice.

Card facts: "Ornithopter" {0} 0/2 artifact creature with flying (mana value
0); "Grizzly Bears" {1}{G} 2/2; "Centaur Courser" {2}{G} 3/3 (mana value 3);
"Craw Wurm" {4}{G}{G} 6/4; "Hill Giant" {3}{R} 3/3. Use
`assertPowerToughness(player, "<name>", p, t)` and
`assertAbility(player, "<name>", HasteAbility.getInstance(), true/false)`.

## Methods

1. `xZeroFetchesZeroManaValueCreature`: 2 Forest. A library: Ornithopter,
   Grizzly Bears. X=0; search library: yes; target Ornithopter. Assert
   `assertPermanentCount(playerA, "Ornithopter", 1)`,
   `assertLibraryCount(playerA, "Grizzly Bears", 1)`, Finale of Devastation
   in A's graveyard.
2. `smallXFetchesFromLibraryWithoutPump`: 5 Forest. A library: Centaur
   Courser, Craw Wurm. X=3; search library: yes; target Centaur Courser.
   Assert Centaur Courser permanent count 1 for A, power/toughness 3/3, no
   haste; `assertLibraryCount(playerA, "Craw Wurm", 1)`.
3. `graveyardFetchAfterDecliningLibrarySearch`: 4 Forest. A library: Craw
   Wurm. A graveyard: Grizzly Bears (`addCard(Zone.GRAVEYARD, playerA,
   "Grizzly Bears")`). X=2; search library: no; search graveyard: yes; choose
   Grizzly Bears. Assert Grizzly Bears permanent count 1 for A and
   `assertGraveyardCount(playerA, "Grizzly Bears", 0)`.
4. `xNineDoesNotPump`: 11 Forest. A battlefield Grizzly Bears. A library:
   Centaur Courser. X=9; search library: yes; target Centaur Courser. Assert
   Grizzly Bears 2/2 without haste, Centaur Courser 3/3 without haste.
5. `xTenPumpsControlledCreaturesAndGrantsHaste`: 12 Forest. A battlefield
   Grizzly Bears; B battlefield Hill Giant. A library: Craw Wurm. X=10;
   search library: yes; target Craw Wurm. Assert Grizzly Bears 12/12 with
   haste, Craw Wurm 16/14 with haste, B's Hill Giant 3/3 without haste.
6. `xTenPumpEndsAtCleanup`: same setup and choices as method 5, but
   `setStopAt(2, PhaseStep.UPKEEP)`. Assert Grizzly Bears 2/2 without haste
   and Craw Wurm 6/4 without haste.
