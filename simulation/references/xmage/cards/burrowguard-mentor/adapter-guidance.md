# Burrowguard Mentor: {G}{W} creature - Rabbit Soldier 0/0. Trample. Burrowguard Mentor's power and toughness are each equal to the number of creatures you control.

Use this exact header, JUnit 4, and all 8 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBurrowguardMentorTest extends CardTestPlayerBase {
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
"Burrowguard Mentor")`. Stop with `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`.
Assert size with `assertPowerToughness(playerA, "Burrowguard Mentor", p, t)`.

## Methods

1. `aloneIsOneOne`: A battlefield Burrowguard Mentor only. Assert 1/1.
2. `countsCreaturesYouControl`: A battlefield Burrowguard Mentor and 2 Grizzly
   Bears. Assert 3/3.
3. `artifactsAndLandsDoNotCount`: A battlefield Burrowguard Mentor, Sol Ring,
   and 2 Forests. Assert 1/1.
4. `opponentsCreaturesDoNotCount`: A battlefield Burrowguard Mentor; B
   battlefield 2 Grizzly Bears. Assert 1/1.
5. `growsWhenCreatureEnters`: A battlefield Burrowguard Mentor and 2 Forests;
   A hand Grizzly Bears; cast it turn 1. Assert Grizzly Bears on A's
   battlefield and Burrowguard Mentor 2/2.
6. `pumpAppliesOnTop`: A battlefield Burrowguard Mentor, Grizzly Bears, and a
   Forest; A hand Giant Growth; cast it targeting Burrowguard Mentor. Assert
   5/5 and Giant Growth in A's graveyard (`assertGraveyardCount(playerA,
   "Giant Growth", 1)`).
7. `castMentorSurvives`: A battlefield Grizzly Bears, a Forest, and a Plains;
   A hand Burrowguard Mentor; cast it turn 1. Assert
   `assertPermanentCount(playerA, "Burrowguard Mentor", 1)` and 2/2.
8. `hasTrample`: A battlefield Burrowguard Mentor. Assert
   `assertAbility(playerA, "Burrowguard Mentor", TrampleAbility.getInstance(), true)`
   (import `mage.abilities.keyword.TrampleAbility`).
