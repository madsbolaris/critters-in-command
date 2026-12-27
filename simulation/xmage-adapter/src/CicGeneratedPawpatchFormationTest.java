package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedPawpatchFormationTest extends CardTestPlayerBase {

    @Test
    public void destroysCreatureWithFlying() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Pawpatch Formation");
        addCard(Zone.BATTLEFIELD, playerB, "Serra Angel");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pawpatch Formation", "Serra Angel");
        setModeChoice(playerA, "1");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Serra Angel", 0);
        assertGraveyardCount(playerB, "Serra Angel", 1);
        assertGraveyardCount(playerA, "Pawpatch Formation", 1);
    }

    @Test
    public void grantedFlyingMakesCreatureATarget() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pawpatch Formation");
        addCard(Zone.HAND, playerA, "Jump");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jump", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pawpatch Formation", "Grizzly Bears");
        setModeChoice(playerA, "1");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Jump", 1);
        assertGraveyardCount(playerA, "Pawpatch Formation", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void destroysEnchantment() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Pawpatch Formation");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pawpatch Formation", "Glorious Anthem");
        setModeChoice(playerA, "2");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Glorious Anthem", 0);
        assertGraveyardCount(playerB, "Glorious Anthem", 1);
        assertGraveyardCount(playerA, "Pawpatch Formation", 1);
    }

    @Test
    public void drawsAndCreatesFood() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.LIBRARY, playerA, "Forest");
        removeAllCardsFromHand(playerA);
        addCard(Zone.HAND, playerA, "Pawpatch Formation");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pawpatch Formation");
        setModeChoice(playerA, "3");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Pawpatch Formation", 1);
        assertHandCount(playerA, "Pawpatch Formation", 0);
        assertHandCount(playerA, 1);
        assertPermanentCount(playerA, "Food Token", 1);
    }
}
