use std::collections::BTreeMap;

use cic_sim::{
    codegen::generate_rust,
    engine::{GameState as LegacyGame, Permanent},
    game::{
        CardInstanceId, EntryChoice, GameError, GameState, LibrarySearchChoice, Phase, PlayerId,
        Step, Zone,
    },
    generated::{
        baylen_the_haymaker, exploration, forest, mox_diamond, natures_lore, stomping_ground,
    },
    ir::{CardDefinition, Cost, Effect},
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
    lands: Vec<CardInstanceId>,
    actor: PlayerId,
}

impl Fixture {
    fn new(actor: PlayerId, copies: usize) -> Self {
        let mut result = Self {
            game: GameState::new(PLAYERS, 19).unwrap(),
            definitions: BTreeMap::new(),
            sources: vec![],
            lands: vec![],
            actor,
        };
        result.game.turn.active_player = actor;
        result.game.turn.phase = Phase::PrecombatMain;
        result.game.turn.step = Step::Main;
        for _ in 0..copies {
            let source = result.register(
                exploration::definition().clone(),
                PLAYERS[0],
                Zone::Battlefield,
            );
            result.game.object_mut(source).unwrap().controller = actor;
            result.sources.push(source);
        }
        for _ in 0..6 {
            let land = result.register(forest::definition().clone(), actor, Zone::Hand(actor));
            result.lands.push(land);
        }
        result
    }

    fn register(
        &mut self,
        definition: CardDefinition,
        owner: PlayerId,
        zone: Zone,
    ) -> CardInstanceId {
        let card = self
            .game
            .register_card(&definition.name, owner, zone, false)
            .unwrap();
        self.definitions.insert(card, definition);
        card
    }

    fn play(&mut self, index: usize) -> Result<(), GameError> {
        self.game
            .play_land(
                self.lands[index],
                self.actor,
                &self.definitions,
                EntryChoice::FirstLegal,
                true,
            )
            .map(|_| ())
    }

    fn limit(&self, player: PlayerId) -> u32 {
        self.game
            .land_play_limit(player, &self.definitions)
            .unwrap()
    }
}

#[test]
fn exploration_source_and_generated_native_definition_are_exact_and_fail_closed() {
    let source = include_str!("../references/xmage/cards/exploration/source.java");
    let extraction = extract_card(source, "Exploration", "Exploration").unwrap();
    assert_eq!(&extraction.card, exploration::definition());
    assert_eq!(
        generate_rust(&extraction.card).unwrap(),
        include_str!("../src/generated/exploration.rs")
    );
    exploration::definition().validate().unwrap();
    assert!(extract_card(source, "Wrong canonical name", "Exploration").is_err());
    for edit in [
        source.replace("ControllerEffect(1,", "ControllerEffect(2,"),
        source.replace("WhileOnBattlefield", "EndOfTurn"),
        source.replace("\"{G}\"", "\"{2}{G}\""),
        source.replace(
            "this.addAbility(",
            "this.addAbility(new UnknownAbility()); this.addAbility(",
        ),
    ] {
        assert_ne!(edit, source);
        assert!(extract_card(&edit, "Exploration", "Exploration").is_err());
    }
}

#[test]
fn every_land_permission_scenario_passes_and_every_behavioral_mutation_is_killed() {
    let definition = exploration::definition();
    let scenarios = generate_scenarios(definition);
    assert_eq!(scenarios.len(), 89);
    assert!(verify_scenarios(definition, &scenarios).is_empty());
    let behavioral: Vec<_> = scenarios
        .iter()
        .filter(|scenario| scenario.id != "definition-ir")
        .cloned()
        .collect();
    let mutations = mana_permanent_mutations(definition);
    assert_eq!(mutations.len(), 5);
    assert_eq!(
        mutations
            .iter()
            .filter(|mutation| mutation.requires_behavioral_kill)
            .count(),
        4
    );
    for mutation in mutations {
        let suite = if mutation.requires_behavioral_kill {
            &behavioral
        } else {
            &scenarios
        };
        assert!(
            !verify_scenarios(&mutation.card, suite).is_empty(),
            "survived: {}",
            mutation.description
        );
    }
}

