package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedUrzasSagaTest extends CardTestPlayerBase {

    @Test
    public void chapterOneTapsForColorless() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.HAND, playerA, "Urza's Saga", 1);
        addCard(Zone.HAND, playerA, "Sol Ring", 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Urza's Saga");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertTappedCount("Urza's Saga", true, 1);
        assertCounterCount("Urza's Saga", CounterType.LORE, 1);
    }

    @Test
    public void chapterTwoMakesAGrowingConstruct() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.HAND, playerA, "Urza's Saga", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring", 1);
        addCard(Zone.LIBRARY, playerA, "Island", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring", 1);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Urza's Saga");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}: Create");

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Construct Token", 1);
        assertPowerToughness(playerA, "Construct Token", 2, 2);
        assertCounterCount("Urza's Saga", CounterType.LORE, 2);
        assertPermanentCount(playerA, "Urza's Saga", 1);
        assertTappedCount("Urza's Saga", true, 1);
    }

    @Test
    public void chapterThreeFindsOneCostArtifactThenSacrifice() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.HAND, playerA, "Urza's Saga", 1);
        addCard(Zone.LIBRARY, playerA, "Mind Stone", 1);
        addCard(Zone.LIBRARY, playerA, "Sol Ring", 1);
        addCard(Zone.LIBRARY, playerA, "Island", 2);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Urza's Saga");
        addTarget(playerA, "Sol Ring");

        setStopAt(5, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Mind Stone", 0);
        assertLibraryCount(playerA, "Mind Stone", 1);
        assertPermanentCount(playerA, "Urza's Saga", 0);
        assertGraveyardCount(playerA, "Urza's Saga", 1);
    }

    @Test
    public void chapterThreeFindsZeroCostArtifact() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.HAND, playerA, "Urza's Saga", 1);
        addCard(Zone.LIBRARY, playerA, "Ornithopter", 1);
        addCard(Zone.LIBRARY, playerA, "Island", 2);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Urza's Saga");
        addTarget(playerA, "Ornithopter");

        setStopAt(5, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 1);
        assertGraveyardCount(playerA, "Urza's Saga", 1);
    }

    @Test
    public void chapterThreeCannotFindTwoCostArtifact() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.HAND, playerA, "Urza's Saga", 1);
        addCard(Zone.LIBRARY, playerA, "Mind Stone", 1);
        addCard(Zone.LIBRARY, playerA, "Island", 2);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Urza's Saga");
        // no legal card in library: the "up to one" search is skipped
        addTarget(playerA, TestPlayer.TARGET_SKIP);

        setStopAt(5, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Mind Stone", 0);
        assertLibraryCount(playerA, "Mind Stone", 1);
        assertGraveyardCount(playerA, "Urza's Saga", 1);
    }
}
