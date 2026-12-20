package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedTradingPostTest extends CardTestPlayerBase {

    private static final String DISCARD = "{1}, {T}, Discard a card";
    private static final String PAY_LIFE = "{1}, {T}, Pay 1 life";
    private static final String SAC_CREATURE = "{1}, {T}, Sacrifice a creature";
    private static final String SAC_ARTIFACT = "{1}, {T}, Sacrifice an artifact";

    @Test
    public void discardGainsFourLife() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, DISCARD);
        setChoice(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 24);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, 0);
        assertTappedCount("Trading Post", true, 1);
    }

    @Test
    public void discardUnavailableWithEmptyHand() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");

        checkPlayableAbility("discard not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Discard", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 20);
        assertHandCount(playerA, 0);
        assertTappedCount("Trading Post", false, 1);
    }

    @Test
    public void payLifeCreatesGoat() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PAY_LIFE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "Goat Token", 1);
    }

    @Test
    public void goatTokenCharacteristics() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PAY_LIFE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Goat Token", 1);
        assertPowerToughness(playerA, "Goat Token", 0, 1);
        assertType("Goat Token", CardType.CREATURE, true);
        assertType("Goat Token", CardType.ARTIFACT, false);
        assertType("Goat Token", CardType.ENCHANTMENT, false);
        assertColor(playerA, "Goat Token", "W", true);
        assertColor(playerA, "Goat Token", "U", false);
        assertColor(playerA, "Goat Token", "B", false);
        assertColor(playerA, "Goat Token", "R", false);
        assertColor(playerA, "Goat Token", "G", false);

        Permanent goat = getPermanent("Goat Token", playerA);
        Assert.assertNotNull("Goat Token must exist", goat);
        Assert.assertTrue("Goat Token must be a token", goat.isToken());
        Assert.assertTrue("Goat Token must have subtype Goat", goat.getSubtype().contains(SubType.GOAT));
    }

    @Test
    public void sacrificeCreatureReturnsArtifact() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, playerA, "Sol Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SAC_CREATURE);
        addTarget(playerA, "Sol Ring");
        setChoice(playerA, "Grizzly Bears");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Sol Ring", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
    }

    @Test
    public void returnUnavailableWithoutArtifactCard() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.GRAVEYARD, playerA, "Grizzly Bears");

        checkPlayableAbility("return not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice a creature", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertTappedCount("Trading Post", false, 1);
    }

    @Test
    public void returnUnavailableWithoutCreature() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.GRAVEYARD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerB, "Grizzly Bears");

        checkPlayableAbility("return not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice a creature", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Sol Ring", 1);
        assertTappedCount("Trading Post", false, 1);
    }

    @Test
    public void sacrificeCreatureChoiceIsHonored() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Memnite");
        addCard(Zone.GRAVEYARD, playerA, "Sol Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SAC_CREATURE);
        addTarget(playerA, "Sol Ring");
        setChoice(playerA, "Memnite");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Memnite", 1);
        assertPermanentCount(playerA, "Memnite", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertHandCount(playerA, "Sol Ring", 1);
    }

    @Test
    public void sacrificeArtifactDrawsCard() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter");
        addCard(Zone.LIBRARY, playerA, "Island", 3);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SAC_ARTIFACT);
        setChoice(playerA, "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Ornithopter", 1);
        assertPermanentCount(playerA, "Ornithopter", 0);
        assertHandCount(playerA, 1);
        assertPermanentCount(playerA, "Trading Post", 1);
    }

    @Test
    public void sacrificeArtifactCanSacrificeItself() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.LIBRARY, playerA, "Island", 3);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SAC_ARTIFACT);
        setChoice(playerA, "Trading Post");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, "Trading Post", 1);
        assertPermanentCount(playerA, "Trading Post", 0);
        assertHandCount(playerA, 1);
    }

    @Test
    public void sacrificeArtifactIgnoresOpponentArtifacts() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerA, "Ornithopter");
        addCard(Zone.BATTLEFIELD, playerB, "Sol Ring");

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, SAC_ARTIFACT);
        setChoice(playerA, "Ornithopter");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerB, "Sol Ring", 1);
        assertGraveyardCount(playerB, "Sol Ring", 0);
        assertGraveyardCount(playerA, "Ornithopter", 1);
        assertPermanentCount(playerA, "Trading Post", 1);
        assertHandCount(playerA, 1);
    }

    @Test
    public void unavailableWithoutMana() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.HAND, playerA, "Grizzly Bears");

        checkPlayableAbility("discard not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Discard", false);
        checkPlayableAbility("pay life not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Pay 1 life", false);
        checkPlayableAbility("sac creature not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice a creature", false);
        checkPlayableAbility("sac artifact not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Sacrifice an artifact", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 20);
        assertPermanentCount(playerA, "Trading Post", 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertTappedCount("Trading Post", false, 1);
    }

    @Test
    public void tapCostAllowsOneActivationPerTurn() {
        addCard(Zone.BATTLEFIELD, playerA, "Trading Post");
        addCard(Zone.BATTLEFIELD, playerA, "Island", 2);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, PAY_LIFE);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPlayableAbility("second pay life not playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}, Pay 1 life", false);

        setStrictChooseMode(true);
        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertLife(playerA, 19);
        assertPermanentCount(playerA, "Goat Token", 1);
        assertTappedCount("Trading Post", true, 1);
    }
}
