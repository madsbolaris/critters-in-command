package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedGenerousGiftTest extends CardTestPlayerBase {

    @Test
    public void destroyOpponentCreatureGivesElephant() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Generous Gift");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Generous Gift", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, 1);
        assertPermanentCount(playerB, "Elephant Token", 1);
        assertPermanentCount(playerA, "Elephant Token", 0);
        assertGraveyardCount(playerA, "Generous Gift", 1);
    }

    @Test
    public void elephantTokenIsThreeThreeGreenElephant() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Generous Gift");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Generous Gift", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Elephant Token", 1);
        assertPowerToughness(playerB, "Elephant Token", 3, 3);
        assertType("Elephant Token", CardType.CREATURE, SubType.ELEPHANT);
        assertColor(playerB, "Elephant Token", ObjectColor.GREEN, true);
        assertColor(playerB, "Elephant Token", ObjectColor.RED, false);
    }

    @Test
    public void destroyOwnLandGivesYouElephant() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Island", 1);
        addCard(Zone.HAND, playerA, "Generous Gift");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Generous Gift", "Island");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Island", 0);
        assertGraveyardCount(playerA, "Island", 1);
        assertPermanentCount(playerA, "Elephant Token", 1);
        assertPermanentCount(playerB, "Elephant Token", 0);
        assertGraveyardCount(playerA, "Generous Gift", 1);
    }

    @Test
    public void indestructibleSurvivesTokenStillCreated() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Generous Gift");
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Myr");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Generous Gift", "Darksteel Myr");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Myr", 1);
        assertGraveyardCount(playerB, "Darksteel Myr", 0);
        assertPermanentCount(playerB, "Elephant Token", 1);
        assertPermanentCount(playerA, "Elephant Token", 0);
        assertGraveyardCount(playerA, "Generous Gift", 1);
    }

    @Test
    public void destroyOpponentArtifactGivesElephant() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.HAND, playerA, "Generous Gift");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Generous Gift", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Elephant Token", 1);
        assertPermanentCount(playerA, "Elephant Token", 0);
    }

    @Test
    public void targetGoneSpellDoesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
        addCard(Zone.HAND, playerA, "Generous Gift");
        addCard(Zone.HAND, playerA, "Swords to Plowshares");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Generous Gift", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Swords to Plowshares", "Grizzly Bears", "Generous Gift", StackClause.WHILE_ON_STACK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertExileCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Elephant Token", 0);
        assertPermanentCount(playerB, "Elephant Token", 0);
        assertGraveyardCount(playerA, "Generous Gift", 1);
        assertGraveyardCount(playerA, "Swords to Plowshares", 1);
    }
}
