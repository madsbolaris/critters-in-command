package org.mage.test.cards.cic;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCraterhoofBehemothTest extends CardTestPlayerBase {

    @Test
    public void castPumpsAndGrantsTrample() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.HAND, playerA, "Craterhoof Behemoth");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 5, 5);
        assertPowerToughness(playerA, "Hill Giant", 6, 6);
        assertPowerToughness(playerA, "Craterhoof Behemoth", 8, 8);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), true);
        assertAbility(playerA, "Hill Giant", TrampleAbility.getInstance(), true);
        assertAbility(playerA, "Craterhoof Behemoth", TrampleAbility.getInstance(), true);
    }

    @Test
    public void opponentCreaturesUnaffected() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Craterhoof Behemoth");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 4, 4);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), true);
        assertPowerToughness(playerA, "Craterhoof Behemoth", 7, 7);
        assertAbility(playerA, "Craterhoof Behemoth", TrampleAbility.getInstance(), true);
        assertPowerToughness(playerB, "Grizzly Bears", 2, 2);
        assertPowerToughness(playerB, "Hill Giant", 3, 3);
        assertAbility(playerB, "Grizzly Bears", TrampleAbility.getInstance(), false);
        assertAbility(playerB, "Hill Giant", TrampleAbility.getInstance(), false);
    }

    @Test
    public void hasteAttacksTheTurnItEnters() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, "Craterhoof Behemoth");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth");
        attack(1, playerA, "Craterhoof Behemoth");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Craterhoof Behemoth", 6, 6);
        assertLife(playerB, 14);
        assertLife(playerA, 20);
    }

    @Test
    public void trampleAssignsExcessDamage() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, "Craterhoof Behemoth");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth");
        attack(1, playerA, "Craterhoof Behemoth");
        block(1, playerB, "Grizzly Bears", "Craterhoof Behemoth");
        setChoiceAmount(playerA, 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Craterhoof Behemoth", 6, 6);
        assertAbility(playerA, "Craterhoof Behemoth", TrampleAbility.getInstance(), true);
        assertLife(playerB, 16);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
    }

    @Test
    public void effectsEndAtCleanup() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Craterhoof Behemoth");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertPowerToughness(playerA, "Craterhoof Behemoth", 5, 5);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), false);
        assertAbility(playerA, "Craterhoof Behemoth", TrampleAbility.getInstance(), false);
    }

    @Test
    public void countedOnResolution() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.HAND, playerA, "Craterhoof Behemoth");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 1);
        addCard(Zone.HAND, playerB, "Lightning Bolt");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Lightning Bolt", 1);
        assertPowerToughness(playerA, "Hill Giant", 5, 5);
        assertPowerToughness(playerA, "Craterhoof Behemoth", 7, 7);
        assertAbility(playerA, "Hill Giant", TrampleAbility.getInstance(), true);
        assertAbility(playerA, "Craterhoof Behemoth", TrampleAbility.getInstance(), true);
    }

    @Test
    public void laterCreatureNotAffected() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 10);
        addCard(Zone.HAND, playerA, "Craterhoof Behemoth");
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Craterhoof Behemoth");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Craterhoof Behemoth", 6, 6);
        assertAbility(playerA, "Craterhoof Behemoth", TrampleAbility.getInstance(), true);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), false);
    }
}
