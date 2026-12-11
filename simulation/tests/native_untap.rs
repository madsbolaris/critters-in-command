use std::collections::BTreeMap;

use cic_sim::{
    codegen::generate_rust,
    engine::{GameState as LegacyGame, Permanent},
    game::{CardInstanceId, GameState, Phase, PlayerId, Step, UntapRestriction, Zone},
    generated::{baylen_the_haymaker, birds_of_paradise, forest, sol_ring, unwinding_clock},
    ir::{AbilityKind, CardDefinition, CardType, Cost},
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
    clock: CardInstanceId,
    target: CardInstanceId,
}

impl Fixture {
    fn new(controller: PlayerId, active: PlayerId) -> Self {
        let mut game = GameState::new(PLAYERS, 59).unwrap();
        game.turn.active_player = active;
        game.turn.phase = Phase::Beginning;
        game.turn.step = Step::Untap;
        let clock = game
            .register_card("Unwinding Clock", PLAYERS[0], Zone::Battlefield, false)
            .unwrap();
        game.set_controller(clock, controller).unwrap();
        let target = game
            .register_card("Sol Ring", controller, Zone::Battlefield, false)
            .unwrap();
        game.set_tapped(clock, true).unwrap();
        game.set_tapped(target, true).unwrap();
        let definitions = BTreeMap::from([
            (clock, unwinding_clock::definition().clone()),
            (target, sol_ring::definition().clone()),
        ]);
        Self {
            game,
            definitions,
            clock,
            target,
        }
    }

    fn perform(&mut self) -> Vec<CardInstanceId> {
        self.game.perform_untap_step(&self.definitions).unwrap()
    }
}

#[test]
fn exact_clock_source_and_native_output_reject_semantic_drift() {
    let source = include_str!("../references/xmage/cards/unwinding-clock/source.java");
    let definition = unwinding_clock::definition();
    let extracted = extract_card(source, "Unwinding Clock", "UnwindingClock").unwrap();
    assert_eq!(&extracted.card, definition);
    assert_eq!(
        generate_rust(definition).unwrap(),
        include_str!("../src/generated/unwinding_clock.rs")
    );
    definition.validate().unwrap();
    assert!(extract_card(source, "Wrong name", "UnwindingClock").is_err());
    for (before, after) in [
        ("!game.isActivePlayer", "game.isActivePlayer"),
        ("PhaseStep.UNTAP", "PhaseStep.UPKEEP"),
        (
            "canBeUntapped(artifact, source, game, true)",
            "canBeUntapped(artifact, source, game, false)",
        ),
        ("FilterArtifactPermanent", "FilterCreaturePermanent"),
        ("source.getControllerId()", "source.getOwnerId()"),
        ("\"{4}\"", "\"{3}\""),
    ] {
        assert_ne!(source.replace(before, after), source);
        assert!(
            extract_card(
                &source.replace(before, after),
                "Unwinding Clock",
                "UnwindingClock"
            )
            .is_err()
        );
    }
}

#[test]
fn all_845_untap_cases_and_seven_behavioral_mutations_are_verified() {
    let definition = unwinding_clock::definition();
    let cases = generate_scenarios(definition);
    assert_eq!(cases.len(), 845);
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
        7
    );
    for mutation in mutations {
        assert!(
            !verify_scenarios(
                &mutation.card,
                if mutation.requires_behavioral_kill {
                    &behavioral
                } else {
                    &cases
                }
            )
            .is_empty(),
            "survived {}",
            mutation.description
        );
    }
}

#[test]
fn every_controller_and_active_player_use_current_control_not_ownership() {
    for controller in PLAYERS {
        for active in PLAYERS {
            let mut fixture = Fixture::new(controller, active);
            let other_owner = PLAYERS[(controller.get() as usize + 2) % PLAYERS.len()];
            let stolen = fixture
                .game
                .register_card("Sol Ring", other_owner, Zone::Battlefield, false)
                .unwrap();
            fixture.game.set_controller(stolen, controller).unwrap();
            fixture.game.set_tapped(stolen, true).unwrap();
            fixture
                .definitions
                .insert(stolen, sol_ring::definition().clone());
            let before = fixture.game.player(controller).unwrap().mana_pool.clone();
            let selected = fixture.perform();
            assert_eq!(selected.len(), 3);
            assert!(!fixture.game.object(stolen).unwrap().tapped);
            assert_eq!(fixture.game.card(stolen).unwrap().owner, other_owner);
            assert!(!fixture.game.object(fixture.clock).unwrap().tapped);
            assert!(!fixture.game.object(fixture.target).unwrap().tapped);
            assert_eq!(fixture.game.card(fixture.clock).unwrap().owner, PLAYERS[0]);
            assert_eq!(
                fixture.game.object(fixture.clock).unwrap().controller,
                controller
            );
            assert_eq!(fixture.game.player(controller).unwrap().mana_pool, before);
            assert!(fixture.game.cards_in(Zone::Stack).is_empty());
            assert!(fixture.game.object(fixture.clock).unwrap().summoning_sick);
        }
    }
}

