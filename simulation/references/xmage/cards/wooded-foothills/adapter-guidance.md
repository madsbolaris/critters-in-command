# Wooded Foothills: pinned strict XMage adapter

Implement every method in scenarios.json as a public JUnit 4 `@Test` method in
`org.mage.test.cards.cic.CicGeneratedWoodedFoothillsTest`, extending
`org.mage.test.serverside.base.CardTestCommanderDuelBase`. These are runnable behavior
tests, not definition assertions. Use the SDK-supplied source, manifest and
harness signatures; output only Java. No filesystem/process/network access,
commands, Maven, reflection, external source reads, engine edits or skipped
tests in the adapter. Do not override execute/reset or disable strict mode.

## Mandatory Commander harness and Java 8 compatibility

The regular game rejects Zone.COMMAND. Use the metadata's CommanderDuel base
for EVERY method. Before inherited setup creates players, remove the default
Ob Nixilis deck commander with this public constructor (the proven Tower recipe):

```java
public CicGeneratedWoodedFoothillsTest() {
    super();
    deckNameA = "RB Aggro.dck";
    deckNameB = "RB Aggro.dck";
}
```

Each test's shared setup explicitly sets BOTH players to 20 life, clears BOTH
libraries, and adds one `Isamaru, Hound of Konda` in Zone.COMMAND for EACH player.
These are real commander registrations; do not manually add commander IDs or
use the default black commander. One-life recipes override A to 1 AFTER setup.
The Maven target is Java 8: use
`findFirst().orElseThrow(() -> new AssertionError("missing fixture"))`,
never the no-argument Optional overload. For a named battlefield fixture use
the HARNESS `getPermanent("Wooded Foothills", playerA)`; `game.getPermanent` takes a UUID,
not a String. `Card` has no no-argument getZone: use `game.getState().getZone(id)`.
The exact player method is `getCommandersIds()` (plural Commanders), not
getCommanderId/getCommanderIds. Never emit direct tap/untap mutations, including
setTapped or .tap calls; the SDK prohibition also applies to Java comments.

Pinned commit: `9baa6fdd2c78aa525b21b42a637c418c272999c2`.
The card uses FetchLandActivatedAbility(MOUNTAIN, FOREST). Its two-argument
helper delegates to withDamage=true, but this is **PayLifeCost(1), NOT damage**.
It is a battlefield **nonmana activated ability**, uses the stack, and costs
tap THIS source, pay one life, sacrifice THIS source. All costs are paid before
resolution. The helper uses **FilterCard**, not FilterLandCard: Mountain OR
Forest is the only quality restriction; neither Basic nor Land is required.
An extra unrelated subtype never excludes a card.

## Card-specific fixtures

| Case | Fixture |
| --- | --- |
| first basic / snow / nonbasic | Mountain / Snow-Covered Mountain / Plateau |
| second basic / snow / nonbasic | Forest / Snow-Covered Forest / Savannah |
| both subtypes | Taiga (Mountain Forest), moves only once |
| unrelated subtypes | Island and Underground Sea; both remain |
| untyped exclusions | Wastes and Command Tower; both remain |
| synthetic nonland | Ornithopter with intrinsic Mountain subtype, accepted |
| ordinary success | Mountain |
| existing tapped entry replacement | Root Maze and Mountain |
| optional shockland entry replacement | Stomping Ground; accept paying two life |

For Prismatic Vista only, the independent inline SimpleActivatedAbility
defaults to Zone.BATTLEFIELD; StaticFilters.FILTER_CARD_BASIC_LAND is
FilterLandCard plus SuperType.BASIC. No subtype restriction: all five basic
land names, Wastes and snow basics qualify. Nonbasic duals, Command Tower,
Dryad Arbor and a synthetic Basic nonland do not.

## Shared setup and action discipline

Reset `failToFind=false`, `cancelledSearches=0` and captured UUID/counter state
in a per-test setup helper called AFTER inherited JUnit setup. Clear BOTH
libraries with `removeAllCardsFromLibrary(playerA/playerB)` and add only the
named fixtures. Set both life totals to 20, add exactly one Wooded Foothills to
playerA's battlefield unless a scenario explicitly needs hand/opponent/source
absence. Call `skipInitShuffling()` before execute; it suppresses initialization
shuffles, NOT the actual search shuffle. Add a harmless differently named
opponent filler if needed; account for it in every named and total assertion.
Turn 1 playerA does not draw. Never advance to another draw step accidentally.

