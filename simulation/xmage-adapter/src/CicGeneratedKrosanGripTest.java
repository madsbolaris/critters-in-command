package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedKrosanGripTest extends CardTestPlayerBase {

    @Test
    public void destroysTargetArtifact() {
        addCard(Zone.HAND, playerA, "Krosan Grip");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Krosan Grip", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Krosan Grip", 1);
    }

    @Test
    public void destroysTargetEnchantment() {
        addCard(Zone.HAND, playerA, "Krosan Grip");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Krosan Grip", "Glorious Anthem");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Glorious Anthem", 0);
        assertGraveyardCount(playerB, "Glorious Anthem", 1);
        assertGraveyardCount(playerA, "Krosan Grip", 1);
    }

    @Test
    public void indestructibleArtifactSurvives() {
        addCard(Zone.HAND, playerA, "Krosan Grip");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Darksteel Relic");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Krosan Grip", "Darksteel Relic");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Darksteel Relic", 1);
        assertGraveyardCount(playerB, "Darksteel Relic", 0);
        assertGraveyardCount(playerA, "Krosan Grip", 1);
    }

    @Test
    public void splitSecondBlocksCastingSpells() {
        addCard(Zone.HAND, playerA, "Krosan Grip");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Shock");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Krosan Grip", "Sol Ring");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Shock", playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        try {
            execute();
            throw new AssertionError("expected the forbidden action to fail");
        } catch (AssertionError e) {
            Assert.assertTrue(e.getMessage(), e.getMessage().contains("Can't find ability to activate command: Cast Shock"));
        }
    }

    @Test
    public void splitSecondBlocksActivatedAbilities() {
        addCard(Zone.HAND, playerA, "Krosan Grip");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Bottle Gnomes");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Krosan Grip", "Sol Ring");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Sacrifice");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        try {
            execute();
            throw new AssertionError("expected the forbidden action to fail");
        } catch (AssertionError e) {
            Assert.assertTrue(e.getMessage(), e.getMessage().contains("Can't find ability to activate command: Sacrifice"));
        }
    }

    @Test
    public void splitSecondEndsAfterResolution() {
        addCard(Zone.HAND, playerA, "Krosan Grip");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.HAND, playerB, "Shock");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Krosan Grip", "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        // B must pass while Krosan Grip is on the stack, then cast Shock once it has resolved
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Shock", playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 18);
        assertPermanentCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Shock", 1);
        assertGraveyardCount(playerA, "Krosan Grip", 1);
    }
}
