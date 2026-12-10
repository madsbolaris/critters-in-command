package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedForestTest extends CardTestPlayerBase {

    private void assertPlayerAOnlyGreen(int amount) {
        assertManaPool(playerA, ManaType.GREEN, amount);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
    }

    @Test
    public void tapProducesExactlyOneGreen() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Forest", 1);
        assertTappedCount("Forest", true, 1);
        assertPlayerAOnlyGreen(1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedForestCannotActivateAgain() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        checkPlayableAbility("The untapped Forest can pay its tap cost", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkPlayableAbility("The tapped Forest cannot pay its tap cost again", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Forest", 1);
        assertTappedCount("Forest", true, 1);
        assertPlayerAOnlyGreen(1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void untapAllowsSecondManaActivation() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerB, "Twiddle");
        addCard(Zone.BATTLEFIELD, playerB, "Island");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        checkPlayableAbility("Forest is tapped before Twiddle", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", false);
        setChoice(playerB, true);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Forest");
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        checkPlayableAbility("Twiddle untapped Forest so its tap cost is payable again", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Forest", true, 1);
        assertPlayerAOnlyGreen(2);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourForest() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        checkPlayableAbility("Forest's controller can activate its mana ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        checkPlayableAbility("The opponent has no playable Forest mana ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {G}", false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Forest", 1);
        assertPermanentCount(playerB, "Forest", 0);
        assertTappedCount("Forest", false, 1);
        assertPlayerAOnlyGreen(0);
        assertManaPool(playerB, ManaType.GREEN, 0);
        assertManaPool(playerB, ManaType.WHITE, 0);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertManaPool(playerB, ManaType.BLACK, 0);
        assertManaPool(playerB, ManaType.RED, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Pithing Needle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        setChoice(playerA, "Forest");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("Naming Forest does not prohibit its mana ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertHandCount(playerA, "Pithing Needle", 0);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Forest", true, 1);
        assertPlayerAOnlyGreen(1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void newlyPlayedForestCanProduceMana() {
        setStrictChooseMode(true);
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        checkPlayableAbility("A newly played noncreature Forest can pay a tap cost", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", true);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertHandCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, "Forest", 1);
        assertTappedCount("Forest", true, 1);
        assertPlayerAOnlyGreen(1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
