package org.mage.test.cards.cic;

import java.util.HashSet;
import java.util.Set;
import java.util.UUID;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
import mage.constants.CardType;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.game.permanent.Permanent;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import mage.watchers.common.CommanderPlaysCountWatcher;
import org.junit.Before;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;
import static org.junit.Assert.*;

public class CicGeneratedMistyRainforestTest extends CardTestCommanderDuelBase {
    private static final String FETCH = "Misty Rainforest";
    private static final String ACTIVATE = "{T}, Pay 1 life, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private boolean failToFind;
    private int cancelledSearches;
    private UUID sourceId;
    private UUID fixtureId;
    private int oldZoneCounter;

    public CicGeneratedMistyRainforestTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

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
                    target.getAffectedAbilityControllerId(getId()), source, game, cards).isEmpty())) {
                assertTrue(target.isNotTarget());
                assertFalse(target.isRequired());
                assertTrue(target.getTargets().isEmpty());
                cancelledSearches++;
                return false;
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    @Before
    public void initializeFixture() {
        failToFind = false;
        cancelledSearches = 0;
        sourceId = null;
        fixtureId = null;
        oldZoneCounter = 0;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        setStrictChooseMode(true);
        skipInitShuffling();
    }

    private void source() { addCard(Zone.BATTLEFIELD, playerA, FETCH); }
    private void library(String... names) {
        for (String name : names) addCard(Zone.LIBRARY, playerA, name);
    }
    private void captureSource() {
        runCode("capture source identity", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(FETCH, playerA);
            assertNotNull(p);
            sourceId = p.getId();
            oldZoneCounter = p.getZoneChangeCounter(game);
        });
    }
    private void queueActivation(String selection) {
        activateAbility(1, MAIN, playerA, ACTIVATE);
        if (selection != null) addTarget(playerA, selection);
    }
    private void search(String selection) {
        queueActivation(selection);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }
    private void finish(int shuffles) {
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
        observer(shuffles);
    }
    private void observer(int shuffles) {
        assertLife(playerB, 20);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, shuffles);
    }
    private void paid(int life) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, FETCH, 0);
        assertGraveyardCount(playerA, FETCH, 1);
        assertGraveyardCount(playerB, FETCH, 0);
        assertHandCount(playerA, FETCH, 0);
    }
    private void found(String name, boolean tapped) {
        assertPermanentCount(playerA, name, 1);
        assertPermanentCount(playerB, name, 0);
        assertLibraryCount(playerA, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertTappedCount(name, tapped, 1);
        assertEquals(playerA.getId(), getPermanent(name, playerA).getControllerId());
    }
    private void retained(String... names) {
        assertLibraryCount(playerA, names.length);
        for (String name : names) {
            assertLibraryCount(playerA, name, 1);
            assertPermanentCount(playerA, name, 0);
            assertHandCount(playerA, name, 0);
            assertGraveyardCount(playerA, name, 0);
        }
    }
    private void unavailable(TestPlayer player, PhaseStep step) {
        checkPlayableAbility("fetch unavailable", 1, step, player, ACTIVATE, false);
    }
    private void unchangedSource(int life, boolean tapped) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, FETCH, 1);
        assertGraveyardCount(playerA, FETCH, 0);
        assertGraveyardCount(playerB, FETCH, 0);
        assertTappedCount(FETCH, tapped, 1);
        retained("Forest");
        assertEquals(0, cancelledSearches);
    }
    private void ordinary(String name) {
        source(); library(name); search(name); finish(1);
        paid(19); found(name, false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1);
        assertEquals(0, cancelledSearches);
    }
    private void zeroFind(String... names) {
        source(); library(names); search(null); finish(1);
        paid(19); retained(names);
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0);
        assertEquals(1, cancelledSearches);
    }

    @Test public void FirstSubtypeBasicQualifies() { ordinary("Forest"); }
    @Test public void SecondSubtypeBasicQualifies() { ordinary("Island"); }
    @Test public void FirstSubtypeSnowBasicQualifies() { ordinary("Snow-Covered Forest"); }
    @Test public void SecondSubtypeSnowBasicQualifies() { ordinary("Snow-Covered Island"); }
    @Test public void FirstSubtypeNonbasicQualifies() { ordinary("Savannah"); }
    @Test public void SecondSubtypeNonbasicQualifies() { ordinary("Underground Sea"); }

    @Test
    public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        source(); library("Tropical Island");
        runCode("capture dual", 1, MAIN, playerA, (info, player, game) -> {
            Card c = player.getLibrary().getCards(game).stream()
                    .filter(x -> x.getName().equals("Tropical Island"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            assertTrue(c.getSubtype().contains(SubType.FOREST));
            assertTrue(c.getSubtype().contains(SubType.ISLAND));
            fixtureId = c.getId();
        });
        search("Tropical Island");
        runCode("dual moved exactly once", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(fixtureId));
            assertEquals(fixtureId, getPermanent("Tropical Island", playerA).getId());
        });
        finish(1); paid(19); found("Tropical Island", false);
        assertPermanentCount(playerA, 1); assertLibraryCount(playerA, 0);
        assertEquals(0, cancelledSearches);
    }

    @Test public void UnrelatedSubtypeCardsAreRejected() { zeroFind("Mountain", "Badlands"); }
    @Test public void WastesAndCommandTowerAreRejected() { zeroFind("Wastes", "Command Tower"); }

    @Test
    public void MatchingSubtypeNonlandCardQualifies() {
        source(); library("Ornithopter");
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card c = player.getLibrary().getCards(game).stream()
                    .filter(x -> x.getName().equals("Ornithopter"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            c.getSubtype().add(SubType.FOREST);
            fixtureId = c.getId();
            assertTrue(c.getCardType().contains(CardType.ARTIFACT));
            assertFalse(c.getCardType().contains(CardType.LAND));
            assertTrue(c.getSubtype().contains(SubType.FOREST));
        });
        search("Ornithopter");
        runCode("nonland identity preserved", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = game.getPermanent(fixtureId);
            assertNotNull(p);
            assertEquals(fixtureId, getPermanent("Ornithopter", playerA).getId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(fixtureId));
            assertTrue(p.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(p.getCardType(game).contains(CardType.LAND));
            assertTrue(p.getSubtype(game).contains(SubType.FOREST));
        });
        finish(1); paid(19); found("Ornithopter", false);
        assertPermanentCount(playerA, 1); assertLibraryCount(playerA, 0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        source(); library("Forest", "Island"); search("Forest"); finish(1);
        paid(19); found("Forest", false); retained("Island");
        assertPermanentCount(playerA, 1); assertEquals(0, cancelledSearches);
    }

    @Test public void MayFailToFindWithEligibleCardPresent() {
        failToFind = true; zeroFind("Forest");
    }
    @Test public void EmptyLibraryStillResolves() { zeroFind(); }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        source(); library("Forest"); addCard(Zone.LIBRARY, playerB, "Island");
        search("Forest"); finish(1); paid(19); found("Forest", false);
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
        assertLibraryCount(playerB, "Island", 1); assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Island", 0); assertPermanentCount(playerB, 1);
        assertHandCount(playerB, "Island", 0); assertGraveyardCount(playerB, "Island", 0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        source(); library("Forest"); unavailable(playerB, MAIN); finish(0);
        unchangedSource(20, false);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0);
    }

    private void annexSource() {
        addCard(Zone.BATTLEFIELD, playerB, FETCH);
        addCard(Zone.HAND, playerA, "Annex");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        castSpell(1, MAIN, playerA, "Annex", FETCH);
        waitStackResolved(1, MAIN, playerA);
        runCode("verify Annex ownership and control", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(FETCH, playerA);
            assertNotNull(p);
            assertEquals(playerB.getId(), p.getOwnerId());
            assertEquals(playerA.getId(), p.getControllerId());
        });
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        annexSource(); library("Forest"); addCard(Zone.LIBRARY, playerB, "Snow-Covered Island");
        search("Forest"); finish(1);
        assertLife(playerA, 19); found("Forest", false);
        assertPermanentCount(playerA, FETCH, 0); assertPermanentCount(playerB, FETCH, 0);
        assertGraveyardCount(playerB, FETCH, 1); assertGraveyardCount(playerA, FETCH, 0);
        assertGraveyardCount(playerA, "Annex", 1); assertPermanentCount(playerA, "Annex", 0);
        assertPermanentCount(playerA, "Island", 4); assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, 1); assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Snow-Covered Island", 1); assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Snow-Covered Island", 0);
        assertHandCount(playerB, "Snow-Covered Island", 0); assertGraveyardCount(playerB, "Snow-Covered Island", 0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        source(); library("Forest"); captureSource(); queueActivation("Forest");
        runCode("all costs precede resolution", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(19, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(player.getGraveyard().getCards(game).stream().anyMatch(c -> c.getId().equals(sourceId)));
            Permanent lki = (Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD);
            assertNotNull(lki); assertTrue(lki.isTapped());
            assertFalse(game.getStack().isEmpty());
            assertEquals(1, player.getLibrary().getCards(game).size());
            assertEquals("Forest", player.getLibrary().getCards(game).get(0).getName());
            assertEquals(0, cancelledSearches);
        });
        setChoice(playerB, true); waitStackResolved(1, MAIN, playerA);
        finish(1); paid(19); found("Forest", false);
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        source(); library("Forest");
        addCard(Zone.HAND, playerB, "Twiddle"); addCard(Zone.BATTLEFIELD, playerB, "Island");
        castSpell(1, MAIN, playerB, "Twiddle", FETCH); setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        runCode("source was tapped by Twiddle", 1, PhaseStep.BEGIN_COMBAT, playerA,
                (info, player, game) -> assertTrue(getPermanent(FETCH, playerA).isTapped()));
        unavailable(playerA, PhaseStep.BEGIN_COMBAT);
        setStopAt(1, PhaseStep.END_COMBAT); execute(); observer(0);
        unchangedSource(20, true);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2); assertGraveyardCount(playerB, "Twiddle", 1);
        assertHandCount(playerB, "Twiddle", 0); assertLibraryCount(playerB, 0);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        library("Forest"); unavailable(playerA, MAIN); finish(0);
        assertLife(playerA, 20); retained("Forest");
        assertPermanentCount(playerA, FETCH, 0); assertGraveyardCount(playerA, FETCH, 0);
        assertPermanentCount(playerA, 0); assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0); assertEquals(0, cancelledSearches);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        source(); library("Forest"); setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add"); setChoice(playerA, "White");
        checkLife("Confluence paid the last life", 1, MAIN, playerA, 0);
        unavailable(playerA, MAIN); finish(0); unchangedSource(0, false);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertPermanentCount(playerA, 3); assertPermanentCount(playerB, 1);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        source(); library("Forest"); setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel"); search("Forest"); finish(1);
        paid(0); found("Forest", false); assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, 2); assertPermanentCount(playerB, 1);
        assertLibraryCount(playerA, 0); assertEquals(0, cancelledSearches);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        source(); library("Forest"); addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        unavailable(playerA, MAIN); finish(0); unchangedSource(20, false);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertPermanentCount(playerB, 2); assertLibraryCount(playerB, 0);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        source(); library("Forest"); addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        search("Forest"); finish(1); paid(19); found("Forest", false);
        assertPermanentCount(playerA, "Urza's Armor", 1); assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0); assertEquals(0, cancelledSearches);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        source(); library("Forest"); captureSource();
        addCard(Zone.HAND, playerB, "Stifle"); addCard(Zone.BATTLEFIELD, playerB, "Island");
        queueActivation(null);
        runCode("stacked ability and paid tap cost", 1, MAIN, playerA, (info, player, game) -> {
            assertFalse(game.getStack().isEmpty());
            assertEquals(19, player.getLife());
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
        });
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB); finish(0);
        paid(19); retained("Forest"); assertPermanentCount(playerA, 0);
        assertGraveyardCount(playerB, "Stifle", 1); assertHandCount(playerB, "Stifle", 0);
        assertPermanentCount(playerB, "Island", 1); assertPermanentCount(playerB, 2);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        source(); library("Forest", "Island", "Mountain"); search("Forest"); finish(1);
        paid(19); found("Forest", false); retained("Island", "Mountain");
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, 1);
        assertEquals(0, cancelledSearches);
    }
    @Test public void IntentionalZeroFindShufflesExactlyOnce() {
        failToFind = true; zeroFind("Forest");
    }
    @Test public void EmptyLibrarySearchShufflesExactlyOnce() { zeroFind(); }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        source(); library("Forest"); search("Forest");
        runCode("ordinary entry untapped", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent("Forest", playerA).isTapped()));
        checkPlayableAbility("new noncreature land can produce mana", 1, MAIN, playerA, "{T}: Add {G}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {G}");
        checkManaPool("green mana in same main phase", 1, MAIN, playerA, "G", 1);
        finish(1); paid(19); found("Forest", true);
        assertLibraryCount(playerA, 0); assertPermanentCount(playerA, 1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        source(); library("Forest"); addCard(Zone.HAND, playerA, "Island"); search("Forest");
        playLand(1, MAIN, playerA, "Island"); finish(1); paid(19); found("Forest", false);
        assertPermanentCount(playerA, "Island", 1); assertTappedCount("Island", false, 1);
        assertHandCount(playerA, "Island", 0); assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Island", 0); assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 2); assertEquals(0, cancelledSearches);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, FETCH); addCard(Zone.HAND, playerA, "Twiddle"); library("Forest");
        checkPlayableAbility("funding Island untapped on turn one", 1, MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, MAIN, playerA, FETCH);
        runCode("Root Maze applies to played source", 1, MAIN, playerA,
                (info, player, game) -> assertTrue(getPermanent(FETCH, playerA).isTapped()));
        castSpell(1, MAIN, playerA, "Twiddle", FETCH); setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("Twiddle made source usable", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent(FETCH, playerA).isTapped()));
        search("Forest");
        checkPlayableAbility("fetched Forest enters tapped", 1, MAIN, playerA, "{T}: Add {G}", false);
        finish(1); paid(19); found("Forest", true);
        assertPermanentCount(playerA, "Root Maze", 1); assertPermanentCount(playerA, "Island", 1);
        assertPermanentCount(playerA, 3); assertGraveyardCount(playerA, "Twiddle", 1);
        assertHandCount(playerA, 0); assertLibraryCount(playerA, 0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        source(); library("Breeding Pool"); setChoice(playerA, true);
        search("Breeding Pool"); finish(1); paid(17); found("Breeding Pool", false);
        assertPermanentCount(playerA, 1); assertLibraryCount(playerA, 0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.HAND, playerA, FETCH); library("Forest");
        playLand(1, MAIN, playerA, FETCH);
        runCode("newly played source is a creature land", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(FETCH, playerA);
            assertTrue(p.getCardType(game).contains(CardType.CREATURE));
            assertTrue(p.getCardType(game).contains(CardType.LAND));
            assertFalse(p.isTapped());
        });
        unavailable(playerA, MAIN); finish(0); unchangedSource(20, false);
        assertPermanentCount(playerA, "Nature's Revolt", 1); assertPermanentCount(playerA, 2);
        assertHandCount(playerA, FETCH, 0); assertPermanentCount(playerB, 1);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        source(); library("Forest"); addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        castSpell(1, MAIN, playerA, "Pithing Needle"); setChoice(playerA, FETCH);
        waitStackResolved(1, MAIN, playerA); unavailable(playerA, MAIN); finish(0);
        unchangedSource(20, false); assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, "Plains", 1); assertPermanentCount(playerA, 3);
        assertHandCount(playerA, "Pithing Needle", 0); assertGraveyardCount(playerA, "Pithing Needle", 0);
        assertPermanentCount(playerB, 1);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        source(); library("Forest");
        final UUID[] id = new UUID[1];
        final Set<UUID> ids = new HashSet<>();
        final Zone[] zone = new Zone[1];
        final int[] plays = new int[2];
        runCode("snapshot real commander state", 1, MAIN, playerA, (info, player, game) -> {
            Card c = getCommandCards(playerA).stream()
                    .filter(x -> x.getName().equals("Isamaru, Hound of Konda"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            id[0] = c.getId(); zone[0] = game.getState().getZone(id[0]);
            ids.addAll(new HashSet<>(player.getCommandersIds()));
            assertTrue(ids.contains(id[0])); assertEquals(Zone.COMMAND, zone[0]);
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            plays[0] = watcher.getPlaysCount(id[0]); plays[1] = watcher.getPlayerCount(player.getId());
        });
        search("Forest");
        runCode("fetch is not a commander cast", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(ids, new HashSet<>(player.getCommandersIds()));
            assertNotNull(game.getCard(id[0]));
            assertEquals(zone[0], game.getState().getZone(id[0]));
            assertEquals(Zone.COMMAND, game.getState().getZone(id[0]));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            assertEquals(plays[0], watcher.getPlaysCount(id[0]));
            assertEquals(plays[1], watcher.getPlayerCount(player.getId()));
        });
        finish(1); paid(19); found("Forest", false); assertLibraryCount(playerA, 0);
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        annexSource(); library("Forest"); addCard(Zone.LIBRARY, playerB, "Snow-Covered Island");
        captureSource(); queueActivation("Forest");
        runCode("return source while original ability is on stack", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(19, player.getLife());
            assertFalse(game.getStack().isEmpty());
            assertNull(game.getPermanent(sourceId));
            Card card = game.getCard(sourceId);
            assertNotNull(card); assertEquals(playerB.getId(), card.getOwnerId());
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(game.getPlayer(playerB.getId()).getGraveyard().getCards(game).stream()
                    .anyMatch(c -> c.getId().equals(sourceId)));
            assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
            assertEquals(1, player.getLibrary().getCards(game).size());
            assertTrue(game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game));
            Permanent returned = game.getPermanent(sourceId);
            assertNotNull(returned); assertEquals(sourceId, returned.getId());
            assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(returned.getZoneChangeCounter(game) > oldZoneCounter);
            assertFalse(returned.isTapped()); assertFalse(game.getStack().isEmpty());
        });
        setChoice(playerB, true); waitStackResolved(1, MAIN, playerA);
        runCode("original controller receives card despite returned source", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = game.getPermanent(sourceId);
            assertNotNull(p); assertEquals(sourceId, p.getId());
            assertEquals(playerB.getId(), p.getOwnerId()); assertEquals(playerB.getId(), p.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(p.getZoneChangeCounter(game) > oldZoneCounter); assertFalse(p.isTapped());
            assertEquals(playerA.getId(), getPermanent("Forest", playerA).getControllerId());
            assertTrue(game.getStack().isEmpty());
        });
        finish(1);
        assertLife(playerA, 19); found("Forest", false); assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, FETCH, 0); assertPermanentCount(playerB, FETCH, 1);
        assertEquals(sourceId, getPermanent(FETCH, playerB).getId());
        assertEquals(playerB.getId(), getPermanent(FETCH, playerB).getOwnerId());
        assertEquals(playerB.getId(), getPermanent(FETCH, playerB).getControllerId());
        assertTappedCount(FETCH, false, 1);
        assertGraveyardCount(playerA, FETCH, 0); assertGraveyardCount(playerB, FETCH, 0);
        assertGraveyardCount(playerA, "Annex", 1); assertPermanentCount(playerA, "Annex", 0);
        assertPermanentCount(playerA, "Island", 4); assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, 2);
        assertLibraryCount(playerB, "Snow-Covered Island", 1); assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Snow-Covered Island", 0);
        assertHandCount(playerB, "Snow-Covered Island", 0); assertGraveyardCount(playerB, "Snow-Covered Island", 0);
        assertEquals(0, cancelledSearches);
    }
}
