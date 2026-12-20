package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHanweirBattlementsTest extends CardTestPlayerBase {

    @Test
    public void battlementsTapsForColorless() {
        addCard(Zone.BATTLEFIELD, playerA, "Hanweir Battlements", 1);
        addCard(Zone.HAND, playerA, "Sol Ring", 1);

        setStrictChooseMode(true);
        skipInitShuffling();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Sol Ring", 1);
        assertTapped("Hanweir Battlements", true);
    }

    @Test
    public void hasteGrantLetsNewCreatureAttack() {
        addCard(Zone.BATTLEFIELD, playerA, "Hanweir Battlements", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Ember Hauler", 1);

        setStrictChooseMode(true);
        skipInitShuffling();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Ember Hauler");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{R}, {T}: Target creature gains haste", "Ember Hauler");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, "Ember Hauler");

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 18);
        assertTapped("Hanweir Battlements", true);
        assertPermanentCount(playerA, "Ember Hauler", 1);
    }

    @Test
    public void meldWithOwnedControlledGarrison() {
        addCard(Zone.BATTLEFIELD, playerA, "Hanweir Battlements", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Hanweir Garrison", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);

        setStrictChooseMode(true);
        skipInitShuffling();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}{R}{R}, {T}:");
        setChoice(playerA, "Hanweir Garrison");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hanweir, the Writhing Township", 1);
        assertPermanentCount(playerA, "Hanweir Battlements", 0);
        assertPermanentCount(playerA, "Hanweir Garrison", 0);
    }

    @Test
    public void meldWithoutGarrisonDoesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Hanweir Battlements", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);

        setStrictChooseMode(true);
        skipInitShuffling();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}{R}{R}, {T}:");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hanweir Battlements", 1);
        assertTapped("Hanweir Battlements", true);
        assertPermanentCount(playerA, "Hanweir, the Writhing Township", 0);
    }

    @Test
    public void meldWithOpponentGarrisonDoesNothing() {
        addCard(Zone.BATTLEFIELD, playerA, "Hanweir Battlements", 1);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);
        addCard(Zone.BATTLEFIELD, playerB, "Hanweir Garrison", 1);

        setStrictChooseMode(true);
        skipInitShuffling();

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}{R}{R}, {T}:");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Hanweir Battlements", 1);
        assertTapped("Hanweir Battlements", true);
        assertPermanentCount(playerB, "Hanweir Garrison", 1);
        assertPermanentCount(playerA, "Hanweir, the Writhing Township", 0);
        assertPermanentCount(playerB, "Hanweir, the Writhing Township", 0);
    }
}
