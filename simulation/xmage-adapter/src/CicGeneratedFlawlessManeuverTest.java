package org.mage.test.cards.cic;

import mage.abilities.keyword.IndestructibleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestCommanderDuelBase;

public class CicGeneratedFlawlessManeuverTest extends CardTestCommanderDuelBase {

    public CicGeneratedFlawlessManeuverTest() {
        super();
        deckNameA = "RB Aggro.dck";
        deckNameB = "RB Aggro.dck";
    }

    private void setupBase(boolean withForests) {
        addCard(Zone.COMMAND, playerA, "Kalonian Tusker", 1);
        addCard(Zone.HAND, playerA, "Flawless Maneuver", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Plains", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", 1);
        addCard(Zone.BATTLEFIELD, playerB, "Silvercoat Lion", 1);
        if (withForests) {
            addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        }
    }

    private void castCommanderTurnOne() {
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Kalonian Tusker");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    private void castFreeManeuver(int turn) {
        castSpell(turn, PhaseStep.PRECOMBAT_MAIN, playerA, "Flawless Maneuver");
        setChoice(playerA, "Cast without paying its mana cost");
        waitStackResolved(turn, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    @Test
    public void freeWithCommanderProtectsCreatures() {
        setupBase(true);
        castCommanderTurnOne();
        castFreeManeuver(1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertAbility(playerA, "Kalonian Tusker", IndestructibleAbility.getInstance(), true);
        assertGraveyardCount(playerA, "Flawless Maneuver", 1);
        assertTappedCount("Plains", false, 3);
    }

    @Test
    public void withoutCommanderPaysManaCost() {
        setupBase(false);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Flawless Maneuver");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertTappedCount("Plains", true, 3);
        assertCommandZoneCount(playerA, "Kalonian Tusker", 1);
        assertGraveyardCount(playerA, "Flawless Maneuver", 1);
    }

    @Test
    public void opponentCreaturesNotIndestructible() {
        setupBase(true);
        castCommanderTurnOne();
        castFreeManeuver(1);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertAbility(playerB, "Silvercoat Lion", IndestructibleAbility.getInstance(), false);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertGraveyardCount(playerA, "Flawless Maneuver", 1);
    }

    @Test
    public void indestructibleEndsAtEndOfTurn() {
        setupBase(true);
        castCommanderTurnOne();
        castFreeManeuver(1);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Flawless Maneuver", 1);
        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), false);
    }

    @Test
    public void freeOnOpponentsTurn() {
        setupBase(true);
        castCommanderTurnOne();
        castFreeManeuver(2);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertAbility(playerA, "Grizzly Bears", IndestructibleAbility.getInstance(), true);
        assertGraveyardCount(playerA, "Flawless Maneuver", 1);
        assertTappedCount("Plains", false, 3);
    }
}
