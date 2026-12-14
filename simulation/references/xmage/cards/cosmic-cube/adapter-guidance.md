# Cosmic Cube: {5} artifact. "Ward {2}. Whenever you attack, look at the top six cards of your library. You may cast a spell from among them with mana value less than or equal to the greatest power among attacking creatures you control without paying its mana cost. Put the rest on the bottom of your library in a random order."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.player.TestPlayer;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCosmicCubeTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)` and `execute()`. Methods 1-4
also call `removeAllCardsFromLibrary(playerA)` and `skipInitShuffling()`
during setup, then add A's library cards as stated. Never move, tap, untap, or
edit permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1 (no draw step for A on turn 1); player B's turn is 2; A's
next turn is 3 (A draws then). Permanents added with
`addCard(Zone.BATTLEFIELD, ...)` are not summoning sick. Player A controls no
lands in any method, so every spell A casts in methods 1-4 is cast without
paying its mana cost.

**Library order**: **the pinned test game shuffles every library at game start
unless the method calls `skipInitShuffling()`** — methods 1-4 must call it.
With it, each `addCard(Zone.LIBRARY, playerA, ...)` goes on top of the library
in call order, so **the last card added is the top card**. This guidance lists
every library top card first; add them in the reverse order. A's library
contains only the cards listed.

**Combat**: `attack(1, playerA, "<creature>")` once per attacker. Player B
controls no creatures in methods 1-4, so nothing blocks.

**The attack trigger** (`AttacksWithCreaturesTriggeredAbility(effect, 1)`,
`CosmicCubeEffect` -> pinned `CardUtil.castSpellWithAttributes`): the trigger
has no target and no "may" question of its own. On resolution the effect
computes the castable cards among the top six (mana value <= greatest attacking
power; lands are never castable).
- **Two or more castable cards**: A is asked to pick one with `player.choose(...,
  new TargetCard(0, 1, Zone.ALL, ...))` — a card *choice*, answered from the
  choices queue with `setChoice(playerA, "<card name>")`, **never `addTarget`**.
  Then A is asked the yes/no question "Cast spell without paying its mana cost
  (...)?", answered with `setChoice(playerA, true)` or `setChoice(playerA,
  false)`.
- **Exactly one castable card**: no card choice; only the yes/no question
  (`setChoice(playerA, true/false)`).
- **No castable card**: nothing is asked; queue nothing.
Queue every choice before `execute()`, in the order above.

**Ward** (`WardAbility(new ManaCostsImpl<>("{2}"), false)`): when B's spell
targets Cosmic Cube, ward triggers under A (no target, no question to A). On
resolution the pinned `CounterUnlessPaysEffect` asks the **spell's controller
(player B)** the yes/no question "Pay {2}?" — answer it with
`setChoice(playerB, true)` or `setChoice(playerB, false)`. The pinned mana
cost's `canPay` is true even without mana, so the question is asked even when
B cannot pay; then `setChoice(playerB, true)` tries to pay, fails, and the
spell is countered (the pinned `DisguiseTest` ward pattern). Cast B's spell
with `castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", "Cosmic
Cube")` (B's own turn).

Card facts: "Grizzly Bears" (2/2 creature, {1}{G}), "Silvercoat Lion" (2/2 creature, {1}{W}), "Hill Giant" (3/3 creature,
{3}{R}), "Ornithopter" (0/2 artifact creature with flying, {0}), "Memnite" (1/1
artifact creature, {0}), "Ichor Wellspring" ({2} artifact: "When this enters or
is put into a graveyard from the battlefield, draw a card"), "Bronze Sable" ({2}
2/1 artifact creature), "Juggernaut" ({4} 5/3 artifact creature), "Divination"
({2}{U} sorcery), "Craw Wurm" ({4}{G}{G} 6/4 creature), "Forest" (land),
"Shatter" ({1}{R} instant: destroy target artifact), "Mountain" (land).

## Methods

