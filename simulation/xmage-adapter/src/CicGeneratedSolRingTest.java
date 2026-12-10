package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSolRingTest extends CardTestPlayerBase {

    private void assertRingMana(int amount) {
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertTapped("Sol Ring", true);
        assertManaPool(playerA, ManaType.COLORLESS, amount);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertLife(playerA, 20);
    }

    @Test
    public void tapProducesExactlyTwoColorless() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertRingMana(2);
    }

    @Test
    public void tappedRingCannotActivateAgain() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        checkPlayableAbility("Tapped Ring cannot pay its tap cost again", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {C}{C}", false);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertRingMana(2);
    }

    @Test
    public void untapAllowsSecondManaActivation() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerB, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Sol Ring");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        checkPlayableAbility("Twiddle untapped Ring so its tap cost can be paid again", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {C}{C}", true);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertRingMana(4);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Island", true);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourRing() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        checkPlayableAbility("Controller can activate Ring", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}", true);
        checkPlayableAbility("Opponent cannot activate Ring", 1, PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {C}{C}", false);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertTapped("Sol Ring", false);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertManaPool(playerB, ManaType.WHITE, 0);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertManaPool(playerB, ManaType.BLACK, 0);
        assertManaPool(playerB, ManaType.RED, 0);
        assertManaPool(playerB, ManaType.GREEN, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTapped("Island", true);
        assertRingMana(2);
    }

    @Test
    public void newlyCastRingCanProduceMana() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}{C}");
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Sol Ring", 0);
        assertType("Sol Ring", CardType.ARTIFACT, true);
        assertType("Sol Ring", CardType.CREATURE, false);
        assertTapped("Mountain", true);
        assertRingMana(2);
    }
}
