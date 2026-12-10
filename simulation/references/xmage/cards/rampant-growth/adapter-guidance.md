Extend `org.mage.test.serverside.base.CardTestPlayerBase`; import
`mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
`org.mage.test.player.TestPlayer`. Implement every manifest method exactly.

Rampant Growth is a {1}{G} SORCERY. Cast from playerA's hand on turn 1
PRECOMBAT_MAIN with two Forests to pay. Use the non-targeting overload
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Rampant Growth")`.
Queue `addTarget(playerA, "Wastes")` as the resolution library selection,
NOT a cast-time target. Resolve using
`waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`; enable strict choose
mode and stop at turn 1 BEGIN_COMBAT. There is no "search?" choice or explicit
reveal action.

Pinned StaticFilters.FILTER_CARD_BASIC_LAND is FilterLandCard plus
SuperType.BASIC: BOTH Land and Basic required. No subtype/color restriction.
Every ordinary basic, Snow-Covered Forest and Wastes qualifies. Wastes has
no five basic land subtype and is an important positive case. Taiga fails
despite its Forest/Mountain subtypes; Command Tower also fails. A creature
cannot be selected. The effect's `(target, true, true)` means tapped=true and
textThatCard=true, not reveal=true. All fetched cards are forced tapped.
Maximum selection is one; multiple matches do not mean multiple fetches.

Use `removeAllCardsFromLibrary(playerA)` and add named library fixtures.
PlayerA does not draw on turn 1; stop before a later draw. Never rely on
default filler-library eligibility. `assertLibraryCount(playerA, name, count)`
checks each remaining named card; also assert fetched card absent from hand
and graveyard, present under playerA's control, and Growth in graveyard.
Use `assertTappedCount("Wastes", true, 1)` (global; only one such battlefield
card). With fetched Forest, payment Forests are already tapped, so either
assert all three Forests tapped or use distinct source lands and fetched name.

Intentional zero find and empty/no-match libraries use the scripted player
below, not skip tokens. This is NOT an optional search: do not queue false
for a "search?" prompt. Assert unchanged named library contents and zero fetched permanents.
For controller restriction, place a differently named basic in opponent's
library and verify it never moves; own card goes only to own battlefield.

Call `skipInitShuffling()` in every setup after inherited reset and before
execute, as in pinned `IncarnationTechniqueTest.testEmrakul`. It suppresses
initialization shuffles ONLY. For deterministic shuffle observation add opponent
`Cosi's Trickster`; queue exactly `setChoice(playerB, true)` for the spell's
optional trigger and assert exactly
one +1/+1 counter via `assertCounterCount(playerB, "Cosi's Trickster",
mage.counters.CounterType.P1P1, 1)`. Do this after successful search,
intentional fail-to-find and empty-library resolution. No random-order
assertions. For countered scenario opponent's Counterspell (two Islands)
targets Growth on stack; expect unchanged library, no fetched permanent,
Growth in graveyard and zero Trickster counters. Queue no unused search or
trigger choices for a countered spell. Do not queue an initialization `false`
when initialization shuffling is disabled.

For same-turn tapped restriction, fetch Mountain and use
`checkPlayableAbility("fetched land remains tapped", 1,
PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", false)`.
It takes exactly six arguments; do not call the ability and expect a rollback.
Then play a distinct land from hand to prove no land-play allowance was spent.

## Exact strict-harness zero-find pattern

Preserve all 17 manifest methods. Pinned TargetCardInLibrary sets required=false
and notTarget=true for Basic Land. PlayerImpl still calls chooseTarget even
when it has adjusted the minimum to zero for empty/no-match libraries.
TestPlayer demands a response; TARGET_SKIP fails for min=max=1 with a legal
basic present. CHOICE_SKIP is the wrong queue; TARGET_CANCEL and TARGET_SKIP_ALL
do not exist. This is a harness input mismatch, not a rules prohibition.
Do not disable strict mode, rewrite the target minimum/filter, bypass
searchLibrary, or replace failing to find by an effect preventing searching.

Supply the exact player cancellation response with this adapter-local class.
Imports: `mage.abilities.Ability`, `mage.cards.Cards`, `mage.constants.Outcome`,
`mage.constants.RangeOfInfluence`, `mage.game.Game`, `mage.target.TargetCard`,
`mage.target.common.TargetCardInLibrary`, `org.mage.test.player.TestComputerPlayer`,
and static `org.junit.Assert.*`.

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

Reset fields in setup; set failToFind=true ONLY for deliberate zero-find while
a legal basic remains. Empty/no-match is detected using possibleTargets.
Do not queue a target/choice for cancellation. Assert cancelledSearches==1
and all original zone/shuffle observations for each cancelled search.
Successful search still uses addTarget(playerA, "Wastes"); countered spells
queue no search response and assert cancellation count zero. The helper changes
only a player decision; real XMage performs the actual search, movement and shuffle.

## Scheduling and baseline traps in failed candidates

Never override execute/reset. Use separately named prepare/schedule/assert
helpers. Schedule cast, wait and checks at PRECOMBAT_MAIN; stop at BEGIN_COMBAT
and execute once. Stop-step priority has not run at the pause, so stopping at
PRECOMBAT_MAIN would prevent the cast. Add
`checkGraveyardCount("Growth resolved", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
"Rampant Growth", 1)` after wait. Use
`checkPlayableAbility("fetched land remains tapped", 1, PhaseStep.PRECOMBAT_MAIN,
playerA, "{T}: Add {R}", false)` for fetched Mountain. Never attempt an illegal
activation and expect rollback; never guess a combined Taiga ability.

Fetched Forest plus two funding Forests means THREE tapped Forests. The last
candidate's generic assertResolved asserts exactly two tapped Forests, so it
cannot be used unchanged for BasicForestEntersTapped: parameterize expected
payment/fetched totals or use explicit per-test assertions. Snow-Covered Forest
has a different name; its tapped count is one and ordinary Forest count is two.

Clear BOTH libraries, queue each named fixture once, and assert the full named
baseline. A common filler card plus a scenario opponent Plains makes two cards,
not one; do not adjust only totals while omitting named checks. For the controlled
ownership fixture, queue just opponent Plains and assert all its zones unchanged.
Keep Wastes, all five basic types, snow basic, Taiga/nonbasic rejection, no-match,
empty, legal zero-find, shuffle and countered cases intact. To prove land budget
schedule playLand of a separate hand land after resolution, with the normal
land play initially unused, and check hand/battlefield deltas.
