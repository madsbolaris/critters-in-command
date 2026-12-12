package org.mage.test.cards.cic;

import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.junit.Test;
import org.mage.test.serverside.base.CardTestPlayerBase;

public class CicGeneratedNevinyrralsDiskTest extends CardTestPlayerBase {

    private static final String DISK = "Nevinyrral's Disk";
    private static final String DISK_ABILITY = "{1}, {T}:";

    private void activateDiskOnTurnThree() {
        activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK_ABILITY);
        waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
    }

    @Test
    public void castDiskEntersTappedAndUntapsNormally() {
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 5);
        addCard(Zone.HAND, playerA, DISK);

        setStrictChooseMode(true);

        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, DISK);
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);
        checkPermanentTapped("entered tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, DISK, true, 1);
        checkPermanentTapped("fifth mountain untapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain", false, 1);
        checkPlayableAbility("tapped on entry", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, DISK_ABILITY, false);

        checkPermanentTapped("untapped on turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK, false, 1);
        checkPlayableAbility("playable on turn 3", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK_ABILITY, true);

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, DISK, 1);
        assertTappedCount(DISK, false, 1);
        assertGraveyardCount(playerA, DISK, 0);
        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void destroysAllArtifactsCreaturesAndEnchantments() {
        addCard(Zone.BATTLEFIELD, playerA, DISK);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Sol Ring");
        addCard(Zone.BATTLEFIELD, playerA, "Glorious Anthem");
        addCard(Zone.BATTLEFIELD, playerA, "Bonesplitter");
        addCard(Zone.BATTLEFIELD, playerB, "Hill Giant");
        addCard(Zone.BATTLEFIELD, playerB, "Crusade");
        addCard(Zone.BATTLEFIELD, playerB, "Island");

        setStrictChooseMode(true);

        checkPlayableAbility("disk playable", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK_ABILITY, true);
        activateDiskOnTurnThree();

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Sol Ring", 1);
        assertGraveyardCount(playerA, "Glorious Anthem", 1);
        assertGraveyardCount(playerA, "Bonesplitter", 1);
        assertGraveyardCount(playerA, DISK, 1);
        assertGraveyardCount(playerB, "Hill Giant", 1);
        assertGraveyardCount(playerB, "Crusade", 1);

        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerA, "Sol Ring", 0);
        assertPermanentCount(playerA, "Glorious Anthem", 0);
        assertPermanentCount(playerA, "Bonesplitter", 0);
        assertPermanentCount(playerA, DISK, 0);
        assertPermanentCount(playerB, "Hill Giant", 0);
        assertPermanentCount(playerB, "Crusade", 0);

        assertPermanentCount(playerA, "Mountain", 1);
        assertTappedCount("Mountain", true, 1);
        assertPermanentCount(playerB, "Island", 1);
        assertGraveyardCount(playerA, "Mountain", 0);
        assertGraveyardCount(playerB, "Island", 0);

        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void landsPlaneswalkersAndIndestructibleSurvive() {
        addCard(Zone.BATTLEFIELD, playerA, DISK);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Darksteel Myr");
        addCard(Zone.BATTLEFIELD, playerB, "Ajani Goldmane");
        addCard(Zone.BATTLEFIELD, playerB, "Island");

        setStrictChooseMode(true);

        activateDiskOnTurnThree();

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Darksteel Myr", 1);
        assertGraveyardCount(playerA, "Darksteel Myr", 0);
        assertPermanentCount(playerB, "Ajani Goldmane", 1);
        assertGraveyardCount(playerB, "Ajani Goldmane", 0);
        assertPermanentCount(playerA, "Mountain", 1);
        assertPermanentCount(playerB, "Island", 1);
        assertPermanentCount(playerA, DISK, 0);
        assertGraveyardCount(playerA, DISK, 1);

        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void regenerationShieldSavesCreature() {
        addCard(Zone.BATTLEFIELD, playerA, DISK);
        addCard(Zone.BATTLEFIELD, playerA, "Mountain");
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Drudge Skeletons");
        addCard(Zone.BATTLEFIELD, playerB, "Swamp");

        setStrictChooseMode(true);

        activateAbility(3, PhaseStep.UPKEEP, playerB, "{B}: Regenerate");
        waitStackResolved(3, PhaseStep.UPKEEP, playerB);
        checkPermanentTapped("skeletons untapped before disk", 3, PhaseStep.PRECOMBAT_MAIN, playerA, playerB, "Drudge Skeletons", false, 1);

        activateDiskOnTurnThree();

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerB, "Drudge Skeletons", 1);
        assertTappedCount("Drudge Skeletons", true, 1);
        assertGraveyardCount(playerB, "Drudge Skeletons", 0);
        assertPermanentCount(playerA, "Grizzly Bears", 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 1);
        assertPermanentCount(playerA, DISK, 0);
        assertGraveyardCount(playerA, DISK, 1);

        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void diskCannotActivateWithoutMana() {
        addCard(Zone.BATTLEFIELD, playerA, DISK);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");

        setStrictChooseMode(true);

        checkPermanentTapped("disk untapped", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK, false, 1);
        checkPlayableAbility("no mana for disk", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK_ABILITY, false);

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, DISK, 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, DISK, 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);

        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void opponentCannotActivateYourDisk() {
        addCard(Zone.BATTLEFIELD, playerA, DISK);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerB, "Mountain", 2);

        setStrictChooseMode(true);

        checkPermanentTapped("disk untapped", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK, false, 1);
        checkPlayableAbility("opponent cannot activate", 3, PhaseStep.PRECOMBAT_MAIN, playerB, DISK_ABILITY, false);

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, DISK, 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, DISK, 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);
        assertPermanentCount(playerB, "Mountain", 2);

        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }

    @Test
    public void pithingNeedleStopsDisk() {
        addCard(Zone.BATTLEFIELD, playerA, DISK);
        addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears");
        addCard(Zone.BATTLEFIELD, playerA, "Mountain", 3);
        addCard(Zone.HAND, playerA, "Pithing Needle");

        setStrictChooseMode(true);

        activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
        setChoice(playerA, DISK);
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle");
        waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA);

        checkPermanentTapped("disk untapped", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK, false, 1);
        checkPermanentTapped("mountains untapped", 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Mountain", false, 3);
        checkPlayableAbility("needle stops disk", 3, PhaseStep.PRECOMBAT_MAIN, playerA, DISK_ABILITY, false);

        setStopAt(3, PhaseStep.BEGIN_COMBAT);
        execute();

        assertPermanentCount(playerA, "Pithing Needle", 1);
        assertPermanentCount(playerA, DISK, 1);
        assertPermanentCount(playerA, "Grizzly Bears", 1);
        assertGraveyardCount(playerA, "Pithing Needle", 0);
        assertGraveyardCount(playerA, DISK, 0);
        assertGraveyardCount(playerA, "Grizzly Bears", 0);

        assertLife(playerA, 20);
        assertLife(playerB, 20);
    }
}
