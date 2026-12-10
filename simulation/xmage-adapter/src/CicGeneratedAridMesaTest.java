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
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;
import static org.junit.Assert.*;

public class CicGeneratedAridMesaTest extends CardTestCommanderDuelBase {
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private boolean failToFind;
    private int cancelledSearches;
    private UUID sourceId;
    private UUID fixtureId;
    private UUID commanderId;
    private int sourceCounter;
    private int fixtureCounter;
    private int commanderPlays;
    private int playerPlays;
    private Zone commanderZone;
    private Set<UUID> commanderIds;

    public CicGeneratedAridMesaTest() {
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

    // Modes: ordinary battlefield, absent, hand, opponent-owned battlefield.
    private void setup(int mode) {
        failToFind = false;
        cancelledSearches = 0;
        sourceId = null;
        fixtureId = null;
        commanderId = null;
        sourceCounter = 0;
        fixtureCounter = 0;
        commanderPlays = 0;
        playerPlays = 0;
        commanderZone = null;
        commanderIds = null;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, "Isamaru, Hound of Konda");
        addCard(Zone.COMMAND, playerB, "Isamaru, Hound of Konda");
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        if (mode == 0) addCard(Zone.BATTLEFIELD, playerA, "Arid Mesa");
        if (mode == 2) addCard(Zone.HAND, playerA, "Arid Mesa");
        if (mode == 3) addCard(Zone.BATTLEFIELD, playerB, "Arid Mesa");
        skipInitShuffling();
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void library(String... names) {
        for (String name : names) addCard(Zone.LIBRARY, playerA, name);
    }

    private void captureSource() {
        runCode("capture source identity", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent("Arid Mesa", playerA);
            assertNotNull(source);
            sourceId = source.getId();
            sourceCounter = source.getZoneChangeCounter(game);
            assertFalse(source.isTapped());
        });
    }

    private void activateAndCheckCosts(final boolean opponentOwned, final int lifeAfter) {
        captureSource();
        activateAbility(1, MAIN, playerA, FETCH);
        runCode("all costs precede resolution", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(lifeAfter, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertEquals(Zone.GRAVEYARD, game.getState().getZone(sourceId));
            UUID owner = opponentOwned ? playerB.getId() : playerA.getId();
            assertEquals(owner, game.getCard(sourceId).getOwnerId());
            assertTrue(game.getPlayer(owner).getGraveyard().getCards(game).stream()
                    .anyMatch(card -> sourceId.equals(card.getId())));
            assertFalse(game.getStack().isEmpty());
            Permanent last = (Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD);
            assertNotNull(last);
            assertTrue(last.isTapped());
        });
    }

    private void find(String name) {
        activateAndCheckCosts(false, 19);
        addTarget(playerA, name);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }

