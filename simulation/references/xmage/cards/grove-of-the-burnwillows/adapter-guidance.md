# Grove of the Burnwillows: complete four-player life riders

Extend the exact metadata-selected CardTestMultiPlayerBaseWithRangeAll.
Use this literal Java header (add other necessary imports):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestMultiPlayerBaseWithRangeAll;
import org.mage.test.player.TestPlayer;
import mage.counters.CounterType;
public class CicGeneratedGroveOfTheBurnwillowsTest extends CardTestMultiPlayerBaseWithRangeAll {
```

The explicit import is REQUIRED; do not replace it with a fully-qualified
extends declaration. Include every public @Test method named in the manifest,
including the final zoneReentryRestoresManaAndLifeGain method. Reuse fixture
helpers to keep output compact; never truncate or replace a test with prose.
CounterType is in mage.counters, NOT mage.constants. TestPlayer is in
org.mage.test.player, NOT a nested class of CardTestPlayerBase.
Every runCode lambda has THREE parameters in this exact order:
`(info, player, game) -> { ... }`. The first is a String, the second a Player,
and the third a Game. Never use a two-parameter lambda.

The pinned base creates four real players at 20 life, unlimited range, in
turn order A -> D -> C -> B. Do not substitute a duel or range-ONE base.
Implement all 22 manifest methods independently, with JUnit 4 and strict
choice mode. Set all four life totals explicitly to 20.

The source has three SEPARATE mana abilities: `{T}: Add {C}`, `{T}: Add {R}`,
`{T}: Add {G}`. No color menu. Colorless changes no life; red and green each
give one life to EVERY current opponent of the activating controller, not
to the controller, not just the owner, and not to an eliminated player.
This is gain life, not damage, payment, or a tap-trigger. Mana and life rider
resolve immediately in one mana-ability resolution. Only resulting
observer triggers use the stack.

For ordinary turn-1 cases put exactly one Grove on A's battlefield, act in
PRECOMBAT_MAIN, stop at BEGIN_COMBAT. Inspect mana in that same phase using
checkManaPool, or use Upwelling and assertManaPool afterward. Assert requested
mana exactly one and all other source-produced colors zero, source tapped,
A life 20, and EVERY other active player's life (21 for colored, 20 for
colorless). Assert all four lives, not just B. Account explicitly for helper
mana and spell costs. A does not draw on turn 1.

When advancing to turns 2/3 clear each player's library and add ten Plains to
each library during setup so draw steps cannot eliminate anyone. Player C
acts on turn 3, NOT turn 2. Do not use empty libraries for those cases.
Never mutate controller, life during play, tap state, mana pools, counters,
abilities, or the stack. Setup setLife and real concede inputs are allowed;
read-only runCode assertions are allowed. No engine/harness edits or ignored
tests; each method must execute and prove its semantic tags.

For nonmana tap, A funds Twiddle with a separate Island, casts it targeting
the initially untapped Grove, queues setChoice(playerA,true), waits, and
asserts Grove tapped, no source mana, and all lives 20. Use A as caster so
its same-phase subsequent commands run after its own resolved spell.
For tapped-source first activate colorless, then check all three modes
unavailable with the six-argument checkPlayableAbility. Preserve C1 and
assert no subsequent life changes.

For immediate resolution use read-only runCode after red activation in
PRECOMBAT_MAIN: A mana R1, A life 20, B/C/D life 21, and
game.getStack().isEmpty(). Do not queue Stifle or invent a stack target.
For wrong controller B has no other mana sources: check all three prefixes
unavailable for B while A controls Grove. No illegal activation command,
no mana, all lives 20 and Grove untapped.

For Needle, cast Pithing Needle from A's hand, FIRST explicitly producing
white with a separate Plains (`{T}: Add {W}`) to prevent automatic payment
from tapping Grove. Name `"Grove of the Burnwillows"`, resolve, then activate
C, R, G with two separately funded real Twiddle untaps and caster true
choices. Upwelling retains C1/R1/G1; A remains 20, B/C/D become 22. All three
mana abilities are exempt from Needle. Repeated red/green similarly uses
one real funded Twiddle, then expects R1/G1 and opponents at 22.

For two opponents concede B before green activation; for one concede B and C
before red activation. `concede(1, PhaseStep.PRECOMBAT_MAIN, playerB)` is the
actual harness input. Use checkPlayerInGame to verify departed players.
Never concede the last opponent: it ends the game. Assert only surviving
opponent lives and gain recipient count. Do not call game.getPlayer on
departed IDs or assert their current server life.

For changed opponents first activate red in PRECOMBAT_MAIN and schedule
in-phase checkLife calls for B/C/D at 21. Concede B in BEGIN_COMBAT, then
fund Twiddle from A's Island to untap Grove in POSTCOMBAT_MAIN, resolve,
activate green there, and stop at END_TURN. Upwelling retains both colors;
C/D are 22, A is 20, B is out. Separate phases establish genuine ordering.
Don't put concessions and both activations in one phase; global test input
ordering can move a concession before the first activation.

For borrowed source A owns/controls Grove since setup. C casts Confiscate
on turn 3 using six separate Islands, waits, and activates red under C's
control. Assert owner A/controller C using read-only getPermanent and exact
UUID APIs; C gets R1, C life 20, A/B/D life 21. No direct controller mutation.
Ensure all libraries have turn-advance fillers as described above.

For departure A produces red with Upwelling already present; B casts Stone
Rain funded with three Mountains, targeting Grove. A checks in BEGIN_COMBAT
after B's PRECOMBAT_MAIN spell has resolved, and stops END_COMBAT.
Assert A graveyard contains Grove, source absent, R1 retained, A life 20
and B/C/D life 21. Do not assert tapped count of an absent permanent.

For life-trigger put Ajani's Pridemate on B's battlefield, activate red,
allow its actual mandatory trigger to resolve, then assert
assertCounterCount(playerB,"Ajani's Pridemate",CounterType.P1P1,1),
R1 and B/C/D 21. This observer has no optional choice to queue.
For replacement A has Tainted Remedy: green still produces G1 but each
opponent becomes 19, A stays 20. For prohibition B controls Erebos, God of
the Dead: green makes B 21, C/D remain 20, A remains 20. Never change rider
implementation or life totals to manufacture these outcomes.

For zero-life B has Platinum Angel and Mana Confluence, starts at one life.
B activates Confluence for White during PRECOMBAT_MAIN, using its full
`{T}, Pay 1 life: Add` prefix and real White choice. Observe B zero life
AFTER its own payment. A activates red in BEGIN_COMBAT, then stop END_COMBAT:
B becomes one, C/D 21, A 20. This is a living player, not eliminated.
Do not use setLife(B,0), which is unreliable in this pinned harness.
Cross-player same-phase A assertions can precede B's payment; use the
later phase deliberately. Account for B's white mana or its phase drain.

For animated sickness source starts in A's HAND, Nature's Revolt battlefield.
Play it turn 1, check all three modes unavailable; source is an untapped
Creature Land, all lives 20, no mana. For haste add A's Fervor to that setup:
play Grove then activate green, A20 and B/C/D21, G1 and tapped.
For removed abilities a ready Grove is animated by Nature's Revolt; B
casts Humble with two Plains. Check A's unavailable modes in BEGIN_COMBAT
AFTER B's main-phase spell, stopping END_COMBAT. All lives 20, source 0/1
Creature Land, no A mana. Don't directly edit its ability collection.

For reentry use ready animated Grove and A's Fervor. B casts Humble in
PRECOMBAT_MAIN; A checks no modes in BEGIN_COMBAT. In POSTCOMBAT_MAIN A
casts Momentary Blink with two separate Plains, waits, activates restored
red, and stops END_TURN. Read-only UUID/zone-change-counter snapshots prove
the new object. Fervor grants haste after return. A20, B/C/D21, R1 and
returned Grove tapped. No direct move/untap/ability restoration.
Queue the post-return snapshot in POSTCOMBAT_MAIN after A's activation,
before the END_TURN stop; do not schedule it at the stopping phase.

The SDK supplies authoritative pinned overloads. Mana assertions take
Player/ManaType, not UUID/String; named harness getPermanent takes name
then Player, Game.getPermanent takes UUID. Optional.orElseThrow requires a
supplier under the Java 8 target. Successful methods have no unused choices.
