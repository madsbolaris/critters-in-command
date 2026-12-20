package org.mage.test.cards.cic;

import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

public class CicGeneratedArcaneSignetTest extends CardTestCommanderDuelBase {

    private static final String SIGNET = "Arcane Signet";
    private static final String SIGNET_ABILITY = "{T}: Add one mana of any color in your commander";
    private static final String UPWELLING = "Upwelling";

    public CicGeneratedArcaneSignetTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    private void assertPool(int white, int blue, int black, int red, int green, int colorless) {
        assertManaPool(playerA, ManaType.WHITE, white);
        assertManaPool(playerA, ManaType.BLUE, blue);
        assertManaPool(playerA, ManaType.BLACK, black);
        assertManaPool(playerA, ManaType.RED, red);
        assertManaPool(playerA, ManaType.GREEN, green);
        assertManaPool(playerA, ManaType.COLORLESS, colorless);
    }

    private void runMonocolored(String commander) {
        addCard(Zone.COMMAND, playerA, commander, 1);
        addCard(Zone.BATTLEFIELD, playerA, SIGNET, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET_ABILITY);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, commander, 1);
        assertTappedCount(SIGNET, true, 1);
        assertLife(playerA, 40);
    }

    @Test
    public void whiteCommanderProducesWhite() {
        runMonocolored("Elesh Norn, Grand Cenobite");
        assertPool(1, 0, 0, 0, 0, 0);
    }

    @Test
    public void blueCommanderProducesBlue() {
        runMonocolored("Talrand, Sky Summoner");
        assertPool(0, 1, 0, 0, 0, 0);
    }

    @Test
    public void blackCommanderProducesBlack() {
        runMonocolored("Sheoldred, Whispering One");
        assertPool(0, 0, 1, 0, 0, 0);
    }

    @Test
    public void redCommanderProducesRed() {
        runMonocolored("Krenko, Mob Boss");
        assertPool(0, 0, 0, 1, 0, 0);
    }

    @Test
    public void greenCommanderProducesGreen() {
        runMonocolored("Azusa, Lost but Seeking");
        assertPool(0, 0, 0, 0, 1, 0);
    }

    @Test
    public void multicolorCommanderAllowsBothIdentityColors() {
        addCard(Zone.COMMAND, playerA, "Bello, Bard of the Brambles", 1);
        addCard(Zone.BATTLEFIELD, playerA, SIGNET, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.HAND, playerA, "Twiddle", 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET_ABILITY);
        setChoice(playerA, "Red");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Twiddle", SIGNET);
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET_ABILITY);
        setChoice(playerA, "Green");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Bello, Bard of the Brambles", 1);
        assertGraveyardCount(playerA, "Twiddle", 1);
        assertTappedCount(SIGNET, true, 1);
        assertTappedCount("Island", true, 1);
        assertPool(0, 0, 0, 1, 1, 0);
        assertLife(playerA, 40);
    }

    @Test
    public void identityRemainsAfterCommanderLeavesCommandZone() {
        addCard(Zone.COMMAND, playerA, "Bello, Bard of the Brambles", 1);
        addCard(Zone.BATTLEFIELD, playerA, SIGNET, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Bello, Bard of the Brambles");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET_ABILITY);
        setChoice(playerA, "Red");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Bello, Bard of the Brambles", 1);
        assertCommandZoneCount(playerA, "Bello, Bard of the Brambles", 0);
        assertTappedCount(SIGNET, true, 1);
        assertTappedCount("Forest", true, 2);
        assertTappedCount("Mountain", true, 1);
        assertPool(0, 0, 0, 1, 0, 0);
        assertLife(playerA, 40);
    }

    @Test
    public void colorlessCommanderDoesNotProduceColoredMana() {
        addCard(Zone.COMMAND, playerA, "Karn, Silver Golem", 1);
        addCard(Zone.BATTLEFIELD, playerA, SIGNET, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET_ABILITY);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertCommandZoneCount(playerA, "Karn, Silver Golem", 1);
        assertTappedCount(SIGNET, true, 1);
        assertPool(0, 0, 0, 0, 0, 0);
        assertLife(playerA, 40);
    }

    @Test
    public void pithingNeedleDoesNotStopSignet() {
        addCard(Zone.COMMAND, playerA, "Elesh Norn, Grand Cenobite", 1);
        addCard(Zone.BATTLEFIELD, playerA, SIGNET, 1);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.HAND, playerA, "Pithing Needle", 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, SIGNET);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET_ABILITY);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertCommandZoneCount(playerA, "Elesh Norn, Grand Cenobite", 1);
        assertTappedCount(SIGNET, true, 1);
        assertTappedCount("Mountain", true, 1);
        assertPool(1, 0, 0, 0, 0, 0);
        assertLife(playerA, 40);
    }

    @Test
    public void newlyCastSignetCanProduceCommanderIdentityMana() {
        addCard(Zone.COMMAND, playerA, "Elesh Norn, Grand Cenobite", 1);
        addCard(Zone.HAND, playerA, SIGNET, 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.BATTLEFIELD, playerA, UPWELLING, 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SIGNET_ABILITY);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertHandCount(playerA, SIGNET, 0);
        assertPermanentCount(playerA, SIGNET, 1);
        Permanent signet = getPermanent(SIGNET, playerA);
        Assert.assertNotNull(signet);
        Assert.assertTrue(signet.isArtifact());
        Assert.assertFalse(signet.isCreature());
        assertTappedCount(SIGNET, true, 1);
        assertTappedCount("Mountain", true, 2);
        assertCommandZoneCount(playerA, "Elesh Norn, Grand Cenobite", 1);
        assertPool(1, 0, 0, 0, 0, 0);
        assertLife(playerA, 40);
    }
}