    private void observer(int count) {
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, count);
        assertLife(playerB, 20);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
    }

    private void moved(String name, boolean tapped) {
        assertPermanentCount(playerA, name, 1);
        assertLibraryCount(playerA, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertTappedCount(name, tapped, 1);
        assertEquals(playerA.getId(), getPermanent(name, playerA).getControllerId());
    }

    private void paid(int life, boolean opponentOwned) {
        assertLife(playerA, life);
        assertPermanentCount(playerA, "Arid Mesa", 0);
        assertPermanentCount(playerB, "Arid Mesa", 0);
        assertHandCount(playerA, "Arid Mesa", 0);
        assertGraveyardCount(playerA, "Arid Mesa", opponentOwned ? 0 : 1);
        assertGraveyardCount(playerB, "Arid Mesa", opponentOwned ? 1 : 0);
    }

    private void ordinaryResult(String name) {
        paid(19, false);
        moved(name, false);
        observer(1);
        assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 0);
    }

    private void zeroSearch() {
        activateAndCheckCosts(false, 19);
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
    }

    private void zeroResult(String... remaining) {
        paid(19, false);
        observer(1);
        assertEquals(1, cancelledSearches);
        assertPermanentCount(playerA, 0);
        assertPermanentCount(playerB, 1);
        assertLibraryCount(playerA, remaining.length);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, 0);
        for (String name : remaining) {
            assertLibraryCount(playerA, name, 1);
            assertPermanentCount(playerA, name, 0);
            assertHandCount(playerA, name, 0);
            assertGraveyardCount(playerA, name, 0);
        }
    }

    private void blocked(TestPlayer player) {
        checkPlayableAbility("fetch activation unavailable", 1, MAIN, player, FETCH, false);
    }

    private void retained(int life, boolean tapped, int aCount, int bCount) {
        assertLife(playerA, life);
        observer(0);
        assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, "Arid Mesa", 1);
        assertTappedCount("Arid Mesa", tapped, 1);
        assertGraveyardCount(playerA, "Arid Mesa", 0);
        assertGraveyardCount(playerB, "Arid Mesa", 0);
        assertLibraryCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, "Mountain", 0);
        assertHandCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertHandCount(playerA, "Arid Mesa", 0);
        assertPermanentCount(playerA, aCount);
        assertPermanentCount(playerB, bCount);
    }

    @Test
    public void FirstSubtypeBasicQualifies() {
        setup(0); library("Mountain"); find("Mountain"); execute();
        ordinaryResult("Mountain");
    }

    @Test
    public void SecondSubtypeBasicQualifies() {
        setup(0); library("Plains"); find("Plains"); execute();
        ordinaryResult("Plains");
    }

    @Test
    public void FirstSubtypeSnowBasicQualifies() {
        setup(0); library("Snow-Covered Mountain"); find("Snow-Covered Mountain"); execute();
        ordinaryResult("Snow-Covered Mountain");
    }

    @Test
    public void SecondSubtypeSnowBasicQualifies() {
        setup(0); library("Snow-Covered Plains"); find("Snow-Covered Plains"); execute();
        ordinaryResult("Snow-Covered Plains");
    }

    @Test
    public void FirstSubtypeNonbasicQualifies() {
        setup(0); library("Taiga"); find("Taiga"); execute();
        ordinaryResult("Taiga");
    }

    @Test
    public void SecondSubtypeNonbasicQualifies() {
        setup(0); library("Savannah"); find("Savannah"); execute();
        ordinaryResult("Savannah");
    }

    @Test
    public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        setup(0); library("Plateau");
        runCode("capture double-subtype card", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Plateau")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            assertTrue(card.getSubtype(game).contains(SubType.MOUNTAIN));
            assertTrue(card.getSubtype(game).contains(SubType.PLAINS));
            fixtureId = card.getId();
            fixtureCounter = card.getZoneChangeCounter(game);
        });
        find("Plateau");
        runCode("single zone move", 1, MAIN, playerA, (info, player, game) -> {
            Permanent permanent = game.getPermanent(fixtureId);
            assertNotNull(permanent);
            assertEquals(fixtureId, permanent.getId());
            assertEquals(fixtureCounter + 1, permanent.getZoneChangeCounter(game));
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(fixtureId));
        });
        execute(); ordinaryResult("Plateau");
        assertEquals(fixtureId, getPermanent("Plateau", playerA).getId());
    }

    @Test
    public void UnrelatedSubtypeCardsAreRejected() {
        setup(0); library("Island", "Tropical Island"); zeroSearch(); execute();
        zeroResult("Island", "Tropical Island");
    }

    @Test
    public void WastesAndCommandTowerAreRejected() {
        setup(0); library("Wastes", "Command Tower"); zeroSearch(); execute();
        zeroResult("Wastes", "Command Tower");
    }

    @Test
    public void MatchingSubtypeNonlandCardQualifies() {
        setup(0); library("Ornithopter");
        runCode("prepare quality fixture", 1, MAIN, playerA, (info, player, game) -> {
            Card card = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Ornithopter")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            card.getSubtype().add(SubType.MOUNTAIN);
            assertTrue(card.getSubtype(game).contains(SubType.MOUNTAIN));
            assertTrue(card.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(card.getCardType(game).contains(CardType.LAND));
            fixtureId = card.getId();
        });
        find("Ornithopter");
        runCode("nonland identity preserved", 1, MAIN, playerA, (info, player, game) -> {
            Permanent card = game.getPermanent(fixtureId);
            assertNotNull(card);
            assertEquals(fixtureId, card.getId());
            assertTrue(card.getCardType(game).contains(CardType.ARTIFACT));
            assertFalse(card.getCardType(game).contains(CardType.LAND));
            assertTrue(card.getSubtype(game).contains(SubType.MOUNTAIN));
        });
        execute(); ordinaryResult("Ornithopter");
        assertEquals(fixtureId, getPermanent("Ornithopter", playerA).getId());
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        setup(0); library("Mountain", "Plains"); find("Mountain"); execute();
        paid(19, false); moved("Mountain", false); observer(1);
        assertEquals(0, cancelledSearches);
        assertLibraryCount(playerA, "Plains", 1); assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Plains", 0); assertPermanentCount(playerA, 1);
        assertHandCount(playerA, 0); assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerA, "Plains", 0);
        assertLibraryCount(playerB, 0); assertPermanentCount(playerB, 1);
    }

    @Test
    public void MayFailToFindWithEligibleCardPresent() {
        setup(0); library("Mountain"); failToFind = true; zeroSearch(); execute();
        zeroResult("Mountain");
    }

    @Test
    public void EmptyLibraryStillResolves() {
        setup(0); zeroSearch(); execute(); zeroResult();
    }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        setup(0); library("Mountain"); addCard(Zone.LIBRARY, playerB, "Plains");
        find("Mountain"); execute();
        paid(19, false); moved("Mountain", false); observer(1);
        assertEquals(0, cancelledSearches);
        assertLibraryCount(playerA, 0); assertLibraryCount(playerB, 1);
        assertLibraryCount(playerB, "Plains", 1);
        assertPermanentCount(playerA, "Plains", 0); assertPermanentCount(playerB, "Plains", 0);
        assertPermanentCount(playerB, "Mountain", 0);
        assertHandCount(playerB, "Plains", 0); assertGraveyardCount(playerB, "Plains", 0);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, 1);
        assertGraveyardCount(playerA, 1); assertGraveyardCount(playerB, 0);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        setup(0); library("Mountain"); blocked(playerB); execute();
        retained(20, false, 1, 1);
        assertGraveyardCount(playerA, 0); assertGraveyardCount(playerB, 0);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0);
    }

    private void annexSetup() {
        setup(3);
        library("Mountain");
        addCard(Zone.LIBRARY, playerB, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, "Annex");
        castSpell(1, MAIN, playerA, "Annex", "Arid Mesa");
        waitStackResolved(1, MAIN, playerA);
        runCode("persistent control of opponent-owned source", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent("Arid Mesa", playerA);
            assertNotNull(source);
            assertEquals(playerB.getId(), source.getOwnerId());
            assertEquals(playerA.getId(), source.getControllerId());
        });
    }

    private void annexResult() {
        moved("Mountain", false); observer(1);
        assertEquals(0, cancelledSearches);
        assertLife(playerA, 19);
        assertLibraryCount(playerA, 0); assertLibraryCount(playerB, 1);
        assertLibraryCount(playerB, "Plains", 1);
        assertPermanentCount(playerA, "Plains", 0); assertPermanentCount(playerB, "Plains", 0);
        assertHandCount(playerB, "Plains", 0); assertGraveyardCount(playerB, "Plains", 0);
        assertPermanentCount(playerA, "Island", 4);
        assertPermanentCount(playerA, "Annex", 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0);
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        annexSetup(); activateAndCheckCosts(true, 19);
        addTarget(playerA, "Mountain"); setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA); execute();
        paid(19, true); annexResult();
        assertPermanentCount(playerA, 5); assertPermanentCount(playerB, 1);
        assertGraveyardCount(playerB, 1);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        setup(0); library("Mountain");
        activateAndCheckCosts(false, 19);
        runCode("library not yet searched", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(1, player.getLibrary().getCards(game).size());
            assertEquals("Mountain", player.getLibrary().getCards(game).get(0).getName());
            assertEquals(0, cancelledSearches);
            assertFalse(game.getStack().isEmpty());
        });
        addTarget(playerA, "Mountain"); setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA); execute(); ordinaryResult("Mountain");
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        setup(0); library("Mountain");
        addCard(Zone.HAND, playerB, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        castSpell(1, MAIN, playerB, "Twiddle", "Arid Mesa");
        setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerB);
        // A's first main-phase priority precedes B's commands. Check in the
        // next step, after B has cast and resolved Twiddle in the main phase.
        runCode("source tapped by resolved spell", 1, PhaseStep.BEGIN_COMBAT, playerA,
                (info, player, game) -> {
                    assertTrue(getPermanent("Arid Mesa", playerA).isTapped());
                    assertTrue(game.getStack().isEmpty());
                    assertEquals(20, player.getLife());
                    assertEquals(1, game.getPlayer(playerB.getId()).getGraveyard()
                            .getCards(game).stream().filter(c -> c.getName().equals("Twiddle")).count());
                });
        checkPlayableAbility("tapped fetch activation unavailable", 1,
                PhaseStep.BEGIN_COMBAT, playerA, FETCH, false);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        retained(20, true, 1, 2);
        assertPermanentCount(playerB, "Island", 1);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertGraveyardCount(playerA, 0); assertGraveyardCount(playerB, 1);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        setup(1); library("Mountain"); blocked(playerA); execute();
        assertLife(playerA, 20); observer(0); assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, 0); assertPermanentCount(playerB, 1);
        assertPermanentCount(playerA, "Arid Mesa", 0);
        assertGraveyardCount(playerA, 0); assertGraveyardCount(playerB, 0);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0);
        assertLibraryCount(playerA, "Mountain", 1); assertLibraryCount(playerA, 1);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        setup(0); library("Mountain"); setLife(playerA, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, MAIN, playerA, "{T}, Pay 1 life: Add"); setChoice(playerA, "White");
        checkLife("real payment reaches zero", 1, MAIN, playerA, 0);
        blocked(playerA); execute(); retained(0, false, 3, 1);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertGraveyardCount(playerA, 0); assertHandCount(playerA, 0);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        setup(0); library("Mountain"); addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        setLife(playerA, 1); activateAndCheckCosts(false, 0);
        addTarget(playerA, "Mountain"); setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA); execute();
        paid(0, false); moved("Mountain", false); observer(1);
        assertEquals(0, cancelledSearches); assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, 2); assertPermanentCount(playerB, 1);
        assertLibraryCount(playerA, 0); assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1); assertHandCount(playerA, 0);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        setup(0); library("Mountain"); addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        blocked(playerA); execute(); retained(20, false, 1, 2);
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertGraveyardCount(playerA, 0); assertGraveyardCount(playerB, 0);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        setup(0); library("Mountain"); addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        find("Mountain"); execute(); paid(19, false); moved("Mountain", false); observer(1);
        assertEquals(0, cancelledSearches); assertPermanentCount(playerA, "Urza's Armor", 1);
        assertPermanentCount(playerA, 2); assertPermanentCount(playerB, 1);
        assertLibraryCount(playerA, 0); assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, 1); assertHandCount(playerA, 0);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        setup(0); library("Mountain"); addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Stifle"); activateAndCheckCosts(false, 19);
        castSpell(1, MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, MAIN, playerB); execute();
        paid(19, false); observer(0); assertEquals(0, cancelledSearches);
        assertLibraryCount(playerA, "Mountain", 1); assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, 0); assertPermanentCount(playerB, 2);
        assertPermanentCount(playerB, "Island", 1); assertGraveyardCount(playerB, "Stifle", 1);
        assertHandCount(playerA, 0); assertHandCount(playerB, 0);
        assertGraveyardCount(playerA, 1); assertGraveyardCount(playerB, 1);
        assertLibraryCount(playerB, 0);
        assertGraveyardCount(playerA, "Mountain", 0);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        setup(0); library("Mountain", "Island", "Wastes"); find("Mountain"); execute();
        paid(19, false); moved("Mountain", false); observer(1);
        assertEquals(0, cancelledSearches);
        assertLibraryCount(playerA, "Island", 1); assertLibraryCount(playerA, "Wastes", 1);
        assertLibraryCount(playerA, 2); assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 1); assertPermanentCount(playerB, 1);
        assertPermanentCount(playerA, "Island", 0); assertPermanentCount(playerA, "Wastes", 0);
        assertHandCount(playerA, 0); assertGraveyardCount(playerA, 1);
    }

    @Test
    public void IntentionalZeroFindShufflesExactlyOnce() {
        setup(0); library("Mountain"); failToFind = true; zeroSearch(); execute();
        zeroResult("Mountain");
    }

    @Test
    public void EmptyLibrarySearchShufflesExactlyOnce() {
        setup(0); zeroSearch(); execute(); zeroResult();
    }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        setup(0); library("Mountain"); find("Mountain");
        runCode("untapped noncreature entry", 1, MAIN, playerA, (info, player, game) -> {
            Permanent land = getPermanent("Mountain", playerA);
            assertFalse(land.isTapped()); assertTrue(land.getCardType(game).contains(CardType.LAND));
            assertFalse(land.getCardType(game).contains(CardType.CREATURE));
        });
        checkPlayableAbility("new land's mana ability", 1, MAIN, playerA, "{T}: Add {R}", true);
        activateAbility(1, MAIN, playerA, "{T}: Add {R}");
        checkManaPool("immediate red mana", 1, MAIN, playerA, "R", 1);
        execute(); paid(19, false); moved("Mountain", true); observer(1);
        assertEquals(0, cancelledSearches); assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1); assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0); assertHandCount(playerA, 0); assertGraveyardCount(playerA, 1);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        setup(0); library("Mountain"); addCard(Zone.HAND, playerA, "Plains");
        find("Mountain"); playLand(1, MAIN, playerA, "Plains"); execute();
        paid(19, false); moved("Mountain", false); observer(1);
        assertEquals(0, cancelledSearches); assertPermanentCount(playerA, "Plains", 1);
        assertTappedCount("Plains", false, 1); assertHandCount(playerA, "Plains", 0);
        assertGraveyardCount(playerA, "Plains", 0); assertLibraryCount(playerA, "Plains", 0);
        assertPermanentCount(playerA, 2); assertPermanentCount(playerB, 1);
        assertHandCount(playerA, 0); assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0); assertGraveyardCount(playerA, 1);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        setup(2); library("Mountain"); addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island"); addCard(Zone.HAND, playerA, "Twiddle");
        checkPlayableAbility("funding Island untapped", 1, MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, MAIN, playerA, "Arid Mesa");
        runCode("Root Maze affects played fetch", 1, MAIN, playerA, (info, player, game) ->
                assertTrue(getPermanent("Arid Mesa", playerA).isTapped()));
        castSpell(1, MAIN, playerA, "Twiddle", "Arid Mesa"); setChoice(playerA, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("Twiddle makes fetch usable", 1, MAIN, playerA, (info, player, game) ->
                assertFalse(getPermanent("Arid Mesa", playerA).isTapped()));
        find("Mountain");
        checkPlayableAbility("replacement-tapped land cannot make mana", 1, MAIN, playerA, "{T}: Add {R}", false);
        execute(); paid(19, false); moved("Mountain", true); observer(1);
        assertEquals(0, cancelledSearches); assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Island", 1); assertTappedCount("Island", true, 1);
        assertPermanentCount(playerA, 3); assertPermanentCount(playerB, 1);
        assertGraveyardCount(playerA, "Twiddle", 1); assertGraveyardCount(playerA, 2);
        assertHandCount(playerA, 0); assertLibraryCount(playerA, 0); assertLibraryCount(playerB, 0);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        setup(0); library("Sacred Foundry"); activateAndCheckCosts(false, 19);
        addTarget(playerA, "Sacred Foundry"); setChoice(playerA, true); setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA); execute();
        paid(17, false); moved("Sacred Foundry", false); observer(1);
        assertEquals(0, cancelledSearches); assertPermanentCount(playerA, 1);
        assertPermanentCount(playerB, 1); assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0); assertHandCount(playerA, 0); assertGraveyardCount(playerA, 1);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        setup(2); library("Mountain"); addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        playLand(1, MAIN, playerA, "Arid Mesa");
        runCode("new source is a creature land", 1, MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent("Arid Mesa", playerA);
            assertTrue(source.getCardType(game).contains(CardType.CREATURE));
            assertTrue(source.getCardType(game).contains(CardType.LAND));
            assertFalse(source.isTapped());
        });
        blocked(playerA); execute(); retained(20, false, 2, 1);
        assertPermanentCount(playerA, "Nature's Revolt", 1);
        assertHandCount(playerA, 0); assertGraveyardCount(playerA, 0);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        setup(0); library("Mountain"); addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        castSpell(1, MAIN, playerA, "Pithing Needle"); setChoice(playerA, "Arid Mesa");
        waitStackResolved(1, MAIN, playerA); blocked(playerA); execute();
        retained(20, false, 3, 1); assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, "Plains", 1); assertTappedCount("Plains", true, 1);
        assertHandCount(playerA, 0); assertGraveyardCount(playerA, 0);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        setup(0); library("Mountain");
        runCode("snapshot real commander registration and watcher", 1, MAIN, playerA, (info, player, game) -> {
            Card commander = getCommandCards(playerA).stream()
                    .filter(c -> c.getName().equals("Isamaru, Hound of Konda")).findFirst()
                    .orElseThrow(() -> new AssertionError("missing fixture"));
            commanderId = commander.getId();
            commanderZone = game.getState().getZone(commanderId);
            commanderIds = new HashSet<>(player.getCommandersIds());
            assertTrue(commanderIds.contains(commanderId));
            assertEquals(1, commanderIds.size());
            assertEquals(Zone.COMMAND, commanderZone);
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            commanderPlays = watcher.getPlaysCount(commanderId);
            playerPlays = watcher.getPlayerCount(player.getId());
        });
        find("Mountain");
        runCode("fetch did not cast or move commander", 1, MAIN, playerA, (info, player, game) -> {
            assertNotNull(game.getCard(commanderId));
            assertEquals("Isamaru, Hound of Konda", game.getCard(commanderId).getName());
            assertEquals(Zone.COMMAND, game.getState().getZone(commanderId));
            assertEquals(commanderZone, game.getState().getZone(commanderId));
            assertEquals(commanderIds, player.getCommandersIds());
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            assertEquals(commanderPlays, watcher.getPlaysCount(commanderId));
            assertEquals(playerPlays, watcher.getPlayerCount(player.getId()));
        });
        execute(); ordinaryResult("Mountain");
        assertCommandZoneCount(playerA, "Isamaru, Hound of Konda", 1);
        assertCommandZoneCount(playerB, "Isamaru, Hound of Konda", 1);
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        annexSetup(); activateAndCheckCosts(true, 19);
        runCode("return source before original ability resolves", 1, MAIN, playerA, (info, player, game) -> {
            assertEquals(1, player.getLibrary().getCards(game).size());
            assertEquals("Mountain", player.getLibrary().getCards(game).get(0).getName());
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
        });
        addTarget(playerA, "Mountain"); setChoice(playerB, true);
        waitStackResolved(1, MAIN, playerA);
        runCode("original controller retained and new source untouched", 1, MAIN, playerA, (info, player, game) -> {
            Permanent returned = game.getPermanent(sourceId);
            assertNotNull(returned);
            assertEquals(sourceId, returned.getId());
            assertEquals(playerB.getId(), returned.getOwnerId());
            assertEquals(playerB.getId(), returned.getControllerId());
            assertEquals(Zone.BATTLEFIELD, game.getState().getZone(sourceId));
            assertTrue(returned.getZoneChangeCounter(game) > sourceCounter);
            assertFalse(returned.isTapped());
            assertEquals(playerA.getId(), getPermanent("Mountain", playerA).getControllerId());
            assertEquals(19, player.getLife());
        });
        execute(); annexResult();
        assertPermanentCount(playerA, 5); assertPermanentCount(playerB, 2);
        assertPermanentCount(playerA, "Arid Mesa", 0); assertPermanentCount(playerB, "Arid Mesa", 1);
        Permanent returned = getPermanent("Arid Mesa", playerB);
        assertEquals(sourceId, returned.getId());
        assertEquals(playerB.getId(), returned.getOwnerId());
        assertEquals(playerB.getId(), returned.getControllerId());
        assertTappedCount("Arid Mesa", false, 1);
        assertGraveyardCount(playerA, "Arid Mesa", 0); assertGraveyardCount(playerB, "Arid Mesa", 0);
        assertGraveyardCount(playerB, 0);
    }
}
