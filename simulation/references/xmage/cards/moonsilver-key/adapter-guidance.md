# Moonsilver Key: {2} artifact. "{1}, {T}, Sacrifice Moonsilver Key: Search your library for an artifact card with a mana ability or a basic land card, reveal it, put it into your hand, then shuffle."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedMoonsilverKeyTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `removeAllCardsFromLibrary(playerB)`,
`setStopAt(1, PhaseStep.END_TURN)`, and `execute()`. Never move, tap, untap,
or edit permanents, mana, life, the library, or the stack directly after
setup. Player A's turn is 1 (no draw for A on turn 1). Initialization shuffles
are suppressed by `skipInitShuffling()`; the Key's own shuffle is NOT.

## Setup facts

A's battlefield: "Moonsilver Key" and one "Mountain" (pays the {1}). B's
battlefield: "Cosi's Trickster" ("Whenever an opponent shuffles their library,
you may put a +1/+1 counter on Cosi's Trickster") to observe A's shuffle.
Activate with

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
```

Sacrifice is a cost: the Key is in A's graveyard in every method. The search
is the pinned `SearchLibraryPutInHandEffect(new TargetCardInLibrary(filter),
true)`: choose the found card with `addTarget(playerA, "<name>")`. Every
resolution shuffles A's library (found, not found, or empty), so every method
queues `setChoice(playerB, true)` for the Trickster's optional trigger and
asserts `assertCounterCount(playerB, "Cosi's Trickster",
mage.counters.CounterType.P1P1, 1)`.

Pinned filter (card-local `MoonsilverKeyPredicate`): `isLand && isBasic`, OR
`isArtifact` and the card's abilities include a `ManaAbility`.
Card facts: "Forest" basic land; "Sol Ring" {1} artifact with "{T}: Add
{C}{C}" (a mana ability); "Seat of the Synod" nonbasic artifact land with
"{T}: Add {U}"; "Ornithopter" {0} artifact creature with no mana ability;
"Wasteland" nonbasic, nonartifact land; "Llanowar Elves" nonartifact creature
with "{T}: Add {G}".

## Exact strict-harness zero-find pattern

`TargetCardInLibrary` is a not-target, non-required choice, but the pinned
strict `TestPlayer.chooseTarget(Outcome, Cards, TargetCard, Ability, Game)`
still demands an input. Use this proven adapter-local player (same as the
Farseek and Reckless Handling adapters). Imports beyond
`mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
`org.mage.test.player.TestPlayer`: `mage.abilities.Ability`,
`mage.cards.Cards`, `mage.constants.Outcome`, `mage.constants.RangeOfInfluence`,
`mage.game.Game`, `mage.target.TargetCard`,
`mage.target.common.TargetCardInLibrary`,
`org.mage.test.player.TestComputerPlayer`, `java.util.*`, and static
`org.junit.Assert.*`.

```java
private boolean failToFind;
private int cancelledSearches;
private final List<List<String>> eligible = new ArrayList<>();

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
        if (target instanceof TargetCardInLibrary && getId().equals(playerA.getId())) {
            Set<UUID> possible = target.possibleTargets(
                    target.getAffectedAbilityControllerId(getId()), source, game, cards);
            List<String> names = new ArrayList<>();
            for (UUID id : possible) {
                names.add(game.getCard(id).getName());
            }
            Collections.sort(names);
            eligible.add(names);
            if (failToFind || possible.isEmpty()) {
                assertTrue(target.isNotTarget());
                assertFalse(target.isRequired());
                assertTrue(target.getTargets().isEmpty());
                cancelledSearches++;
                return false;
            }
        }
        return super.chooseTarget(outcome, cards, target, source, game);
    }
}
```

Reset `failToFind = false`, `cancelledSearches = 0`, and `eligible.clear()` at
the start of each method. Set `failToFind = true` ONLY in method 5. Cancelled
searches queue no addTarget. Assert `eligible` exactly as stated per method
(`assertEquals(Arrays.asList(...), eligible)`; names sorted). Do not assert
library order.

## Methods

1. `findsABasicLandRevealsAndShuffles`: A library: Ornithopter, Forest,
   Wasteland. `addTarget(playerA, "Forest")`. Assert eligible ==
   `[[Forest]]`, `assertHandCount(playerA, "Forest", 1)`,
   `assertHandCount(playerA, 1)`, `assertLibraryCount(playerA, 2)`,
   `assertGraveyardCount(playerA, "Moonsilver Key", 1)`,
   `assertTapped("Mountain", true)`, `cancelledSearches == 0`, Trickster
   counter 1.
2. `findsAnArtifactWithAManaAbility`: A library: Ornithopter, Sol Ring.
   `addTarget(playerA, "Sol Ring")`. Assert eligible == `[[Sol Ring]]`,
   `assertHandCount(playerA, "Sol Ring", 1)`, `assertLibraryCount(playerA,
   "Ornithopter", 1)`, Key in graveyard, `cancelledSearches == 0`, Trickster
   counter 1.
3. `findsAnArtifactLandWithAManaAbility`: A library: Wasteland, Seat of the
   Synod. `addTarget(playerA, "Seat of the Synod")`. Assert eligible ==
   `[[Seat of the Synod]]`, `assertHandCount(playerA, "Seat of the Synod", 1)`,
   `assertLibraryCount(playerA, "Wasteland", 1)`, `cancelledSearches == 0`,
   Trickster counter 1.
4. `noEligibleCardFindsNothing`: A library: Ornithopter, Wasteland, Llanowar
   Elves (none eligible; the hook cancels). Assert eligible == `[[]]`,
   `assertHandCount(playerA, 0)`, `assertLibraryCount(playerA, 3)`, Key in
   graveyard, `cancelledSearches == 1`, Trickster counter 1.
5. `mayFailToFindWithAnEligibleCardPresent`: A library: Forest, Sol Ring.
   `failToFind = true`. Assert eligible == `[[Forest, Sol Ring]]`,
   `assertHandCount(playerA, 0)`, `assertLibraryCount(playerA, 2)`, Key in
   graveyard, `cancelledSearches == 1`, Trickster counter 1.
6. `emptyLibraryStillSacrifices`: A library empty. Assert
   `assertHandCount(playerA, 0)`, `assertLibraryCount(playerA, 0)`,
   `assertGraveyardCount(playerA, "Moonsilver Key", 1)`, `assertTapped(
   "Mountain", true)`, `cancelledSearches == 1` and eligible == `[[]]` (as
   in the pinned Farseek adapter, an empty library still reaches the strict
   cards callback, which the hook cancels), Trickster counter 1. A does not
   lose (A never draws before the stop).