#[test]
fn permissions_follow_current_controller_and_stack_without_accumulating() {
    for actor in PLAYERS {
        for copies in 0..=3 {
            let mut fixture = Fixture::new(actor, copies);
            for _ in 0..5 {
                for player in PLAYERS {
                    assert_eq!(
                        fixture.limit(player),
                        1 + if player == actor { copies as u32 } else { 0 }
                    );
                    assert_eq!(fixture.game.player(player).unwrap().land_plays_allowed, 1);
                }
            }
            for index in 0..=copies {
                fixture.play(index).unwrap();
            }
            let before = fixture.game.clone();
            assert_eq!(
                fixture.play(copies + 1),
                Err(GameError::NoLandPlaysRemaining)
            );
            assert_eq!(fixture.game, before);
            assert_eq!(
                fixture.game.player(actor).unwrap().land_plays_used,
                1 + copies as u32
            );
            fixture.game.validate_invariants().unwrap();
        }
    }
}

#[test]
fn departure_ability_loss_control_changes_and_flicker_never_refund_used_plays() {
    for actor in PLAYERS {
        let mut fixture = Fixture::new(actor, 1);
        let source = fixture.sources[0];
        let other = PLAYERS[((actor.get() + 1) % 4) as usize];
        fixture.play(0).unwrap();
        fixture.game.object_mut(source).unwrap().abilities_removed = true;
        assert_eq!(fixture.limit(actor), 1);
        let before = fixture.game.clone();
        assert_eq!(fixture.play(1), Err(GameError::NoLandPlaysRemaining));
        assert_eq!(fixture.game, before);
        fixture.game.object_mut(source).unwrap().abilities_removed = false;
        fixture.play(1).unwrap();
        fixture.game.object_mut(source).unwrap().controller = other;
        assert_eq!(fixture.limit(actor), 1);
        assert_eq!(fixture.limit(other), 2);
        assert_eq!(fixture.game.card(source).unwrap().owner, PLAYERS[0]);
        fixture.game.object_mut(source).unwrap().controller = actor;
        assert_eq!(fixture.limit(actor), 2);
        let incarnation = fixture.game.card(source).unwrap().object_id;
        fixture.game.move_card(source, Zone::Exile).unwrap();
        assert_eq!(fixture.limit(actor), 1);
        assert_eq!(fixture.play(2), Err(GameError::NoLandPlaysRemaining));
        fixture
            .game
            .enter_battlefield(
                source,
                actor,
                &fixture.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        assert_ne!(fixture.game.card(source).unwrap().object_id, incarnation);
        assert_eq!(fixture.limit(actor), 2);
        let before = fixture.game.clone();
        assert_eq!(fixture.play(2), Err(GameError::NoLandPlaysRemaining));
        assert_eq!(fixture.game, before);
        assert_eq!(fixture.game.player(actor).unwrap().land_plays_used, 2);
    }
}

#[test]
fn a_new_turn_resets_usage_but_keeps_battlefield_permissions() {
    for actor in PLAYERS {
        let mut fixture = Fixture::new(actor, 1);
        fixture.play(0).unwrap();
        fixture.game.turn.phase = Phase::PostcombatMain;
        fixture.play(1).unwrap();
        for _ in 0..4 {
            fixture.game.finish_turn().unwrap();
        }
        assert_eq!(fixture.game.turn.active_player, actor);
        assert_eq!(fixture.game.player(actor).unwrap().land_plays_used, 0);
        assert_eq!(fixture.limit(actor), 2);
        fixture.game.turn.phase = Phase::PrecombatMain;
        fixture.game.turn.step = Step::Main;
        fixture.play(2).unwrap();
        fixture.play(3).unwrap();
        assert_eq!(fixture.play(4), Err(GameError::NoLandPlaysRemaining));
    }
}

#[test]
fn illegal_timing_zones_types_stacks_and_eliminated_players_are_atomic_errors() {
    for restriction in 0..10 {
        let mut fixture = Fixture::new(PLAYERS[0], 1);
        let mut ability_stack_empty = true;
        match restriction {
            0 => fixture.game.turn.active_player = PLAYERS[1],
            1 => fixture.game.turn.phase = Phase::Beginning,
            2 => fixture.game.turn.phase = Phase::Combat,
            3 => fixture.game.turn.phase = Phase::Ending,
            4 => ability_stack_empty = false,
            5 => {
                fixture.register(
                    exploration::definition().clone(),
                    fixture.actor,
                    Zone::Stack,
                );
            }
            6 => {
                fixture.lands[0] = fixture.register(
                    forest::definition().clone(),
                    PLAYERS[1],
                    Zone::Hand(PLAYERS[1]),
                );
            }
            7 => fixture
                .game
                .move_card(fixture.lands[0], Zone::Library(fixture.actor))
                .map(|_| ())
                .unwrap(),
            8 => {
                fixture
                    .definitions
                    .insert(fixture.lands[0], exploration::definition().clone());
            }
            9 => fixture.game.player_mut(fixture.actor).unwrap().eliminated = true,
            _ => unreachable!(),
        }
        let before = fixture.game.clone();
        assert!(
            fixture
                .game
                .play_land(
                    fixture.lands[0],
                    fixture.actor,
                    &fixture.definitions,
                    EntryChoice::FirstLegal,
                    ability_stack_empty,
                )
                .is_err(),
            "restriction {restriction}"
        );
        assert_eq!(fixture.game, before, "restriction {restriction}");
    }
}

#[test]
fn missing_or_malformed_sources_overflow_and_failed_entry_leave_usage_unchanged() {
    for failure in 0..4 {
        let mut fixture = Fixture::new(PLAYERS[0], 1);
        match failure {
            0 => {
                fixture.definitions.remove(&fixture.sources[0]);
            }
            1 => {
                fixture
                    .definitions
                    .get_mut(&fixture.sources[0])
                    .unwrap()
                    .abilities[0]
                    .cost = Cost::TapSource;
            }
            2 => {
                fixture
                    .game
                    .player_mut(fixture.actor)
                    .unwrap()
                    .land_plays_allowed = u32::MAX;
            }
            3 => {
                fixture
                    .definitions
                    .insert(fixture.lands[0], stomping_ground::definition().clone());
            }
            _ => unreachable!(),
        }
        let before = fixture.game.clone();
        let choice = if failure == 3 {
            EntryChoice::Discard(fixture.lands[1])
        } else {
            EntryChoice::FirstLegal
        };
        assert!(
            fixture
                .game
                .play_land(
                    fixture.lands[0],
                    fixture.actor,
                    &fixture.definitions,
                    choice,
                    true,
                )
                .is_err()
        );
        assert_eq!(fixture.game, before);
    }
}

#[test]
fn searched_lands_do_not_consume_plays_and_each_search_entry_conserves_life() {
    for life in [2, 3, 4, 5, 40] {
        for tapped in [false, true] {
            let mut fixture = Fixture::new(PLAYERS[0], 1);
            fixture.game.player_mut(fixture.actor).unwrap().life = life;
            let first = fixture.register(
                stomping_ground::definition().clone(),
                fixture.actor,
                Zone::Library(fixture.actor),
            );
            let second = fixture.register(
                stomping_ground::definition().clone(),
                fixture.actor,
                Zone::Library(fixture.actor),
            );
            let mut effect = natures_lore::definition().abilities[0].effects[0].clone();
            let Effect::SearchLibraryPut {
                maximum,
                tapped: search_tapped,
                ..
            } = &mut effect
            else {
                panic!("expected land search");
            };
            *maximum = 2;
            *search_tapped = tapped;
            let result = fixture
                .game
                .resolve_library_search_with_entry_choice(
                    fixture.actor,
                    &effect,
                    &fixture.definitions,
                    LibrarySearchChoice::Select(vec![first, second]),
                    EntryChoice::ConserveLife,
                )
                .unwrap();
            assert_eq!(result.selected, [first, second]);
            let mut remaining = life;
            for card in [first, second] {
                let paid = !tapped && remaining > 2;
                remaining -= if paid { 2 } else { 0 };
                assert_eq!(fixture.game.object(card).unwrap().tapped, !paid);
            }
            assert_eq!(fixture.game.player(fixture.actor).unwrap().life, remaining);
            assert_eq!(
                fixture.game.player(fixture.actor).unwrap().land_plays_used,
                0
            );
            fixture.play(0).unwrap();
            fixture.play(1).unwrap();
            assert_eq!(fixture.play(2), Err(GameError::NoLandPlaysRemaining));
        }
    }
}

#[test]
fn conservative_entry_keeps_optional_nonlife_choices_and_total_payments_safe() {
    let mut fixture = Fixture::new(PLAYERS[0], 0);
    let mox = fixture.register(
        mox_diamond::definition().clone(),
        fixture.actor,
        Zone::Exile,
    );
    let result = fixture
        .game
        .enter_battlefield(
            mox,
            fixture.actor,
            &fixture.definitions,
            EntryChoice::ConserveLife,
            false,
        )
        .unwrap();
    assert!(result.entered);
    assert_eq!(result.discarded, Some(fixture.lands[0]));
    let mut double_payment = stomping_ground::definition().clone();
    double_payment
        .abilities
        .push(double_payment.abilities[0].clone());
    for life in [4, 5] {
        let card = fixture.register(double_payment.clone(), fixture.actor, Zone::Exile);
        fixture.game.player_mut(fixture.actor).unwrap().life = life;
        fixture
            .game
            .enter_battlefield(
                card,
                fixture.actor,
                &fixture.definitions,
                EntryChoice::ConserveLife,
                false,
            )
            .unwrap();
        assert_eq!(fixture.game.object(card).unwrap().tapped, life == 4);
        assert_eq!(
            fixture.game.player(fixture.actor).unwrap().life,
            if life == 4 { 4 } else { 1 }
        );
    }
}

#[test]
fn legacy_land_plays_wait_for_real_noncard_abilities_and_resume_after_resolution() {
    let actor = PLAYERS[0];
    let mut game = LegacyGame::new(4);
    game.game.turn.phase = Phase::PrecombatMain;
    game.game.turn.step = Step::Main;
    game.register_card(exploration::definition().clone(), 0, Zone::Battlefield)
        .unwrap();
    let baylen = game
        .register_card(
            baylen_the_haymaker::definition().clone(),
            0,
            Zone::Battlefield,
        )
        .unwrap();
    let source = game.registered_permanents[&baylen];
    let land = game
        .register_card(forest::definition().clone(), 0, Zone::Hand(actor))
        .unwrap();
    game.register_card(forest::definition().clone(), 0, Zone::Library(actor))
        .unwrap();
    let tokens = [1000, 1001, 1002];
    for token in tokens {
        game.permanents.insert(token, Permanent::token(token, 0, 0));
    }
    game.activate(
        baylen_the_haymaker::definition(),
        1,
        0,
        source,
        &tokens,
        &[],
        None,
    )
    .unwrap();
    assert_eq!(game.stack.len(), 1);
    assert!(game.game.cards_in(Zone::Stack).is_empty());
    let before = game.clone();
    assert!(game.play_land(land, 0, EntryChoice::FirstLegal).is_err());
    assert_eq!(game, before);
    game.resolve_top(None).unwrap();
    assert!(game.stack.is_empty());
    assert!(!game.players[0].attempted_empty_draw);
    game.play_land(land, 0, EntryChoice::FirstLegal).unwrap();
    let second = game.game.cards_in(Zone::Hand(actor))[0];
    game.play_land(second, 0, EntryChoice::FirstLegal).unwrap();
    assert_eq!(game.game.player(actor).unwrap().land_plays_used, 2);
    assert_eq!(game.players[0].hand_cards, 0);
}
