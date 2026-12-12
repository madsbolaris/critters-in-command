package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedBootleggersStashTest extends CardTestPlayerBase {

    private static final String STASH = "Bootleggers' Stash";
    private static final String ABILITY = "{T}: Create a Treasure token";
    private static final String TREASURE = "Treasure Token";

    @Test
    public void landTapCreatesTreasure() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.POSTCOMBAT_MAIN);
        execute();

        assertPermanentCount(playerA, TREASURE, 1);
        assertTapped("Forest", true);
    }

    @Test
    public void treasureSacrificesForAnyColor() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.HAND, playerA, "Lightning Bolt");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentCount("treasure exists", 1, PhaseStep.PRECOMBAT_MAIN, playerA, TREASURE, 1);
        runCode("treasure is colorless artifact with subtype Treasure", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
                (info, player, game) -> {
                    Permanent treasure = getPermanent(TREASURE, playerA);
                    Assert.assertNotNull("Treasure must exist", treasure);
                    Assert.assertTrue("Treasure must be an artifact", treasure.isArtifact(game));
                    Assert.assertTrue("Treasure must have subtype Treasure",
                            treasure.getSubtype(game).contains(SubType.TREASURE));
                    Assert.assertTrue("Treasure must be colorless", treasure.getColor(game).isColorless());
                    Assert.assertTrue("Treasure must be a token", treasure.isToken());
                });

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Lightning Bolt", playerB);
        setChoice(playerA, "Red");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerB, 17);
        assertPermanentCount(playerA, TREASURE, 0);
        assertGraveyardCount(playerA, "Lightning Bolt", 1);
    }

    @Test
    public void opponentLandsLackAbility() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.BATTLEFIELD, playerB, "Mountain");

        checkPlayableAbility("opponent land lacks ability", 2, PhaseStep.PRECOMBAT_MAIN, playerB, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, TREASURE, 0);
        assertPermanentCount(playerA, TREASURE, 0);
    }

    @Test
    public void stashItselfLacksAbility() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);

        checkPlayableAbility("stash lacks ability", 1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, TREASURE, 0);
        assertPermanentCount(playerA, STASH, 1);
    }

    @Test
    public void abilityEndsWhenStashLeaves() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 2);
        addCard(Zone.HAND, playerA, "Shatter");

        checkPlayableAbility("ability present before", 1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY, true);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shatter", STASH);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("ability gone after", 1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, STASH, 1);
        assertPermanentCount(playerA, STASH, 0);
        assertPermanentCount(playerA, TREASURE, 0);
    }

    @Test
    public void tapCostAllowsOneActivationPerLand() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("no second activation", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, ABILITY, false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, TREASURE, 1);
        assertTapped("Forest", true);
    }

    @Test
    public void twoLandsTwoTreasures() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerA, "Plains");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, TREASURE, 2);
        assertTapped("Forest", true);
        assertTapped("Plains", true);
    }

    @Test
    public void treasureCreatedIfStashLeavesInResponse() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.BATTLEFIELD, playerA, "Forest");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);
        addCard(Zone.HAND, playerB, "Shatter");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", STASH, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, STASH, 1);
        assertGraveyardCount(playerB, "Shatter", 1);
        assertPermanentCount(playerA, STASH, 0);
        assertPermanentCount(playerA, TREASURE, 1);
        assertTapped("Forest", true);
    }

    @Test
    public void landPlayedThisTurnCanActivate() {
        addCard(Zone.BATTLEFIELD, playerA, STASH);
        addCard(Zone.HAND, playerA, "Forest");

        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest");
        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, ABILITY);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, TREASURE, 1);
        assertTapped("Forest", true);
    }
}
