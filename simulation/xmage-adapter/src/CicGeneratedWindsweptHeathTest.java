package org.mage.test.cards.cic;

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
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

import java.util.HashSet;
import java.util.Set;
import java.util.UUID;

import static org.junit.Assert.*;

public class CicGeneratedWindsweptHeathTest extends CardTestCommanderDuelBase {
    private static final String HEATH = "Windswept Heath";
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private boolean failToFind;
    private int cancelledSearches;
    private UUID fixtureId;
    private UUID sourceId;
    private int sourceCounter;

    public CicGeneratedWindsweptHeathTest() {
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

    private void setup(Zone sourceZone, boolean opponentOwned) {
        failToFind = false;
        cancelledSearches = 0;
        fixtureId = null;
        sourceId = null;
        sourceCounter = 0;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        if (sourceZone != null) addCard(sourceZone, opponentOwned ? playerB : playerA, HEATH);
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        skipInitShuffling();
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void setup() { setup(Zone.BATTLEFIELD, false); }

    private void libraryA(String... names) {
        for (String name : names) addCard(Zone.LIBRARY, playerA, name);
    }

    private void fetch(String name) {
        activateAbility(1, MAIN, playerA, FETCH);
        addTarget(playerA, name);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }

    private void captureSource() {
        runCode("capture source identity", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(HEATH, playerA);
            assertNotNull(p);
            sourceId = p.getId();
            sourceCounter = p.getZoneChangeCounter(game);
        });
    }

    private void checkPaidBeforeResolution() {
        runCode("all costs paid with ability still on stack", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(19, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(player.getGraveyard().getCards(game).stream().anyMatch(c -> c.getId().equals(sourceId)));
            assertFalse(game.getStack().isEmpty());
            Permanent lki = (Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD);
            assertNotNull(lki);
            assertTrue(lki.isTapped());
        });
    }

    private void zeroSearch() {
        captureSource();
        activateAbility(1, MAIN, playerA, FETCH);
        checkPaidBeforeResolution();
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }

    private void observerCount(int count) {
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, count);
    }

