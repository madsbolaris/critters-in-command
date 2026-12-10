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

public class CicGeneratedNaturesLoreTest extends CardTestPlayerBase {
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
            return super.chooseTarget(outcome, cards, target, source, game);
        }
    }

    private void prepareFixture() {
        failToFind = false;
        cancelledSearches = 0;
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        setLife(playerA, 20);
        setLife(playerB, 20);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Nature's Lore", 1);
        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void scheduleCast(String selection, boolean countered) {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Nature's Lore");
        if (selection != null) {
            addTarget(playerA, selection);
        }
        if (countered) {
            castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Nature's Lore");
            waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        }
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("Lore resolved", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "Nature's Lore", 1);
    }

    private void assertResolved(int ownLibrary, int ownPermanents,
                                int opponentLibrary, int opponentPermanents,
                                int opponentGraveyard, int cancellations) {
        assertLibraryCount(playerA, ownLibrary);
        assertLibraryCount(playerB, opponentLibrary);
        assertPermanentCount(playerA, ownPermanents);
        assertPermanentCount(playerB, opponentPermanents);
        assertHandCount(playerA, 0);
        assertHandCount(playerB, 0);
        assertHandCount(playerA, "Nature's Lore", 0);
        assertGraveyardCount(playerA, "Nature's Lore", 1);
        assertGraveyardCount(playerA, 1);
        assertGraveyardCount(playerB, opponentGraveyard);
        assertTappedCount("Forest", true, 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertEquals("Cancelled controller-library searches", cancellations, cancelledSearches);
    }

    @Test
    public void basicForestEntersUntapped() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        scheduleCast("Forest", false);
        execute();
        assertResolved(0, 3, 0, 0, 0, 0);
        assertLibraryCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, "Forest", 3);
        assertPermanentCount(playerB, "Forest", 0);
        assertTappedCount("Forest", false, 1);
        assertHandCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Forest", 0);
    }

    @Test
    public void nonbasicTaigaIsLegalAndUntapped() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga", 1);
        scheduleCast("Taiga", false);
        execute();
        assertResolved(0, 3, 0, 0, 0, 0);
        assertLibraryCount(playerA, "Taiga", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerB, "Taiga", 0);
        assertTappedCount("Taiga", false, 1);
        assertHandCount(playerA, "Taiga", 0);
        assertGraveyardCount(playerA, "Taiga", 0);
    }

    @Test
    public void FetchedTaigaProducesManaImmediately() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga", 1);
        addCard(Zone.HAND, playerA, "Mountain", 1);
        scheduleCast("Taiga", false);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        checkManaPool("fetched Taiga produced red", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "R", 1);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain");
        execute();
        assertResolved(0, 4, 0, 0, 0, 0);
        assertLibraryCount(playerA, "Taiga", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerB, "Taiga", 0);
        assertTappedCount("Taiga", true, 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", false, 1);
        assertHandCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Taiga", 0);
    }

    @Test
    public void FetchedTempleGardenRetainsItsOwnEntryReplacement() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Temple Garden", 1);
        setChoice(playerA, false);
        scheduleCast("Temple Garden", false);
        execute();
        assertResolved(0, 3, 0, 0, 0, 0);
        assertLibraryCount(playerA, "Temple Garden", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Temple Garden", 1);
        assertPermanentCount(playerB, "Temple Garden", 0);
        assertTappedCount("Temple Garden", true, 1);
        assertTappedCount("Temple Garden", false, 0);
        assertLife(playerA, 20);
        assertHandCount(playerA, "Temple Garden", 0);
        assertGraveyardCount(playerA, "Temple Garden", 0);
    }

    @Test
    public void MountainOnlyCardCannotBeFound() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Mountain", 1);
        scheduleCast(null, false);
        execute();
        assertResolved(1, 2, 0, 0, 0, 1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerB, "Mountain", 0);
        assertHandCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerA, "Mountain", 0);
    }

    @Test
    public void CommandTowerCannotBeFound() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Command Tower", 1);
        scheduleCast(null, false);
        execute();
        assertResolved(1, 2, 0, 0, 0, 1);
        assertLibraryCount(playerA, "Command Tower", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Command Tower", 0);
        assertPermanentCount(playerB, "Command Tower", 0);
        assertHandCount(playerA, "Command Tower", 0);
        assertGraveyardCount(playerA, "Command Tower", 0);
    }

    @Test
    public void SearchMovesOnlyOneOfMultipleForests() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga", 1);
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        scheduleCast("Taiga", false);
        execute();
        assertResolved(1, 3, 0, 0, 0, 0);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerB, "Taiga", 0);
        assertTappedCount("Taiga", false, 1);
        assertTappedCount("Forest", false, 0);
        assertHandCount(playerA, "Taiga", 0);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertGraveyardCount(playerA, "Forest", 0);
    }

    @Test
    public void MayFailToFindEvenWhenForestIsPresent() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        failToFind = true;
        scheduleCast(null, false);
        execute();
        assertResolved(1, 2, 0, 0, 0, 1);
        assertLibraryCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerB, "Forest", 0);
        assertTappedCount("Forest", false, 0);
        assertHandCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Forest", 0);
    }

    @Test
    public void EmptyLibraryStillResolvesAndShuffles() {
        prepareFixture();
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster", 1);
        setChoice(playerB, true);
        scheduleCast(null, false);
        execute();
        assertResolved(0, 2, 0, 1, 0, 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertTappedCount("Forest", false, 0);
        assertLibraryCount(playerA, "Forest", 0);
        assertPermanentCount(playerB, "Forest", 0);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void SearchUsesOnlyControllerLibraryAndBattlefield() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga", 1);
        addCard(Zone.LIBRARY, playerB, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 1);
        scheduleCast("Taiga", false);
        execute();
        assertResolved(0, 3, 1, 1, 0, 0);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, "Forest", 0);
        assertLibraryCount(playerB, "Forest", 1);
        assertLibraryCount(playerB, "Taiga", 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerB, "Taiga", 0);
        assertPermanentCount(playerB, "Forest", 0);
        assertPermanentCount(playerB, "Mountain", 1);
        assertTappedCount("Mountain", false, 1);
        assertTappedCount("Taiga", false, 1);
        assertHandCount(playerB, "Forest", 0);
        assertGraveyardCount(playerB, "Forest", 0);
        assertHandCount(playerA, "Taiga", 0);
        assertGraveyardCount(playerA, "Taiga", 0);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga", 1);
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        addCard(Zone.LIBRARY, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster", 1);
        setChoice(playerB, true);
        scheduleCast("Taiga", false);
        execute();
        assertResolved(2, 3, 0, 1, 0, 0);
        assertLibraryCount(playerA, "Taiga", 0);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Taiga", 1);
        assertPermanentCount(playerA, "Mountain", 0);
        assertPermanentCount(playerB, "Taiga", 0);
        assertTappedCount("Taiga", false, 1);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void FailedFindStillShufflesExactlyOnce() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        addCard(Zone.LIBRARY, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster", 1);
        failToFind = true;
        setChoice(playerB, true);
        scheduleCast(null, false);
        execute();
        assertResolved(2, 2, 0, 1, 0, 1);
        assertLibraryCount(playerA, "Forest", 1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Mountain", 0);
        assertTappedCount("Forest", false, 0);
        assertGraveyardCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
    }

    @Test
    public void CounteredLoreDoesNotSearchOrShuffle() {
        prepareFixture();
        addCard(Zone.LIBRARY, playerA, "Taiga", 1);
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell", 1);
        scheduleCast(null, true);
        execute();
        assertResolved(2, 2, 0, 3, 1, 0);
        assertLibraryCount(playerA, "Taiga", 1);
        assertLibraryCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Taiga", 0);
        assertPermanentCount(playerB, "Taiga", 0);
        assertTappedCount("Forest", false, 0);
        assertPermanentCount(playerB, "Island", 2);
        assertTappedCount("Island", true, 2);
        assertPermanentCount(playerB, "Cosi's Trickster", 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 0);
        assertHandCount(playerB, "Counterspell", 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertGraveyardCount(playerA, "Forest", 0);
    }
}
