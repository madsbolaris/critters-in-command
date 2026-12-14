package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

public class CicGeneratedCommandBeaconTest extends CardTestCommanderDuelBase {

    private static final String BEACON = "Command Beacon";
    private static final String BELLO = "Bello, Bard of the Brambles";
    private static final String BEARS = "Balduvian Bears";

    public CicGeneratedCommandBeaconTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    @Test
    public void sacrificeReturnsCommanderToHand() {
        addCard(Zone.COMMAND, playerA, BELLO, 1);
        addCard(Zone.BATTLEFIELD, playerA, BEACON);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice {this}:");
        // commander replacement effect: decline moving Bello back to the command zone instead of hand
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, BELLO, 1);
        assertCommandZoneCount(playerA, BELLO, 0);
        assertGraveyardCount(playerA, BEACON, 1);
        assertPermanentCount(playerA, BEACON, 0);
        assertPermanentCount(playerA, BELLO, 0);
    }

    @Test
    public void manaAbilityAddsColorless() {
        addCard(Zone.COMMAND, playerA, BELLO, 1);
        addCard(Zone.BATTLEFIELD, playerA, BEACON);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("c", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);
        checkPermanentTapped("tapped after mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, BEACON, true, 1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BEACON, 1);
        assertTappedCount(BEACON, true, 1);
        assertGraveyardCount(playerA, BEACON, 0);
        assertCommandZoneCount(playerA, BELLO, 1);
        assertHandCount(playerA, BELLO, 0);
    }

    @Test
    public void noCommanderInCommandZoneDoesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, BELLO);
        addCard(Zone.BATTLEFIELD, playerA, BEACON);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice {this}:");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, BEACON, 1);
        assertPermanentCount(playerA, BEACON, 0);
        assertPermanentCount(playerA, BELLO, 1);
        assertHandCount(playerA, BELLO, 0);
        assertCommandZoneCount(playerA, BELLO, 0);
    }

    @Test
    public void opponentsCommanderIsNotReturned() {
        addCard(Zone.COMMAND, playerB, BEARS, 1);
        addCard(Zone.BATTLEFIELD, playerA, BEACON);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice {this}:");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, BEACON, 1);
        assertPermanentCount(playerA, BEACON, 0);
        assertCommandZoneCount(playerB, BEARS, 1);
        assertHandCount(playerB, BEARS, 0);
        assertHandCount(playerA, BEARS, 0);
    }

    @Test
    public void returnsCommanderOnOpponentsTurn() {
        addCard(Zone.COMMAND, playerA, BELLO, 1);
        addCard(Zone.BATTLEFIELD, playerA, BEACON);

        checkPermanentCount("beacon still present on B turn", 2, PhaseStep.UPKEEP, playerA, BEACON, 1);
        activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice {this}:");
        // commander replacement effect: decline moving Bello back to the command zone instead of hand
        setChoice(playerA, false);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, BELLO, 1);
        assertCommandZoneCount(playerA, BELLO, 0);
        assertGraveyardCount(playerA, BEACON, 1);
        assertPermanentCount(playerA, BEACON, 0);
    }

    @Test
    public void tappedBeaconCannotActivate() {
        addCard(Zone.COMMAND, playerA, BELLO, 1);
        addCard(Zone.BATTLEFIELD, playerA, BEACON);

        checkPlayableAbility("untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice", true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkPlayableAbility("tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertCommandZoneCount(playerA, BELLO, 1);
        assertHandCount(playerA, BELLO, 0);
        assertPermanentCount(playerA, BEACON, 1);
        assertGraveyardCount(playerA, BEACON, 0);
        assertTappedCount(BEACON, true, 1);
    }
}
