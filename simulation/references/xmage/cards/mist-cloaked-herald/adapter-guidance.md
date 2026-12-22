# Mist-Cloaked Herald: complete live behavior

Implement all 7 manifest methods as JUnit 4 tests extending CardTestPlayerBase.
Mist-Cloaked Herald is a {U} Creature - Merfolk Warrior, 1/1: "This creature can't be blocked."

- cast: Mist-Cloaked Herald in playerA's hand with one Island; cast it in turn-1 PRECOMBAT_MAIN and
  assert it on the battlefield and the Island tapped.
- characteristics: read-only runCode on the live permanent: card type CREATURE only,
  subtypes MERFOLK and WARRIOR, power 1, toughness 1, blue.
- ground-cant-block: Mist-Cloaked Herald starts on playerA's battlefield; playerB has Grizzly
  Bears. Attack on turn 1; check with a read-only runCode during DECLARE_BLOCKERS that the
  Bears cannot block it (`canBlock` of the Bears permanent against the attacker is false),
  then assert playerB's life is 20 - 1 and both creatures survive.
- flier-cant-block: same with playerB's Canopy Spider (reach) and Storm Crow (flying):
  neither can block it (`canBlock` false for both); playerB loses 1.
- unblocked-damage: unblocked attack; playerB at 20 - 1; the attacker is tapped.
- summoning-sick: cast on turn 3 (playerA's turn) it cannot attack that turn: runCode in
  turn-3 DECLARE_ATTACKERS observes `canAttack` false; assert untapped and life 20.
- can-block: Mist-Cloaked Herald starts on playerB's battlefield; playerA attacks with Memnite (1/1)
  on turn 1 and playerB blocks with Mist-Cloaked Herald (block(1, playerB, "Mist-Cloaked Herald", "Memnite"));
  assert the block happened (playerB stays at 20).

Use player-specific waitStackResolved only; strict choose mode on; stop at END_TURN.
