# Sarkhan Unbroken: complete live behavior

Implement all 11 manifest methods as JUnit 4 tests extending CardTestPlayerBase
(package org.mage.test.cards.cic, class CicGeneratedSarkhanUnbrokenTest).
Sarkhan Unbroken is a {2}{G}{U}{R} legendary planeswalker, loyalty 4:
"+1: Draw a card, then add one mana of any color." "-2: Create a 4/4 red
Dragon creature token with flying." "-8: Search your library for any number of
Dragon creature cards, put them onto the battlefield, then shuffle."

Every method calls setStrictChooseMode(true), skipInitShuffling(),
removeAllCardsFromLibrary(playerA), a setStopAt(...), and execute(). Never edit
counters, mana, life, or zones directly after setup; no runCode. Player B keeps
the default library.

Setup facts: player A's turns are 1, 3, 5, 7, 9; A does not draw on turn 1.
addCard(Zone.LIBRARY, ...) puts each card on top (the last added is the top).
Put Sarkhan onto the battlefield with addCard(Zone.BATTLEFIELD, playerA,
"Sarkhan Unbroken") (it enters with 4 loyalty) except in the cast test (five
lands: Forest, Island, Mountain x3). Activate by rule-text prefix: "+1: Draw",
"-2: Create", "-8: Search". Answer the +1's color with setChoice(playerA,
"Red"/"Green") right after activateAbility, then waitStackResolved. The -8
search is answered with addTarget(playerA, "Shivan Dragon^Shivan Dragon").
Use checkPlayableAbility(name, turn, step, playerA, prefix, false) for
activations that must be impossible. Attack it with attack(2, playerB, "Hill
Giant", "Sarkhan Unbroken"). Assert loyalty with assertCounterCount(playerA,
"Sarkhan Unbroken", CounterType.LOYALTY, n), and its death with
assertGraveyardCount(playerA, "Sarkhan Unbroken", 1).
