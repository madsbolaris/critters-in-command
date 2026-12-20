package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHopToItTest extends CardTestPlayerBase {

    @Test
    public void createsThreeRabbits() {
        addCard(Zone.HAND, playerA, "Hop to It");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hop to It");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 3);
        assertPermanentCount(playerB, "Rabbit Token", 0);
        assertGraveyardCount(playerA, "Hop to It", 1);
        assertHandCount(playerA, "Hop to It", 0);
        assertTappedCount("Plains", true, 3);
    }

    @Test
    public void rabbitTokenIsOneOneWhiteRabbit() {
        addCard(Zone.HAND, playerA, "Hop to It");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hop to It");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 3);
        assertPowerToughness(playerA, "Rabbit Token", 1, 1);
        assertType("Rabbit Token", CardType.CREATURE, SubType.RABBIT);
        assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true);
        assertColor(playerA, "Rabbit Token", ObjectColor.GREEN, false);
    }

    @Test
    public void tokensGoToTheCasterOnly() {
        addCard(Zone.HAND, playerA, "Hop to It");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hop to It");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 3);
        assertPermanentCount(playerB, "Rabbit Token", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertPowerToughness(playerB, "Grizzly Bears", 2, 2);
        assertGraveyardCount(playerA, "Hop to It", 1);
    }

    @Test
    public void counteredCreatesNoRabbits() {
        addCard(Zone.HAND, playerA, "Hop to It");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Hop to It");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Hop to It", "Hop to It", StackClause.WHILE_ON_STACK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Rabbit Token", 0);
        assertPermanentCount(playerB, "Rabbit Token", 0);
        assertGraveyardCount(playerA, "Hop to It", 1);
        assertGraveyardCount(playerB, "Counterspell", 1);
    }
}
