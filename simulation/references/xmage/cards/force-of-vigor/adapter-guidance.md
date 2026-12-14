# Force of Vigor: {2}{G}{G} instant. "If it's not your turn, you may exile a green card from your hand rather than pay this spell's mana cost. Destroy up to two target artifacts and/or enchantments."

Use this exact header, JUnit 4, and all 7 manifest methods (no waivers):

```java
package org.mage.test.cards.cic;
import org.mage.test.serverside.base.CardTestPlayerBase;
public class CicGeneratedForceOfVigorTest extends CardTestPlayerBase {
```

Every method calls `setStrictChooseMode(true)`, `setStopAt(<turn>, PhaseStep.END_TURN)`, and `execute()`. Never move, tap, untap, or edit permanents, mana, life, the library, or the stack directly after setup.

## Setup facts

Player A's turn is 1, player B's turn is 2. A always has "Force of Vigor" in hand. B's permanents: "Sol Ring" (artifact), "Glorious Anthem" (enchantment), "Ornithopter" (0/2 artifact creature), "Darksteel Relic" (indestructible artifact) — add only those a method names. Two targets are given with `^`: `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "Sol Ring^Glorious Anthem")`.

Casting normally on A's own turn: A has four "Forest" on the battlefield; there is no cost choice on A's turn (the alternative cost's condition is false), so add no `setChoice` for it.

Casting on B's turn (turn 2) for the alternative cost: A has NO lands. Cast with `castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerA, "Force of Vigor", "<targets>")`, then answer XMage's cost choice `setChoice(playerA, "Cast with alternative cost: Exile a green card from your hand")` (prefix match), then choose the card to exile with `setChoice(playerA, "<green card name>")`. Use `assertExileCount(playerA, "<name>", 1)` for the exiled card.

## Methods

1. `destroysTwoTargets`: four Forests; B's Sol Ring and Glorious Anthem. Cast on turn 1 targeting both. Assert Sol Ring and Glorious Anthem in B's graveyard (each 1), Force of Vigor in A's graveyard 1, `assertTappedCount("Forest", true, 4)`.
2. `destroysOneTarget`: four Forests; B's Sol Ring and Glorious Anthem. Cast on turn 1 targeting only "Glorious Anthem". Assert Glorious Anthem in B's graveyard 1, Sol Ring on B's battlefield 1.
3. `destroysArtifactCreature`: four Forests; B's Ornithopter. Cast on turn 1 targeting "Ornithopter". Assert Ornithopter in B's graveyard 1.
4. `indestructibleArtifactSurvives`: four Forests; B's Darksteel Relic and Sol Ring. Cast on turn 1 targeting "Darksteel Relic^Sol Ring". Assert Darksteel Relic on B's battlefield 1 and Sol Ring in B's graveyard 1.
5. `exileGreenCardOnOpponentsTurn`: no lands; A's hand also "Llanowar Elves"; B's Sol Ring and Glorious Anthem. Cast on turn 2 for the alternative cost exiling "Llanowar Elves", targeting both. Assert Sol Ring and Glorious Anthem in B's graveyard, `assertExileCount(playerA, "Llanowar Elves", 1)`, Force of Vigor in A's graveyard 1, A's hand count 0.
6. `exileMulticolorGreenCard`: no lands; A's hand also "Ghor-Clan Rampager" (red and green); B's Sol Ring. Cast on turn 2 for the alternative cost exiling "Ghor-Clan Rampager", targeting "Sol Ring". Assert Sol Ring in B's graveyard 1, `assertExileCount(playerA, "Ghor-Clan Rampager", 1)`.
7. `ownTurnPaysManaCost`: four Forests; A's hand also "Llanowar Elves"; B's Sol Ring. Cast on turn 1 (no cost choice) targeting "Sol Ring". Assert Sol Ring in B's graveyard 1, `assertTappedCount("Forest", true, 4)`, `assertHandCount(playerA, "Llanowar Elves", 1)`, `assertExileCount(playerA, 0)`.
