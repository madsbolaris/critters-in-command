# Eladamri's Call: complete live behavior

Implement all 7 manifest methods as JUnit 4 tests extending CardTestPlayerBase.
Eladamri's Call is a {G}{W} instant: search your library for a creature card,
reveal it, put it into your hand, then shuffle (no discard).

Follow the Demonic Tutor adapter pattern: strict choose mode, skipInitShuffling,
removeAllCardsFromLibrary(playerA), then add exactly the library cards each
scenario needs; one Forest and one Plains on playerA's battlefield pay {G}{W}.
Answer the search with addTarget(playerA, "<card>") right after castSpell, then
waitStackResolved for playerA. Stop at END_TURN of turn 1 (no draw for playerA).
Library cards: "Grizzly Bears" (creature), "Ornithopter" (artifact creature),
"Sol Ring" (noncreature artifact), "Island" (land).

1. tutorsACreatureIntoHand: library Grizzly Bears, Island, Sol Ring; find
   Grizzly Bears. Assert it is in hand (count 1), Island and Sol Ring still in the
   library, Eladamri's Call in the graveyard.
2. tutorsAnArtifactCreatureIntoHand: library Ornithopter, Sol Ring; find
   Ornithopter; assert it is in hand and Sol Ring stays in the library.
3. noncreatureCardsCannotBeFound: library Island and Sol Ring only. The search
   has no legal card: answer with addTarget(playerA, TestPlayer.TARGET_SKIP)
   (import org.mage.test.player.TestPlayer) or no target. Assert hand count 0,
   library count 2 (Island and Sol Ring), Eladamri's Call in the graveyard.
4. tutoredCardIsRevealed: library Grizzly Bears; find it. Use a TestPlayer
   subclass override of `revealCards(Ability source, String titleSuffix, Cards
   cards, Game game, boolean postToLog)` (or check the game log) to record the
   revealed card names; assert "Grizzly Bears" was revealed exactly once.
5. otherHandCardsAreKept: playerA also has "Silvercoat Lion" in hand; library
   Grizzly Bears; find it. Assert hand counts Silvercoat Lion 1 and Grizzly
   Bears 1, total hand count 2, graveyard has only Eladamri's Call.
6. costsGreenAndWhite: assert both lands are tapped after casting
   (assertTapped("Forest", true), assertTapped("Plains", true)) and both life
   totals are 20.
7. castInCombat: playerA has a "Silvercoat Lion" on the battlefield; on turn 1
   attack with it (attack(1, playerA, "Silvercoat Lion")) and cast Eladamri's
   Call at PhaseStep.DECLARE_ATTACKERS (castSpell(1,
   PhaseStep.DECLARE_ATTACKERS, playerA, "Eladamri's Call")), finding Grizzly
   Bears. Assert Grizzly Bears in hand and the spell in the graveyard.
