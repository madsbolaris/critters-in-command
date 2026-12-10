package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedThranDynamoTest extends CardTestPlayerBase {

    private static final String DYNAMO_ABILITY = "{T}: Add {C}{C}{C}";

    @Test
    public void tapProducesExactlyThreeColorless() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Thran Dynamo");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DYNAMO_ABILITY);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTapped("Thran Dynamo", true);
        assertManaPool(playerA, ManaType.COLORLESS, 3);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void tappedDynamoCannotActivateAgain() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Thran Dynamo");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DYNAMO_ABILITY);
        checkPlayableAbility("A tapped Dynamo cannot activate again", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, DYNAMO_ABILITY, false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTapped("Thran Dynamo", true);
        assertManaPool(playerA, ManaType.COLORLESS, 3);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void untapAllowsSecondManaActivation() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Thran Dynamo");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DYNAMO_ABILITY);
        setChoice(playerB, true);
        addTarget(playerB, "Thran Dynamo");
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle");
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, DYNAMO_ABILITY);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertTapped("Thran Dynamo", true);
        assertManaPool(playerA, ManaType.COLORLESS, 6);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void opponentCannotActivateYourDynamo() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Thran Dynamo");

        checkPlayableAbility("An opponent cannot activate another player's Dynamo", 1, PhaseStep.POSTCOMBAT_MAIN, playerB, DYNAMO_ABILITY, false);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertPermanentCount(playerB, "Thran Dynamo", 0);
    }

    @Test
    public void pithingNeedleDoesNotStopMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Thran Dynamo");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}");
        setChoice(playerA, "Thran Dynamo");
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DYNAMO_ABILITY);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTapped("Thran Dynamo", true);
        assertManaPool(playerA, ManaType.COLORLESS, 3);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
    }

    @Test
    public void newlyCastDynamoCanProduceMana() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.HAND, playerA, "Thran Dynamo");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Thran Dynamo");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DYNAMO_ABILITY);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, "Thran Dynamo", 1);
        assertType("Thran Dynamo", CardType.ARTIFACT, true);
        assertType("Thran Dynamo", CardType.CREATURE, false);
        assertTapped("Thran Dynamo", true);
        assertTapped("Mountain", true);
        assertPermanentCount(playerA, "Mountain", 4);
        assertManaPool(playerA, ManaType.COLORLESS, 3);
        assertManaPool(playerA, ManaType.WHITE, 0);
        assertManaPool(playerA, ManaType.BLUE, 0);
        assertManaPool(playerA, ManaType.BLACK, 0);
        assertManaPool(playerA, ManaType.RED, 0);
        assertManaPool(playerA, ManaType.GREEN, 0);
        assertLife(playerA, 20);
    }
}
