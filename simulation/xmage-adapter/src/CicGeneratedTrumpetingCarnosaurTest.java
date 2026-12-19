package org.mage.test.cards.cic;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTrumpetingCarnosaurTest extends CardTestPlayerBase {

    @Test
    public void discoverPutsTheCardIntoHand() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 6);
        addCard(Zone.HAND, playerA, "Trumpeting Carnosaur");
        addCard(Zone.LIBRARY, playerA, "Mountain", 3);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Trumpeting Carnosaur");
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Trumpeting Carnosaur", 1);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertLibraryCount(playerA, 3);
        assertLibraryCount(playerA, "Mountain", 3);
        assertExileCount(playerA, 0);
    }

    @Test
    public void discoverCastsTheCardForFree() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 6);
        addCard(Zone.HAND, playerA, "Trumpeting Carnosaur");
        addCard(Zone.LIBRARY, playerA, "Mountain", 3);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Trumpeting Carnosaur");
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Trumpeting Carnosaur", 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 3);
        assertLibraryCount(playerA, "Mountain", 3);
        assertExileCount(playerA, 0);
        assertTappedCount("Mountain", true, 6);
    }

    @Test
    public void discoverSkipsManaValueAboveFive() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 6);
        addCard(Zone.HAND, playerA, "Trumpeting Carnosaur");
        addCard(Zone.LIBRARY, playerA, "Craw Wurm", 1);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);
        addCard(Zone.LIBRARY, playerA, "Mountain", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Trumpeting Carnosaur");
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Craw Wurm", 0);
        assertPermanentCount(playerA, "Craw Wurm", 0);
        assertLibraryCount(playerA, "Craw Wurm", 1);
        assertLibraryCount(playerA, 2);
        assertExileCount(playerA, 0);
    }

    @Test
    public void discoverTakesManaValueFive() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 6);
        addCard(Zone.HAND, playerA, "Trumpeting Carnosaur");
        addCard(Zone.LIBRARY, playerA, "Mountain", 2);
        addCard(Zone.LIBRARY, playerA, "Air Elemental", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Trumpeting Carnosaur");
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Air Elemental", 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Air Elemental", 0);
        assertExileCount(playerA, 0);
    }

    @Test
    public void discoverWithOnlyLandsFindsNothing() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 6);
        addCard(Zone.HAND, playerA, "Trumpeting Carnosaur");
        addCard(Zone.LIBRARY, playerA, "Mountain", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Trumpeting Carnosaur");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Trumpeting Carnosaur", 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 3);
        assertLibraryCount(playerA, "Mountain", 3);
        assertExileCount(playerA, 0);
    }

    @Test
    public void handAbilityKillsAThreeToughnessCreature() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Trumpeting Carnosaur");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant", 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}{R}, Discard", "Hill Giant");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Trumpeting Carnosaur", 1);
        assertHandCount(playerA, 0);
        assertGraveyardCount(playerB, "Hill Giant", 1);
        assertPermanentCount(playerB, "Hill Giant", 0);
        assertTappedCount("Mountain", true, 3);
        assertLife(playerB, 20);
    }

    @Test
    public void handAbilityLeavesAFourToughnessCreature() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Trumpeting Carnosaur");
        addCard(Zone.BATTLEFIELD, playerB, "Air Elemental", 1);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}{R}, Discard", "Air Elemental");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Trumpeting Carnosaur", 1);
        assertPermanentCount(playerB, "Air Elemental", 1);
        assertGraveyardCount(playerB, "Air Elemental", 0);
    }

    @Test
    public void handAbilityIsNotUsableFromTheBattlefield() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Trumpeting Carnosaur");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant", 1);

        checkPlayableAbility("from battlefield", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}{R}, Discard", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Trumpeting Carnosaur", 1);
        assertPermanentCount(playerB, "Hill Giant", 1);
        assertTappedCount("Mountain", false, 3);
    }

    @Test
    public void carnosaurIsASevenSixTrampler() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Trumpeting Carnosaur");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Trumpeting Carnosaur", 7, 6);
        assertAbility(playerA, "Trumpeting Carnosaur", TrampleAbility.getInstance(), true);
    }
}
