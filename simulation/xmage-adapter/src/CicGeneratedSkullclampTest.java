package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSkullclampTest extends CardTestPlayerBase {

    @Test
    public void equipGivesPlusOneMinusOne() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, "Skullclamp");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 3, 1);
        assertTappedCount("Wastes", true, 1);
        assertHandCount(playerA, 0);
    }

    @Test
    public void equippedOneToughnessCreatureDiesAndDrawsTwo() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, "Skullclamp");
        addCard(Zone.BATTLEFIELD, playerA, "Savannah Lions");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Savannah Lions");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Savannah Lions", 1);
        assertPermanentCount(playerA, "Skullclamp", 1);
        assertHandCount(playerA, 2);
    }

    @Test
    public void equippedTokenDiesAndDrawsTwo() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, "Skullclamp");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");
        addCard(Zone.HAND, playerA, "Raise the Alarm");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Equip", "Soldier Token");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 1);
        assertHandCount(playerA, 2);
    }

    @Test
    public void destroyedEquippedCreatureDrawsTwo() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, "Skullclamp");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 2);
        addCard(Zone.HAND, playerA, "Doom Blade");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Hill Giant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Doom Blade", "Hill Giant");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Hill Giant", 1);
        assertPermanentCount(playerA, "Skullclamp", 1);
        assertHandCount(playerA, 2);
    }

    @Test
    public void unequippedCreatureDyingDrawsNothing() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, "Skullclamp");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 2);
        addCard(Zone.HAND, playerA, "Doom Blade");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Hill Giant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Doom Blade", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPowerToughness(playerA, "Hill Giant", 4, 2);
        assertHandCount(playerA, 0);
    }

    @Test
    public void exiledEquippedCreatureDrawsNothing() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, "Skullclamp");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Swords to Plowshares");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Hill Giant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Swords to Plowshares", "Hill Giant");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, "Hill Giant", 1);
        assertHandCount(playerA, 0);
        assertLife(playerA, 24);
    }

    @Test
    public void reEquipMovesSkullclamp() {
        setStrictChooseMode(true);
        skipInitShuffling();

        addCard(Zone.BATTLEFIELD, playerA, "Skullclamp");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 2);
        addCard(Zone.HAND, playerA, "Doom Blade");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Equip", "Hill Giant");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Doom Blade", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPowerToughness(playerA, "Hill Giant", 4, 2);
        assertHandCount(playerA, 0);
    }
}
