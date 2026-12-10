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

public class CicGeneratedVerdantCatacombsTest extends CardTestCommanderDuelBase {
    private static final String FETCH = "Verdant Catacombs";
    private static final String ACTIVATE = "{T}, Pay 1 life, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private boolean failToFind;
    private int cancelledSearches;
    private UUID sourceId;
    private UUID sourceOwner;
    private UUID selectedId;
    private int sourceCounter;
    private int lifeBefore;
    private Set<UUID> libraryBefore;

    public CicGeneratedVerdantCatacombsTest() {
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
    public void commonFixture() {
        failToFind = false;
        cancelledSearches = 0;
        sourceId = null;
        sourceOwner = null;
        selectedId = null;
        sourceCounter = 0;
        lifeBefore = 0;
        libraryBefore = null;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        skipInitShuffling();
        setStrictChooseMode(true);
    }

    private void source(Zone zone) { addCard(zone, playerA, FETCH); }
    private void libA(String... names) {
        for (String name : names) addCard(Zone.LIBRARY, playerA, name);
    }
    private void libB(String... names) {
        for (String name : names) addCard(Zone.LIBRARY, playerB, name);
    }
    private Set<UUID> libraryIds(Game game) {
        Set<UUID> result = new HashSet<>();
        for (Card c : game.getPlayer(playerA.getId()).getLibrary().getCards(game)) result.add(c.getId());
        return result;
    }

    private void activate(String choice, boolean willSearch) {
        runCode("snapshot source and library", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(FETCH, playerA);
            assertNotNull(p);
            assertFalse(p.isTapped());
            assertEquals(playerA.getId(), p.getControllerId());
            sourceId = p.getId();
            sourceOwner = p.getOwnerId();
            sourceCounter = p.getZoneChangeCounter(game);
            lifeBefore = player.getLife();
            libraryBefore = libraryIds(game);
            if (choice != null) {
                selectedId = player.getLibrary().getCards(game).stream()
                        .filter(c -> c.getName().equals(choice)).findFirst()
                        .orElseThrow(() -> new AssertionError("missing fixture")).getId();
            }
        });
        activateAbility(1, MAIN, playerA, ACTIVATE);
        if (choice != null) addTarget(playerA, choice);
        if (willSearch) setChoice(playerB, true);
        runCode("all costs paid while ability is on stack", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(lifeBefore - 1, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(game.getPlayer(sourceOwner).getGraveyard().getCards(game).stream()
                    .anyMatch(c -> c.getId().equals(sourceId)));
            Permanent lki = (Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD);
            assertNotNull(lki);
            assertTrue(lki.isTapped());
            assertFalse(game.getStack().isEmpty());
            assertEquals(libraryBefore, libraryIds(game));
        });
    }
    private void resolve() {
        waitStackResolved(1, MAIN, playerA);
        waitStackResolved(1, MAIN, playerB);
    }
    private void find(String name) { activate(name, true); resolve(); }
    private void finish() {
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
    }
    private void shuffle(int count) {
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, count);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertLife(playerB, 20);
    }
    private void paid(int life) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, FETCH, 0);
        assertGraveyardCount(playerA, FETCH, 1);
        assertGraveyardCount(playerB, FETCH, 0);
    }
    private void fetched(String name, boolean tapped) {
        assertPermanentCount(playerA, name, 1);
        assertPermanentCount(playerB, name, 0);
        assertLibraryCount(playerA, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertTappedCount(name, tapped, 1);
        assertEquals(selectedId, getPermanent(name, playerA).getId());
        assertEquals(playerA.getId(), getPermanent(name, playerA).getControllerId());
        assertEquals(0, cancelledSearches);
    }
    private void ordinaryFixture(String name) {
        source(Zone.BATTLEFIELD);
        libA(name);
        find(name);
        finish();
        paid(19);
        fetched(name, false);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerB, 1);
        shuffle(1);
    }
    private void zeroFind(String... names) {
        source(Zone.BATTLEFIELD);
        libA(names);
        activate(null, true);
        resolve();
        finish();
        paid(19);
        assertEquals(1, cancelledSearches);
        assertPermanentCount(playerA, 0);
        assertLibraryCount(playerA, names.length);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        for (String n : names) {
            assertLibraryCount(playerA, n, 1);
            assertPermanentCount(playerA, n, 0);
            assertHandCount(playerA, n, 0);
            assertGraveyardCount(playerA, n, 0);
        }
        shuffle(1);
    }
    private void blockedCheck(TestPlayer player, PhaseStep step) {
        checkPlayableAbility("fetch activation is unavailable", 1, step, player, ACTIVATE, false);
    }
    private void retained(int life, boolean tapped) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, FETCH, 1);
        assertTappedCount(FETCH, tapped, 1);
        assertGraveyardCount(playerA, FETCH, 0);
        assertGraveyardCount(playerB, FETCH, 0);
        assertLibraryCount(playerA, "Swamp", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Swamp", 0);
        assertHandCount(playerA, "Swamp", 0);
        assertGraveyardCount(playerA, "Swamp", 0);
        assertLibraryCount(playerB, 0);
        assertEquals(0, cancelledSearches);
        shuffle(0);
    }

    @Test public void FirstSubtypeBasicQualifies() { ordinaryFixture("Swamp"); }
    @Test public void SecondSubtypeBasicQualifies() { ordinaryFixture("Forest"); }
    @Test public void FirstSubtypeSnowBasicQualifies() { ordinaryFixture("Snow-Covered Swamp"); }
    @Test public void SecondSubtypeSnowBasicQualifies() { ordinaryFixture("Snow-Covered Forest"); }
    @Test public void FirstSubtypeNonbasicQualifies() { ordinaryFixture("Underground Sea"); }
    @Test public void SecondSubtypeNonbasicQualifies() { ordinaryFixture("Taiga"); }

    @Test public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        source(Zone.BATTLEFIELD);
        libA("Bayou");
        runCode("dual has both qualities", 1, MAIN, playerA, (info, player, game) -> {
            Card c = player.getLibrary().getCards(game).stream().findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            assertTrue(c.getSubtype().contains(SubType.SWAMP));
            assertTrue(c.getSubtype().contains(SubType.FOREST));
        });
        find("Bayou");
        finish();
        paid(19);
        fetched("Bayou", false);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        shuffle(1);
    }

    @Test public void UnrelatedSubtypeCardsAreRejected() { zeroFind("Plains", "Plateau"); }
    @Test public void WastesAndCommandTowerAreRejected() { zeroFind("Wastes", "Command Tower"); }

    @Test public void MatchingSubtypeNonlandCardQualifies() {
        source(Zone.BATTLEFIELD);
        libA("Ornithopter");
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card c = player.getLibrary().getCards(game).stream()
                    .filter(x -> x.getName().equals("Ornithopter")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            c.getSubtype().add(SubType.SWAMP);
            assertTrue(c.getCardType().contains(CardType.ARTIFACT));
            assertFalse(c.getCardType().contains(CardType.LAND));
            assertTrue(c.getSubtype().contains(SubType.SWAMP));
        });
        find("Ornithopter");
        runCode("nonland identity preserved", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = game.getPermanent(selectedId);
            assertNotNull(p);
            assertEquals(selectedId, p.getId());
            assertTrue(p.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(p.getCardType(game).contains(CardType.LAND));
            assertTrue(p.getSubtype(game).contains(SubType.SWAMP));
        });
        finish();
        paid(19);
        fetched("Ornithopter", false);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        shuffle(1);
    }

    @Test public void OnlyOneOfSeveralEligibleCardsMoves() {
        source(Zone.BATTLEFIELD);
        libA("Swamp", "Forest");
        find("Swamp");
        finish();
        paid(19);
        fetched("Swamp", false);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Forest", 0);
        assertHandCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, 1);
        shuffle(1);
    }

    @Test public void MayFailToFindWithEligibleCardPresent() {
        failToFind = true;
        zeroFind("Swamp");
    }
    @Test public void EmptyLibraryStillResolves() { zeroFind(); }

    @Test public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        libB("Forest");
        find("Swamp");
        finish();
        paid(19);
        fetched("Swamp", false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Forest", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Forest", 0);
        assertHandCount(playerB, "Forest", 0);
        assertGraveyardCount(playerB, "Forest", 0);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1);
        shuffle(1);
    }

    @Test public void OpponentCannotActivateSourceTheyDoNotControl() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        blockedCheck(playerB, MAIN);
        finish();
        retained(20, false);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1);
        assertEquals(playerA.getId(), getPermanent(FETCH, playerA).getControllerId());
    }

    private void annexSource() {
        addCard(Zone.BATTLEFIELD, playerB, FETCH);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, "Annex");
        castSpell(1, MAIN, playerA, "Annex", FETCH);
        waitStackResolved(1, MAIN, playerA);
        runCode("Annex gives A control of B's source", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(FETCH, playerA);
            assertNotNull(p);
            assertEquals(playerB.getId(), p.getOwnerId());
            assertEquals(playerA.getId(), p.getControllerId());
        });
    }

    @Test public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        libA("Swamp");
        libB("Forest");
        annexSource();
        find("Swamp");
        finish();
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, FETCH, 0);
        assertPermanentCount(playerB, FETCH, 0);
        assertGraveyardCount(playerA, FETCH, 0);
        assertGraveyardCount(playerB, FETCH, 1);
        fetched("Swamp", false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Forest", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Forest", 0);
        assertHandCount(playerB, "Forest", 0);
        assertGraveyardCount(playerB, "Forest", 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertPermanentCount(playerA, "Annex", 0);
        assertHandCount(playerA, "Annex", 0);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, 1);
        shuffle(1);
    }

    @Test public void AllThreeCostsArePaidBeforeAbilityResolves() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        activate("Swamp", true);
        resolve();
        finish();
        paid(19);
        fetched("Swamp", false);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
        shuffle(1);
    }

    @Test public void TappedSourceCannotActivateAndNoCostsArePaid() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        addCard(Zone.HAND, playerB, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        castSpell(1, MAIN, playerB, "Twiddle", FETCH);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        runCode("source tapped by real spell", 1, PhaseStep.BEGIN_COMBAT, playerA,
                (info, player, game) -> assertTrue(getPermanent(FETCH, playerA).isTapped()));
        blockedCheck(playerA, PhaseStep.BEGIN_COMBAT);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        retained(20, true);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertHandCount(playerB, "Twiddle", 0);
    }

    @Test public void AbsentSourceCannotActivate() {
        libA("Swamp");
        blockedCheck(playerA, MAIN);
        finish();
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, FETCH, 0);
        assertPermanentCount(playerA, 0);
        assertGraveyardCount(playerA, FETCH, 0);
        assertGraveyardCount(playerB, FETCH, 0);
        assertLibraryCount(playerA, "Swamp", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Swamp", 0);
        assertLibraryCount(playerB, 0);
        assertEquals(0, cancelledSearches);
        shuffle(0);
    }

    @Test public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "White");
        checkLife("Angel retains player at zero", 1, MAIN, playerA, 0);
        blockedCheck(playerA, MAIN);
        finish();
        retained(0, false);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertPermanentCount(playerA, 3);
    }

    @Test public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        find("Swamp");
        finish();
        paid(0);
        fetched("Swamp", false);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        shuffle(1);
    }

    @Test public void LifePaymentRestrictionPreventsActivation() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        blockedCheck(playerA, MAIN);
        finish();
        retained(20, false);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertPermanentCount(playerB, 2);
    }

    @Test public void LifePaymentIsNotPreventableDamage() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        find("Swamp");
        finish();
        paid(19);
        fetched("Swamp", false);
        assertPermanentCount(playerA, "Urza's Armor", 1);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        shuffle(1);
    }

    @Test public void StifleCountersAbilityButDoesNotRefundCosts() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Stifle");
        activate(null, false);
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB);
        waitStackResolved(1, MAIN, playerA);
        finish();
        paid(19);
        assertLibraryCount(playerA, "Swamp", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Swamp", 0);
        assertPermanentCount(playerA, 0);
        assertHandCount(playerA, "Swamp", 0);
        assertGraveyardCount(playerA, "Swamp", 0);
        assertEquals(0, cancelledSearches);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2);
        assertGraveyardCount(playerB, "Stifle", 1);
        assertHandCount(playerB, "Stifle", 0);
        shuffle(0);
    }

    @Test public void SuccessfulSearchShufflesExactlyOnce() {
        source(Zone.BATTLEFIELD);
        libA("Swamp", "Forest", "Plains", "Wastes");
        find("Swamp");
        finish();
        paid(19);
        fetched("Swamp", false);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 3);
        for (String name : new String[]{"Forest", "Plains", "Wastes"}) {
            assertLibraryCount(playerA, name, 1);
            assertPermanentCount(playerA, name, 0);
            assertHandCount(playerA, name, 0);
            assertGraveyardCount(playerA, name, 0);
        }
        shuffle(1);
    }

    @Test public void IntentionalZeroFindShufflesExactlyOnce() {
        failToFind = true;
        zeroFind("Swamp");
    }
    @Test public void EmptyLibrarySearchShufflesExactlyOnce() { zeroFind(); }

    @Test public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        find("Swamp");
        runCode("newly fetched noncreature land is untapped", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = game.getPermanent(selectedId);
            assertNotNull(p);
            assertFalse(p.isTapped());
            assertTrue(p.getCardType(game).contains(CardType.LAND));
            assertFalse(p.getCardType(game).contains(CardType.CREATURE));
        });
        checkPlayableAbility("new Swamp can produce mana", 1, MAIN, playerA, "{T}: Add {B}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {B}");
        checkManaPool("Swamp produced black this main phase", 1, MAIN, playerA, "B", 1);
        finish();
        paid(19);
        fetched("Swamp", true);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
        shuffle(1);
    }

    @Test public void FetchingDoesNotConsumeLandPlayAllowance() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        addCard(Zone.HAND, playerA, "Forest");
        find("Swamp");
        playLand(1, MAIN, playerA, "Forest");
        finish();
        paid(19);
        fetched("Swamp", false);
        assertPermanentCount(playerA, "Forest", 1);
        assertTappedCount("Forest", false, 1);
        assertHandCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Forest", 0);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 2);
        shuffle(1);
    }

    @Test public void FetchedCardStillObeysTappedEntryReplacement() {
        source(Zone.HAND);
        libA("Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        checkPlayableAbility("funding Island untapped after turn one untap", 1, MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, MAIN, playerA, FETCH);
        runCode("Root Maze applies to played source", 1, MAIN, playerA,
                (info, player, game) -> assertTrue(getPermanent(FETCH, playerA).isTapped()));
        castSpell(1, MAIN, playerA, "Twiddle", FETCH);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("Twiddle makes source usable", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent(FETCH, playerA).isTapped()));
        find("Swamp");
        checkPlayableAbility("Root Maze makes fetched Swamp mana unavailable", 1, MAIN, playerA, "{T}: Add {B}", false);
        finish();
        paid(19);
        fetched("Swamp", true);
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Island", 1);
        assertTappedCount("Island", true, 1);
        assertPermanentCount(playerA, 3);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertHandCount(playerA, "Twiddle", 0);
        assertHandCount(playerA, FETCH, 0);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 0);
        shuffle(1);
    }

    @Test public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        source(Zone.BATTLEFIELD);
        libA("Overgrown Tomb");
        setChoice(playerA, true);
        find("Overgrown Tomb");
        finish();
        paid(17);
        fetched("Overgrown Tomb", false);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
        shuffle(1);
    }

    @Test public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        source(Zone.HAND);
        libA("Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        playLand(1, MAIN, playerA, FETCH);
        runCode("new source is a Creature Land", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(FETCH, playerA);
            assertTrue(p.getCardType(game).contains(CardType.CREATURE));
            assertTrue(p.getCardType(game).contains(CardType.LAND));
            assertEquals(playerA.getId(), p.getControllerId());
        });
        blockedCheck(playerA, MAIN);
        finish();
        retained(20, false);
        assertHandCount(playerA, FETCH, 0);
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertPermanentCount(playerA, 2);
    }

    @Test public void PithingNeedleProhibitsNonmanaFetchActivation() {
        source(Zone.BATTLEFIELD);
        libA("Swamp");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, FETCH);
        waitStackResolved(1, MAIN, playerA);
        blockedCheck(playerA, MAIN);
        finish();
        retained(20, false);
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertHandCount(playerA, "Pithing Needle", 0);
        assertPermanentCount(playerA, "Plains", 1);
        assertTappedCount("Plains", true, 1);
        assertPermanentCount(playerA, 3);
    }

    private static final class CommanderSnapshot {
        UUID id;
        Zone zone;
        Set<UUID> registered;
        int cardCount;
        int playerCount;
    }
    private void snapshotCommander(TestPlayer who, CommanderSnapshot snapshot, Game game) {
        Card card = getCommandCards(who).stream()
                .filter(c -> c.getName().equals("Isamaru, Hound of Konda")).findFirst()
                .orElseThrow(() -> new AssertionError("missing fixture"));
        snapshot.id = card.getId();
        snapshot.zone = game.getState().getZone(snapshot.id);
        snapshot.registered = new HashSet<>(game.getPlayer(who.getId()).getCommandersIds());
        assertTrue(snapshot.registered.contains(snapshot.id));
        assertEquals(Zone.COMMAND, snapshot.zone);
        CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
        assertNotNull(watcher);
        snapshot.cardCount = watcher.getPlaysCount(snapshot.id);
        snapshot.playerCount = watcher.getPlayerCount(who.getId());
    }
    private void unchangedCommander(TestPlayer who, CommanderSnapshot snapshot, Game game) {
        assertNotNull(game.getCard(snapshot.id));
        assertEquals(snapshot.id, game.getCard(snapshot.id).getId());
        assertEquals(snapshot.zone, game.getState().getZone(snapshot.id));
        assertEquals(Zone.COMMAND, game.getState().getZone(snapshot.id));
        assertEquals(snapshot.registered, game.getPlayer(who.getId()).getCommandersIds());
        assertTrue(game.getPlayer(who.getId()).getCommandersIds().contains(snapshot.id));
        CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
        assertNotNull(watcher);
        assertEquals(snapshot.cardCount, watcher.getPlaysCount(snapshot.id));
        assertEquals(snapshot.playerCount, watcher.getPlayerCount(who.getId()));
    }

    @Test public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        source(Zone.BATTLEFIELD);
        libA("Forest");
        CommanderSnapshot a = new CommanderSnapshot();
        CommanderSnapshot b = new CommanderSnapshot();
        runCode("snapshot both real commanders", 1, MAIN, playerA, (info, player, game) -> {
            snapshotCommander(playerA, a, game);
            snapshotCommander(playerB, b, game);
        });
        find("Forest");
        runCode("fetch changes neither commander nor cast counts", 1, MAIN, playerA, (info, player, game) -> {
            unchangedCommander(playerA, a, game);
            unchangedCommander(playerB, b, game);
        });
        finish();
        paid(19);
        fetched("Forest", false);
        assertLibraryCount(playerA, 0);
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
        shuffle(1);
    }

    @Test public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        libA("Swamp");
        libB("Forest");
        annexSource();
        activate("Swamp", true);
        runCode("return sacrificed source before original ability resolves", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(19, player.getLife());
            Card card = game.getCard(sourceId);
            assertNotNull(card);
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertEquals(playerB.getId(), card.getOwnerId());
            assertTrue(game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game));
            Permanent returned = game.getPermanent(sourceId);
            assertNotNull(returned);
            assertEquals(sourceId, returned.getId());
            assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(returned.getZoneChangeCounter(game) > sourceCounter);
            assertFalse(returned.isTapped());
            assertFalse(game.getStack().isEmpty());
            assertEquals(libraryBefore, libraryIds(game));
        });
        resolve();
        runCode("returned object survives original activation", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = game.getPermanent(sourceId);
            assertNotNull(p);
            assertEquals(sourceId, p.getId());
            assertEquals(playerB.getId(), p.getOwnerId());
            assertEquals(playerB.getId(), p.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(p.getZoneChangeCounter(game) > sourceCounter);
            assertFalse(p.isTapped());
            Permanent found = game.getPermanent(selectedId);
            assertNotNull(found);
            assertEquals(playerA.getId(), found.getControllerId());
        });
        finish();
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, FETCH, 0);
        assertPermanentCount(playerB, FETCH, 1);
        assertGraveyardCount(playerA, FETCH, 0);
        assertGraveyardCount(playerB, FETCH, 0);
        assertTappedCount(FETCH, false, 1);
        assertEquals(sourceId, getPermanent(FETCH, playerB).getId());
        assertEquals(playerB.getId(), getPermanent(FETCH, playerB).getOwnerId());
        assertEquals(playerB.getId(), getPermanent(FETCH, playerB).getControllerId());
        fetched("Swamp", false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Forest", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Forest", 0);
        assertHandCount(playerB, "Forest", 0);
        assertGraveyardCount(playerB, "Forest", 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertPermanentCount(playerA, "Annex", 0);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, 5);
        assertPermanentCount(playerB, 2);
        shuffle(1);
    }
}
