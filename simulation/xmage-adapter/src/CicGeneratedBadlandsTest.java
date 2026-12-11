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

public class CicGeneratedBadlandsTest extends CardTestPlayerBase {

    private void setupBadlands() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Badlands");
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        setStopAt(1, PhaseStep.END_TURN);
    }

    private Permanent taiga() {
        Permanent permanent = currentGame.getBattlefield()
                .getAllActivePermanents(playerA.getId()).stream()
                .filter(p -> p.getName().equals("Badlands"))
                .findFirst().orElse(null);
        assertNotNull(permanent);
        assertEquals(playerA.getId(), permanent.getControllerId());
        return permanent;
    }

    private void assertPool(UUID player, int black, int red) {
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getWhite());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getBlue());
        assertEquals(black, currentGame.getPlayer(player).getManaPool().getBlack());
        assertEquals(red, currentGame.getPlayer(player).getManaPool().getRed());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getGreen());
        assertEquals(0, currentGame.getPlayer(player).getManaPool().getColorless());
    }

    private void assertLives() {
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void tapProducesExactlyOneBlack() {
        setupBadlands();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void tapProducesExactlyOneRed() {
        setupBadlands();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 0, 1);
        assertLives();
    }

    @Test
    public void oneActivationPreventsOtherUntilUntapped() {
        setupBadlands();
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        checkPlayableAbility("Tapped Badlands cannot produce more black", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {B}", false);
        checkPlayableAbility("Tapped Badlands cannot produce red either", 1,
                PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {R}", false);
        execute();
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void untapAllowsSwitchingManaColor() {
        setupBadlands();
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Badlands");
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
    public void opponentCannotActivateYourBadlands() {
        setupBadlands();
        checkPlayableAbility("Opponent cannot activate Badlands's black ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {B}", false);
        checkPlayableAbility("Opponent cannot activate Badlands's red ability", 1,
                PhaseStep.PRECOMBAT_MAIN, playerB, "{T}: Add {R}", false);
        execute();
        assertFalse(taiga().isTapped());
        assertPool(playerA.getId(), 0, 0);
        assertPool(playerB.getId(), 0, 0);
        assertLives();
    }

    @Test
    public void pithingNeedleDoesNotStopEitherManaAbility() {
        setupBadlands();
        addCard(Zone.BATTLEFIELD, playerA, "Island");
        addCard(Zone.BATTLEFIELD, playerB, "Island");
        addCard(Zone.HAND, playerA, "Pithing Needle");
        addCard(Zone.HAND, playerB, "Twiddle");
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {U}", 1);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        setChoice(playerA, "Badlands");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        castSpell(1, PhaseStep.BEGIN_COMBAT, playerB, "Twiddle", "Badlands");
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
    public void newlyPlayedBadlandsEntersUntapped() {
        setStrictChooseMode(true);
        addCard(Zone.BATTLEFIELD, playerA, "Upwelling");
        addCard(Zone.HAND, playerA, "Badlands");
        playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Badlands");
        checkPlayableAbility("Newly played Badlands is untapped and can produce black", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {B}", true);
        checkPlayableAbility("Newly played Badlands can also produce red", 1,
                PhaseStep.BEGIN_COMBAT, playerA, "{T}: Add {R}", true);
        activateManaAbility(1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{T}: Add {B}", 1);
        setStopAt(1, PhaseStep.END_TURN);
        execute();
        assertHandCount(playerA, "Badlands", 0);
        assertPermanentCount(playerA, "Badlands", 1);
        assertTrue(taiga().isTapped());
        assertPool(playerA.getId(), 1, 0);
        assertLives();
    }

    @Test
    public void badlandsHasBothLandTypesAndIsNotBasic() {
        setupBadlands();
        execute();
        Permanent permanent = taiga();
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.SWAMP));
        assertTrue(permanent.getSubtype(currentGame).contains(SubType.MOUNTAIN));
        assertTrue(permanent.getCardType(currentGame).contains(CardType.LAND));
        assertFalse(permanent.getCardType(currentGame).contains(CardType.CREATURE));
        assertFalse(permanent.getSuperType().contains(SuperType.BASIC));
        assertFalse(permanent.isTapped());
        assertLives();
    }
}
