package org.mage.test.cards.cic;

import mage.constants.CardType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.SuperType;
import mage.constants.Zone;
import mage.game.permanent.Permanent;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

import java.util.UUID;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;

public class CicGeneratedTaigaTest extends CardTestPlayerBase {

    private void setupTaiga() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Taiga");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private Permanent taiga() {
        Permanent permanent = currentGame.getBattlefield()
                .getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> p.getName().equals("Taiga"))
                .findFirst().orElse(null);
        assertNotNull(permanent);
        assertEquals(playerA.getId(), permanent.getControllerId());
        return permanent;
    }

    private void assertPool(UUID player, int green, int red) {
        assertEquals(green, currentGame.getPlayer(player).getManaPool().getGreen());
        assertEquals(red, currentGame.getPlayer(player).getManaPool().getRed());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getWhite());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlue());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlack());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getColorless());
    }

    private void assertLives() {
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tapProducesExactlyOneGreen() {
        setupTaiga();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tapProducesExactlyOneRed() {
        setupTaiga();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 0, 1);
        assertLives();
    }

    @Test
    public void oneActivationPreventsOtherUntilUntapped() {
        setupTaiga();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        checkPlayableAbility("Tapped Taiga cannot produce more green", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", false);
        checkPlayableAbility("Tapped Taiga cannot produce red either", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", false);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void untapAllowsSwitchingManaColor() {
        setupTaiga();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Taiga");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Island", true);
        assertLives();
    }

    @Test
    public void opponentCannotActivateYourTaiga() {
        setupTaiga();
        checkPlayableAbility("Opponent cannot activate Taiga's green ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {G}", false);
        checkPlayableAbility("Opponent cannot activate Taiga's red ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}", false);
        execute();
        assertFalse(taiga().isTapped());
        assertPool(playerA.getId(), 0, 0);
        assertPool(playerB.getId(), 0, 0);
        assertLives();
    }

    @Test
    public void pithingNeedleDoesNotStopEitherManaAbility() {
        setupTaiga();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Taiga");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Taiga");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertLives();
    }

    @Test
    public void newlyPlayedTaigaEntersUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Taiga");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Taiga");
        checkPlayableAbility("Newly played Taiga is untapped and can produce green", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {G}", true);
        checkPlayableAbility("Newly played Taiga can also produce red", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {R}", true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, "Taiga", 0);
        assertPermanentCount(playerA, "Taiga", 1);
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void taigaHasBothLandTypesAndIsNotBasic() {
        setupTaiga();
        execute();
        Permanent permanent = taiga();
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.FOREST));
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.MOUNTAIN));
        assertTrue(permanent.getCardType(currentGame).contains(CardType.LAND));
        assertFalse(permanent.getCardType(currentGame).contains(CardType.CREATURE));
        assertFalse(permanent.getSuperType().contains(SuperType.BASIC));
        assertFalse(permanent.isTapped());
        assertLives();
    }
}
