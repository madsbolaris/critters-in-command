# Aura Shards: {1}{G}{W} enchantment. "Whenever a creature you control enters, you may destroy target artifact or enchantment."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedAuraShardsTest`. Implement all 7 manifest methods. Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and `execute()`; never edit game objects directly after setup, never tap or untap directly.

Pinned source facts: `EntersBattlefieldControlledTriggeredAbility(Zone.BATTLEFIELD, new DestroyTargetEffect(), StaticFilters.FILTER_PERMANENT_CREATURE, true)` with `addTarget(new TargetPermanent(StaticFilters.FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT))`. The last `true` makes the trigger OPTIONAL. The target is chosen as the trigger is put on the stack (`addTarget(playerA, "<name>")`), and the optional use is asked with `setChoice(playerA, true)` (use it) or `setChoice(playerA, false)` (decline). Queue exactly the answers the engine asks for; if strict mode reports a missing or unused answer, fix only the order or presence of those two answers.

Setup unless stated: A has "Aura Shards" and 2 "Forest" on the battlefield and "Grizzly Bears" ({1}{G} 2/2) in hand; B has "Mind Stone" (noncreature artifact) and "Glorious Anthem" (enchantment) on the battlefield. Cast with `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "<name>")` and stop with `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)` (everything has resolved by then).

Methods:
1. `creatureEntersDestroysArtifact`: cast Grizzly Bears; target "Mind Stone", choice true. `assertPermanentCount(playerB, "Mind Stone", 0)`, `assertPermanentCount(playerB, "Glorious Anthem", 1)`, `assertGraveyardCount(playerB, "Mind Stone", 1)`, `assertPermanentCount(playerA, "Grizzly Bears", 1)`.
2. `creatureEntersDestroysEnchantment`: cast Grizzly Bears; target "Glorious Anthem", choice true. Anthem 0 on the battlefield, Mind Stone 1.
3. `mayDeclineToDestroy`: cast Grizzly Bears; target "Mind Stone", choice false. Mind Stone 1, Glorious Anthem 1.
4. `noncreatureDoesNotTrigger`: A's hand is "Mind Stone" instead of Grizzly Bears (cast it with the 2 Forests); no target, no choice. `assertPermanentCount(playerA, "Mind Stone", 1)`, B's Mind Stone and Glorious Anthem 1 each.
5. `opponentsCreatureDoesNotTrigger`: Grizzly Bears is in B's hand and B has 2 "Forest"; `castSpell(2, PhaseStep.PRECOMBAT_MAIN, playerB, "Grizzly Bears")`, stop at `setStopAt(2, PhaseStep.POSTCOMBAT_MAIN)`; no target, no choice. B's Mind Stone and Glorious Anthem 1 each, `assertPermanentCount(playerB, "Grizzly Bears", 1)`.
6. `eachCreatureTokenTriggers`: A has "Plains" and "Forest" (instead of 2 Forests) and "Raise the Alarm" ({1}{W} instant: create two 1/1 white Soldier creature tokens) in hand instead of Grizzly Bears. Cast it; two Aura Shards triggers: targets "Mind Stone" and "Glorious Anthem" (one each), both choices true. Both are destroyed; `assertPermanentCount(playerA, "Soldier Token", 2)`.
7. `canDestroyItself`: B has no permanents. Cast Grizzly Bears; target "Aura Shards", choice true. `assertPermanentCount(playerA, "Aura Shards", 0)`, `assertGraveyardCount(playerA, "Aura Shards", 1)`.
