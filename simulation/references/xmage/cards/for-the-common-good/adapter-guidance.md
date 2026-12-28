# For the Common Good: {X}{X}{G} sorcery. "Create X tokens that are copies of target token you control. Then tokens you control gain indestructible until your next turn. You gain 1 life for each token you control."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedForTheCommonGoodTest`. Implement all 8 manifest methods (no waivers). Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and `execute()`; never edit game objects, life, or zones directly after setup, never create tokens directly — every token is made by casting a card during the game.

Pinned source facts: card-local `ForTheCommonGoodEffect` (`CreateTokenCopyTargetEffect(null, null, false, xValue)` on the target), `TargetPermanent(FilterControlledPermanent("token you control") + TokenPredicate.TRUE)`, `GainAbilityControlledEffect(IndestructibleAbility.getInstance(), Duration.UntilYourNextTurn, StaticFilters.FILTER_PERMANENT_TOKENS)`, `GainLifeEffect(PermanentsOnBattlefieldCount(token you control))`.

Casting: `castSpell(turn, PhaseStep.POSTCOMBAT_MAIN, playerA, "For the Common Good", "<token name>")` with the X announced via `setChoice(playerA, "X=<n>")` (queue it right before or after the castSpell). Cast the token makers in `PhaseStep.PRECOMBAT_MAIN` of the same turn and use `waitStackResolved` if needed. Mana: {X}{X}{G} costs 2X+1 (one green). Players start at 20 life. Check indestructible with `assertAbility(player, "<token name>", IndestructibleAbility.getInstance(), true/false)`. Player A's turns are 1, 3; B's are 2, 4.

Cards: "Raise the Alarm" ({1}{W} instant: two 1/1 white "Soldier Token"s); "Strike It Rich" ({R} sorcery: a "Treasure Token"; never sacrifice it); "Day of Judgment" ({2}{W}{W} sorcery: destroy all creatures); "Grizzly Bears"; "Parallel Lives"; "Anointed Procession". Give each player exactly the lands needed.

Do NOT create noncreature tokens while Parallel Lives is on the battlefield.

Methods:
1. `copiesTargetTokenXTimes`: A: 2 Plains, 5 Forest; hand Raise the Alarm, For the Common Good. Turn 1: Raise the Alarm, then FtCG X=2 targeting "Soldier Token". Stop turn 1 END_TURN. Assert A Soldier Token 4, A life 24, FtCG in A's graveyard.
2. `xZeroStillProtectsAndGainsLife`: A: 2 Plains, 1 Forest; Raise the Alarm then FtCG X=0 targeting "Soldier Token". Assert Soldier Token 2, A life 22, Soldier Token has indestructible.
3. `indestructibleLastsThroughOpponentsTurn`: A: 2 Plains, 3 Forest; hand Raise the Alarm, FtCG. B: 4 Plains, Grizzly Bears on the battlefield, hand Day of Judgment. Turn 1: A casts Raise the Alarm and FtCG X=1 targeting "Soldier Token" (3 Soldiers, life 23). Turn 2: B casts Day of Judgment (PRECOMBAT_MAIN). Stop turn 2 END_TURN. Assert A Soldier Token 3, Grizzly Bears in B's graveyard, A life 23.
4. `indestructibleEndsAtYourNextTurn`: same setup as 3 but B casts Day of Judgment on turn 4 (PRECOMBAT_MAIN) instead. Stop turn 4 END_TURN. Assert A Soldier Token 0, Grizzly Bears in B's graveyard.
5. `copiesAndProtectsNoncreatureTokens`: A: 1 Mountain, 3 Forest; hand Strike It Rich, FtCG. Turn 1: Strike It Rich, then FtCG X=1 targeting "Treasure Token". Assert Treasure Token 2, A life 22, Treasure Token has indestructible.
6. `opponentsTokensAreExcluded`: A: 2 Plains, 3 Forest; hand Raise the Alarm, FtCG. B: 2 Plains; hand Raise the Alarm. Turn 2: B casts Raise the Alarm. Turn 3: A casts Raise the Alarm (PRECOMBAT_MAIN), then FtCG X=1 targeting "Soldier Token" in POSTCOMBAT_MAIN (only A's Soldiers are legal targets). Stop turn 3 END_TURN. Assert A Soldier Token 3, B Soldier Token 2, A life 23, B life 20, `assertAbility(playerB, "Soldier Token", IndestructibleAbility.getInstance(), false)`.
7. `parallelLivesDoublesTheBatchOnce`: A: Parallel Lives on the battlefield, 2 Plains, 5 Forest; Raise the Alarm (makes 4) then FtCG X=2 targeting "Soldier Token" (+4). Assert Soldier Token 8, A life 28.
8. `anointedProcessionDoublesNoncreatureCopies`: A: Anointed Procession on the battlefield, 1 Mountain, 3 Forest; Strike It Rich (makes 2 Treasures) then FtCG X=1 targeting "Treasure Token" (+2). Assert Treasure Token 4, A life 24.
