package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.abilities.keyword.LifelinkAbility;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedMarchOfTheMultitudesTest extends CardTestPlayerBase {

    private static final String MARCH = "March of the Multitudes";
    private static final String SOLDIER = "Soldier Token";
    private static final String BEARS = "Grizzly Bears";
    private static final String LION = "Silvercoat Lion";

    @Test
    public void xZeroCreatesNothing() {
        addCard(Zone.HAND, playerA, MARCH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MARCH);
        setChoice(playerA, "X=0");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 0);
        assertGraveyardCount(playerA, MARCH, 1);
        assertHandCount(playerA, MARCH, 0);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Plains", true, 2);
    }

    @Test
    public void xThreeCreatesThreeSoldiers() {
        addCard(Zone.HAND, playerA, MARCH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 3);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MARCH);
        setChoice(playerA, "X=3");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 3);
        assertPowerToughness(playerA, SOLDIER, 1, 1);
        assertType(SOLDIER, CardType.CREATURE, SubType.SOLDIER);
        assertColor(playerA, SOLDIER, ObjectColor.WHITE, true);
        assertColor(playerA, SOLDIER, ObjectColor.GREEN, false);
        assertAbility(playerA, SOLDIER, LifelinkAbility.getInstance(), true, 3);
        assertGraveyardCount(playerA, MARCH, 1);
    }

    @Test
    public void convokeWithCreatures() {
        addCard(Zone.HAND, playerA, MARCH);
        addCard(Zone.BATTLEFIELD, playerA, LION, 2);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 2);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MARCH);
        setChoice(playerA, "X=1");
        addTarget(playerA, LION);
        addTarget(playerA, LION);
        addTarget(playerA, BEARS);
        addTarget(playerA, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 1);
        assertTappedCount(LION, true, 2);
        assertTappedCount(BEARS, true, 2);
        assertGraveyardCount(playerA, MARCH, 1);
    }

    @Test
    public void convokeGreenCannotPayWhite() {
        addCard(Zone.HAND, playerA, MARCH);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 4);

        setStrictChooseMode(true);
        checkPlayableAbility("cast", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + MARCH, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, MARCH, 1);
        assertPermanentCount(playerA, SOLDIER, 0);
        assertTappedCount(BEARS, false, 4);
    }

    @Test
    public void soldierLifelinkUnblocked() {
        addCard(Zone.HAND, playerA, MARCH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MARCH);
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(3, playerA, SOLDIER);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, SOLDIER, 1);
        assertLife(playerA, 21);
        assertLife(playerB, 19);
    }

    @Test
    public void soldierLifelinkBlocked() {
        addCard(Zone.HAND, playerA, MARCH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 1);
        addCard(Zone.BATTLEFIELD, playerB, BEARS, 1);

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MARCH);
        setChoice(playerA, "X=1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(3, playerA, SOLDIER);
        block(3, playerB, BEARS, SOLDIER);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 21);
        assertLife(playerB, 20);
        assertPermanentCount(playerA, SOLDIER, 0);
        assertPermanentCount(playerB, BEARS, 1);
    }
}
