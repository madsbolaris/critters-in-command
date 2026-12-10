package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedLotusPetalTest extends CardTestPlayerBase {

    private void setupPetal() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Lotus Petal");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
    }

    private void assertOnlyMana(ManaType chosen) {
        assertManaPool(playerA, ManaType.WHITE, chosen == ManaType.WHITE ? 1 : 0);
        assertManaPool(playerA, ManaType.BLUE, chosen == ManaType.BLUE ? 1 : 0);
        assertManaPool(playerA, ManaType.BLACK, chosen == ManaType.BLACK ? 1 : 0);
        assertManaPool(playerA, ManaType.RED, chosen == ManaType.RED ? 1 : 0);
        assertManaPool(playerA, ManaType.GREEN, chosen == ManaType.GREEN ? 1 : 0);
        assertManaPool(playerA, ManaType.COLORLESS, 0);
    }

    private void assertSacrificed(ManaType chosen) {
        assertOnlyMana(chosen);
        assertPermanentCount(playerA, "Lotus Petal", 0);
        assertGraveyardCount(playerA, "Lotus Petal", 1);
        assertLife(playerA, 20);
    }

    @Test
    public void sacrificeProducesExactlyOneWhite() {
        setupPetal();
        setChoice(playerA, "White");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice");
        execute();
        assertSacrificed(ManaType.WHITE);
    }

    @Test
    public void sacrificeProducesExactlyOneBlue() {
        setupPetal();
        setChoice(playerA, "Blue");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice");
        execute();
        assertSacrificed(ManaType.BLUE);
    }

    @Test
    public void sacrificeProducesExactlyOneBlack() {
        setupPetal();
        setChoice(playerA, "Black");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice");
        execute();
        assertSacrificed(ManaType.BLACK);
    }

    @Test
    public void sacrificeProducesExactlyOneRed() {
        setupPetal();
        setChoice(playerA, "Red");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice");
        execute();
        assertSacrificed(ManaType.RED);
    }

    @Test
    public void sacrificeProducesExactlyOneGreen() {
        setupPetal();
        setChoice(playerA, "Green");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice");
        execute();
        assertSacrificed(ManaType.GREEN);
    }

    @Test
    public void alreadyTappedPetalCannotPayTapCost() {
        setupPetal();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        setChoice(playerB, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", "Lotus Petal");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        checkPlayableAbility("A tapped Petal cannot pay its tap cost", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}, Sacrifice", false);
        execute();
        assertPermanentCount(playerA, "Lotus Petal", 1);
        assertTappedCount("Lotus Petal", true, 1);
        assertGraveyardCount(playerA, "Lotus Petal", 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertOnlyMana(ManaType.COLORLESS);
        assertLife(playerA, 20);
    }

    @Test
    public void opponentCannotSacrificeYourPetal() {
        setupPetal();
        checkPlayableAbility("The opponent cannot activate the controller's Petal", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerB, "{T}, Sacrifice", false);
        execute();
        assertPermanentCount(playerA, "Lotus Petal", 1);
        assertPermanentCount(playerB, "Lotus Petal", 0);
        assertTappedCount("Lotus Petal", false, 1);
        assertGraveyardCount(playerA, "Lotus Petal", 0);
        assertGraveyardCount(playerB, "Lotus Petal", 0);
        assertOnlyMana(ManaType.COLORLESS);
        assertManaPool(playerB, ManaType.WHITE, 0);
        assertManaPool(playerB, ManaType.BLUE, 0);
        assertManaPool(playerB, ManaType.BLACK, 0);
        assertManaPool(playerB, ManaType.RED, 0);
        assertManaPool(playerB, ManaType.GREEN, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        setupPetal();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        setChoice(playerA, "Lotus Petal");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "Green");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice");
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertHandCount(playerA, "Pithing Needle", 0);
        assertTappedCount("Island", true, 1);
        assertSacrificed(ManaType.GREEN);
    }

    @Test
    public void newlyCastPetalCanProduceMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Lotus Petal");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lotus Petal");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "Green");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice");
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();
        assertHandCount(playerA, "Lotus Petal", 0);
        assertSacrificed(ManaType.GREEN);
        assertLife(playerB, 20);
    }
}
