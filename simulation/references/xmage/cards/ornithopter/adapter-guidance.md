# Ornithopter: complete live behavior

Implement all 7 manifest methods as JUnit 4 tests extending CardTestPlayerBase.
Ornithopter is a {0} colorless Artifact Creature - Thopter, 0/2, with Flying.

- cast-free: Ornithopter in hand, no lands; cast it in turn-1 PRECOMBAT_MAIN and
  assert it on the battlefield.
- characteristics: read-only runCode on the live permanent: card types ARTIFACT
  and CREATURE, subtype THOPTER, power 0, toughness 2, colorless.
- flying: assertAbility(playerA, "Ornithopter", FlyingAbility.getInstance(), true).
- evasion: Ornithopter starts on playerA's battlefield; playerB has Grizzly Bears.
  Attack on turn 1; check with a read-only runCode during DECLARE_BLOCKERS that
  Grizzly Bears cannot block it (`canBlock` of the Bears permanent against the
  attacker is false), then assert both survive and playerB stays at 20.
- reach-blocks: playerB's Canopy Spider (1/3 reach) blocks; the Ornithopter
  survives with 1 damage (toughness 2) and the Spider survives.
- summoning-sick: Ornithopter cast on turn 3 (playerA's turn) cannot attack that
  turn: runCode in turn-3 DECLARE_ATTACKERS observes `canAttack` false / summoning
  sickness true; assert untapped and life 20.
- zero-damage: unblocked attack leaves playerB at 20 and the Ornithopter tapped.

Use player-specific waitStackResolved only; strict choose mode on.
