# Gamble: {R} sorcery. "Search your library for a card, put that card into your hand, discard a card at random, then shuffle."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedGambleTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `setStopAt(1, PhaseStep.END_TURN)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Randomness (read first)

The discard is the pinned `DiscardControllerEffect(1, true)` -> `player.discard(1,
true, ...)`: random, NOT a choice. Nothing can or may be queued for it, and it
must NOT be pinned with `RandomUtil.setSeed` or any other trick. Every scenario
is designed so its assertions hold for every random pick (methods 1, 3, 4, 5
and 6 have one possible outcome class; method 2 asserts the exactly-one relation
with a Java `if`). The library is shuffled by the search; never assert library
order.

## Setup facts

Player A's turn is 1 (no draw for A on turn 1); life starts at 20. A's
battlefield always has 1 "Mountain" (pays {R}); cast with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Gamble")`. The search is `new
TargetCardInLibrary()` (any card): choose the found card with
`addTarget(playerA, "Sol Ring")`. Card facts: "Sol Ring" {1} artifact,
"Ornithopter" {0} 0/2 artifact creature, "Silvercoat Lion" {1}{W} 2/2 creature,
"Island" land.

## Exact adapter-local zero-find hook (methods 5 and 6)

With an empty library the pinned strict `TestPlayer.chooseTarget(Cards)` may
still be asked for the (impossible) search, or the search may be skipped
entirely; both are legal here. Use the proven adapter-local pattern that cancels
only a search with no candidate card:

Imports beyond `mage.constants.PhaseStep`, `mage.constants.Zone`,
`org.junit.Test`, `org.mage.test.player.TestPlayer`: `mage.abilities.Ability`,
`mage.cards.Cards`, `mage.constants.Outcome`, `mage.constants.RangeOfInfluence`,
`mage.game.Game`, `mage.target.TargetCard`,
`mage.target.common.TargetCardInLibrary`,
`org.mage.test.player.TestComputerPlayer`, and static `org.junit.Assert.*`.

```java
private int cancelledSearches;

@Override
protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
    return new SearchPlayer(new TestComputerPlayer(name, range));
}

private final class SearchPlayer extends TestPlayer {
    SearchPlayer(TestComputerPlayer computer) { super(computer); }
    SearchPlayer(SearchPlayer other) { super(other); }
    @Override public TestPlayer copy() { return new SearchPlayer(this); }
    @Override
    public boolean chooseTarget(Outcome outcome, Cards cards, TargetCard target,
                                Ability source, Game game) {
        if (target instanceof TargetCardInLibrary
                && getId().equals(playerA.getId())
                && target.possibleTargets(
                        target.getAffectedAbilityControllerId(getId()),
                        source, game, cards).isEmpty()) {
            assertTrue(target.isNotTarget());
            assertTrue(target.getTargets().isEmpty());
            cancelledSearches++;
            return false;
        }
        return super.chooseTarget(outcome, cards, target, source, game);
    }
}
```

Methods 5 and 6 queue no `addTarget` and assert `cancelledSearches <= 1` after
`execute()` (XMage may skip the choice on an empty library); methods 1-4 assert
`cancelledSearches == 0`. Do not assert `isRequired()` in the hook: an unqualified
"a card" search is required whenever a card exists.

## Methods

1. `tutoredCardIsTheOnlyHandCardAndIsDiscarded`: A hand Gamble only. A library:
   Island, Sol Ring, Island. `addTarget(playerA, "Sol Ring")`. After the search
   A's hand is just Sol Ring, so it is the discarded card. Assert
   `assertGraveyardCount(playerA, "Sol Ring", 1)`,
   `assertGraveyardCount(playerA, "Gamble", 1)`, `assertHandCount(playerA, 0)`,
   `assertLibraryCount(playerA, 2)`, `assertLife(playerB, 20)`,
   `assertLife(playerA, 20)`.
2. `mixedHandDiscardsExactlyOneAtRandom`: A hand Gamble and one Silvercoat Lion.
   A library: Island, Sol Ring, Island. `addTarget(playerA, "Sol Ring")`. After
   the search the hand is Silvercoat Lion and Sol Ring; one is discarded at
   random. Assert `assertHandCount(playerA, 1)`,
   `assertGraveyardCount(playerA, 2)`, `assertLibraryCount(playerA, 2)`, then read
   `currentGame.getPlayer(playerA.getId()).getGraveyard().getCards(currentGame)`:
   if it contains a card named "Sol Ring", assert `assertHandCount(playerA,
   "Silvercoat Lion", 1)`; otherwise assert it contains "Silvercoat Lion" and
   `assertHandCount(playerA, "Sol Ring", 1)`. Assert both lives 20.
3. `artifactDiscardDealsNoDamage`: A hand Gamble, Ornithopter. A library: Island,
   Sol Ring, Island. `addTarget(playerA, "Sol Ring")`. Every card in hand after
   the search is an artifact. Assert `assertHandCount(playerA, 1)`,
   `assertGraveyardCount(playerA, 2)` (Gamble plus exactly one of Ornithopter and
   Sol Ring: assert the two graveyard counts for those names sum to 1),
   `assertLife(playerB, 20)`, `assertLife(playerA, 20)`.
4. `anyCardTypeCanBeTutored`: A hand Gamble only. A library: Island,
   Silvercoat Lion, Island. `addTarget(playerA, "Silvercoat Lion")` (a creature
   card). It is the only card in hand after the search, so it is discarded.
   Assert `assertGraveyardCount(playerA, "Silvercoat Lion", 1)`,
   `assertGraveyardCount(playerA, "Gamble", 1)`, `assertHandCount(playerA, 0)`,
   `assertLibraryCount(playerA, 2)`, both lives 20.
5. `emptyLibraryFailsToFindStillDiscards`: A hand Gamble and one Silvercoat Lion.
   A library empty. Nothing is found; the Lion is the only card and is discarded.
   Assert `assertGraveyardCount(playerA, "Silvercoat Lion", 1)`,
   `assertGraveyardCount(playerA, "Gamble", 1)`, `assertHandCount(playerA, 0)`,
   `assertLibraryCount(playerA, 0)`, both lives 20, `cancelledSearches <= 1`.
6. `emptyHandAndLibraryDiscardsNothing`: A hand Gamble only. A library empty.
   Nothing is found or discarded. Assert `assertHandCount(playerA, 0)`,
   `assertGraveyardCount(playerA, 1)` (Gamble only), `assertLibraryCount(playerA,
   0)`, both lives 20, `cancelledSearches <= 1`.
