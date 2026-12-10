Extend `org.mage.test.serverside.base.CardTestPlayerBase`; import
`mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
`org.mage.test.player.TestPlayer`. Implement every manifest method exactly.

## Repair the retained failed adapter, without dropping tests

The first and last runnable candidates each ran all 20 methods and failed
the same seven. Keep all 20 methods and the successful eligibility/tapped/
controller/land-budget assertions; fix the following inputs:

- `ForestOnlyCardsAreRejected`, `WastesAndCommandTowerAreRejected`, and
  `EmptyLibraryStillResolvesAndShuffles`: `scheduleSearch(null)` reaches a
  strict cards chooseTarget callback, even with no legal cards. Use the
  scripted player below, queue no target, and assert cancellation count one.
- `MayFailToFindEvenWithMatchingMountainPresent` and
  `FailedFindShufflesExactlyOnce`: replace `scheduleSearch(TARGET_SKIP)` with
  `failToFind = true; scheduleSearch(null);`. Keep the matching Mountain in the
  library and every shuffle/zone assertion. Attempt two's TARGET_SKIP_ALL is
  not a real pinned constant and caused compilation failure.
- `SuccessfulSearchShufflesExactlyOnce`: the last helper queued one true
  response, but initialization's shuffle consumed it at UPKEEP, leaving no
  response for Farseek's shuffle in PRECOMBAT_MAIN.
- `CounteredFarseekDoesNotSearchOrShuffle`: the last helper queued no response,
  so initialization's shuffle already failed at UPKEEP, before countering.
  Disabling initialization shuffles with skipInitShuffling fixes BOTH observer
  cases while preserving observation of the actual spell.

In the retained `setup(String... libraryCards)` add
`failToFind = false; cancelledSearches = 0; skipInitShuffling();` before
execute. Keep strict mode. Its `scheduleSearch(String selection)` can stay
unchanged: named selections go through the real superclass, null cancellation
goes through the narrow player callback below. In
`addShuffleObserver(boolean expectSearchShuffle)` queue one true only when
expectSearchShuffle is true; with initialization disabled, do not add a false.
No test may return early or skip execute/assertions to avoid a failed input.

Farseek is a {1}{G} SORCERY. Give playerA two battlefield Forests and Farseek
in hand; cast on turn 1 PRECOMBAT_MAIN with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farseek")`.
It has NO spell targets. `addTarget(playerA, "Taiga")` supplies the library
selection at resolution, not a fifth castSpell argument. Resolve with
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`, enable strict choose
mode and stop at turn 1 BEGIN_COMBAT. Queue no optional-search or reveal choice.

Pinned filter is FilterCard plus Predicates.or(PLAINS, ISLAND, SWAMP, MOUNTAIN):
ANY ONE subtype suffices. Neither Basic nor explicit Land predicate exists.
Forest is not one of the accepted alternatives, but is NOT an exclusion:
Taiga (Forest Mountain), Tropical Island (Forest Island), Savannah (Forest
Plains), and Bayou (Forest Swamp) all qualify. Badlands matches two alternatives
and still moves only ONCE. Basic Forest, Snow-Covered Forest, Wastes, and
Command Tower do not qualify. Snow-Covered Island does. Constructor
`SearchLibraryPutInPlayEffect(target, true)` forces tapped entry; it does not
explicitly reveal and does not make searching optional. Maximum is ONE card.

Create controlled libraries with `removeAllCardsFromLibrary(playerA)` and
named `addCard(Zone.LIBRARY, ...)` fixtures. Turn 1 playerA does not draw;
avoid later draw steps. Assert exact named library deltas, fetched card under
playerA's control, absent from hand/graveyard, and Farseek in graveyard.
`assertTappedCount("Taiga", true, 1)` is global: do not add another battlefield
Taiga. Give playerB a DIFFERENT matching land when proving library ownership,
and assert opponent library and battlefield unchanged.

With an eligible card present, fail-to-find is legal using the scripted player
below, NOT TARGET_SKIP. Search itself is mandatory; never use a false yes/no
response to skip it. Empty/no-eligible libraries also use that callback.
Use `assertLibraryCount(playerA, "Mountain", 1)` to prove deliberate zero find,
and distinct illegal names for rejection scenarios.

Call `skipInitShuffling()` in setup after inherited reset and before execute,
as in pinned `IncarnationTechniqueTest.testEmrakul`. Initialization shuffles
are suppressed; spell shuffles are NOT. Observe shuffle deterministically
using opponent `Cosi's Trickster`. Queue exactly `setChoice(playerB, true)`
for the spell's optional counter trigger, resolve the entire
stack, and assert `assertCounterCount(playerB, "Cosi's Trickster",
mage.counters.CounterType.P1P1, 1)`. Expect one shuffle after successful find,
intentional zero find AND empty-library resolution. Do not assert random
library order. For countered scenario opponent has two Islands and Counterspell
targeting Farseek on stack; expect zero Trickster counters, no search/movement,
unchanged library and Farseek in graveyard. Do not queue unused search/trigger
choices in that scenario. Do not queue an initialization false when
initialization shuffling is disabled.

