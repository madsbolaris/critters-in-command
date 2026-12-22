# Counterspell: complete live behavior

Implement all 6 manifest methods as JUnit 4 tests extending CardTestPlayerBase.
Counterspell is a {U}{U} instant: "Counter target spell."

playerB holds Counterspell with two Islands and responds to playerA's spells in turn-1
PRECOMBAT_MAIN with `castSpell(1, MAIN, playerB, "Counterspell", "<spell>", "<spell>")`
(target and spell-on-stack clause). Helper spells: Shock (playerA, Mountain),
Grizzly Bears (two Forests), Abrupt Decay (can't be countered; Forest + Swamp, on
playerB's Sol Ring), Memnite. Own-spell scenarios run on playerB's turn 2.
Untargetable situations use the six-argument checkPlayableAbility with false.
Assert graveyards, battlefield, tapped Islands and life totals; strict choose
mode; stop at END_TURN.
