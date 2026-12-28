# Jacked Rabbit: {X}{1}{W} 1/2 Rabbit Warrior. "Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.) Whenever Jacked Rabbit attacks, create a number of 1/1 white Rabbit creature tokens equal to Jacked Rabbit's power."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedJackedRabbitTest`. Implement all 7 manifest methods. Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and `execute()`; never edit game objects directly after setup, never tap or untap directly, never draw directly.

Pinned source facts: `this.addAbility(new RavenousAbility())` (`EntersBattlefieldWithXCountersEffect(P1P1)` plus an intervening-if "X is 5 or more" ETB draw) and `AttacksTriggeredAbility(new CreateTokenEffect(new RabbitToken(), SourcePermanentPowerValue.NOT_NEGATIVE))`. Rabbit tokens are named "Rabbit Token". Announce X with `setChoice(playerA, "X=<n>")` right after `castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Jacked Rabbit")`. Attack with `attack(3, playerA, "<name>")` on turn 3 (the creature is no longer summoning sick).

Setup unless stated: A has 8 "Plains" on the battlefield and "Jacked Rabbit" in hand; A also has "Grizzly Bears" on the battlefield. Check counters with `assertCounterCount(playerA, "Jacked Rabbit", CounterType.P1P1, n)` and size with `assertPowerToughness`.

Methods:
1. `xZeroEntersWithNoCounters`: X=0. Stop at `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`. 1/2, 0 counters, `assertHandCount(playerA, 0)`.
2. `xThreeEntersWithThreeCounters`: X=3. 4/5, 3 counters, hand 0.
3. `xFourDoesNotDraw`: X=4. 5/6, 4 counters, hand 0.
4. `xFiveDrawsACard`: X=5; A's library has 3 "Plains" (`addCard(Zone.LIBRARY, playerA, "Plains", 3)`). 6/7, 5 counters, `assertHandCount(playerA, 1)`.
5. `attackCreatesRabbitsEqualToPower`: X=2 on turn 1; `attack(3, playerA, "Jacked Rabbit")`. Stop at `setStopAt(3, PhaseStep.END_COMBAT)`. `assertPermanentCount(playerA, "Rabbit Token", 3)`.
6. `attackWithXZeroCreatesOneRabbit`: X=0 on turn 1; attack on turn 3 as in 5. `assertPermanentCount(playerA, "Rabbit Token", 1)`.
7. `otherCreatureAttackingDoesNotTrigger`: X=1 on turn 1; on turn 3 only "Grizzly Bears" attacks. Stop at turn 3 END_COMBAT. `assertPermanentCount(playerA, "Rabbit Token", 0)`, `assertPermanentCount(playerA, "Jacked Rabbit", 1)`.
