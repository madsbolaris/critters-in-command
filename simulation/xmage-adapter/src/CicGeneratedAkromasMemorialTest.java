package org.mage.test.cards.cic;

import mage.abilities.keyword.FirstStrikeAbility;
import mage.abilities.keyword.FlyingAbility;
import mage.abilities.keyword.HasteAbility;
import mage.abilities.keyword.TrampleAbility;
import mage.abilities.keyword.VigilanceAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedAkromasMemorialTest extends CardTestPlayerBase {

    @Test
    public void creaturesYouControlHaveAllKeywords() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Akroma's Memorial", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertAbility(playerA, "Grizzly Bears", FlyingAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", FirstStrikeAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", VigilanceAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", HasteAbility.getInstance(), true);
    }

    @Test
    public void opponentCreaturesLackKeywords() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Akroma's Memorial", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertAbility(playerB, "Grizzly Bears", FlyingAbility.getInstance(), false);
        assertAbility(playerB, "Grizzly Bears", FirstStrikeAbility.getInstance(), false);
        assertAbility(playerB, "Grizzly Bears", VigilanceAbility.getInstance(), false);
        assertAbility(playerB, "Grizzly Bears", TrampleAbility.getInstance(), false);
        assertAbility(playerB, "Grizzly Bears", HasteAbility.getInstance(), false);
    }

    @Test
    public void keywordsEndWhenMemorialLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Shatter");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shatter", "Akroma's Memorial");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertGraveyardCount(playerA, "Shatter", 1);
        assertGraveyardCount(playerA, "Akroma's Memorial", 1);
        assertPermanentCount(playerA, "Akroma's Memorial", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertAbility(playerA, "Grizzly Bears", FlyingAbility.getInstance(), false);
        assertAbility(playerA, "Grizzly Bears", FirstStrikeAbility.getInstance(), false);
        assertAbility(playerA, "Grizzly Bears", VigilanceAbility.getInstance(), false);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), false);
        assertAbility(playerA, "Grizzly Bears", HasteAbility.getInstance(), false);
    }

    @Test
    public void hasteAttacksTheTurnItIsCast() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertAbility(playerA, "Grizzly Bears", HasteAbility.getInstance(), true);
        assertAbility(playerA, "Grizzly Bears", FlyingAbility.getInstance(), true);
        assertLife(playerB, 18);
        assertLife(playerA, 20);
    }

    @Test
    public void vigilanceAttackerStaysUntapped() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        attack(1, playerA, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 18);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertTapped("Grizzly Bears", false);
    }

    @Test
    public void firstStrikeAndTrampleAgainstBlocker() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerB, "Wind Drake");

        attack(1, playerA, "Hill Giant");
        block(1, playerB, "Wind Drake", "Hill Giant");
        // trample damage assignment: 2 (lethal) to Wind Drake, the rest tramples over
        setChoiceAmount(playerA, 2);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Wind Drake", 1);
        assertPermanentCount(playerB, "Wind Drake", 0);
        assertLife(playerB, 19);
        assertPermanentCount(playerA, "Hill Giant", 1);
        assertDamageReceived(playerA, "Hill Giant", 0);
    }

    @Test
    public void protectionFromBlackPreventsTargeting() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Swamp", 2);
        addCard(Zone.HAND, playerB, "Doom Blade");

        checkPlayableAbility("Doom Blade has no legal target", 2, PhaseStep.PRECOMBAT_MAIN, playerB, "Cast Doom Blade", false);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerB, "Doom Blade", 1);
        assertGraveyardCount(playerB, "Doom Blade", 0);
    }

    @Test
    public void protectionFromBlackPreventsBlocking() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Dusk Imp");

        attack(1, playerA, "Grizzly Bears");
        block(1, playerB, "Dusk Imp", "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 18);
        assertPermanentCount(playerB, "Dusk Imp", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
    }

    @Test
    public void protectionFromRedPreventsDamage() {
        addCard(Zone.BATTLEFIELD, playerA, "Akroma's Memorial");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.HAND, playerB, "Pyroclasm");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Pyroclasm");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerB, "Pyroclasm", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Grizzly Bears", 1);
    }
}
