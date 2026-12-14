package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBonehoardDracosaurTest extends CardTestPlayerBase {

    private static final String DRACOSAUR = "Bonehoard Dracosaur";

    @Test
    public void exilesTopTwoLandAndNonlandMakesBothTokens() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, DRACOSAUR);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertExileCount(playerA, "Forest", 1);
        assertExileCount(playerA, "Grizzly Bears", 1);
        assertExileCount(playerA, 2);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerA, "Island", 1);
        assertPermanentCount(playerA, "Dinosaur Token", 1);
        assertPermanentCount(playerA, "Treasure Token", 1);
        assertPowerToughness(playerA, "Dinosaur Token", 3, 1);
    }

    @Test
    public void twoLandsMakeOnlyOneDinosaur() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, DRACOSAUR);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertExileCount(playerA, "Forest", 2);
        assertExileCount(playerA, 2);
        assertPermanentCount(playerA, "Dinosaur Token", 1);
        assertPermanentCount(playerA, "Treasure Token", 0);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerA, "Island", 1);
    }

    @Test
    public void twoNonlandsMakeOnlyOneTreasure() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Ornithopter");
        addCard(Zone.BATTLEFIELD, playerA, DRACOSAUR);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertExileCount(playerA, "Grizzly Bears", 1);
        assertExileCount(playerA, "Ornithopter", 1);
        assertExileCount(playerA, 2);
        assertPermanentCount(playerA, "Treasure Token", 1);
        assertPermanentCount(playerA, "Dinosaur Token", 0);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerA, "Forest", 1);
    }

    @Test
    public void oneCardLibraryExilesOne() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, DRACOSAUR);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertExileCount(playerA, "Forest", 1);
        assertExileCount(playerA, 1);
        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, "Dinosaur Token", 1);
        assertPermanentCount(playerA, "Treasure Token", 0);
    }

    @Test
    public void playsExiledLandAndCastsExiledCreature() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, DRACOSAUR);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Forest", 2);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertExileCount(playerA, 0);
        assertPowerToughness(playerA, "Dinosaur Token", 3, 1);
        assertPermanentCount(playerA, "Treasure Token", 1);
        assertLibraryCount(playerA, "Island", 1);
    }

    @Test
    public void opponentCannotCastExiledCreature() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, DRACOSAUR);
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 2);

        checkPlayableAbility("opponent", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "Cast Grizzly Bears", false);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, "Grizzly Bears", 1);
        assertExileCount(playerA, "Forest", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
    }

    @Test
    public void exiledCardsStayExiledAfterTheTurn() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, DRACOSAUR);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);

        checkPlayableAbility("old land", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Forest", false);
        checkPlayableAbility("old bears", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Grizzly Bears", false);

        setStrictChooseMode(true);
        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertExileCount(playerA, "Forest", 1);
        assertExileCount(playerA, "Grizzly Bears", 1);
        assertExileCount(playerA, "Island", 2);
        assertPermanentCount(playerA, "Dinosaur Token", 2);
        assertPermanentCount(playerA, "Treasure Token", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Forest", 2);
    }
}
