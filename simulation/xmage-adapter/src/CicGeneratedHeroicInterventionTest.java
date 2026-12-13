package org.mage.test.cards.cic;

import mage.abilities.keyword.HexproofAbility;
import mage.abilities.keyword.IndestructibleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHeroicInterventionTest extends CardTestPlayerBase {

    @Test
    public void grantsHexproofAndIndestructibleToControlledCreature() {
        addCard(Zone.HAND, playerA, "Heroic Intervention");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertAbility(playerA, "Grizzly Bears", HexproofAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertGraveyardCount(playerA, "Heroic Intervention", 1);
    }

    @Test
    public void grantsToEveryControlledPermanentType() {
        addCard(Zone.HAND, playerA, "Heroic Intervention");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertAbility(playerA, "Grizzly Bears", HexproofAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertAbility(playerA, "Sol Ring", HexproofAbility.getInstance(), true);
        assertAbility(playerA, "Sol Ring", IndestructibleAbility.getInstance(), true);
        assertAbility(playerA, "Forest", HexproofAbility.getInstance(), true, 2);
        assertAbility(playerA, "Forest", IndestructibleAbility.getInstance(), true, 2);
        assertGraveyardCount(playerA, "Heroic Intervention", 1);
    }

    @Test
    public void opponentPermanentsUnaffected() {
        addCard(Zone.HAND, playerA, "Heroic Intervention");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerB, "Forest");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertAbility(playerA, "Grizzly Bears", HexproofAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertAbility(playerB, "Hill Giant", HexproofAbility.getInstance(), false);
        assertAbility(playerB, "Hill Giant", IndestructibleAbility.getInstance(), false);
        assertAbility(playerB, "Forest", HexproofAbility.getInstance(), false);
        assertAbility(playerB, "Forest", IndestructibleAbility.getInstance(), false);
    }

    @Test
    public void hexproofFizzlesOpponentSpellCastBeforeIt() {
        addCard(Zone.HAND, playerA, "Heroic Intervention");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerB, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Grizzly Bears");
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertDamageReceived(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Lightning Bolt", 1);
        assertGraveyardCount(playerA, "Heroic Intervention", 1);
    }

    @Test
    public void indestructibleSurvivesLethalDamage() {
        addCard(Zone.HAND, playerA, "Heroic Intervention");
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertDamageReceived(playerA, "Grizzly Bears", 3);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertGraveyardCount(playerA, "Heroic Intervention", 1);
    }

    @Test
    public void grantsEndAtCleanup() {
        addCard(Zone.HAND, playerA, "Heroic Intervention");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Heroic Intervention");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.UPKEEP);
        execute();

        assertAbility(playerA, "Grizzly Bears", HexproofAbility.getInstance(), false);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), false);
    }
}
