package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedManaVaultTest extends CardTestPlayerBase {

    @Test
    public void manaAbilityAddsThreeColorless() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        setChoice(playerA, false);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("pool after mana ability", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 3);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 3);
        assertTapped("Mana Vault", true);
        assertTappedCount("Island", false, 4);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void doesNotUntapDuringUntapStep() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1, true);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        setChoice(playerA, false);
        setChoice(playerA, false);
        setChoice(playerA, false);

        checkPermanentTapped("vault tapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("life turn 1 (first player skips draw)", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);
        checkPermanentTapped("vault tapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("life turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 19);
        checkPermanentTapped("vault tapped turn 5", 5, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("life turn 5", 5, PhaseStep.PRECOMBAT_MAIN, playerA, 18);

        setStopAt(5, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", true);
        assertTappedCount("Island", false, 4);
        assertLife(playerA, 18);
        assertLife(playerB, 20);
    }

    @Test
    public void upkeepPayFourUntapsVault() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1, true);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        setChoice(playerA, false);
        setChoice(playerA, true);

        checkPermanentTapped("vault tapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkPermanentTapped("islands untapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", false, 4);
        checkPermanentTapped("vault untapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", false, 1);
        checkPermanentTapped("islands paid turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", true, 4);
        checkLife("no draw damage turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", false);
        assertTappedCount("Island", true, 4);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void upkeepDeclineLeavesVaultTappedAndDrawDamages() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1, true);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        setChoice(playerA, false);
        setChoice(playerA, false);

        checkPermanentTapped("vault still tapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("no draw on turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);
        checkPermanentTapped("vault still tapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkPermanentTapped("islands untapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", false, 4);
        checkLife("draw damage turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", true);
        assertTappedCount("Island", false, 4);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void upkeepCannotPayLeavesVaultTapped() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1, true);

        setStrictChooseMode(true);
        setChoice(playerA, true);
        setChoice(playerA, true);

        checkPermanentTapped("vault still tapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("no draw on turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);
        checkPermanentTapped("vault still tapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("draw damage turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 19);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", true);
        assertPermanentCount(playerA, 1);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }

    @Test
    public void drawStepNoDamageWhenUntapped() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        setChoice(playerA, false);
        setChoice(playerA, false);

        checkPermanentTapped("vault untapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", false, 1);
        checkPermanentTapped("islands untapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", false, 4);
        checkPermanentTapped("vault untapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", false, 1);
        checkPermanentTapped("islands untapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", false, 4);
        checkLife("no draw damage turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", false);
        assertTappedCount("Island", false, 4);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void upkeepPayingWhileUntappedIsAllowed() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        setChoice(playerA, true);

        // XMage auto-pays {4} with the Vault's own {C}{C}{C} plus one Island; the untap effect then untaps the Vault.
        checkPermanentTapped("vault untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", false, 1);
        checkPermanentTapped("one island paid", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", true, 1);
        checkPermanentTapped("three islands unused", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", false, 3);
        checkLife("no damage", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", false);
        assertTappedCount("Island", true, 1);
        assertTappedCount("Island", false, 3);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void drawTriggerRechecksTappedOnResolution() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1, true);
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);

        setStrictChooseMode(true);
        setChoice(playerA, false);
        setChoice(playerA, false);

        checkPermanentTapped("vault tapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);

        activateAbility(3, PhaseStep.DRAW, playerA, "{1}, {T}:", "Mana Vault");
        waitStackResolved(3, PhaseStep.DRAW, playerA);

        checkPermanentTapped("vault untapped", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", false, 1);
        checkPermanentTapped("key tapped", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Voltaic Key", true, 1);
        checkPermanentTapped("island tapped", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", true, 1);
        checkLife("no draw damage", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 20);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", false);
        assertTapped("Voltaic Key", true);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void noTriggersOnOpponentsTurn() {
        addCard(Zone.BATTLEFIELD, playerA, "Mana Vault", 1, true);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);

        setStrictChooseMode(true);
        setChoice(playerA, false);
        setChoice(playerA, false);

        checkLife("A life turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 20);
        checkPermanentTapped("vault tapped turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("A life turn 2 (no damage on B's turn)", 2, PhaseStep.PRECOMBAT_MAIN, playerA, 20);
        checkLife("B life turn 2", 2, PhaseStep.PRECOMBAT_MAIN, playerB, 20);
        checkPermanentTapped("vault tapped turn 2", 2, PhaseStep.PRECOMBAT_MAIN, playerB, playerA, "Mana Vault", true, 1);
        checkLife("A life turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, 19);
        checkPermanentTapped("vault tapped turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mana Vault", true, 1);
        checkLife("A life turn 4 (no damage on B's turn)", 4, PhaseStep.PRECOMBAT_MAIN, playerA, 19);
        checkLife("B life turn 4", 4, PhaseStep.PRECOMBAT_MAIN, playerB, 20);
        checkPermanentTapped("vault tapped turn 4", 4, PhaseStep.PRECOMBAT_MAIN, playerB, playerA, "Mana Vault", true, 1);

        setStopAt(4, PhaseStep.END_TURN);
        execute();

        assertTapped("Mana Vault", true);
        assertTappedCount("Island", false, 4);
        assertLife(playerA, 19);
        assertLife(playerB, 20);
    }
}