Normal sequence (no mana is needed to activate):

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life, Sacrifice");
addTarget(playerA, "Mountain"); // library selection, NOT an activation target
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
setStrictChooseMode(true);
setStopAt(1, PhaseStep.BEGIN_COMBAT);
execute();
assertLife(playerA, 19);
assertLife(playerB, 20);
assertPermanentCount(playerA, "Wooded Foothills", 0);
assertGraveyardCount(playerA, "Wooded Foothills", 1);
assertPermanentCount(playerA, "Mountain", 1);
assertLibraryCount(playerA, "Mountain", 0);
assertTappedCount("Mountain", false, 1);
assertHandCount(playerA, "Mountain", 0);
assertGraveyardCount(playerA, "Mountain", 0);
```

Stop at the LATER BEGIN_COMBAT step: stopping PRECOMBAT_MAIN suppresses its
priority actions. Queue NO optional-search/reveal choice. Search is mandatory,
min=max=1; the stated quality permits choosing zero, NOT skipping search.
Normal fetched cards enter untapped, and search always shuffles once even
after an empty/no-match/intentional-zero find. Do not assert randomized order.
Do not inspect a mana pool after a phase transition: it drains at BEGIN_COMBAT.

## Exact adapter-local zero-find hook

Use the same proven pattern as the four search-spell guides. TargetCardInLibrary
sets notTarget=true and required=false for quality filters. Pinned strict
TestPlayer.chooseTarget(Cards) still demands an input. TARGET_SKIP fails
min=max=1 with an eligible card; CHOICE_SKIP is the wrong queue; TARGET_CANCEL
and TARGET_SKIP_ALL do not exist. Never change target bounds/filter, weaken
strict mode, prevent the search, bypass searchLibrary, or drop a scenario.

Imports beyond the basic `mage.constants.PhaseStep`, `mage.constants.Zone`,
`org.junit.Test`, `org.mage.test.player.TestPlayer`:
`mage.abilities.Ability`, `mage.cards.Cards`, `mage.constants.Outcome`,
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

Only intentional zero-find sets failToFind=true; empty/no-match auto-detects
no candidates. Queue no addTarget/setChoice for cancellation. After execute
assert cancelledSearches==1, paid costs, unchanged named library contents,
zero fetched cards and the actual shuffle. Successful searches call the
superclass with a named addTarget response; countered/blocked activations
assert cancelledSearches==0 and queue NO unused selection.

## All nonstandard scenario recipes

- **Exactly one:** library contains the two distinct eligible basic names
  (Vista: Forest and Island); select one, assert the other remains and exactly
  one moves. Double-subtype dual still moves only once.
- **Synthetic characteristics:** `runCode("prepare quality fixture", 1,
  PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> { ... });`
  obtains the named card from `player.getLibrary().getCards(game)` and edits
  its intrinsic `getSubtype().add(mage.constants.SubType.MOUNTAIN)`.
  Ornithopter remains Artifact, NOT Land; assert the types/subtype BEFORE
  search and the same UUID afterward. Vista instead adds
  `getSuperType().add(mage.constants.SuperType.BASIC)` to Ornithopter;
  assert Basic but nonland, then no find. Never mutate any search filter,
  target, source ability, cost or effect.
- **Library/controller isolation:** playerA library has ordinary eligible
  basic; playerB library has a DIFFERENT eligible name. Assert own card moves
  under playerA control; opponent library, battlefield and life unchanged.
- **Wrong controller:** with source solely under playerA, schedule
  `checkPlayableAbility("opponent cannot activate", 1,
  PhaseStep.PRECOMBAT_MAIN, playerB, "{T}, Pay 1 life, Sacrifice", false)`.
  Do NOT queue illegal activation or selection. Assert no costs/no shuffle.
- **Opponent-owned source:** fixture source initially owned by playerB on
  playerB battlefield. Use a real persistent control effect: cast **Annex**
  from playerA hand with four
  Islands, targeting source, wait for stack, then activate playerA. Assert
  owner-B graveyard receives source, A alone loses life/searches/controls found
  card; B's library stays unchanged. Annex goes to A graveyard afterward.
  An earlier runCode must assert the source has owner B and controller A.
  Do not use a bare changeControllerId: continuous-effect reset can revert it.
- **Costs before resolution:** capture source UUID in an earlier runCode.
  After activation but BEFORE waitStackResolved, runCode asserts life=19,
  source absent, owner's graveyard contains its UUID, library unchanged,
  stack nonempty, and
  `((mage.game.permanent.Permanent) game.getLastKnownInformation(
      sourceId, Zone.BATTLEFIELD)).isTapped()` is true. Resolve and check find.
- **Tapped source:** add Twiddle to B's hand and a separate Island to B's
  battlefield. In PRECOMBAT_MAIN B casts Twiddle targeting Wooded Foothills:
  `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", "Wooded Foothills");`
  queue `setChoice(playerB, true)` and waitStackResolved for B. In BEGIN_COMBAT
  (NOT PRECOMBAT_MAIN), assert in
  runCode that `getPermanent("Wooded Foothills", playerA).isTapped()` and schedule
  checkPlayableAbility false for A's fetch prefix. Stop at END_COMBAT.
  A's first main-phase priority precedes B's queued spell: an A assertion in
  that phase can execute before Twiddle even starts. An initially tapped fixture
  alone is NOT sufficient: turn-1 untap would undo it. No fetch activation or
  library selection; A/B life=20, source retained, library unchanged, observer
  zero counters/no shuffle. Include B's funding Island in battlefield counts.
