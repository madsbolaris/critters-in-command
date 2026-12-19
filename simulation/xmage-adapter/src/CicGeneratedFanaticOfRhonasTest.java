package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import mage.game.permanent.PermanentToken;
import org.junit.Assert;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedFanaticOfRhonasTest extends CardTestPlayerBase {

    private static final String FANATIC = "Fanatic of Rhonas";
    private static final String BEARS = "Grizzly Bears";
    private static final String BALOTH = "Ravenous Baloth";
    private static final String GIANT = "Hill Giant";
    private static final String FOREST = "Forest";
    private static final String WASTES = "Wastes";
    private static final String FEROCIOUS = "<i>Ferocious</i> &mdash; {T}: Add {G}{G}{G}{G}";

    @Test
    public void tapsForGreen() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, FANATIC);
        addCard(Zone.BATTLEFIELD, playerA, WASTES, 1);
        addCard(Zone.HAND, playerA, BEARS);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BEARS);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BEARS, 1);
        assertTapped(FANATIC, true);
        assertTapped(WASTES, true);
    }

    @Test
    public void ferociousAddsFourGreen() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, FANATIC);
        addCard(Zone.BATTLEFIELD, playerA, BALOTH);
        addCard(Zone.HAND, playerA, BALOTH);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, FEROCIOUS);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, BALOTH);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BALOTH, 2);
        assertTapped(FANATIC, true);
    }

    @Test
    public void ferociousNeedsYourPowerFourCreature() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.BATTLEFIELD, playerA, FANATIC);
        addCard(Zone.BATTLEFIELD, playerA, GIANT);
        addCard(Zone.BATTLEFIELD, playerB, BALOTH);
        addCard(Zone.HAND, playerA, BALOTH);

        checkPlayableAbility("no ferocious", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + BALOTH, false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertHandCount(playerA, BALOTH, 1);
        assertTapped(FANATIC, false);
    }

    @Test
    public void eternalizeCreatesA44BlackZombieCopy() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.GRAVEYARD, playerA, FANATIC);
        addCard(Zone.BATTLEFIELD, playerA, FOREST, 2);
        addCard(Zone.BATTLEFIELD, playerA, WASTES, 2);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, FANATIC, 1);
        assertPowerToughness(playerA, FANATIC, 4, 4);
        assertExileCount(playerA, FANATIC, 1);
        assertGraveyardCount(playerA, FANATIC, 0);
        assertTappedCount(FOREST, true, 2);
        assertTappedCount(WASTES, true, 2);

        Permanent token = getPermanent(FANATIC, playerA);
        Assert.assertNotNull("eternalized token must exist", token);
        Assert.assertTrue("must be a token", token instanceof PermanentToken);
        Assert.assertTrue("token must be black", token.getColor(currentGame).isBlack());
        Assert.assertFalse("token must not be green", token.getColor(currentGame).isGreen());
        Assert.assertTrue("token must be a Snake", token.hasSubtype(SubType.SNAKE, currentGame));
        Assert.assertTrue("token must be a Druid", token.hasSubtype(SubType.DRUID, currentGame));
        Assert.assertTrue("token must be a Zombie", token.hasSubtype(SubType.ZOMBIE, currentGame));
        Assert.assertEquals("token must have no mana cost", 0, token.getManaValue());
    }

    @Test
    public void eternalizeNeedsTwoGreen() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.GRAVEYARD, playerA, FANATIC);
        addCard(Zone.BATTLEFIELD, playerA, FOREST, 1);
        addCard(Zone.BATTLEFIELD, playerA, WASTES, 3);

        checkPlayableAbility("one green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize", false);

        setStopAt(1, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, FANATIC, 1);
        assertPermanentCount(playerA, FANATIC, 0);
    }

    @Test
    public void eternalizeOnlyAsASorcery() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.GRAVEYARD, playerA, FANATIC);
        addCard(Zone.BATTLEFIELD, playerA, FOREST, 2);
        addCard(Zone.BATTLEFIELD, playerA, WASTES, 2);

        checkPlayableAbility("upkeep", 1, PhaseStep.UPKEEP, playerA, "Eternalize", false);
        checkPlayableAbility("main", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize", true);
        checkPlayableAbility("opponent's turn", 2, PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize", false);

        setStopAt(2, PhaseStep.END_TURN);
        execute();

        assertGraveyardCount(playerA, FANATIC, 1);
    }

    @Test
    public void eternalizedTokenEnablesFerocious() {
        setStrictChooseMode(true);
        skipInitShuffling();
        addCard(Zone.GRAVEYARD, playerA, FANATIC);
        addCard(Zone.BATTLEFIELD, playerA, FOREST, 2);
        addCard(Zone.BATTLEFIELD, playerA, WASTES, 2);
        addCard(Zone.HAND, playerA, BALOTH);

        activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Eternalize");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, FEROCIOUS);
        castSpell(3, PhaseStep.PRECOMBAT_MAIN, playerA, BALOTH);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);

        setStopAt(3, PhaseStep.END_TURN);
        execute();

        assertPermanentCount(playerA, BALOTH, 1);
        assertTapped(FANATIC, true);
        assertTappedCount(FOREST, false, 2);
        assertTappedCount(WASTES, false, 2);
    }
}
