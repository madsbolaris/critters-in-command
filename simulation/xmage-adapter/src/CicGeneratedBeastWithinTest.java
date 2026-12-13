package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBeastWithinTest extends CardTestPlayerBase {

    @Test
    public void destroyOpponentCreatureGivesBeast() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Beast Within");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, 1);
        assertPermanentCount(playerB, "Beast Token", 1);
        assertPermanentCount(playerA, "Beast Token", 0);
        assertGraveyardCount(playerA, "Beast Within", 1);
    }

    @Test
    public void beastTokenIsThreeThreeGreenBeast() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Beast Within");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Beast Token", 1);
        assertPowerToughness(playerB, "Beast Token", 3, 3);
        assertType("Beast Token", CardType.CREATURE, SubType.BEAST);
        assertColor(playerB, "Beast Token", ObjectColor.GREEN, true);
        assertColor(playerB, "Beast Token", ObjectColor.RED, false);
    }

    @Test
    public void destroyOwnLandGivesYouBeast() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.HAND, playerA, "Beast Within");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Island");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Island", 0);
        assertGraveyardCount(playerA, "Island", 1);
        assertPermanentCount(playerA, "Beast Token", 1);
        assertPermanentCount(playerB, "Beast Token", 0);
        assertGraveyardCount(playerA, "Beast Within", 1);
    }

    @Test
    public void indestructibleSurvivesTokenStillCreated() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Beast Within");
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Myr");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Darksteel Myr");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Myr", 1);
        assertGraveyardCount(playerB, "Darksteel Myr", 0);
        assertPermanentCount(playerB, "Beast Token", 1);
        assertPermanentCount(playerA, "Beast Token", 0);
        assertGraveyardCount(playerA, "Beast Within", 1);
    }

    @Test
    public void destroyOpponentArtifactGivesBeast() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Beast Within");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Beast Token", 1);
        assertPermanentCount(playerA, "Beast Token", 0);
    }

    @Test
    public void targetGoneSpellDoesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.HAND, playerA, "Beast Within");
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        // Pay for Beast Within with the three Forests so the Mountain stays untapped for Bolt.
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Beast Within", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", "Grizzly Bears", "Beast Within", StackClause.WHILE_ON_STACK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertPermanentCount(playerA, "Beast Token", 0);
        assertPermanentCount(playerB, "Beast Token", 0);
        assertGraveyardCount(playerA, "Beast Within", 1);
    }
}