#[test]
fn artifact_filter_includes_compound_types_and_tokens_but_not_lost_artifact_types() {
    let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
    let creature = fixture
        .game
        .register_card("Birds of Paradise", PLAYERS[0], Zone::Battlefield, false)
        .unwrap();
    fixture
        .definitions
        .insert(creature, birds_of_paradise::definition().clone());
    let land = fixture
        .game
        .register_card("Forest", PLAYERS[0], Zone::Battlefield, false)
        .unwrap();
    fixture
        .definitions
        .insert(land, forest::definition().clone());
    let opponent = fixture
        .game
        .register_card("Sol Ring", PLAYERS[2], Zone::Battlefield, false)
        .unwrap();
    fixture
        .definitions
        .insert(opponent, sol_ring::definition().clone());
    let token = fixture
        .game
        .register_card("Artifact token", PLAYERS[0], Zone::Battlefield, true)
        .unwrap();
    fixture
        .definitions
        .insert(token, sol_ring::definition().clone());
    for card in [creature, land, opponent, token] {
        fixture.game.set_tapped(card, true).unwrap();
    }
    fixture
        .game
        .object_mut(creature)
        .unwrap()
        .card_types_override = Some(vec![CardType::Artifact, CardType::Creature]);
    fixture
        .game
        .object_mut(fixture.target)
        .unwrap()
        .card_types_override = Some(vec![CardType::Creature]);
    let selected = fixture.perform();
    assert!(selected.contains(&creature));
    assert!(selected.contains(&token));
    for excluded in [fixture.target, land, opponent] {
        assert!(!selected.contains(&excluded));
        assert!(fixture.game.object(excluded).unwrap().tapped);
    }
}

#[test]
fn own_step_any_step_and_absolute_prohibitions_are_distinct() {
    for restriction in [
        UntapRestriction::DuringControllerUntapStep,
        UntapRestriction::DuringAnyUntapStep,
        UntapRestriction::Never,
    ] {
        for active in [PLAYERS[0], PLAYERS[1]] {
            let mut fixture = Fixture::new(PLAYERS[0], active);
            fixture
                .game
                .object_mut(fixture.target)
                .unwrap()
                .untap_restrictions
                .insert(restriction);
            fixture.perform();
            let allowed =
                restriction == UntapRestriction::DuringControllerUntapStep && active != PLAYERS[0];
            assert_eq!(
                fixture.game.object(fixture.target).unwrap().tapped,
                !allowed
            );
            let direct = fixture.game.untap(fixture.target).unwrap();
            assert_eq!(direct, !allowed && restriction != UntapRestriction::Never);
            assert_eq!(
                fixture.game.object(fixture.target).unwrap().tapped,
                restriction == UntapRestriction::Never
            );
        }
    }
    let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
    fixture
        .game
        .object_mut(fixture.clock)
        .unwrap()
        .untap_restrictions
        .insert(UntapRestriction::Never);
    fixture.perform();
    assert!(fixture.game.object(fixture.clock).unwrap().tapped);
    assert!(!fixture.game.object(fixture.target).unwrap().tapped);
}

#[test]
fn source_lifecycle_and_control_changes_recompute_permission_without_accumulation() {
    for action in ["removed", "exiled", "stolen", "hand"] {
        let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
        match action {
            "removed" => {
                fixture
                    .game
                    .object_mut(fixture.clock)
                    .unwrap()
                    .abilities_removed = true
            }
            "exiled" => {
                fixture.game.move_card(fixture.clock, Zone::Exile).unwrap();
            }
            "stolen" => fixture
                .game
                .set_controller(fixture.clock, PLAYERS[2])
                .unwrap(),
            "hand" => {
                fixture
                    .game
                    .move_card(fixture.clock, Zone::Hand(PLAYERS[0]))
                    .unwrap();
            }
            _ => unreachable!(),
        }
        fixture.perform();
        assert!(
            fixture.game.object(fixture.target).unwrap().tapped,
            "{action}"
        );
        if action == "exiled" {
            fixture
                .game
                .move_card(fixture.clock, Zone::Battlefield)
                .unwrap();
            fixture.game.turn.phase = Phase::PrecombatMain;
            fixture.game.turn.step = Step::Main;
            fixture.game.start_untap_step().unwrap();
            fixture.perform();
            assert!(!fixture.game.object(fixture.target).unwrap().tapped);
        }
    }
}

