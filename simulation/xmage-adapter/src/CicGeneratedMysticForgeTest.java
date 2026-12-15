package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedMysticForgeTest extends CardTestPlayerBase {

    @Test
    public void castsAColoredArtifactFromTheTop() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Island", 7);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Master of Etherium");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Master of Etherium");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Master of Etherium", 1);
        assertLibraryCount(playerA, "Grizzly Bears", 1);
        assertLibraryCount(playerA, 1);
        assertTappedCount("Island", true, 7);
    }

    @Test
    public void castsAColorlessNonartifactSpellFromTheTop() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 7);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Matter Reshaper");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Matter Reshaper");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Matter Reshaper", 1);
        assertLibraryCount(playerA, 1);
        assertTappedCount("Wastes", true, 7);
    }

    @Test
    public void coloredNonartifactOnTopIsNotCastable() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 6);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("green creature on top", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Grizzly Bears", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLibraryCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertTappedCount("Forest", false, 2);
    }

    @Test
    public void landOnTopIsNotPlayable() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 4);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Forest");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("land on top", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Play Forest", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLibraryCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Forest", 0);
    }

    @Test
    public void cardWithNoManaCostIsNotCastable() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 5);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Lotus Bloom");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("no mana cost", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Lotus Bloom", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLibraryCount(playerA, "Lotus Bloom", 1);
        assertPermanentCount(playerA, "Lotus Bloom", 0);
    }

    @Test
    public void onlyTheTopCardIsCastable() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 5);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("second card", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLibraryCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Sol Ring", 0);
    }

    @Test
    public void normalTimingApplies() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 5);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("main phase", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Sol Ring", true);
        checkPlayableAbility("opponent's upkeep", 2, PhaseStep.UPKEEP, playerA, "Cast Sol Ring", false);
        checkPlayableAbility("opponent's turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Sol Ring", false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertLibraryCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertTappedCount("Wastes", false, 1);
    }

    @Test
    public void exilesTheTopCardForOneLife() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life: Exile the top card");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, "Sol Ring", 1);
        assertExileCount(playerA, 1);
        assertLibraryCount(playerA, "Grizzly Bears", 1);
        assertLibraryCount(playerA, 1);
        assertLife(playerA, 19);
        assertTapped("Mystic Forge", true);
    }

    @Test
    public void exilingRevealsTheNextCastableCard() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 5);
        addCard(Zone.HAND, playerA, "Mystic Forge");
        addCard(Zone.LIBRARY, playerA, "Sol Ring");
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life: Exile the top card");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertLibraryCount(playerA, 0);
        assertLife(playerA, 19);
        assertTapped("Mystic Forge", true);
    }

    @Test
    public void exileFromAnEmptyLibraryOnlyCostsLife() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Mystic Forge");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life: Exile the top card");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, 0);
        assertLife(playerA, 19);
        assertTapped("Mystic Forge", true);
    }
}