- **Missing source:** omit source; checkPlayableAbility false with all
  resources unchanged. No activation or unused choices.
- **Zero life:** AFTER shared setup setLife(playerA,1), add Platinum Angel and
  an untapped Mana Confluence to A's battlefield. Activate the REAL Confluence
  ability using prefix `"{T}, Pay 1 life: Add"` and `setChoice(playerA,"White")`.
  The colon/Add prefix cannot match the fetch's comma/Sacrifice prefix.
  CheckLife 0 in the SAME PRECOMBAT_MAIN after this mana ability, then check
  A's `"{T}, Pay 1 life, Sacrifice"` ability false. Do not use setLife(...,0)
  or direct life mutation: initial zero is unreliable in the pinned harness.
  Assert Angel remains, Confluence is tapped, fetch remains untapped, life=0,
  library unchanged and B's Cosi's Trickster has zero counters. Confluence
  does not search/shuffle. Queue no fetch activation/selection/observer choice.
- **Exactly one life:** add Platinum Angel, setLife(playerA,1), activate and
  resolve normally; payment succeeds to 0 and the player stays in game.
  This is >=1, NOT >1. Do not make losing the game obscure the cost test.
- **Life cannot be paid:** Angel of Jubilation on opponent battlefield
  prohibits pay-life activation; check false and all resources unchanged.
  The sacrifice predicate concerns creatures, but the independent life
  prohibition applies to this noncreature fetchland.
- **Payment is NOT damage:** add Urza's Armor to A (damage reduced by one).
  Activate normally; A still loses exactly one life. Do not substitute a
  damage spell/prevention queue for the actual pay-life cost.
- **Stifle:** B has one Island and Stifle in hand. Activate A, then
  `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Stifle");`
  `addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");`
  then wait. Queue NO library selection. Source remains in owner's graveyard,
  life=19, eligible card stays in library, zero find and zero shuffle.
- **Shuffle observers:** B battlefield Cosi's Trickster; with initialization
  shuffles suppressed, queue exactly `setChoice(playerB,true)` for ONE actual
  search shuffle, then resolve all triggers. Assert
  `assertCounterCount(playerB, "Cosi's Trickster",
  mage.counters.CounterType.P1P1,1)` after success, intentional zero or empty.
  Countered and every blocked scenario use observer but queue no trigger
  choice; count stays zero. Rejection scenarios can use this observer too.
- **Immediate mana:** after find and wait, checkPlayableAbility true for
  fetched basic's EXACT `{T}: Add {R}` (Mountain), `{T}: Add {W}` (Plains),
  `{T}: Add {G}` (Forest), `{T}: Add {U}` (Island), `{T}: Add {B}` (Swamp).
  Vista ordinary success uses Forest. Activate that real mana ability and
  checkManaPool in the SAME PRECOMBAT_MAIN before transition, then assert
  fetched card tapped. No generic “Add mana” or nonexistent combined-dual
  ability text. Newly entered noncreature land has no summoning-sickness bar.
- **Land-play budget:** source already battlefield; fetch then play a
  DIFFERENT named land from hand with the unused turn-1 allowance. Assert
  both battlefield deltas and hand removal; searching is not playing land.
- **Root Maze entry:** put Root Maze and a separate funding Island on A's
  battlefield, but this fetch in A's HAND, not battlefield. The initial Island
  untaps at turn 1; assert it is usable. Play the fetch in PRECOMBAT_MAIN: Root
  Maze makes it tapped, which a runCode assertion must confirm. Cast A's funded
  Twiddle targeting it, queue `setChoice(playerA,true)`, wait for A's stack,
  and assert the fetch is now untapped before activating. No direct untap.
  Include Twiddle in graveyard and Island in battlefield assertions. The land
  play is used, but finding a card consumes no additional allowance. Fetch ordinary basic;
  assert found card remains tapped and its mana activation unplayable.
  The IR tapped=false is a default, NOT immunity to entry replacements.
