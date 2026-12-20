package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.assertEquals;

public class CicGeneratedBranchloftPathwayTest extends CardTestPlayerBase {

    @Test
    public void bothFacesArePlayableFromHand() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Branchloft Pathway");

        checkPlayableAbility("front playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Branchloft Pathway", true);
        checkPlayableAbility("back playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Boulderloft Pathway", true);

        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertEquals(2, playerA.getPlayable(currentGame, true).size());
        assertHandCount(playerA, "Branchloft Pathway", 1);
        assertPermanentCount(playerA, "Branchloft Pathway", 0);
        assertPermanentCount(playerA, "Boulderloft Pathway", 0);
    }

    @Test
    public void frontFaceEntersUntappedAndTapsForGreen() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Branchloft Pathway");
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCard(Zone.HAND, playerA, "Savannah Lions");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Branchloft Pathway");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("green castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Llanowar Elves", true);
        checkPlayableAbility("white not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Savannah Lions", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Branchloft Pathway", 1);
        assertPermanentCount(playerA, "Boulderloft Pathway", 0);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Savannah Lions", 1);
        assertTapped("Branchloft Pathway", true);
    }

    @Test
    public void backFaceEntersUntappedAndTapsForWhite() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Branchloft Pathway");
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCard(Zone.HAND, playerA, "Savannah Lions");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Boulderloft Pathway");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("white castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Savannah Lions", true);
        checkPlayableAbility("green not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Llanowar Elves", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Savannah Lions");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Boulderloft Pathway", 1);
        assertPermanentCount(playerA, "Branchloft Pathway", 0);
        assertPermanentCount(playerA, "Savannah Lions", 1);
        assertHandCount(playerA, "Llanowar Elves", 1);
        assertTapped("Boulderloft Pathway", true);
    }

    @Test
    public void eitherFaceUsesTheSingleLandDrop() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Branchloft Pathway", 2);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Boulderloft Pathway");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("second front not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Branchloft Pathway", false);
        checkPlayableAbility("second back not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Boulderloft Pathway", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Boulderloft Pathway", 1);
        assertPermanentCount(playerA, "Branchloft Pathway", 0);
        assertHandCount(playerA, "Branchloft Pathway", 1);
    }

    @Test
    public void neitherFaceIsPlayableDuringCombat() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Branchloft Pathway");

        checkPlayableAbility("front begin combat", 1, PhaseStep.BEGIN_COMBAT, playerA, "Play Branchloft Pathway", false);
        checkPlayableAbility("back begin combat", 1, PhaseStep.BEGIN_COMBAT, playerA, "Play Boulderloft Pathway", false);
        checkPlayableAbility("front declare attackers", 1, PhaseStep.DECLARE_ATTACKERS, playerA, "Play Branchloft Pathway", false);
        checkPlayableAbility("back declare attackers", 1, PhaseStep.DECLARE_ATTACKERS, playerA, "Play Boulderloft Pathway", false);
        checkPlayableAbility("front postcombat main", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Play Branchloft Pathway", true);
        checkPlayableAbility("back postcombat main", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Play Boulderloft Pathway", true);
        checkPlayableAbility("front opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Branchloft Pathway", false);
        checkPlayableAbility("back opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Boulderloft Pathway", false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Branchloft Pathway", 1);
        assertPermanentCount(playerA, "Branchloft Pathway", 0);
        assertPermanentCount(playerA, "Boulderloft Pathway", 0);
    }

    @Test
    public void bouncedBackFaceCanReturnAsFrontFace() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Branchloft Pathway");
        addCard(Zone.HAND, playerA, "Boomerang");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Boulderloft Pathway");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Boomerang", "Boulderloft Pathway");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        checkPlayableAbility("front playable again", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Branchloft Pathway", true);
        checkPlayableAbility("back playable again", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Boulderloft Pathway", true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Branchloft Pathway");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Branchloft Pathway", 1);
        assertPermanentCount(playerA, "Boulderloft Pathway", 0);
        assertGraveyardCount(playerA, "Boomerang", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
    }

    @Test
    public void twoCopiesChooseDifferentFaces() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Branchloft Pathway", 2);
        addCard(Zone.HAND, playerA, "Llanowar Elves");
        addCard(Zone.HAND, playerA, "Savannah Lions");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Branchloft Pathway");

        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Boulderloft Pathway");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Savannah Lions");

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Branchloft Pathway", 1);
        assertPermanentCount(playerA, "Boulderloft Pathway", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertPermanentCount(playerA, "Savannah Lions", 1);
    }
}
