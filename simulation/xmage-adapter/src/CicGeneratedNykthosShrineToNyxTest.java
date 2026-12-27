package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedNykthosShrineToNyxTest extends CardTestPlayerBase {

    private static final String NYKTHOS = "Nykthos, Shrine to Nyx";
    private static final String MOUNTAIN = "Mountain";
    private static final String BEARS = "Grizzly Bears";
    private static final String BALOTH = "Leatherback Baloth";
    private static final String GOBLIN = "Goblin Guide";
    private static final String NYKTHOS_ABILITY = "{2}, {T}: Choose a color";

    private void activateNykthosWithMountains(String color) {
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, NYKTHOS_ABILITY);
        setChoice(playerA, color);
    }

    @Test
    public void colorlessAbilityAddsColorless() {
        addCard(Zone.BATTLEFIELD, playerA, NYKTHOS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}");
        checkManaPool("colorless", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "C", 1);
        checkManaPool("no red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(NYKTHOS, true, 1);
        assertTappedCount(MOUNTAIN, false, 2);
    }

    @Test
    public void devotionToGreen() {
        addCard(Zone.BATTLEFIELD, playerA, NYKTHOS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, BALOTH);

        setStrictChooseMode(true);

        activateNykthosWithMountains("Green");
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 4);
        checkManaPool("red paid", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(NYKTHOS, true, 1);
        assertTappedCount(MOUNTAIN, true, 2);
    }

    @Test
    public void devotionToRed() {
        addCard(Zone.BATTLEFIELD, playerA, NYKTHOS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, GOBLIN);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);

        setStrictChooseMode(true);

        activateNykthosWithMountains("Red");
        checkManaPool("red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 1);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(NYKTHOS, true, 1);
        assertTappedCount(MOUNTAIN, true, 2);
    }

    @Test
    public void devotionZeroAddsNothing() {
        addCard(Zone.BATTLEFIELD, playerA, NYKTHOS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);

        setStrictChooseMode(true);

        activateNykthosWithMountains("Blue");
        checkManaPool("no blue", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "U", 0);
        checkManaPool("no green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);
        checkManaPool("no red", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "R", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(NYKTHOS, true, 1);
        assertTappedCount(MOUNTAIN, true, 2);
    }

    @Test
    public void opponentsPermanentsDontCount() {
        addCard(Zone.BATTLEFIELD, playerA, NYKTHOS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerB, BALOTH);

        setStrictChooseMode(true);

        activateNykthosWithMountains("Green");
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerB, BALOTH, 1);
        assertTappedCount(NYKTHOS, true, 1);
    }

    @Test
    public void cardsInHandDontCount() {
        addCard(Zone.BATTLEFIELD, playerA, NYKTHOS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 2);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.HAND, playerA, BALOTH);

        setStrictChooseMode(true);

        activateNykthosWithMountains("Green");
        checkManaPool("green", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 1);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertHandCount(playerA, BALOTH, 1);
        assertPermanentCount(playerA, BALOTH, 0);
        assertTappedCount(NYKTHOS, true, 1);
    }

    @Test
    public void cannotActivateWithoutTwoMana() {
        // XMage lists mana abilities as playable without checking their mana cost, so the
        // {2} cost is observed through XMage's available-mana calculation instead: with
        // devotion to green 4 (Grizzly Bears + Leatherback Baloth), a payable Nykthos would
        // make the {G}{G}{G} Baloth in hand castable. With only one Mountain as other mana,
        // the {2} cannot be paid, so the only mana is {R} + Nykthos's {C} and the cast is
        // not playable.
        addCard(Zone.BATTLEFIELD, playerA, NYKTHOS);
        addCard(Zone.BATTLEFIELD, playerA, MOUNTAIN, 1);
        addCard(Zone.BATTLEFIELD, playerA, BEARS);
        addCard(Zone.BATTLEFIELD, playerA, BALOTH);
        addCard(Zone.HAND, playerA, BALOTH);

        setStrictChooseMode(true);

        checkPlayableAbility("baloth not castable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast " + BALOTH, false);
        checkPlayableAbility("colorless still playable", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {C}", true);
        checkManaPool("pool empty", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "G", 0);

        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();

        assertTappedCount(NYKTHOS, false, 1);
        assertTappedCount(MOUNTAIN, false, 1);
        assertHandCount(playerA, BALOTH, 1);
        assertPermanentCount(playerA, BALOTH, 1);
    }
}
