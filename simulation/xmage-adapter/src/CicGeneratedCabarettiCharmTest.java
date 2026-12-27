package org.mage.test.cards.cic;

import mage.abilities.keyword.TrampleAbility;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedCabarettiCharmTest extends CardTestPlayerBase {

    private void addCharmAndMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");
        addCard(Zone.HAND, playerA, "Cabaretti Charm");
    }

    @Test
    public void damageEqualsCreaturesYouControl() {
        setStrictChooseMode(true);
        addCharmAndMana();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cabaretti Charm", "Hill Giant");
        setModeChoice(playerA, "1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Hill Giant", 0);
        assertGraveyardCount(playerB, "Hill Giant", 1);
        assertGraveyardCount(playerA, "Cabaretti Charm", 1);
    }

    @Test
    public void damageWithOneCreatureLeavesSurvivor() {
        setStrictChooseMode(true);
        addCharmAndMana();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cabaretti Charm", "Hill Giant");
        setModeChoice(playerA, "1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Hill Giant", 1);
        assertDamageReceived(playerB, "Hill Giant", 1);
        assertGraveyardCount(playerA, "Cabaretti Charm", 1);
    }

    @Test
    public void opponentsCreaturesDoNotCount() {
        setStrictChooseMode(true);
        addCharmAndMana();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears", 2);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cabaretti Charm", "Hill Giant");
        setModeChoice(playerA, "1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Hill Giant", 1);
        assertDamageReceived(playerB, "Hill Giant", 1);
        assertPermanentCount(playerB, "Grizzly Bears", 2);
    }

    @Test
    public void damagesPlaneswalker() {
        setStrictChooseMode(true);
        addCharmAndMana();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Llanowar Elves", 2);
        addCard(Zone.BATTLEFIELD, playerB, "Jace Beleren");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cabaretti Charm", "Jace Beleren");
        setModeChoice(playerA, "1");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerB, "Jace Beleren", 0);
        assertGraveyardCount(playerB, "Jace Beleren", 1);
    }

    @Test
    public void creaturesGetBoostAndTrample() {
        setStrictChooseMode(true);
        addCharmAndMana();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cabaretti Charm");
        setModeChoice(playerA, "2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 3, 3);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), true);
        assertPowerToughness(playerB, "Grizzly Bears", 2, 2);
        assertAbility(playerB, "Grizzly Bears", TrampleAbility.getInstance(), false);
    }

    @Test
    public void boostEndsAtEndOfTurn() {
        setStrictChooseMode(true);
        addCharmAndMana();
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cabaretti Charm");
        setModeChoice(playerA, "2");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPT("boosted on turn 1", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "Grizzly Bears", 3, 3);

        setStopAt(2, PhaseStep.PRECOMBAT_MAIN);
        execute();

        assertPowerToughness(playerA, "Grizzly Bears", 2, 2);
        assertAbility(playerA, "Grizzly Bears", TrampleAbility.getInstance(), false);
    }

    @Test
    public void createsTwoCitizens() {
        setStrictChooseMode(true);
        addCharmAndMana();

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cabaretti Charm");
        setModeChoice(playerA, "3");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Citizen Token", 2);
        assertPowerToughness(playerA, "Citizen Token", 1, 1);
        assertGraveyardCount(playerA, "Cabaretti Charm", 1);
    }
}
