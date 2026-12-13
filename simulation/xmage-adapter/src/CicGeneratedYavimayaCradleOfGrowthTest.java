package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedYavimayaCradleOfGrowthTest extends CardTestPlayerBase {

    private static final String YAVIMAYA = "Yavimaya, Cradle of Growth";

    @Test
    public void yavimayaItselfTapsForGreen() {
        addCard(Zone.BATTLEFIELD, playerA, YAVIMAYA);
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Llanowar Elves", 0);
        assertTappedCount(YAVIMAYA, true, 1);
        assertSubtype(YAVIMAYA, SubType.FOREST);
    }

    @Test
    public void yourMountainIsAlsoAForest() {
        addCard(Zone.BATTLEFIELD, playerB, YAVIMAYA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Llanowar Elves", 0);
        assertTappedCount("Mountain", true, 1);
        assertTappedCount(YAVIMAYA, false, 1);
        assertSubtype("Mountain", SubType.FOREST);
        assertSubtype("Mountain", SubType.MOUNTAIN);
    }

    @Test
    public void opponentLandTapsForGreen() {
        addCard(Zone.BATTLEFIELD, playerA, YAVIMAYA);
        addCard(Zone.BATTLEFIELD, playerB, "Plains");
        addCard(Zone.HAND, playerB, "Llanowar Elves");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Llanowar Elves");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Llanowar Elves", 1);
        assertHandCount(playerB, "Llanowar Elves", 0);
        assertTappedCount("Plains", true, 1);
        assertSubtype("Plains", SubType.FOREST);
    }

    @Test
    public void nonlandIsNotAForest() {
        addCard(Zone.BATTLEFIELD, playerA, YAVIMAYA);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertNotSubtype("Sol Ring", SubType.FOREST);
        assertSubtype("Mountain", SubType.FOREST);
        assertSubtype(YAVIMAYA, SubType.FOREST);
    }

    @Test
    public void noGreenAfterYavimayaLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, YAVIMAYA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.HAND, playerA, "Stone Rain");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Stone Rain", YAVIMAYA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("no green", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Llanowar Elves", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, YAVIMAYA, 0);
        assertGraveyardCount(playerA, YAVIMAYA, 1);
        assertGraveyardCount(playerA, "Stone Rain", 1);
        assertHandCount(playerA, "Llanowar Elves", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 0);
        assertNotSubtype("Mountain", SubType.FOREST);
    }

    @Test
    public void landPlayedLaterIsAForest() {
        addCard(Zone.BATTLEFIELD, playerB, YAVIMAYA);
        addCard(Zone.HAND, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Plains");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Llanowar Elves", 0);
        assertTappedCount("Plains", true, 1);
        assertSubtype("Plains", SubType.FOREST);
    }
}
