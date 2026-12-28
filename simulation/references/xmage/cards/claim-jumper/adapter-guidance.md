# Claim Jumper: {2}{W} creature — Rabbit Mercenary 3/3. "Vigilance. When Claim Jumper enters, if an opponent controls more lands than you, you may search your library for a Plains card and put it onto the battlefield tapped. Then if an opponent controls more lands than you, repeat this process once. If you search your library this way, shuffle."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import mage.constants.PhaseStep;
import mage.constants.Zone;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedClaimJumperTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. Put strict-mode answers
immediately after the command that asks for them; never set an answer that
is not asked.

Pinned source facts: `EntersBattlefieldTriggeredAbility(new
SearchLibraryPutInPlayEffect(new TargetCardInLibrary(filter), true), true)
.withInterveningIf(OpponentControlsMoreCondition(StaticFilters.FILTER_LANDS))`
— an OPTIONAL trigger (asked as it resolves: `setChoice(playerA, true)` to
use it, `setChoice(playerA, false)` to decline), then the search target
(`addTarget(playerA, "Plains")`). Its second effect is a
`ConditionalOneShotEffect` wrapping an optional search
(`SearchLibraryPutInPlayEffect(target, true, false, true)`): when the
condition still holds it asks again (`setChoice(playerA, true/false)`) and
then the target (`addTarget(playerA, "Plains")`).

Setup unless stated: A has 3 "Plains" on the battlefield, "Claim Jumper" in
hand, and 3 "Plains" in the library (`addCard(Zone.LIBRARY, playerA,
"Plains", 3)`). Cast with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA,
"Claim Jumper")` (auto-paid by the three Plains) and stop with
`setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`. B's lands are "Forest" on B's
battlefield.

## Methods

1. `fetchesTwoPlainsWhenFarBehind`: B has 5 Forest. Answers: true, Plains,
   true, Plains. `assertPermanentCount(playerA, "Plains", 5)`,
   `assertTappedCount("Plains", true, 5)`, `assertLibraryCount(playerA,
   "Plains", 1)`, `assertPermanentCount(playerA, "Claim Jumper", 1)`.
2. `fetchesOnePlainsWhenOneBehind`: B has 4 Forest. Answers: true, Plains
   (no second prompt). `assertPermanentCount(playerA, "Plains", 4)`,
   `assertTappedCount("Plains", true, 4)`, `assertLibraryCount(playerA,
   "Plains", 2)`.
3. `noTriggerWhenEqualLands`: B has 3 Forest. No answers.
   `assertPermanentCount(playerA, "Plains", 3)`, `assertLibraryCount(playerA,
   "Plains", 3)`, `assertPermanentCount(playerA, "Claim Jumper", 1)`.
4. `declineDoesNothing`: B has 5 Forest. Answer: false (nothing else).
   `assertPermanentCount(playerA, "Plains", 3)`, `assertLibraryCount(playerA,
   "Plains", 3)`.
5. `declineSecondSearch`: B has 5 Forest. Answers: true, Plains, false.
   `assertPermanentCount(playerA, "Plains", 4)`, `assertLibraryCount(playerA,
   "Plains", 2)`.
6. `hasVigilance`: A has "Claim Jumper" on the battlefield in setup (not in
   hand; no Plains needed). `attack(1, playerA, "Claim Jumper")`, stop at
   `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`. `assertTapped("Claim Jumper",
   false)`, `assertLife(playerB, 17)`.
