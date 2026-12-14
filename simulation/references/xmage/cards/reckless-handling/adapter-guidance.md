# Reckless Handling: {1}{R} sorcery. "Search your library for an artifact card, reveal it, put it into your hand, shuffle, then discard a card at random. If an artifact card was discarded this way, Reckless Handling deals 2 damage to each opponent."

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedRecklessHandlingTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `setStopAt(1, PhaseStep.END_TURN)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Randomness (read first)

The discard is the pinned `player.discard(1, true, ...)` — random, NOT a
choice: nothing can or may be queued for it, and it must NOT be pinned with
`RandomUtil.setSeed` or any other trick. Every scenario is designed so its
assertions hold for every random pick (methods 1-4 have only one possible
outcome class; method 5 asserts the "damage if and only if an artifact was
discarded" relation with a Java `if`). The library is shuffled by the search;
never assert library order.

## Setup facts

Player A's turn is 1 (no draw for A on turn 1); life starts at 20. A's
battlefield always has 2 "Mountain"; cast with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Reckless Handling")`. The search uses
`TargetCardInLibrary`: choose the found card with `addTarget(playerA, "Sol
Ring")`. Card facts: "Sol Ring" {1} artifact, "Ornithopter" {0} 0/2 artifact
creature, "Memnite" {0} 1/1 artifact creature, "Island" land (not an
artifact).

## Exact adapter-local zero-find hook (methods 2 and 4)

When A's library has no artifact, the pinned strict `TestPlayer.chooseTarget(
Cards)` still demands an input (`TARGET_SKIP` fails because min=max=1). Use
the proven adapter-local pattern (no intentional fail-to-find here; only the
no-candidate case is cancelled):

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
            assertFalse(target.isRequired());
            assertTrue(target.getTargets().isEmpty());
            cancelledSearches++;
            return false;
        }
        return super.chooseTarget(outcome, cards, target, source, game);
    }
}
```

Methods 2 and 4 queue no addTarget and assert `cancelledSearches == 1` after
`execute()`; methods 1, 3, and 5 assert `cancelledSearches == 0`.

## Methods

1. `tutoredArtifactIsDiscardedAndDealsDamage`: A hand Reckless Handling only.
   A library: Island, Sol Ring, Island. `addTarget(playerA, "Sol Ring")`.
   After the search A's hand is just Sol Ring, so it is the discarded card.
   Assert `assertGraveyardCount(playerA, "Sol Ring", 1)`,
   `assertGraveyardCount(playerA, "Reckless Handling", 1)`,
   `assertHandCount(playerA, 0)`, `assertLibraryCount(playerA, 2)`,
   `assertLife(playerB, 18)`, `assertLife(playerA, 20)`.
2. `noArtifactFoundNonartifactDiscardedNoDamage`: A hand Reckless Handling and
   two Island. A library: three Island (no artifact; the hook cancels the
   search). One Island is discarded. Assert `assertGraveyardCount(playerA,
   "Island", 1)`, `assertHandCount(playerA, "Island", 1)`,
   `assertHandCount(playerA, 1)`, `assertLibraryCount(playerA, 3)`,
   `assertLife(playerB, 20)`, `cancelledSearches == 1`.
3. `handOfArtifactsAlwaysDealsDamage`: A hand Reckless Handling, Ornithopter,
   Memnite. A library: Island, Sol Ring, Island. `addTarget(playerA, "Sol
   Ring")`. Every card in hand after the search is an artifact. Assert
   `assertHandCount(playerA, 2)`, `assertGraveyardCount(playerA, 2)`
   (Reckless Handling plus exactly one of Ornithopter, Memnite, Sol Ring:
   assert the three graveyard counts for those names sum to 1),
   `assertLife(playerB, 18)`.
4. `emptyHandDiscardsNothing`: A hand Reckless Handling only. A library: two
   Island (the hook cancels the search). Nothing is discarded. Assert
   `assertHandCount(playerA, 0)`, `assertGraveyardCount(playerA, 1)`
   (Reckless Handling only), `assertLibraryCount(playerA, 2)`,
   `assertLife(playerB, 20)`, `cancelledSearches == 1`.
5. `mixedHandDamageExactlyWhenArtifactDiscarded`: A hand Reckless Handling and
   one Island. A library: Island, Sol Ring, Island. `addTarget(playerA, "Sol
   Ring")`. After the search the hand is Island and Sol Ring; one is
   discarded at random. Assert `assertHandCount(playerA, 1)`,
   `assertGraveyardCount(playerA, 2)`, then read
   `currentGame.getPlayer(playerA.getId()).getGraveyard().getCards(currentGame)`:
   if it contains a card named "Sol Ring", assert `assertLife(playerB, 18)`
   and `assertHandCount(playerA, "Island", 1)`; otherwise assert it contains
   an "Island", `assertLife(playerB, 20)`, and `assertHandCount(playerA, "Sol
   Ring", 1)`.
