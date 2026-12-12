package org.mage.test.cards.cic;

import mage.ObjectColor;
import mage.abilities.keyword.HasteAbility;
import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedHammerOfPurphorosTest extends CardTestPlayerBase {

    private static final String HAMMER = "Hammer of Purphoros";
    private static final String BEARS = "Grizzly Bears";
    private static final String SHATTER = "Shatter";
    private static final String GOLEM = "Golem Token";
    private static final String GOLEM_ABILITY = "{2}{R}, {T}, Sacrifice a land";

    @Test
    public void creaturesYouControlHaveHaste() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, BEARS);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BEARS, 1);
        assertLife(playerB, 18);
        assertAbility(playerA, BEARS, HasteAbility.getInstance(), true);
    }

    @Test
    public void withoutHammerNoHaste() {
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 2);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, HAMMER, 0);
        assertPermanentCount(playerA, BEARS, 1);
        assertAbility(playerA, BEARS, HasteAbility.getInstance(), false);
    }

    @Test
    public void opponentCreaturesNoHaste() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerB, BEARS);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, HAMMER, 1);
        assertPermanentCount(playerB, BEARS, 1);
        assertAbility(playerB, BEARS, HasteAbility.getInstance(), false);
    }

    @Test
    public void hasteEndsWhenHammerLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, SHATTER);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, SHATTER, HAMMER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, HAMMER, 0);
        assertGraveyardCount(playerA, HAMMER, 1);
        assertPermanentCount(playerA, BEARS, 1);
        assertAbility(playerA, BEARS, HasteAbility.getInstance(), false);
    }

    @Test
    public void golemTokenCharacteristics() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY);
        setChoice(playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GOLEM, 1);
        assertPowerToughness(playerA, GOLEM, 3, 3);
        assertType(GOLEM, CardType.CREATURE, true);
        assertType(GOLEM, CardType.ARTIFACT, true);
        assertType(GOLEM, CardType.ENCHANTMENT, true);
        assertSubtype(GOLEM, SubType.GOLEM);
        assertColor(playerA, GOLEM, ObjectColor.WHITE, false);
        assertColor(playerA, GOLEM, ObjectColor.BLUE, false);
        assertColor(playerA, GOLEM, ObjectColor.BLACK, false);
        assertColor(playerA, GOLEM, ObjectColor.RED, false);
        assertColor(playerA, GOLEM, ObjectColor.GREEN, false);
    }

    @Test
    public void golemSacrificesChosenLand() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY);
        setChoice(playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GOLEM, 1);
        assertPermanentCount(playerA, "Forest", 0);
        assertGraveyardCount(playerA, "Forest", 1);
        assertPermanentCount(playerA, "Plains", 1);
        assertPermanentCount(playerA, "Mountain", 3);
        assertGraveyardCount(playerA, "Plains", 0);
        assertGraveyardCount(playerA, "Mountain", 0);
    }

    @Test
    public void golemCanSacrificeTappedLand() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY);
        setChoice(playerA, "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Mountain", 2);
        assertGraveyardCount(playerA, "Mountain", 1);
        assertPermanentCount(playerA, GOLEM, 1);
    }

    @Test
    public void golemUnavailableWithoutRedMana() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Forest", 3);

        checkPlayableAbility("no red mana", 1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GOLEM, 0);
        assertPermanentCount(playerA, "Forest", 3);
    }

    @Test
    public void golemTapCostAllowsOneActivationPerTurn() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 6);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY);
        setChoice(playerA, "Mountain");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("second activation", 1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GOLEM, 1);
        assertPermanentCount(playerA, "Mountain", 5);
        assertTappedCount(HAMMER, true, 1);
    }

    @Test
    public void golemTokenHasHasteFromHammer() {
        addCard(Zone.BATTLEFIELD, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY);
        setChoice(playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        attack(1, playerA, GOLEM);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, GOLEM, 1);
        assertLife(playerB, 17);
        assertAbility(playerA, GOLEM, HasteAbility.getInstance(), true);
    }

    @Test
    public void hammerActivatesTurnItIsCast() {
        addCard(Zone.HAND, playerA, HAMMER);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 6);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, HAMMER);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, GOLEM_ABILITY);
        setChoice(playerA, "Forest");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, HAMMER, 1);
        assertPermanentCount(playerA, GOLEM, 1);
        assertGraveyardCount(playerA, "Forest", 1);
    }
}
