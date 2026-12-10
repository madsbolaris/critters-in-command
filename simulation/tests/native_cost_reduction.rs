use std::collections::BTreeMap;

use cic_sim::{
    codegen::generate_rust,
    engine::GameState as LegacyGame,
    game::{
        CardInstanceId, CastingCost, CostReductionChoice, CostReductionSource, GameState, PlayerId,
        Zone,
    },
    generated::{forest, foundry_inspector, stone_calendar},
    ir::{CardDefinition, CardType, Cost, ManaSymbol},
    mutation::mana_permanent_mutations,
    scenario::generate_scenarios,
    verifier::verify_scenarios,
    xmage::extract_card,
};

const PLAYERS: [PlayerId; 4] = [
    PlayerId::new(0),
    PlayerId::new(1),
    PlayerId::new(2),
    PlayerId::new(3),
];

struct Fixture {
    game: GameState,
    definitions: BTreeMap<CardInstanceId, CardDefinition>,
    sources: Vec<CardInstanceId>,
    spell: CardInstanceId,
    caster: PlayerId,
}

impl Fixture {
    fn new(
        source: &CardDefinition,
        caster: PlayerId,
        copies: usize,
        types: Vec<CardType>,
        cost: Vec<ManaSymbol>,
    ) -> Self {
        let mut game = GameState::new(PLAYERS, 31).unwrap();
        let mut definitions = BTreeMap::new();
        let mut sources = vec![];
        for _ in 0..copies {
            let id = game
                .register_card(&source.name, PLAYERS[0], Zone::Battlefield, false)
                .unwrap();
            game.set_controller(id, caster).unwrap();
            definitions.insert(id, source.clone());
            sources.push(id);
        }
        let mut spell_definition = forest::definition().clone();
        spell_definition.name = "Cost test spell".into();
        spell_definition.card_types = types;
        spell_definition.subtypes.clear();
        spell_definition.supertypes.clear();
        spell_definition.abilities.clear();
        spell_definition.mana_cost = cost;
        let spell = game
            .register_card(&spell_definition.name, caster, Zone::Hand(caster), false)
            .unwrap();
        definitions.insert(spell, spell_definition);
        Self {
            game,
            definitions,
            sources,
            spell,
            caster,
        }
    }

    fn cost(&self, choice: &CostReductionChoice) -> CastingCost {
        self.game
            .casting_cost(self.spell, self.caster, &self.definitions, choice)
            .unwrap()
    }
}

fn reducers() -> [(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static CardDefinition,
); 2] {
    [
        (
            "Foundry Inspector",
            "FoundryInspector",
            include_str!("../references/xmage/cards/foundry-inspector/source.java"),
            include_str!("../src/generated/foundry_inspector.rs"),
            foundry_inspector::definition(),
        ),
        (
            "Stone Calendar",
            "StoneCalendar",
            include_str!("../references/xmage/cards/stone-calendar/source.java"),
            include_str!("../src/generated/stone_calendar.rs"),
            stone_calendar::definition(),
        ),
    ]
}

#[test]
fn pinned_cost_reducer_definitions_are_exact_and_reject_source_semantic_edits() {
    for (name, class, source, native, definition) in reducers() {
        let extraction = extract_card(source, name, class).unwrap();
        assert_eq!(&extraction.card, definition);
        assert_eq!(generate_rust(&extraction.card).unwrap(), native);
        definition.validate().unwrap();
        assert!(extract_card(source, "Wrong canonical name", class).is_err());
        for edit in [
            source.replace("filter, 1)", "filter, 2)"),
            source.replace("\"spells\"), 1, true", "\"spells\"), 1, false"),
            source.replace(
                "CardType.ARTIFACT.getPredicate()",
                "CardType.CREATURE.getPredicate()",
            ),
            source.replace(
                "this.addAbility(",
                "this.addAbility(new UnknownAbility()); this.addAbility(",
            ),
            source.replace("new MageInt(3)", "new MageInt(4)"),
        ]
        .into_iter()
        .filter(|edit| edit != source)
        {
            assert!(extract_card(&edit, name, class).is_err());
        }
    }
}

#[test]
fn every_generated_casting_cost_case_and_semantic_mutation_is_verified() {
    for (name, _, _, _, definition) in reducers() {
        let cases = generate_scenarios(definition);
        assert_eq!(cases.len(), 665, "{name}");
        assert!(verify_scenarios(definition, &cases).is_empty());
        let behavioral: Vec<_> = cases
            .iter()
            .filter(|case| case.id != "definition-ir")
            .cloned()
            .collect();
        let mutations = mana_permanent_mutations(definition);
        assert_eq!(
            mutations
                .iter()
                .filter(|mutation| mutation.requires_behavioral_kill)
                .count(),
            5
        );
        for mutation in mutations {
            let suite = if mutation.requires_behavioral_kill {
                &behavioral
            } else {
                &cases
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "{name}: survived {}",
                mutation.description
            );
        }
    }
}