- **Shockland entry:** pair fetches find the listed shockland, accept its
  genuine pay-two-life entry choice with `setChoice(playerA,true)`;
  assert life=17 and untapped entry. Vista cannot find a shockland: instead
  basic Forest plus Root Maze proves tapped replacement and unchanged
  eligibility. Do not queue a nonexistent optional shock choice for Vista.
- **Animated source sickness:** setup source in HAND (not battlefield) plus
  Nature's Revolt on battlefield; play source turn 1, then check source tap
  activation false as a newly controlled Creature Land. Assert retained source,
  life=20, library unchanged, zero shuffle. Do not check a fixture that has
  already been controlled since the beginning of its controller's turn.
- **Pithing Needle:** cast Needle from A hand using a separate Plains;
  setChoice(playerA,"Wooded Foothills"), wait; check source ability false.
  Nonmana activation is prohibited; source untapped, life=20, no search/
  shuffle. Never initialize Needle without its required naming response.
- **Commander invariants:** shared setup already adds each real Isamaru in
  Zone.COMMAND; do NOT add a second copy in this method.
  In runCode find the named fixture with
  `getCommandCards(playerA).stream()` with the Java-8 supplier; snapshot its UUID,
  `game.getState().getZone(id)` and a `new java.util.HashSet<>(player.getCommandersIds())`.
  Assert the real set already contains the ID, without mutating registration. Record the actual
  `game.getState().getWatcher(mage.watchers.common.CommanderPlaysCountWatcher.class)`
  object's `getPlaysCount(id)` and `getPlayerCount(player.getId())`.
  The pinned game has this default watcher; assert nonnull, do not fake a
  tax marker. After a legal fetch assert commander ID/command zone and both
  counts unchanged using those exact UUID-taking methods and reacquiring the
  watcher from the current callback game. Assert `game.getCard(id)` nonnull and
  `game.getState().getZone(id) == Zone.COMMAND`; never use Card.getZone().
  Fetching activates a land, not casting a commander.
  Select an eligible non-Plains basic when available to demonstrate no
  white-identity search restriction (Vista: Forest).
- **Source reentry:** capture source UUID and getZoneChangeCounter(game).
  Use the owner-B source/Annex control recipe in this method. Activate A, and
  before resolution use runCode to return source from B's graveyard under B's
  control with the pinned
  `game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game)`
  API: get `mage.cards.Card card = game.getCard(sourceId)`, assert it nonnull and
  its current `game.getState().getZone(sourceId)` is GRAVEYARD; assert the
  boolean moveCards result true. This overload takes Card, NOT UUID/String.
  Get the returned permanent with `game.getPermanent(sourceId)` and assert
  nonnull, same UUID, owner/controller B and Zone.BATTLEFIELD. Assert its zone
  counter increased and source ability still on stack. Resolve original
  ability: A library/recipient unchanged, costs not refunded, returned source
  stays in play untapped under B and is NOT resacrificed. Annex has gone to A's
  graveyard, so the new source controller is B while stacked ability controller
  remains A. Assert owner/controller/UUID explicitly before and after.

Each method must execute once and assert its full named zone/life/controller/
shuffle obligations. Never swallow exceptions, assert only a definition, use
random-order expectations, omit a manifest method or queue illegal actions.
Blocked cases use the six-argument checkPlayableAbility API and still execute.
The actual pinned harness signature appendix below is authoritative.


## Pinned harness signatures (not guessed)

These declarations were extracted from the pinned CardTestPlayerAPIImpl,
MageTestPlayerBase and CardTestPlayerBase. Read overloads carefully.

