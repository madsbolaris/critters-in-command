# Chord of Calling: {X}{G}{G}{G} instant. Convoke. Search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedChordOfCallingTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, 5, ...; player B's are 2, 4, .... A has Chord of
Calling in hand. Library cards are added with
`addCard(Zone.LIBRARY, playerA, "<name>")`. Cast it with
`castSpell(<turn>, PhaseStep.PRECOMBAT_MAIN, playerA, "Chord of Calling")` and
announce X with `setChoice(playerA, "X=<n>")` right after the cast command.
The library search is answered with `addTarget(playerA, "<card name>")`
after the X choice (in methods with convoke, after the convoke payments).
When A has only creatures and no lands, XMage pays with convoke: each
creature tapped is answered with `addTarget(playerA, "<creature name>")`, in
order, right after the X choice (this is the pattern of XMage's own
`ConvokeTest.test_PlayConvoke_AI_AutoPayAsConvoke`). Library creatures:
"Llanowar Elves" ({G} 1/1), "Grizzly Bears" ({1}{G} 2/2), "Centaur Courser"
({2}{G} 3/3); "Sol Ring" is a {1} artifact. "Silvercoat Lion" is a {1}{W} 2/2
white creature. Stop at `setStopAt(1, PhaseStep.END_TURN)` unless stated.

## Methods

1. `xTwoFindsTwoDrop`: A battlefield 5 Forest; library Grizzly Bears,
   Centaur Courser, Llanowar Elves; X=2; search target Grizzly Bears.
   Assert `assertPermanentCount(playerA, "Grizzly Bears", 1)`, Centaur
   Courser count 0 on the battlefield, Chord of Calling in A's graveyard.
2. `xTwoCannotFindThreeDrop`: A battlefield 5 Forest; library Centaur
   Courser only (plus nothing else); X=2. The search finds nothing: answer it
   with `addTarget(playerA, TestPlayer.TARGET_SKIP)` (import
   `org.mage.test.player.TestPlayer`). Assert Centaur Courser permanent count
   0, `assertLibraryCount(playerA, "Centaur Courser", 1)`, Chord of Calling in
   A's graveyard.
3. `noncreatureNotFound`: A battlefield 4 Forest; library Sol Ring only;
   X=1; answer the search with `TestPlayer.TARGET_SKIP`. Assert Sol Ring
   permanent count 0 and library count 1.
4. `convokeWithCreaturesOnly`: A battlefield 4 Grizzly Bears (no lands; put
   them there in setup, so they are summoning sick on turn 1 — convoke still
   works); library Llanowar Elves; X=1; convoke targets "Grizzly Bears" four
   times; search target Llanowar Elves. Assert Llanowar Elves permanent
   count 1, Chord of Calling in A's graveyard, and
   `assertTappedCount("Grizzly Bears", true, 4)`.
5. `convokeWhiteCannotPayGreen`: A battlefield 3 Silvercoat Lion and nothing
   else; library Llanowar Elves. Assert
   `checkPlayableAbility("cast", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "Cast Chord of Calling", false)`
   (white creatures can't pay {G}{G}{G}); no cast command. Assert Chord of
   Calling still in hand (`assertHandCount(playerA, "Chord of Calling", 1)`).
6. `castOnOpponentTurn`: A battlefield 5 Forest; library Grizzly Bears. On
   turn 2 (B's turn) A casts it with X=2 at `PhaseStep.PRECOMBAT_MAIN`
   (`castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Chord of Calling")`),
   search target Grizzly Bears; `setStopAt(2, PhaseStep.END_TURN)`. Assert A
   Grizzly Bears permanent count 1.
