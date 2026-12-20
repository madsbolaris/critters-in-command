package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.abilities.keyword.IndestructibleAbility;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedGrandCrescendoTest extends CardTestPlayerBase {

    @Test
    public void xZeroStillGrantsIndestructible() {
        addCard(Zone.HAND, playerA, "Grand Crescendo");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grand Crescendo");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Citizen Token", 0);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertGraveyardCount(playerA, "Grand Crescendo", 1);
        assertTappedCount("Plains", true, 2);
    }

    @Test
    public void xTwoCreatesCitizensThatAreIndestructible() {
        addCard(Zone.HAND, playerA, "Grand Crescendo");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grand Crescendo");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Citizen Token", 2);
        assertPowerToughness(playerA, "Citizen Token", 1, 1);
        assertType("Citizen Token", CardType.CREATURE, SubType.CITIZEN);
        assertColor(playerA, "Citizen Token", ObjectColor.GREEN, true);
        assertColor(playerA, "Citizen Token", ObjectColor.WHITE, true);
        assertColor(playerA, "Citizen Token", ObjectColor.RED, false);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertAbility(playerA, "Citizen Token", IndestructibleAbility.getInstance(), true, 2);
        assertGraveyardCount(playerA, "Grand Crescendo", 1);
    }

    @Test
    public void opponentCreaturesUnaffected() {
        addCard(Zone.HAND, playerA, "Grand Crescendo");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grand Crescendo");
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertAbility(playerB, "Hill Giant", IndestructibleAbility.getInstance(), false);
        assertPermanentCount(playerA, "Citizen Token", 1);
        assertPermanentCount(playerB, "Citizen Token", 0);
    }

    @Test
    public void indestructibleSurvivesLethalDamage() {
        addCard(Zone.HAND, playerA, "Grand Crescendo");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerB, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Grizzly Bears");
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Grand Crescendo");
        setChoice(playerA, "X=0");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertDamageReceived(playerA, "Grizzly Bears", 3);
        assertGraveyardCount(playerB, "Lightning Bolt", 1);
        assertGraveyardCount(playerA, "Grand Crescendo", 1);
    }

    @Test
    public void grantEndsAtCleanup() {
        addCard(Zone.HAND, playerA, "Grand Crescendo");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grand Crescendo");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertPermanentCount(playerA, "Citizen Token", 2);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, "Citizen Token", IndestructibleAbility.getInstance(), false, 2);
    }

    @Test
    public void laterEnteringCreatureUnaffected() {
        addCard(Zone.HAND, playerA, "Grand Crescendo");
        addCard(Zone.HAND, playerA, "Savannah Lions");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grand Crescendo");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Savannah Lions");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Savannah Lions", 1);
        assertAbility(playerA, "Savannah Lions", IndestructibleAbility.getInstance(), false);
        assertGraveyardCount(playerA, "Grand Crescendo", 1);
    }
}
