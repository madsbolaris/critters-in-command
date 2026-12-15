# Mystic Forge: {4} artifact. "You may look at the top card of your library any time. You may cast artifact spells and colorless spells from the top of your library. {T}, Pay 1 life: Exile the top card of your library."

Use this exact header, JUnit 4, and all 10 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedMysticForgeTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `setStopAt(1, PhaseStep.END_TURN)`
(method 7: `setStopAt(2, PhaseStep.END_TURN)`), and `execute()`. Do NOT clear
player B's library (B draws on turn 2). Never move, tap, untap, or edit
permanents, mana, life, the library, or the stack directly after setup.
Player A's turn is 1 (no draw for A on turn 1); A's life starts at 20.

## Setup facts

**Library order**: with `skipInitShuffling()`, each `addCard(Zone.LIBRARY,
playerA, ...)` goes on top in call order, so the LAST card added is the TOP
card. This guidance lists libraries top first; add them in reverse order.

**Cast-from-top methods (1-7, 9) cast the Forge during the test** (pinned
`MultipleAsThoughEffectsTest` notes cast-from-top permissions should come
from a source that was played, not placed at setup): A's hand has "Mystic
Forge"; then

```java
castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Mystic Forge");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
```

Each method uses ONE land type only (stated per method), so whichever lands
pay the Forge's {4}, the rest can pay the top card. A spell on top is cast
with the normal `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "<name>")`
(the pinned `PlayFromTopOfLibraryEffect` is the only permission, so no
permission choice is asked), followed by `waitStackResolved`. Non-castability
is checked with `checkPlayableAbility(checkName, turn, step, playerA,
"Cast <name>", false)` (six arguments) after the Forge resolved; lands use
"Play <name>".

Methods 8 and 10 only use the exile ability: put "Mystic Forge" directly on
A's battlefield with `addCard(Zone.BATTLEFIELD, playerA, "Mystic Forge")`
(no lands) and activate with

```java
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1 life: Exile the top card");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
```

Card facts: "Master of Etherium" {2}{U} blue artifact creature; "Matter
Reshaper" {2}{C} colorless Eldrazi creature (not an artifact; {C} needs mana
from "Wastes"); "Grizzly Bears" {1}{G} green creature; "Sol Ring" {1}
artifact; "Lotus Bloom" artifact with NO mana cost (pinned
`PlayFromTopOfLibraryEffect.applies` returns false when
`spell.getManaCosts().isEmpty()`); "Forest" basic land; "Wastes" basic land
("{T}: Add {C}").

## Methods

1. `castsAColoredArtifactFromTheTop`: A battlefield 7 "Island". Library:
   Master of Etherium, Grizzly Bears. Cast the Forge, then cast Master of
   Etherium. Assert `assertPermanentCount(playerA, "Master of Etherium", 1)`,
   `assertLibraryCount(playerA, "Grizzly Bears", 1)`,
   `assertLibraryCount(playerA, 1)`, `assertTappedCount("Island", true, 7)`.
2. `castsAColorlessNonartifactSpellFromTheTop`: A battlefield 7 "Wastes".
   Library: Matter Reshaper, Grizzly Bears. Cast the Forge, then Matter
   Reshaper. Assert `assertPermanentCount(playerA, "Matter Reshaper", 1)`,
   `assertLibraryCount(playerA, 1)`, `assertTappedCount("Wastes", true, 7)`.
3. `coloredNonartifactOnTopIsNotCastable`: A battlefield 6 "Forest" (2 stay
   untapped, enough for {1}{G}). Library: Grizzly Bears. After the Forge,
   `checkPlayableAbility("green creature on top", 1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "Cast Grizzly Bears", false)`. Assert `assertLibraryCount(playerA,
   "Grizzly Bears", 1)`, `assertPermanentCount(playerA, "Grizzly Bears", 0)`,
   `assertTappedCount("Forest", false, 2)`.
4. `landOnTopIsNotPlayable`: A battlefield 4 "Wastes"; A's hand has no land
   (land play unused). Library: Forest. After the Forge,
   `checkPlayableAbility("land on top", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "Play Forest", false)`. Assert `assertLibraryCount(playerA, "Forest", 1)`,
   `assertPermanentCount(playerA, "Forest", 0)`.
5. `cardWithNoManaCostIsNotCastable`: A battlefield 5 "Wastes". Library:
   Lotus Bloom. After the Forge, `checkPlayableAbility("no mana cost", 1,
   PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Lotus Bloom", false)`. Assert
   `assertLibraryCount(playerA, "Lotus Bloom", 1)`,
   `assertPermanentCount(playerA, "Lotus Bloom", 0)`.
6. `onlyTheTopCardIsCastable`: A battlefield 5 "Wastes". Library: Grizzly
   Bears, Sol Ring (Sol Ring is second from top). After the Forge,
   `checkPlayableAbility("second card", 1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "Cast Sol Ring", false)`. Assert `assertLibraryCount(playerA, "Sol Ring",
   1)`, `assertPermanentCount(playerA, "Sol Ring", 0)`.
7. `normalTimingApplies`: A battlefield 5 "Wastes". Library: Sol Ring, Island,
   Island (A never draws before the stop). After the Forge (one Wastes stays
   untapped), positive control `checkPlayableAbility("main phase", 1,
   PhaseStep.POSTCOMBAT_MAIN, playerA, "Cast Sol Ring", true)`; then on B's
   turn `checkPlayableAbility("opponent's turn", 2, PhaseStep.PRECOMBAT_MAIN,
   playerA, "Cast Sol Ring", false)` and `checkPlayableAbility("opponent's
   upkeep", 2, PhaseStep.UPKEEP, playerA, "Cast Sol Ring", false)` (A's lands
   do not untap on B's turn, the one untapped Wastes still pays {1}). Do NOT
   cast Sol Ring. `setStopAt(2, PhaseStep.END_TURN)`. Assert
   `assertLibraryCount(playerA, "Sol Ring", 1)`, `assertPermanentCount(playerA,
   "Sol Ring", 0)`, `assertTappedCount("Wastes", false, 1)`.
8. `exilesTheTopCardForOneLife`: Forge on A's battlefield (addCard). Library:
   Sol Ring, Grizzly Bears. Activate the exile ability. Assert
   `assertExileCount(playerA, "Sol Ring", 1)`, `assertExileCount(playerA, 1)`,
   `assertLibraryCount(playerA, "Grizzly Bears", 1)`,
   `assertLibraryCount(playerA, 1)`, `assertLife(playerA, 19)`,
   `assertTapped("Mystic Forge", true)`.
9. `exilingRevealsTheNextCastableCard`: A battlefield 5 "Wastes". Library:
   Grizzly Bears, Sol Ring. Cast the Forge and wait; activate the exile
   ability (`activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{T}, Pay 1
   life: Exile the top card")`) and wait; then cast Sol Ring from the new top
   and wait. Assert `assertExileCount(playerA, "Grizzly Bears", 1)`,
   `assertPermanentCount(playerA, "Sol Ring", 1)`, `assertLibraryCount(playerA,
   0)`, `assertLife(playerA, 19)`, `assertTapped("Mystic Forge", true)`.
10. `exileFromAnEmptyLibraryOnlyCostsLife`: Forge on A's battlefield
    (addCard); A's library empty. Activate the exile ability. Assert
    `assertExileCount(playerA, 0)`, `assertLife(playerA, 19)`,
    `assertTapped("Mystic Forge", true)`. A does not lose (A never draws
    before the stop).
