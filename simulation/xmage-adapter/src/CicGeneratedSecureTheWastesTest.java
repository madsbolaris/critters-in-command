package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSecureTheWastesTest extends CardTestPlayerBase {

    @Test
    public void xZeroCreatesNoTokens() {
        addCard(Zone.HAND, playerA, "Secure the Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Secure the Wastes");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Warrior Token", 0);
        assertPermanentCount(playerB, "Warrior Token", 0);
        assertGraveyardCount(playerA, "Secure the Wastes", 1);
        assertTappedCount("Plains", true, 1);
    }

    @Test
    public void xThreeCreatesThreeWarriors() {
        addCard(Zone.HAND, playerA, "Secure the Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Secure the Wastes");
        setChoice(playerA, "X=3");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Warrior Token", 3);
        assertPowerToughness(playerA, "Warrior Token", 1, 1);
        assertType("Warrior Token", CardType.CREATURE, SubType.WARRIOR);
        assertColor(playerA, "Warrior Token", ObjectColor.WHITE, true);
        assertColor(playerA, "Warrior Token", ObjectColor.GREEN, false);
        assertGraveyardCount(playerA, "Secure the Wastes", 1);
    }

    @Test
    public void xFiveTokensGoToTheCasterOnly() {
        addCard(Zone.HAND, playerA, "Secure the Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 6);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Secure the Wastes");
        setChoice(playerA, "X=5");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Warrior Token", 5);
        assertPermanentCount(playerB, "Warrior Token", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void castOnOpponentTurnAtInstantSpeed() {
        addCard(Zone.HAND, playerA, "Secure the Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Secure the Wastes");
        setChoice(playerA, "X=2");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Warrior Token", 2);
        assertPermanentCount(playerB, "Warrior Token", 0);
        assertGraveyardCount(playerA, "Secure the Wastes", 1);
    }

    @Test
    public void counteredCreatesNoTokens() {
        addCard(Zone.HAND, playerA, "Secure the Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Secure the Wastes");
        setChoice(playerA, "X=2");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", "Secure the Wastes", "Secure the Wastes", StackClause.WHILE_ON_STACK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Warrior Token", 0);
        assertPermanentCount(playerB, "Warrior Token", 0);
        assertGraveyardCount(playerA, "Secure the Wastes", 1);
        assertGraveyardCount(playerB, "Counterspell", 1);
    }
}
