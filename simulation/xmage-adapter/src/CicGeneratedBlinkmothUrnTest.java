package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBlinkmothUrnTest extends CardTestPlayerBase {

    @Test
    public void controllerPrecombatMainAddsPerArtifact() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn");
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerA, "Thran Dynamo");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 3);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertTappedCount("Blinkmoth Urn", false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentPrecombatMainAddsForOpponent() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerB, "Thran Dynamo");

        checkManaPool("A after turn 1 main", 1, PhaseStep.END_TURN, playerA, "C", 1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 1);
        assertManaPool(playerB, ManaType.COLORLESS, 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void countsOnlyActivePlayersArtifacts() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn");
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Thran Dynamo");
        addCard(Zone.BATTLEFIELD, playerB, "Voltaic Key");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 2);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Forest", 1);
        assertPermanentCount(playerB, "Thran Dynamo", 1);
        assertPermanentCount(playerB, "Voltaic Key", 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappedUrnDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn");
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerA, "Icy Manipulator");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.UPKEEP, playerA, "{1}, {T}: Tap target", "Blinkmoth Urn");
        waitStackResolved(1, PhaseStep.UPKEEP, playerA);
        checkPermanentTapped("Urn tapped at main start", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Blinkmoth Urn", true, 1);
        checkManaPool("No mana at main start", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertTappedCount("Blinkmoth Urn", true, 1);
        assertTappedCount("Icy Manipulator", true, 1);
        assertTappedCount("Voltaic Key", false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tappingInResponsePreventsMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn");
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerA, "Icy Manipulator");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        checkPermanentTapped("Urn untapped before main", 1, PhaseStep.UPKEEP, playerA, "Blinkmoth Urn", false, 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}: Tap target", "Blinkmoth Urn");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 0);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertTappedCount("Blinkmoth Urn", true, 1);
        assertTappedCount("Icy Manipulator", true, 1);
        assertTappedCount("Voltaic Key", false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void artifactsCountedOnResolution() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn");
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerA, "Mishra's Bauble");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Sacrifice", playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 2);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertGraveyardCount(playerA, "Mishra's Bauble", 1);
        assertPermanentCount(playerA, "Mishra's Bauble", 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void twoUrnsEachTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        setChoice(playerA, "At the beginning");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 6);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertPermanentCount(playerA, "Blinkmoth Urn", 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void firesEveryPlayersTurnAcrossRounds() {
        addCard(Zone.BATTLEFIELD, playerA, "Blinkmoth Urn");
        addCard(Zone.BATTLEFIELD, playerA, "Voltaic Key");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        checkManaPool("A after turn 1", 1, PhaseStep.END_TURN, playerA, "C", 2);
        checkManaPool("A after turn 2", 2, PhaseStep.END_TURN, playerA, "C", 2);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertManaPool(playerA, ManaType.COLORLESS, 4);
        assertManaPool(playerB, ManaType.COLORLESS, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