```java
public void execute() throws IllegalStateException;
protected TestPlayer createNewPlayer(String playerName, RangeOfInfluence rangeOfInfluence);
public void runCode(String info, int turnNum, PhaseStep step, TestPlayer player, CardTestCodePayload codePayload);
public void checkLife(String checkName, int turnNum, PhaseStep step, TestPlayer player, Integer life);
public void checkPlayableAbility(String checkName, int turnNum, PhaseStep step, TestPlayer player, String abilityStartText, Boolean mustHave);
public void checkManaPool(String checkName, int turnNum, PhaseStep step, TestPlayer player, String colors, Integer amount);
public void addCard(Zone gameZone, TestPlayer player, String cardName);
public void addCard(Zone gameZone, TestPlayer player, String cardName, int count);
public void addCard(Zone gameZone, TestPlayer player, String cardName, int count, boolean tapped);
public void setLife(TestPlayer player, int life);
public void setStopAt(int turn, PhaseStep step);
public void assertLife(Player player, int life) throws AssertionError;
public void assertPermanentCount(Player player, int count) throws AssertionError;
public void assertPermanentCount(Player player, String cardName, int count) throws AssertionError;
public void assertCounterCount(String cardName, CounterType type, int count) throws AssertionError;
public void assertCounterCount(Player player, String cardName, CounterType type, int count) throws AssertionError;
public void assertCounterCount(Player player, String cardName, String counterName, int count) throws AssertionError;
public void assertCounterCount(Player player, CounterType type, int count) throws AssertionError;
public void assertTappedCount(String cardName, boolean tapped, int count) throws AssertionError;
public void assertHandCount(Player player, int count) throws AssertionError;
public void assertHandCount(Player player, String cardName, int count) throws AssertionError;
public void assertGraveyardCount(Player player, int count) throws AssertionError;
public void assertGraveyardCount(Player player, String cardName, int count) throws AssertionError;
public void assertLibraryCount(Player player, int count) throws AssertionError;
public void assertLibraryCount(Player player, String cardName, int count) throws AssertionError;
public void playLand(int turnNum, PhaseStep step, TestPlayer player, String cardName);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, boolean waitStackResolved);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, Player target);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, Player target, int manaInPool);
public void waitStackResolved(int turnNum, PhaseStep step, TestPlayer player);
public void waitStackResolved(int turnNum, PhaseStep step, TestPlayer player, boolean skipOneStackObjectOnly);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, String targetName);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, String targetName, boolean waitStackResolved);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, String targetName, String spellOnStack);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, String targetName, String spellOnStack, StackClause clause);
public void castSpell(int turnNum, PhaseStep step, TestPlayer player, String cardName, String targetName, String spellOnStack, String spellOnTopOfStack);
public void activateAbility(int turnNum, PhaseStep step, TestPlayer player, String ability);
public void activateAbility(int turnNum, PhaseStep step, TestPlayer player, String ability, Player target);
public void activateAbility(int turnNum, PhaseStep step, TestPlayer player, String ability, String... targetNames);
public void activateAbility(int turnNum, PhaseStep step, TestPlayer player, String ability, String targetName, String spellOnStack);
public void activateAbility(int turnNum, PhaseStep step, TestPlayer player, String ability, String targetName, String spellOnStack, StackClause clause);
public void setChoice(TestPlayer player, boolean choice);
public void setChoice(TestPlayer player, boolean choice, int timesToChoose);
public void setChoice(TestPlayer player, String choice);
public void setChoice(TestPlayer player, String choice, int timesToChoose);
public void addTarget(TestPlayer player, String target);
public void addTarget(TestPlayer player, String target, int timesToChoose);
public void addTarget(TestPlayer player, TestPlayer targetPlayer);
public void addTarget(TestPlayer player, TestPlayer targetPlayer, int timesToChoose);
protected void skipInitShuffling();
public void waitStackResolved(int turnNum, PhaseStep step);
public void waitStackResolved(int turnNum, PhaseStep step, boolean skipOneStackObjectOnly);
public void waitStackResolved(int turnNum, PhaseStep step, int numberOfResolutions);
protected void setStrictChooseMode(boolean enable);
public void removeAllCardsFromLibrary(TestPlayer player);
protected List<Card> getCommandCards(TestPlayer player);
public Permanent getPermanent(String cardName, Player player);
public Permanent getPermanent(String cardName, UUID controller);
public Permanent getPermanent(String cardName);
```

Additional exact engine declarations (use appropriate mage/java.util imports):

```java
// Game
Card getCard(UUID cardId);
Permanent getPermanent(UUID permanentId);
Player getPlayer(UUID playerId);
MageObject getLastKnownInformation(UUID objectId, Zone zone);
// GameState
public Zone getZone(UUID id);
public <T extends Watcher> T getWatcher(Class<T> watcherClass);
// Player
Set<UUID> getCommandersIds();
boolean moveCards(Card card, Zone toZone, Ability source, Game game);
// MageObject / Permanent
int getZoneChangeCounter(Game game);
boolean isTapped();
// CommanderPlaysCountWatcher
public int getPlaysCount(UUID commanderId);
public int getPlayerCount(UUID playerId);
```
