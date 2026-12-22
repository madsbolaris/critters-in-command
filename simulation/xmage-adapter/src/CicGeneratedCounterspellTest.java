package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCounterspellTest extends CardTestPlayerBase {
    private static final String COUNTER = "Counterspell";
    private static final PhaseStep MAIN = PhaseStep.PRECOMBAT_MAIN;

    private void setup() {
        setStrictChooseMode(true);
        setLife(playerA, 20);
        setLife(playerB, 20);
        addCard(Zone.BATTLEFIELD, playerB, "Island", 2);
        addCard(Zone.HAND, playerB, COUNTER);
        setStopAt(1, PhaseStep.END_TURN);
    }

    @Test
    public void countersANoncreatureSpell() {
        setup();
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Shock");
        castSpell(1, MAIN, playerA, "Shock", playerB);
        castSpell(1, MAIN, playerB, COUNTER, "Shock", "Shock");
        execute();
        assertGraveyardCount(playerA, "Shock", 1);
        assertGraveyardCount(playerB, COUNTER, 1);
        assertTappedCount("Island", true, 2);
        assertLife(playerB, 20);
        assertLife(playerA, 20);
    }

    @Test
    public void uncounterableSpellStillResolves() {
        setup();
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Swamp");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.HAND, playerA, "Abrupt Decay");
        castSpell(1, MAIN, playerA, "Abrupt Decay", "Sol Ring");
        castSpell(1, MAIN, playerB, COUNTER, "Abrupt Decay", "Abrupt Decay");
        execute();
        assertGraveyardCount(playerB, COUNTER, 1);
        assertGraveyardCount(playerA, "Abrupt Decay", 1);
        assertGraveyardCount(playerB, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 0);
    }

    @Test
    public void counteringTheCounterLetsTheSpellResolve() {
        setup();
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);
        addCard(Zone.HAND, playerA, "Shock");
        addCard(Zone.HAND, playerA, COUNTER);
        castSpell(1, MAIN, playerA, "Shock", playerB);
        castSpell(1, MAIN, playerB, COUNTER, "Shock", "Shock");
        castSpell(1, MAIN, playerA, COUNTER, COUNTER, COUNTER);
        execute();
        assertGraveyardCount(playerA, COUNTER, 1);
        assertGraveyardCount(playerB, COUNTER, 1);
        assertGraveyardCount(playerA, "Shock", 1);
        assertLife(playerB, 18);
    }

    @Test
    public void notCastableWithoutASpellToTarget() {
        setup();
        checkPlayableAbility("no spell on the stack", 1, MAIN, playerB, "Cast " + COUNTER, false);
        execute();
        assertHandCount(playerB, COUNTER, 1);
        assertTappedCount("Island", false, 2);
    }

    @Test
    public void countersACreatureSpell() {
        setup();
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        castSpell(1, MAIN, playerA, "Grizzly Bears");
        castSpell(1, MAIN, playerB, COUNTER, "Grizzly Bears", "Grizzly Bears");
        execute();
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, COUNTER, 1);
        assertTappedCount("Island", true, 2);
    }

    @Test
    public void countersItsControllersOwnSpell() {
        setup();
        addCard(Zone.HAND, playerB, "Memnite");
        castSpell(2, MAIN, playerB, "Memnite");
        castSpell(2, MAIN, playerB, COUNTER, "Memnite", "Memnite");
        setStopAt(2, PhaseStep.END_TURN);
        execute();
        assertGraveyardCount(playerB, "Memnite", 1);
        assertPermanentCount(playerB, "Memnite", 0);
        assertGraveyardCount(playerB, COUNTER, 1);
    }
}
