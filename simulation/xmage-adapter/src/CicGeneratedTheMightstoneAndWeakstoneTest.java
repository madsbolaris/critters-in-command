package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTheMightstoneAndWeakstoneTest extends CardTestPlayerBase {

    @Test
    public void drawModeDrawsTwo() {
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        addCard(Zone.HAND, playerA, "The Mightstone and Weakstone");

        setModeChoice(playerA, "1");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The Mightstone and Weakstone");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "The Mightstone and Weakstone", 1);
        assertHandCount(playerA, 2);
    }

    @Test
    public void shrinkModeKillsCreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        addCard(Zone.HAND, playerA, "The Mightstone and Weakstone");
        addCard(Zone.BATTLEFIELD, playerB, "Craw Wurm");

        setModeChoice(playerA, "2");
        addTarget(playerA, "Craw Wurm");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The Mightstone and Weakstone");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "The Mightstone and Weakstone", 1);
        assertPermanentCount(playerB, "Craw Wurm", 0);
        assertGraveyardCount(playerB, "Craw Wurm", 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void shrinkEndsAtEndOfTurn() {
        addCard(Zone.BATTLEFIELD, playerA, "Island", 5);
        addCard(Zone.HAND, playerA, "The Mightstone and Weakstone");
        addCard(Zone.BATTLEFIELD, playerB, "Colossal Dreadmaw");

        setModeChoice(playerA, "2");
        addTarget(playerA, "Colossal Dreadmaw");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "The Mightstone and Weakstone");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("shrunk", 1, PhaseStep.POSTCOMBAT_MAIN, playerB, "Colossal Dreadmaw", 1, 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Colossal Dreadmaw", 1);
        assertPowerToughness(playerB, "Colossal Dreadmaw", 6, 6);
    }

    @Test
    public void powerstoneManaCastsArtifactSpell() {
        addCard(Zone.BATTLEFIELD, playerA, "The Mightstone and Weakstone");
        addCard(Zone.HAND, playerA, "Mind Stone");

        checkPlayableAbility("mind stone castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Mind Stone", true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mind Stone");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Mind Stone", 1);
        assertHandCount(playerA, "Mind Stone", 0);
        assertTappedCount("The Mightstone and Weakstone", true, 1);
    }

    @Test
    public void powerstoneManaCannotCastNonartifactSpell() {
        addCard(Zone.BATTLEFIELD, playerA, "The Mightstone and Weakstone");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        checkPlayableAbility("bears not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Grizzly Bears", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void powerstoneManaPaysActivatedAbility() {
        addCard(Zone.BATTLEFIELD, playerA, "The Mightstone and Weakstone");
        addCard(Zone.BATTLEFIELD, playerA, "Mind Stone");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Mind Stone", 0);
        assertGraveyardCount(playerA, "Mind Stone", 1);
        assertHandCount(playerA, 1);
        assertTappedCount("The Mightstone and Weakstone", true, 1);
    }
}