#[test]
fn generic_only_reductions_follow_controller_filter_and_optional_choice_for_all_players() {
    for (_, _, _, _, reducer) in reducers() {
        for caster in PLAYERS {
            for copies in 0..=3 {
                for kind in [
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                    CardType::Instant,
                    CardType::Sorcery,
                ] {
                    for generic in [0_u8, 1, 2, 7] {
                        for decline in [false, true] {
                            let printed = vec![
                                ManaSymbol::Generic(generic),
                                ManaSymbol::Green,
                                ManaSymbol::Colorless,
                            ];
                            let fixture =
                                Fixture::new(reducer, caster, copies, vec![kind], printed.clone());
                            let choice = if decline {
                                CostReductionChoice::Decline
                            } else {
                                CostReductionChoice::Maximum
                            };
                            let applies = if reducer.name == "Foundry Inspector" {
                                kind == CardType::Artifact
                            } else {
                                !decline
                            };
                            let expected =
                                generic.saturating_sub(if applies { copies as u8 } else { 0 });
                            let before = fixture.game.clone();
                            for _ in 0..3 {
                                assert_eq!(
                                    fixture.cost(&choice),
                                    CastingCost {
                                        symbols: vec![
                                            ManaSymbol::Generic(expected),
                                            ManaSymbol::Green,
                                            ManaSymbol::Colorless
                                        ],
                                        additional_generic: 0,
                                    }
                                );
                            }
                            assert_eq!(fixture.game, before);
                            assert_eq!(fixture.definitions[&fixture.spell].mana_cost, printed);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn ability_loss_control_departure_and_reentry_recompute_cost_without_accumulation() {
    for (_, _, _, _, reducer) in reducers() {
        let mut fixture = Fixture::new(
            reducer,
            PLAYERS[2],
            1,
            vec![CardType::Artifact, CardType::Creature],
            vec![ManaSymbol::Generic(3)],
        );
        let source = fixture.sources[0];
        let reduced = CastingCost {
            symbols: vec![ManaSymbol::Generic(2)],
            additional_generic: 0,
        };
        let original = CastingCost {
            symbols: vec![ManaSymbol::Generic(3)],
            additional_generic: 0,
        };
        assert_eq!(fixture.cost(&CostReductionChoice::Maximum), reduced);
        assert_eq!(fixture.game.card(source).unwrap().owner, PLAYERS[0]);
        fixture.game.object_mut(source).unwrap().abilities_removed = true;
        assert_eq!(fixture.cost(&CostReductionChoice::Maximum), original);
        fixture.game.object_mut(source).unwrap().abilities_removed = false;
        fixture.game.set_controller(source, PLAYERS[1]).unwrap();
        assert_eq!(fixture.cost(&CostReductionChoice::Maximum), original);
        fixture.game.set_controller(source, fixture.caster).unwrap();
        assert_eq!(fixture.cost(&CostReductionChoice::Maximum), reduced);
        fixture.game.move_card(source, Zone::Exile).unwrap();
        assert_eq!(fixture.cost(&CostReductionChoice::Maximum), original);
        fixture
            .game
            .enter_battlefield(
                source,
                fixture.caster,
                &fixture.definitions,
                cic_sim::game::EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        assert_eq!(fixture.cost(&CostReductionChoice::Maximum), reduced);
    }
}

#[test]
fn selected_optional_reductions_require_exact_valid_choices_and_do_not_mutate_state() {
    let fixture = Fixture::new(
        stone_calendar::definition(),
        PLAYERS[0],
        2,
        vec![CardType::Enchantment],
        vec![ManaSymbol::Generic(2)],
    );
    let keys: Vec<_> = fixture
        .sources
        .iter()
        .map(|source| CostReductionSource {
            card: *source,
            ability: 0,
        })
        .collect();
    let partial = CostReductionChoice::Select(BTreeMap::from([(keys[0], 0), (keys[1], 1)]));
    assert_eq!(fixture.cost(&partial).symbols, [ManaSymbol::Generic(1)]);
    for choices in [
        BTreeMap::new(),
        BTreeMap::from([(keys[0], 2), (keys[1], 0)]),
        BTreeMap::from([
            (keys[0], 1),
            (keys[1], 0),
            (
                CostReductionSource {
                    card: fixture.spell,
                    ability: 0,
                },
                1,
            ),
        ]),
    ] {
        let before = fixture.game.clone();
        assert!(
            fixture
                .game
                .casting_cost(
                    fixture.spell,
                    fixture.caster,
                    &fixture.definitions,
                    &CostReductionChoice::Select(choices)
                )
                .is_err()
        );
        assert_eq!(fixture.game, before);
    }
    let color_only = Fixture::new(
        stone_calendar::definition(),
        PLAYERS[0],
        1,
        vec![CardType::Artifact],
        vec![ManaSymbol::Green, ManaSymbol::Colorless],
    );
    assert_eq!(
        color_only
            .cost(&CostReductionChoice::Select(BTreeMap::new()))
            .symbols,
        [ManaSymbol::Green, ManaSymbol::Colorless]
    );
}

#[test]
fn reductions_apply_to_tax_only_from_command_zone_and_never_reduce_colored_or_colorless_symbols() {
    for (_, _, _, _, reducer) in reducers() {
        for copies in 1..=3 {
            let mut fixture = Fixture::new(
                reducer,
                PLAYERS[0],
                copies,
                vec![CardType::Artifact, CardType::Creature],
                vec![ManaSymbol::Green, ManaSymbol::Colorless],
            );
            let definition = fixture.definitions[&fixture.spell].clone();
            fixture.spell = fixture
                .game
                .register_card(
                    "Artifact Commander",
                    fixture.caster,
                    Zone::Command(fixture.caster),
                    true,
                )
                .unwrap();
            fixture.definitions.insert(fixture.spell, definition);
            fixture
                .game
                .cast_commander(fixture.spell, fixture.caster)
                .unwrap();
            fixture
                .game
                .move_card(fixture.spell, Zone::Command(fixture.caster))
                .unwrap();
            let cost = fixture.cost(&CostReductionChoice::Maximum);
            assert_eq!(cost.symbols, [ManaSymbol::Green, ManaSymbol::Colorless]);
            assert_eq!(cost.additional_generic, 2_u32.saturating_sub(copies as u32));
            fixture
                .game
                .move_card(fixture.spell, Zone::Hand(fixture.caster))
                .unwrap();
            assert_eq!(
                fixture
                    .cost(&CostReductionChoice::Maximum)
                    .additional_generic,
                0
            );
        }
    }
}

#[test]
fn source_on_stack_does_not_reduce_its_own_cost_and_invalid_sources_fail_explicitly() {
    for (_, _, _, _, reducer) in reducers() {
        let mut fixture = Fixture::new(
            reducer,
            PLAYERS[0],
            1,
            vec![CardType::Artifact],
            vec![ManaSymbol::Generic(4)],
        );
        let source = fixture.sources[0];
        fixture.game.move_card(source, Zone::Stack).unwrap();
        assert_eq!(
            fixture
                .game
                .casting_cost(
                    source,
                    fixture.caster,
                    &fixture.definitions,
                    &CostReductionChoice::Maximum
                )
                .unwrap()
                .symbols,
            reducer.mana_cost
        );
        fixture.game.move_card(source, Zone::Battlefield).unwrap();
        fixture.definitions.get_mut(&source).unwrap().abilities[0].cost = Cost::TapSource;
        assert!(
            fixture
                .game
                .casting_cost(
                    fixture.spell,
                    fixture.caster,
                    &fixture.definitions,
                    &CostReductionChoice::Maximum
                )
                .is_err()
        );
        fixture.definitions.remove(&source);
        assert!(
            fixture
                .game
                .casting_cost(
                    fixture.spell,
                    fixture.caster,
                    &fixture.definitions,
                    &CostReductionChoice::Maximum
                )
                .is_err()
        );
    }
}

#[test]
fn legacy_free_casts_use_the_same_reduction_and_optional_choice_without_waiving_nonzero_costs() {
    for (_, _, _, _, reducer) in reducers() {
        let mut game = LegacyGame::new(4);
        game.game.turn.phase = cic_sim::game::Phase::PrecombatMain;
        game.game.turn.step = cic_sim::game::Step::Main;
        game.register_card(reducer.clone(), 0, Zone::Battlefield)
            .unwrap();
        let ring = game
            .register_card(
                cic_sim::generated::sol_ring::definition().clone(),
                0,
                Zone::Hand(PLAYERS[0]),
            )
            .unwrap();
        if reducer.name == "Stone Calendar" {
            let before = game.clone();
            assert!(
                game.cast_permanent_with_cost_reduction(ring, 0, &CostReductionChoice::Decline)
                    .is_err()
            );
            assert_eq!(game, before);
        }
        game.cast_permanent(ring, 0).unwrap();
        assert_eq!(game.game.zone_of(ring).unwrap(), Zone::Stack);
        game.resolve_top(None).unwrap();
        assert_eq!(game.game.zone_of(ring).unwrap(), Zone::Battlefield);
        assert!(game.players[0].mana.is_empty());
        let dynamo = game
            .register_card(
                cic_sim::generated::thran_dynamo::definition().clone(),
                0,
                Zone::Hand(PLAYERS[0]),
            )
            .unwrap();
        let before = game.clone();
        assert!(game.cast_permanent(dynamo, 0).is_err());
        assert_eq!(game, before);
    }
}
