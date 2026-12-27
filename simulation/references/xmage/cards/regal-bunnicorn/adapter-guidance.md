# Regal Bunnicorn: {1}{W} creature - Rabbit Unicorn 0/0. Regal Bunnicorn's power and toughness are each equal to the number of nonland permanents you control.

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedRegalBunnicornTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... Grizzly Bears is
a {1}{G} 2/2 creature; Sol Ring is a {1} noncreature artifact; Giant Growth is
a {G} instant ("Target creature gets +3/+3 until end of turn"). Set up
permanents with `addCard(Zone.BATTLEFIELD, <player>, "<name>")` (an optional
count argument adds several). Cast spells with `castSpell(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "<name>")`; target Giant Growth with
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Giant Growth",
"Regal Bunnicorn")`. Stop with `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`.
Assert size with `assertPowerToughness(playerA, "Regal Bunnicorn", p, t)`.

## Methods

1. `aloneIsOneOne`: A battlefield Regal Bunnicorn only. Assert 1/1.
2. `countsNonlandPermanents`: A battlefield Regal Bunnicorn, Grizzly Bears, and
   Sol Ring. Assert 3/3.
3. `landsDoNotCount`: A battlefield Regal Bunnicorn and 3 Forests. Assert 1/1.
4. `opponentsPermanentsDoNotCount`: A battlefield Regal Bunnicorn; B battlefield
   Grizzly Bears and Sol Ring. Assert 1/1.
5. `growsWhenPermanentEnters`: A battlefield Regal Bunnicorn and a Forest; A
   hand Sol Ring; cast it turn 1. Assert Sol Ring on A's battlefield and Regal
   Bunnicorn 2/2.
6. `pumpAppliesOnTop`: A battlefield Regal Bunnicorn, Sol Ring, and a Forest; A
   hand Giant Growth; cast it targeting Regal Bunnicorn. Assert 5/5 and Giant
   Growth in A's graveyard (`assertGraveyardCount(playerA, "Giant Growth", 1)`).
7. `castBunnicornSurvives`: A battlefield Sol Ring and 2 Plains; A hand Regal
   Bunnicorn; cast it turn 1. Assert `assertPermanentCount(playerA,
   "Regal Bunnicorn", 1)` and 2/2.
