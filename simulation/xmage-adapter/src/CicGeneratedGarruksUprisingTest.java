package org.mage.test.cards.cic;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedGarruksUprisingTest extends CardTestPlayerBase {

    private static final String GARRUK = "Garruk's Uprising";
    private static final String BALOTH = "Rumbling Baloth";
    private static final String GIANT = "Hill Giant";
    private static final String BEARS = "Grizzly Bears";
    private static final String MURDER = "Murder";
    private static final String DISENCHANT = "Disenchant";

    @Test
    public void ferociousEtbDraws() {
        addCard(Zone.BATTLEFIELD, playerA, BALOTH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, GARRUK);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GARRUK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GARRUK, 1);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void noFerociousNoDraw() {
        addCard(Zone.BATTLEFIELD, playerA, GIANT);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, GARRUK);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GARRUK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GARRUK, 1);
        assertPermanentCount(playerA, GIANT, 1);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void ferociousLostBeforeResolutionNoDraw() {
        addCard(Zone.BATTLEFIELD, playerA, BALOTH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        // extra Swamps so Murder ({1}{B}{B}) stays castable regardless of which lands pay Garruk's generic cost
        addCard(Zone.BATTLEFIELD, playerA, "Swamp", 5);
        addCard(Zone.HAND, playerA, GARRUK);
        addCard(Zone.HAND, playerA, MURDER);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GARRUK);
        // resolve only the Garruk's Uprising spell; its ETB trigger goes on the stack
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MURDER, BALOTH);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, BALOTH, 1);
        assertGraveyardCount(playerA, MURDER, 1);
        assertPermanentCount(playerA, BALOTH, 0);
        assertPermanentCount(playerA, GARRUK, 1);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void bigCreatureEntersDraws() {
        addCard(Zone.BATTLEFIELD, playerA, GARRUK);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, BALOTH);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BALOTH);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BALOTH, 1);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void smallCreatureEntersNoDraw() {
        addCard(Zone.BATTLEFIELD, playerA, GARRUK);
        // Hill Giant costs {3}{R}
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 1);
        addCard(Zone.HAND, playerA, GIANT);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, GIANT);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GIANT, 1);
        assertHandCount(playerA, GIANT, 0);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentsBigCreatureNoDraw() {
        addCard(Zone.BATTLEFIELD, playerA, GARRUK);
        addCard(Zone.HAND, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 4);
        addCard(Zone.HAND, playerB, BALOTH);
        addCard(Zone.HAND, playerB, GIANT);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, BALOTH);
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, BALOTH, 1);
        assertPermanentCount(playerA, BALOTH, 0);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, 1);
        assertHandCount(playerB, GIANT, 1);
        assertHandCount(playerB, 2);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void twoBigCreaturesDrawTwo() {
        addCard(Zone.BATTLEFIELD, playerA, GARRUK);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 8);
        addCard(Zone.HAND, playerA, BALOTH, 2);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BALOTH);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BALOTH);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BALOTH, 2);
        assertHandCount(playerA, BALOTH, 0);
        assertHandCount(playerA, BEARS, 1);
        assertHandCount(playerA, 3);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void creaturesYouControlHaveTrample() {
        addCard(Zone.BATTLEFIELD, playerA, GARRUK);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerB, GIANT);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GARRUK, 1);
        assertAbility(playerA, BEARS, TrampleAbility.getInstance(), true);
        assertAbility(playerB, GIANT, TrampleAbility.getInstance(), false);
        assertAbility(playerA, GARRUK, TrampleAbility.getInstance(), false);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void trampleEndsWhenGarrukLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, GARRUK);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        // Murder only targets creatures; Disenchant is used to destroy the enchantment
        addCard(Zone.HAND, playerA, DISENCHANT);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, DISENCHANT, GARRUK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, GARRUK, 1);
        assertGraveyardCount(playerA, DISENCHANT, 1);
        assertPermanentCount(playerA, GARRUK, 0);
        assertPermanentCount(playerA, BEARS, 1);
        assertAbility(playerA, BEARS, TrampleAbility.getInstance(), false);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