#[test]
fn untapping_is_idempotent_per_step_not_per_turn_and_multiple_sources_do_not_repeat_it() {
    let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
    let second = fixture
        .game
        .register_card("Unwinding Clock", PLAYERS[0], Zone::Battlefield, false)
        .unwrap();
    fixture
        .definitions
        .insert(second, unwinding_clock::definition().clone());
    fixture.perform();
    fixture.game.set_tapped(fixture.target, true).unwrap();
    assert!(fixture.perform().is_empty());
    assert!(fixture.game.object(fixture.target).unwrap().tapped);
    let before = fixture.game.clone();
    assert!(fixture.game.start_untap_step().is_err());
    assert_eq!(fixture.game, before);
    fixture.game.turn.phase = Phase::PostcombatMain;
    fixture.game.turn.step = Step::Main;
    fixture.game.start_untap_step().unwrap();
    fixture.perform();
    assert!(!fixture.game.object(fixture.target).unwrap().tapped);
    assert_eq!(fixture.game.turn.number, before.turn.number);
}

#[test]
fn invalid_phase_stack_source_or_definition_is_atomic() {
    for fault in [
        "upkeep",
        "main",
        "stack",
        "missing-source",
        "missing-target",
        "invalid-source",
        "eliminated",
    ] {
        let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
        match fault {
            "upkeep" => fixture.game.turn.step = Step::Upkeep,
            "main" => {
                fixture.game.turn.phase = Phase::PrecombatMain;
                fixture.game.turn.step = Step::Main;
            }
            "stack" => {
                let id = fixture
                    .game
                    .register_card("Sol Ring", PLAYERS[1], Zone::Stack, false)
                    .unwrap();
                fixture
                    .definitions
                    .insert(id, sol_ring::definition().clone());
            }
            "missing-source" => {
                fixture.definitions.remove(&fixture.clock);
            }
            "missing-target" => {
                fixture.definitions.remove(&fixture.target);
            }
            "invalid-source" => {
                let definition = fixture.definitions.get_mut(&fixture.clock).unwrap();
                definition.abilities[0].kind = AbilityKind::Activated;
                definition.abilities[0].cost = Cost::TapSource;
                assert!(definition.validate().is_err());
            }
            "eliminated" => fixture.game.player_mut(PLAYERS[1]).unwrap().eliminated = true,
            _ => unreachable!(),
        }
        let before = fixture.game.clone();
        assert!(
            fixture
                .game
                .perform_untap_step(&fixture.definitions)
                .is_err(),
            "{fault}"
        );
        assert_eq!(fixture.game, before, "{fault}");
    }
}

#[test]
fn eliminated_players_neither_take_turns_nor_grant_untaps() {
    let mut fixture = Fixture::new(PLAYERS[2], PLAYERS[0]);
    fixture.game.player_mut(PLAYERS[2]).unwrap().eliminated = true;
    assert!(fixture.perform().is_empty());
    fixture.game.player_mut(PLAYERS[1]).unwrap().eliminated = true;
    fixture.game.finish_turn().unwrap();
    assert_eq!(fixture.game.turn.active_player, PLAYERS[3]);
    assert_eq!(fixture.game.turn.number, 2);
    fixture.game.finish_turn().unwrap();
    assert_eq!(fixture.game.turn.active_player, PLAYERS[0]);
    for player in PLAYERS {
        fixture.game.player_mut(player).unwrap().eliminated = true;
    }
    let before = fixture.game.clone();
    assert!(fixture.game.finish_turn().is_err());
    assert_eq!(fixture.game, before);
}

#[test]
fn legacy_wrapper_untaps_and_skips_eliminated_turns() {
    let mut legacy = LegacyGame::new(4);
    let clock = legacy
        .register_card(unwinding_clock::definition().clone(), 0, Zone::Battlefield)
        .unwrap();
    legacy.game.set_tapped(clock, true).unwrap();
    legacy.game.turn.active_player = PLAYERS[1];
    legacy.active_player = 1;
    legacy.game.turn.phase = Phase::Beginning;
    legacy.game.turn.step = Step::Untap;
    legacy.perform_untap_step().unwrap();
    assert!(!legacy.game.object(clock).unwrap().tapped);
    legacy.game.player_mut(PLAYERS[2]).unwrap().eliminated = true;
    legacy.end_turn();
    assert_eq!(legacy.game.turn.active_player, PLAYERS[3]);
    assert_eq!(legacy.active_player, 3);
}

