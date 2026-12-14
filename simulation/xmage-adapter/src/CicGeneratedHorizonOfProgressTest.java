package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHorizonOfProgressTest extends CardTestPlayerBase {

    private static final String HORIZON = "Horizon of Progress";
    private static final String MANA_ABILITY = "{T}, Pay 1 life: Add one mana of any type that a land you control could produce";

    @Test
    public void singleLandTypeIsAutomatic() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA_ABILITY);
        checkManaPool("green added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("no colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 19);
        assertTappedCount(HORIZON, true, 1);
        assertTappedCount("Forest", false, 1);
    }

    @Test
    public void colorlessIsOfferedWhenALandProducesIt() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Wastes");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA_ABILITY);
        setChoice(playerA, "Colorless");
        checkManaPool("colorless added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);
        checkManaPool("green not added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 19);
        assertTappedCount(HORIZON, true, 1);
        assertTappedCount("Forest", false, 1);
        assertTappedCount("Wastes", false, 1);
    }

    @Test
    public void anyColorLandOffersAnyColor() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "City of Brass");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA_ABILITY);
        setChoice(playerA, "Blue");
        checkManaPool("blue added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "U", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 19);
        assertTappedCount(HORIZON, true, 1);
        assertTappedCount("City of Brass", false, 1);
    }

    @Test
    public void opponentsLandsDoNotCount() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");
        addCard(Zone.BATTLEFIELD, playerB, "Wastes");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA_ABILITY);
        checkManaPool("green added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);
        checkManaPool("no red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);
        checkManaPool("no colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 19);
        assertLife(playerB, 20);
        assertTappedCount(HORIZON, true, 1);
        assertTappedCount("Mountain", false, 1);
        assertTappedCount("Wastes", false, 1);
    }

    @Test
    public void yavimayaMakesEveryLandAForest() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "Yavimaya, Cradle of Growth");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANA_ABILITY);
        checkManaPool("green added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertLife(playerA, 19);
    }

    @Test
    public void putsLandFromHandOntoBattlefieldTapped() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Mountain");

        setStrictChooseMode(true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}, {T}:");
        checkPermanentCount("not yet on battlefield", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain", 0);
        checkHandCount("still in hand while on stack", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 1);
        setChoice(playerA, true);
        setChoice(playerA, "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", true, 1);
        assertHandCount(playerA, "Mountain", 0);
        assertHandCount(playerA, 0);
        assertTappedCount(HORIZON, true, 1);
        assertTappedCount("Forest", true, 3);
    }

    @Test
    public void mayDeclineToPutLand() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, "Mountain");

        setStrictChooseMode(true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}, {T}:");
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertHandCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, "Mountain", 0);
        assertTappedCount(HORIZON, true, 1);
        assertTappedCount("Forest", true, 3);
    }

    @Test
    public void sacrificeToDrawACard() {
        addCard(Zone.BATTLEFIELD, playerA, HORIZON);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island", 3);

        setStrictChooseMode(true);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice {this}:");
        checkGraveyardCount("sacrificed as cost", 1, PhaseStep.PRECOMBAT_MAIN, playerA, HORIZON, 1);
        checkPermanentCount("left battlefield before resolution", 1, PhaseStep.PRECOMBAT_MAIN, playerA, HORIZON, 0);
        checkHandCount("not drawn yet", 1, PhaseStep.PRECOMBAT_MAIN, playerA, 0);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Island", 1);
        assertLibraryCount(playerA, 2);
        assertGraveyardCount(playerA, HORIZON, 1);
        assertPermanentCount(playerA, HORIZON, 0);
        assertTappedCount("Forest", true, 1);
        assertLife(playerA, 20);
    }
}
