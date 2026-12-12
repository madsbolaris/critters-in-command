# Blinkmoth Urn: {5} artifact. At the beginning of each player's precombat main phase, if Blinkmoth Urn is untapped, that player adds {C} for each artifact they control.

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBlinkmothUrnTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, or the
stack directly after setup.

## Turn structure and assertions

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... The trigger
fires at the beginning of EVERY player's precombat main phase (including
B's, even though A controls the Urn) if the Urn is untapped then; the
active player adds {C} for each artifact THEY control (the Urn counts for
its controller only). It needs no choices. The mana empties when the
precombat main phase ends, so give player A an `Upwelling` (enchantment,
not an artifact; its effect is global, so both players' pools persist) in
every method that asserts a mana pool after that phase, and assert with
`assertManaPool(player, ManaType.COLORLESS, n)` (import
`mage.constants.ManaType`) after `execute()`. Stop at end of the stated
turn (`PhaseStep.END_TURN` or equivalent). All life totals stay 20/20.

Useful inert artifacts for counting: `Voltaic Key`, `Thran Dynamo`
(neither does anything on its own). `Icy Manipulator` is
"{1}, {T}: Tap target artifact, creature, or land"; activate it with
`activateAbility(turn, step, playerA, "{1}, {T}:", "Blinkmoth Urn")`
(the {1} auto-pays from an untapped Island). `Mishra's Bauble` is
"{T}, Sacrifice Mishra's Bauble: Look at the top card of target player's
library..." — activate with
`activateAbility(turn, step, playerA, "{T}, Sacrifice", "playerA")` if a
target is required; looking at the top card needs no choice, and its
delayed draw happens at the next upkeep (stop before then).

## Methods

1. `controllerPrecombatMainAddsPerArtifact`: A has Blinkmoth Urn, Voltaic
   Key, Thran Dynamo, Upwelling; B has nothing. Turn 1 precombat main the
   trigger adds 3 {C} (Urn + Key + Dynamo; Upwelling is not an artifact).
   Assert A's colorless pool is exactly 3, B's is 0, life 20/20. Stop end
   of turn 1.
2. `opponentPrecombatMainAddsForOpponent`: A has Blinkmoth Urn and
   Upwelling; B has Voltaic Key and Thran Dynamo. Turn 1: A adds 1 {C}
   (only the Urn). Turn 2 (B's precombat main): the trigger fires even
   though A controls the Urn, and B adds 2 {C} (Key + Dynamo); A adds
   nothing that turn. Assert A pool 1, B pool 2. Stop end of turn 2.
3. `countsOnlyActivePlayersArtifacts`: A has Blinkmoth Urn, Voltaic Key,
   Upwelling, a Forest, and Grizzly Bears; B has Thran Dynamo and Voltaic
   Key. Turn 1: A adds exactly 2 {C} (Urn + Key; B's artifacts, the
   Forest, and the Bears do not count). Assert A pool 2, B pool 0. Stop
   end of turn 1.
4. `tappedUrnDoesNotTrigger`: A has Blinkmoth Urn, Voltaic Key, Icy
   Manipulator, an Island, and Upwelling. In turn 1 upkeep, activate Icy
   Manipulator targeting Blinkmoth Urn (tapping the Urn before the
   precombat main phase begins; note a tapped-at-setup Urn would untap in
   the turn 1 untap step, so tap it this way instead). The intervening-if
   is false when the phase begins, so no trigger: assert A pool 0, Urn
   tapped. Stop end of turn 1.
5. `tappingInResponsePreventsMana`: A has Blinkmoth Urn, Voltaic Key, Icy
   Manipulator, an Island, and Upwelling. The trigger goes on the stack at
   the beginning of turn 1 precombat main; in response (same step, before
   it resolves) activate Icy Manipulator targeting Blinkmoth Urn, then
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. The
   intervening-if is rechecked on resolution and is now false, so no mana
   is added: assert A pool 0, Urn tapped, Icy Manipulator tapped. Stop end
   of turn 1.
6. `artifactsCountedOnResolution`: A has Blinkmoth Urn, Voltaic Key,
   Mishra's Bauble, and Upwelling (3 artifacts). The trigger goes on the
   stack at the beginning of turn 1 precombat main; in response activate
   Mishra's Bauble (sacrificing it), then
   `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. Only 2
   artifacts remain on resolution, so exactly 2 {C} is added (not 3):
   assert A pool 2 and the Bauble is in A's graveyard
   (`assertGraveyardCount(playerA, "Mishra's Bauble", 1)` or equivalent).
   Stop end of turn 1 (before the Bauble's delayed draw).
7. `twoUrnsEachTrigger`: A has two Blinkmoth Urns, Voltaic Key, and
   Upwelling (3 artifacts). Both Urns trigger on turn 1 precombat main and
   each adds 3 {C}: assert A pool exactly 6. Stop end of turn 1.
8. `firesEveryPlayersTurnAcrossRounds`: A has Blinkmoth Urn, Voltaic Key,
   and Upwelling; B has no artifacts. Turn 1: A adds 2. Turn 2: the
   trigger fires on B's precombat main but B controls no artifacts, so B
   adds 0. Turn 3: A adds 2 again. Assert A pool 4, B pool 0, life 20/20.
   Stop end of turn 3.
