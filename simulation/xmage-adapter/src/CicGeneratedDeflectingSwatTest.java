package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

public class CicGeneratedDeflectingSwatTest extends CardTestCommanderDuelBase {

    public CicGeneratedDeflectingSwatTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    private void setupCommon(boolean withForests) {
        addCard(Zone.COMMAND, playerA, "Kalonian Tusker", 1);
        addCard(Zone.HAND, playerA, "Deflecting Swat", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        if (withForests) {
            addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        }
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Silvercoat Lion", 1);
    }

    private void setupMurder() {
        addCard(Zone.BATTLEFIELD, playerB, "Swamp", 3);
        addCard(Zone.HAND, playerB, "Murder", 1);
    }

    private void castCommanderTurnOne() {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Kalonian Tusker");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
    }

    @Test
    public void freeWithCommanderRedirectsRemoval() {
        setupCommon(true);
        setupMurder();

        castCommanderTurnOne();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Deflecting Swat", "Murder", "Murder");
        setChoice(playerA, "Cast without paying its mana cost");
        setChoice(playerA, true);
        addTarget(playerA, "Silvercoat Lion");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Silvercoat Lion", 1);
        assertPermanentCount(playerB, "Silvercoat Lion", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Murder", 1);
        assertGraveyardCount(playerA, "Deflecting Swat", 1);
        assertPermanentCount(playerA, "Kalonian Tusker", 1);
        assertTappedCount("Mountain", false, 3);
    }

    @Test
    public void withoutCommanderPaysManaCost() {
        setupCommon(false);
        setupMurder();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Deflecting Swat", "Murder", "Murder");
        setChoice(playerA, true);
        addTarget(playerA, "Silvercoat Lion");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Silvercoat Lion", 1);
        assertPermanentCount(playerB, "Silvercoat Lion", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Deflecting Swat", 1);
        assertTappedCount("Mountain", true, 3);
    }

    @Test
    public void commanderInCommandZoneDoesNotCount() {
        setupCommon(false);
        setupMurder();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Deflecting Swat", "Murder", "Murder");
        setChoice(playerA, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerB, "Silvercoat Lion", 1);
        assertGraveyardCount(playerA, "Deflecting Swat", 1);
        assertTappedCount("Mountain", true, 3);
        assertCommandZoneCount(playerA, "Kalonian Tusker", 1);
    }

    @Test
    public void declinedChangeKeepsTarget() {
        setupCommon(true);
        setupMurder();

        castCommanderTurnOne();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Deflecting Swat", "Murder", "Murder");
        setChoice(playerA, "Cast without paying its mana cost");
        setChoice(playerA, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerB, "Silvercoat Lion", 1);
        assertGraveyardCount(playerB, "Murder", 1);
        assertGraveyardCount(playerA, "Deflecting Swat", 1);
        assertTappedCount("Mountain", false, 3);
    }

    @Test
    public void freeOnOpponentsTurn() {
        setupCommon(true);
        setupMurder();

        castCommanderTurnOne();

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Murder", "Grizzly Bears");
        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Deflecting Swat", "Murder", "Murder");
        setChoice(playerA, "Cast without paying its mana cost");
        setChoice(playerA, true);
        addTarget(playerA, "Silvercoat Lion");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Silvercoat Lion", 1);
        assertPermanentCount(playerB, "Silvercoat Lion", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Deflecting Swat", 1);
        assertTappedCount("Mountain", false, 3);
    }

    @Test
    public void twoTargetSpellChangesOnlySecondTarget() {
        setupCommon(true);
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 4);
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone", 1);
        addCard(Zone.HAND, playerB, "Force of Vigor", 1);

        castCommanderTurnOne();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Force of Vigor", "Sol Ring^Glorious Anthem");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Deflecting Swat", "Force of Vigor", "Force of Vigor");
        setChoice(playerA, "Cast without paying its mana cost");
        setChoice(playerA, false);
        setChoice(playerA, true);
        addTarget(playerA, "Mind Stone");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertPermanentCount(playerA, "Glorious Anthem", 1);
        assertGraveyardCount(playerB, "Mind Stone", 1);
        assertPermanentCount(playerB, "Mind Stone", 0);
        assertGraveyardCount(playerB, "Force of Vigor", 1);
        assertGraveyardCount(playerA, "Deflecting Swat", 1);
    }
}