For immediate-mana prohibition fetch Taiga, then
`checkPlayableAbility("fetched Taiga remains tapped", 1,
PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", false)` (six arguments).
All fetched cards must be tapped, including normally untapped dual lands.
Play a distinct land from hand afterward to prove fetching spent no land play.

## Exact strict-harness zero-find pattern

Preserve all 20 manifest methods. TargetCardInLibrary marks this quality search
required=false and notTarget=true, but pinned TestPlayer.chooseTarget with Cards
requires a response even with no candidates. TARGET_SKIP rejects min=max=1
with a legal match; CHOICE_SKIP uses the wrong queue. TARGET_CANCEL and
TARGET_SKIP_ALL do not exist. This is a harness input mismatch, not a rules
prohibition. Do not weaken strict mode/scenarios, change target minima/filters,
bypass searchLibrary, or substitute a search-prevention effect.

Use this adapter-local scripted player. Imports: `mage.abilities.Ability`,
`mage.cards.Cards`, `mage.constants.Outcome`, `mage.constants.RangeOfInfluence`,
`mage.game.Game`, `mage.target.TargetCard`, `mage.target.common.TargetCardInLibrary`,
`org.mage.test.player.TestComputerPlayer`, and static `org.junit.Assert.*`.

```java
private boolean failToFind;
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
                && (failToFind || target.possibleTargets(
                        target.getAffectedAbilityControllerId(getId()),
                        source, game, cards).isEmpty())) {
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

Reset fields in setup. Set failToFind=true ONLY for intentional zero-find with
an eligible Mountain/dual present. Empty/no-match is detected from possibleTargets.
Queue no addTarget/setChoice for cancellation; assert cancelledSearches==1
after execute plus all zone and shuffle assertions. Successful searches call
superclass with the named addTarget response; countered spells queue no search
response and assert cancelledSearches==0. The helper supplies only the real
player's cancellation; XMage still executes search/move/shuffle/trigger code.

## Scheduling, mana and full baselines

Never override execute/reset. Schedule cast, wait and assertions at
PRECOMBAT_MAIN; stop at BEGIN_COMBAT (a later step) and execute once. The
stop step's priority has not run, so a PRECOMBAT_MAIN stop prevents its cast.
Add `checkGraveyardCount("Farseek resolved", 1, PhaseStep.PRECOMBAT_MAIN,
playerA, "Farseek", 1)` after wait. Do not queue an illegal mana activation.
Taiga has separate `{T}: Add {G}` and `{T}: Add {R}` abilities: use the latter
exactly for checkPlayableAbility, not `"{T}: Add {R} or {G}"` or `"Taiga: Add {R}"`.
Payment Forests are already tapped; fetched Taiga is separately tapped too.

Clear BOTH libraries and account for every queued helper/scenario fixture.
An opponent filler plus an opponent matching land is a two-card baseline;
do not assert total one or erase a scenario obligation to fit it. Prefer a
fully controlled differently named opponent legal land and named assertions
for library/hand/graveyard/battlefield deltas. Retain all four OR alternatives,
all dual positives (including Forest duals), double-match only-one movement,
snow positive, Forest/Wastes/Command Tower negatives, zero-find/empty/shuffle,
countered and same-turn tapped/land-budget scenarios. For land budget, schedule
playLand of a distinct hand land after wait with the normal land play unused,
then assert the hand/battlefield delta. No post-execute mana-pool assertion
at BEGIN_COMBAT: phase transition has drained the pool.
