use std::collections::BTreeMap;

use cic_sim::{
    codegen::generate_rust,
    engine::{ColoredMana, GameState as LegacyGame},
    game::{EntryChoice, GameState, Mana, MoveOptions, PlayerId, Zone},
    generated::{forest, mox_diamond, natures_lore, spire_garden, stomping_ground},
    ir::{AbilityKind, CardDefinition, CardType, ManaSymbol},
    mutation::mana_permanent_mutations,
    scenario::generate_scenarios,
    verifier::{XmageScenarioManifest, verify_scenarios},
    xmage::{PINNED_XMAGE_COMMIT, extract_card, verify_pinned_source},
};

const A: PlayerId = PlayerId::new(0);
const B: PlayerId = PlayerId::new(1);
const C: PlayerId = PlayerId::new(2);
const D: PlayerId = PlayerId::new(3);

fn cards() -> [(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static CardDefinition,
); 3] {
    [
        (
            "Spire Garden",
            "SpireGarden",
            include_str!("../references/xmage/cards/spire-garden/source.java"),
            include_str!("../src/generated/spire_garden.rs"),
            spire_garden::definition(),
        ),
        (
            "Mox Diamond",
            "MoxDiamond",
            include_str!("../references/xmage/cards/mox-diamond/source.java"),
            include_str!("../src/generated/mox_diamond.rs"),
            mox_diamond::definition(),
        ),
        (
            "Stomping Ground",
            "StompingGround",
            include_str!("../references/xmage/cards/stomping-ground/source.java"),
            include_str!("../src/generated/stomping_ground.rs"),
            stomping_ground::definition(),
        ),
    ]
}

#[test]
fn exact_pinned_self_entry_sources_and_native_modules_are_reproducible() {
    for (name, class, source, native, definition) in cards() {
        let extraction = extract_card(source, name, class).unwrap();
        assert_eq!(&extraction.card, definition);
        assert!(extract_card(source, "Wrong canonical name", class).is_err());
        assert_eq!(generate_rust(&extraction.card).unwrap(), native);
        definition.validate().unwrap();
        for edit in [
            source.replace("return false;", "return true;"),
            source.replace("new RedManaAbility()", "new BlueManaAbility()"),
            source.replace("new FilterLandCard()", "new FilterCreatureCard()"),
            source.replace("Zone.ALL", "Zone.BATTLEFIELD"),
            source.replace(">= 2", ">= 1"),
            source.replace("new PayLifeCost(2)", "new PayLifeCost(1)"),
            source.replace(
                "this.addAbility(",
                "this.addAbility(new UnknownAbility()); this.addAbility(",
            ),
            source.replace("cost.canPay(", "cost.pay("),
            source.replace("player.chooseUse(", "player.alwaysUse("),
            source.replace("player.chooseTarget(", "player.ignoreTarget("),
            source.replace("false, source, game", "true, source, game"),
            source.replace("event.getTargetId()", "source.getSourceId()"),
            source.replace("Zone.GRAVEYARD", "Zone.EXILE"),
            source.replace("ENTERS_THE_BATTLEFIELD", "DIES"),
            source.replace(
                "TwoOrMoreOpponentsCondition.instance",
                "OtherCondition.instance",
            ),
        ]
        .into_iter()
        .filter(|changed| changed != source)
        {
            assert!(
                extract_card(&edit, name, class).is_err(),
                "{class} accepted unmapped Java"
            );
        }
    }
}

