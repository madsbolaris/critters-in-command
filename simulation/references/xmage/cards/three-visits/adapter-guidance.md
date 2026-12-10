Extend `org.mage.test.serverside.base.CardTestPlayerBase`; import
`mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
`org.mage.test.player.TestPlayer`. Implement every manifest method exactly.

Three Visits is a {1}{G} SORCERY. Put it in playerA's hand and two Forests on
playerA's battlefield, cast at turn 1 PRECOMBAT_MAIN using
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Three Visits")`.
It is NOT a mana ability and has NO spell targets. Supply the resolution
library choice through `addTarget(playerA, "Taiga")`, never through a fifth
castSpell argument. Use `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`,
strict choose mode and a turn 1 BEGIN_COMBAT stop. There is no optional-search
yes/no prompt and no explicit reveal action.

Pinned `FilterLandCard` supplies CardType.LAND and its static block adds
SubType.FOREST: BOTH predicates must match. There is no Basic predicate.
The one-argument SearchLibraryPutInPlayEffect defaults to tapped=false and
optional=false. Basic Forest and nonbasic Taiga enter untapped; cards without
Forest subtype are illegal. Maximum is one, not all matching Forests.
Temple Garden's own replacement still applies: explicitly decline its life
payment with `setChoice(playerA, false)`, assert tapped entry and life 20.
This payment choice is not an optional-search choice.

Use `removeAllCardsFromLibrary(playerA)` before constructing test libraries.
Use named counts rather than an unknown starting-library total:
`assertLibraryCount(playerA, "Forest", 1)` and corresponding battlefield,
hand and graveyard checks. PlayerA does not draw on turn 1; do not continue
to later draw steps. For own-library/controller tests give each player
distinct named legal lands and assert all opponent zones unchanged.
Selecting zero, including empty/no-match libraries, uses the scripted player
below. Do not use skip tokens or disable strict mode. Zero find is legal
despite mandatory search.

Observe successful, failed-find and empty-library shuffles deterministically
with opponent `Cosi's Trickster`, not by comparing randomized library order.
Call `skipInitShuffling()` in every setup after inherited reset and before
execute. This is used in pinned `IncarnationTechniqueTest.testEmrakul`;
it suppresses initialization shuffles ONLY. Queue exactly
`setChoice(playerB, true)` for the spell's trigger, resolve all stack objects,
and assert `assertCounterCount(playerB, "Cosi's Trickster",
mage.counters.CounterType.P1P1, 1)`. Exactly one trigger is expected.
For countered scenario give playerB two Islands and Counterspell, target
"Three Visits" on the stack, and expect no search, no movement and zero
Trickster counters. Queue no search or Trickster choices for a countered spell.
Do not queue a startup `false` when initialization shuffling is disabled.

Assert fetched land control with player-specific permanent counts and
untapped state with `assertTappedCount("Taiga", false, 1)` (global helper;
avoid another battlefield Taiga). Demonstrate immediate red mana by activating
Taiga after resolution using `activateAbility(1, PhaseStep.PRECOMBAT_MAIN,
playerA, "{T}: Add {R}")`, followed by `checkManaPool("fetched Taiga produced red",
1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 1)`. Taiga has TWO separate
abilities `{T}: Add {G}` and `{T}: Add {R}`, not a combined choice ability
or `"Taiga: Add {R}"`. A post-execute mana assertion at BEGIN_COMBAT sees the
drained pool. To show fetching consumes
no land play, play a separate Mountain from hand afterward and assert success.

## Exact strict-harness zero-find pattern

Preserve all 13 manifest methods. The actual engine marks this quality search
`required=false`, `notTarget=true`; a player can return false from the cards
chooseTarget callback. The pinned TestPlayer instead always demands a target
response, even with zero eligible cards. Its TARGET_SKIP handler requires
max>min and therefore rejects min=max=1. CHOICE_SKIP uses a different queue;
TARGET_CANCEL/TARGET_SKIP_ALL do not exist. This is a harness input mismatch,
not evidence that failing to find is illegal. Do not change the filter/minimum,
skip the spell effect, add a search-prevention card, or relax strict mode.

Include this adapter-local player using imports `mage.abilities.Ability`,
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

Reset both fields in fixture setup. Set `failToFind=true` ONLY for deliberate
zero find with an eligible Forest present. Empty/no-match uses the actual
empty possible-target set. Queue no target/choice response for cancellation.
Assert `cancelledSearches==1` after execute for all zero-find cases, plus real
graveyard/library/permanent and shuffle-counter assertions. Successful searches
still call superclass with `addTarget(playerA, "Taiga")`; countered spells
queue no search response and assert cancellation count zero. This supplies a
player decision only; all search/move/shuffle code is still real XMage.

## Scheduling, funding, and complete fixtures

Use helpers `prepareFixture`, `scheduleCast`, `assertResolved`; never override
execute/reset. Explicitly schedule cast and wait at PRECOMBAT_MAIN; setStopAt
must be BEGIN_COMBAT (later), then call execute exactly once. The engine pauses
before stop-step priority, so stopping at PRECOMBAT_MAIN prevents that phase's
cast. The first failed attempt's 13 graveyard-zero assertions alone cannot
identify its exact cause because only the LAST candidate is retained; do not
claim it proves a card bug. The last candidate does cast, as its game log shows.
Schedule `checkGraveyardCount("Visits resolved", 1, PhaseStep.PRECOMBAT_MAIN,
playerA, "Three Visits", 1)` after wait to prove actual main-phase resolution.

With two funding Forests and a fetched Forest, the originals are tapped and
the newly fetched one is untapped: assert tapped count 2, untapped count 1.
Do not assert three untapped Forests. For same-phase red mana, use the scheduled
check above, not the final drained mana pool. Play a separate Mountain from
hand afterward and assert its hand/battlefield delta to prove the unchanged
one-land-per-turn budget.

Clear BOTH libraries before queueing fixtures. Clearing does not undo library
cards already queued by another helper. Do not hard-code opponent total one
when a filler Island plus a scenario Forest/Mountain were added. Assert every
named card and total against the complete baseline. In owner/controller tests
use a distinct opponent legal land and check its library, hand, graveyard and
battlefield remain unchanged. Retain Temple Garden's own replacement payment
choice (false), separate from searching, and the corresponding life assertion.
