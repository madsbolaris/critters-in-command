# Second Harvest: {2}{G}{G} instant. "For each token you control, create a token that's a copy of that permanent."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedSecondHarvestTest`. Implement all 6 manifest methods (no waivers). Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and `execute()`; never edit game objects, life, or zones directly after setup, never create tokens directly — every token is made by casting a card during the game.

Pinned source facts: the card-local `SecondHarvestEffect` loops over `FilterControlledPermanent` + `TokenPredicate.TRUE` and applies a `CreateTokenCopyTargetEffect` with a `FixedTarget` per token.

Cards: "Raise the Alarm" ({1}{W} instant: two 1/1 white Soldier creature tokens, named "Soldier Token"); "Strike It Rich" ({R} sorcery: create a Treasure token, "Treasure Token"); "Head of the Homestead" ({3}{G/W}{G/W} 3/2 Rabbit Citizen, ETB two 1/1 white Rabbit tokens, "Rabbit Token"); "Grizzly Bears"; "Parallel Lives"; "Anointed Procession". Give A exactly the lands needed (Plains, Mountain, Forest) and cast the token makers first in `PhaseStep.PRECOMBAT_MAIN`, then Second Harvest in `PhaseStep.POSTCOMBAT_MAIN` of the same turn (cast it with `castSpell(turn, step, playerA, "Second Harvest")`, no targets). Count tokens with `assertPermanentCount(player, "<token name>", n)`. Second Harvest ends in A's graveyard.

Do NOT cast Strike It Rich (or any noncreature token maker) while Parallel Lives is on the battlefield (its noncreature behaviour is out of scope here).

Methods:
1. `copiesCreatureAndNoncreatureTokens`: A: 2 Plains, 1 Mountain, 4 Forest; hand Raise the Alarm, Strike It Rich, Second Harvest. Turn 1. Assert Soldier Token 4, Treasure Token 2 (A).
2. `copiesRabbitsAsOneOneWhiteRabbits`: A: 9 Forest; hand Head of the Homestead, Second Harvest. Turn 1. Assert Rabbit Token 4, Head of the Homestead 1, `assertPowerToughness(playerA, "Rabbit Token", 1, 1)`, `assertColor(playerA, "Rabbit Token", ObjectColor.WHITE, true)`.
3. `noTokensCreatesNothing`: A: 4 Forest and Grizzly Bears on the battlefield; hand Second Harvest. Turn 1. Assert Grizzly Bears 1 (A), Second Harvest in A's graveyard, `assertPermanentCount(playerA, 5)` (4 Forests + Bears).
4. `opponentsTokensAreNotCopied`: A: 2 Plains, 4 Forest; hand Raise the Alarm, Second Harvest. B: 2 Plains; hand Raise the Alarm. A casts Raise the Alarm on turn 1; B casts Raise the Alarm on turn 2 (precombat main); A casts Second Harvest on turn 3 precombat main. Stop at turn 3 END_TURN. Assert A Soldier Token 4, B Soldier Token 2.
5. `parallelLivesDoublesEachCreatureCopy`: A: Parallel Lives on the battlefield, 2 Plains, 4 Forest; hand Raise the Alarm, Second Harvest. Turn 1. Raise the Alarm makes 4; each copied twice. Assert Soldier Token 12.
6. `anointedProcessionDoublesEveryCopy`: A: Anointed Procession on the battlefield, 2 Plains, 1 Mountain, 4 Forest; hand Raise the Alarm, Strike It Rich, Second Harvest. Turn 1. Assert Soldier Token 12, Treasure Token 6.
