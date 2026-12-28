package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedAuraShardsTest extends CardTestPlayerBase {

    @Test
    public void creatureEntersDestroysArtifact() {
        addCard(Zone.BATTLEFIELD, playerA, "Aura Shards");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        addTarget(playerA, "Mind Stone");
        setChoice(playerA, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Mind Stone", 0);
        assertPermanentCount(playerB, "Glorious Anthem", 1);
        assertGraveyardCount(playerB, "Mind Stone", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
    }

    @Test
    public void creatureEntersDestroysEnchantment() {
        addCard(Zone.BATTLEFIELD, playerA, "Aura Shards");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        addTarget(playerA, "Glorious Anthem");
        setChoice(playerA, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Glorious Anthem", 0);
        assertGraveyardCount(playerB, "Glorious Anthem", 1);
        assertPermanentCount(playerB, "Mind Stone", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
    }

    @Test
    public void mayDeclineToDestroy() {
        addCard(Zone.BATTLEFIELD, playerA, "Aura Shards");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        addTarget(playerA, "Mind Stone");
        setChoice(playerA, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Mind Stone", 1);
        assertPermanentCount(playerB, "Glorious Anthem", 1);
        assertGraveyardCount(playerB, "Mind Stone", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
    }

    @Test
    public void noncreatureDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Aura Shards");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mind Stone");

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Mind Stone", 1);
        assertPermanentCount(playerB, "Mind Stone", 1);
        assertPermanentCount(playerB, "Glorious Anthem", 1);
        assertPermanentCount(playerA, "Aura Shards", 1);
    }

    @Test
    public void opponentsCreatureDoesNotTrigger() {
        addCard(Zone.BATTLEFIELD, playerA, "Aura Shards");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerB, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Forest", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Grizzly Bears");

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Mind Stone", 1);
        assertPermanentCount(playerB, "Glorious Anthem", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Aura Shards", 1);
    }

    @Test
    public void eachCreatureTokenTriggers() {
        addCard(Zone.BATTLEFIELD, playerA, "Aura Shards");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Raise the Alarm");
        addCard(Zone.BATTLEFIELD, playerB, "Mind Stone");
        addCard(Zone.BATTLEFIELD, playerB, "Glorious Anthem");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Raise the Alarm");
        // two simultaneous Aura Shards triggers: choose the order to put them on the stack
        setChoice(playerA, "Whenever a creature you control enters");
        addTarget(playerA, "Mind Stone");
        addTarget(playerA, "Glorious Anthem");
        setChoice(playerA, true);
        setChoice(playerA, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Soldier Token", 2);
        assertPermanentCount(playerB, "Mind Stone", 0);
        assertPermanentCount(playerB, "Glorious Anthem", 0);
        assertGraveyardCount(playerB, "Mind Stone", 1);
        assertGraveyardCount(playerB, "Glorious Anthem", 1);
    }

    @Test
    public void canDestroyItself() {
        addCard(Zone.BATTLEFIELD, playerA, "Aura Shards");
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears");
        addTarget(playerA, "Aura Shards");
        setChoice(playerA, true);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Aura Shards", 0);
        assertGraveyardCount(playerA, "Aura Shards", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
    }
}
