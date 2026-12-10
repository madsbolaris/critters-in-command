## Bello-specific requirements

- Package: `org.mage.test.cards.single.blc`
- Class: `CicGeneratedBelloTest`
- Import the base class exactly as
  `org.mage.test.serverside.base.CardTestPlayerBase`.
- Use the real card `Bello, Bard of the Brambles`.
- Put Bello directly onto the battlefield unless casting it is itself material
  to a scenario.
- Use `City on Fire` as a qualifying mana-value-six enchantment and
  `Thran Dynamo` as a qualifying mana-value-four artifact.
- Use `Aggravated Assault` and `Abandoned Sarcophagus` as mana-value-three
  negative controls.
- Use `Bear Umbra` as the Aura negative control and `Tangleweave Armor` as the
  Equipment negative control.
- Assert animation with:
  `assertType(card, CardType.CREATURE, SubType.ELEMENTAL)`,
  `assertPowerToughness(player, card, 4, 4)`,
  `assertAbility(player, card, IndestructibleAbility.getInstance(), true)`,
  and `assertAbility(player, card, HasteAbility.getInstance(), true)`.
- Use `assertPermanentCount(player, cardName, count)` for battlefield counts.
  There is no `assertBattlefieldCount` helper.
- Assert the granted trigger with
  `new DealsCombatDamageToAPlayerTriggeredAbility(new DrawCardSourceControllerEffect(1), false)`.
- Prove original types remain with separate `assertType` calls for ARTIFACT or
  ENCHANTMENT as applicable. The exact overload is
  `assertType(cardName, CardType.ARTIFACT, true)` or
  `assertType(cardName, CardType.ENCHANTMENT, true)`.
- Bello applies only while its controller is the active player. Use a stop in
  player A's turn for the positive state and a stop in player B's turn for the
  negative state. In the single turn-window test, schedule exactly
  `checkPT("Animated during controller's turn", 1, PhaseStep.POSTCOMBAT_MAIN, playerA, THRAN_DYNAMO, 4, 4)`,
  then stop in player B's upkeep and use post-`execute()` negative type and
  ability assertions. Do not schedule a PT check while the permanent is not a
  creature because `checkPT` cannot find it then.
- For the combat trigger, use a qualifying permanent that Bello gives haste,
  attack with it, and assert that combat damage draws exactly one known card.
- For source removal, use a real removal spell during setup or move to a later
  phase after a real removal spell resolves; prove the formerly animated
  permanent no longer has the granted type, stats, or abilities.
- An Aura must be legally attached through normal setup or casting. Do not add
  an Aura unattached to the battlefield.
- Opponent-controlled qualifying permanents must remain unaffected.
- Do not assert incidental normal-turn card draws or hand contents in filter,
  turn-window, source-removal, or type-preservation scenarios. Only the combat
  trigger scenario should assert a draw. For that scenario, call
  `skipInitShuffling()` before placing a known card in the library. After the
  trigger, use `assertHandCount(playerA, knownCard, 1)` and
  `assertHandCount(playerA, 1)`. There is no `assertHand` helper, and the
  expected total is one, not two.
- Prefer post-`execute()` assertions. If a scheduled PT check is necessary,
  its signature is
  `checkPT(label, turn, step, player, cardName, power, toughness)`.
- Do not reconstruct Bello's effect manually.