1. `attackCastsChosenSpellFreeAndBottomsTheRest`: A battlefield: Cosmic Cube,
   Grizzly Bears, Hill Giant. A library top first: Ichor Wellspring, Forest,
   Juggernaut, Divination, Craw Wurm, Bronze Sable, then Memnite (seventh, not
   looked at). Attack with Grizzly Bears and Hill Giant (greatest power 3:
   Ichor Wellspring, Divination, and Bronze Sable are castable). Queue
   `setChoice(playerA, "Ichor Wellspring")`, `setChoice(playerA, true)`. Ichor
   Wellspring resolves and its enters trigger draws the new top card, Memnite.
   `setStopAt(1, PhaseStep.END_TURN)`. Assert Ichor Wellspring on A's
   battlefield (count 1), `assertHandCount(playerA, "Memnite", 1)` and hand
   count 1, A library count 5 with Forest, Juggernaut, Divination, Craw Wurm,
   Bronze Sable each `assertLibraryCount(playerA, "<name>", 1)`, A graveyard
   count 0, B life 15.
2. `greatestPowerIsNotTheSumOfAttackers`: A battlefield: Cosmic Cube, Grizzly
   Bears, Silvercoat Lion. A library top first: Juggernaut, Forest, Craw Wurm,
   Divination (only four cards). Attack with Grizzly Bears and Silvercoat
   Lion. Greatest power is 2 (their total 4 would allow Juggernaut): nothing is castable,
   nothing is asked, queue nothing. `setStopAt(1, PhaseStep.END_TURN)`. Assert
   0 Juggernaut on A's battlefield, A library count 4 (Juggernaut, Forest, Craw
   Wurm, Divination each count 1), A hand count 0, B life 16.
3. `zeroPowerAttackerAllowsOnlyManaValueZero`: A battlefield: Cosmic Cube,
   Ornithopter. A library top first: Bronze Sable, Memnite, Forest. Attack
   with Ornithopter (power 0: only Memnite is castable, so only the yes/no
   question is asked). Queue `setChoice(playerA, true)`. `setStopAt(1,
   PhaseStep.END_TURN)`. Assert Memnite on A's battlefield (count 1), 0 Bronze
   Sable on A's battlefield, A library count 2 (Bronze Sable and Forest each
   count 1), B life 20.
4. `mayDeclineTheCast`: same battlefield and library as method 1. Attack with
   Grizzly Bears and Hill Giant. Queue `setChoice(playerA, "Ichor
   Wellspring")`, `setChoice(playerA, false)`. All six go to the bottom, so on
   turn 3 A draws Memnite. `setStopAt(3, PhaseStep.PRECOMBAT_MAIN)`. Assert 0
   Ichor Wellspring on A's battlefield, `assertHandCount(playerA, "Memnite",
   1)` and hand count 1, A library count 6 (Ichor Wellspring count 1), B life
   15.
5. `wardCountersWhenTheOpponentCannotPay`: A battlefield: Cosmic Cube. B
   battlefield: Mountain x2. B hand: Shatter. `castSpell(2,
   PhaseStep.PRECOMBAT_MAIN, playerB, "Shatter", "Cosmic Cube")`; queue
   `setChoice(playerB, true)` (B tries to pay with no untapped land left).
   `setStopAt(2, PhaseStep.END_TURN)`. Assert Cosmic Cube on A's battlefield
   (count 1), 0 Cosmic Cube in A's graveyard, Shatter in B's graveyard (count
   1), `assertTappedCount("Mountain", true, 2)`.
6. `wardPaidLetsTheSpellResolve`: as method 5 but B battlefield: Mountain x4;
   queue `setChoice(playerB, true)`. Assert 0 Cosmic Cube on A's battlefield,
   Cosmic Cube in A's graveyard (count 1), Shatter in B's graveyard,
   `assertTappedCount("Mountain", true, 4)`.
7. `wardDeclinedCountersTheSpell`: as method 6 (Mountain x4) but queue
   `setChoice(playerB, false)`. Assert Cosmic Cube on A's battlefield (count
   1), Shatter in B's graveyard (count 1), `assertTappedCount("Mountain", true,
   2)` and `assertTappedCount("Mountain", false, 2)`.
