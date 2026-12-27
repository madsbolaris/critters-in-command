package org.mage.test.cards.cic;

import java.util.HashSet;
import java.util.Set;
import java.util.UUID;
import mage.abilities.Ability;
import mage.cards.Card;
import mage.cards.Cards;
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

public class CicGeneratedFloodedStrandTest extends CardTestCommanderDuelBase {

    private static final String STRAND = "Flooded Strand";
    private static final String FETCH = "{T}, Pay 1 life, Sacrifice";
    private static final String ISAMARU = "Isamaru, Hound of Konda";
    private static final String TRICKSTER = "Cosi's Trickster";

    private boolean failToFind;
    private int cancelledSearches;
    private UUID sourceId;
    private int sourceZcc;
    private UUID fixtureId;
    private UUID commanderId;
    private Set<UUID> commanderSet;
    private int playsCount;
    private int playerCount;

    public CicGeneratedFloodedStrandTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new SearchPlayer(new TestComputerPlayer(name, range));
    }

    private final class SearchPlayer extends TestPlayer {
        SearchPlayer(TestComputerPlayer computer) {
            super(computer);
        }

        SearchPlayer(SearchPlayer other) {
            super(other);
        }

        @Override
        public TestPlayer copy() {
            return new SearchPlayer(this);
        }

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

    private void baseSetup(boolean sourceOnBattlefield) {
        failToFind = false;
        cancelledSearches = 0;
        sourceId = null;
        sourceZcc = 0;
        fixtureId = null;
        commanderId = null;
        commanderSet = null;
        playsCount = -1;
        playerCount = -1;
        setLife(playerA, 20);
        setLife(playerB, 20);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.COMMAND, playerA, ISAMARU);
        addCard(Zone.COMMAND, playerB, ISAMARU);
        addCard(Zone.BATTLEFIELD, playerB, TRICKSTER);
        if (sourceOnBattlefield) {
            addCard(Zone.BATTLEFIELD, playerA, STRAND);
        }
        skipInitShuffling();
    }

    private void fetch(String selection) {
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH);
        if (selection != null) {
            addTarget(playerA, selection);
        }
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    private void expectShuffle() {
        setChoice(playerB, true);
    }

    private void runGame() {
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
    }

    private void assertPaid(int lifeA) {
        assertLife(playerA, lifeA);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, STRAND, 0);
        assertGraveyardCount(playerA, STRAND, 1);
    }

    private void assertFound(String name) {
        assertPermanentCount(playerA, name, 1);
        assertLibraryCount(playerA, name, 0);
        assertTappedCount(name, false, 1);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
    }

    private void assertShuffles(int count) {
        assertCounterCount(playerB, TRICKSTER, CounterType.P1P1, count);
    }

    private void assertUnactivated(String libraryCard) {
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, STRAND, 1);
        assertTappedCount(STRAND, false, 1);
        assertGraveyardCount(playerA, STRAND, 0);
        assertLibraryCount(playerA, libraryCard, 1);
        assertLibraryCount(playerA, 1);
        assertShuffles(0);
        assertEquals(0, cancelledSearches);
    }

    private void simpleSuccess(String name) {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, name);
        fetch(name);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertFound(name);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    private void annexSource() {
        addCard(Zone.BATTLEFIELD, playerB, STRAND);
        addCard(Zone.LIBRARY, playerB, "Island");
        addCard(Zone.HAND, playerA, "Annex");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Annex", STRAND);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("source owned by B controlled by A", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(STRAND, playerA);
            assertNotNull(source);
            assertEquals(playerB.getId(), source.getOwnerId());
            assertEquals(playerA.getId(), source.getControllerId());
            sourceId = source.getId();
            sourceZcc = source.getZoneChangeCounter(game);
        });
    }

    @Test
    public void FirstSubtypeBasicQualifies() {
        simpleSuccess("Plains");
    }

    @Test
    public void SecondSubtypeBasicQualifies() {
        simpleSuccess("Island");
    }

    @Test
    public void FirstSubtypeSnowBasicQualifies() {
        simpleSuccess("Snow-Covered Plains");
    }

    @Test
    public void SecondSubtypeSnowBasicQualifies() {
        simpleSuccess("Snow-Covered Island");
    }

    @Test
    public void FirstSubtypeNonbasicQualifies() {
        simpleSuccess("Plateau");
    }

    @Test
    public void SecondSubtypeNonbasicQualifies() {
        simpleSuccess("Underground Sea");
    }

    @Test
    public void DualWithBothMatchingSubtypesMovesOnlyOnce() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Tundra");
        runCode("capture Tundra", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Card tundra = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Tundra"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            fixtureId = tundra.getId();
        });
        fetch("Tundra");
        expectShuffle();
        runGame();
        assertPaid(19);
        assertFound("Tundra");
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 1);
        assertNotNull(fixtureId);
        assertEquals(fixtureId, getPermanent("Tundra", playerA).getId());
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void UnrelatedSubtypeCardsAreRejected() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.LIBRARY, playerA, "Badlands");
        fetch(null);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertEquals(1, cancelledSearches);
        assertLibraryCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, "Badlands", 1);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 0);
        assertShuffles(1);
    }

    @Test
    public void WastesAndCommandTowerAreRejected() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Wastes");
        addCard(Zone.LIBRARY, playerA, "Command Tower");
        fetch(null);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertEquals(1, cancelledSearches);
        assertLibraryCount(playerA, "Wastes", 1);
        assertLibraryCount(playerA, "Command Tower", 1);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 0);
        assertShuffles(1);
    }

    @Test
    public void MatchingSubtypeNonlandCardQualifies() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        runCode("prepare quality fixture", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Card orn = player.getLibrary().getCards(game).stream()
                    .filter(c -> c.getName().equals("Ornithopter"))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            orn.getSubtype().add(SubType.PLAINS);
            assertTrue(orn.isArtifact());
            assertFalse(orn.isLand());
            assertTrue(orn.getSubtype().contains(SubType.PLAINS));
            fixtureId = orn.getId();
        });
        fetch("Ornithopter");
        expectShuffle();
        runGame();
        assertPaid(19);
        assertFound("Ornithopter");
        assertLibraryCount(playerA, 0);
        Permanent found = getPermanent("Ornithopter", playerA);
        assertNotNull(fixtureId);
        assertEquals(fixtureId, found.getId());
        assertTrue(found.isArtifact());
        assertFalse(found.isLand());
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void OnlyOneOfSeveralEligibleCardsMoves() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.LIBRARY, playerA, "Island");
        fetch("Plains");
        expectShuffle();
        runGame();
        assertPaid(19);
        assertFound("Plains");
        assertPermanentCount(playerA, "Island", 0);
        assertLibraryCount(playerA, "Island", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, 1);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void MayFailToFindWithEligibleCardPresent() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        failToFind = true;
        fetch(null);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertEquals(1, cancelledSearches);
        assertLibraryCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Plains", 0);
        assertPermanentCount(playerA, 0);
        assertShuffles(1);
    }

    @Test
    public void EmptyLibraryStillResolves() {
        baseSetup(true);
        fetch(null);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertEquals(1, cancelledSearches);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertShuffles(1);
    }

    @Test
    public void OnlyActivatingControllersLibraryAndBattlefieldAreUsed() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.LIBRARY, playerB, "Island");
        fetch("Plains");
        expectShuffle();
        runGame();
        assertPaid(19);
        assertFound("Plains");
        assertEquals(playerA.getId(), getPermanent("Plains", playerA).getControllerId());
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Island", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerB, "Island", 0);
        assertPermanentCount(playerB, "Plains", 0);
        assertPermanentCount(playerB, 1);
        assertLife(playerB, 20);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void OpponentCannotActivateSourceTheyDoNotControl() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        checkPlayableAbility("opponent cannot activate", 1, PhaseStep.PRECOMBAT_MAIN, playerB, FETCH, false);
        runGame();
        assertUnactivated("Plains");
        assertPermanentCount(playerB, STRAND, 0);
        assertPermanentCount(playerB, 1);
    }

    @Test
    public void OpponentOwnedSourceIsSacrificedToItsOwnersGraveyard() {
        baseSetup(false);
        addCard(Zone.LIBRARY, playerA, "Plains");
        annexSource();
        fetch("Plains");
        expectShuffle();
        runGame();
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, STRAND, 0);
        assertPermanentCount(playerB, STRAND, 0);
        assertGraveyardCount(playerB, STRAND, 1);
        assertGraveyardCount(playerA, STRAND, 0);
        assertGraveyardCount(playerA, "Annex", 1);
        assertFound("Plains");
        assertEquals(playerA.getId(), getPermanent("Plains", playerA).getControllerId());
        assertNotEquals(playerB.getId(), getPermanent("Plains", playerA).getControllerId());
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Island", 1);
        assertLibraryCount(playerB, 1);
        assertPermanentCount(playerA, "Island", 4);
        assertTappedCount("Island", true, 4);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void AllThreeCostsArePaidBeforeAbilityResolves() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        runCode("capture source", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(STRAND, playerA);
            assertNotNull(source);
            assertFalse(source.isTapped());
            sourceId = source.getId();
        });
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH);
        addTarget(playerA, "Plains");
        runCode("costs paid before resolution", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertEquals(19, player.getLife());
            assertNull(game.getPermanent(sourceId));
            assertTrue(player.getGraveyard().contains(sourceId));
            assertEquals(1, player.getLibrary().getCards(game).size());
            assertFalse(game.getStack().isEmpty());
            assertTrue(((Permanent) game.getLastKnownInformation(sourceId, Zone.BATTLEFIELD)).isTapped());
        });
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertFound("Plains");
        assertLibraryCount(playerA, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void TappedSourceCannotActivateAndNoCostsArePaid() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.HAND, playerB, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", STRAND);
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        runCode("source is tapped", 1, PhaseStep.BEGIN_COMBAT, playerA, (info, player, game) -> {
            Permanent source = getPermanent(STRAND, playerA);
            assertNotNull(source);
            assertTrue(source.isTapped());
        });
        checkPlayableAbility("tapped source cannot activate", 1, PhaseStep.BEGIN_COMBAT, playerA, FETCH, false);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, STRAND, 1);
        assertTappedCount(STRAND, true, 1);
        assertGraveyardCount(playerA, STRAND, 0);
        assertLibraryCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 1);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerB, 2);
        assertShuffles(0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void AbsentSourceCannotActivate() {
        baseSetup(false);
        addCard(Zone.LIBRARY, playerA, "Plains");
        checkPlayableAbility("absent source", 1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH, false);
        runGame();
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, STRAND, 0);
        assertGraveyardCount(playerA, STRAND, 0);
        assertPermanentCount(playerA, 0);
        assertLibraryCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 1);
        assertShuffles(0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void ZeroLifeCannotPayEvenWithPlatinumAngel() {
        baseSetup(true);
        setLife(playerA, 1);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life: Add");
        setChoice(playerA, "White");
        checkLife("life is zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);
        checkPlayerInGame("angel keeps player in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, true);
        checkPlayableAbility("zero life cannot pay", 1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH, false);
        runGame();
        assertLife(playerA, 0);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertTappedCount("Mana Confluence", true, 1);
        assertPermanentCount(playerA, STRAND, 1);
        assertTappedCount(STRAND, false, 1);
        assertGraveyardCount(playerA, STRAND, 0);
        assertLibraryCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 1);
        assertShuffles(0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void ExactlyOneLifeCanBePaidWithPlatinumAngel() {
        baseSetup(true);
        setLife(playerA, 1);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        fetch("Plains");
        expectShuffle();
        checkLife("paid to zero", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);
        checkPlayerInGame("angel keeps player in game", 1, PhaseStep.PRECOMBAT_MAIN, playerA, playerA, true);
        runGame();
        assertPaid(0);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertFound("Plains");
        assertLibraryCount(playerA, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void LifePaymentRestrictionPreventsActivation() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerB, "Angel of Jubilation");
        checkPlayableAbility("life payment prohibited", 1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH, false);
        runGame();
        assertUnactivated("Plains");
        assertPermanentCount(playerB, "Angel of Jubilation", 1);
        assertPermanentCount(playerB, 2);
    }

    @Test
    public void LifePaymentIsNotPreventableDamage() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Urza's Armor");
        fetch("Plains");
        expectShuffle();
        runGame();
        assertPaid(19);
        assertPermanentCount(playerA, "Urza's Armor", 1);
        assertFound("Plains");
        assertLibraryCount(playerA, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void StifleCountersAbilityButDoesNotRefundCosts() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.HAND, playerB, "Stifle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Stifle");
        addTarget(playerB, "stack ability ({T}, Pay 1 life, Sacrifice");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        runGame();
        assertPaid(19);
        assertGraveyardCount(playerB, "Stifle", 1);
        assertPermanentCount(playerA, "Plains", 0);
        assertLibraryCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, 0);
        assertShuffles(0);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        fetch("Plains");
        expectShuffle();
        runGame();
        assertPaid(19);
        assertFound("Plains");
        assertLibraryCount(playerA, "Island", 1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 1);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void IntentionalZeroFindShufflesExactlyOnce() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.LIBRARY, playerA, "Island");
        failToFind = true;
        fetch(null);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertEquals(1, cancelledSearches);
        assertLibraryCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, "Island", 1);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, 0);
        assertShuffles(1);
    }

    @Test
    public void EmptyLibrarySearchShufflesExactlyOnce() {
        baseSetup(true);
        fetch(null);
        expectShuffle();
        runGame();
        assertPaid(19);
        assertEquals(1, cancelledSearches);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, 0);
        assertShuffles(1);
    }

    @Test
    public void FetchedOrdinaryBasicCanTapForManaImmediately() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        fetch("Plains");
        expectShuffle();
        checkPlayableAbility("fetched Plains mana usable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}");
        checkManaPool("white mana added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 1);
        runGame();
        assertPaid(19);
        assertPermanentCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, "Plains", 0);
        assertTappedCount("Plains", true, 1);
        assertLibraryCount(playerA, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void FetchingDoesNotConsumeLandPlayAllowance() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Island");
        fetch("Plains");
        expectShuffle();
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island");
        runGame();
        assertPaid(19);
        assertFound("Plains");
        assertPermanentCount(playerA, "Island", 1);
        assertHandCount(playerA, "Island", 0);
        assertHandCount(playerA, 0);
        assertPermanentCount(playerA, 2);
        assertLibraryCount(playerA, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void FetchedCardStillObeysTappedEntryReplacement() {
        baseSetup(false);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Root Maze");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, STRAND);
        addCard(Zone.HAND, playerA, "Twiddle");
        checkPlayableAbility("funding Island usable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, STRAND);
        runCode("Root Maze taps played fetch", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(STRAND, playerA);
            assertNotNull(source);
            assertTrue(source.isTapped());
        });
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", STRAND);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        runCode("Twiddle readied fetch", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(STRAND, playerA);
            assertNotNull(source);
            assertFalse(source.isTapped());
        });
        fetch("Plains");
        expectShuffle();
        checkPlayableAbility("tapped Plains has no mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}", false);
        runGame();
        assertPaid(19);
        assertPermanentCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, "Plains", 0);
        assertTappedCount("Plains", true, 1);
        assertPermanentCount(playerA, "Root Maze", 1);
        assertPermanentCount(playerA, "Island", 1);
        assertTappedCount("Island", true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertHandCount(playerA, 0);
        assertPermanentCount(playerA, 3);
        assertLibraryCount(playerA, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void FetchedCardStillObeysItsApplicableEntryReplacement() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Hallowed Fountain");
        fetch("Hallowed Fountain");
        setChoice(playerA, true);
        expectShuffle();
        runGame();
        assertPaid(17);
        assertFound("Hallowed Fountain");
        assertLibraryCount(playerA, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void NewlyPlayedAnimatedFetchSourceCannotPayTapCost() {
        baseSetup(false);
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Nature's Revolt");
        addCard(Zone.HAND, playerA, STRAND);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, STRAND);
        runCode("source is newly controlled creature land", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Permanent source = getPermanent(STRAND, playerA);
            assertNotNull(source);
            assertTrue(source.isCreature(game));
            assertTrue(source.isLand(game));
            assertFalse(source.wasControlledFromStartOfControllerTurn());
        });
        checkPlayableAbility("summoning sick source", 1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH, false);
        runGame();
        assertUnactivated("Plains");
        assertHandCount(playerA, STRAND, 0);
    }

    @Test
    public void PithingNeedleProhibitsNonmanaFetchActivation() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, STRAND);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("needle prohibits fetch", 1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH, false);
        runGame();
        assertUnactivated("Island");
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount("Plains", true, 1);
        assertPermanentCount(playerA, 3);
    }

    @Test
    public void FetchLeavesCommanderIdentityZoneAndCastCountsUnchanged() {
        baseSetup(true);
        addCard(Zone.LIBRARY, playerA, "Island");
        runCode("snapshot commander", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            Card commander = getCommandCards(playerA).stream()
                    .filter(c -> c.getName().equals(ISAMARU))
                    .findFirst().orElseThrow(() -> new AssertionError("missing fixture"));
            commanderId = commander.getId();
            assertEquals(Zone.COMMAND, game.getState().getZone(commanderId));
            commanderSet = new HashSet<>(player.getCommandersIds());
            assertTrue(commanderSet.contains(commanderId));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            playsCount = watcher.getPlaysCount(commanderId);
            playerCount = watcher.getPlayerCount(player.getId());
        });
        fetch("Island");
        expectShuffle();
        runCode("commander unchanged", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertNotNull(commanderId);
            assertNotNull(game.getCard(commanderId));
            assertEquals(Zone.COMMAND, game.getState().getZone(commanderId));
            assertEquals(commanderSet, new HashSet<>(player.getCommandersIds()));
            assertTrue(player.getCommandersIds().contains(commanderId));
            CommanderPlaysCountWatcher watcher = game.getState().getWatcher(CommanderPlaysCountWatcher.class);
            assertNotNull(watcher);
            assertEquals(playsCount, watcher.getPlaysCount(commanderId));
            assertEquals(playerCount, watcher.getPlayerCount(player.getId()));
        });
        runGame();
        assertPaid(19);
        assertFound("Island");
        assertLibraryCount(playerA, 0);
        assertCommandZoneCount(playerA, ISAMARU, 1);
        assertPermanentCount(playerA, ISAMARU, 0);
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }

    @Test
    public void OriginalAbilityResolvesAfterSourceReentersWithNewZoneIdentity() {
        baseSetup(false);
        addCard(Zone.LIBRARY, playerA, "Plains");
        annexSource();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FETCH);
        addTarget(playerA, "Plains");
        runCode("return source before resolution", 1, PhaseStep.PRECOMBAT_MAIN, playerA, (info, player, game) -> {
            assertNotNull(sourceId);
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
            assertTrue(returned.getZoneChangeCounter(game) > sourceZcc);
            assertFalse(game.getStack().isEmpty());
            assertTrue(game.getStack().stream().anyMatch(o -> o.getControllerId().equals(playerA.getId())));
            assertEquals(1, player.getLibrary().getCards(game).size());
        });
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        expectShuffle();
        runGame();
        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertFound("Plains");
        assertEquals(playerA.getId(), getPermanent("Plains", playerA).getControllerId());
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, "Island", 1);
        assertLibraryCount(playerB, 1);
        assertGraveyardCount(playerA, "Annex", 1);
        assertPermanentCount(playerA, STRAND, 0);
        assertPermanentCount(playerB, STRAND, 1);
        assertGraveyardCount(playerB, STRAND, 0);
        assertGraveyardCount(playerA, STRAND, 0);
        assertTappedCount(STRAND, false, 1);
        Permanent returned = getPermanent(STRAND, playerB);
        assertNotNull(returned);
        assertEquals(sourceId, returned.getId());
        assertEquals(playerB.getId(), returned.getOwnerId());
        assertEquals(playerB.getId(), returned.getControllerId());
        assertShuffles(1);
        assertEquals(0, cancelledSearches);
    }
}
