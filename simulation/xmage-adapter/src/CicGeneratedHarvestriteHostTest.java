package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHarvestriteHostTest extends CardTestPlayerBase {

    private static final String HOST = "Harvestrite Host";
    private static final String LION = "Silvercoat Lion";
    private static final String ELDER = "Warren Elder";
    private static final String BEARS = "Grizzly Bears";

    private void setupLibrary() {
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Plains", 5);
    }

    private void setupHostOnBattlefield() {
        addCard(Zone.BATTLEFIELD, playerA, HOST);
        addCard(Zone.BATTLEFIELD, playerA, LION);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 6);
        setupLibrary();
    }

    @Test
    public void hostEntersBoostsTarget() {
        addCard(Zone.HAND, playerA, HOST);
        addCard(Zone.BATTLEFIELD, playerA, LION);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        setupLibrary();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, HOST);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, HOST, 1);
        assertPowerToughness(playerA, LION, 3, 2);
        assertPowerToughness(playerA, HOST, 3, 3);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 5);
    }

    @Test
    public void secondResolutionDrawsACard() {
        setupHostOnBattlefield();
        addCard(Zone.HAND, playerA, ELDER, 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, ELDER, 2);
        assertPowerToughness(playerA, LION, 4, 2);
        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 4);
    }

    @Test
    public void thirdResolutionDoesNotDraw() {
        setupHostOnBattlefield();
        addCard(Zone.HAND, playerA, ELDER, 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, ELDER, 3);
        assertPowerToughness(playerA, LION, 5, 2);
        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 4);
    }

    @Test
    public void nonRabbitCreatureDoesNotTrigger() {
        setupHostOnBattlefield();
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, BEARS, 1);
        assertPowerToughness(playerA, LION, 2, 2);
        assertPowerToughness(playerA, BEARS, 2, 2);
        assertPowerToughness(playerA, HOST, 3, 3);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 5);
    }

    @Test
    public void boostEndsAtEndOfTurn() {
        setupHostOnBattlefield();
        addCard(Zone.HAND, playerA, ELDER);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("boosted on turn 1", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, LION, 3, 2);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertPermanentCount(playerA, ELDER, 1);
        assertPowerToughness(playerA, LION, 2, 2);
        assertHandCount(playerA, 0);
    }

    @Test
    public void resolutionCountResetsEachTurn() {
        setupHostOnBattlefield();
        addCard(Zone.HAND, playerA, ELDER, 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("boosted on turn 1", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, LION, 3, 2);
        checkHandCount("no draw on turn 1", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, 1);

        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, LION);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, ELDER, 2);
        assertPowerToughness(playerA, LION, 3, 2);
        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Plains", 1);
        assertLibraryCount(playerA, 4);
    }
}
