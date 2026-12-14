package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

public class CicGeneratedTheImmortalSunTest extends CardTestCommanderDuelBase {

    @Test
    public void drawStepDrawsAnAdditionalCard() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island", 5);
        addCard(Zone.BATTLEFIELD, playerA, "The Immortal Sun");

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "The Immortal Sun", 1);
        assertHandCount(playerA, 2);
        assertHandCount(playerA, "Island", 2);
        assertLibraryCount(playerA, 3);
    }

    @Test
    public void opponentsDrawStepDrawsNoExtra() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerB);
        addCard(Zone.LIBRARY, playerB, "Island", 5);
        addCard(Zone.BATTLEFIELD, playerA, "The Immortal Sun");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "The Immortal Sun", 1);
        assertHandCount(playerB, 1);
        assertHandCount(playerB, "Island", 1);
        assertLibraryCount(playerB, 4);
    }

    @Test
    public void spellsYouCastCostOneLess() {
        addCard(Zone.BATTLEFIELD, playerA, "The Immortal Sun");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Grizzly Bears", 0);
        assertTappedCount("Forest", true, 1);
        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
    }

    @Test
    public void coloredCostIsNotReduced() {
        addCard(Zone.BATTLEFIELD, playerA, "The Immortal Sun");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        setStrictChooseMode(true);
        checkPlayableAbility("elves", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Llanowar Elves", false);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertHandCount(playerA, "Llanowar Elves", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 0);
    }

    @Test
    public void opponentsSpellsAreNotReduced() {
        addCard(Zone.BATTLEFIELD, playerA, "The Immortal Sun");
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 1);
        addCard(Zone.HAND, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        checkPlayableAbility("opponent", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "Cast Grizzly Bears", false);
        setStopAt(2, PhaseStep.BEGIN_COMBAT);
        execute();

        assertHandCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
    }

    @Test
    public void creaturesYouControlGetPlusOne() {
        addCard(Zone.BATTLEFIELD, playerA, "The Immortal Sun");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
        assertPowerToughness(playerB, "Grizzly Bears", 2, 2);
    }

    @Test
    public void playersCannotActivateLoyaltyAbilities() {
        addCard(Zone.BATTLEFIELD, playerA, "The Immortal Sun");
        addCard(Zone.BATTLEFIELD, playerA, "Liliana of the Veil");
        addCard(Zone.BATTLEFIELD, playerB, "Liliana of the Veil");

        setStrictChooseMode(true);
        checkPlayableAbility("mine", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "+1:", false);
        checkPlayableAbility("theirs", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "+1:", false);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Liliana of the Veil", 1);
        assertPermanentCount(playerB, "Liliana of the Veil", 1);
    }
}
