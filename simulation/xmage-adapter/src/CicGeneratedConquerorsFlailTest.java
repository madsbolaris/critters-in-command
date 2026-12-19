package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedConquerorsFlailTest extends CardTestPlayerBase {

    @Test
    public void equipBoostsPerColorAmongYourPermanents() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Watchwolf");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 4, 4);
        assertPowerToughness(playerA, "Watchwolf", 3, 3);
        assertTappedCount("Wastes", true, 2);
    }

    @Test
    public void colorlessAndOpponentsPermanentsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Silvercoat Lion");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
        assertPowerToughness(playerA, "Ornithopter", 0, 2);
    }

    @Test
    public void coloredNoncreaturePermanentsCount() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Rhystic Study");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 4, 4);
    }

    @Test
    public void reEquipMovesTheFlail() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 4);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Equip", "Silvercoat Lion");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Silvercoat Lion", 4, 4);
        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertTappedCount("Wastes", true, 4);
    }

    @Test
    public void equipOnlyAsASorcery() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);

        checkPlayableAbility("upkeep", 1, PhaseStep.UPKEEP, playerA, "Equip", false);
        checkPlayableAbility("main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", true);
        checkPlayableAbility("opponent's turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", false);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
    }

    @Test
    public void opponentsCantCastDuringYourTurnWhileAttached() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Shock");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("attached, A's turn", 1, PhaseStep.POSTCOMBAT_MAIN, playerB, "Cast Shock", false);
        checkPlayableAbility("B's own turn", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "Cast Shock", true);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerB, "Shock", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
    }

    @Test
    public void unattachedFlailProhibitsNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Shock");

        checkPlayableAbility("unattached", 1, PhaseStep.POSTCOMBAT_MAIN, playerB, "Cast Shock", true);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertHandCount(playerB, "Shock", 1);
    }

    @Test
    public void controllerCanStillCastSpells() {
        addCard(Zone.BATTLEFIELD, playerA, "Conqueror's Flail");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.HAND, playerA, "Ornithopter");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Equip", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Ornithopter");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 1);
        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
    }
}
