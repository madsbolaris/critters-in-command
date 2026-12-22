# Swords to Plowshares: complete live behavior

Implement all 5 manifest methods as JUnit 4 tests extending CardTestPlayerBase.
Swords to Plowshares is a {W} instant: "Exile target creature. Its controller gains
life equal to its power."

playerB holds Swords to Plowshares with a Plains and casts it in turn-1
PRECOMBAT_MAIN (or on its own turn 2 for its own creature) with
`castSpell(turn, MAIN, playerB, "Swords to Plowshares", "<creature>")`.
Helper permanents put directly onto the battlefield with addCard: Grizzly Bears (2/2),
Ornithopter (0/2), Sol Ring (noncreature). The pump scenario has playerA cast Giant
Growth (Forest) on its Grizzly Bears first and let it resolve
(waitStackResolved) before playerB responds in the same main phase.
Untargetable situations use the six-argument checkPlayableAbility with false.
Assert exile zones (assertExileCount), battlefield, graveyards and both life totals
(starting 20); strict choose mode; stop at END_TURN.
