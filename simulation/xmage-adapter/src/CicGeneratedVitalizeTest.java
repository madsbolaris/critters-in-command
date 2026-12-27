package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedVitalizeTest extends CardTestPlayerBase {

    @Test
    public void untapsCreaturesYouControl() {
        addCard(Zone.HAND, playerA, "Vitalize");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter", 1);

        setStrictChooseMode(true);
        attack(1, playerA, "Grizzly Bears");
        attack(1, playerA, "Ornithopter");
        checkPermanentTapped("bears tapped by attack", 1, PhaseStep.END_COMBAT, playerA, "Grizzly Bears", true, 1);
        checkPermanentTapped("ornithopter tapped by attack", 1, PhaseStep.END_COMBAT, playerA, "Ornithopter", true, 1);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Vitalize");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTapped("Grizzly Bears", false);
        assertTapped("Ornithopter", false);
        assertLife(playerB, 18);
        assertGraveyardCount(playerA, "Vitalize", 1);
        assertHandCount(playerA, "Vitalize", 0);
    }

    @Test
    public void landsAndArtifactsStayTapped() {
        addCard(Zone.HAND, playerA, "Vitalize");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring", 1);

        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        checkPermanentTapped("island tapped", 1, PhaseStep.BEGIN_COMBAT, playerA, "Island", true, 1);
        checkPermanentTapped("sol ring tapped", 1, PhaseStep.BEGIN_COMBAT, playerA, "Sol Ring", true, 1);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Vitalize");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTapped("Island", true);
        assertTapped("Sol Ring", true);
        assertGraveyardCount(playerA, "Vitalize", 1);
    }

    @Test
    public void opponentCreaturesStayTapped() {
        addCard(Zone.HAND, playerA, "Vitalize");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant", 1, true);

        setStrictChooseMode(true);
        attack(1, playerA, "Grizzly Bears");
        checkPermanentTapped("bears tapped by attack", 1, PhaseStep.END_COMBAT, playerA, "Grizzly Bears", true, 1);
        checkPermanentTapped("giant tapped", 1, PhaseStep.END_COMBAT, playerA, playerB, "Hill Giant", true, 1);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Vitalize");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTapped("Grizzly Bears", false);
        assertTapped("Hill Giant", true);
        assertGraveyardCount(playerA, "Vitalize", 1);
    }

    @Test
    public void untapsAttackerDuringCombat() {
        addCard(Zone.HAND, playerA, "Vitalize");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion", 1);

        setStrictChooseMode(true);
        attack(1, playerA, "Silvercoat Lion");
        castSpell(1, PhaseStep.DECLARE_BLOCKERS, playerA, "Vitalize");
        waitStackResolved(1, PhaseStep.DECLARE_BLOCKERS, playerA);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();

        assertTapped("Silvercoat Lion", false);
        assertLife(playerB, 18);
        assertGraveyardCount(playerA, "Vitalize", 1);
    }

    @Test
    public void costsGreen() {
        addCard(Zone.HAND, playerA, "Vitalize");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1);

        setStrictChooseMode(true);
        attack(1, playerA, "Grizzly Bears");
        checkPermanentTapped("forest untapped before cast", 1, PhaseStep.END_COMBAT, playerA, "Forest", false, 1);
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Vitalize");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTapped("Forest", true);
        assertTapped("Grizzly Bears", false);
        assertGraveyardCount(playerA, "Vitalize", 1);
    }
}
