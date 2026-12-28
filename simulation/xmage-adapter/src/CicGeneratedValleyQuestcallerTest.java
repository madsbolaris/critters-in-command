package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedValleyQuestcallerTest extends CardTestPlayerBase {

    private static final String QUESTCALLER = "Valley Questcaller";
    private static final String ELDER = "Warren Elder";
    private static final String BIRDS = "Birds of Paradise";
    private static final String MOUSE = "Heartfire Hero";
    private static final String BAT = "Vampire Bats";
    private static final String BEARS = "Grizzly Bears";
    private static final String HEAD = "Head of the Homestead";

    @Test
    public void otherRabbitEnteringScriesOne() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, QUESTCALLER);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 2);
        addCard(Zone.HAND, playerA, ELDER);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Swamp");
        addCard(Zone.LIBRARY, playerA, "Island"); // last added is on top

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, ELDER);
        addTarget(playerA, "Island"); // scry 1: put Island on the bottom
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, ELDER, 1);
        assertHandCount(playerA, "Swamp", 1);
        assertHandCount(playerA, "Island", 0);
        assertLibraryCount(playerA, "Island", 1);
        assertLibraryCount(playerA, 1);
    }

    @Test
    public void nonMatchingCreatureDoesNotScry() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, QUESTCALLER);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, BEARS, 1);
        assertPowerToughness(playerA, BEARS, 2, 2);
    }

    @Test
    public void tokensEnteringTogetherScryOnce() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, QUESTCALLER);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 5);
        addCard(Zone.HAND, playerA, HEAD);
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Swamp");
        addCard(Zone.LIBRARY, playerA, "Mountain");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, HEAD);
        // order simultaneous triggers: Head's ETB and Questcaller's scry trigger
        setChoice(playerA, "Whenever one or more other Rabbits");
        addTarget(playerA, TestPlayer.TARGET_SKIP); // scry for Head entering
        addTarget(playerA, TestPlayer.TARGET_SKIP); // single scry for both tokens
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, HEAD, 1);
        assertPermanentCount(playerA, "Rabbit Token", 2);
        assertPowerToughness(playerA, "Rabbit Token", 2, 2);
        assertPowerToughness(playerA, HEAD, 4, 3);
        assertLibraryCount(playerA, 3);
    }

    @Test
    public void anthemBoostsOtherRabbitsBatsBirdsMice() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, QUESTCALLER);
        addCard(Zone.BATTLEFIELD, playerA, ELDER);
        addCard(Zone.BATTLEFIELD, playerA, BIRDS);
        addCard(Zone.BATTLEFIELD, playerA, MOUSE);
        addCard(Zone.BATTLEFIELD, playerA, BAT);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, ELDER, 3, 3);
        assertPowerToughness(playerA, BIRDS, 1, 2);
        assertPowerToughness(playerA, MOUSE, 2, 2);
        assertPowerToughness(playerA, BAT, 1, 2);
        assertPowerToughness(playerA, BEARS, 2, 2);
        assertPowerToughness(playerA, QUESTCALLER, 2, 3);
    }

    @Test
    public void opponentsRabbitIsNotBoosted() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, QUESTCALLER);
        addCard(Zone.BATTLEFIELD, playerB, ELDER);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, ELDER, 1);
        assertPowerToughness(playerB, ELDER, 2, 2);
        assertPowerToughness(playerA, QUESTCALLER, 2, 3);
    }

    @Test
    public void twoQuestcallersBoostEachOther() {
        setStrictChooseMode(true);

        addCard(Zone.BATTLEFIELD, playerA, QUESTCALLER, 2);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, QUESTCALLER, 2);
        assertPowerToughness(playerA, QUESTCALLER, 3, 4);
    }
}
