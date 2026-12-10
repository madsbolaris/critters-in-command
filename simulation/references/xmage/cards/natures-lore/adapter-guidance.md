Extend `org.mage.test.serverside.base.CardTestPlayerBase`; import
`mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
`org.mage.test.player.TestPlayer`. Implement every manifest method exactly.

Nature's Lore is a {1}{G} SORCERY, not a mana ability. Cast from hand on playerA's
turn 1 PRECOMBAT_MAIN with two battlefield Forests. Use the FOUR-argument
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Nature's Lore")`.
The spell has NO targets: do NOT pass a fetched card as castSpell's target.
`addTarget(playerA, "Taiga")` supplies the library-selection response at
resolution; this harness API name does not make the spell targeting.
Use `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`,
`setStrictChooseMode(true)`, and stop at turn 1 BEGIN_COMBAT.
No "search?" yes/no choice and no explicit reveal choice are required.

Pinned semantics: `FilterCard` adds ONLY `SubType.FOREST`; there is no explicit
Land or Basic predicate. `SearchLibraryPutInPlayEffect(target, false, true)`
means untapped entry and the wording "that card": the third argument is NOT
reveal. The effect does not override a fetched land's own entry replacements.
Taiga is a legal nonbasic Forest and enters untapped. Temple Garden has its
own optional payment: in the replacement scenario queue `setChoice(playerA,
false)` ONLY for Temple Garden's payment, then assert tapped and life 20.
Mountain-only and Command Tower are illegal. Selection maximum is one.

Make controlled libraries with `removeAllCardsFromLibrary(playerA)` and
`addCard(Zone.LIBRARY, playerA, name, count)`; never rely on default filler
cards or opening-library randomness. Clear playerB's library only when needed.
Turn 1's starting player does not draw; stop before later draw steps.
For zero-find/empty/no-match cases use the scripted player below, NOT skip
tokens. Assert the spell in graveyard, no fetched permanent, and
the eligible card still in library using
`assertLibraryCount(playerA, "Forest", 1)`. This is mandatory search with legal
zero find, NOT an optional search choice.

Call `skipInitShuffling()` in every setup, after inherited reset and before
`execute()`. This suppresses ONLY initialization shuffles, not spell shuffles.
The pinned successful `IncarnationTechniqueTest.testEmrakul` uses this API.
For shuffle scenarios add opponent `Cosi's Trickster` to battlefield before
casting, queue exactly `setChoice(playerB, true)` for its optional counter trigger,
resolve the entire stack, and assert
`assertCounterCount(playerB, "Cosi's Trickster", mage.counters.CounterType.P1P1, 1)`.
This observes exactly one shuffle without random-order assumptions, including
intentional fail-to-find and an empty library. Add no other search/shuffle
effects. For countered scenario playerB has two Islands and Counterspell;
cast it targeting "Nature's Lore" while Lore is on stack. Expect zero Trickster
counters and an unchanged library; do not queue Lore selection or trigger
choices when countered. In particular, do NOT queue a startup `false` with
`skipInitShuffling()`; it would consume the spell's trigger instead.

Assert own/opponent library, battlefield, hand and graveyard deltas explicitly.
`assertTappedCount("Taiga", false, 1)` is global: do not put another Taiga on the
battlefield. Use `assertPermanentCount(playerA, "Taiga", 1)` for control.
Taiga has TWO distinct abilities: `{T}: Add {G}` and `{T}: Add {R}`.
After `waitStackResolved`, use
`activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}")`, then
`checkManaPool("fetched Taiga produced red", 1, PhaseStep.PRECOMBAT_MAIN,
playerA, "R", 1)`. Do not use `"Taiga: Add {R}"` or `"{T}: Add {R} or {G}"`.
Post-execute mana assertions at BEGIN_COMBAT see a drained pool. Verify the land-play
allowance by playing a separate Mountain from hand in the same main phase,
then asserting it reached battlefield. Fetching is not playing a land.

## Exact strict-harness zero-find pattern

Preserve all 13 manifest methods and every assertion obligation. The pinned
engine allows cancel: `TargetCardInLibrary` has `required=false` and
`notTarget=true`. But `TestPlayer.chooseTarget(Outcome, Cards, TargetCard, ...)`
always demands a response, even when the library has no candidates.
`TARGET_SKIP` rejects min=max=1; `CHOICE_SKIP` is for a different queue;
`TARGET_CANCEL` and `TARGET_SKIP_ALL` DO NOT EXIST. This is a harness/oracle
input mismatch, not a card-rule mismatch. Do not disable strict mode, alter
the target minimum/filter, bypass `searchLibrary`, or replace failed-find by
a search-prevention effect.

Include this adapter-local scripted player. Required imports:
`mage.abilities.Ability`, `mage.cards.Cards`, `mage.constants.Outcome`,
`mage.constants.RangeOfInfluence`, `mage.game.Game`, `mage.target.TargetCard`,
`mage.target.common.TargetCardInLibrary`, `org.mage.test.player.TestComputerPlayer`,
and static `org.junit.Assert.*`. This overrides only the player's legal
cancel response; all search, move, shuffle and trigger code remains real XMage.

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

Reset `failToFind=false; cancelledSearches=0;` in setup. Set `failToFind=true`
ONLY for deliberate zero find while a legal Forest remains. Empty/no-match
is handled by the empty possible-target set. Queue NO addTarget/setChoice
response for any cancellation. After execute assert `cancelledSearches == 1`
for these cases, plus unchanged library contents and shuffle counter when
required. Successful selection still uses `addTarget(playerA, "Taiga")`;
countered scenarios assert `cancelledSearches == 0` and queue no selection.

## Scheduling and fixture baselines

Use distinct helpers `prepareFixture`, `scheduleCast`, `assertResolved`;
never override `execute()`/`reset()`. Schedule at PRECOMBAT_MAIN and stop at
BEGIN_COMBAT, a LATER step: the engine pauses before a stop step's priority.
Call `execute()` exactly once. Add a scheduled
`checkGraveyardCount("Lore resolved", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
"Nature's Lore", 1)` after `waitStackResolved`. Do not stop at PRECOMBAT_MAIN
to preserve mana; use in-phase `checkManaPool` instead.

Clear BOTH players' libraries; add each fixture exactly once. Clearing deck
cards does not remove extra fixtures queued by a common helper. The failed
opponent-count test expected one card despite a two-card baseline. Assert
every named baseline card unchanged; only assert a total after counting ALL
helper and scenario additions. For a fully controlled one-Forest opponent
library, clear it and queue only that Forest, not a filler Island as well.
Do not confuse original payment Forests with the fetched Forest: after payment
the two original Forests are tapped, and the third Forest alone is untapped.
Assert `assertTappedCount("Forest", true, 2)` AND
`assertTappedCount("Forest", false, 1)`, not three untapped Forests.
For land budget, schedule `playLand(..., "Mountain")` after resolution with
Mountain already in hand, then assert hand count zero and battlefield count
one. Keep exactly one unused normal land play before fetching.
