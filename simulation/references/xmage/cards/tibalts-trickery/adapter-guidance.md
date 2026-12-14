# Tibalt's Trickery: {1}{R} instant. "Counter target spell. Choose 1, 2, or 3 at random. Its controller mills that many cards, then exiles cards from the top of their library until they exile a nonland card with a different name than that spell. They may cast that card without paying its mana cost. Then they put the exiled cards on the bottom of their library in a random order."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedTibaltsTrickeryTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `setStopAt(1, PhaseStep.END_TURN)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Randomness (read first)

The pinned effect calls `RandomUtil.nextInt(3) + 1` (mill 1, 2, or 3) and
puts the exiled cards on the bottom in a random order. These are NOT choices:
nothing can or may be queued for them, and they must NOT be pinned with
`RandomUtil.setSeed` or any other trick. Every scenario below is designed so
its assertions hold for all three random numbers and every bottom order. Never
assert the mill count, the graveyard size, or the library size alone; assert
the invariants listed per method. Count A's "Island" cards in the graveyard
with

```java
long milled = currentGame.getPlayer(playerA.getId()).getGraveyard().getCards(currentGame)
        .stream().filter(card -> card.getName().equals("Island")).count();
```

and assert `1 <= milled <= 3` with `Assert.assertTrue` where stated (import
`org.junit.Assert`). Library size: `currentGame.getPlayer(playerA.getId()).getLibrary().size()`.

## Setup facts

Player A's turn is 1 (no draw step for A on turn 1). Player A casts both the
spell that gets countered and Tibalt's Trickery, so A is the countered spell's
controller: A's library is milled and exiled, and A answers the free-cast
question. **Library order**: with `skipInitShuffling()`, each
`addCard(Zone.LIBRARY, playerA, ...)` goes on top in call order, so the LAST
card added is the TOP card. This guidance lists libraries top first; add them
in the reverse order. A's library contains only the cards listed.

Casting: A's battlefield always has 2 "Forest" and 2 "Mountain" (plus extras
stated per method). Cast the spell first, then respond with Trickery naming
the spell as both target and spell-on-stack:

```java
castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Grizzly Bears");
```

The free cast is the pinned `controller.chooseUse(Outcome.PlayForFree, "Cast
<card> for free?", ...)`: answer with `setChoice(playerA, true)` or
`setChoice(playerA, false)`. When no nonland card with a different name is
exiled, NOTHING is asked: queue no choice. The cast card is a creature with a
single spell ability (no further prompt). Queue every choice before
`execute()`.

