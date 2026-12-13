package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSubterraneanTremorsTest extends CardTestPlayerBase {

    @Test
    public void xZeroDealsNoDamage() {
        addCard(Zone.HAND, playerA, "Subterranean Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Llanowar Elves");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Subterranean Tremors");
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Llanowar Elves", 1);
        assertDamageReceived(playerB, "Llanowar Elves", 0);
        assertPermanentCount(playerA, "Lizard Token", 0);
        assertGraveyardCount(playerA, "Subterranean Tremors", 1);
    }

    @Test
    public void xTwoDamagesEachCreatureWithoutFlying() {
        addCard(Zone.HAND, playerA, "Subterranean Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerB, "Wind Drake");
        addCard(Zone.BATTLEFIELD, playerB, "Paladin en-Vec");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Subterranean Tremors");
        setChoice(playerA, "X=2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Llanowar Elves", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertPermanentCount(playerB, "Hill Giant", 1);
        assertDamageReceived(playerB, "Hill Giant", 2);
        assertPermanentCount(playerB, "Wind Drake", 1);
        assertDamageReceived(playerB, "Wind Drake", 0);
        assertPermanentCount(playerB, "Paladin en-Vec", 1);
        assertDamageReceived(playerB, "Paladin en-Vec", 0);
    }

    @Test
    public void xThreeLeavesArtifacts() {
        addCard(Zone.HAND, playerA, "Subterranean Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Subterranean Tremors");
        setChoice(playerA, "X=3");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Hill Giant", 1);
        assertPermanentCount(playerB, "Hill Giant", 0);
    }

    @Test
    public void xFourDestroysAllArtifacts() {
        addCard(Zone.HAND, playerA, "Subterranean Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Subterranean Tremors");
        setChoice(playerA, "X=4");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Ornithopter", 1);
        assertPermanentCount(playerB, "Ornithopter", 0);
        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertPermanentCount(playerA, "Lizard Token", 0);
    }

    @Test
    public void xSevenCreatesNoLizard() {
        addCard(Zone.HAND, playerA, "Subterranean Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 8);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Subterranean Tremors");
        setChoice(playerA, "X=7");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Lizard Token", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
    }

    @Test
    public void xEightCreatesUndamagedLizard() {
        addCard(Zone.HAND, playerA, "Subterranean Tremors");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 9);
        addCard(Zone.BATTLEFIELD, playerB, "Craw Wurm");
        addCard(Zone.BATTLEFIELD, playerB, "Serra Angel");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Subterranean Tremors");
        setChoice(playerA, "X=8");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Lizard Token", 1);
        assertPowerToughness(playerA, "Lizard Token", 8, 8);
        assertDamageReceived(playerA, "Lizard Token", 0);
        assertGraveyardCount(playerB, "Craw Wurm", 1);
        assertPermanentCount(playerB, "Craw Wurm", 0);
        assertPermanentCount(playerB, "Serra Angel", 1);
        assertDamageReceived(playerB, "Serra Angel", 0);
    }
}