#[test]
fn shock_entry_pays_exactly_two_from_controller_or_enters_tapped_without_payment() {
    for controller in [A, B, C, D] {
        for life in [-1, 0, 1, 2, 3, 40] {
            for prohibited in [false, true] {
                for decline in [false, true] {
                    for forced_tapped in [false, true] {
                        let mut game = GameState::new([A, B, C, D], 17).unwrap();
                        game.player_mut(controller).unwrap().life = life;
                        game.player_mut(controller)
                            .unwrap()
                            .life_payments_prohibited = prohibited;
                        let source = game
                            .register_card("Stomping Ground", A, Zone::Exile, false)
                            .unwrap();
                        let definitions =
                            BTreeMap::from([(source, stomping_ground::definition().clone())]);
                        let choice = if decline {
                            EntryChoice::Decline
                        } else {
                            EntryChoice::FirstLegal
                        };
                        game.enter_battlefield(
                            source,
                            controller,
                            &definitions,
                            choice,
                            forced_tapped,
                        )
                        .unwrap();
                        let paid = !decline && !prohibited && life >= 2;
                        assert_eq!(
                            game.player(controller).unwrap().life,
                            life - if paid { 2 } else { 0 }
                        );
                        for other in [A, B, C, D]
                            .into_iter()
                            .filter(|player| *player != controller)
                        {
                            assert_eq!(game.player(other).unwrap().life, 40);
                        }
                        assert_eq!(game.object(source).unwrap().tapped, forced_tapped || !paid);
                        assert_eq!(game.object(source).unwrap().controller, controller);
                        assert_eq!(game.card(source).unwrap().owner, A);
                        game.validate_invariants().unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn shock_life_payments_are_atomic_and_legacy_search_life_stays_synchronized() {
    let mut game = GameState::new([A, B], 17).unwrap();
    let source = game
        .register_card("Stomping Ground", A, Zone::Hand(A), false)
        .unwrap();
    let definitions = BTreeMap::from([(source, stomping_ground::definition().clone())]);
    assert!(
        game.enter_battlefield(source, A, &definitions, EntryChoice::Discard(source), false)
            .is_err()
    );
    assert_eq!(game.player(A).unwrap().life, 40);
    assert_eq!(game.zone_of(source).unwrap(), Zone::Hand(A));
    game.enter_battlefield(source, A, &definitions, EntryChoice::FirstLegal, false)
        .unwrap();
    assert_eq!(game.player(A).unwrap().life, 38);
    let incarnation = game.object(source).unwrap().clone();
    assert!(
        game.enter_battlefield(source, A, &definitions, EntryChoice::FirstLegal, false)
            .is_err()
    );
    assert_eq!(game.player(A).unwrap().life, 38);
    assert_eq!(game.object(source).unwrap(), &incarnation);
    game.move_card(source, Zone::Exile).unwrap();
    game.enter_battlefield(source, A, &definitions, EntryChoice::Decline, false)
        .unwrap();
    assert_eq!(game.player(A).unwrap().life, 38);
    assert!(game.object(source).unwrap().tapped);

    let mut legacy = LegacyGame::new(4);
    legacy.players[0].life = 3;
    let fetched = legacy
        .register_card(stomping_ground::definition().clone(), 0, Zone::Library(A))
        .unwrap();
    let spell = legacy
        .register_card(natures_lore::definition().clone(), 0, Zone::Hand(A))
        .unwrap();
    legacy.cast_spell(spell, 0).unwrap();
    legacy.resolve_top(None).unwrap();
    assert_eq!(legacy.players[0].life, 1);
    assert_eq!(legacy.game.player(A).unwrap().life, 1);
    assert_eq!(legacy.game.zone_of(fetched).unwrap(), Zone::Battlefield);
    assert!(!legacy.game.object(fetched).unwrap().tapped);
}

#[test]
fn searched_shock_payment_choices_and_invalid_multi_search_are_atomic() {
    use cic_sim::game::LibrarySearchChoice;
    use cic_sim::ir::Effect;
    for forced_tapped in [false, true] {
        for decline in [false, true] {
            let mut game = GameState::new([A, B], 17).unwrap();
            let source = game
                .register_card("Stomping Ground", A, Zone::Library(A), false)
                .unwrap();
            let definitions = BTreeMap::from([(source, stomping_ground::definition().clone())]);
            let mut effect = natures_lore::definition().abilities[0].effects[0].clone();
            let Effect::SearchLibraryPut { tapped, .. } = &mut effect else {
                panic!("expected search");
            };
            *tapped = forced_tapped;
            let choice = if decline {
                EntryChoice::Decline
            } else {
                EntryChoice::FirstLegal
            };
            game.resolve_library_search_with_entry_choice(
                A,
                &effect,
                &definitions,
                LibrarySearchChoice::Select(vec![source]),
                choice,
            )
            .unwrap();
            assert_eq!(game.player(A).unwrap().life, if decline { 40 } else { 38 });
            assert_eq!(
                game.object(source).unwrap().tapped,
                forced_tapped || decline
            );
            assert_eq!(game.player(A).unwrap().land_plays_used, 0);
        }
    }
    let mut game = GameState::new([A, B], 17).unwrap();
    let forest = game
        .register_card("Forest", A, Zone::Library(A), false)
        .unwrap();
    let shock = game
        .register_card("Stomping Ground", A, Zone::Library(A), false)
        .unwrap();
    let definitions = BTreeMap::from([
        (forest, forest::definition().clone()),
        (shock, stomping_ground::definition().clone()),
    ]);
    let mut effect = natures_lore::definition().abilities[0].effects[0].clone();
    let Effect::SearchLibraryPut { maximum, .. } = &mut effect else {
        panic!("expected search");
    };
    *maximum = 2;
    let before = game.cards_in(Zone::Library(A)).to_vec();
    assert!(
        game.resolve_library_search_with_entry_choice(
            A,
            &effect,
            &definitions,
            LibrarySearchChoice::Select(vec![forest, shock]),
            EntryChoice::Discard(shock),
        )
        .is_err()
    );
    assert_eq!(game.cards_in(Zone::Library(A)), before);
    assert!(game.cards_in(Zone::Battlefield).is_empty());
    assert_eq!(game.player(A).unwrap().life, 40);
    game.validate_invariants().unwrap();
}

#[test]
fn self_entry_named_scenarios_pass_and_kill_every_semantic_mutation() {
    for (name, _, _, _, card) in cards() {
        let scenarios = generate_scenarios(card);
        assert!(verify_scenarios(card, &scenarios).is_empty());
        let behavioral: Vec<_> = scenarios
            .iter()
            .filter(|scenario| scenario.id != "definition")
            .cloned()
            .collect();
        let mutations = mana_permanent_mutations(card);
        assert!(!mutations.is_empty());
        for mutation in &mutations {
            let suite = if mutation.requires_behavioral_kill {
                &behavioral
            } else {
                &scenarios
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "{name}: survived {}",
                mutation.description
            );
        }
        for suffix in [
            "ordinary-entry",
            "borrowed-source",
            "borrowed-source-decline",
            "other-controller-elimination",
            "flicker-paid-again",
            "from-command",
        ] {
            let result = &scenarios
                .iter()
                .find(|scenario| scenario.id == format!("self-entry-{suffix}"))
                .unwrap()
                .expected;
            assert!(
                result.activation_error.is_none(),
                "{name} {suffix}: {result:?}"
            );
            assert!(result.search_game_json.is_some());
        }
        let source = scenarios
            .iter()
            .find(|scenario| scenario.id == "self-entry-ordinary-entry")
            .unwrap();
        assert!(source.expected.source_present);
        assert_eq!(source.expected.stack_depth, 0);
        if name == "Mox Diamond" {
            for suffix in ["decline-with-land", "empty-hand", "nonland-unpayable"] {
                let result = &scenarios
                    .iter()
                    .find(|scenario| scenario.id == format!("self-entry-{suffix}"))
                    .unwrap()
                    .expected;
                assert!(!result.source_present, "{suffix}");
                assert!(result.activation_error.is_none(), "{suffix}");
                assert_eq!(result.stack_depth, 0);
            }
            for suffix in [
                "nonland-explicit-rejected",
                "foreign-land-rejected",
                "wrong-zone-rejected",
            ] {
                let result = &scenarios
                    .iter()
                    .find(|scenario| scenario.id == format!("self-entry-{suffix}"))
                    .unwrap()
                    .expected;
                assert!(result.activation_error.is_some(), "{suffix}");
                assert_eq!(result.stack_depth, 1);
            }
        }
        println!(
            "{name}: {} named scenarios, {} killed mutations",
            scenarios.len(),
            mutations.len()
        );
    }
}

#[test]
fn spire_entry_counts_active_opponents_of_arbitrary_controller_not_owner() {
    for count in 0..=3 {
        let mut game = GameState::new([A, B, C, D], 17).unwrap();
        let source = game
            .register_card("Spire Garden", A, Zone::Exile, false)
            .unwrap();
        let definitions = BTreeMap::from([(source, spire_garden::definition().clone())]);
        for player in [A, B, D].into_iter().take(3 - count) {
            game.player_mut(player).unwrap().eliminated = true;
        }
        game.enter_battlefield(source, C, &definitions, EntryChoice::FirstLegal, false)
            .unwrap();
        assert_eq!(game.object(source).unwrap().tapped, count < 2);
        assert_eq!(game.object(source).unwrap().controller, C);
        assert_eq!(game.card(source).unwrap().owner, A);
        game.validate_invariants().unwrap();
    }
}

#[test]
fn mox_discard_is_real_atomic_and_owned_and_every_flicker_replaces_entry() {
    let mut game = GameState::new([A, B], 11).unwrap();
    let source = game
        .register_card("Mox Diamond", A, Zone::Exile, false)
        .unwrap();
    let land = game
        .register_card("Forest", B, Zone::Hand(B), false)
        .unwrap();
    let foreign = game
        .register_card("Forest", A, Zone::Hand(A), false)
        .unwrap();
    let nonland = game
        .register_card("Other Mox", B, Zone::Hand(B), false)
        .unwrap();
    let definitions = BTreeMap::from([
        (source, mox_diamond::definition().clone()),
        (land, forest::definition().clone()),
        (foreign, forest::definition().clone()),
        (nonland, mox_diamond::definition().clone()),
    ]);
    for invalid in [foreign, nonland, source] {
        let before = game.clone();
        assert!(
            game.enter_battlefield(
                source,
                B,
                &definitions,
                EntryChoice::Discard(invalid),
                false
            )
            .is_err()
        );
        assert_eq!(game, before, "invalid discard changed state");
    }
    let source_object = game.card(source).unwrap().object_id;
    let land_object = game.card(land).unwrap().object_id;
    let result = game
        .enter_battlefield(source, B, &definitions, EntryChoice::Discard(land), false)
        .unwrap();
    assert!(result.entered);
    assert_eq!(result.discarded, Some(land));
    assert_ne!(result.object, source_object);
    assert_ne!(game.card(land).unwrap().object_id, land_object);
    assert_eq!(game.zone_of(land).unwrap(), Zone::Graveyard(B));
    assert_eq!(game.card(source).unwrap().owner, A);
    assert_eq!(game.object(source).unwrap().controller, B);
    let state = game.object_mut(source).unwrap();
    state.tapped = true;
    state.counters.insert("+1/+1".into(), 7);
    state.marked_damage = 5;
    state.abilities_removed = true;
    game.move_card(source, Zone::Exile).unwrap();
    let result = game
        .enter_battlefield(source, B, &definitions, EntryChoice::FirstLegal, false)
        .unwrap();
    assert!(!result.entered);
    assert_eq!(game.zone_of(source).unwrap(), Zone::Graveyard(A));
    assert_eq!(game.zone_of(foreign).unwrap(), Zone::Hand(A));
    assert!(game.object(source).unwrap().counters.is_empty());
    assert!(!game.object(source).unwrap().tapped);
    assert!(!game.object(source).unwrap().abilities_removed);
    game.move_card(land, Zone::Hand(B)).unwrap();
    game.enter_battlefield(source, B, &definitions, EntryChoice::FirstLegal, false)
        .unwrap();
    assert_eq!(game.zone_of(source).unwrap(), Zone::Battlefield);
    assert_eq!(game.object(source).unwrap().marked_damage, 0);
    assert!(game.object(source).unwrap().counters.is_empty());
    game.validate_invariants().unwrap();
}

#[test]
fn mox_refusal_is_optional_and_preserves_commander_identity_and_tax() {
    let mut game = GameState::new([A, B], 12).unwrap();
    let mox = game
        .register_card("Mox Diamond", A, Zone::Command(A), true)
        .unwrap();
    let land = game
        .register_card("Forest", A, Zone::Hand(A), false)
        .unwrap();
    let definitions = BTreeMap::from([
        (mox, mox_diamond::definition().clone()),
        (land, forest::definition().clone()),
    ]);
    game.cast_commander(mox, A).unwrap();
    game.enter_battlefield(mox, A, &definitions, EntryChoice::Decline, false)
        .unwrap();
    assert_eq!(game.zone_of(mox).unwrap(), Zone::Graveyard(A));
    assert_eq!(game.zone_of(land).unwrap(), Zone::Hand(A));
    assert!(game.card(mox).unwrap().commander);
    assert_eq!(game.commander_tax(mox).unwrap(), 2);
    game.move_card_with(
        mox,
        Zone::Exile,
        MoveOptions {
            commander_replacement: true,
            ..MoveOptions::default()
        },
    )
    .unwrap();
    assert_eq!(game.zone_of(mox).unwrap(), Zone::Command(A));
    game.cast_commander(mox, A).unwrap();
    game.enter_battlefield(mox, A, &definitions, EntryChoice::FirstLegal, false)
        .unwrap();
    assert_eq!(game.commander_tax(mox).unwrap(), 4);
    assert_eq!(game.card(mox).unwrap().owner, A);
}

#[test]
fn legacy_mox_cast_discards_at_resolution_not_cast_and_cleanup_never_overwrites_entry() {
    for choice in [EntryChoice::FirstLegal, EntryChoice::Decline] {
        let mut game = LegacyGame::new(2);
        let land = game
            .register_card(forest::definition().clone(), 0, Zone::Hand(A))
            .unwrap();
        let mox = game
            .register_card(mox_diamond::definition().clone(), 0, Zone::Hand(A))
            .unwrap();
        game.cast_permanent(mox, 0).unwrap();
        assert_eq!(game.stack.len(), 1);
        assert_eq!(game.game.zone_of(land).unwrap(), Zone::Hand(A));
        game.resolve_top_with_entry_choice(choice.clone()).unwrap();
        assert!(game.stack.is_empty());
        assert_eq!(
            game.game.zone_of(mox).unwrap(),
            if choice == EntryChoice::Decline {
                Zone::Graveyard(A)
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            game.game.zone_of(land).unwrap(),
            if choice == EntryChoice::Decline {
                Zone::Hand(A)
            } else {
                Zone::Graveyard(A)
            }
        );
    }
    let mut game = LegacyGame::new(2);
    let mox = game
        .register_card(mox_diamond::definition().clone(), 0, Zone::Hand(A))
        .unwrap();
    game.cast_permanent(mox, 0).unwrap();
    game.counter_top().unwrap();
    assert_eq!(game.game.zone_of(mox).unwrap(), Zone::Graveyard(A));
}

#[test]
fn entry_permanents_tap_for_exact_mana_immediately_and_remain_noncreatures() {
    for (_, _, _, _, card) in cards() {
        for (index, ability) in card
            .abilities
            .iter()
            .enumerate()
            .filter(|(_, ability)| ability.kind == AbilityKind::Mana)
        {
            let colors = if card.name == "Mox Diamond" {
                vec![
                    Some(ColoredMana::White),
                    Some(ColoredMana::Blue),
                    Some(ColoredMana::Black),
                    Some(ColoredMana::Red),
                    Some(ColoredMana::Green),
                ]
            } else {
                vec![None]
            };
            for color in colors {
                let mut game = LegacyGame::new(4);
                game.register_card(forest::definition().clone(), 0, Zone::Hand(A))
                    .unwrap();
                let source = game.register_card(card.clone(), 0, Zone::Exile).unwrap();
                game.enter_battlefield(source, 0, EntryChoice::FirstLegal, false)
                    .unwrap();
                let id = game.registered_permanents[&source];
                assert!(game.permanents[&id].summoning_sick);
                assert!(
                    !game.permanents[&id]
                        .card_types
                        .contains(&CardType::Creature)
                );
                game.activate(card, index, 0, id, &[], &[], color).unwrap();
                assert!(game.stack.is_empty());
                assert!(game.permanents[&id].tapped);
                assert_eq!(game.players[0].mana.values().sum::<u8>(), 1);
                assert!(game.activate(card, index, 0, id, &[], &[], color).is_err());
                if let cic_sim::ir::Effect::AddMana { mana, .. } = ability.effects[0] {
                    assert_eq!(
                        game.players[0].mana[&ColoredMana::try_from(mana).unwrap()],
                        1
                    );
                }
            }
        }
    }
    assert_eq!(
        mox_diamond::definition().mana_cost,
        vec![ManaSymbol::Generic(0)]
    );
    assert_eq!(spire_garden::definition().abilities.len(), 3);
    assert_eq!(mox_diamond::definition().abilities.len(), 2);
}

#[test]
fn self_entry_external_metadata_and_manifest_are_pinned_complete_and_unique() {
    // (metadata, manifest, source, card, required count, waived count)
    for (metadata, manifest, source, expected, required_count, waived_count) in [
        (
            include_str!("../references/xmage/cards/spire-garden/card.json"),
            include_str!("../references/xmage/cards/spire-garden/scenarios.json"),
            cards()[0].2,
            "Spire Garden",
            14,
            0,
        ),
        (
            include_str!("../references/xmage/cards/mox-diamond/card.json"),
            include_str!("../references/xmage/cards/mox-diamond/scenarios.json"),
            cards()[1].2,
            "Mox Diamond",
            23,
            0,
        ),
        (
            include_str!("../references/xmage/cards/stomping-ground/card.json"),
            include_str!("../references/xmage/cards/stomping-ground/scenarios.json"),
            cards()[2].2,
            "Stomping Ground",
            26,
            2,
        ),
    ] {
        let metadata: cic_sim::catalog::CardMetadata = serde_json::from_str(metadata).unwrap();
        let manifest: XmageScenarioManifest = serde_json::from_str(manifest).unwrap();
        verify_pinned_source(source, &metadata.source_sha256).unwrap();
        assert_eq!(metadata.xmage_commit, PINNED_XMAGE_COMMIT);
        assert_eq!(manifest.xmage_commit, PINNED_XMAGE_COMMIT);
        assert_eq!(manifest.card, expected);
        assert_eq!(
            manifest.required_scenarios.len(),
            required_count,
            "{expected}"
        );
        assert_eq!(manifest.waived_scenarios.len(), waived_count, "{expected}");
        manifest.validate().unwrap();
        // IDs and methods are unique across required and waived scenarios.
        let mut ids = std::collections::BTreeSet::new();
        let mut methods = std::collections::BTreeSet::new();
        for scenario in &manifest.required_scenarios {
            assert!(ids.insert(scenario.id.clone()));
            assert!(methods.insert(scenario.method.clone()));
            assert!(!scenario.semantics.is_empty());
        }
        for waived in &manifest.waived_scenarios {
            assert!(ids.insert(waived.id.clone()), "{}", waived.id);
            assert!(methods.insert(waived.method.clone()), "{}", waived.method);
            assert!(!waived.semantics.is_empty());
            assert!(!waived.reason.trim().is_empty());
            assert!(waived.tracker.as_deref().unwrap().starts_with("https://"));
            assert!(waived.waived_by.is_none());
        }
        assert_eq!(ids.len(), required_count + waived_count);
        assert_eq!(methods.len(), required_count + waived_count);
    }

    // Stomping Ground's two waivers record the pinned XMage Blood Moon/Blood
    // Sun divergence from CR 614.12, and neither appears in the live results.
    let manifest: XmageScenarioManifest = serde_json::from_str(include_str!(
        "../references/xmage/cards/stomping-ground/scenarios.json"
    ))
    .unwrap();
    let live: cic_sim::verifier::XmageLiveReference = serde_json::from_str(include_str!(
        "../references/xmage/cards/stomping-ground/live.json"
    ))
    .unwrap();
    let waived = manifest
        .waived_scenarios
        .iter()
        .map(|w| (w.id.as_str(), w.tracker.as_deref().unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(
        waived,
        [
            ("blood-sun", "https://github.com/magefree/mage/issues/4202"),
            ("blood-moon", "https://github.com/magefree/mage/issues/4202"),
        ]
    );
    for w in &manifest.waived_scenarios {
        assert!(w.reason.contains("614.12"), "{}", w.id);
        assert!(!live.scenarios.contains_key(&w.id));
        assert!(live.scenarios.values().all(|r| r.method != w.method));
    }
    assert_eq!(
        live.scenarios
            .keys()
            .collect::<std::collections::BTreeSet<_>>(),
        manifest
            .required_scenarios
            .iter()
            .map(|s| &s.id)
            .collect::<std::collections::BTreeSet<_>>()
    );
    assert!(live.scenarios.values().all(|r| r.status == "passed"));
}

#[test]
fn shared_entry_preserves_preexisting_mana_and_land_allowances() {
    let mut game = GameState::new([A, B, C], 3).unwrap();
    game.player_mut(A)
        .unwrap()
        .add_mana(Mana::Green, 3)
        .unwrap();
    game.player_mut(A).unwrap().play_land().unwrap();
    let source = game
        .register_card("Spire Garden", A, Zone::Exile, false)
        .unwrap();
    game.enter_battlefield(
        source,
        A,
        &BTreeMap::from([(source, spire_garden::definition().clone())]),
        EntryChoice::FirstLegal,
        false,
    )
    .unwrap();
    assert_eq!(game.player(A).unwrap().mana_pool[&Mana::Green], 3);
    assert_eq!(game.player(A).unwrap().land_plays_used, 1);
}

#[test]
fn denied_reanimation_remains_in_owner_graveyard_without_ever_entering() {
    let mut game = GameState::new([A, B], 7).unwrap();
    let mox = game
        .register_card("Mox Diamond", A, Zone::Graveyard(A), false)
        .unwrap();
    let definitions = BTreeMap::from([(mox, mox_diamond::definition().clone())]);
    for choice in [EntryChoice::FirstLegal, EntryChoice::Decline] {
        let result = game
            .enter_battlefield(mox, B, &definitions, choice, false)
            .unwrap();
        assert!(!result.entered);
        assert_eq!(result.discarded, None);
        assert_eq!(game.zone_of(mox).unwrap(), Zone::Graveyard(A));
        assert!(game.cards_in(Zone::Battlefield).is_empty());
        assert_eq!(game.card(mox).unwrap().owner, A);
        game.validate_invariants().unwrap();
    }
}

#[test]
fn shared_library_search_composes_forced_tapped_and_intrinsic_entry_replacements() {
    use cic_sim::game::LibrarySearchChoice;
    use cic_sim::ir::{Effect, SearchLibraryFilter};
    for active in 1..=2 {
        for forced_tapped in [false, true] {
            let mut game = GameState::new([A, B, C], 4).unwrap();
            if active == 1 {
                game.player_mut(B).unwrap().eliminated = true;
            }
            let spire = game
                .register_card("Spire Garden", A, Zone::Library(A), false)
                .unwrap();
            let mut effect =
                cic_sim::generated::natures_lore::definition().abilities[0].effects[0].clone();
            let Effect::SearchLibraryPut { filter, tapped, .. } = &mut effect else {
                panic!("search fixture")
            };
            *filter = SearchLibraryFilter {
                card_types: vec![CardType::Land],
                subtypes_any: vec![],
                basic: None,
            };
            *tapped = forced_tapped;
            let result = game
                .resolve_library_search(
                    A,
                    &effect,
                    &BTreeMap::from([(spire, spire_garden::definition().clone())]),
                    LibrarySearchChoice::FirstLegal,
                )
                .unwrap();
            assert_eq!(result.selected, vec![spire]);
            assert_eq!(
                game.object(spire).unwrap().tapped,
                active == 1 || forced_tapped
            );
            assert_eq!(game.player(A).unwrap().land_plays_used, 0);
        }
    }
}

#[test]
fn legacy_flicker_uses_new_source_identity_and_does_not_reset_other_permanents() {
    use cic_sim::ir::{Ability, Cost, CounterType, Effect};
    let mut game = LegacyGame::new(4);
    let mut card = spire_garden::definition().clone();
    card.abilities.push(Ability {
        kind: AbilityKind::Activated,
        trigger: None,
        activation_condition: None,
        cost: Cost::PayLife(1),
        targets: vec![],
        effects: vec![Effect::AddCountersToSource {
            counter: CounterType::PlusOnePlusOne,
            amount: 2,
        }],
    });
    let source = game.register_card(card.clone(), 0, Zone::Exile).unwrap();
    game.enter_battlefield(source, 0, EntryChoice::FirstLegal, false)
        .unwrap();
    let old = game.registered_permanents[&source];
    game.activate(&card, 3, 0, old, &[], &[], None).unwrap();
    assert_eq!(game.stack.len(), 1);
    game.game.move_card(source, Zone::Exile).unwrap();
    game.enter_battlefield(source, 0, EntryChoice::FirstLegal, false)
        .unwrap();
    let fresh = game.registered_permanents[&source];
    assert_ne!(old, fresh);
    assert!(!game.permanents.contains_key(&old));
    game.resolve_top(None).unwrap();
    assert_eq!(game.permanents[&fresh].plus_one_counters, 0);
    game.activate(&card, 1, 0, fresh, &[], &[], None).unwrap();
    assert!(game.game.object(source).unwrap().tapped);
    assert_eq!(game.game.player(A).unwrap().mana_pool[&Mana::Red], 1);
    game.register_card(forest::definition().clone(), 0, Zone::Hand(A))
        .unwrap();
    assert!(
        game.permanents[&fresh].tapped,
        "registering a card reset an existing tapped source"
    );
    assert!(game.game.object(source).unwrap().tapped);
}

#[test]
fn mox_accepts_artifact_land_and_errors_for_unknown_context_without_payment() {
    let mut game = GameState::new([A, B], 9).unwrap();
    let mox = game
        .register_card("Mox Diamond", A, Zone::Exile, false)
        .unwrap();
    let land = game
        .register_card("Artifact land", A, Zone::Hand(A), false)
        .unwrap();
    let mut artifact_land = forest::definition().clone();
    artifact_land.card_types.push(CardType::Artifact);
    let definitions = BTreeMap::from([
        (mox, mox_diamond::definition().clone()),
        (land, artifact_land),
    ]);
    let before = game.clone();
    assert!(
        game.enter_battlefield(
            mox,
            PlayerId::new(99),
            &definitions,
            EntryChoice::Discard(land),
            false
        )
        .is_err()
    );
    assert_eq!(game, before);
    let mut missing = definitions.clone();
    missing.remove(&land);
    assert!(
        game.enter_battlefield(mox, A, &missing, EntryChoice::FirstLegal, false)
            .is_err()
    );
    assert_eq!(game, before);
    let result = game
        .enter_battlefield(mox, A, &definitions, EntryChoice::FirstLegal, false)
        .unwrap();
    assert!(result.entered);
    assert_eq!(result.discarded, Some(land));
    assert_eq!(game.zone_of(land).unwrap(), Zone::Graveyard(A));
}
