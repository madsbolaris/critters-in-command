# Sokenzan, Crucible of Defiance: legendary land. "{T}: Add {R}." Channel — "{3}{R}, Discard Sokenzan, Crucible of Defiance: Create two 1/1 colorless Spirit creature tokens. They gain haste until end of turn. This ability costs {1} less to activate for each legendary creature you control."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedSokenzanCrucibleOfDefianceTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Never move, tap,
untap, or edit permanents, mana, life, the library, or the stack directly after
setup.
`setStopAt(1, PhaseStep.END_TURN)` unless a method says otherwise.

## Setup facts

Player A's turn is 1, B's turn is 2. Sokenzan is in A's hand for every method
except `tapsForRed`. The channel ability is activated from the hand with
`activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "<i>Channel</i>
&mdash; {3}{R}")` (no target); the rule text that `TestPlayer` matches with
`startsWith` begins with the ability word formatted by
`CardUtil.italicizeWithEmDash` — verify the exact prefix against the pinned
checkout. Then `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerA)`. Use the
same prefix for `checkPlayableAbility`. The printed cost is {3}{R}; the
reduction is applied by a cost adjuster, so the displayed prefix may show the
printed cost.
Card facts: "Mountain" ({R}), "Plains" ({W}), "Isamaru, Hound of Konda" and
"Thalia, Guardian of Thraben" (legendary creatures), "Grizzly Bears"
(nonlegendary 2/2 creature). The tokens are named "Spirit Token" (1/1,
colorless creature, subtype Spirit). The discard is a cost: Sokenzan goes to
A's graveyard.

## Methods

1. `channelMakesTwoHastySpirits`: A battlefield: 4 Mountain. Channel, wait; then
   `attack(1, playerA, "Spirit Token")` twice (one attack call per token, the
   same step `PhaseStep.DECLARE_ATTACKERS`), `setStopAt(1,
   PhaseStep.END_TURN)`. Assert 2 "Spirit Token" on A's battlefield with power 1
   toughness 1 and colorless, Sokenzan in A's graveyard, 4 Mountain tapped, B's
   life 18 (both tokens attacked the turn they were created, so they have haste).
2. `oneLegendaryCreatureReducesCost`: A battlefield: 3 Mountain, Isamaru, Hound
   of Konda. Channel costs {2}{R}. Assert 2 Spirit Tokens, Sokenzan in A's
   graveyard, 3 Mountain tapped.
3. `twoLegendaryCreaturesReduceCost`: A battlefield: 2 Mountain, Isamaru, Hound
   of Konda, Thalia, Guardian of Thraben. Channel costs {1}{R}. Assert 2 Spirit
   Tokens, 2 Mountain tapped, Sokenzan in A's graveyard.
4. `coloredCostNotReduced`: A battlefield: 3 Plains, Isamaru, Hound of Konda,
   Thalia, Guardian of Thraben. The reduction removes only generic mana and
   {R} remains: `checkPlayableAbility("no red", 1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "<channel prefix>", false)`. Assert Sokenzan still in A's hand and
   0 Spirit Tokens.
5. `nonlegendaryCreatureDoesNotReduce`: A battlefield: 3 Mountain, Grizzly
   Bears. {3}{R} is not affordable with three Mountains: `checkPlayableAbility("not
   reduced", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "<channel prefix>", false)`.
   Assert Sokenzan in A's hand.
6. `channelAtInstantSpeedOnOpponentsTurn`: A battlefield: 4 Mountain. A activates
   the channel on B's turn: `activateAbility(2, PhaseStep.BEGIN_COMBAT,
   playerA, "<channel prefix>")` then `waitStackResolved(2,
   PhaseStep.BEGIN_COMBAT, playerA)`; `setStopAt(2, PhaseStep.END_TURN)`. Assert
   2 Spirit Tokens on A's battlefield, Sokenzan in A's graveyard.
7. `tapsForRed`: A battlefield: Sokenzan, Crucible of Defiance and 1 Plains; A
   hand: Lightning Bolt ({R}). `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA,
   "Lightning Bolt", playerB)`, `waitStackResolved`. Assert Sokenzan tapped,
   Lightning Bolt in A's graveyard, B's life 17. (Sokenzan is on the battlefield
   here, not in hand — put it there with `addCard`.)
