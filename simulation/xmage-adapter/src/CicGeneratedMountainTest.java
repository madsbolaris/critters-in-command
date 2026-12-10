package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedMountainTest extends CardTestPlayerBase {

    @Test
    public void tapProducesExactlyOneRed() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", true, 1);
        assertManaPool(playerA, ManaType.RED, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedMountainCannotActivateAgain() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        checkPlayableAbility("A tapped Mountain cannot pay its tap cost again", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {R}", false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", true, 1);
        assertManaPool(playerA, ManaType.RED, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void untapAllowsSecondManaActivation() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", "Mountain");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        activateAbility(1, PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {R}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTappedCount("Island", true, 1);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", true, 1);
        assertManaPool(playerA, ManaType.RED, 2);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertManaPool(playerB, ManaType.WHITE, 0);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertManaPool(playerB, ManaType.BLACK, 0);
        assertManaPool(playerB, ManaType.RED, 0);
        assertManaPool(playerB, ManaType.GREEN, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourMountain() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStrictChooseMode(true);
        checkPlayableAbility("The controller can activate Mountain", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", true);
        checkPlayableAbility("The opponent cannot activate Mountain", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}", false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Mountain", 1);
        assertPermanentCount(playerB, "Mountain", 0);
        assertTappedCount("Mountain", true, 0);
        assertTappedCount("Mountain", false, 1);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertManaPool(playerB, ManaType.RED, 0);
        assertManaPool(playerB, ManaType.WHITE, 0);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertManaPool(playerB, ManaType.BLACK, 0);
        assertManaPool(playerB, ManaType.GREEN, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        setStrictChooseMode(true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Mountain", true, 1);
        assertManaPool(playerA, ManaType.RED, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void newlyPlayedMountainCanProduceMana() {
        addCard(Zone.HAND, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStrictChooseMode(true);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertHandCount(playerA, "Mountain", 0);
        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", true, 1);
        assertManaPool(playerA, ManaType.RED, 1);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
