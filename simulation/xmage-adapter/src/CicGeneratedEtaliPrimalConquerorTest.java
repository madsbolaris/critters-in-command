package org.mage.test.cards.cic;

import mage.abilities.keyword.IndestructibleAbility;
import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedEtaliPrimalConquerorTest extends CardTestPlayerBase {

    @Test
    public void etaliExilesUntilNonlandAndCastsBothFree() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 7);
        addCard(Zone.HAND, playerA, "Etali, Primal Conqueror");

        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);
        addCard(Zone.LIBRARY, playerA, "Mountain", 2);

        addCard(Zone.LIBRARY, playerB, "Hill Giant", 1);
        addCard(Zone.LIBRARY, playerB, "Forest", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Etali, Primal Conqueror");
        setChoice(playerA, "Grizzly Bears");
        setChoice(playerA, true);
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Etali, Primal Conqueror", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Hill Giant", 1);
        assertPermanentCount(playerB, "Hill Giant", 0);
        assertExileCount(playerA, "Mountain", 2);
        assertExileCount(playerB, "Forest", 1);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
        assertTappedCount("Mountain", true, 7);
    }

    @Test
    public void etaliCastsOpponentsCardUnderYourControl() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 7);
        addCard(Zone.HAND, playerA, "Etali, Primal Conqueror");

        addCard(Zone.LIBRARY, playerA, "Mountain", 2);
        addCard(Zone.LIBRARY, playerB, "Hill Giant", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Etali, Primal Conqueror");
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hill Giant", 1);
        assertPermanentCount(playerB, "Hill Giant", 0);
        assertExileCount(playerA, "Mountain", 2);
        assertLibraryCount(playerA, 0);
        assertLibraryCount(playerB, 0);
    }

    @Test
    public void etaliDeclinedCardStaysExiled() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);
        removeAllCardsFromLibrary(playerB);

        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 7);
        addCard(Zone.HAND, playerA, "Etali, Primal Conqueror");

        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Etali, Primal Conqueror");
        setChoice(playerA, false);
        setChoice(playerA, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Etali, Primal Conqueror", 1);
    }

    @Test
    public void transformPayingLifeMakesPrimalSickness() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Etali, Primal Conqueror", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 9);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{9}{G/P}: Transform");
        setChoice(playerA, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Etali, Primal Sickness", 1);
        assertPermanentCount(playerA, "Etali, Primal Conqueror", 0);
        assertPowerToughness(playerA, "Etali, Primal Sickness", 11, 11);
        assertAbility(playerA, "Etali, Primal Sickness", IndestructibleAbility.getInstance(), true);
        assertAbility(playerA, "Etali, Primal Sickness", TrampleAbility.getInstance(), true);
        assertLife(playerA, 18);
        assertTappedCount("Mountain", true, 9);
    }

    @Test
    public void transformIsSorcerySpeedOnly() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Etali, Primal Conqueror", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 9);

        checkPlayableAbility("upkeep", 1, PhaseStep.UPKEEP, playerA, "{9}{G/P}: Transform", false);
        checkPlayableAbility("main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{9}{G/P}: Transform", true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Etali, Primal Conqueror", 1);
        assertLife(playerA, 20);
    }

    @Test
    public void primalSicknessCombatDamageGivesPoison() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Etali, Primal Conqueror", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 9);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{9}{G/P}: Transform");
        setChoice(playerA, true);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        attack(1, playerA, "Etali, Primal Sickness");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 9);
        assertCounterCount(playerB, CounterType.POISON, 11);
    }

    @Test
    public void etaliIsASevenSevenTrampler() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Etali, Primal Conqueror", 1);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPowerToughness(playerA, "Etali, Primal Conqueror", 7, 7);
        assertAbility(playerA, "Etali, Primal Conqueror", TrampleAbility.getInstance(), true);
    }
}
