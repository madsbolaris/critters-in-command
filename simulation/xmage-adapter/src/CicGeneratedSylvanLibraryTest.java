package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSylvanLibraryTest extends CardTestPlayerBase {

    // Library cards are added bottom-to-top: the last added card ends up on top.
    // Top: Mountain (normal draw), then Swamp and Island (the two additional draws).
    private void setupPlayerA() {
        addCard(Zone.BATTLEFIELD, playerA, "Sylvan Library");
        removeAllCardsFromLibrary(playerA);
        addCard(Zone.LIBRARY, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Swamp");
        addCard(Zone.LIBRARY, playerA, "Mountain");
    }

    @Test
    public void decliningDrawsOnlyTheNormalCard() {
        setupPlayerA();

        setChoice(playerA, false); // do not use Sylvan Library

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Mountain", 1);
        assertHandCount(playerA, "Swamp", 0);
        assertHandCount(playerA, "Island", 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Swamp", 1);
        assertLibraryCount(playerA, "Island", 1);
        assertLife(playerA, 20);
    }

    @Test
    public void drawTwoPutBothBack() {
        setupPlayerA();

        setChoice(playerA, true); // use Sylvan Library
        setChoice(playerA, "Swamp");
        setChoice(playerA, "Island");
        setChoice(playerA, false); // don't pay for first
        setChoice(playerA, false); // don't pay for second
        setChoice(playerA, "Swamp"); // order of cards put on top of library

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Mountain", 1);
        assertHandCount(playerA, "Swamp", 0);
        assertHandCount(playerA, "Island", 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Swamp", 1);
        assertLibraryCount(playerA, "Island", 1);
        assertLife(playerA, 20);
    }

    @Test
    public void drawTwoPayForBoth() {
        setupPlayerA();

        setChoice(playerA, true); // use Sylvan Library
        setChoice(playerA, "Swamp");
        setChoice(playerA, "Island");
        setChoice(playerA, true); // pay for first
        setChoice(playerA, true); // pay for second

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 3);
        assertHandCount(playerA, "Mountain", 1);
        assertHandCount(playerA, "Swamp", 1);
        assertHandCount(playerA, "Island", 1);
        assertLibraryCount(playerA, 0);
        assertLife(playerA, 12);
    }

    @Test
    public void payForOnePutOneBack() {
        setupPlayerA();

        setChoice(playerA, true); // use Sylvan Library
        setChoice(playerA, "Swamp");
        setChoice(playerA, "Island");
        setChoice(playerA, true); // pay for first
        setChoice(playerA, false); // put second back

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 2);
        assertHandCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, 1);
        assertLibraryCount(playerA, "Mountain", 0);
        assertLife(playerA, 16);
    }

    @Test
    public void theNormalDrawCanBePutBack() {
        setupPlayerA();

        setChoice(playerA, true); // use Sylvan Library
        setChoice(playerA, "Mountain"); // the normal draw
        setChoice(playerA, "Swamp"); // first additional draw
        setChoice(playerA, false); // put first back
        setChoice(playerA, false); // put second back
        setChoice(playerA, "Mountain"); // order of cards put on top of library

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Island", 1);
        assertHandCount(playerA, "Mountain", 0);
        assertHandCount(playerA, "Swamp", 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Mountain", 1);
        assertLibraryCount(playerA, "Swamp", 1);
        assertLife(playerA, 20);
    }

    @Test
    public void withLessThanFourLifeBothGoBack() {
        setupPlayerA();
        setLife(playerA, 3);

        setChoice(playerA, true); // use Sylvan Library
        setChoice(playerA, "Swamp");
        setChoice(playerA, "Island");
        // no pay questions are asked with less than 4 life
        setChoice(playerA, "Swamp"); // order of cards put on top of library

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(3, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 1);
        assertHandCount(playerA, "Mountain", 1);
        assertHandCount(playerA, "Swamp", 0);
        assertHandCount(playerA, "Island", 0);
        assertLibraryCount(playerA, 2);
        assertLibraryCount(playerA, "Swamp", 1);
        assertLibraryCount(playerA, "Island", 1);
        assertLife(playerA, 3);
    }

    @Test
    public void opponentsDrawStepDoesNotTrigger() {
        setupPlayerA();

        setStrictChooseMode(true);
        skipInitShuffling();
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertHandCount(playerA, 0);
        assertLibraryCount(playerA, 3);
        assertLife(playerA, 20);
        assertHandCount(playerB, 1);
        assertLife(playerB, 20);
    }
}
