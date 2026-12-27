package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedRaiseThePastTest extends CardTestPlayerBase {

    private void setupCaster() {
        addCard(Zone.HAND, playerA, "Raise the Past");
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 4);
    }

    private void castAndResolve() {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Past");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    @Test
    public void returnsCreatureCardsWithManaValueTwoOrLess() {
        setupCaster();
        addCard(Zone.GRAVEYARD, playerA, "Memnite");
        addCard(Zone.GRAVEYARD, playerA, "Llanowar Elves");
        addCard(Zone.GRAVEYARD, playerA, "Grizzly Bears");

        castAndResolve();

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Memnite", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Raise the Past", 1);
        assertGraveyardCount(playerA, 1);
        assertTappedCount("Grizzly Bears", false, 1);
        assertTappedCount("Memnite", false, 1);
        assertTappedCount("Llanowar Elves", false, 1);
    }

    @Test
    public void manaValueThreeStaysInGraveyard() {
        setupCaster();
        addCard(Zone.GRAVEYARD, playerA, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, playerA, "Centaur Courser");

        castAndResolve();

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Centaur Courser", 0);
        assertGraveyardCount(playerA, "Centaur Courser", 1);
        assertGraveyardCount(playerA, "Raise the Past", 1);
    }

    @Test
    public void noncreatureCardsStayInGraveyard() {
        setupCaster();
        addCard(Zone.GRAVEYARD, playerA, "Sol Ring");
        addCard(Zone.GRAVEYARD, playerA, "Forest");
        addCard(Zone.GRAVEYARD, playerA, "Ornithopter");

        castAndResolve();

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 1);
        assertGraveyardCount(playerA, "Ornithopter", 0);
        assertGraveyardCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertPermanentCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Raise the Past", 1);
    }

    @Test
    public void opponentGraveyardUntouched() {
        setupCaster();
        addCard(Zone.GRAVEYARD, playerA, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, playerB, "Llanowar Elves");

        castAndResolve();

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Llanowar Elves", 0);
        assertPermanentCount(playerA, "Llanowar Elves", 0);
        assertGraveyardCount(playerB, "Llanowar Elves", 1);
    }

    @Test
    public void returnedCreatureEntersTriggers() {
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        setupCaster();
        addCard(Zone.GRAVEYARD, playerA, "Elvish Visionary");

        castAndResolve();
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Elvish Visionary", 1);
        assertHandCount(playerA, "Island", 1);
        assertLibraryCount(playerA, "Island", 0);
    }

    @Test
    public void cannotBeCastInCombat() {
        setupCaster();
        addCard(Zone.BATTLEFIELD, playerA, "Silvercoat Lion");
        addCard(Zone.GRAVEYARD, playerA, "Grizzly Bears");

        attack(1, playerA, "Silvercoat Lion");
        checkPlayableAbility("during combat", 1, PhaseStep.DECLARE_ATTACKERS, playerA, "Cast Raise the Past", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_COMBAT);
        execute();

        assertHandCount(playerA, "Raise the Past", 1);
        assertGraveyardCount(playerA, "Raise the Past", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
    }
}
