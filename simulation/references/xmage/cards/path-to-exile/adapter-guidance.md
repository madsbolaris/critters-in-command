# Path to Exile: complete live behavior

Implement all 5 manifest methods as JUnit 4 tests extending CardTestPlayerBase.
Path to Exile is a {W} instant: "Exile target creature. Its controller may search
their library for a basic land card, put that card onto the battlefield tapped, then
shuffle."

playerB holds Path to Exile with a Plains and casts it in turn-1 PRECOMBAT_MAIN (or on
its own turn 2 for its own creature) with
`castSpell(turn, MAIN, playerB, "Path to Exile", "<creature>")`.
Helper permanents put directly onto the battlefield with addCard: Grizzly Bears, Sol
Ring (noncreature). Put a Forest into the searching player's library with
addCard(Zone.LIBRARY, ...). The search prompt is a yes/no (setChoice(player, true or
false)) followed by addTarget(player, "Forest") for the library pick. Assert the
fetched Forest is on the right player's battlefield and tapped (assertTapped), exile
counts, graveyards and life totals; strict choose mode; stop at END_TURN.
Untargetable situations use the six-argument checkPlayableAbility with false.
