package org.mage.test.cards.cic;

import mage.abilities.Ability;
import mage.cards.Cards;
import mage.constants.Outcome;
import mage.constants.PhaseStep;
import mage.constants.RangeOfInfluence;
import mage.constants.Zone;
import mage.counters.CounterType;
import mage.game.Game;
import mage.target.TargetCard;
import mage.target.common.TargetCardInLibrary;
import org.junit.Test;
import org.mage.test.player.TestComputerPlayer;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.*;

public class CicGeneratedRampantGrowthTest extends CardTestPlayerBase {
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

    private void prepareGrowth() {
        failToFind = false;
        cancelledSearches = 0;
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Rampant Growth");
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void prepareSingleBasic(String name) {
        prepareGrowth();
        addCard(Zone.LIBRARY, playerA, name);
    }

    private void scheduleResolution(String selected) {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Rampant Growth");
        if (selected != null) {
            addTarget(playerA, selected);
        }
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("Growth resolved", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "Rampant Growth", 1);
    }

    private void prepareShuffleWitness() {
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        setChoice(playerB, true);
    }

    private void assertGrowthResolved(int tappedForests, int cancellations) {
        assertHandCount(playerA, "Rampant Growth", 0);
        assertGraveyardCount(playerA, "Rampant Growth", 1);
        assertPermanentCount(playerA, "Rampant Growth", 0);
        assertTappedCount("Forest", true, tappedForests);
        assertEquals(cancellations, cancelledSearches);
    }

    private void assertFetched(String name) {
        assertLibraryCount(playerA, name, 0);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertPermanentCount(playerA, name, name.equals("Forest") ? 3 : 1);
        assertPermanentCount(playerB, name, 0);
        assertTappedCount(name, true, name.equals("Forest") ? 3 : 1);
    }

    private void assertSingleBasicResult(String name) {
        assertGrowthResolved(name.equals("Forest") ? 3 : 2, 0);
        assertFetched(name);
        assertPermanentCount(playerA, 3);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    private void assertStillInLibrary(String name, int count) {
        assertLibraryCount(playerA, name, count);
        assertHandCount(playerA, name, 0);
        assertGraveyardCount(playerA, name, 0);
        assertPermanentCount(playerA, name, 0);
        assertPermanentCount(playerB, name, 0);
    }

    @Test
    public void BasicForestEntersTapped() {
        prepareSingleBasic("Forest");
        scheduleResolution("Forest");
        execute();
        assertSingleBasicResult("Forest");
        assertTappedCount("Forest", false, 0);
    }

    @Test
    public void BasicPlainsQualifies() {
        prepareSingleBasic("Plains");
        scheduleResolution("Plains");
        execute();
        assertSingleBasicResult("Plains");
    }

    @Test
    public void BasicIslandQualifies() {
        prepareSingleBasic("Island");
        scheduleResolution("Island");
        execute();
        assertSingleBasicResult("Island");
    }

    @Test
    public void BasicSwampQualifies() {
        prepareSingleBasic("Swamp");
        scheduleResolution("Swamp");
        execute();
        assertSingleBasicResult("Swamp");
    }

    @Test
    public void BasicMountainQualifies() {
        prepareSingleBasic("Mountain");
        scheduleResolution("Mountain");
        execute();
        assertSingleBasicResult("Mountain");
    }

    @Test
    public void SnowCoveredForestQualifies() {
        prepareSingleBasic("Snow-Covered Forest");
        scheduleResolution("Snow-Covered Forest");
        execute();
        assertSingleBasicResult("Snow-Covered Forest");
    }

    @Test
    public void BasicWastesWithoutLandSubtypeQualifies() {
        prepareSingleBasic("Wastes");
        scheduleResolution("Wastes");
        execute();
        assertSingleBasicResult("Wastes");
    }

    @Test
    public void NonbasicTaigaAndCommandTowerAreRejected() {
        prepareGrowth();
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addCard(Zone.LIBRARY, playerA, "Command Tower");
        scheduleResolution(null);
        execute();
        assertGrowthResolved(2, 1);
        assertStillInLibrary("Taiga", 1);
        assertStillInLibrary("Command Tower", 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 2);
        assertPermanentCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void NonlandCardCannotBeFound() {
        prepareGrowth();
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        scheduleResolution(null);
        execute();
        assertGrowthResolved(2, 1);
        assertStillInLibrary("Grizzly Bears", 1);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 2);
        assertPermanentCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void OnlyOneBasicLandMoves() {
        prepareGrowth();
        addCard(Zone.LIBRARY, playerA, "Wastes");
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.LIBRARY, playerA, "Island");
        scheduleResolution("Wastes");
        execute();
        assertGrowthResolved(2, 0);
        assertFetched("Wastes");
        assertStillInLibrary("Plains", 1);
        assertStillInLibrary("Island", 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 3);
        assertPermanentCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void MayFailToFindWithBasicLandPresent() {
        prepareSingleBasic("Wastes");
        failToFind = true;
        scheduleResolution(null);
        execute();
        assertGrowthResolved(2, 1);
        assertStillInLibrary("Wastes", 1);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 2);
        assertPermanentCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void EmptyLibraryStillResolvesAndShuffles() {
        prepareGrowth();
        prepareShuffleWitness();
        scheduleResolution(null);
        execute();
        assertGrowthResolved(2, 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 2);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void SearchAndDestinationUseControllerNotOpponent() {
        prepareSingleBasic("Wastes");
        addCard(Zone.LIBRARY, playerB, "Plains");
        scheduleResolution("Wastes");
        execute();
        assertGrowthResolved(2, 0);
        assertFetched("Wastes");
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerA, "Plains", 0);
        assertPermanentCount(playerA, "Plains", 0);
        assertHandCount(playerA, "Plains", 0);
        assertGraveyardCount(playerA, "Plains", 0);
        assertLibraryCount(playerB, 1);
        assertLibraryCount(playerB, "Plains", 1);
        assertLibraryCount(playerB, "Wastes", 0);
        assertPermanentCount(playerB, "Plains", 0);
        assertHandCount(playerB, "Plains", 0);
        assertGraveyardCount(playerB, "Plains", 0);
        assertHandCount(playerB, "Wastes", 0);
        assertGraveyardCount(playerB, "Wastes", 0);
        assertPermanentCount(playerA, 3);
        assertPermanentCount(playerB, 0);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, 0);
    }

    @Test
    public void FetchedLandCannotTapForManaUntilUntapped() {
        prepareSingleBasic("Mountain");
        addCard(Zone.HAND, playerA, "Swamp");
        scheduleResolution("Mountain");
        checkPlayableAbility("fetched land remains tapped", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", false);
        checkHandCount("land play still available", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Swamp");
        execute();
        assertGrowthResolved(2, 0);
        assertFetched("Mountain");
        assertPermanentCount(playerA, "Swamp", 1);
        assertTappedCount("Swamp", false, 1);
        assertHandCount(playerA, "Swamp", 0);
        assertGraveyardCount(playerA, "Swamp", 0);
        assertLibraryCount(playerA, "Swamp", 0);
        assertPermanentCount(playerA, 4);
        assertPermanentCount(playerB, 0);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        prepareSingleBasic("Wastes");
        addCard(Zone.LIBRARY, playerA, "Plains");
        prepareShuffleWitness();
        scheduleResolution("Wastes");
        execute();
        assertGrowthResolved(2, 0);
        assertFetched("Wastes");
        assertStillInLibrary("Plains", 1);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 3);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void FailedFindShufflesExactlyOnce() {
        prepareSingleBasic("Wastes");
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.LIBRARY, playerA, "Taiga");
        failToFind = true;
        prepareShuffleWitness();
        scheduleResolution(null);
        execute();
        assertGrowthResolved(2, 1);
        assertStillInLibrary("Wastes", 1);
        assertStillInLibrary("Plains", 1);
        assertStillInLibrary("Taiga", 1);
        assertLibraryCount(playerA, 3);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 2);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void CounteredGrowthDoesNotSearchOrShuffle() {
        prepareSingleBasic("Wastes");
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Rampant Growth", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell",
                "Rampant Growth", "Rampant Growth");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("Growth countered", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "Rampant Growth", 1);
        execute();
        assertGrowthResolved(2, 0);
        assertStillInLibrary("Wastes", 1);
        assertStillInLibrary("Plains", 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerA, 2);
        assertPermanentCount(playerB, 3);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerB, "Counterspell", 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertTappedCount("Island", true, 2);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 0);
    }
}
