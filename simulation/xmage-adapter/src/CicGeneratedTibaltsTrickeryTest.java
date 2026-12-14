package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTibaltsTrickeryTest extends CardTestPlayerBase {

    private long milledIslands() {
        return currentGame.getPlayer(playerA.getId()).getGraveyard().getCards(currentGame)
                .stream().filter(card -> card.getName().equals("Island")).count();
    }

    private int librarySize() {
        return currentGame.getPlayer(playerA.getId()).getLibrary().size();
    }

    private void addBaseLands() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
    }

    @Test
    public void countersMillsAndCastsFirstNonlandFree() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addBaseLands();
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Tibalt's Trickery");
        // top first: Island, Island, Island, Silvercoat Lion, Island, Island
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Grizzly Bears");
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Tibalt's Trickery", 1);
        assertPermanentCount(playerA, "Silvercoat Lion", 1);
        assertExileCount(playerA, 0);
        assertLibraryCount(playerA, "Silvercoat Lion", 0);
        long milled = milledIslands();
        Assert.assertTrue("milled must be 1..3 but was " + milled, milled >= 1 && milled <= 3);
        Assert.assertEquals(5 - milled, librarySize());
    }

    @Test
    public void decliningTheCastBottomsTheCardToo() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addBaseLands();
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Tibalt's Trickery");
        // top first: Island, Island, Island, Silvercoat Lion, Island, Island
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Grizzly Bears");
        setChoice(playerA, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Silvercoat Lion", 0);
        assertLibraryCount(playerA, "Silvercoat Lion", 1);
        assertExileCount(playerA, 0);
        long milled = milledIslands();
        Assert.assertTrue("milled must be 1..3 but was " + milled, milled >= 1 && milled <= 3);
        Assert.assertEquals(6 - milled, librarySize());
    }

    @Test
    public void cardWithTheSpellsNameIsSkipped() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addBaseLands();
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Tibalt's Trickery");
        // top first: Island, Island, Island, Grizzly Bears, Silvercoat Lion, Island
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Grizzly Bears");
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertLibraryCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Silvercoat Lion", 1);
        assertExileCount(playerA, 0);
        long milled = milledIslands();
        Assert.assertTrue("milled must be 1..3 but was " + milled, milled >= 1 && milled <= 3);
        Assert.assertEquals(5 - milled, librarySize());
    }

    @Test
    public void onlyLandsNothingIsCast() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addBaseLands();
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Tibalt's Trickery");
        addCard(Zone.LIBRARY, playerA, "Island", 5);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Grizzly Bears");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertExileCount(playerA, 0);
        long milled = milledIslands();
        Assert.assertTrue("milled must be 1..3 but was " + milled, milled >= 1 && milled <= 3);
        Assert.assertEquals(5 - milled, librarySize());
    }

    @Test
    public void shortLibraryRunsOut() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addBaseLands();
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Tibalt's Trickery");
        addCard(Zone.LIBRARY, playerA, "Island", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Grizzly Bears");

        checkPlayerInGame("A still in game", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertExileCount(playerA, 0);
        long milled = milledIslands();
        Assert.assertTrue("milled must be 1..2 but was " + milled, milled >= 1 && milled <= 2);
        Assert.assertEquals(2 - milled, librarySize());
        assertLife(playerA, 20);
    }

    @Test
    public void uncounterableSpellStillTriggersTheRest() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addBaseLands();
        addCard(Zone.BATTLEFIELD, playerA, "Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.HAND, playerA, "Abrupt Decay");
        addCard(Zone.HAND, playerA, "Tibalt's Trickery");
        // top first: Island, Island, Island, Silvercoat Lion, Island
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Abrupt Decay", "Sol Ring");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Abrupt Decay", "Abrupt Decay");
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Abrupt Decay", 1);
        assertPermanentCount(playerA, "Silvercoat Lion", 1);
        assertExileCount(playerA, 0);
        long milled = milledIslands();
        Assert.assertTrue("milled must be 1..3 but was " + milled, milled >= 1 && milled <= 3);
        Assert.assertEquals(4 - milled, librarySize());
    }

    @Test
    public void targetAlreadyCounteredDoesNothing() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 4);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Tibalt's Trickery", 2);
        // top first: Island, Island, Island, Silvercoat Lion, Island, Island, Island, Memnite
        addCard(Zone.LIBRARY, playerA, "Memnite");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Tibalt's Trickery", "Grizzly Bears", "Tibalt's Trickery");
        setChoice(playerA, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Tibalt's Trickery", 2);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertLibraryCount(playerA, "Silvercoat Lion", 1);
        assertLibraryCount(playerA, "Memnite", 1);
        assertExileCount(playerA, 0);
        long milled = milledIslands();
        Assert.assertTrue("milled must be 1..3 but was " + milled, milled >= 1 && milled <= 3);
        Assert.assertEquals(8 - milled, librarySize());
    }
}
