package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

public class CicGeneratedJeskasWillTest extends CardTestCommanderDuelBase {

    private static final String JESKAS_WILL = "Jeska's Will";
    private static final String COMMANDER = "Kalonian Tusker";

    public CicGeneratedJeskasWillTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    private void baseSetup(int mountains) {
        addCard(Zone.COMMAND, playerA, COMMANDER, 1);
        removeAllCardsFromHand(playerA);
        removeAllCardsFromHand(playerB);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", mountains);
    }

    private void castCommanderFirst() {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, COMMANDER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    @Test
    public void firstModeAddsRedPerCardInOpponentsHand() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(3);

        addCard(Zone.LIBRARY, playerA, "Island", 5);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 1);
        addCard(Zone.HAND, playerA, "Shock", 3);
        addCard(Zone.HAND, playerA, "Island", 1);
        addCard(Zone.HAND, playerB, "Island", 3);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "1");
        addTarget(playerA, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 34);
        assertGraveyardCount(playerA, "Shock", 3);
        assertHandCount(playerA, "Shock", 0);
        assertGraveyardCount(playerA, JESKAS_WILL, 1);
        assertHandCount(playerB, 3);
        assertHandCount(playerA, "Island", 1);
        assertHandCount(playerA, 1);
        assertTappedCount("Mountain", true, 3);
        assertExileCount(playerA, 0);
        assertLibraryCount(playerA, 5);
    }

    @Test
    public void firstModeWithEmptyOpponentHandAddsNothing() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(3);

        addCard(Zone.LIBRARY, playerA, "Island", 5);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 1);
        addCard(Zone.HAND, playerA, "Memnite", 1);
        addCard(Zone.HAND, playerA, "Shock", 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "1");
        addTarget(playerA, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("no red mana for Shock", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Shock", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 40);
        assertHandCount(playerB, 0);
        assertHandCount(playerA, "Shock", 1);
        assertGraveyardCount(playerA, "Shock", 0);
        assertGraveyardCount(playerA, JESKAS_WILL, 1);
        assertTappedCount("Mountain", true, 3);
        assertExileCount(playerA, 0);
        assertLibraryCount(playerA, 5);
    }

    @Test
    public void secondModeExilesTopThreeAndTheyMayBePlayed() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(3);

        // last added is top: Forest, Memnite, Island, Grizzly Bears
        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);
        addCard(Zone.LIBRARY, playerA, "Island", 1);
        addCard(Zone.LIBRARY, playerA, "Memnite", 1);
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Memnite", 1);
        assertExileCount(playerA, "Island", 1);
        assertExileCount(playerA, 1);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Grizzly Bears", 0);
        assertHandCount(playerA, 0);
        assertLife(playerB, 40);
        assertTappedCount("Mountain", true, 3);
        assertGraveyardCount(playerA, JESKAS_WILL, 1);
    }

    @Test
    public void exiledCardsCannotBePlayedAfterTheTurnEnds() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(3);

        addCard(Zone.LIBRARY, playerA, "Grizzly Bears", 1);
        addCard(Zone.LIBRARY, playerA, "Island", 1);
        addCard(Zone.LIBRARY, playerA, "Memnite", 1);
        addCard(Zone.LIBRARY, playerA, "Forest", 1);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 1);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("exiled Memnite playable on turn 1", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Memnite", true);
        checkPlayableAbility("exiled Memnite not playable on turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Memnite", false);

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertExileCount(playerA, 3);
        assertExileCount(playerA, "Forest", 1);
        assertExileCount(playerA, "Memnite", 1);
        assertExileCount(playerA, "Island", 1);
        assertPermanentCount(playerA, "Forest", 0);
        assertPermanentCount(playerA, "Memnite", 0);
        assertPermanentCount(playerA, "Island", 0);
        assertHandCount(playerA, "Forest", 0);
        assertHandCount(playerA, "Memnite", 0);
        assertHandCount(playerA, "Island", 0);
        assertHandCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, 1);
        assertLibraryCount(playerA, 0);
    }

    @Test
    public void withoutACommanderOnlyOneModeCanBeChosen() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(3);

        addCard(Zone.LIBRARY, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 1);
        addCard(Zone.HAND, playerA, "Shock", 1);
        addCard(Zone.HAND, playerB, "Island", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPlayableAbility("no red mana added", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Shock", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertExileCount(playerA, 3);
        assertExileCount(playerA, "Island", 3);
        assertLibraryCount(playerA, 1);
        assertHandCount(playerA, "Shock", 1);
        assertGraveyardCount(playerA, "Shock", 0);
        assertLife(playerB, 40);
        assertHandCount(playerB, 2);
        assertTappedCount("Mountain", true, 3);
        assertCommandZoneCount(playerA, COMMANDER, 1);
        assertPermanentCount(playerA, COMMANDER, 0);
        assertGraveyardCount(playerA, JESKAS_WILL, 1);
    }

    @Test
    public void bothModesWithACommanderYouControl() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(3);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.LIBRARY, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 1);
        addCard(Zone.HAND, playerA, "Shock", 2);
        addCard(Zone.HAND, playerB, "Island", 2);

        castCommanderFirst();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "1");
        setModeChoice(playerA, "2");
        addTarget(playerA, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 36);
        assertGraveyardCount(playerA, "Shock", 2);
        assertHandCount(playerA, "Shock", 0);
        assertExileCount(playerA, 3);
        assertExileCount(playerA, "Island", 3);
        assertLibraryCount(playerA, 1);
        assertPermanentCount(playerA, COMMANDER, 1);
        assertCommandZoneCount(playerA, COMMANDER, 0);
        assertTappedCount("Mountain", true, 3);
        assertGraveyardCount(playerA, JESKAS_WILL, 1);
    }

    @Test
    public void onlyOneModeWithACommanderIsStillLegal() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(3);

        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.LIBRARY, playerA, "Island", 4);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 1);
        addCard(Zone.HAND, playerA, "Shock", 2);
        addCard(Zone.HAND, playerB, "Island", 2);

        castCommanderFirst();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "1");
        setModeChoice(playerA, TestPlayer.MODE_SKIP);
        addTarget(playerA, playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 36);
        assertGraveyardCount(playerA, "Shock", 2);
        assertExileCount(playerA, 0);
        assertLibraryCount(playerA, 4);
        assertPermanentCount(playerA, COMMANDER, 1);
        assertGraveyardCount(playerA, JESKAS_WILL, 1);
    }

    @Test
    public void secondModeWithShortLibraryExilesWhatIsThere() {
        setStrictChooseMode(true);
        skipInitShuffling();
        baseSetup(6);

        // Memnite is top
        addCard(Zone.LIBRARY, playerA, "Island", 1);
        addCard(Zone.LIBRARY, playerA, "Memnite", 1);
        addCard(Zone.HAND, playerA, JESKAS_WILL, 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkLibraryCount("library emptied by short exile", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Island", 0);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        // second cast with an empty library: exiles nothing and does not fail
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, JESKAS_WILL);
        setModeChoice(playerA, "2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLibraryCount(playerA, 0);
        assertPermanentCount(playerA, "Memnite", 1);
        assertExileCount(playerA, "Island", 1);
        assertExileCount(playerA, "Memnite", 0);
        assertExileCount(playerA, 1);
        assertGraveyardCount(playerA, JESKAS_WILL, 2);
        assertTappedCount("Mountain", true, 6);
        assertLife(playerA, 40);
        assertLife(playerB, 40);
    }
}
