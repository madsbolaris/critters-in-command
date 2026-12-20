package org.mage.test.cards.cic;

import java.util.Collections;

import mage.ObjectColor;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHaloFountainTest extends CardTestPlayerBase {

    // Player A's turn-1 untap step untaps A's permanents that were added tapped,
    // so scenarios that need tapped creatures give the Fountain and the tapped
    // creatures to player B, who activates during A's turn 1 precombat main.
    // UntapTargetCost asks via Target.choose, so the creatures are answered with setChoice.

    private static final String FOUNTAIN = "Halo Fountain";
    private static final String CITIZEN = "Citizen Token";
    private static final String ABILITY_ONE = "{W}, {T}, Untap a tapped creature you control";
    private static final String ABILITY_TWO = "{W}{W}, {T}, Untap two tapped creatures you control";
    private static final String ABILITY_WIN = "{W}{W}{W}{W}{W}, {T}, Untap fifteen tapped creatures you control";

    @Test
    public void untapOneCreatureCreatesCitizen() {
        addCard(Zone.BATTLEFIELD, playerB, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1, true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, ABILITY_ONE);
        setChoice(playerB, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, CITIZEN, 1);
        assertPowerToughness(playerB, CITIZEN, 1, 1);
        assertType(CITIZEN, CardType.CREATURE, SubType.CITIZEN);
        assertColor(playerB, CITIZEN, ObjectColor.GREEN, true);
        assertColor(playerB, CITIZEN, ObjectColor.WHITE, true);
        assertColor(playerB, CITIZEN, ObjectColor.RED, false);
        assertTapped("Grizzly Bears", false);
        assertTapped(FOUNTAIN, true);
    }

    @Test
    public void untapTwoCreaturesDrawsACard() {
        addCard(Zone.BATTLEFIELD, playerB, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1, true);
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant", 1, true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, ABILITY_TWO);
        setChoice(playerB, "Grizzly Bears^Hill Giant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerB, 1);
        assertTapped("Grizzly Bears", false);
        assertTapped("Hill Giant", false);
        assertTapped(FOUNTAIN, true);
    }

    @Test
    public void untappedCreatureCannotPayTheCost() {
        addCard(Zone.BATTLEFIELD, playerA, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1, false);

        checkPlayableAbility("untapped creature cannot pay", 1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY_ONE, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, CITIZEN, 0);
        assertTapped("Grizzly Bears", false);
        assertTapped(FOUNTAIN, false);
    }

    @Test
    public void opponentCreatureCannotPayTheCost() {
        addCard(Zone.BATTLEFIELD, playerA, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 1, true);

        checkPlayableAbility("opponent creature cannot pay", 1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY_ONE, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, CITIZEN, 0);
        assertPermanentCount(playerB, CITIZEN, 0);
        assertTapped("Grizzly Bears", true);
        assertTapped(FOUNTAIN, false);
    }

    @Test
    public void fifteenTappedCreaturesWinTheGame() {
        addCard(Zone.BATTLEFIELD, playerB, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 5);
        addCard(Zone.BATTLEFIELD, playerB, "Llanowar Elves", 15, true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, ABILITY_WIN);
        setChoice(playerB, String.join("^", Collections.nCopies(15, "Llanowar Elves")));

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertWonTheGame(playerB);
        assertLostTheGame(playerA);
    }

    @Test
    public void fourteenTappedCreaturesCannotWin() {
        addCard(Zone.BATTLEFIELD, playerB, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 5);
        addCard(Zone.BATTLEFIELD, playerB, "Llanowar Elves", 14, true);

        checkPlayableAbility("fourteen cannot pay", 1, PhaseStep.PRECOMBAT_MAIN, playerB, ABILITY_WIN, false);
        checkPlayerInGame("A still in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, true);
        checkPlayerInGame("B still in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerB, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertTappedCount("Llanowar Elves", true, 14);
        assertTapped(FOUNTAIN, false);
    }

    @Test
    public void tappedArtifactCreatureCanBeUntapped() {
        addCard(Zone.BATTLEFIELD, playerB, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter", 1, true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, ABILITY_ONE);
        setChoice(playerB, "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, CITIZEN, 1);
        assertTapped("Ornithopter", false);
        assertTapped(FOUNTAIN, true);
    }

    @Test
    public void tappedNonCreatureCannotPayTheCost() {
        addCard(Zone.BATTLEFIELD, playerB, FOUNTAIN);
        addCard(Zone.BATTLEFIELD, playerB, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring", 1, true);

        checkPlayableAbility("noncreature cannot pay", 1, PhaseStep.PRECOMBAT_MAIN, playerB, ABILITY_ONE, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, CITIZEN, 0);
        assertTapped("Sol Ring", true);
        assertTapped(FOUNTAIN, false);
    }
}
