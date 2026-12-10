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

public class CicGeneratedThreeVisitsTest extends CardTestPlayerBase {
    private boolean failToFind;
    private int cancelledSearches;

    @Override
    protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
        return new SearchPlayer(new TestComputerPlayer(name, range));
    }

    private final class SearchPlayer extends TestPlayer {
        SearchPlayer(TestComputerPlayer computer) { super(computer); }
        SearchPlayer(SearchPlayer other) { super(other); }
        @Override
        public TestPlayer copy() { return new SearchPlayer(this); }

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
            if (target instanceof TargetCardInLibrary && getId().equals(playerA.getId())) {
                assertTrue(target.isNotTarget());
                assertFalse(target.isRequired());
            }
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private void prepareFixture() {
        failToFind = false;
        cancelledSearches = 0;
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Three Visits");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void scheduleCast() {
        setChoice(playerB, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Three Visits");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("Visits resolved", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "Three Visits", 1);
    }

    private void assertResolved(int cancellations) {
        assertEquals("Search decisions returning no card", cancellations, cancelledSearches);
        assertHandCount(playerA, "Three Visits", 0);
        assertGraveyardCount(playerA, "Three Visits", 1);
        assertGraveyardCount(playerA, 1);
        assertTappedCount("Forest", true, 2);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void BasicForestEntersUntapped() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Forest", 2);
        addTarget(playerA, "Forest");
        scheduleCast();
        execute();
        assertResolved(0);
        assertPermanentCount(playerA, 3);
        assertPermanentCount(playerA, "Forest", 3);
        assertTappedCount("Forest", false, 1);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Forest", 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerB, 1);
    }

    @Test
    public void NonbasicTaigaQualifies() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addTarget(playerA, "Taiga");
        scheduleCast();
        execute();
        assertResolved(0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerA, 3);
        assertTappedCount("Taiga", false, 1);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertPermanentCount(playerB, "Taiga", 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void FetchedTaigaProducesManaImmediately() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addCard(Zone.HAND, playerA, "Mountain");
        addTarget(playerA, "Taiga");
        scheduleCast();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        checkManaPool("fetched Taiga produced red", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "R", 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain");
        execute();
        assertResolved(0);
        assertPermanentCount(playerA, "Taiga", 1);
        assertTappedCount("Taiga", true, 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", false, 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 4);
        assertHandCount(playerA, "Mountain", 0);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Taiga", 0);
    }

    @Test
    public void TempleGardenCanStillEnterTappedByItsOwnReplacement() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Temple Garden");
        addTarget(playerA, "Temple Garden");
        setChoice(playerA, false);
        scheduleCast();
        execute();
        assertResolved(0);
        assertPermanentCount(playerA, "Temple Garden", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 3);
        assertTappedCount("Temple Garden", true, 1);
        assertTappedCount("Temple Garden", false, 0);
        assertLife(playerA, 20);
        assertLibraryCount(playerA, "Temple Garden", 0);
        assertLibraryCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Temple Garden", 0);
    }

    @Test
    public void MountainOnlyLandCannotBeFound() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Mountain");
        scheduleCast();
        execute();
        assertResolved(1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 2);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void CommandTowerCannotBeFound() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Command Tower");
        scheduleCast();
        execute();
        assertResolved(1);
        assertLibraryCount(playerA, "Command Tower", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Command Tower", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 2);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Command Tower", 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void OnlyOneOfSeveralForestLandsMoves() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addCard(Zone.LIBRARY, playerA, "Savannah");
        addTarget(playerA, "Taiga");
        scheduleCast();
        execute();
        assertResolved(0);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, "Savannah", 1);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Savannah", 0);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerA, 3);
        assertTappedCount("Taiga", false, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Savannah", 0);
        assertGraveyardCount(playerA, "Taiga", 0);
    }

    @Test
    public void MayFailToFindWithEligibleForestPresent() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Forest");
        failToFind = true;
        scheduleCast();
        execute();
        assertResolved(1);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 2);
        assertTappedCount("Forest", false, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Forest", 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void EmptyLibraryStillResolvesAndShuffles() {
        prepareFixture();
        scheduleCast();
        execute();
        assertResolved(1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 2);
        assertTappedCount("Forest", false, 0);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertPermanentCount(playerB, 1);
    }

    @Test
    public void OnlyControllerLibraryIsSearched() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addCard(Zone.LIBRARY, playerB, "Savannah");
        addCard(Zone.LIBRARY, playerB, "Mountain");
        addTarget(playerA, "Taiga");
        scheduleCast();
        execute();
        assertResolved(0);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Savannah", 0);
        assertPermanentCount(playerA, 3);
        assertTappedCount("Taiga", false, 1);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, 0);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertLibraryCount(playerB, "Savannah", 1);
        assertLibraryCount(playerB, "Mountain", 1);
        assertLibraryCount(playerB, "Taiga", 0);
        assertLibraryCount(playerB, 2);
        assertPermanentCount(playerB, "Savannah", 0);
        assertPermanentCount(playerB, "Mountain", 0);
        assertPermanentCount(playerB, "Taiga", 0);
        assertPermanentCount(playerB, 1);
        assertHandCount(playerB, "Savannah", 0);
        assertHandCount(playerB, "Mountain", 0);
        assertGraveyardCount(playerB, "Savannah", 0);
        assertGraveyardCount(playerB, "Mountain", 0);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addTarget(playerA, "Taiga");
        scheduleCast();
        execute();
        assertResolved(0);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerA, 3);
        assertTappedCount("Taiga", false, 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void FailedFindShufflesExactlyOnce() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Mountain", 2);
        addCard(Zone.LIBRARY, playerA, "Command Tower");
        scheduleCast();
        execute();
        assertResolved(1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
        assertLibraryCount(playerA, "Mountain", 2);
        assertLibraryCount(playerA, "Command Tower", 1);
        assertLibraryCount(playerA, 3);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerA, "Command Tower", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 2);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Command Tower", 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void CounteredVisitsDoesNotSearchOrShuffle() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Three Visits", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Three Visits");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("Visits countered", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "Three Visits", 1);
        execute();
        assertEquals(0, cancelledSearches);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 0);
        assertLibraryCount(playerA, "Taiga", 1);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, 2);
        assertPermanentCount(playerA, "Taiga", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, 2);
        assertTappedCount("Forest", true, 2);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerA, "Three Visits", 1);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertGraveyardCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, 1);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertPermanentCount(playerB, "Island", 2);
        assertPermanentCount(playerB, 3);
        assertTappedCount("Island", true, 2);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertGraveyardCount(playerB, 1);
        assertLibraryCount(playerB, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
