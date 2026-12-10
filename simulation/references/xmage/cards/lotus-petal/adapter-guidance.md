Import `org.mage.test.serverside.base.CardTestPlayerBase` exactly.
Lotus Petal costs {0}. Its mana cost is `{T}, Sacrifice Lotus Petal` and adds
ONE mana of any of the five colors. Use ability prefix `{T}, Sacrifice`,
strict choices and `setChoice(playerA, "Green")` (or the scenario's color).
Use Upwelling. Assert exactly one chosen mana, zero other colors, no Petal
permanent, and exactly one Petal in graveyard. Never assertTappedCount on the
Petal AFTER sacrifice because the harness throws when a permanent is absent.
For already tapped, use the opponent's real Twiddle targeting Petal with
boolean true to tap it, resolve fully, then checkPlayableAbility false. Petal
must remain on battlefield tapped, not sacrificed, and mana pool stays zero.
For Pithing Needle, playerA first produces blue from a separate Island, casts
Needle on its own main phase naming Lotus Petal, resolves it, then activates
Petal. Artifact spells cannot be cast during an opponent's turn without flash.
For the new-artifact scenario cast the Petal from hand with no mana sources,
then activate immediately. Assert unchanged life 20 and all cost/effect zones.
Use player-specific stack waits and stop at turn 1 POSTCOMBAT_MAIN.

Required exact signatures:
import `mage.constants.ManaType`; use
`assertManaPool(playerA, ManaType.GREEN, 1)` and
`assertManaPool(playerA, ManaType.COLORLESS, 0)`. Never pass "Green", "G",
or any String as the second assertManaPool argument. Color-name strings are
ONLY for setChoice. Every helper must take ManaType, not String, for assertions.
`checkPlayableAbility("description", 1, PhaseStep.POSTCOMBAT_MAIN, playerA,
"{T}, Sacrifice", false)` has exactly six arguments in this order.
Do not call UUID-based currentGame APIs with playerA/playerB objects. Use the
harness assertManaPool/assertPermanentCount/assertGraveyardCount/assertLife.
For tapping with Twiddle: `setChoice(playerB, true)`, then
`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Twiddle", "Lotus Petal")`,
then `waitStackResolved(1, PhaseStep.PRECOMBAT_MAIN, playerB)`. All on turn 1.
