# Crop Rotation: {G} instant. As an additional cost to cast this spell, sacrifice a land. Search your library for a land card, put that card onto the battlefield, then shuffle.

Use this exact header, JUnit 4, and all 3 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCropRotationTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. Every queued cast must be legal
(strict mode fails on an unused command); illegal sacrifices are covered
elsewhere, so do not attempt them.

Give A 1 Forest (for mana) on the battlefield and Crop Rotation in hand. Cast
it on turn 1 with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Crop
Rotation")`, then choose the sacrificed land with `setChoice(playerA,
"<land>")` and the searched card with `addTarget(playerA, "<card>")` (this
order is what XMage's own YasharnImplacableEarthTest uses). Stop with
`setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`.

## Methods

1. `sacrificesLandAndFetchesUntappedLand`: A also has a Plains on the
   battlefield; A library contains a Mountain (`addCard(Zone.LIBRARY, playerA,
   "Mountain")`). Sacrifice Plains, search Mountain. Assert
   `assertGraveyardCount(playerA, "Plains", 1)`, `assertPermanentCount(playerA,
   "Plains", 0)`, `assertPermanentCount(playerA, "Mountain", 1)`,
   `assertTapped("Mountain", false)`, and `assertGraveyardCount(playerA, "Crop
   Rotation", 1)`.
2. `sacrificesLandCreature`: A also has a Dryad Arbor on the battlefield; A
   library contains a Mountain. Sacrifice Dryad Arbor, search Mountain. Assert
   `assertGraveyardCount(playerA, "Dryad Arbor", 1)` and
   `assertPermanentCount(playerA, "Mountain", 1)`.
3. `noLandInLibraryStillSacrifices`: A also has a Plains on the battlefield;
   A library contains only Grizzly Bears (no land card). Sacrifice Plains and
   answer the (empty) search with `addTarget(playerA, TestPlayer.TARGET_SKIP)`
   (import `org.mage.test.player.TestPlayer`; strict mode requires an answer).
   Assert
   `assertGraveyardCount(playerA, "Plains", 1)`, `assertPermanentCount(playerA,
   "Grizzly Bears", 0)`, and `assertGraveyardCount(playerA, "Crop Rotation",
   1)`.
