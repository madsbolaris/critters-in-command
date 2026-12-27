# Nykthos, Shrine to Nyx: legendary land. "{T}: Add {C}. {2}, {T}: Choose a color. Add an amount of mana of that color equal to your devotion to that color."

Use `org.mage.test.serverside.base.CardTestPlayerBase`, package `org.mage.test.cards.cic`, JUnit 4, class `CicGeneratedNykthosShrineToNyxTest`. Implement all 7 manifest methods (no waivers). Every method calls `setStrictChooseMode(true)`, `setStopAt(...)` and `execute()`; never edit game objects, mana, life, zones, or the stack directly after setup, never tap or untap directly. All actions are on player A's turn 1 unless stated (`PhaseStep.PRECOMBAT_MAIN`). Activate mana abilities explicitly with `activateManaAbility(turn, step, player, prefix)` before casting, so payment is deterministic. Never issue an action that is expected to fail; use `checkPlayableAbility(label, turn, step, player, "<ability or 'Cast X'> prefix", false)` instead. Never use `getAvailableManaTest`. Put every `setChoice` immediately after the command that asks for it, and never set a choice that is not asked (strict mode fails on unused choices).

Oracle facts (pinned source): `ColorlessManaAbility` (prefix `"{T}: Add {C}"`) and `NykthosShrineToNyxManaAbility` (`GenericManaCost(2)` + `TapSourceCost`; rule prefix `"{2}, {T}: Choose a color"`). Its `NykthosDynamicManaEffect` asks a color choice as it resolves (`setChoice(playerA, "Green")` right after the activation) and adds `DevotionCount` of that color: the number of that color's mana symbols in the mana costs of permanents the controller controls.

Setup: A's battlefield has "Nykthos, Shrine to Nyx" and 2 "Mountain" (pay the {2} by activating both Mountains first with `"{T}: Add {R}"`, then Nykthos with `"{2}, {T}: Choose a color"`). Helper cards: "Grizzly Bears" ({1}{G}), "Leatherback Baloth" ({G}{G}{G}), "Goblin Guide" ({R}). Check the pool with `checkManaPool(label, 1, PhaseStep.PRECOMBAT_MAIN, playerA, "<G|R|U|C>", amount)` in the same step. Stop at `setStopAt(1, PhaseStep.BEGIN_COMBAT)`.

Methods:
1. `colorlessAbilityAddsColorless`: activate `"{T}: Add {C}"` (Nykthos's own; no Mountains activated); pool C 1; Nykthos tapped.
2. `devotionToGreen`: A battlefield + "Grizzly Bears", "Leatherback Baloth". Mountains, then Nykthos choosing "Green": pool G 4, R 0. Nykthos and both Mountains tapped.
3. `devotionToRed`: A battlefield + "Goblin Guide", "Grizzly Bears". Mountains, then Nykthos choosing "Red": pool R 1, G 0.
4. `devotionZeroAddsNothing`: A battlefield + "Grizzly Bears". Mountains, then Nykthos choosing "Blue": pool U 0, G 0, R 0; Nykthos tapped.
5. `opponentsPermanentsDontCount`: A battlefield + "Grizzly Bears"; B battlefield "Leatherback Baloth". Nykthos choosing "Green": pool G 1.
6. `cardsInHandDontCount`: A battlefield + "Grizzly Bears"; A hand "Leatherback Baloth". Nykthos choosing "Green": pool G 1.
7. `cannotActivateWithoutTwoMana`: A battlefield has Nykthos, only 1 "Mountain", and "Grizzly Bears". Activate the Mountain, then `checkPlayableAbility("nykthos", 1, PhaseStep.PRECOMBAT_MAIN, playerA, "{2}, {T}: Choose a color", false)`; Nykthos untapped.
