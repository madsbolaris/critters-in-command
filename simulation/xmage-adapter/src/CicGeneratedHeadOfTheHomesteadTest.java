package org.mage.test.cards.cic;
import mage.ObjectColor;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedHeadOfTheHomesteadTest extends CardTestPlayerBase {

    @Test
    public void castWithWhiteCreatesTwoRabbits() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 5);
        addCard(Zone.HAND, playerA, "Head of the Homestead");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Head of the Homestead", 1);
        assertPowerToughness(playerA, "Head of the Homestead", 3, 2);
        assertPermanentCount(playerA, "Rabbit Token", 2);
        assertPowerToughness(playerA, "Rabbit Token", 1, 1);
        assertTappedCount("Plains", true, 5);
    }

    @Test
    public void castWithGreenPaysHybrid() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, "Head of the Homestead");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Head of the Homestead", 1);
        assertPermanentCount(playerA, "Rabbit Token", 2);
        assertTappedCount("Forest", true, 5);
    }

    @Test
    public void castWithGreenAndWhite() {
        addCard(Zone.BATTLEFIELD, playerA, "Island", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.HAND, playerA, "Head of the Homestead");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Head of the Homestead", 1);
        assertPermanentCount(playerA, "Rabbit Token", 2);
        assertTappedCount("Forest", true, 1);
        assertTappedCount("Plains", true, 1);
        assertTappedCount("Island", true, 3);
    }

    @Test
    public void cannotCastWithOneGreenOrWhiteSource() {
        addCard(Zone.BATTLEFIELD, playerA, "Island", 4);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 1);
        addCard(Zone.HAND, playerA, "Head of the Homestead");

        checkPlayableAbility("head", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Head of the Homestead", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Head of the Homestead", 1);
        assertPermanentCount(playerA, "Rabbit Token", 0);
    }

    @Test
    public void headIsGreenAndWhite() {
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 5);
        addCard(Zone.HAND, playerA, "Head of the Homestead");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Head of the Homestead");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Head of the Homestead", 1);
        assertPermanentCount(playerA, "Rabbit Token", 2);
        assertColor(playerA, "Head of the Homestead", ObjectColor.GREEN, true);
        assertColor(playerA, "Head of the Homestead", ObjectColor.WHITE, true);
        assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true);
        assertColor(playerA, "Rabbit Token", ObjectColor.GREEN, false);
    }
}
