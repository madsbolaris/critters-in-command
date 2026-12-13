package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedVandalblastTest extends CardTestPlayerBase {

    @Test
    public void destroysTargetArtifactYouDontControl() {
        addCard(Zone.HAND, playerA, "Vandalblast");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vandalblast", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertPermanentCount(playerB, "Mind Stone", 1);
        assertGraveyardCount(playerB, "Mind Stone", 0);
        assertGraveyardCount(playerA, "Vandalblast", 1);
        assertHandCount(playerA, "Vandalblast", 0);
        assertTappedCount("Mountain", true, 1);
    }

    @Test
    public void cannotTargetOwnArtifact() {
        addCard(Zone.HAND, playerA, "Vandalblast");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        checkPlayableAbility("no target", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Vandalblast", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Vandalblast", 1);
        assertGraveyardCount(playerA, "Vandalblast", 0);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Sol Ring", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);
    }

    @Test
    public void overloadDestroysEachArtifactYouDontControl() {
        addCard(Zone.HAND, playerA, "Vandalblast");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);
        addCard(Zone.BATTLEFIELD, playerA, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Ornithopter");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vandalblast with overload");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Ornithopter", 1);
        assertPermanentCount(playerB, "Ornithopter", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Mind Stone", 1);
        assertGraveyardCount(playerA, "Mind Stone", 0);
        assertGraveyardCount(playerA, "Vandalblast", 1);
        assertHandCount(playerA, "Vandalblast", 0);
        assertTappedCount("Mountain", true, 5);
    }

    @Test
    public void overloadIndestructibleSurvives() {
        addCard(Zone.HAND, playerA, "Vandalblast");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vandalblast with overload");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerA, "Vandalblast", 1);
        assertTappedCount("Mountain", true, 5);
    }

    @Test
    public void overloadNeedsFullCost() {
        addCard(Zone.HAND, playerA, "Vandalblast");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        checkPlayableAbility("overload too expensive", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Vandalblast with overload", false);
        checkPlayableAbility("normal affordable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Vandalblast", true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vandalblast", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerA, "Vandalblast", 1);
        assertTappedCount("Mountain", true, 1);
        assertTappedCount("Mountain", false, 3);
    }

    @Test
    public void indestructibleTargetSurvives() {
        addCard(Zone.HAND, playerA, "Vandalblast");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Vandalblast", "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertGraveyardCount(playerA, "Vandalblast", 1);
        assertHandCount(playerA, "Vandalblast", 0);
        assertTappedCount("Mountain", true, 1);
    }
}
