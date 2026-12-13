# Coveted Jewel: {6} artifact. When it enters, draw three cards. {T}: Add three mana of any one color. Whenever one or more creatures an opponent controls attack you and aren't blocked, that player draws three cards and gains control of Coveted Jewel. Untap it.

Use this exact header, JUnit 4, and all 6 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedCovetedJewelTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and
`execute()`. Never move, tap, untap, or edit permanents, mana, life, the
library, or the stack directly after setup.

## Setup facts

Player A's turns are 1, 3, ...; player B's are 2, 4, .... A does not draw
on turn 1; B draws on turn 2. Life starts at 20. Drawn cards come from the
default library; assert only hand counts, never drawn identities. Coveted
Jewel costs {6}. "Leatherback Baloth" is a {G}{G}{G} 4/5 creature with no
abilities; casting it with only the Jewel requires the Jewel's ability
(pick the color with `setChoice(player, "Green")` if strict mode asks).
"Grizzly Bears" is 2/2, "Hill Giant" is 3/3, both without abilities. Attack
with `attack(2, playerB, "<name>", playerA)`; block with
`block(2, playerA, "<blocker>", "<attacker>")`. When nothing blocks, declare
no blocks. Control: `assertPermanentCount(player, "Coveted Jewel", n)`;
tapped state: `assertTapped("Coveted Jewel", false)`.

## Methods

1. `etbDrawsThreeCards`: A battlefield 6 Island; A hand Coveted Jewel. Cast
   it turn 1 precombat main. Stop at turn 1 end. Assert A controls Coveted
   Jewel and A hand count 3.
2. `tapsForThreeManaOfOneColor`: A battlefield Coveted Jewel; A hand
   Leatherback Baloth. Cast Leatherback Baloth turn 1 precombat main (only
   the Jewel can pay). Stop at turn 1 end. Assert Leatherback Baloth
   permanent count 1 for A and Coveted Jewel tapped.
3. `unblockedAttackerStealsJewel`: A battlefield Coveted Jewel; A hand
   Leatherback Baloth; B battlefield Grizzly Bears. A casts Leatherback
   Baloth turn 1 precombat main (taps the Jewel). B attacks A with Grizzly
   Bears turn 2; A does not block. Stop at turn 2 postcombat main. Assert
   B controls Coveted Jewel (count 1 for B, 0 for A), Coveted Jewel is
   untapped, B hand count 4 (turn-2 draw plus three), A life 18.
4. `blockedAttackerDoesNotTrigger`: A battlefield Coveted Jewel, Hill
   Giant; B battlefield Grizzly Bears. B attacks A with Grizzly Bears turn
   2; A blocks with Hill Giant. Stop at turn 2 postcombat main. Assert A
   still controls Coveted Jewel (count 1 for A, 0 for B), B hand count 1,
   Grizzly Bears in B's graveyard, A life 20.
5. `multipleUnblockedAttackersTriggerOnce`: A battlefield Coveted Jewel; B
   battlefield Grizzly Bears, Hill Giant. B attacks A with both turn 2; no
   blocks. Stop at turn 2 postcombat main. Assert B controls Coveted Jewel
   and B hand count 4 (one trigger only), A life 15.
6. `stolenJewelTapsForNewController`: A battlefield Coveted Jewel; B
   battlefield Grizzly Bears; B hand Leatherback Baloth. B attacks A with
   Grizzly Bears turn 2; no blocks. B casts Leatherback Baloth turn 2
   postcombat main (only the stolen Jewel can pay). Stop at turn 2 end.
   Assert B controls Coveted Jewel and Leatherback Baloth (count 1 each
   for B), Coveted Jewel tapped, B hand count 4 (one Baloth cast, turn-2
   draw plus three drawn).
