package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedFarmerCottonTest extends CardTestPlayerBase {

    @Test
    public void xZeroCreatesNothing() {
        addCard(Zone.HAND, playerA, "Farmer Cotton");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=0");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 0);
        assertPermanentCount(playerA, "Food Token", 0);
    }

    @Test
    public void xTwoCreatesTwoHalflingsAndTwoFood() {
        addCard(Zone.HAND, playerA, "Farmer Cotton");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=2");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 2);
        assertPermanentCount(playerA, "Food Token", 2);
        assertPowerToughness(playerA, "Halfling Token", 1, 1);
        assertType("Halfling Token", CardType.CREATURE, SubType.HALFLING);
        assertColor(playerA, "Halfling Token", ObjectColor.WHITE, true);
        assertColor(playerA, "Halfling Token", ObjectColor.GREEN, false);
        assertType("Food Token", CardType.ARTIFACT, SubType.FOOD);
        assertNotType("Food Token", CardType.CREATURE);
    }

    @Test
    public void xThreeTokensGoToTheCasterOnly() {
        addCard(Zone.HAND, playerA, "Farmer Cotton");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=3");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Farmer Cotton", 1);
        assertPermanentCount(playerA, "Halfling Token", 3);
        assertPermanentCount(playerA, "Food Token", 3);
        assertPermanentCount(playerB, "Halfling Token", 0);
        assertPermanentCount(playerB, "Food Token", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void sourceLeftKeepsX() {
        addCard(Zone.HAND, playerA, "Farmer Cotton");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 1);
        addCard(Zone.HAND, playerB, "Lightning Bolt", 1);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Farmer Cotton");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Farmer Cotton", 0);
        assertGraveyardCount(playerA, "Farmer Cotton", 1);
        assertGraveyardCount(playerB, "Lightning Bolt", 1);
        assertPermanentCount(playerA, "Halfling Token", 2);
        assertPermanentCount(playerA, "Food Token", 2);
    }

    @Test
    public void foodGainsThreeLife() {
        addCard(Zone.HAND, playerA, "Farmer Cotton");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 3);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=1");

        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}, Sacrifice");

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 23);
        assertPermanentCount(playerA, "Food Token", 0);
        assertPermanentCount(playerA, "Halfling Token", 1);
    }

    @Test
    public void twoFoodsGainSixLife() {
        addCard(Zone.HAND, playerA, "Farmer Cotton");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 4);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Farmer Cotton");
        setChoice(playerA, "X=2");

        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}, Sacrifice");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}, Sacrifice");

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 26);
        assertPermanentCount(playerA, "Food Token", 0);
        assertPermanentCount(playerA, "Halfling Token", 2);
    }
}
