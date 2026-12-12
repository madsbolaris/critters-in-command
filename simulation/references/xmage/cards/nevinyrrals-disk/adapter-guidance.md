# Nevinyrral's Disk: enters tapped; {1}, {T}: Destroy all artifacts, creatures, and enchantments.

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedNevinyrralsDiskTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, `execute()`,
and asserts unchanged life `assertLife(playerA, 20)` / `assertLife(playerB, 20)`.
Turn order: A turn 1, B turn 2, A turn 3. Use player-specific
`waitStackResolved(turn, step, player)`. Never move, tap, untap, destroy, or edit
permanents, mana, or the stack directly after setup.

## Card facts (pinned source)

Nevinyrral's Disk is a {4} noncreature artifact with:
- `EntersBattlefieldTappedAbility` (a replacement: it enters tapped, no trigger,
  no choice);
- ONE activated (non-mana) ability: costs `{1}` (generic) and `{T}`, no target,
  `DestroyAllEffect(filter, false)` where the filter is artifact OR creature OR
  enchantment permanents of ANY controller. The `false` means regeneration is
  ALLOWED. It uses the stack. The Disk is an artifact, so it destroys itself.
  Lands and planeswalkers are not in the filter; indestructible permanents survive.

Activate with the exact prefix `"{1}, {T}:"` and use the same prefix in
`checkPlayableAbility("description", turn, step, playerX, "{1}, {T}:", false)`.

## Timing pitfall: the Disk is tapped when it arrives

A Disk placed with `addCard(Zone.BATTLEFIELD, ...)` is put onto the battlefield
with replacement effects during game setup, so do NOT assume or assert its
turn-1 tap state in activation tests. A's turn-3 untap step untaps it.
Therefore every activation test activates on turn 3:

```java
activateManaAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1);
activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}:");
waitStackResolved(3, PhaseStep.PRECOMBAT_MAIN, playerA);
setStopAt(3, PhaseStep.BEGIN_COMBAT);
```

Pre-produce the {1} from a Mountain as above: Sol Ring or other mana artifacts
on the board would otherwise be eligible for auto-payment. A draws a card on
turn 3; never assert A's total hand count in turn-3 tests. B takes no actions
on turn 2 unless stated.

## Methods

1. `castDiskEntersTappedAndUntapsNormally`: A has 5 Mountains, Disk in hand.
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Nevinyrral's Disk")`, resolve.
   `checkPermanentTapped("entered tapped", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Nevinyrral's Disk", true, 1)`
   and, with the 5th Mountain untapped,
   `checkPlayableAbility("tapped on entry", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, "{1}, {T}:", false)`.
   On turn 3 check it is untapped
   (`checkPermanentTapped(..., 3, PhaseStep.PRECOMBAT_MAIN, playerA, "Nevinyrral's Disk", false, 1)`)
   and `checkPlayableAbility(..., 3, PhaseStep.PRECOMBAT_MAIN, playerA, "{1}, {T}:", true)`.
   Do not activate. Stop at turn 3 BEGIN_COMBAT; Disk on battlefield.
2. `destroysAllArtifactsCreaturesAndEnchantments`: A battlefield: Disk, Mountain,
   Grizzly Bears, Sol Ring, Glorious Anthem, Bonesplitter (unattached). B
   battlefield: Hill Giant, Crusade (enchantment), and an Island (no
   indestructible permanents in this test). Activate on turn 3 as above. Assert each in its owner's
   graveyard (`assertGraveyardCount(playerA, "Grizzly Bears", 1)`, Sol Ring,
   Glorious Anthem, Bonesplitter, `Nevinyrral's Disk`; `assertGraveyardCount(playerB, "Hill Giant", 1)`,
   Crusade) and `assertPermanentCount` 0 for each; Mountain and Island remain.
3. `landsPlaneswalkersAndIndestructibleSurvive`: A battlefield: Disk, Mountain,
   Darksteel Myr (indestructible artifact creature). B battlefield: Ajani
   Goldmane (planeswalker), Island. Activate on turn 3. Assert Darksteel Myr,
   Ajani Goldmane, Mountain, Island still on the battlefield; Disk in A's
   graveyard.
4. `regenerationShieldSavesCreature`: A battlefield: Disk, Mountain, Grizzly
   Bears. B battlefield: Drudge Skeletons and a Swamp. On turn 3 B activates the
   shield in A's upkeep:
   `activateAbility(3, PhaseStep.UPKEEP, playerB, "{B}: Regenerate");`
   `waitStackResolved(3, PhaseStep.UPKEEP, playerB);`
   then A activates the Disk in PRECOMBAT_MAIN as above. Assert Drudge Skeletons
   still on B's battlefield and TAPPED (`assertTapped("Drudge Skeletons", true)`),
   not in B's graveyard; Grizzly Bears and Disk in A's graveyard.
5. `diskCannotActivateWithoutMana`: A has Disk and Grizzly Bears, NO mana source.
   On turn 3 check `"{1}, {T}:"` unplayable. Bears and Disk remain on battlefield.
6. `opponentCannotActivateYourDisk`: A has Disk and Grizzly Bears; B has two
   Mountains. On turn 3 PRECOMBAT_MAIN check `playerB` cannot play `"{1}, {T}:"`.
   Disk and Bears remain on battlefield.
7. `pithingNeedleStopsDisk`: A has Disk, Grizzly Bears, 3 Mountains, Pithing
   Needle in hand. Turn 1: `activateManaAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}: Add {R}", 1)`,
   `setChoice(playerA, "Nevinyrral's Disk")`,
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pithing Needle")`,
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. Turn 3: with
   untapped Mountains and an untapped Disk check `"{1}, {T}:"` unplayable for
   playerA. Needle, Disk, and Bears all remain on the battlefield.
