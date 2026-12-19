package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedMonsterManualTest extends CardTestPlayerBase {

    private static final String MANUAL = "Monster Manual";
    private static final String STUDY = "Zoological Study";
    private static final String PUT_ABILITY = "{1}{G}, {T}: You may put";

    @Test
    public void adventureReturnsTheOnlyMilledCreature() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.LIBRARY, playerA, "Island", 4);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STUDY);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Island", 4);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertExileCount(playerA, MANUAL, 1);
        assertGraveyardCount(playerA, MANUAL, 0);
        assertHandCount(playerA, MANUAL, 0);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void adventureMillsExactlyFive() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.LIBRARY, playerA, "Island", 7);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STUDY);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Island", 5);
        assertLibraryCount(playerA, 2);
        assertHandCount(playerA, 0);
        assertExileCount(playerA, MANUAL, 1);
    }

    @Test
    public void adventureReturnsTheChosenOfTwoMilledCreatures() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.LIBRARY, playerA, "Island", 3);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);
        addCard(Zone.LIBRARY, playerA, "Silvercoat Lion", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STUDY);
        setChoice(playerA, "Silvercoat Lion");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Silvercoat Lion", 1);
        assertHandCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Silvercoat Lion", 0);
        assertGraveyardCount(playerA, "Island", 3);
        assertExileCount(playerA, MANUAL, 1);
    }

    @Test
    public void adventureMillsAShortLibrary() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.LIBRARY, playerA, "Island", 1);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STUDY);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Island", 1);
        assertLibraryCount(playerA, 0);
        assertExileCount(playerA, MANUAL, 1);
    }

    @Test
    public void adventureIsSorcerySpeed() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 5);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.LIBRARY, playerA, "Island", 5);

        checkPlayableAbility("not in combat", 1, PhaseStep.BEGIN_COMBAT, playerA, "Cast " + STUDY, false);

        castSpell(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Grizzly Bears");
        checkPlayableAbility("not with spell on stack", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast " + STUDY, false);
        waitStackResolved(1, PhaseStep.POSTCOMBAT_MAIN, playerA);
        checkPlayableAbility("main phase empty stack", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast " + STUDY, true);

        checkPlayableAbility("not on opponent turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + STUDY, false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, MANUAL, 1);
        assertGraveyardCount(playerA, "Island", 0);
        assertExileCount(playerA, MANUAL, 0);
    }

    @Test
    public void manualIsCastFromExileAfterTheAdventure() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 7);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.LIBRARY, playerA, "Island", 4);
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STUDY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("no adventure from exile", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + STUDY, false);
        checkPlayableAbility("manual from exile", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + MANUAL, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANUAL);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, MANUAL, 1);
        assertExileCount(playerA, MANUAL, 0);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertTappedCount("Forest", true, 7);
    }

    @Test
    public void counteredAdventureGoesToGraveyard() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 7);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.LIBRARY, playerA, "Island", 5);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, "Counterspell");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, STUDY);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Counterspell", STUDY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("no manual from graveyard", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + MANUAL, false);
        checkPlayableAbility("no adventure from graveyard", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + STUDY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, MANUAL, 1);
        assertExileCount(playerA, MANUAL, 0);
        assertGraveyardCount(playerA, "Island", 0);
        assertLibraryCount(playerA, 5);
        assertGraveyardCount(playerB, "Counterspell", 1);
    }

    @Test
    public void manualCastFromHandHasNoAdventureOnTheBattlefield() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 7);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.LIBRARY, playerA, "Island", 5);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, MANUAL);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("no adventure on battlefield", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + STUDY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, MANUAL, 1);
        assertGraveyardCount(playerA, "Island", 0);
        assertExileCount(playerA, MANUAL, 0);
    }

    @Test
    public void putChosenCreatureFromHand() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, MANUAL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Silvercoat Lion");
        addCard(Zone.HAND, playerA, "Sol Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PUT_ABILITY);
        setChoice(playerA, true);
        setChoice(playerA, "Silvercoat Lion");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Silvercoat Lion", 1);
        assertTappedCount("Silvercoat Lion", false, 1);
        assertHandCount(playerA, "Silvercoat Lion", 0);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertTappedCount(MANUAL, true, 1);
    }

    @Test
    public void putDeclinedKeepsCostsPaid() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, MANUAL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 4);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PUT_ABILITY);
        setChoice(playerA, false);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("tapped manual cannot activate", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PUT_ABILITY, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertTappedCount(MANUAL, true, 1);
        assertTappedCount("Forest", true, 2);
    }

    @Test
    public void putAtInstantSpeedOnOpponentsTurn() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, MANUAL);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        checkPlayableAbility("activatable in combat", 1, PhaseStep.BEGIN_COMBAT, playerA, PUT_ABILITY, true);

        activateAbility(2, PhaseStep.PRECOMBAT_MAIN, playerA, PUT_ABILITY);
        setChoice(playerA, true);
        setChoice(playerA, "Grizzly Bears");

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertHandCount(playerA, "Grizzly Bears", 0);
        assertTappedCount(MANUAL, true, 1);
    }

    @Test
    public void putNeedsGreenMana() {
        setStrictChooseMode(true);
        skipInitShuffling();
        removeAllCardsFromLibrary(playerA);

        addCard(Zone.BATTLEFIELD, playerA, MANUAL);
        addCard(Zone.BATTLEFIELD, playerA, "Wastes", 2);
        addCard(Zone.HAND, playerA, MANUAL);
        addCard(Zone.HAND, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        checkPlayableAbility("no green mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PUT_ABILITY, false);
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("green mana available", 1, PhaseStep.PRECOMBAT_MAIN, playerA, PUT_ABILITY, true);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, MANUAL, 1);
        assertHandCount(playerA, MANUAL, 1);
        assertTappedCount(MANUAL, false, 1);
    }
}
