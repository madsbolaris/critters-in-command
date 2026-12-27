package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedReflectingPoolTest extends CardTestPlayerBase {

    private static final String POOL = "Reflecting Pool";
    private static final String ABILITY = "{T}: Add one mana of any type that a land you control could produce";

    @Test
    public void singleLandTypeIsAutomatic() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("no colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("Forest", false, 1);
    }

    @Test
    public void colorlessIsOfferedWhenALandProducesIt() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, "Colorless");
        checkManaPool("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("Forest", false, 1);
        assertTappedCount("Wastes", false, 1);
    }

    @Test
    public void anyColorLandOffersAnyColor() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, "Blue");
        checkManaPool("blue", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "U", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("City of Brass", false, 1);
    }

    @Test
    public void tappedLandStillCounts() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");

        setStrictChooseMode(true);
        // turn 1: tap City of Brass through its own mana ability (it deals 1 damage to A)
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any color");
        setChoice(playerA, "Black");
        checkManaPool("black from city", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "B", 1);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("city tapped", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "City of Brass", true, 1);

        // turn 2 (B's turn, A's lands do not untap): City of Brass is still tapped
        checkPermanentTapped("city still tapped", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "City of Brass", true, 1);
        activateManaAbility(2, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        setChoice(playerA, "Red");
        checkManaPool("red", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 1);
        checkManaPool("no colorless", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 19);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("City of Brass", true, 1);
        assertTappedCount("Wastes", false, 1);
    }

    @Test
    public void opponentsLandsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Wastes");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("no red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);
        checkManaPool("no colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("Mountain", false, 1);
        assertTappedCount("Wastes", false, 1);
    }

    @Test
    public void nonlandManaSourceDoesNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Manalith");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("no white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 0);
        checkManaPool("no blue", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "U", 0);
        checkManaPool("no black", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "B", 0);
        checkManaPool("no red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);
        checkManaPool("no colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("Manalith", false, 1);
        assertTappedCount("Forest", false, 1);
    }

    @Test
    public void yavimayaMakesEveryLandAForest() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "Yavimaya, Cradle of Growth");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("no colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("Yavimaya, Cradle of Growth", false, 1);
    }

    @Test
    public void tappedPoolCannotActivateAgain() {
        addCard(Zone.BATTLEFIELD, playerA, POOL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        setStrictChooseMode(true);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkPlayableAbility("after", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add one mana of any type", false);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 20);
        assertTappedCount(POOL, true, 1);
        assertTappedCount("Forest", false, 1);
    }
}
