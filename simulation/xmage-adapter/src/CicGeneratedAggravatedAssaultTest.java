package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedAggravatedAssaultTest extends CardTestPlayerBase {

    private static final String ASSAULT = "Aggravated Assault";
    private static final String ABILITY = "{3}{R}{R}: Untap";

    // In strict mode every queued attack command for the turn is offered to the
    // first declare-attackers step, and an unconsumed one fails that step. Attacks
    // for later combats are therefore queued only after the previous combat ends.

    @Test
    public void postcombatActivationGivesSecondCombat() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, ASSAULT);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        // first combat
        attack(1, playerA, "Grizzly Bears");
        runCode("queue second combat attack", 1, PhaseStep.END_COMBAT, playerA,
                (info, player, game) -> attack(1, playerA, "Grizzly Bears"));

        checkLife("one hit before activation", 1, PhaseStep.POSTCOMBAT_MAIN, playerB, 18);
        checkPermanentTapped("bears tapped from attacking", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Grizzly Bears", true, 1);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        checkPermanentTapped("bears untapped by ability", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Grizzly Bears", false, 1);
        checkPermanentTapped("mountains paid", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Mountain", true, 5);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 16);
        assertLife(playerA, 20);
        assertTappedCount("Mountain", true, 5);
        assertTapped("Grizzly Bears", true);
    }

    @Test
    public void precombatActivationUntapsManaCreature() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, ASSAULT);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves");
        // 4/4 flying vigilance: stays untapped after attacking, so it can attack in every combat
        addCard(Zone.BATTLEFIELD, playerA, "Serra Angel");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("elves untapped after resolution", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves", false, 1);
        checkPermanentTapped("lands stay tapped after resolution", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain", true, 4);

        // first combat
        attack(1, playerA, "Serra Angel");
        runCode("queue second combat attack", 1, PhaseStep.END_COMBAT, playerA,
                (info, player, game) -> attack(1, playerA, "Serra Angel"));

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTapped("Llanowar Elves", false);
        assertTappedCount("Mountain", true, 4);
        assertTappedCount("Mountain", false, 0);
        assertLife(playerB, 12);
    }

    @Test
    public void cannotActivateDuringCombat() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, ASSAULT);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);

        checkPlayableAbility("main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY, true);
        checkPlayableAbility("combat", 1, PhaseStep.BEGIN_COMBAT, playerA, ABILITY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTappedCount("Mountain", true, 0);
        assertTappedCount("Mountain", false, 5);
    }

    @Test
    public void cannotActivateOnOpponentsTurn() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, ASSAULT);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);

        checkPlayableAbility("opponent main", 2, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY, false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertTappedCount("Mountain", true, 0);
        assertTappedCount("Mountain", false, 5);
    }

    @Test
    public void opponentsTappedCreatureStaysTapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, ASSAULT);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        attack(2, playerB, "Grizzly Bears");

        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 18);
        assertTapped("Grizzly Bears", true);
        assertTapped("Llanowar Elves", false);
        assertTappedCount("Mountain", true, 4);
    }

    @Test
    public void twoActivationsGiveThreeCombats() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, ASSAULT);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 10);
        // 4/4 flying vigilance: can attack in all three combats
        addCard(Zone.BATTLEFIELD, playerA, "Serra Angel");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("both activations paid", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain", true, 10);

        // first combat
        attack(1, playerA, "Serra Angel");
        // after the first combat ends: queue the second combat's attack, and a hook
        // in the second combat's damage step that queues the third combat's attack
        runCode("queue second combat attack", 1, PhaseStep.END_COMBAT, playerA,
                (info, player, game) -> {
                    attack(1, playerA, "Serra Angel");
                    runCode("queue third combat attack", 1, PhaseStep.COMBAT_DAMAGE, playerA,
                            (info2, player2, game2) -> attack(1, playerA, "Serra Angel"));
                });

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 8);
        assertLife(playerA, 20);
        assertTappedCount("Mountain", true, 10);
    }
}
