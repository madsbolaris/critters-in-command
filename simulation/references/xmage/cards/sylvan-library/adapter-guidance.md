# Sylvan Library: {1}{G} enchantment. "At the beginning of your draw step, you may draw two additional cards. If you do, choose two cards in your hand drawn this turn. For each of those cards, pay 4 life or put the card on top of your library."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedSylvanLibraryTest extends CardTestPlayerBase {
```

Pinned source facts: `BeginningOfDrawTriggeredAbility(new SylvanLibraryEffect(), true)`
(optional: the "use ability?" question is a `setChoice(playerA, true/false)`); the effect
draws two, then `controller.choose(outcome, TargetCardInHand(2, filter), source, game)`
chooses two cards drawn this turn (answer with `setChoice(playerA, "<card name>")` once per
card, or the harness's equivalent - check `TestPlayer.choose` for how a multi-card
`TargetCardInHand` is answered), then for each chosen card, only if the player has at least
4 life, `chooseUse` "Pay 4 life for ...?" (`setChoice(playerA, true)` pays, `false` puts it
back). With less than 4 life no pay question is asked.

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`, `setStopAt(...)`, and
`execute()`; never edit game objects, life, hands or libraries directly after setup (setup
via `addCard` and `setLife` before `execute()` is fine). Player A's draw steps are on turns
3, 5, ... (A skips the turn-1 draw); player B's are on turns 2, 4, ....

Setup for A (all methods): "Sylvan Library" on A's battlefield. Remove A's default library
(`removeAllCardsFromLibrary(playerA)`) and add exactly three different cards to A's library,
e.g. "Island", "Swamp", "Mountain"; work out from the harness which is on top (the first
card drawn on turn 3 is the normal draw; the next two are the additional draws). Use
`assertHandCount`, `assertLibraryCount`, `assertLife`, and per-name hand checks
(`assertHandCount(playerA, "<name>", n)`).

Methods (stop at `setStopAt(3, PhaseStep.PRECOMBAT_MAIN)` unless stated):

1. `decliningDrawsOnlyTheNormalCard`: answer no to the trigger. A hand 1, library 2, life 20.
2. `drawTwoPutBothBack`: yes; choose the two additional cards; do not pay for either. A hand 1
   (the normal-draw card), library 2, life 20.
3. `drawTwoPayForBoth`: yes; choose the two additional cards; pay for both. A hand 3,
   library 0, life 12.
4. `payForOnePutOneBack`: yes; choose the two additional cards; pay for the first, put the
   second back. A hand 2, library 1, life 16.
5. `theNormalDrawCanBePutBack`: yes; choose the normal-draw card and the first additional
   card; put both back. A hand 1 holding exactly the second additional card, library 2, life 20.
6. `withLessThanFourLifeBothGoBack`: `setLife(playerA, 3)` in setup; yes; choose the two
   additional cards; queue no pay answers. A hand 1, library 2, life 3.
7. `opponentsDrawStepDoesNotTrigger`: do not remove B's library. Stop at
   `setStopAt(2, PhaseStep.PRECOMBAT_MAIN)`; queue no choices. Assert A hand 0, A library 3,
   A life 20, B hand 1.
