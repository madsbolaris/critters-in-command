# Urza's Saga: Enchantment Land — Urza's Saga. "(As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.) I — Urza's Saga gains "{T}: Add {C}." II — Urza's Saga gains "{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This creature gets +1/+1 for each artifact you control.'" III — Search your library for an artifact card with mana cost {0} or {1}, put it onto the battlefield, then shuffle."

Use this exact header, JUnit 4, and all 5 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedUrzasSagaTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, a `setStopAt(...)`, and `execute()`.
Never move, tap, untap, or edit permanents, mana, life, counters, the
library, or the stack directly after setup. No `runCode`. Player B keeps the
test base's default library (never remove B's library).

## Setup facts (read first)

Player A's turns are 1, 3, and 5 (B's are 2 and 4). A does not draw on turn
1 and draws one card in the draw step of turns 3 and 5. `addCard(Zone.LIBRARY,
...)` puts each card on TOP of the library (the LAST added is the top card),
so add the search candidates first and the "Island" draw filler last: every
method that reaches turn 5 gives A exactly 2 "Island" on top, which A draws on
turns 3 and 5 (never played).

Always play the Saga from hand on turn 1: `playLand(1,
PhaseStep.PRECOMBAT_MAIN, playerA, "Urza's Saga")`. It enters with one lore
counter (chapter I); it gets its second at the start of turn 3's precombat
main phase (chapter II) and its third on turn 5 (chapter III). Before using an
ability gained by a chapter, wait for the chapter to resolve:
`waitStackResolved(<turn>, PhaseStep.PRECOMBAT_MAIN)`.

Cards: "Mountain" (land); "Island" (land, draw filler); "Sol Ring" {1}
artifact; "Ornithopter" {0} artifact creature 0/2; "Mind Stone" {2} artifact.
Gained abilities by a unique prefix of their rule text: the Construct ability
`activateAbility(3, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}: Create")`.
The token is named "Construct Token". The chapter III search is a
`TargetCardInLibrary`: choose the card with `addTarget(playerA, "<name>")`;
when no library card is legal queue nothing.

## Methods

1. `chapterOneTapsForColorless`: A hand 1 Urza's Saga and 1 Sol Ring. Play
   the Saga, `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN)`, then
   `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Sol Ring")` (only the
   Saga can pay). Stop at `(1, PhaseStep.END_TURN)`. Assert
   `assertPermanentCount(playerA, "Sol Ring", 1)`, `assertTapped("Urza's
   Saga", true)`, `assertCounterCount("Urza's Saga", CounterType.LORE, 1)`.
2. `chapterTwoMakesAGrowingConstruct`: A hand 1 Urza's Saga; A battlefield 2
   Mountain and 1 Sol Ring; A library 2 "Island". B battlefield 1 Sol Ring.
   Play the Saga on turn 1; on turn 3 `waitStackResolved(3,
   PhaseStep.PRECOMBAT_MAIN)`, then activate the Construct ability. Stop at
   `(3, PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA,
   "Construct Token", 1)`, `assertPowerToughness(playerA, "Construct Token",
   2, 2)` (A's Sol Ring and the token itself; B's Sol Ring does not count),
   `assertCounterCount("Urza's Saga", CounterType.LORE, 2)`,
   `assertPermanentCount(playerA, "Urza's Saga", 1)`, `assertTapped("Urza's
   Saga", true)`.
3. `chapterThreeFindsOneCostArtifactThenSacrifice`: A hand 1 Urza's Saga; A
   library (in this order) 1 "Mind Stone", 1 "Sol Ring", then 2 "Island".
   Play the Saga on turn 1; queue `addTarget(playerA, "Sol Ring")` for turn
   5's search. Stop at `(5, PhaseStep.END_TURN)`. Assert
   `assertPermanentCount(playerA, "Sol Ring", 1)`,
   `assertPermanentCount(playerA, "Mind Stone", 0)`,
   `assertLibraryCount(playerA, "Mind Stone", 1)`,
   `assertPermanentCount(playerA, "Urza's Saga", 0)`,
   `assertGraveyardCount(playerA, "Urza's Saga", 1)`.
4. `chapterThreeFindsZeroCostArtifact`: A hand 1 Urza's Saga; A library 1
   "Ornithopter", then 2 "Island". Play the Saga on turn 1; queue
   `addTarget(playerA, "Ornithopter")`. Stop at `(5, PhaseStep.END_TURN)`.
   Assert `assertPermanentCount(playerA, "Ornithopter", 1)`,
   `assertGraveyardCount(playerA, "Urza's Saga", 1)`.
5. `chapterThreeCannotFindTwoCostArtifact`: A hand 1 Urza's Saga; A library 1
   "Mind Stone", then 2 "Island". Play the Saga on turn 1; queue no target.
   Stop at `(5, PhaseStep.END_TURN)`. Assert `assertPermanentCount(playerA,
   "Mind Stone", 0)`, `assertLibraryCount(playerA, "Mind Stone", 1)`,
   `assertGraveyardCount(playerA, "Urza's Saga", 1)`.

Imports: `mage.constants.PhaseStep`, `mage.constants.Zone`,
`mage.counters.CounterType`, `org.junit.Test`.