#[test]
fn genuinely_pending_baylen_ability_prevents_legacy_untap_atomically() {
    let mut legacy = LegacyGame::new(4);
    let baylen = legacy
        .register_card(
            baylen_the_haymaker::definition().clone(),
            0,
            Zone::Battlefield,
        )
        .unwrap();
    legacy
        .register_card(unwinding_clock::definition().clone(), 0, Zone::Battlefield)
        .unwrap();
    legacy
        .register_card(forest::definition().clone(), 0, Zone::Library(PLAYERS[0]))
        .unwrap();
    let source = legacy.registered_permanents[&baylen];
    let tokens = [1000, 1001, 1002];
    for token in tokens {
        legacy
            .permanents
            .insert(token, Permanent::token(token, 0, 0));
    }
    legacy
        .activate(
            baylen_the_haymaker::definition(),
            1,
            0,
            source,
            &tokens,
            &[],
            None,
        )
        .unwrap();
    assert_eq!(legacy.stack.len(), 1);
    assert!(legacy.game.cards_in(Zone::Stack).is_empty());
    legacy.game.turn.phase = Phase::Beginning;
    legacy.game.turn.step = Step::Untap;
    let before = legacy.clone();
    assert!(legacy.perform_untap_step().is_err());
    assert_eq!(legacy, before);
    legacy.resolve_top(None).unwrap();
    legacy.perform_untap_step().unwrap();
}
#[test]
fn stun_replaces_one_attempt_per_step_not_one_attempt_per_clock() {
    for copies in 1..=3 {
        for active in [PLAYERS[0], PLAYERS[1]] {
            let mut fixture = Fixture::new(PLAYERS[0], active);
            for _ in 1..copies {
                let id = fixture
                    .game
                    .register_card("Unwinding Clock", PLAYERS[0], Zone::Battlefield, false)
                    .unwrap();
                fixture
                    .definitions
                    .insert(id, unwinding_clock::definition().clone());
            }

            fixture.game.add_counter(fixture.target, "stun", 2).unwrap();
            let selected = fixture.perform();
            assert!(!selected.contains(&fixture.target));
            assert!(fixture.game.object(fixture.target).unwrap().tapped);
            assert_eq!(
                fixture.game.object(fixture.target).unwrap().counters["stun"],
                1
            );
            assert!(fixture.perform().is_empty());
            assert_eq!(
                fixture.game.object(fixture.target).unwrap().counters["stun"],
                1
            );
            fixture.game.turn.phase = Phase::PrecombatMain;
            fixture.game.turn.step = Step::Main;
            fixture.game.start_untap_step().unwrap();
            fixture.perform();
            assert!(fixture.game.object(fixture.target).unwrap().tapped);
            assert!(
                !fixture
                    .game
                    .object(fixture.target)
                    .unwrap()
                    .counters
                    .contains_key("stun")
            );
            fixture.game.turn.phase = Phase::PrecombatMain;
            fixture.game.start_untap_step().unwrap();
            fixture.perform();
            assert!(!fixture.game.object(fixture.target).unwrap().tapped);
        }
    }
    let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
    fixture.game.add_counter(fixture.target, "stun", 1).unwrap();
    fixture.game.set_tapped(fixture.target, false).unwrap();
    fixture.perform();
    assert_eq!(
        fixture.game.object(fixture.target).unwrap().counters["stun"],
        1
    );
}

#[test]
fn prohibited_untap_does_not_consume_a_stun_counter() {
    for restriction in [
        UntapRestriction::DuringControllerUntapStep,
        UntapRestriction::DuringAnyUntapStep,
        UntapRestriction::Never,
    ] {
        for active in [PLAYERS[0], PLAYERS[1]] {
            let mut fixture = Fixture::new(PLAYERS[0], active);
            fixture
                .game
                .object_mut(fixture.target)
                .unwrap()
                .untap_restrictions
                .insert(restriction);
            fixture.game.add_counter(fixture.target, "stun", 1).unwrap();
            fixture.perform();
            let consumed =
                restriction == UntapRestriction::DuringControllerUntapStep && active != PLAYERS[0];
            assert!(fixture.game.object(fixture.target).unwrap().tapped);
            assert_eq!(
                fixture
                    .game
                    .object(fixture.target)
                    .unwrap()
                    .counters
                    .get("stun")
                    .copied()
                    .unwrap_or(0),
                u32::from(!consumed)
            );
        }
    }
}

#[test]
fn untap_entry_and_turn_number_overflow_fail_before_mutating_state() {
    let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
    fixture.game.turn.phase = Phase::PostcombatMain;
    fixture.game.turn.step = Step::Main;
    fixture
        .game
        .register_card("Sol Ring", PLAYERS[1], Zone::Stack, false)
        .unwrap();
    let before = fixture.game.clone();
    assert!(fixture.game.start_untap_step().is_err());
    assert_eq!(fixture.game, before);

    let mut fixture = Fixture::new(PLAYERS[0], PLAYERS[1]);
    fixture.game.turn.number = u64::MAX;
    fixture.game.mark_damage(fixture.target, 1).unwrap();
    let before = fixture.game.clone();
    assert!(fixture.game.finish_turn().is_err());
    assert_eq!(fixture.game, before);
}
