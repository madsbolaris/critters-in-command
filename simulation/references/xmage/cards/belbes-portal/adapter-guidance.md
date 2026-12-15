# Belbe's Portal: {5} artifact. "As Belbe's Portal enters, choose a creature type. {3}, {T}: You may put a creature card of the chosen type from your hand onto the battlefield."

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedBelbesPortalTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `skipInitShuffling()`,
`removeAllCardsFromLibrary(playerA)`, `setStopAt(1, PhaseStep.END_TURN)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup. Player A's turn is 1 (no draw for
A on turn 1).

## Setup facts

A's battlefield has 8 "Mountain" (7 in method 6). A's hand has "Belbe's
Portal" plus the cards listed per method. Cast the Portal for real so its
as-enters choice is made:

```java
castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Belbe's Portal");
setChoice(playerA, "Goblin"); // ChooseCreatureTypeEffect, as it enters
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
activateAbility(1, PhaseStep.PRECOMBAT_MAIN, playerA, "{3}, {T}: You may put");
waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN);
```

The creature type is a `Choice` answered by its description ("Goblin",
"Warrior"), as in pinned `KindredDominanceTest`. On resolution the pinned
`PutCardFromHandOntoBattlefieldEffect.apply` first asks
`player.chooseUse(...)` (answer `setChoice(playerA, true)` or
`setChoice(playerA, false)`), then, only after yes, calls
`player.choose(Outcome.PutCardInPlay, new TargetCardInHand(filter), source,
game)`. The pinned `TestPlayer.choose(Outcome, Target, Ability, Game, Map)`
answers that from the CHOICES queue (`makeChoose`), so pick the hand card with
`setChoice(playerA, "Goblin Piker")` (NOT addTarget). When nothing in hand is
eligible, `makeChoose` returns false without consuming a choice. Queue every
choice before `execute()`, in order: type, yes/no, card.

Card facts: "Goblin Piker" {1}{R} creature — Goblin Warrior 2/1; "Changeling
Outcast" {B} creature — Shapeshifter 1/1 with Changeling (every creature
type); "Llanowar Elves" {G} creature — Elf Druid; "Grizzly Bears" {1}{G}
creature — Bear; "Boggart Birth Rite" {B} Kindred Sorcery — Goblin (a
noncreature card of the Goblin type).

## Exact adapter-local recording hook (methods 1-5)

To prove which hand cards the pinned filter (`FilterCreatureCard` +
`ChosenSubtypePredicate.TRUE`) accepts, record the possible targets of A's
`TargetCardInHand` and then defer to the real TestPlayer. Imports beyond
`mage.constants.PhaseStep`, `mage.constants.Zone`, `org.junit.Test`,
`org.mage.test.player.TestPlayer`: `java.io.Serializable`, `java.util.*`,
`mage.abilities.Ability`, `mage.constants.Outcome`,
`mage.constants.RangeOfInfluence`, `mage.game.Game`, `mage.target.Target`,
`mage.target.common.TargetCardInHand`,
`org.mage.test.player.TestComputerPlayer`, and static `org.junit.Assert.*`.

```java
private final List<List<String>> eligible = new ArrayList<>();

@Override
protected TestPlayer createNewPlayer(String name, RangeOfInfluence range) {
    return new RecordingPlayer(new TestComputerPlayer(name, range));
}

private final class RecordingPlayer extends TestPlayer {
    RecordingPlayer(TestComputerPlayer computer) { super(computer); }
    RecordingPlayer(RecordingPlayer other) { super(other); }
    @Override public TestPlayer copy() { return new RecordingPlayer(this); }
    @Override
    public boolean choose(Outcome outcome, Target target, Ability source, Game game,
                          Map<String, Serializable> options) {
        if (target instanceof TargetCardInHand && getId().equals(playerA.getId())) {
            List<String> names = new ArrayList<>();
            for (UUID id : target.possibleTargets(getId(), source, game)) {
                names.add(game.getCard(id).getName());
            }
            Collections.sort(names);
            eligible.add(names);
        }
        return super.choose(outcome, target, source, game, options);
    }
}
```

Clear `eligible` at the start of each method. After `execute()` assert its
exact contents as stated per method (`assertEquals(Arrays.asList(...),
eligible)`); a declined put never reaches `choose`, so it stays empty.

## Methods

1. `chosenTypeCreatureIsPutOntoTheBattlefield`: hand also "Goblin Piker".
   Type "Goblin"; yes; card "Goblin Piker". Assert
   `assertPermanentCount(playerA, "Goblin Piker", 1)`, `assertHandCount(playerA,
   0)`, `assertTapped("Belbe's Portal", true)`, `assertTappedCount("Mountain",
   true, 8)`, eligible == `[[Goblin Piker]]`, and that the Piker was put, not
   cast: `assertGraveyardCount(playerA, 0)` and no spell was cast beyond the
   Portal — check `currentGame.getState().getWatcher(
   mage.watchers.common.SpellsCastWatcher.class).getSpellsCastThisTurn(
   playerA.getId()).size() == 1`.
2. `onlyCreatureCardsOfTheChosenTypeAreEligible`: hand also "Goblin Piker",
   "Changeling Outcast", "Llanowar Elves", "Grizzly Bears", "Boggart Birth
   Rite". Type "Goblin"; yes; card "Changeling Outcast". Assert eligible ==
   `[[Changeling Outcast, Goblin Piker]]` (Elves, Bears, and the Kindred
   Goblin sorcery are not eligible), `assertPermanentCount(playerA,
   "Changeling Outcast", 1)`, `assertHandCount(playerA, 4)`,
   `assertHandCount(playerA, "Goblin Piker", 1)`.
3. `anyOfTheCreaturesSubtypesMatches`: hand also "Goblin Piker", "Llanowar
   Elves". Type "Warrior" (`setChoice(playerA, "Warrior")` instead of
   "Goblin"); yes; card "Goblin Piker". Assert eligible == `[[Goblin Piker]]`,
   `assertPermanentCount(playerA, "Goblin Piker", 1)`,
   `assertHandCount(playerA, "Llanowar Elves", 1)`.
4. `declineLeavesTheCardInHand`: hand also "Goblin Piker". Type "Goblin";
   `setChoice(playerA, false)`; no card choice. Assert
   `assertPermanentCount(playerA, "Goblin Piker", 0)`,
   `assertHandCount(playerA, "Goblin Piker", 1)`, `assertTapped("Belbe's
   Portal", true)`, `assertTappedCount("Mountain", true, 8)`, eligible empty.
5. `noEligibleCardPutsNothing`: hand also "Llanowar Elves". Type "Goblin";
   yes; no card choice (nothing is eligible; `makeChoose` returns false).
   Assert eligible == `[[]]` (one recorded empty list),
   `assertPermanentCount(playerA, "Llanowar Elves", 0)`,
   `assertHandCount(playerA, "Llanowar Elves", 1)`, `assertTapped("Belbe's
   Portal", true)`.
6. `activationNeedsThreeManaAndTheTap`: A's battlefield has 7 "Mountain" (5 pay
   for the Portal, 2 remain); hand also "Goblin Piker". Cast the Portal with
   type "Goblin" and wait, but do NOT activate. Instead
   `checkPlayableAbility("two mana is not enough", 1, PhaseStep.PRECOMBAT_MAIN,
   playerA, "{3}, {T}: You may put", false)` (six arguments). Assert
   `assertPermanentCount(playerA, "Belbe's Portal", 1)`, `assertTapped("Belbe's
   Portal", false)`, `assertHandCount(playerA, "Goblin Piker", 1)`. This method
   needs no recording hook assertions beyond eligible empty.