Card facts: "Grizzly Bears" {1}{G} 2/2 creature, "Silvercoat Lion" {1}{W} 2/2
creature, "Memnite" {0} 1/1 artifact creature, "Abrupt Decay" {B}{G} instant
("This spell can't be countered. Destroy target nonland permanent with mana
value 3 or less."), "Sol Ring" {1} artifact, "Island" land.

## Methods

1. `countersMillsAndCastsFirstNonlandFree`: A hand Grizzly Bears, Tibalt's
   Trickery. A library top first: Island, Island, Island, Silvercoat Lion,
   Island, Island. Cast as above; `setChoice(playerA, true)`. Whatever the
   random number, the three top Islands are milled or exiled-then-bottomed,
   the Lion is cast, and the last two Islands stay. Assert: Grizzly Bears in
   A's graveyard 1 (countered), Tibalt's Trickery in A's graveyard 1,
   `assertPermanentCount(playerA, "Silvercoat Lion", 1)`,
   `assertExileCount(playerA, 0)`, `assertLibraryCount(playerA, "Silvercoat
   Lion", 0)`, `1 <= milled <= 3`, and A's library size equals `5 - milled`.
2. `decliningTheCastBottomsTheCardToo`: same hand and library;
   `setChoice(playerA, false)`. Assert: Grizzly Bears in A's graveyard 1,
   `assertPermanentCount(playerA, "Silvercoat Lion", 0)`,
   `assertLibraryCount(playerA, "Silvercoat Lion", 1)`,
   `assertExileCount(playerA, 0)`, `1 <= milled <= 3`, library size `6 -
   milled`.
3. `cardWithTheSpellsNameIsSkipped`: A hand Grizzly Bears, Tibalt's Trickery.
   A library top first: Island, Island, Island, Grizzly Bears, Silvercoat
   Lion, Island. The library's Grizzly Bears has the countered spell's name,
   so the exiling continues to the Lion. `setChoice(playerA, true)`. Assert:
   `assertGraveyardCount(playerA, "Grizzly Bears", 1)` (the countered one),
   `assertLibraryCount(playerA, "Grizzly Bears", 1)` (the skipped one,
   bottomed), `assertPermanentCount(playerA, "Grizzly Bears", 0)`,
   `assertPermanentCount(playerA, "Silvercoat Lion", 1)`,
   `assertExileCount(playerA, 0)`, `1 <= milled <= 3`, library size `5 -
   milled`.
4. `onlyLandsNothingIsCast`: A hand Grizzly Bears, Tibalt's Trickery. A
   library: five Island. Queue NO choice (nothing can be cast; strict mode
   fails if anything is asked). Assert: Grizzly Bears in A's graveyard 1,
   `assertPermanentCount(playerA, "Grizzly Bears", 0)`,
   `assertExileCount(playerA, 0)`, `1 <= milled <= 3`, library size `5 -
   milled`.
5. `shortLibraryRunsOut`: A hand Grizzly Bears, Tibalt's Trickery. A library:
   two Island. Queue NO choice. The mill takes at most two; anything left is
   exiled then bottomed. Assert: Grizzly Bears in A's graveyard 1,
   `assertExileCount(playerA, 0)`, `milled` is 1 or 2 (`1 <= milled <= 2`),
   library size `2 - milled`, and A has not lost (stop is turn 1, A never
   draws).
6. `uncounterableSpellStillTriggersTheRest`: A battlefield additionally 1
   "Swamp" (so A has Swamp, 2 Forest, 2 Mountain); B battlefield "Sol Ring".
   A hand Abrupt Decay, Tibalt's Trickery. A library top first: Island,
   Island, Island, Silvercoat Lion, Island. `castSpell(1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Abrupt Decay", "Sol Ring")`, then
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery",
   "Abrupt Decay", "Abrupt Decay")`; `setChoice(playerA, true)`. The counter
   does nothing, but the pinned effect still mills, exiles, and offers the
   Lion; then Abrupt Decay resolves. Assert: `assertGraveyardCount(playerB,
   "Sol Ring", 1)`, `assertGraveyardCount(playerA, "Abrupt Decay", 1)`,
   `assertPermanentCount(playerA, "Silvercoat Lion", 1)`,
   `assertExileCount(playerA, 0)`, `1 <= milled <= 3`, library size `4 -
   milled`.
7. `targetAlreadyCounteredDoesNothing`: A battlefield 2 Forest and 4 Mountain
   (instead of 2 Mountain). A hand Grizzly Bears and two Tibalt's Trickery.
   A library top first: Island, Island, Island, Silvercoat Lion, Island,
   Island, Island, Memnite. Cast Grizzly Bears; cast the first Trickery
   targeting it (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's
   Trickery", "Grizzly Bears", "Grizzly Bears")`); then cast the second
   Trickery targeting it too, waiting for the first Trickery on the stack
   (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery",
   "Grizzly Bears", "Tibalt's Trickery")`). The second resolves first:
   counters the Bears, mills, exiles to the Lion; answer
   `setChoice(playerA, false)` (exactly ONE choice queued). The first
   Trickery's target is gone, so it does nothing: no second mill or exile and
   no second question (strict mode would fail on an unanswered one, since
   Memnite or the Lion would be found). Assert:
   `assertGraveyardCount(playerA, "Tibalt's Trickery", 2)`, Grizzly Bears in
   A's graveyard 1, `assertLibraryCount(playerA, "Silvercoat Lion", 1)`,
   `assertLibraryCount(playerA, "Memnite", 1)`, `assertExileCount(playerA,
   0)`, `1 <= milled <= 3`, library size `8 - milled`.
