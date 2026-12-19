package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

import static org.junit.Assert.assertEquals;

public class CicGeneratedCragcrownPathwayTest extends CardTestPlayerBase {

    @Test
    public void bothFacesArePlayableFromHand() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Cragcrown Pathway");

        checkPlayableAbility("front playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Cragcrown Pathway", true);
        checkPlayableAbility("back playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Timbercrown Pathway", true);

        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertEquals(2, playerA.getPlayable(currentGame, true).size());
        assertHandCount(playerA, "Cragcrown Pathway", 1);
        assertPermanentCount(playerA, 0);
    }

    @Test
    public void frontFaceEntersUntappedAndTapsForRed() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Cragcrown Pathway");
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cragcrown Pathway");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("bolt castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Lightning Bolt", true);
        checkPlayableAbility("elves not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Llanowar Elves", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Cragcrown Pathway", 1);
        assertPermanentCount(playerA, "Timbercrown Pathway", 0);
        assertLife(playerB, 17);
        assertHandCount(playerA, "Llanowar Elves", 1);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
        assertTapped("Cragcrown Pathway", true);
    }

    @Test
    public void backFaceEntersUntappedAndTapsForGreen() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Cragcrown Pathway");
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Timbercrown Pathway");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("elves castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Llanowar Elves", true);
        checkPlayableAbility("bolt not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Lightning Bolt", false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Timbercrown Pathway", 1);
        assertPermanentCount(playerA, "Cragcrown Pathway", 0);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertHandCount(playerA, "Lightning Bolt", 1);
        assertLife(playerB, 20);
        assertTapped("Timbercrown Pathway", true);
    }

    @Test
    public void eitherFaceUsesTheSingleLandDrop() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Cragcrown Pathway", 2);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Timbercrown Pathway");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("second front not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Cragcrown Pathway", false);
        checkPlayableAbility("second back not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Timbercrown Pathway", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Timbercrown Pathway", 1);
        assertPermanentCount(playerA, "Cragcrown Pathway", 0);
        assertHandCount(playerA, "Cragcrown Pathway", 1);
    }

    @Test
    public void neitherFaceIsPlayableDuringCombat() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Cragcrown Pathway");

        checkPlayableAbility("front begin combat", 1, PhaseStep.BEGIN_COMBAT, playerA, "Play Cragcrown Pathway", false);
        checkPlayableAbility("back begin combat", 1, PhaseStep.BEGIN_COMBAT, playerA, "Play Timbercrown Pathway", false);
        checkPlayableAbility("front declare attackers", 1, PhaseStep.DECLARE_ATTACKERS, playerA, "Play Cragcrown Pathway", false);
        checkPlayableAbility("back declare attackers", 1, PhaseStep.DECLARE_ATTACKERS, playerA, "Play Timbercrown Pathway", false);
        checkPlayableAbility("front postcombat main", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Play Cragcrown Pathway", true);
        checkPlayableAbility("back postcombat main", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Play Timbercrown Pathway", true);
        checkPlayableAbility("front opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Cragcrown Pathway", false);
        checkPlayableAbility("back opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Timbercrown Pathway", false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Cragcrown Pathway", 1);
        assertPermanentCount(playerA, "Cragcrown Pathway", 0);
        assertPermanentCount(playerA, "Timbercrown Pathway", 0);
    }

    @Test
    public void bouncedBackFaceCanReturnAsFrontFace() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Cragcrown Pathway");
        addCard(Zone.HAND, playerA, "Boomerang");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Timbercrown Pathway");
        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Boomerang", "Timbercrown Pathway");
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);

        checkPlayableAbility("front playable again", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Cragcrown Pathway", true);
        checkPlayableAbility("back playable again", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Timbercrown Pathway", true);
        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cragcrown Pathway");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Cragcrown Pathway", 1);
        assertPermanentCount(playerA, "Timbercrown Pathway", 0);
        assertGraveyardCount(playerA, "Boomerang", 1);
        assertLife(playerB, 17);
    }

    @Test
    public void twoCopiesChooseDifferentFaces() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp", 5);

        addCard(Zone.HAND, playerA, "Cragcrown Pathway", 2);
        addCard(Zone.HAND, playerA, "Lightning Bolt");
        addCard(Zone.HAND, playerA, "Llanowar Elves");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cragcrown Pathway");

        playLand(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Timbercrown Pathway");
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, "Llanowar Elves");

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Cragcrown Pathway", 1);
        assertPermanentCount(playerA, "Timbercrown Pathway", 1);
        assertPermanentCount(playerA, "Llanowar Elves", 1);
        assertLife(playerB, 17);
    }
}
