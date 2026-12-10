package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

public class CicGeneratedCommandTowerTest extends CardTestCommanderDuelBase {

    private static final String TOWER_MANA = "{T}: Add one mana of any color in your commander";

    public CicGeneratedCommandTowerTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    private void assertPools(int white, int blue, int black, int red, int green, int colorless) {
        assertManaPool(playerA, ManaType.WHITE, white);
        assertManaPool(playerA, ManaType.BLUE, blue);
        assertManaPool(playerA, ManaType.BLACK, black);
        assertManaPool(playerA, ManaType.RED, red);
        assertManaPool(playerA, ManaType.GREEN, green);
        assertManaPool(playerA, ManaType.COLORLESS, colorless);
    }

    @Test
    public void whiteCommanderProducesWhite() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Elesh Norn, Grand Cenobite", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Elesh Norn, Grand Cenobite", 1);
        assertPools(1, 0, 0, 0, 0, 0);
        assertTappedCount("Command Tower", true, 1);
        assertLife(playerA, 40);
    }

    @Test
    public void blueCommanderProducesBlue() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Talrand, Sky Summoner", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Talrand, Sky Summoner", 1);
        assertPools(0, 1, 0, 0, 0, 0);
        assertTappedCount("Command Tower", true, 1);
        assertLife(playerA, 40);
    }

    @Test
    public void blackCommanderProducesBlack() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Erebos, God of the Dead", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Erebos, God of the Dead", 1);
        assertPools(0, 0, 1, 0, 0, 0);
        assertTappedCount("Command Tower", true, 1);
        assertLife(playerA, 40);
    }

    @Test
    public void redCommanderProducesRed() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Torbran, Thane of Red Fell", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Torbran, Thane of Red Fell", 1);
        assertPools(0, 0, 0, 1, 0, 0);
        assertTappedCount("Command Tower", true, 1);
        assertLife(playerA, 40);
    }

    @Test
    public void greenCommanderProducesGreen() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Yeva, Nature's Herald", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Yeva, Nature's Herald", 1);
        assertPools(0, 0, 0, 0, 1, 0);
        assertTappedCount("Command Tower", true, 1);
        assertLife(playerA, 40);
    }

    @Test
    public void multicolorCommanderAllowsBothIdentityColors() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Bello, Bard of the Brambles", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, "Twiddle", 1);

        setChoice(playerA, "Red");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}.");
        setChoice(playerA, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", "Command Tower");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "Green");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Bello, Bard of the Brambles", 1);
        assertPools(0, 0, 0, 1, 1, 0);
        assertTappedCount("Command Tower", true, 1);
        assertTappedCount("Island", true, 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
    }

    @Test
    public void identityRemainsAfterCommanderLeavesCommandZone() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Bello, Bard of the Brambles", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}.");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}.");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}.");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Bello, Bard of the Brambles");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setChoice(playerA, "Green");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Bello, Bard of the Brambles", 1);
        assertCommandZoneCount(playerA, "Bello, Bard of the Brambles", 0);
        assertPools(0, 0, 0, 0, 1, 0);
        assertTappedCount("Command Tower", true, 1);
        assertTappedCount("Forest", true, 2);
        assertTappedCount("Mountain", true, 1);
    }

    @Test
    public void colorlessCommanderDoesNotProduceColoredMana() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Karn, Silver Golem", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Karn, Silver Golem", 1);
        assertTappedCount("Command Tower", true, 1);
        assertPools(0, 0, 0, 0, 0, 0);
    }

    @Test
    public void pithingNeedleDoesNotStopTower() {
        setStrictChooseMode(true);
        addCard(Zone.COMMAND, playerA, "Elesh Norn, Grand Cenobite", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Command Tower", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling", 1);
        addCard(Zone.HAND, playerA, "Pithing Needle", 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {W}.");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Command Tower");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, TOWER_MANA);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Elesh Norn, Grand Cenobite", 1);
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPools(1, 0, 0, 0, 0, 0);
        assertTappedCount("Command Tower", true, 1);
        assertTappedCount("Plains", true, 1);
    }
}
