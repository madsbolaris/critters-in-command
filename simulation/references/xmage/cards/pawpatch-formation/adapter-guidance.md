# Pawpatch Formation: {1}{G} instant. Choose one — • Destroy target creature with flying. • Destroy target enchantment. • Draw a card. Create a Food token.

Use this exact header, JUnit 4, and all 4 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedPawpatchFormationTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. Every queued cast must be legal
(strict mode fails on an unused command); illegal targets are covered
elsewhere, so do not attempt them.

Give A 2 Forests on the battlefield and Pawpatch Formation in hand. Cast it
on turn 1 with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Pawpatch
Formation", <target or omitted>)` and choose the mode with
`setModeChoice(playerA, "1")`, `"2"`, or `"3"` (1-based, printed order) right
after the cast. Serra Angel is a 4/4 creature with flying and vigilance;
Grizzly Bears a 2/2 without flying; Glorious Anthem an enchantment; Jump a
{U} instant ("Target creature gains flying until end of turn."). Stop with
`setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`.

## Methods

1. `destroysCreatureWithFlying`: B battlefield Serra Angel. Mode 1 targeting
   Serra Angel. Assert `assertPermanentCount(playerB, "Serra Angel", 0)` and
   `assertGraveyardCount(playerB, "Serra Angel", 1)`.
2. `grantedFlyingMakesCreatureATarget`: A also has an Island and Jump in hand;
   B battlefield Grizzly Bears. Cast Jump targeting Grizzly Bears, then
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN)`, then cast Pawpatch
   Formation mode 1 targeting Grizzly Bears. Assert Grizzly Bears in B's
   graveyard (count 1) and not on the battlefield.
3. `destroysEnchantment`: B battlefield Glorious Anthem. Mode 2 targeting it.
   Assert it is in B's graveyard and not on the battlefield.
4. `drawsAndCreatesFood`: A library has at least 1 card (`addCard(Zone.LIBRARY,
   playerA, "Forest")`) and A's hand is only Pawpatch Formation (call
   `removeAllCardsFromHand(playerA)` before adding it). Mode 3. Assert
   `assertHandCount(playerA, 1)` and `assertPermanentCount(playerA, "Food
   Token", 1)`.
