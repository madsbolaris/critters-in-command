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

public class CicGeneratedFarseekTest extends CardTestPlayerBase {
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

    private void setup(String... libraryCards) {
        failToFind = false;
        cancelledSearches = 0;
        skipInitShuffling();
        setStrictChooseMode(true);
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);
        for (String card : libraryCards) {
            addCard(Zone.LIBRARY, playerA, card);
        }
        addCard(Zone.LIBRARY, playerB, "Ornithopter");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Farseek");
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
    }

    private void scheduleSearch(String selection) {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farseek");
        if (selection != null) {
            addTarget(playerA, selection);
        }
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("Farseek resolved", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "Farseek", 1);
    }

    private void addShuffleObserver(boolean expectSearchShuffle) {
        addCard(Zone.BATTLEFIELD, playerB, "Cosi's Trickster");
        if (expectSearchShuffle) {
            setChoice(playerB, true);
        }
    }

    private void assertSpellSpent() {
        assertGraveyardCount(playerA, "Farseek", 1);
        assertGraveyardCount(playerA, 1);
        assertHandCount(playerA, "Farseek", 0);
        assertHandCount(playerA, 0);
        assertPermanentCount(playerA, "Forest", 2);
        assertTappedCount("Forest", true, 2);
    }

    private void assertFetched(String card, int remainingLibrary) {
        assertSpellSpent();
        assertEquals("A successful search must not be cancelled", 0, cancelledSearches);
        assertPermanentCount(playerA, card, 1);
        assertPermanentCount(playerA, 3);
        assertPermanentCount(playerB, card, 0);
        assertTappedCount(card, true, 1);
        assertLibraryCount(playerA, card, 0);
        assertLibraryCount(playerA, remainingLibrary);
        assertHandCount(playerA, card, 0);
        assertGraveyardCount(playerA, card, 0);
    }

    private void assertZeroFind(int libraryCount) {
        assertSpellSpent();
        assertEquals("The mandatory quality search was cancelled once", 1, cancelledSearches);
        assertLibraryCount(playerA, libraryCount);
        assertPermanentCount(playerA, 2);
    }

    private void assertOpponentBaseline(int libraryCount, int permanentCount) {
        assertLibraryCount(playerB, libraryCount);
        assertLibraryCount(playerB, "Ornithopter", 1);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, 0);
        assertPermanentCount(playerB, permanentCount);
    }

    private void assertUnmoved(String card) {
        assertLibraryCount(playerA, card, 1);
        assertHandCount(playerA, card, 0);
        assertGraveyardCount(playerA, card, 0);
        assertPermanentCount(playerA, card, "Forest".equals(card) ? 2 : 0);
        assertPermanentCount(playerB, card, 0);
    }

    @Test
    public void PlainsQualifiesAndEntersTapped() {
        setup("Plains");
        scheduleSearch("Plains");
        execute();
        assertFetched("Plains", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void IslandAloneQualifies() {
        setup("Island");
        scheduleSearch("Island");
        execute();
        assertFetched("Island", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void SwampAloneQualifies() {
        setup("Swamp");
        scheduleSearch("Swamp");
        execute();
        assertFetched("Swamp", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void MountainAloneQualifies() {
        setup("Mountain");
        scheduleSearch("Mountain");
        execute();
        assertFetched("Mountain", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void SnowCoveredIslandQualifies() {
        setup("Snow-Covered Island");
        scheduleSearch("Snow-Covered Island");
        execute();
        assertFetched("Snow-Covered Island", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void TaigaQualifiesBecauseItIsMountain() {
        setup("Taiga");
        scheduleSearch("Taiga");
        execute();
        assertFetched("Taiga", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void TropicalIslandQualifiesBecauseItIsIsland() {
        setup("Tropical Island");
        scheduleSearch("Tropical Island");
        execute();
        assertFetched("Tropical Island", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void SavannahQualifiesBecauseItIsPlains() {
        setup("Savannah");
        scheduleSearch("Savannah");
        execute();
        assertFetched("Savannah", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void BayouQualifiesBecauseItIsSwamp() {
        setup("Bayou");
        scheduleSearch("Bayou");
        execute();
        assertFetched("Bayou", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void BadlandsMatchingTwoSubtypesMovesOnlyOnce() {
        setup("Badlands", "Mountain");
        scheduleSearch("Badlands");
        execute();
        assertFetched("Badlands", 1);
        assertUnmoved("Mountain");
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void ForestOnlyCardsAreRejected() {
        setup("Forest", "Snow-Covered Forest");
        scheduleSearch(null);
        execute();
        assertZeroFind(2);
        assertUnmoved("Forest");
        assertUnmoved("Snow-Covered Forest");
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void WastesAndCommandTowerAreRejected() {
        setup("Wastes", "Command Tower");
        scheduleSearch(null);
        execute();
        assertZeroFind(2);
        assertUnmoved("Wastes");
        assertUnmoved("Command Tower");
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void OnlyOneOfSeveralMatchingCardsMoves() {
        setup("Plains", "Island", "Swamp", "Mountain");
        scheduleSearch("Plains");
        execute();
        assertFetched("Plains", 3);
        assertUnmoved("Island");
        assertUnmoved("Swamp");
        assertUnmoved("Mountain");
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void MayFailToFindEvenWithMatchingMountainPresent() {
        setup("Mountain");
        failToFind = true;
        scheduleSearch(null);
        execute();
        assertZeroFind(1);
        assertUnmoved("Mountain");
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void EmptyLibraryStillResolvesAndShuffles() {
        setup();
        addShuffleObserver(true);
        scheduleSearch(null);
        execute();
        assertZeroFind(0);
        assertOpponentBaseline(1, 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
        assertPowerToughness(playerB, "Cosi's Trickster", 2, 2);
    }

    @Test
    public void OnlyControllerLibraryAndBattlefieldAreUsed() {
        setup("Taiga");
        addCard(Zone.LIBRARY, playerB, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        scheduleSearch("Taiga");
        execute();
        assertFetched("Taiga", 0);
        assertOpponentBaseline(2, 1);
        assertLibraryCount(playerB, "Island", 1);
        assertPermanentCount(playerB, "Island", 0);
        assertHandCount(playerB, "Island", 0);
        assertGraveyardCount(playerB, "Island", 0);
        assertPermanentCount(playerB, "Mountain", 1);
        assertTappedCount("Mountain", false, 1);
        assertPermanentCount(playerA, "Island", 0);
        assertPermanentCount(playerA, "Mountain", 0);
        assertLibraryCount(playerB, "Taiga", 0);
        assertHandCount(playerB, "Taiga", 0);
        assertGraveyardCount(playerB, "Taiga", 0);
    }

    @Test
    public void FetchedTaigaCannotTapUntilUntapped() {
        setup("Taiga");
        addCard(Zone.HAND, playerA, "Plains");
        scheduleSearch("Taiga");
        checkPlayableAbility("fetched Taiga remains tapped", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", false);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Plains");
        execute();
        assertSpellSpent();
        assertEquals(0, cancelledSearches);
        assertPermanentCount(playerA, 4);
        assertPermanentCount(playerA, "Taiga", 1);
        assertTappedCount("Taiga", true, 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerA, "Taiga", 0);
        assertHandCount(playerA, "Taiga", 0);
        assertGraveyardCount(playerA, "Taiga", 0);
        assertPermanentCount(playerA, "Plains", 1);
        assertTappedCount("Plains", false, 1);
        assertHandCount(playerA, "Plains", 0);
        assertGraveyardCount(playerA, "Plains", 0);
        assertPermanentCount(playerB, "Taiga", 0);
        assertOpponentBaseline(1, 0);
    }

    @Test
    public void SuccessfulSearchShufflesExactlyOnce() {
        setup("Taiga", "Mountain", "Forest");
        addShuffleObserver(true);
        scheduleSearch("Taiga");
        execute();
        assertFetched("Taiga", 2);
        assertUnmoved("Mountain");
        assertUnmoved("Forest");
        assertOpponentBaseline(1, 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
        assertPowerToughness(playerB, "Cosi's Trickster", 2, 2);
    }

    @Test
    public void FailedFindShufflesExactlyOnce() {
        setup("Mountain", "Forest", "Command Tower");
        addShuffleObserver(true);
        failToFind = true;
        scheduleSearch(null);
        execute();
        assertZeroFind(3);
        assertUnmoved("Mountain");
        assertUnmoved("Forest");
        assertUnmoved("Command Tower");
        assertOpponentBaseline(1, 1);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 1);
        assertPowerToughness(playerB, "Cosi's Trickster", 2, 2);
    }

    @Test
    public void CounteredFarseekDoesNotSearchOrShuffle() {
        setup("Taiga", "Mountain", "Forest");
        addShuffleObserver(false);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farseek", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Farseek");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkGraveyardCount("Farseek was countered", 1, PhaseStep.PRECOMBAT_MAIN,
                playerA, "Farseek", 1);
        execute();
        assertSpellSpent();
        assertEquals("Countered spell never searches", 0, cancelledSearches);
        assertLibraryCount(playerA, 3);
        assertPermanentCount(playerA, 2);
        assertUnmoved("Taiga");
        assertUnmoved("Mountain");
        assertUnmoved("Forest");
        assertLibraryCount(playerB, 1);
        assertLibraryCount(playerB, "Ornithopter", 1);
        assertHandCount(playerB, 0);
        assertGraveyardCount(playerB, "Counterspell", 1);
        assertGraveyardCount(playerB, 1);
        assertPermanentCount(playerB, 3);
        assertPermanentCount(playerB, "Island", 2);
        assertTappedCount("Island", true, 2);
        assertCounterCount(playerB, "Cosi's Trickster", CounterType.P1P1, 0);
        assertPowerToughness(playerB, "Cosi's Trickster", 1, 1);
    }
}
