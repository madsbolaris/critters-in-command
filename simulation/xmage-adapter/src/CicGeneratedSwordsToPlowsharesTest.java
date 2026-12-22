package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedSwordsToPlowsharesTest extends CardTestPlayerBase {

    @Test
    public void exilesACreatureAndItsControllerGainsLife() {
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerB, "Swords to Plowshares");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Swords to Plowshares", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        // exiled, not put into the graveyard
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertExileCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);

        // controller (playerA) gains life equal to power 2
        assertLife(playerA, 22);
        assertLife(playerB, 20);

        // mana cost {W}: the single Plains paid for it and the spell resolved
        assertTappedCount("Plains", true, 1);
        assertHandCount(playerB, "Swords to Plowshares", 0);
        assertGraveyardCount(playerB, "Swords to Plowshares", 1);
    }

    @Test
    public void exilingYourOwnCreatureGainsYouLife() {
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");
        addCard(Zone.HAND, playerB, "Swords to Plowshares");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        setStrictChooseMode(true);

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Swords to Plowshares", "Grizzly Bears");
        waitStackResolved(2, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 0);
        assertExileCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Grizzly Bears", 0);
        assertGraveyardCount(playerB, "Swords to Plowshares", 1);

        // the creature's controller (the caster here) gains the life
        assertLife(playerB, 22);
        assertLife(playerA, 20);
    }

    @Test
    public void zeroPowerCreatureGainsNoLife() {
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter");
        addCard(Zone.HAND, playerB, "Swords to Plowshares");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Swords to Plowshares", "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Ornithopter", 0);
        assertExileCount(playerA, "Ornithopter", 1);
        assertGraveyardCount(playerA, "Ornithopter", 0);
        assertGraveyardCount(playerB, "Swords to Plowshares", 1);

        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void lifeUsesTheCreaturesCurrentPower() {
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Giant Growth");
        addCard(Zone.HAND, playerB, "Swords to Plowshares");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("pumped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears", 5, 5);

        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Swords to Plowshares", "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Giant Growth", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertExileCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerB, "Swords to Plowshares", 1);

        // current power 5 (2 base + 3 pump), not base power 2
        assertLife(playerA, 25);
        assertLife(playerB, 20);
    }

    @Test
    public void notCastableWithoutACreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");
        addCard(Zone.HAND, playerB, "Swords to Plowshares");
        addCard(Zone.BATTLEFIELD, playerB, "Plains");

        setStrictChooseMode(true);

        checkPlayableAbility("no creature target", 1, PhaseStep.PRECOMBAT_MAIN, playerB, "Cast Swords to Plowshares", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerB, "Swords to Plowshares", 1);
        assertGraveyardCount(playerB, "Swords to Plowshares", 0);
        assertPermanentCount(playerA, "Sol Ring", 1);
        assertPermanentCount(playerB, "Sol Ring", 1);
        assertExileCount(playerA, 0);
        assertExileCount(playerB, 0);
        assertTappedCount("Plains", false, 1);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
