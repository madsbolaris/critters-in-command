package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedManaConfluenceTest extends CardTestPlayerBase {

    private void setupConfluence() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Mana Confluence");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private void assertOnlyMana(TestPlayer player, ManaType color) {
        assertManaPool(player, ManaType.WHITE, color == ManaType.WHITE ? 1 : 0);
        assertManaPool(player, ManaType.BLUE, color == ManaType.BLUE ? 1 : 0);
        assertManaPool(player, ManaType.BLACK, color == ManaType.BLACK ? 1 : 0);
        assertManaPool(player, ManaType.RED, color == ManaType.RED ? 1 : 0);
        assertManaPool(player, ManaType.GREEN, color == ManaType.GREEN ? 1 : 0);
        assertManaPool(player, ManaType.COLORLESS, 0);
    }

    @Test
    public void payLifeProducesExactlyOneWhite() {
        setupConfluence();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "White");
        execute();
        assertLife(playerA, 19);
        assertTapped("Mana Confluence", true);
        assertOnlyMana(playerA, ManaType.WHITE);
    }

    @Test
    public void payLifeProducesExactlyOneBlue() {
        setupConfluence();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "Blue");
        execute();
        assertLife(playerA, 19);
        assertTapped("Mana Confluence", true);
        assertOnlyMana(playerA, ManaType.BLUE);
    }

    @Test
    public void payLifeProducesExactlyOneBlack() {
        setupConfluence();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "Black");
        execute();
        assertLife(playerA, 19);
        assertTapped("Mana Confluence", true);
        assertOnlyMana(playerA, ManaType.BLACK);
    }

    @Test
    public void payLifeProducesExactlyOneRed() {
        setupConfluence();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "Red");
        execute();
        assertLife(playerA, 19);
        assertTapped("Mana Confluence", true);
        assertOnlyMana(playerA, ManaType.RED);
    }

    @Test
    public void payLifeProducesExactlyOneGreen() {
        setupConfluence();
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "Green");
        execute();
        assertLife(playerA, 19);
        assertTapped("Mana Confluence", true);
        assertOnlyMana(playerA, ManaType.GREEN);
    }

    @Test
    public void alreadyTappedSourceCannotPayCosts() {
        setupConfluence();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", "Mana Confluence");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        checkPlayableAbility("A tapped source cannot pay the tap cost", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}, Pay 1 life", false);
        execute();
        assertTapped("Mana Confluence", true);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertOnlyMana(playerA, null);
    }

    @Test
    public void nonManaTapDoesNotLoseLife() {
        setupConfluence();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", "Mana Confluence");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        execute();
        assertTapped("Mana Confluence", true);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertOnlyMana(playerA, null);
    }

    @Test
    public void canPayExactlyRemainingLife() {
        setupConfluence();
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        setLife(playerA, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "Green");
        execute();
        assertLife(playerA, 0);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertTapped("Mana Confluence", true);
        assertOnlyMana(playerA, ManaType.GREEN);
    }

    @Test
    public void zeroLifeCannotPayActivationCost() {
        setupConfluence();
        addCard(Zone.BATTLEFIELD, playerA, "Platinum Angel");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        setLife(playerA, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "Green");
        checkLife("The first activation pays the last life", 1,
                PhaseStep.BEGIN_COMBAT, playerA, 0);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Mana Confluence");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        checkPlayableAbility("Zero life cannot pay the life cost", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}, Pay 1 life", false);
        execute();
        assertLife(playerA, 0);
        assertPermanentCount(playerA, "Platinum Angel", 1);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Mana Confluence", false);
        assertOnlyMana(playerA, ManaType.GREEN);
    }

    @Test
    public void opponentCannotActivateYourConfluence() {
        setupConfluence();
        checkPlayableAbility("Opponent cannot activate the controller's land", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}, Pay 1 life", false);
        checkPlayableAbility("Controller can activate its land", 1,
                PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life", true);
        execute();
        assertPermanentCount(playerA, "Mana Confluence", 1);
        assertPermanentCount(playerB, "Mana Confluence", 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
        assertTapped("Mana Confluence", false);
        assertOnlyMana(playerA, null);
        assertOnlyMana(playerB, null);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        setupConfluence();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Mana Confluence");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life");
        setChoice(playerA, "Green");
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTapped("Island", true);
        assertLife(playerA, 19);
        assertTapped("Mana Confluence", true);
        assertOnlyMana(playerA, ManaType.GREEN);
    }
}