    private void paid(int life) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, HEATH, 0);
        assertGraveyardCount(playerA, HEATH, 1);
        assertGraveyardCount(playerB, HEATH, 0);
        assertHandCount(playerA, HEATH, 0);
    }

    private void moved(String name, boolean tapped) {
        assertPermanentCount(playerA, name, 1);
        assertPermanentCount(playerB, name, 0);
        assertLibraryCount(playerA, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertTappedCount(name, tapped, 1);
        Permanent p = getPermanent(name, playerA);
        assertNotNull(p);
        assertEquals(playerA.getId(), p.getControllerId());
        assertEquals(playerA.getId(), p.getOwnerId());
    }

    private void fetched(String name) {
        paid(19);
        moved(name, false);
        observerCount(1);
        assertEquals(0, cancelledSearches);
    }

    private void unchangedLibrary(String... names) {
        assertLibraryCount(playerA, names.length);
        for (String name : names) {
            assertLibraryCount(playerA, name, 1);
            assertPermanentCount(playerA, name, 0);
            assertHandCount(playerA, name, 0);
            assertGraveyardCount(playerA, name, 0);
        }
    }

    private void noFind(String... names) {
        paid(19);
        unchangedLibrary(names);
        assertPermanentCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerB, 1);
        assertEquals(1, cancelledSearches);
        observerCount(1);
    }

    private void blockedCheck(TestPlayer player, PhaseStep step) {
        checkPlayableAbility("fetch unavailable", 1, step, player, FETCH, false);
    }

    private void blocked(boolean sourcePresent, boolean tapped, int life) {
        assertLife(playerA, life);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, HEATH, sourcePresent ? 1 : 0);
        if (sourcePresent) assertTappedCount(HEATH, tapped, 1);
        assertGraveyardCount(playerA, HEATH, 0);
        assertGraveyardCount(playerB, HEATH, 0);
        assertPermanentCount(playerB, HEATH, 0);
        assertEquals(0, cancelledSearches);
        observerCount(0);
        assertLibraryCount(playerB, 0);
    }

    private void captureLibraryCard(String name) {
        runCode("capture fetched card UUID", 1, MAIN, playerA, (info, player, game) -> {
            Card c = player.getLibrary().getCards(game).stream().filter(card -> card.getName().equals(name))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            fixtureId = c.getId();
        });
    }

    @Test
    public void FirstSubtypeBasicQualifies() {
        setup();
        libraryA("Forest");
        fetch("Forest");
        execute();
        fetched("Forest");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void SecondSubtypeBasicQualifies() {
        setup();
        libraryA("Plains");
        fetch("Plains");
        execute();
        fetched("Plains");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void FirstSubtypeSnowBasicQualifies() {
        setup();
        libraryA("Snow-Covered Forest");
        fetch("Snow-Covered Forest");
        execute();
        fetched("Snow-Covered Forest");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void SecondSubtypeSnowBasicQualifies() {
        setup();
        libraryA("Snow-Covered Plains");
        fetch("Snow-Covered Plains");
        execute();
        fetched("Snow-Covered Plains");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void FirstSubtypeNonbasicQualifies() {
        setup();
        libraryA("Taiga");
        fetch("Taiga");
        execute();
        fetched("Taiga");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void SecondSubtypeNonbasicQualifies() {
        setup();
        libraryA("Plateau");
        fetch("Plateau");
        execute();
        fetched("Plateau");
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        setup();
        libraryA("Savannah");
        captureLibraryCard("Savannah");
        fetch("Savannah");
        execute();
        fetched("Savannah");
        assertEquals(fixtureId, getPermanent("Savannah", playerA).getId());
        assertTrue(getPermanent("Savannah", playerA).getSubtype().contains(SubType.FOREST));
        assertTrue(getPermanent("Savannah", playerA).getSubtype().contains(SubType.PLAINS));
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void UnrelatedSubtypeCardsAreRejected() {
        setup();
        libraryA("Island", "Underground Sea");
        zeroSearch();
        execute();
        noFind("Island", "Underground Sea");
    }

    @Test
    public void WastesAndCommandTowerAreRejected() {
        setup();
        libraryA("Wastes", "Command Tower");
        zeroSearch();
        execute();
        noFind("Wastes", "Command Tower");
    }

    @Test
    public void MatchingSubtypeNonlandCardQualifies() {
        setup();
        libraryA("Ornithopter");
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream().filter(c -> c.getName().equals("Ornithopter"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            fixtureId = card.getId();
            card.getSubtype().add(SubType.FOREST);
            assertTrue(card.getCardType().contains(CardType.ARTIFACT));
            assertFalse(card.getCardType().contains(CardType.LAND));
            assertTrue(card.getSubtype().contains(SubType.FOREST));
        });
        fetch("Ornithopter");
        execute();
        fetched("Ornithopter");
        Permanent p = getPermanent("Ornithopter", playerA);
        assertEquals(fixtureId, p.getId());
        assertTrue(p.getCardType().contains(CardType.ARTIFACT));
        assertFalse(p.getCardType().contains(CardType.LAND));
        assertTrue(p.getSubtype().contains(SubType.FOREST));
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        setup();
        libraryA("Forest", "Plains");
        fetch("Forest");
        execute();
        fetched("Forest");
        unchangedLibrary("Plains");
        assertPermanentCount(playerA, 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void MayFailToFindWithEligibleCardPresent() {
        setup();
        libraryA("Forest");
        failToFind = true;
        zeroSearch();
        execute();
        noFind("Forest");
    }

    @Test
    public void EmptyLibraryStillResolves() {
        setup();
        zeroSearch();
        execute();
        noFind();
    }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        setup();
        libraryA("Forest");
        addCard(Zone.LIBRARY, playerB, "Plains");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        fetch("Forest");
        execute();
        fetched("Forest");
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerB, "Plains", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Plains", 0);
        assertPermanentCount(playerB, "Forest", 0);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2);
        assertTappedCount("Island", false, 1);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        setup();
        libraryA("Forest");
        blockedCheck(playerB, MAIN);
        execute();
        blocked(true, false, 20);
        unchangedLibrary("Forest");
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1);
        assertEquals(playerA.getId(), getPermanent(HEATH, playerA).getControllerId());
    }

    private void annexedOwnerBSource() {
        setup(Zone.BATTLEFIELD, true);
        libraryA("Forest");
        addCard(Zone.LIBRARY, playerB, "Plains");
        addCard(Zone.HAND, playerA, "Annex");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        castSpell(1, MAIN, playerA, "Annex", HEATH);
        waitStackResolved(1, MAIN, playerA);
        runCode("verify opponent-owned source under activating player's control", 1, MAIN, playerA,
                (info, player, game) -> {
            Permanent p = getPermanent(HEATH, playerA);
            assertNotNull(p);
            assertEquals(playerB.getId(), p.getOwnerId());
            assertEquals(playerA.getId(), p.getControllerId());
            sourceId = p.getId();
            sourceCounter = p.getZoneChangeCounter(game);
        });
    }

    private void assertAnnexFetch() {
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        moved("Forest", false);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Plains", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Plains", 0);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertPermanentCount(playerA, "Annex", 0);
        assertHandCount(playerA, "Annex", 0);
        assertGraveyardCount(playerA, HEATH, 0);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, 5);
        observerCount(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        annexedOwnerBSource();
        fetch("Forest");
        runCode("source in owner's graveyard", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(game.getPlayer(playerB.getId()).getGraveyard().getCards(game).stream()
                    .anyMatch(c -> c.getId().equals(sourceId)));
        });
        execute();
        assertAnnexFetch();
        assertPermanentCount(playerA, HEATH, 0);
        assertPermanentCount(playerB, HEATH, 0);
        assertGraveyardCount(playerB, HEATH, 1);
        assertGraveyardCount(playerB, 1);
        assertPermanentCount(playerB, 1);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        setup();
        libraryA("Forest");
        captureSource();
        activateAbility(1, MAIN, playerA, FETCH);
        checkPaidBeforeResolution();
        runCode("library has not moved before resolution", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(1, player.getGraveyard().getCards(game).size());
            assertEquals(1, player.getLibrary().getCards(game).size());
            assertEquals("Forest", player.getLibrary().getCards(game).get(0).getName());
        });
        addTarget(playerA, "Forest");
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
        execute();
        fetched("Forest");
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        setup();
        libraryA("Forest");
        addCard(Zone.HAND, playerB, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        castSpell(1, MAIN, playerB, "Twiddle", HEATH);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        runCode("verify Twiddle tapped source", 1, PhaseStep.BEGIN_COMBAT, playerA,
                (info, player, game) -> assertTrue(getPermanent(HEATH, playerA).isTapped()));
        blockedCheck(playerA, PhaseStep.BEGIN_COMBAT);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        blocked(true, true, 20);
        unchangedLibrary("Forest");
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertHandCount(playerB, "Twiddle", 0);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        setup(null, false);
        libraryA("Forest");
        blockedCheck(playerA, MAIN);
        execute();
        blocked(false, false, 20);
        unchangedLibrary("Forest");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerA, HEATH, 0);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        setup();
        libraryA("Forest");
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "White");
        checkLife("life reaches zero through real payment", 1, MAIN, playerA, 0);
        blockedCheck(playerA, MAIN);
        execute();
        blocked(true, false, 0);
        unchangedLibrary("Forest");
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertPermanentCount(playerA, 3);
        assertPermanentCount(playerB, 1);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        setup();
        libraryA("Forest");
        setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        fetch("Forest");
        execute();
        paid(0);
        moved("Forest", false);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        observerCount(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        setup();
        libraryA("Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        blockedCheck(playerA, MAIN);
        execute();
        blocked(true, false, 20);
        unchangedLibrary("Forest");
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 2);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        setup();
        libraryA("Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        fetch("Forest");
        execute();
        fetched("Forest");
        assertPermanentCount(playerA, "Urza's Armor", 1);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        setup();
        libraryA("Forest");
        addCard(Zone.HAND, playerB, "Stifle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        captureSource();
        activateAbility(1, MAIN, playerA, FETCH);
        checkPaidBeforeResolution();
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB);
        execute();
        paid(19);
        unchangedLibrary("Forest");
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2);
        assertGraveyardCount(playerB, "Stifle", 1);
        assertHandCount(playerB, "Stifle", 0);
        observerCount(0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        setup();
        libraryA("Forest", "Plains", "Island", "Wastes");
        captureLibraryCard("Forest");
        fetch("Forest");
        execute();
        fetched("Forest");
        assertEquals(fixtureId, getPermanent("Forest", playerA).getId());
        unchangedLibrary("Plains", "Island", "Wastes");
        assertPermanentCount(playerA, 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void IntentionalZeroFindShufflesExactlyOnce() {
        setup();
        libraryA("Forest");
        failToFind = true;
        zeroSearch();
        execute();
        noFind("Forest");
    }

    @Test
    public void EmptyLibrarySearchShufflesExactlyOnce() {
        setup();
        zeroSearch();
        execute();
        noFind();
    }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        setup();
        libraryA("Forest");
        fetch("Forest");
        runCode("ordinary land enters untapped", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent("Forest", playerA).isTapped()));
        checkPlayableAbility("new Forest can produce mana", 1, MAIN, playerA, "{T}: Add {G}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {G}");
        checkManaPool("Forest produced green mana in same phase", 1, MAIN, playerA, "G", 1);
        execute();
        paid(19);
        moved("Forest", true);
        observerCount(1);
        assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        setup();
        libraryA("Forest");
        addCard(Zone.HAND, playerA, "Plains");
        fetch("Forest");
        playLand(1, MAIN, playerA, "Plains");
        execute();
        fetched("Forest");
        moved("Plains", false);
        assertPermanentCount(playerA, 2);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        setup(Zone.HAND, false);
        libraryA("Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Twiddle");
        checkPlayableAbility("funding Island has untapped for turn", 1, MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, MAIN, playerA, HEATH);
        runCode("Root Maze applies to played source", 1, MAIN, playerA,
                (info, player, game) -> assertTrue(getPermanent(HEATH, playerA).isTapped()));
        castSpell(1, MAIN, playerA, "Twiddle", HEATH);
        setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("Twiddle makes source usable", 1, MAIN, playerA,
                (info, player, game) -> assertFalse(getPermanent(HEATH, playerA).isTapped()));
        fetch("Forest");
        checkPlayableAbility("Maze-tapped Forest cannot produce mana", 1, MAIN, playerA, "{T}: Add {G}", false);
        execute();
        paid(19);
        moved("Forest", true);
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Island", 1);
        assertPermanentCount(playerA, 3);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertGraveyardCount(playerA, 2);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 0);
        observerCount(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        setup();
        libraryA("Temple Garden");
        setChoice(playerA, true);
        fetch("Temple Garden");
        execute();
        paid(17);
        moved("Temple Garden", false);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        observerCount(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        setup(Zone.HAND, false);
        libraryA("Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        playLand(1, MAIN, playerA, HEATH);
        runCode("source really is a newly played creature land", 1, MAIN, playerA, (info, player, game) -> {
            Permanent p = getPermanent(HEATH, playerA);
            assertNotNull(p);
            assertTrue(p.getCardType(game).contains(CardType.CREATURE));
            assertTrue(p.getCardType(game).contains(CardType.LAND));
            assertFalse(p.isTapped());
        });
        blockedCheck(playerA, MAIN);
        execute();
        blocked(true, false, 20);
        unchangedLibrary("Forest");
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertPermanentCount(playerA, 2);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerA, HEATH, 0);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        setup();
        libraryA("Forest");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        castSpell(1, MAIN, playerA, "Pithing Needle");
        setChoice(playerA, HEATH);
        waitStackResolved(1, MAIN, playerA);
        blockedCheck(playerA, MAIN);
        execute();
        blocked(true, false, 20);
        unchangedLibrary("Forest");
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, 3);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerA, "Pithing Needle", 0);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        setup();
        libraryA("Forest");
        final UUID[] commander = new UUID[1];
        final Zone[] zone = new Zone[1];
        final Set<UUID> ids = new HashSet<>();
        final int[] plays = new int[2];
        runCode("snapshot real commander registration and watcher", 1, MAIN, playerA, (info, player, game) -> {
            Card c = getCommandCards(playerA).stream().filter(card -> card.getName().equals("Isamaru, Hound of Konda"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            commander[0] = c.getId();
            zone[0] = game.getState().getZone(commander[0]);
            assertEquals(Zone.COMMAND, zone[0]);
            assertTrue(player.getCommandersIds().contains(commander[0]));
            ids.addAll(new HashSet<>(player.getCommandersIds()));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            plays[0] = watcher.getPlaysCount(commander[0]);
            plays[1] = watcher.getPlayerCount(player.getId());
        });
        fetch("Forest");
        runCode("commander identity zone and actual counts unchanged", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(ids, new HashSet<>(player.getCommandersIds()));
            assertTrue(player.getCommandersIds().contains(commander[0]));
            assertNotNull(game.getCard(commander[0]));
            assertEquals("Isamaru, Hound of Konda", game.getCard(commander[0]).getName());
            assertEquals(zone[0], game.getState().getZone(commander[0]));
            assertEquals(Zone.COMMAND, game.getState().getZone(commander[0]));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            assertEquals(plays[0], watcher.getPlaysCount(commander[0]));
            assertEquals(plays[1], watcher.getPlayerCount(player.getId()));
        });
        execute();
        fetched("Forest");
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
        assertPermanentCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        annexedOwnerBSource();
        activateAbility(1, MAIN, playerA, FETCH);
        runCode("return opponent-owned source before original ability resolves", 1, MAIN, playerA,
                (info, player, game) -> {
            assertEquals(19, player.getLife());
            Card card = game.getCard(sourceId);
            assertNotNull(card);
            assertEquals(playerB.getId(), card.getOwnerId());
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            assertTrue(game.getPlayer(playerB.getId()).getGraveyard().getCards(game).stream()
                    .anyMatch(c -> c.getId().equals(sourceId)));
            assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
            assertEquals(1, player.getLibrary().getCards(game).size());
            assertEquals("Forest", player.getLibrary().getCards(game).get(0).getName());
            assertTrue(game.getPlayer(playerB.getId()).moveCards(card, Zone.BATTLEFIELD, null, game));
            Permanent returned = game.getPermanent(sourceId);
            assertNotNull(returned);
            assertEquals(sourceId, returned.getId());
            assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(returned.getZoneChangeCounter(game) > sourceCounter);
            assertFalse(game.getStack().isEmpty());
        });
        addTarget(playerA, "Forest");
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("original ability did not sacrifice the new permanent", 1, MAIN, playerA,
                (info, player, game) -> {
            Permanent p = game.getPermanent(sourceId);
            assertNotNull(p);
            assertEquals(sourceId, p.getId());
            assertEquals(playerB.getId(), p.getOwnerId());
            assertEquals(playerB.getId(), p.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(p.getZoneChangeCounter(game) > sourceCounter);
            assertFalse(p.isTapped());
        });
        execute();
        assertAnnexFetch();
        assertPermanentCount(playerA, HEATH, 0);
        assertPermanentCount(playerB, HEATH, 1);
        assertPermanentCount(playerB, 2);
        assertGraveyardCount(playerB, HEATH, 0);
        assertGraveyardCount(playerB, 0);
        assertTappedCount(HEATH, false, 1);
        Permanent returned = getPermanent(HEATH, playerB);
        assertEquals(sourceId, returned.getId());
        assertEquals(playerB.getId(), returned.getOwnerId());
        assertEquals(playerB.getId(), returned.getControllerId());
    }
}
