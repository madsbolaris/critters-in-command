# Demonic Tutor: complete live behavior

Implement all 8 manifest methods as JUnit 4 tests extending CardTestPlayerBase.
Demonic Tutor is a {1}{B} sorcery: search your library for a card, put it into
your hand, then shuffle (no reveal, no discard).

Follow the Gamble adapter pattern: strict choose mode, skipInitShuffling,
removeAllCardsFromLibrary(playerA), then add exactly the library cards each
scenario needs; two Swamps on playerA's battlefield pay {1}{B}. Answer the
search with addTarget(playerA, "<card>") right after castSpell, then
waitStackResolved for playerA. Stop at END_TURN of turn 1 (no draw for playerA).

A test player override counts searches XMage cancels because nothing can be
found (empty library). Assert hand, library and graveyard counts by name, both
life totals at 20, and Demonic Tutor in the graveyard after resolution.
Sorcery timing: checkPlayableAbility("Cast Demonic Tutor") false in turn-1
DECLARE_ATTACKERS (six-argument form) with a creature attacking.
