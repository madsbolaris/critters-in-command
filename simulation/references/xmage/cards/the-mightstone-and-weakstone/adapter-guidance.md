# The Mightstone and Weakstone: {5} legendary artifact — Powerstone. When it enters, choose one: draw two cards; or target creature gets -5/-5 until end of turn. {T}: Add {C}{C}. This mana can't be spent to cast nonartifact spells. (Melds with Urza, Lord Protector.)

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedTheMightstoneAndWeakstoneTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. Do not test meld.

## Setup facts

Player A's turns are 1, 3, ...; A does not draw on turn 1. Drawn cards
come from the default library; assert only hand counts. The card costs
{5}; cast it with 5 Island. Choose the mode before the cast with
`setModeChoice(playerA, "1")` (draw two) or `setModeChoice(playerA, "2")`
(-5/-5), and for mode 2 queue the target with `addTarget(playerA,
"<creature>")`. "Craw Wurm" is a 6/4, "Colossal Dreadmaw" a 6/6 trample.
"Mind Stone" is a {2} artifact with "{T}: Add {C}." and "{1}, {T},
Sacrifice Mind Stone: Draw a card." "Grizzly Bears" is a {1}{G} 2/2
creature. The Powerstone mana ability text starts with `{T}: Add {C}{C}`.
Playability: `checkPlayableAbility("<check name>", turn, PhaseStep.<step>,
player, "Cast Grizzly Bears", true/false)`.

## Methods

1. `drawModeDrawsTwo`: A battlefield 5 Island; A hand The Mightstone and
   Weakstone. Mode 1. Cast turn 1 precombat main. Stop at turn 1 end.
   Assert permanent count 1 for A and A hand count 2.
2. `shrinkModeKillsCreature`: A battlefield 5 Island; A hand the card; B
   battlefield Craw Wurm. Mode 2 targeting Craw Wurm. Cast turn 1
   precombat main. Stop at turn 1 end. Assert Craw Wurm in B's graveyard
   and A hand count 0.
3. `shrinkEndsAtEndOfTurn`: A battlefield 5 Island; A hand the card; B
   battlefield Colossal Dreadmaw. Mode 2 targeting Colossal Dreadmaw. Cast
   turn 1 precombat main. Stop at turn 2 precombat main. Assert Colossal
   Dreadmaw on B's battlefield with power/toughness 6/6.
4. `powerstoneManaCastsArtifactSpell`: A battlefield The Mightstone and
   Weakstone; A hand Mind Stone. Cast Mind Stone turn 1 precombat main
   (only the Powerstone ability can pay). Stop at turn 1 end. Assert Mind
   Stone permanent count 1 for A and The Mightstone and Weakstone tapped.
5. `powerstoneManaCannotCastNonartifactSpell`: A battlefield The Mightstone
   and Weakstone, Forest; A hand Grizzly Bears. On turn 1 precombat main
   check "Cast Grizzly Bears" is NOT playable (the Forest pays {G}, only
   the restricted {C} could pay {1}). Stop at turn 1 end. Assert Grizzly
   Bears in A's hand and permanent count 0.
6. `powerstoneManaPaysActivatedAbility`: A battlefield The Mightstone and
   Weakstone, Mind Stone. Activate Mind Stone's "{1}, {T}, Sacrifice"
   ability turn 1 precombat main (only the Powerstone can pay {1}). Stop
   at turn 1 end. Assert Mind Stone in A's graveyard, A hand count 1, The
   Mightstone and Weakstone tapped.
