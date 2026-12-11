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

public class CicGeneratedBayouTest extends CardTestPlayerBase {

    private void setupBayou() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Bayou");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private Permanent taiga() {
        Permanent permanent = currentGame.getBattlefield()
                .getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> p.getName().equals("Bayou"))
                .findFirst().orElse(null);
        assertNotNull(permanent);
        assertEquals(playerA.getId(), permanent.getControllerId());
        return permanent;
    }

    private void assertPool(UUID player, int black, int green) {
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getWhite());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlue());
        assertEquals(black, currentGame.getPlayer(player).getManaPool().getBlack());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getRed());
        assertEquals(green, currentGame.getPlayer(player).getManaPool().getGreen());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getColorless());
    }

    private void assertLives() {
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tapProducesExactlyOneBlack() {
        setupBayou();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tapProducesExactlyOneGreen() {
        setupBayou();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 0, 1);
        assertLives();
    }

    @Test
    public void oneActivationPreventsOtherUntilUntapped() {
        setupBayou();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        checkPlayableAbility("Tapped Bayou cannot produce more black", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {B}", false);
        checkPlayableAbility("Tapped Bayou cannot produce green either", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", false);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void untapAllowsSwitchingManaColor() {
        setupBayou();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Bayou");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertTapped("Island", true);
        assertLives();
    }

    @Test
    public void opponentCannotActivateYourBayou() {
        setupBayou();
        checkPlayableAbility("Opponent cannot activate Bayou's black ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {B}", false);
        checkPlayableAbility("Opponent cannot activate Bayou's green ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {G}", false);
        execute();
        assertFalse(taiga().isTapped());
        assertPool(playerA.getId(), 0, 0);
        assertPool(playerB.getId(), 0, 0);
        assertLives();
    }

    @Test
    public void pithingNeedleDoesNotStopEitherManaAbility() {
        setupBayou();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Bayou");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Bayou");
        setChoice(playerB, true);
        waitStackResolved(1, PhaseStep.BEGIN_COMBAT, playerB);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {G}", 1);
        execute();
        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 1);
        assertPool(playerB.getId(), 0, 0);
        assertGraveyardCount(playerB, "Twiddle", 1);
        assertLives();
    }

    @Test
    public void newlyPlayedBayouEntersUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Bayou");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Bayou");
        checkPlayableAbility("Newly played Bayou is untapped and can produce black", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {B}", true);
        checkPlayableAbility("Newly played Bayou can also produce green", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {G}", true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, "Bayou", 0);
        assertPermanentCount(playerA, "Bayou", 1);
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void bayouHasBothLandTypesAndIsNotBasic() {
        setupBayou();
        execute();
        Permanent permanent = taiga();
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.SWAMP));
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.FOREST));
        assertTrue(permanent.getCardType(currentGame).contains(CardType.LAND));
        assertFalse(permanent.getCardType(currentGame).contains(CardType.CREATURE));
        assertFalse(permanent.getSuperType().contains(SuperType.BASIC));
        assertFalse(permanent.isTapped());
        assertLives();
    }
}
