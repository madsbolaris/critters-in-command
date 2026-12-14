package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedForceOfVigorTest extends CardTestPlayerBase {

    @Test
    public void destroysTwoTargets() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Force of Vigor");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Sol Ring^Glorious Anthem");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Glorious Anthem", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertPermanentCount(playerB, "Glorious Anthem", 0);
        assertGraveyardCount(playerA, "Force of Vigor", 1);
        assertTappedCount("Forest", true, 4);
    }

    @Test
    public void destroysOneTarget() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Force of Vigor");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Glorious Anthem");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Glorious Anthem", 1);
        assertPermanentCount(playerB, "Glorious Anthem", 0);
        assertPermanentCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerA, "Force of Vigor", 1);
    }

    @Test
    public void destroysArtifactCreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Force of Vigor");
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Ornithopter", 1);
        assertPermanentCount(playerB, "Ornithopter", 0);
        assertGraveyardCount(playerA, "Force of Vigor", 1);
    }

    @Test
    public void indestructibleArtifactSurvives() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Force of Vigor");
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Darksteel Relic^Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerA, "Force of Vigor", 1);
    }

    @Test
    public void exileGreenCardOnOpponentsTurn() {
        addCard(Zone.HAND, playerA, "Force of Vigor");
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Sol Ring^Glorious Anthem");
        setChoice(playerA, "Cast with alternative cost: Exile a green card from your hand");
        setChoice(playerA, "Llanowar Elves");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Glorious Anthem", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertPermanentCount(playerB, "Glorious Anthem", 0);
        assertExileCount(playerA, "Llanowar Elves", 1);
        assertGraveyardCount(playerA, "Force of Vigor", 1);
        assertPermanentCount(playerA, 0);
        assertHandCount(playerA, 0);
    }

    @Test
    public void exileMulticolorGreenCard() {
        addCard(Zone.HAND, playerA, "Force of Vigor");
        addCard(Zone.HAND, playerA, "Ghor-Clan Rampager");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Sol Ring");
        setChoice(playerA, "Cast with alternative cost: Exile a green card from your hand");
        setChoice(playerA, "Ghor-Clan Rampager");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertExileCount(playerA, "Ghor-Clan Rampager", 1);
        assertHandCount(playerA, "Ghor-Clan Rampager", 0);
        assertGraveyardCount(playerA, "Force of Vigor", 1);
    }

    @Test
    public void ownTurnPaysManaCost() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Force of Vigor");
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertTappedCount("Forest", true, 4);
        assertHandCount(playerA, "Llanowar Elves", 1);
        assertExileCount(playerA, 0);
        assertGraveyardCount(playerA, "Force of Vigor", 1);
    }
}
