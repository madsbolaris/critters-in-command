# Jetmir, Nexus of Revels: {1}{R}{G}{W} legendary 5/4 Cat Demon creature. "Creatures you control get +1/+0 and have vigilance as long as you control three or more creatures. Creatures you control also get +1/+0 and have trample as long as you control six or more creatures. Creatures you control also get +1/+0 and have double strike as long as you control nine or more creatures."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedJetmirNexusOfRevelsTest`. Implement all 10 manifest methods (no waivers). Every method calls `setStrictChooseMode(true)`, `setStopAt(...)`, and `execute()`; never edit game objects, life, or zones directly after setup, never tap or untap directly. Stop at `setStopAt(1, PhaseStep.END_TURN)` unless stated. Player A's turns are 1, 3; B's 2, 4.

Pinned source facts: one `SimpleStaticAbility(new JetmirNexusOfRevelsEffect())`, a card-local `ContinuousEffectImpl` that counts `FILTER_CONTROLLED_CREATURE` permanents, `level = min(count / 3, 3)`, and in layer 6 adds `VigilanceAbility` (level >= 1), `TrampleAbility` (level >= 2), `DoubleStrikeAbility` (level 3), and in layer 7c `addPower(level)` to each creature its controller controls.

Use `assertPowerToughness(playerA, "<name>", p, t)` (for several identical permanents it checks each), `assertAbility(playerA, "<name>", VigilanceAbility.getInstance(), true/false)` and likewise `TrampleAbility.getInstance()`, `DoubleStrikeAbility.getInstance()` (imports `mage.abilities.keyword.*`). Use `addCard(Zone.BATTLEFIELD, playerA, "Grizzly Bears", n)` for n copies.

Cards: "Grizzly Bears" ({1}{G} 2/2), "Raise the Alarm" ({1}{W} instant, create two 1/1 white Soldier creature tokens), "Plains", "Mountain", "Lightning Bolt", "Sol Ring", "Forest".

Methods:
1. `twoCreaturesGetNothing`: A battlefield: Jetmir, Nexus of Revels, 1 Grizzly Bears. Assert Bears 2/2, Jetmir 5/4, Bears vigilance false.
2. `threeCreaturesPlusOneAndVigilance`: A battlefield: Jetmir, 2 Grizzly Bears. Assert Bears 3/2 (each), Jetmir 6/4, Bears vigilance true, trample false.
3. `sixCreaturesPlusTwoAndTrample`: A battlefield: Jetmir, 5 Grizzly Bears. Assert Bears 4/2, Jetmir 7/4, vigilance true, trample true, double strike false.
4. `nineCreaturesPlusThreeAndDoubleStrike`: A battlefield: Jetmir, 8 Grizzly Bears. Assert Bears 5/2, Jetmir 8/4, vigilance, trample and double strike all true on Bears.
5. `doubleStrikeUnblockedDealsDamageTwice`: A battlefield: Jetmir, 8 Grizzly Bears. `attack(1, playerA, "Grizzly Bears")` (one Bears). Stop at `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`. Assert `assertLife(playerB, 10)` and `assertTapped("Grizzly Bears", false)` (no Bears tapped).
6. `vigilanceAttackerStaysUntapped`: A battlefield: Jetmir, 2 Grizzly Bears. `attack(1, playerA, "Grizzly Bears")`. Stop at `setStopAt(1, PhaseStep.POSTCOMBAT_MAIN)`. Assert `assertLife(playerB, 17)`, `assertTapped("Grizzly Bears", false)`.
7. `opponentsCreaturesDoNotCount`: A battlefield: Jetmir, 1 Grizzly Bears. B battlefield: 5 Grizzly Bears. Assert `assertPowerToughness(playerA, "Grizzly Bears", 2, 2)`, `assertPowerToughness(playerB, "Grizzly Bears", 2, 2)`, A's Jetmir 5/4.
8. `creatureTokensCountAndAreBoosted`: A battlefield: Jetmir, 2 Plains; hand Raise the Alarm. A casts Raise the Alarm on turn 1 precombat main, `waitStackResolved`. Assert `assertPermanentCount(playerA, "Soldier Token", 2)`, `assertPowerToughness(playerA, "Soldier Token", 2, 1)`, `assertAbility(playerA, "Soldier Token", VigilanceAbility.getInstance(), true)`, Jetmir 6/4.
9. `bonusDropsWhenCreatureLeaves`: A battlefield: Jetmir, 2 Grizzly Bears. B battlefield: Mountain; hand Lightning Bolt. B casts Lightning Bolt targeting "Grizzly Bears" on turn 1 precombat main (`castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerB, "Lightning Bolt", "Grizzly Bears")`), `waitStackResolved`. Assert `assertPermanentCount(playerA, "Grizzly Bears", 1)`, `assertGraveyardCount(playerA, "Grizzly Bears", 1)`, remaining Bears 2/2, vigilance false, Jetmir 5/4.
10. `noncreaturePermanentsDoNotCount`: A battlefield: Jetmir, 1 Grizzly Bears, Sol Ring, 3 Forest. Assert Bears 2/2, Jetmir 5/4, Bears vigilance false.
