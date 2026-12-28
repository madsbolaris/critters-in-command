package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSecondHarvestTest extends CardTestPlayerBase {

    @Test
    public void copiesCreatureAndNoncreatureTokens() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Raise the Alarm");
        addCard(Zone.HAND, playerA, "Strike It Rich");
        addCard(Zone.HAND, playerA, "Second Harvest");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Strike It Rich");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Second Harvest");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 4);
        assertPermanentCount(playerA, "Treasure Token", 2);
        assertGraveyardCount(playerA, "Second Harvest", 1);
    }

    @Test
    public void copiesRabbitsAsOneOneWhiteRabbits() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 9);
        addCard(Zone.HAND, playerA, "Head of the Homestead");
        addCard(Zone.HAND, playerA, "Second Harvest");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Second Harvest");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 4);
        assertPermanentCount(playerA, "Head of the Homestead", 1);
        assertPowerToughness(playerA, "Rabbit Token", 1, 1);
        assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true);
        assertGraveyardCount(playerA, "Second Harvest", 1);
    }

    @Test
    public void noTokensCreatesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Second Harvest");

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Second Harvest");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Second Harvest", 1);
        assertPermanentCount(playerA, 5);
    }

    @Test
    public void opponentsTokensAreNotCopied() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Raise the Alarm");
        addCard(Zone.HAND, playerA, "Second Harvest");
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.HAND, playerB, "Raise the Alarm");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Raise the Alarm");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Second Harvest");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 4);
        assertPermanentCount(playerB, "Soldier Token", 2);
        assertGraveyardCount(playerA, "Second Harvest", 1);
    }

    @Test
    public void parallelLivesDoublesEachCreatureCopy() {
        addCard(Zone.BATTLEFIELD, playerA, "Parallel Lives");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Raise the Alarm");
        addCard(Zone.HAND, playerA, "Second Harvest");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Second Harvest");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 12);
        assertGraveyardCount(playerA, "Second Harvest", 1);
    }

    @Test
    public void anointedProcessionDoublesEveryCopy() {
        addCard(Zone.BATTLEFIELD, playerA, "Anointed Procession");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Raise the Alarm");
        addCard(Zone.HAND, playerA, "Strike It Rich");
        addCard(Zone.HAND, playerA, "Second Harvest");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Strike It Rich");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Second Harvest");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 12);
        assertPermanentCount(playerA, "Treasure Token", 6);
        assertGraveyardCount(playerA, "Second Harvest", 1);
    }
}
