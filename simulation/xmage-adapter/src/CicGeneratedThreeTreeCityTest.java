package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

/**
 * Behavioral tests for Three Tree City.
 */
public class CicGeneratedThreeTreeCityTest extends CardTestPlayerBase {

    private static final String CITY = "Three Tree City";
    private static final String MOUNTAIN = "Mountain";
    private static final String ELVES = "Llanowar Elves";
    private static final String BEARS = "Grizzly Bears";
    private static final String VISIONARY = "Elvish Visionary";

    private void playCityChoosingElf() {
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, CITY);
        setChoice(playerA, "Elf");
    }

    private void tapBothMountains() {
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
    }

    @Test
    public void cityTapsForColorless() {
        addCard(Zone.HAND, playerA, CITY);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);

        setStrictChooseMode(true);

        playCityChoosingElf();
        checkPermanentCount("city in play", 1, PhaseStep.PRECOMBAT_MAIN, playerA, CITY, 1);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, CITY, 1);
        assertTappedCount(CITY, true, 1);
        assertTappedCount(MOUNTAIN, false, 2);
    }

    @Test
    public void countsCreaturesOfChosenType() {
        addCard(Zone.HAND, playerA, CITY);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, ELVES, 2);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 1);

        setStrictChooseMode(true);

        playCityChoosingElf();
        tapBothMountains();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}: Choose a color");
        setChoice(playerA, "White");

        checkManaPool("white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 2);
        checkManaPool("red spent", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, CITY, 1);
        assertTappedCount(CITY, true, 1);
        assertTappedCount(MOUNTAIN, true, 2);
    }

    @Test
    public void opponentsCreaturesDontCount() {
        addCard(Zone.HAND, playerA, CITY);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, ELVES, 1);
        addCard(Zone.BATTLEFIELD, playerB, ELVES, 2);

        setStrictChooseMode(true);

        playCityChoosingElf();
        tapBothMountains();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}: Choose a color");
        setChoice(playerA, "Green");

        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerB, ELVES, 2);
        assertPermanentCount(playerA, ELVES, 1);
        assertTappedCount(CITY, true, 1);
    }

    @Test
    public void creatureCardsInHandDontCount() {
        addCard(Zone.HAND, playerA, CITY);
        addCard(Zone.HAND, playerA, ELVES, 2);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, ELVES, 1);

        setStrictChooseMode(true);

        playCityChoosingElf();
        tapBothMountains();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}: Choose a color");
        setChoice(playerA, "Green");

        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertHandCount(playerA, ELVES, 2);
        assertPermanentCount(playerA, ELVES, 1);
        assertTappedCount(CITY, true, 1);
    }

    @Test
    public void noCreatureOfTypeAddsNothing() {
        addCard(Zone.HAND, playerA, CITY);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, BEARS, 1);

        setStrictChooseMode(true);

        playCityChoosingElf();
        tapBothMountains();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}: Choose a color");

        checkManaPool("no white", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "W", 0);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);
        checkManaPool("no red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(CITY, true, 1);
        assertTappedCount(MOUNTAIN, true, 2);
    }

    @Test
    public void cannotActivateWithoutTwoMana() {
        addCard(Zone.HAND, playerA, CITY);
        addCard(Zone.HAND, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 1);
        addCard(Zone.BATTLEFIELD, playerA, VISIONARY, 2);

        setStrictChooseMode(true);

        playCityChoosingElf();

        checkPlayableAbility("bears", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + BEARS, false);
        checkPlayableAbility("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}", true);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertHandCount(playerA, BEARS, 1);
        assertPermanentCount(playerA, CITY, 1);
        assertTappedCount(CITY, false, 1);
        assertTappedCount(MOUNTAIN, false, 1);
    }
}
