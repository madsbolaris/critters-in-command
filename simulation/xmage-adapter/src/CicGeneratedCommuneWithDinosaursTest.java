package org.mage.test.cards.cic;

import java.util.List;

import mage.cards.Card;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCommuneWithDinosaursTest extends CardTestPlayerBase {

    private static final String COMMUNE = "Commune with Dinosaurs";

    private void setupCaster() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.HAND, playerA, COMMUNE);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 1);
    }

    private void castCommune() {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, COMMUNE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    private List<Card> libraryCards() {
        return playerA.getLibrary().getCards(currentGame);
    }

    private void assertLibraryAt(int index, String expectedName) {
        List<Card> cards = libraryCards();
        Assert.assertTrue("library too small for index " + index + ": " + cards.size(), cards.size() > index);
        Assert.assertEquals("library card at index " + index, expectedName, cards.get(index).getName());
    }

    private void assertLibraryTop(String expectedName) {
        assertLibraryAt(0, expectedName);
    }

    private void assertLibraryBottom(String expectedName) {
        List<Card> cards = libraryCards();
        Assert.assertFalse("library is empty", cards.isEmpty());
        Assert.assertEquals("bottom library card", expectedName, cards.get(cards.size() - 1).getName());
    }

    @Test
    public void revealsDinosaurFromTopFiveIntoHand() {
        setupCaster();
        // top first: Grizzly Bears, Raptor Hatchling, Sol Ring, Lightning Bolt, Giant Spider, Colossal Dreadmaw
        addCard(Zone.LIBRARY, playerA, "Colossal Dreadmaw");
        addCard(Zone.LIBRARY, playerA, "Giant Spider");
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Raptor Hatchling");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castCommune();
        setChoice(playerA, true);
        addTarget(playerA, "Raptor Hatchling");
        setChoice(playerA, "Grizzly Bears");
        setChoice(playerA, "Sol Ring");
        setChoice(playerA, "Lightning Bolt");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, COMMUNE, 1);
        assertHandCount(playerA, "Raptor Hatchling", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 5);
        assertLibraryCount(playerA, "Raptor Hatchling", 0);
        assertLibraryTop("Colossal Dreadmaw");
        assertLibraryBottom("Giant Spider");
    }

    @Test
    public void revealsLandFromTopFiveIntoHand() {
        setupCaster();
        // top first: Grizzly Bears, Sol Ring, Lightning Bolt, Giant Spider, Mountain, Colossal Dreadmaw
        addCard(Zone.LIBRARY, playerA, "Colossal Dreadmaw");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.LIBRARY, playerA, "Giant Spider");
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castCommune();
        setChoice(playerA, true);
        addTarget(playerA, "Mountain");
        setChoice(playerA, "Grizzly Bears");
        setChoice(playerA, "Sol Ring");
        setChoice(playerA, "Lightning Bolt");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, COMMUNE, 1);
        assertHandCount(playerA, "Mountain", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 5);
        assertLibraryCount(playerA, "Mountain", 0);
        assertLibraryTop("Colossal Dreadmaw");
        assertLibraryBottom("Giant Spider");
    }

    @Test
    public void declinesRevealAndPutsAllFiveOnBottom() {
        setupCaster();
        // top first: Grizzly Bears, Raptor Hatchling, Sol Ring, Lightning Bolt, Plains, Colossal Dreadmaw
        addCard(Zone.LIBRARY, playerA, "Colossal Dreadmaw");
        addCard(Zone.LIBRARY, playerA, "Plains");
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Raptor Hatchling");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castCommune();
        setChoice(playerA, false);
        setChoice(playerA, "Grizzly Bears");
        setChoice(playerA, "Raptor Hatchling");
        setChoice(playerA, "Sol Ring");
        setChoice(playerA, "Lightning Bolt");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, COMMUNE, 1);
        assertHandCount(playerA, "Raptor Hatchling", 0);
        assertHandCount(playerA, "Plains", 0);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 6);
        assertLibraryCount(playerA, "Raptor Hatchling", 1);
        assertLibraryCount(playerA, "Plains", 1);
        assertLibraryTop("Colossal Dreadmaw");
        assertLibraryBottom("Plains");
    }

    @Test
    public void sixthCardIsNotLookedAt() {
        setupCaster();
        // top first: Grizzly Bears, Sol Ring, Lightning Bolt, Giant Spider, Llanowar Elves, Colossal Dreadmaw, Mountain
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.LIBRARY, playerA, "Colossal Dreadmaw");
        addCard(Zone.LIBRARY, playerA, "Llanowar Elves");
        addCard(Zone.LIBRARY, playerA, "Giant Spider");
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castCommune();
        // no Dinosaur or land among the top five: no reveal question is asked
        setChoice(playerA, "Grizzly Bears");
        setChoice(playerA, "Sol Ring");
        setChoice(playerA, "Lightning Bolt");
        setChoice(playerA, "Giant Spider");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, COMMUNE, 1);
        assertHandCount(playerA, 0);
        assertHandCount(playerA, "Colossal Dreadmaw", 0);
        assertHandCount(playerA, "Mountain", 0);
        assertLibraryCount(playerA, 7);
        assertLibraryCount(playerA, "Colossal Dreadmaw", 1);
        assertLibraryCount(playerA, "Mountain", 1);
        assertLibraryTop("Colossal Dreadmaw");
        assertLibraryAt(1, "Mountain");
        assertLibraryBottom("Llanowar Elves");
    }

    @Test
    public void fewerThanFiveCardsLooksAtAll() {
        setupCaster();
        // top first: Grizzly Bears, Mountain, Sol Ring
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Mountain");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castCommune();
        setChoice(playerA, true);
        addTarget(playerA, "Mountain");
        setChoice(playerA, "Grizzly Bears");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, COMMUNE, 1);
        assertHandCount(playerA, "Mountain", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Mountain", 0);
        assertLibraryTop("Grizzly Bears");
        assertLibraryBottom("Sol Ring");
    }

    @Test
    public void bottomOrderIsChosen() {
        setupCaster();
        // top first: Grizzly Bears, Sol Ring, Lightning Bolt, Giant Spider, Llanowar Elves, Colossal Dreadmaw
        addCard(Zone.LIBRARY, playerA, "Colossal Dreadmaw");
        addCard(Zone.LIBRARY, playerA, "Llanowar Elves");
        addCard(Zone.LIBRARY, playerA, "Giant Spider");
        addCard(Zone.LIBRARY, playerA, "Lightning Bolt");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castCommune();
        // no Dinosaur or land among the top five: no reveal question is asked
        setChoice(playerA, "Llanowar Elves");
        setChoice(playerA, "Giant Spider");
        setChoice(playerA, "Lightning Bolt");
        setChoice(playerA, "Sol Ring");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, COMMUNE, 1);
        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 6);
        assertLibraryAt(0, "Colossal Dreadmaw");
        assertLibraryAt(1, "Llanowar Elves");
        assertLibraryAt(2, "Giant Spider");
        assertLibraryAt(3, "Lightning Bolt");
        assertLibraryAt(4, "Sol Ring");
        assertLibraryAt(5, "Grizzly Bears");
        assertLibraryBottom("Grizzly Bears");
    }
}
