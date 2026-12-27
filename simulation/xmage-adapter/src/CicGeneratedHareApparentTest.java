package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHareApparentTest extends CardTestPlayerBase {

    @Test
    public void aloneCreatesNoRabbits() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, "Hare Apparent", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hare Apparent", 1);
        assertPermanentCount(playerA, "Rabbit Token", 0);
    }

    @Test
    public void oneOtherCreatesOneRabbit() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Hare Apparent", 1);
        addCard(Zone.HAND, playerA, "Hare Apparent", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hare Apparent", 2);
        assertPermanentCount(playerA, "Rabbit Token", 1);
        assertPowerToughness(playerA, "Rabbit Token", 1, 1);
        assertType("Rabbit Token", CardType.CREATURE, SubType.RABBIT);
        assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true);
        assertColor(playerA, "Rabbit Token", ObjectColor.GREEN, false);
    }

    @Test
    public void threeOthersCreateThreeRabbits() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Hare Apparent", 3);
        addCard(Zone.HAND, playerA, "Hare Apparent", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hare Apparent", 4);
        assertPermanentCount(playerA, "Rabbit Token", 3);
    }

    @Test
    public void opponentsAndOtherCreaturesNotCounted() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Hare Apparent", 2);
        addCard(Zone.HAND, playerA, "Hare Apparent", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 0);
        assertPermanentCount(playerB, "Rabbit Token", 0);
        assertPermanentCount(playerB, "Hare Apparent", 2);
        assertPermanentCount(playerA, "Hare Apparent", 1);
    }

    @Test
    public void castThreeInSequence() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 6);
        addCard(Zone.HAND, playerA, "Hare Apparent", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hare Apparent");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hare Apparent", 3);
        assertPermanentCount(playerA, "Rabbit Token", 3);
    }

    @Test
    public void noTriggerWhileAlreadyOnBattlefield() {
        addCard(Zone.BATTLEFIELD, playerA, "Hare Apparent", 2);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 0);
        assertPermanentCount(playerA, "Hare Apparent", 2);
    }
}
