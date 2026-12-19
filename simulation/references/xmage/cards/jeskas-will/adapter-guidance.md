# Jeska's Will: {2}{R} sorcery. "Choose one. If you control a commander as you cast this spell, you may choose both instead. • Add {R} for each card in target opponent's hand. • Exile the top three cards of your library. You may play them this turn."

Extend `org.mage.test.serverside.base.CardTestCommanderDuelBase` (supplied in
metadata), package `org.mage.test.cards.cic`, JUnit 4, class
`CicGeneratedJeskasWillTest`. Implement all 8 manifest methods (no waivers).
Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`, and
`execute()`; never move/tap/edit game objects directly after setup.

CRITICAL: the base loads CommanderDuel.dck with a default commander. Define a
public no-argument constructor that calls `super()` then sets
`deckNameA = "RB Aggro.dck"` and `deckNameB = "RB Aggro.dck"` BEFORE players are
created. A's commander is "Kalonian Tusker" ({G}{G} 3/3): register it with
`addCard(Zone.COMMAND, playerA, "Kalonian Tusker", 1)`. ONLY in methods that cast
the commander, give A exactly two "Forest" (they pay {G}{G} exactly); in methods
that never cast it, give A NO Forest at all and leave the commander in the
command zone.

## Setup facts

Commander duel (life 40). A's turn is 1, B's turn is 2. To control a commander, A
casts it from the command zone first: `castSpell(1, PhaseStep.PRECOMBAT_MAIN,
playerA, "Kalonian Tusker")` then `waitStackResolved(1,
PhaseStep.PRECOMBAT_MAIN, playerA)`. A always has "Jeska's Will" in hand and
exactly three "Mountain" on the battlefield (they pay {2}{R} exactly; a commander
cast uses the two Forests, never a Mountain). `removeAllCardsFromLibrary(playerA)`
then put exactly the library cards a method needs with `addCard(Zone.LIBRARY,
playerA, ...)` (the order added makes the LAST added card the top; use
`skipInitShuffling()`). Clear B's hand of the deck's cards first with
`removeAllCardsFromHand(playerB)` and give B exactly the hand a method needs
(`addCard(Zone.HAND, playerB, "Island", n)` style; a card in B's hand only as a
counted card, never cast).

## Modes and targets

The spell is cast with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jeska's
Will")`. Choose modes with `setModeChoice(playerA, "1")` (the mana mode) and/or
`setModeChoice(playerA, "2")` (the exile mode); when only one mode is wanted but
XMage offers a second selection (the commander condition holds) skip it with
`TestPlayer.MODE_SKIP`. The mana mode's target is the opponent: `addTarget(playerA,
playerB)` (a `TestPlayer` argument). If the harness needs a different input
sequence, discover it from the pinned `TestPlayer` and keep strict choose mode.

## Observing mana and played cards

To prove the {R} amount, spend it: with all three Mountains tapped for the spell,
A casts "Shock" ({R}, 2 damage to any target) once per {R} added, targeting B
(`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerB)`), so B's
life 40 drops by 2 per Shock; give A exactly that many Shocks in hand and assert
`assertLife(playerB, 40 - 2 * n)` and all Shocks in A's graveyard, with no
untapped source of mana but the pool. Cards that were exiled are played with
`playLand(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Forest")` (a land) or
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Grizzly Bears")`; for a spell cast
from exile use mana A has available (the pool from the first mode or an untapped
land); use "Grizzly Bears" ({1}{G}) or "Memnite" ({0}) as exiled spells, "Forest" or
"Island" as exiled lands. Assert exile with `assertExileCount(playerA, "Card",
n)`.

## Methods

1. `firstModeAddsRedPerCardInOpponentsHand`: A hand Jeska's Will and one "Shock"
   per card in B's hand (give A three Shocks). B hand: exactly three "Island". A
   library: any five Islands. Choose mode 1 only (no commander), target playerB.
   Then A casts Shock at playerB three times. Assert `assertLife(playerB, 34)`,
   Shocks 3 in A's graveyard, B's hand count 3, `assertExileCount(playerA, 0)`.
   A's own other cards in hand are not counted: also leave one extra "Island" in
   A's hand and assert it is still in hand.
2. `firstModeWithEmptyOpponentHandAddsNothing`: B's hand empty. A hand Jeska's
   Will, "Memnite", "Shock". Mode 1 targeting playerB; then try nothing from the
   pool. Assert B life 40, Shock still in A's hand, `assertTappedCount("Mountain",
   true, 3)`, `assertExileCount(playerA, 0)`. (The mana mode is legal with an empty
   hand; it just adds nothing.)
3. `secondModeExilesTopThreeAndTheyMayBePlayed`: A library (top first): "Forest",
   "Memnite", "Island", "Grizzly Bears" (four cards; the Bears is the fourth). A
   plays the exiled Forest as the land drop and casts the exiled Memnite ({0}); the
   Island stays exiled and the Bears stays in the library. Mode 2 only. Assert
   Forest on battlefield 1, Memnite on battlefield 1, `assertExileCount(playerA,
   "Island", 1)`, `assertLibraryCount(playerA, 1)`, `assertHandCount(playerA,
   "Grizzly Bears", 0)`, B's life 40, no mana floated (Mountains tapped 3).
4. `exiledCardsCannotBePlayedAfterTheTurnEnds`: same library; mode 2 only on turn
   1; play nothing; on turn 3 (A's next turn) A tries nothing and the exiled cards
   stay: assert `assertExileCount(playerA, 3)` after `setStopAt(3,
   PhaseStep.PRECOMBAT_MAIN)` and that none of the three are on the battlefield or
   in hand (A's turn-3 draw takes the library's last card only).
5. `withoutACommanderOnlyOneModeCanBeChosen`: commander left in the command zone,
   no Forests. Choose mode 1 and mode 2 both is NOT possible: cast with only mode
   2 selected and the second mode selection skipped, and assert that only the exile
   mode happened: three cards exiled, no mana added (A's Shock stays uncast), and
   `assertCommandZoneCount(playerA, "Kalonian Tusker", 1)`. Do not try to force an
   illegal both-modes selection through the harness.
6. `bothModesWithACommanderYouControl`: A casts the commander on turn 1 first (two
   Forests, then wait for it to resolve), then Jeska's Will with both modes (mode 1
   targeting playerB with exactly two cards in B's hand, mode 2). A has two Shocks:
   cast both at playerB afterwards. Assert `assertLife(playerB, 36)`, both Shocks
   in A's graveyard, `assertExileCount(playerA, 3)` (top three, none played),
   Kalonian Tusker on A's battlefield 1.
7. `onlyOneModeWithACommanderIsStillLegal`: commander on the battlefield as in 6, B
   has two cards in hand, A has two Shocks; cast Jeska's Will choosing only mode 1
   (skip the second selection with MODE_SKIP), two Shocks at playerB. Assert
   `assertLife(playerB, 36)` and `assertExileCount(playerA, 0)`.
8. `secondModeWithShortLibraryExilesWhatIsThere`: A library exactly two cards:
   "Island" and "Memnite" (top). Mode 2 only. Both are exiled and A casts the
   Memnite from exile. Assert `assertLibraryCount(playerA, 0)`, Memnite on
   battlefield 1, `assertExileCount(playerA, "Island", 1)`, no loss from drawing
   (A's turn 1 has no draw; stop at turn 1 end).
