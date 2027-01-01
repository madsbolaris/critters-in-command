use super::*;
use crate::ir::{Ability, Cost, Subtype, Supertype};

#[test]
fn p59_requires_the_audited_stack_and_seed() {
    let error = anyhow::anyhow!(
        "stack resolution exceeded 500 objects; still on the stack: {{\"ability of Harvestrite Host\": 398}}"
    );
    assert!(known_p59("Baylen, the Haymaker", 2048, &error));
    assert!(!known_p59("Baylen, the Haymaker", 4904, &error));
    assert!(!known_p59("Bello, Bard of the Brambles", 2048, &error));
    assert!(!known_p59(
        "Baylen, the Haymaker",
        2048,
        &anyhow::anyhow!("unrelated")
    ));
}

fn mana_ability(mana: ManaSymbol) -> Ability {
    Ability {
        kind: AbilityKind::Mana,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::AddMana { mana, amount: 1 }],
    }
}

fn forest() -> CardDefinition {
    CardDefinition {
        name: "Forest".into(),
        mana_cost: vec![],
        supertypes: vec![Supertype::Basic],
        card_types: vec![CardType::Land],
        subtypes: vec![Subtype::Forest],
        power: 0,
        toughness: 0,
        abilities: vec![mana_ability(ManaSymbol::Green)],
        other_face: None,
    }
}

fn creature(name: &str, cost: Vec<ManaSymbol>, power: i32, legendary: bool) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: if legendary {
            vec![Supertype::Legendary]
        } else {
            vec![]
        },
        card_types: vec![CardType::Creature],
        subtypes: vec![],
        power,
        toughness: power,
        abilities: vec![],
        other_face: None,
    }
}

/// A 100-card vanilla deck: commander first, 40 Forests, 59 two- and three-drop creatures.
fn vanilla_deck() -> Vec<CardDefinition> {
    let mut deck = vec![creature(
        "Planner Test Commander",
        vec![ManaSymbol::Generic(2), ManaSymbol::Green],
        4,
        true,
    )];
    for _ in 0..40 {
        deck.push(forest());
    }
    for index in 0..59 {
        if index % 2 == 0 {
            deck.push(creature(
                "Bear",
                vec![ManaSymbol::Generic(1), ManaSymbol::Green],
                2,
                false,
            ));
        } else {
            deck.push(creature(
                "Ogre",
                vec![ManaSymbol::Generic(2), ManaSymbol::Green],
                3,
                false,
            ));
        }
    }
    deck
}

#[test]
fn vanilla_deck_is_fully_supported_and_wins_every_game() {
    let deck = vanilla_deck();
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    for seed in 1..=20 {
        let (result, metrics) = simulate(&deck, 0, seed, 30).unwrap();
        assert_eq!(
            result.outcome,
            GoldfishOutcome::OpponentsDefeated,
            "seed {seed}"
        );
        assert!(result.permanents_cast >= 5, "seed {seed}: {result:?}");
        assert_eq!(metrics.knockout_turns.len(), 3, "seed {seed}");
        assert!(metrics.commander_first_cast_turn.is_some());
        assert_eq!(metrics.commander_casts, 1);
    }
}

#[test]
fn planner_games_are_pure_functions_of_the_seed() {
    let deck = vanilla_deck();
    for seed in [1, 7, 1234] {
        let first = simulate(&deck, 0, seed, 30).unwrap();
        let second = simulate(&deck, 0, seed, 30).unwrap();
        assert_eq!(first.0, second.0);
        assert_eq!(first.1, second.1);
    }
    let a = simulate(&deck, 0, 1, 30).unwrap().0;
    let b = simulate(&deck, 0, 2, 30).unwrap().0;
    assert_ne!((a.turns, a.cards_remaining, a.permanents_cast), (0, 0, 0));
    assert_ne!(a, b);
}

#[test]
fn opening_library_and_hand_match_the_old_runtime_for_the_same_seed() {
    let deck = vanilla_deck();
    for seed in [1, 2, 3, 99] {
        let planner = Planner::new(&deck, 0, seed).unwrap();
        let old = crate::goldfish::prepare_game(&deck, 0, seed).unwrap();
        let names = |state: &game::GameState, zone: game::Zone| -> Vec<(u64, String)> {
            state
                .cards_in(zone)
                .iter()
                .map(|card| (card.get(), state.card(*card).unwrap().name.clone()))
                .collect()
        };
        for zone in [
            game::Zone::Hand(player_id(ME)),
            game::Zone::Library(player_id(ME)),
        ] {
            assert_eq!(names(&planner.state.game, zone), names(&old.state, zone));
        }
    }
}

#[test]
fn commander_is_cast_from_the_command_zone_with_tax_on_the_verified_engine() {
    let deck = vanilla_deck();
    let mut planner = Planner::new(&deck, 0, 5).unwrap();
    let commander = planner.commander;
    let cost = planner.state.casting_cost_for(commander, ME, None).unwrap();
    assert_eq!(cost.additional_generic, 0);
    // Three untapped Forests: tap them and cast the commander.
    for _ in 0..3 {
        let id = planner
            .state
            .register_card(forest(), ME, game::Zone::Battlefield)
            .unwrap();
        planner.state.game.object_mut(id).unwrap().summoning_sick = false;
    }
    planner.state.sync_zone_counts().unwrap();
    planner.state.game.turn.phase = game::Phase::PrecombatMain;
    planner.state.game.turn.step = game::Step::Main;
    assert!(planner.cast_next().unwrap());
    assert_eq!(
        planner.state.game.zone_of(commander),
        Ok(game::Zone::Battlefield)
    );
    assert!(
        planner
            .state
            .events
            .contains(&engine::Event::CastFromCommandZone(commander, ME))
    );
    assert_eq!(planner.state.game.commander_tax(commander), Ok(2));
}

#[test]
fn coverage_refuses_unsupported_cards_by_name() {
    let mut deck = vanilla_deck();
    let mut x_spell = creature("X Beast", vec![ManaSymbol::X, ManaSymbol::Green], 1, false);
    x_spell.abilities.push(Ability {
        kind: AbilityKind::Activated,
        trigger: None,
        activation_condition: None,
        cost: Cost::TapSource,
        targets: vec![],
        effects: vec![Effect::DrawCards { amount: 1 }],
    });
    deck[1] = x_spell;
    let report = coverage::coverage(&deck, 0);
    let gaps = &report.unsupported["X Beast"];
    assert!(gaps.iter().any(|gap| gap.contains("{X} cost")), "{gaps:?}");
    assert!(
        gaps.iter()
            .any(|gap| gap.starts_with("ability 0: activated ability")),
        "{gaps:?}"
    );
}

#[test]
fn bello_and_baylen_coverage_reports_name_every_gap() {
    for (path, commander) in [
        (
            "reports/dumpster-dig.compile.json",
            "Bello, Bard of the Brambles",
        ),
        ("reports/baylen.compile.json", "Baylen, the Haymaker"),
    ] {
        let deck: CompiledDeck = serde_json::from_str(
            &fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap(),
        )
        .unwrap();
        let definitions = crate::goldfish::expand_deck(&deck).unwrap();
        let index = crate::goldfish::resolve_commander_index(&deck, commander).unwrap();
        let report = coverage::coverage(&definitions, index);
        // One row per distinct name (Baylen's list has two Forest entries).
        let distinct: std::collections::BTreeSet<&str> =
            deck.cards.iter().map(|card| card.name.as_str()).collect();
        assert_eq!(report.cards.len(), distinct.len(), "{path}");
        for (name, reasons) in &report.unsupported {
            assert!(!reasons.is_empty(), "{name}");
        }
        // Basic lands are always supported.
        assert_eq!(
            report.cards.get("Forest").map(String::as_str),
            Some("supported")
        );
    }
}

#[test]
fn fetch_lands_with_land_subtype_filters_are_supported() {
    let deck: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let definitions = crate::goldfish::expand_deck(&deck).unwrap();
    let index =
        crate::goldfish::resolve_commander_index(&deck, "Bello, Bard of the Brambles").unwrap();
    let report = coverage::coverage(&definitions, index);
    for name in [
        "Arid Mesa",
        "Bloodstained Mire",
        "Misty Rainforest",
        "Scalding Tarn",
        "Verdant Catacombs",
        "Windswept Heath",
        "Wooded Foothills",
        "Prismatic Vista",
    ] {
        assert_eq!(
            report.cards.get(name).map(String::as_str),
            Some("supported"),
            "{name}"
        );
    }
}

#[test]
fn untargeted_ramp_sorcery_is_cast_and_resolved_on_the_verified_engine() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let growth = bello
        .cards
        .iter()
        .find(|card| card.name == "Rampant Growth")
        .and_then(|card| card.definition.clone())
        .unwrap();
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(41).step_by(3) {
        *card = growth.clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut spells = 0;
    for seed in 1..=10 {
        let (result, metrics) = simulate(&deck, 0, seed, 30).unwrap();
        assert_eq!(
            result.outcome,
            GoldfishOutcome::OpponentsDefeated,
            "seed {seed}"
        );
        let cast: u32 = metrics.turns.iter().map(|turn| turn.spells_cast).sum();
        spells += cast as usize - result.permanents_cast;
    }
    assert!(spells > 0, "no Rampant Growth was cast in 10 games");
}

/// Slice 4 trigger families on the engine: City of Brass's "becomes tapped" trigger
/// (`PermanentTapped`) and Garruk's Uprising's "creature with power 4 or greater enters"
/// trigger (`ControlledCreatureEnters`) are raised by the engine's own actions and resolved by
/// the planner.
#[test]
fn engine_raised_tap_and_enter_triggers_resolve_in_planner_games() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let named = |name: &str| {
        bello
            .cards
            .iter()
            .find(|card| card.name == name)
            .and_then(|card| card.definition.clone())
            .unwrap()
    };
    let city = named("City of Brass");
    let uprising = named("Garruk's Uprising");
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(1).take(40).step_by(2) {
        *card = city.clone();
    }
    for card in deck.iter_mut().skip(41).step_by(4) {
        *card = uprising.clone();
    }
    for (index, card) in deck.iter_mut().enumerate().skip(43).step_by(4) {
        *card = creature(
            &format!("Big {index}"),
            vec![ManaSymbol::Generic(3), ManaSymbol::Green],
            4,
            false,
        );
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut damaged = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        if planner.state.players[ME].life < STARTING_LIFE {
            damaged += 1;
        }
    }
    assert!(damaged > 0, "City of Brass never dealt damage in 10 games");
}

/// Slice 5 idle-mana tutors on the engine: Moonsilver Key's `{1}, {T}, sacrifice` search is
/// activated once the main phase can cast nothing more, paid by other sources, and resolved
/// by the engine with the planner's chosen card (the Key ends in the graveyard).
#[test]
fn idle_mana_tutor_activation_is_paid_and_resolved_on_the_verified_engine() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let key = bello
        .cards
        .iter()
        .find(|card| card.name == "Moonsilver Key")
        .and_then(|card| card.definition.clone())
        .unwrap();
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(41).step_by(4) {
        *card = key.clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut sacrificed = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        let graveyard = planner
            .state
            .game
            .cards_in(game::Zone::Graveyard(player_id(ME)))
            .to_vec();
        sacrificed += graveyard
            .iter()
            .filter(|card| planner.definition(**card).unwrap().name == "Moonsilver Key")
            .count();
    }
    assert!(
        sacrificed > 0,
        "Moonsilver Key was never activated in 10 games"
    );
}

/// Slice 6 on the engine: a modal double-faced land plays the face that fills the colour
/// demand (Cragcrown Pathway's green back in a green deck), The Mightstone and Weakstone's
/// modal entry trigger resolves its draw mode, and Commune with Dinosaurs is cast as a last
/// resort and resolved with the planner's look-and-pick.
#[test]
fn modal_faces_modal_entry_and_look_pick_resolve_on_the_verified_engine() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let named = |name: &str| {
        bello
            .cards
            .iter()
            .find(|card| card.name == name)
            .and_then(|card| card.definition.clone())
            .unwrap()
    };
    let pathway = named("Cragcrown Pathway");
    let mightstone = named("The Mightstone and Weakstone");
    let commune = named("Commune with Dinosaurs");
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(1).take(40).step_by(4) {
        *card = pathway.clone();
    }
    for card in deck.iter_mut().skip(41).step_by(6) {
        *card = mightstone.clone();
    }
    for card in deck.iter_mut().skip(44).step_by(6) {
        *card = commune.clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let (mut green_faces, mut spells, mut mightstones) = (0, 0, 0);
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        assert_eq!(
            planner.outcome,
            GoldfishOutcome::OpponentsDefeated,
            "seed {seed}"
        );
        for card in planner.state.game.cards_in(game::Zone::Battlefield) {
            match planner.definition(*card).unwrap().name.as_str() {
                "Timbercrown Pathway" => green_faces += 1,
                "The Mightstone and Weakstone" => mightstones += 1,
                _ => {}
            }
        }
        // Commune is the deck's only instant or sorcery.
        let cast: u32 = planner
            .metrics
            .turns
            .iter()
            .map(|turn| turn.spells_cast)
            .sum();
        spells += cast as usize - planner.permanents_cast;
    }
    assert!(green_faces > 0, "the green face was never played");
    assert!(
        mightstones > 0,
        "The Mightstone and Weakstone was never cast"
    );
    assert!(spells > 0, "Commune with Dinosaurs was never cast");
}

/// Slice 6 Aura ramp on the engine: Wild Growth and Utopia Sprawl are cast on a land (a
/// Forest for Utopia Sprawl), enter attached, and their mana is planned by the mana probe.
#[test]
fn aura_ramp_is_cast_on_a_land_and_its_mana_is_used() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let named = |name: &str| {
        bello
            .cards
            .iter()
            .find(|card| card.name == name)
            .and_then(|card| card.definition.clone())
            .unwrap()
    };
    let growth = named("Wild Growth");
    let sprawl = named("Utopia Sprawl");
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(41).step_by(6) {
        *card = growth.clone();
    }
    for card in deck.iter_mut().skip(44).step_by(6) {
        *card = sprawl.clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut attached = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        assert_eq!(
            planner.outcome,
            GoldfishOutcome::OpponentsDefeated,
            "seed {seed}"
        );
        for card in planner.state.game.cards_in(game::Zone::Battlefield) {
            let name = planner.definition(*card).unwrap().name.as_str();
            if name == "Wild Growth" || name == "Utopia Sprawl" {
                attached += 1;
            }
        }
    }
    assert!(attached > 0, "no Aura ramp card was cast in 10 games");
}

/// Slice 7 on the engine: the policy activations of the old runtime (Voltaic Key's untap,
/// Quicksilver Amulet's put-from-hand, Hammer of Purphoros' land-for-a-Golem) are chosen by
/// the planner and paid, targeted and resolved by the verified engine.
#[test]
fn policy_activations_are_paid_and_resolved_on_the_verified_engine() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let named = |name: &str| {
        bello
            .cards
            .iter()
            .find(|card| card.name == name)
            .and_then(|card| card.definition.clone())
            .unwrap()
    };
    let mut deck = vanilla_deck();
    let cards = [
        named("Voltaic Key"),
        named("Quicksilver Amulet"),
        named("Hammer of Purphoros"),
        named("Trading Post"),
    ];
    for (slot, card) in deck.iter_mut().skip(41).step_by(3).enumerate() {
        *card = cards[slot % cards.len()].clone();
    }
    // Hammer of Purphoros' Golem costs {2}{R}: a quarter of the lands are Mountains.
    for card in deck.iter_mut().skip(1).take(40).step_by(4) {
        *card = named("Mountain");
    }
    // Big creatures the Amulet can put in before they are castable.
    for card in deck.iter_mut().skip(42).step_by(3) {
        *card = creature(
            "Wurm",
            vec![ManaSymbol::Generic(6), ManaSymbol::Green],
            7,
            false,
        );
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut used = std::collections::BTreeMap::<String, u32>::new();
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        for (name, count) in &planner.policy_activations {
            *used.entry(name.clone()).or_default() += count;
        }
    }
    for name in ["Quicksilver Amulet", "Hammer of Purphoros"] {
        assert!(
            used.get(name).copied().unwrap_or(0) > 0,
            "{name} never activated: {used:?}"
        );
    }
}

/// Slice 8 on the engine: Gamble is cast only for a pick with a positive expected gain and
/// resolved by the engine with the planner's pick and a keyed random discard; the games stay
/// pure functions of the seed.
#[test]
fn random_discard_tutor_is_cast_and_resolved_on_the_verified_engine() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let named = |name: &str| {
        bello
            .cards
            .iter()
            .find(|card| card.name == name)
            .and_then(|card| card.definition.clone())
            .unwrap()
    };
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(1).take(40).step_by(4) {
        *card = named("Mountain");
    }
    for card in deck.iter_mut().skip(41).step_by(5) {
        *card = named("Gamble");
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut casts = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        casts += planner.metrics.random_tutor_casts;
        let mut again = Planner::new(&deck, 0, seed).unwrap();
        again.play(30).unwrap();
        assert_eq!(
            again.metrics.random_tutor_casts,
            planner.metrics.random_tutor_casts
        );
        assert_eq!(again.turns_played, planner.turns_played);
    }
    assert!(casts > 0, "Gamble was never cast in 10 games");
}

/// Slice 9 on the engine: Finale of Devastation is cast with X chosen by its policy, the
/// engine resolves the library-or-graveyard search with the planner's creature, and the games
/// stay pure functions of the seed.
#[test]
fn finale_of_devastation_fetches_a_creature_on_the_verified_engine() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let finale = bello
        .cards
        .iter()
        .find(|card| card.name == "Finale of Devastation")
        .and_then(|card| card.definition.clone())
        .unwrap();
    assert!(finale::is_finale(&finale));
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(41).step_by(6) {
        *card = finale.clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut casts = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        casts += planner.finale_casts[1];
        let mut again = Planner::new(&deck, 0, seed).unwrap();
        again.play(30).unwrap();
        assert_eq!(again.finale_casts, planner.finale_casts);
        assert_eq!(again.turns_played, planner.turns_played);
        assert_eq!(again.permanents_cast, planner.permanents_cast);
    }
    assert!(casts > 0, "Finale was never cast as a tutor in 10 games");
}

/// Slice 10 on the engine: Trumpeting Carnosaur's Discover 5 is answered by the planner (free
/// cast of a castable permanent, keyed bottom order) and resolved by the engine; the games
/// stay pure functions of the seed.
#[test]
fn discover_is_answered_and_resolved_on_the_verified_engine() {
    let bello: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/dumpster-dig.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let carnosaur = bello
        .cards
        .iter()
        .find(|card| card.name == "Trumpeting Carnosaur")
        .and_then(|card| card.definition.clone())
        .unwrap();
    let mountain = bello
        .cards
        .iter()
        .find(|card| card.name == "Mountain")
        .and_then(|card| card.definition.clone())
        .unwrap();
    // Half the lands are Mountains ({4}{R}{R}) and half the spells Carnosaurs.
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(1).take(40).step_by(2) {
        *card = mountain.clone();
    }
    for card in deck.iter_mut().skip(41).step_by(2) {
        *card = carnosaur.clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut free = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        free += planner.discover_free_casts;
        let mut again = Planner::new(&deck, 0, seed).unwrap();
        again.play(30).unwrap();
        assert_eq!(again.discover_free_casts, planner.discover_free_casts);
        assert_eq!(again.turns_played, planner.turns_played);
        assert_eq!(again.permanents_cast, planner.permanents_cast);
    }
    assert!(free > 0, "Discover never cast a hit in 10 games");
}

/// Slice 11 on the engine: X token makers (spells, convoke, enters triggers, ravenous) are
/// cast with the largest payable X and resolved by the engine; seed purity holds.
#[test]
fn x_token_makers_are_cast_and_resolved_on_the_verified_engine() {
    let baylen: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reports/baylen.compile.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let named = |name: &str| {
        baylen
            .cards
            .iter()
            .find(|card| card.name == name)
            .and_then(|card| card.definition.clone())
            .unwrap()
    };
    let makers = [
        "Secure the Wastes",
        "March of the Multitudes",
        "Springleaf Parade",
        "Jacked Rabbit",
        "Awaken the Woods",
        "Grand Crescendo",
    ];
    for name in makers {
        assert!(xtokens::is_x_token_card(&named(name)), "{name}");
    }
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(1).take(40).step_by(4) {
        *card = named("Plains");
    }
    for (index, card) in deck.iter_mut().skip(41).step_by(5).enumerate() {
        *card = named(makers[index % makers.len()]);
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut casts = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        casts += planner.x_token_casts;
        let mut again = Planner::new(&deck, 0, seed).unwrap();
        again.play(30).unwrap();
        assert_eq!(
            (
                again.x_token_casts,
                again.x_token_x_total,
                again.turns_played
            ),
            (
                planner.x_token_casts,
                planner.x_token_x_total,
                planner.turns_played
            )
        );
    }
    assert!(casts > 0, "no X token maker was cast in 10 games");
}

/// A card definition from a compiled deck report.
fn compiled_card(report: &str, name: &str) -> CardDefinition {
    let deck: CompiledDeck = serde_json::from_str(
        &fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("reports")
                .join(report),
        )
        .unwrap(),
    )
    .unwrap();
    deck.cards
        .iter()
        .find(|card| card.name == name)
        .and_then(|card| card.definition.clone())
        .unwrap_or_else(|| panic!("{name} not in {report}"))
}

/// The vanilla deck with every `land_step`-th Forest replaced by `land` (if any) and the
/// spells replaced in turn by `cards`, every `card_step`-th slot. Asserts full coverage, plays
/// 10 seeds twice (seed purity) and returns the first planner of each seed.
fn family_games(
    land: Option<(CardDefinition, usize)>,
    cards: &[CardDefinition],
    card_step: usize,
) -> Vec<Planner> {
    let mut deck = vanilla_deck();
    if let Some((land, step)) = land {
        for card in deck.iter_mut().skip(1).take(40).step_by(step) {
            *card = land.clone();
        }
    }
    for (index, card) in deck.iter_mut().skip(41).step_by(card_step).enumerate() {
        *card = cards[index % cards.len()].clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut planners = Vec::new();
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        let mut again = Planner::new(&deck, 0, seed).unwrap();
        again.play(30).unwrap();
        assert_eq!(
            (
                again.turns_played,
                again.permanents_cast,
                again.drawn(),
                &again.policy_activations
            ),
            (
                planner.turns_played,
                planner.permanents_cast,
                planner.drawn(),
                &planner.policy_activations
            ),
            "seed {seed}"
        );
        planners.push(planner);
    }
    planners
}

fn activations(planners: &[Planner], name: &str) -> u32 {
    planners
        .iter()
        .map(|planner| planner.policy_activations.get(name).copied().unwrap_or(0))
        .sum()
}

/// Slice 14: scry 1 and Sylvan Library resolve with the planner's answers on the engine.
#[test]
fn scry_and_sylvan_library_are_answered_on_the_verified_engine() {
    let cards = [
        compiled_card("baylen.compile.json", "Valley Questcaller"),
        compiled_card("baylen.compile.json", "Sylvan Library"),
    ];
    let plains = compiled_card("baylen.compile.json", "Plains");
    let planners = family_games(Some((plains, 4)), &cards, 4);
    // Sylvan Library pays 4 life for a kept card in at least one game.
    assert!(
        planners
            .iter()
            .any(|planner| planner.state.players[ME].life < 40),
        "Sylvan Library never kept a card for life"
    );
}

/// Slice 15: reviewed no-choice effects and the cast guards.
#[test]
fn no_choice_families_resolve_on_the_verified_engine() {
    let cards = [
        compiled_card("baylen.compile.json", "Craterhoof Behemoth"),
        compiled_card("baylen.compile.json", "Hare Apparent"),
        compiled_card("baylen.compile.json", "Second Harvest"),
        compiled_card("baylen.compile.json", "Raise the Past"),
        compiled_card("baylen.compile.json", "Enduring Vitality"),
        compiled_card("dumpster-dig.compile.json", "Vaultborn Tyrant"),
    ];
    let plains = compiled_card("baylen.compile.json", "Plains");
    family_games(Some((plains, 3)), &cards, 4);
}

/// Slice 16: Ghalta puts creature cards from hand.
#[test]
fn ghalta_puts_creatures_from_hand_on_the_verified_engine() {
    let cards = [compiled_card(
        "dumpster-dig.compile.json",
        "Ghalta, Stampede Tyrant",
    )];
    family_games(None, &cards, 3);
}

/// Slice 17-21: exile play (Jeska's Will, Bonehoard Dracosaur), The One Ring, Mystic Forge,
/// Aggravated Assault, Hanweir Battlements.
#[test]
fn exile_ring_forge_assault_haste_on_the_verified_engine() {
    let cards = [
        compiled_card("dumpster-dig.compile.json", "Jeska's Will"),
        compiled_card("dumpster-dig.compile.json", "Bonehoard Dracosaur"),
        compiled_card("dumpster-dig.compile.json", "The One Ring"),
        compiled_card("dumpster-dig.compile.json", "Mystic Forge"),
        compiled_card("dumpster-dig.compile.json", "Aggravated Assault"),
        compiled_card("dumpster-dig.compile.json", "Hanweir Battlements"),
    ];
    let mountain = compiled_card("dumpster-dig.compile.json", "Mountain");
    let deck_games = family_games(Some((mountain, 2)), &cards, 3);
    assert!(
        activations(&deck_games, "The One Ring") > 0,
        "Ring never drew"
    );
    assert!(
        activations(&deck_games, "Aggravated Assault") > 0,
        "Assault never activated"
    );
}

/// Slice 22: Urza's Saga's chapters, Construct activations and chapter III search.
#[test]
fn urzas_saga_chapters_are_driven_on_the_verified_engine() {
    let cards = [
        compiled_card("dumpster-dig.compile.json", "Urza's Saga"),
        compiled_card("dumpster-dig.compile.json", "Sol Ring"),
    ];
    let planners = family_games(None, &cards, 4);
    assert!(
        activations(&planners, "Urza's Saga") > 0,
        "no Construct was made"
    );
}

/// Slices 23-25: equip (Conqueror's Flail), Cosmic Cube's attack trigger, Rings of
/// Brighthearth copying fetch-land searches.
#[test]
fn equip_cube_and_rings_on_the_verified_engine() {
    let cards = [
        compiled_card("dumpster-dig.compile.json", "Conqueror's Flail"),
        compiled_card("dumpster-dig.compile.json", "Cosmic Cube"),
        compiled_card("dumpster-dig.compile.json", "Rings of Brighthearth"),
        compiled_card("dumpster-dig.compile.json", "Wooded Foothills"),
    ];
    let planners = family_games(None, &cards, 3);
    assert!(
        activations(&planners, "Conqueror's Flail") > 0,
        "Flail never equipped"
    );
}

/// Slice 26: a modal spell is cast with its answered untargeted mode.
#[test]
fn modal_spells_are_cast_with_an_answered_mode_on_the_verified_engine() {
    let pawpatch = compiled_card("baylen.compile.json", "Pawpatch Formation");
    assert_eq!(modal::answered_modes(&pawpatch), Some(vec![2]));
    let charm = compiled_card("baylen.compile.json", "Cabaretti Charm");
    assert_eq!(modal::answered_modes(&charm), Some(vec![1, 2]));
    family_games(None, &[pawpatch], 4);
}

/// Slice 33: Bello's granted "deals combat damage to a player: draw a card" goes on the
/// stack and draws (an animated Coveted Jewel; the Jewel itself never draws against passive
/// opponents), and every draw is counted.
#[test]
fn bello_granted_combat_damage_draw_on_the_verified_engine() {
    let bello = compiled_card("dumpster-dig.compile.json", "Bello, Bard of the Brambles");
    let jewel = compiled_card("dumpster-dig.compile.json", "Coveted Jewel");
    // Animated Mole Module: its own combat-damage trigger and the granted draw (P45).
    let mole = compiled_card("dumpster-dig.compile.json", "Mole Module");
    let mountain = compiled_card("dumpster-dig.compile.json", "Mountain");
    let mut deck = vanilla_deck();
    deck[0] = bello;
    for card in deck.iter_mut().skip(1).take(40).step_by(2) {
        *card = mountain.clone();
    }
    for (index, card) in deck.iter_mut().skip(41).step_by(3).enumerate() {
        *card = if index % 2 == 0 {
            jewel.clone()
        } else {
            mole.clone()
        };
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut extra = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(30).unwrap();
        let mut again = Planner::new(&deck, 0, seed).unwrap();
        again.play(30).unwrap();
        assert_eq!(again.drawn(), planner.drawn(), "seed {seed}");
        // Opening seven plus at most one draw-step draw a turn without Bello's trigger.
        extra += planner
            .drawn()
            .saturating_sub(7 + usize::from(planner.turns_played));
    }
    assert!(extra > 0, "Bello's granted draw never drew");
}

/// Slices 28-29: Mole Module's mill-then-put, Tibalt's Trickery flipping held fodder.
#[test]
fn mole_module_and_trickery_flip_on_the_verified_engine() {
    let cards = [
        compiled_card("dumpster-dig.compile.json", "Mole Module"),
        compiled_card("dumpster-dig.compile.json", "Tibalt's Trickery"),
        compiled_card("dumpster-dig.compile.json", "Abrade"),
        compiled_card("dumpster-dig.compile.json", "Chaos Warp"),
    ];
    let mountain = compiled_card("dumpster-dig.compile.json", "Mountain");
    let planners = family_games(Some((mountain, 2)), &cards, 3);
    assert!(
        activations(&planners, "Tibalt's Trickery flip") > 0,
        "Trickery never flipped"
    );
}

#[test]
fn host_storm_preserves_individual_resolutions_and_second_draw() {
    let mut planner = Planner::new(&vanilla_deck(), 0, 1).unwrap();
    planner.ranked_triggers = true;
    let host = planner
        .state
        .register_card(
            compiled_card("baylen.compile.json", "Harvestrite Host"),
            ME,
            game::Zone::Hand(player_id(ME)),
        )
        .unwrap();
    planner.refresh_trigger_ranking().unwrap();
    planner
        .state
        .enter_battlefield(host, ME, EntryChoice::FirstLegal, false)
        .unwrap();
    let trigger = planner.state.stack.last().unwrap().clone();
    let before = planner.hand().len();
    planner
        .state
        .stack
        .resize(ACTION_LIMIT + 1, trigger.clone());
    planner.resolve_stack().unwrap();
    assert!(planner.state.stack.is_empty());
    assert_eq!(planner.hand().len(), before + 1);
    assert_eq!(
        planner.state.ability_resolutions_this_turn[&trigger.source_id] as usize,
        ACTION_LIMIT + 1
    );
    let stats = planner
        .state
        .characteristics_for(&planner.state.registered_sources(), trigger.source_id)
        .unwrap();
    assert_eq!(stats.power, 3 + ACTION_LIMIT as i32 + 1);
}

/// Slice 34 (Baylen): ranked trigger targets (Harvestrite Host, Caretaker's Talent), Warren
/// Warleader's attack mode, Skullclamp kills, Class level-ups, Halo Fountain and For the
/// Common Good on the verified engine.
#[test]
fn baylen_last_families_on_the_verified_engine() {
    let cards = [
        compiled_card("baylen.compile.json", "Warren Warleader"),
        compiled_card("baylen.compile.json", "Harvestrite Host"),
        compiled_card("baylen.compile.json", "Skullclamp"),
        compiled_card("baylen.compile.json", "Caretaker's Talent"),
        compiled_card("baylen.compile.json", "Halo Fountain"),
        compiled_card("baylen.compile.json", "For the Common Good"),
    ];
    let plains = compiled_card("baylen.compile.json", "Plains");
    let planners = family_games(Some((plains, 2)), &cards, 3);
    let sum = |field: fn(&Planner) -> u32| planners.iter().map(field).sum::<u32>();
    assert!(
        sum(|planner| planner.warleader_modes[0] + planner.warleader_modes[1]) > 0,
        "Warren Warleader's attack trigger never resolved"
    );
    assert!(sum(|planner| planner.level_ups) > 0, "no Class level-up");
    assert!(
        sum(|planner| planner.clamp_kills) > 0,
        "Skullclamp never killed a token"
    );
    assert!(
        sum(|planner| planner.x_token_casts) > 0,
        "For the Common Good never cast"
    );
}

/// Slice 34 engine fix: a "tap N untapped tokens" cost taps the tokens' game objects, so they
/// stay tapped after the next sync. Before the fix Baylen's pump re-tapped the same tokens
/// until the main phase hit `ACTION_LIMIT`.
#[test]
fn baylen_tapped_tokens_stay_tapped_on_the_verified_engine() {
    let baylen = compiled_card("baylen.compile.json", "Baylen, the Haymaker");
    let makers = [
        compiled_card("baylen.compile.json", "Secure the Wastes"),
        compiled_card("baylen.compile.json", "Hare Apparent"),
        compiled_card("baylen.compile.json", "Farmer Cotton"),
    ];
    let plains = compiled_card("baylen.compile.json", "Plains");
    // Baylen costs {R}{G}{W}: the Forests are joined by Plains and (from Bello's deck; the
    // Baylen deck has no basic Mountain) Mountains.
    let mountain = compiled_card("dumpster-dig.compile.json", "Mountain");
    let mut deck = vanilla_deck();
    deck[0] = baylen;
    for (index, card) in deck.iter_mut().skip(1).take(40).step_by(2).enumerate() {
        *card = if index % 2 == 0 {
            plains.clone()
        } else {
            mountain.clone()
        };
    }
    for (index, card) in deck.iter_mut().skip(41).step_by(2).enumerate() {
        *card = makers[index % makers.len()].clone();
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut pumps = 0;
    for seed in 1..=10 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        // The slice-13 pump rule (pump whenever Baylen could attack) exercises the cost most.
        planner.tokens_policy = tokens::TokensPolicy::P24;
        planner.play(20).unwrap();
        let used = planner
            .policy_activations
            .get("Baylen, the Haymaker (Pump)")
            .copied()
            .unwrap_or(0);
        // At most one pump per four tokens a turn; never the action limit.
        assert!(used < 20 * 10, "seed {seed}: {used} pumps");
        pumps += used;
    }
    assert!(pumps > 0, "Baylen never pumped");
}

/// Baylen oracle audit (Dec 31, 2026): on the same games the adopted policy (precombat draws
/// may tap would-be attackers; pump only for lethal) draws more and pumps less than P24.
#[test]
fn baylen_default_draws_more_and_pumps_less_than_p24() {
    let baylen = compiled_card("baylen.compile.json", "Baylen, the Haymaker");
    let makers = [
        compiled_card("baylen.compile.json", "Secure the Wastes"),
        compiled_card("baylen.compile.json", "Hare Apparent"),
        compiled_card("baylen.compile.json", "Farmer Cotton"),
    ];
    let plains = compiled_card("baylen.compile.json", "Plains");
    let mountain = compiled_card("dumpster-dig.compile.json", "Mountain");
    let mut deck = vanilla_deck();
    deck[0] = baylen;
    for (index, card) in deck.iter_mut().skip(1).take(40).step_by(2).enumerate() {
        *card = if index % 2 == 0 {
            plains.clone()
        } else {
            mountain.clone()
        };
    }
    for (index, card) in deck.iter_mut().skip(41).step_by(2).enumerate() {
        *card = makers[index % makers.len()].clone();
    }
    let count = |planner: &Planner, kind: &str| {
        planner
            .policy_activations
            .get(&format!("Baylen, the Haymaker ({kind})"))
            .copied()
            .unwrap_or(0)
    };
    let (mut draws, mut pumps) = ([0; 2], [0; 2]);
    for seed in 1..=10 {
        for (arm, policy) in [tokens::TokensPolicy::P24, tokens::TokensPolicy::DEFAULT]
            .into_iter()
            .enumerate()
        {
            let mut planner = Planner::new(&deck, 0, seed).unwrap();
            planner.tokens_policy = policy;
            planner.play(12).unwrap();
            draws[arm] += count(&planner, "Draw");
            pumps[arm] += count(&planner, "Pump");
        }
    }
    assert!(
        draws[1] > draws[0],
        "draws P24 {} default {}",
        draws[0],
        draws[1]
    );
    assert!(
        pumps[1] < pumps[0],
        "pumps P24 {} default {}",
        pumps[0],
        pumps[1]
    );
}

/// Slice 34: Caretaker's Talent's once-each-turn token draw with Panharmonicon out triggers
/// once (XMage caps the additional trigger at the limit). Before, the engine failed closed
/// (`UnsupportedTriggerLimit`, Baylen seeds 15 and 19).
#[test]
fn panharmonicon_with_caretakers_talent_triggers_once_on_the_verified_engine() {
    let cards = [
        compiled_card("baylen.compile.json", "Panharmonicon"),
        compiled_card("baylen.compile.json", "Caretaker's Talent"),
        compiled_card("baylen.compile.json", "Hare Apparent"),
        compiled_card("baylen.compile.json", "Secure the Wastes"),
    ];
    let plains = compiled_card("baylen.compile.json", "Plains");
    let planners = family_games(Some((plains, 2)), &cards, 1);
    assert!(planners.iter().any(|planner| planner.turns_played > 0));
}

/// Head-to-head (goal 5): two vanilla decks, one planner per seat, on one verified-engine
/// game. Every game ends with a winner (40 life, no turn limit hit), the first seat alternates
/// with the seed, blocks are declared, and each game is a pure function of the seed.
#[test]
fn head_to_head_vanilla_games_finish_with_blocks_and_are_pure() {
    let deck = vanilla_deck();
    let mut wins = [0u32; 2];
    let mut blocks = 0u32;
    for seed in 1..=6u64 {
        let game = duel::play([(&deck, 0), (&deck, 0)], seed, 40).unwrap();
        assert_eq!(game.first, (seed % 2) as usize, "seed {seed}");
        let winner = game
            .winner
            .unwrap_or_else(|| panic!("seed {seed}: {game:?}"));
        wins[winner] += 1;
        assert!(
            ["life", "commander-damage"].contains(&game.reason),
            "seed {seed}: {game:?}"
        );
        // Turns alternate, so the seats' own-turn counts differ by at most one.
        assert!(
            game.own_turns[0].abs_diff(game.own_turns[1]) <= 1,
            "{game:?}"
        );
        assert_eq!(game.blocks_declined_unsupported, [0, 0], "{game:?}");
        blocks += game.blocks[0] + game.blocks[1];
        assert_eq!(
            game,
            duel::play([(&deck, 0), (&deck, 0)], seed, 40).unwrap()
        );
    }
    assert!(blocks > 0, "no blocks in six vanilla duels");
    assert_eq!(wins[0] + wins[1], 6);
}

/// Head-to-head block policy (shortcut audit D1): a blocker that survives and kills is
/// chosen; with lethal damage coming the smallest creature chumps the largest attacker.
#[test]
fn head_to_head_blocks_value_first_then_chump_only_when_lethal() {
    let mut state = GameState::new(2);
    let ogre = state
        .register_card(
            creature("Ogre", vec![], 3, false),
            0,
            game::Zone::Battlefield,
        )
        .unwrap();
    let wall = state
        .register_card(
            creature("Wall", vec![], 4, false),
            1,
            game::Zone::Battlefield,
        )
        .unwrap();
    let ogre = state.legacy_object_id(ogre).unwrap();
    let wall = state.legacy_object_id(wall).unwrap();
    let mut stats = duel::DuelTurnStats::default();
    let pairs = duel::blocks(&state, &[(ogre, 1, false)], &mut stats).unwrap();
    assert_eq!(pairs, vec![(ogre, wall)]);
    assert!(!duel::attack_worthwhile(&state, ogre).unwrap());
    // A 3/3 into a 1/1 at 40 life: no value block, no chump.
    let mut state = GameState::new(2);
    let ogre = state
        .register_card(
            creature("Ogre", vec![], 3, false),
            0,
            game::Zone::Battlefield,
        )
        .unwrap();
    let elf = state
        .register_card(
            creature("Elf", vec![], 1, false),
            1,
            game::Zone::Battlefield,
        )
        .unwrap();
    let ogre = state.legacy_object_id(ogre).unwrap();
    let elf = state.legacy_object_id(elf).unwrap();
    assert!(
        duel::blocks(&state, &[(ogre, 1, false)], &mut stats)
            .unwrap()
            .is_empty()
    );
    // At 3 life the Elf chumps.
    state.players[1].life = 3;
    assert_eq!(
        duel::blocks(&state, &[(ogre, 1, false)], &mut stats).unwrap(),
        vec![(ogre, elf)]
    );
}

/// Slice 39 (head-to-head seeds 5 and 20): combat damage to a player with protection from
/// everything (The One Ring) is prevented (CR 702.16b, 615): no life lost, the prevention is
/// an event, nothing is dealt. Before, the engine failed closed (`UnsupportedCombat`).
#[test]
fn unblocked_combat_damage_to_a_protected_player_is_prevented() {
    let mut state = GameState::new(2);
    let ogre = state
        .register_card(
            creature("Ogre", vec![], 3, false),
            0,
            game::Zone::Battlefield,
        )
        .unwrap();
    let ogre = state.legacy_object_id(ogre).unwrap();
    let mut unprotected = state.clone();
    state.protected_players.insert(1);
    state.deal_unblocked_combat_damage(ogre, 1).unwrap();
    assert_eq!(state.players[1].life, 40);
    assert!(
        state
            .events
            .contains(&engine::Event::DamageToPlayerPrevented(1, 3))
    );
    assert!(state.commander_damage.is_empty());
    unprotected.deal_unblocked_combat_damage(ogre, 1).unwrap();
    assert_eq!(unprotected.players[1].life, 37);
}

/// Slice 40 (Bello seed 145): Urza's Saga chapter III ranks like the old runtime: renewable
/// {T} mana first, then nothing used up, then mana value. Sol Ring > Voltaic Key > Lotus
/// Petal (slices 22-39 took Lotus Petal over Voltaic Key: any mana ability first).
#[test]
fn saga_chapter_three_ranks_renewable_mana_then_no_sacrifice() {
    let key = |name: &str| saga::saga_search_key(&compiled_card("dumpster-dig.compile.json", name));
    assert_eq!(key("Sol Ring"), (2, true, 1));
    assert_eq!(key("Voltaic Key"), (0, true, 1));
    assert_eq!(key("Lotus Petal"), (0, false, 0));
    assert!(key("Sol Ring") > key("Voltaic Key"));
    assert!(key("Voltaic Key") > key("Lotus Petal"));
}

/// Slice 41 (P57): attackers are assigned like the old runtime, minimal overkill first. With
/// opponents at 5, 12 and 40 life and attackers 10, 4, 1: the 4 and the 1 kill the opponent
/// at 5 exactly, the 10 goes to the opponent at 12 (no subset kills it any more), so every
/// point of damage counts. The slices 2-40 assignment sent the 10 to the opponent at 5.
#[test]
fn attackers_are_assigned_with_minimal_overkill() {
    let lives = [(1, 12), (2, 5), (3, 40)];
    let powers = [10, 4, 1];
    assert_eq!(
        assign::assign_defenders(&lives, &powers, false),
        vec![1, 2, 2]
    );
    assert_eq!(
        assign::assign_defenders(&lives, &powers, true),
        vec![2, 1, 1]
    );
    // Enough to kill two: 10 kills the opponent at 9 (smallest lethal subset), the 4 and the
    // 1 cannot kill anyone else, so they go to the lowest-life opponent still standing.
    assert_eq!(
        assign::assign_defenders(&[(1, 9), (2, 30), (3, 40)], &powers, false),
        vec![1, 2, 2]
    );
    // Nobody can be killed: all attackers hit the lowest-life opponent.
    assert_eq!(
        assign::assign_defenders(&[(1, 30), (2, 20)], &powers, false),
        vec![2, 2, 2]
    );
    assert!(assign::assign_defenders(&[], &powers, false).is_empty());
}

/// Slice 41 (Bello seed 578): with Forests and Mountains, Trickery and its fodder both cost
/// {1}{R}. Paid into one pool, the engine's fixed generic order (W, U, B, R, G, C) let the
/// fodder's {1} take the second {R}, so Trickery could not be cast and never flipped. The
/// split payment reserves Trickery's sources first and keeps the fodder on the stack while
/// Trickery's mana is made.
#[test]
fn trickery_flips_with_mixed_colours_on_the_verified_engine() {
    let cards = [
        compiled_card("dumpster-dig.compile.json", "Tibalt's Trickery"),
        compiled_card("dumpster-dig.compile.json", "Untimely Malfunction"),
        compiled_card("dumpster-dig.compile.json", "Sol Ring"),
    ];
    let mountain = compiled_card("dumpster-dig.compile.json", "Mountain");
    let planners = family_games(Some((mountain, 2)), &cards, 3);
    assert!(
        activations(&planners, "Tibalt's Trickery flip") > 0,
        "Trickery never flipped"
    );
}

/// Slice 41 (head-to-head seeds 25, 30, 69, …): Claim Jumper's "search for a Plains, then if
/// an opponent still controls more lands, repeat once". An opponent with twelve lands keeps
/// the condition true, so the engine asks for the repeat and the planner answers it with a
/// second Plains. Before, the planner failed closed (`RepeatPreviousSearchIf`).
#[test]
fn claim_jumper_repeats_its_search_on_the_verified_engine() {
    let jumper = compiled_card("baylen.compile.json", "Claim Jumper");
    let plains = compiled_card("baylen.compile.json", "Plains");
    let mut deck = vanilla_deck();
    for card in deck.iter_mut().skip(1).take(40).step_by(2) {
        *card = plains.clone();
    }
    let mut planner = Planner::new(&deck, 0, 3).unwrap();
    for _ in 0..3 {
        let id = planner
            .state
            .register_card(plains.clone(), ME, game::Zone::Battlefield)
            .unwrap();
        planner.state.game.object_mut(id).unwrap().summoning_sick = false;
    }
    for _ in 0..12 {
        planner
            .state
            .register_card(forest(), 1, game::Zone::Battlefield)
            .unwrap();
    }
    let jumper = planner
        .state
        .register_card(jumper, ME, game::Zone::Hand(player_id(ME)))
        .unwrap();
    planner.state.sync_zone_counts().unwrap();
    planner.state.game.turn.phase = game::Phase::PrecombatMain;
    planner.state.game.turn.step = game::Step::Main;
    let my_plains = |planner: &Planner| {
        planner
            .state
            .game
            .cards_in(game::Zone::Battlefield)
            .iter()
            .filter(|card| {
                planner
                    .state
                    .game
                    .object(**card)
                    .is_ok_and(|object| object.controller == player_id(ME))
                    && planner
                        .definition(**card)
                        .is_ok_and(|definition| definition.name == "Plains")
            })
            .count()
    };
    assert_eq!(my_plains(&planner), 3);
    while planner.state.game.zone_of(jumper) != Ok(game::Zone::Battlefield) {
        assert!(planner.cast_next().unwrap(), "Claim Jumper was not cast");
    }
    assert_eq!(my_plains(&planner), 5, "one search and its repeat");
}

/// Slice 41 (head-to-head seeds 34, 37, 96, 187): combat damage is simultaneous (CR 510.2).
/// Bello is blocked by a 4/4 and dies; Thran Dynamo, a 4/4 creature only by Bello's static
/// ability, is unblocked. Dealt one attacker at a time with state-based actions in between,
/// Bello died first and the Dynamo stopped being a creature before its damage
/// (`IllegalSelection`). With the state-based actions deferred, both deal their damage and
/// Bello dies afterwards.
#[test]
fn combat_damage_is_simultaneous_when_bello_dies_blocked() {
    let mut state = GameState::new(2);
    let bello = state
        .register_card(
            compiled_card("dumpster-dig.compile.json", "Bello, Bard of the Brambles"),
            0,
            game::Zone::Battlefield,
        )
        .unwrap();
    let dynamo = state
        .register_card(
            compiled_card("dumpster-dig.compile.json", "Thran Dynamo"),
            0,
            game::Zone::Battlefield,
        )
        .unwrap();
    let wall = state
        .register_card(
            creature("Wall", vec![], 4, false),
            1,
            game::Zone::Battlefield,
        )
        .unwrap();
    let (bello_id, dynamo_id, wall_id) = (
        state.legacy_object_id(bello).unwrap(),
        state.legacy_object_id(dynamo).unwrap(),
        state.legacy_object_id(wall).unwrap(),
    );
    let mut sequential = state.clone();
    sequential
        .deal_blocked_combat_damage(bello_id, 1, &[wall_id])
        .unwrap();
    assert_eq!(
        sequential.deal_unblocked_combat_damage_in_step_ordered(dynamo_id, 1, false, None),
        Err(engine::EngineError::IllegalSelection)
    );
    state
        .deal_blocked_combat_damage_deferring_sba(bello_id, 1, &[wall_id])
        .unwrap();
    state
        .deal_unblocked_combat_damage_in_step_ordered(dynamo_id, 1, false, None)
        .unwrap();
    assert_eq!(state.players[1].life, 36);
    assert_eq!(state.game.zone_of(bello), Ok(game::Zone::Battlefield));
    state.combat_damage_state_based_actions().unwrap();
    assert_ne!(state.game.zone_of(bello), Ok(game::Zone::Battlefield));
    assert_eq!(state.game.zone_of(wall), Ok(game::Zone::Battlefield));
}

/// Slice 43 (shortcut audit P58, Bello seed 8956): a declare-attackers trigger grants first
/// strike to every attacker (Cosmic Cube casts Akroma's Memorial for free). The planner read
/// first strike as the attackers were declared, skipped the first-strike damage step, and the
/// regular step dealt nothing (CR 510.4). Damage now follows the attackers' characteristics
/// as combat damage begins: every attack against the passive opponents deals damage.
#[test]
fn first_strike_granted_by_an_attack_trigger_deals_first_strike_damage() {
    let cube = compiled_card("dumpster-dig.compile.json", "Cosmic Cube");
    let memorial = compiled_card("dumpster-dig.compile.json", "Akroma's Memorial");
    let mut deck = vanilla_deck();
    // 7-power two-drops: the greatest attacking power reaches the Memorial's mana value.
    for card in deck.iter_mut().skip(41) {
        *card = creature(
            "Giant",
            vec![ManaSymbol::Generic(1), ManaSymbol::Green],
            7,
            false,
        );
    }
    for (index, card) in deck.iter_mut().skip(41).step_by(2).enumerate() {
        *card = if index % 3 == 0 {
            cube.clone()
        } else {
            memorial.clone()
        };
    }
    let report = coverage::coverage(&deck, 0);
    assert!(report.unsupported.is_empty(), "{report:#?}");
    let mut granted_mid_combat = 0;
    for seed in 1..=20 {
        let mut planner = Planner::new(&deck, 0, seed).unwrap();
        planner.play(20).unwrap();
        assert!(planner.over(), "seed {seed}");
        for (turn, metrics) in planner.metrics.turns.iter().enumerate() {
            assert!(
                metrics.attackers == 0 || metrics.combat_damage > 0,
                "seed {seed} turn {}: {metrics:?}",
                turn + 1
            );
        }
        granted_mid_combat += planner.first_strike_granted_in_combat;
    }
    assert!(
        granted_mid_combat > 0,
        "no attack trigger granted first strike"
    );
}

/// Baylen oracle audit (Dec 31, 2026): the tap-tokens switches parse left to right, unset is
/// the adopted policy, `p24` restores the slice-13 policy, and an unknown switch fails loudly.
#[test]
fn tap_tokens_policy_switches_parse_and_p24_is_the_off_switch() {
    use tokens::{PumpRule, TokensPolicy};
    let default = TokensPolicy::parse("").unwrap();
    assert_eq!(default, TokensPolicy::DEFAULT);
    assert!(default.draw_attackers && default.draw_guard);
    assert_eq!(default.pump, PumpRule::Lethal);
    let p24 = TokensPolicy::parse("p24").unwrap();
    assert_eq!(p24, TokensPolicy::P24);
    assert!(!p24.draw_attackers);
    assert_eq!(p24.pump, PumpRule::Always);
    let policy = TokensPolicy::parse("p24, draw-attackers,pump=lethal,draw-guard").unwrap();
    assert_eq!(policy, TokensPolicy::DEFAULT);
    let policy = TokensPolicy::parse("no-draw-guard").unwrap();
    assert!(!policy.draw_guard && policy.draw_attackers);
    let policy = TokensPolicy::parse("no-draw-attackers,pump=never").unwrap();
    assert!(!policy.draw_attackers);
    assert_eq!(policy.pump, PumpRule::Never);
    let policy = TokensPolicy::parse("mana-penalty=0,no-mana").unwrap();
    assert_eq!(policy.mana_penalty, Some(0));
    assert!(policy.no_mana);
    assert!(TokensPolicy::parse("draw-sooner").is_err());
    assert!(TokensPolicy::parse("pump=sometimes").is_err());
    assert!(TokensPolicy::parse("mana-penalty=x").is_err());
}

/// The pump rule: `lethal` pumps only when the three counters turn an attack that does not
/// kill every living opponent into one that does, under the planner's own defender assignment
/// (one attacker's damage goes to one opponent). An already lethal attack needs no pump (P54
/// ends the main phase anyway).
#[test]
fn pump_lethal_only_when_three_counters_kill_every_opponent() {
    use tokens::{PumpRule, attack_kills_all, pump_allowed};
    let one = [(1, 20)];
    assert!(pump_allowed(PumpRule::Lethal, &one, &[17], 0, false));
    assert!(pump_allowed(PumpRule::Lethal, &one, &[10, 9], 1, false));
    assert!(!pump_allowed(PumpRule::Lethal, &one, &[16], 0, false));
    assert!(!pump_allowed(PumpRule::Lethal, &one, &[20], 0, false));
    // Two opponents at 10 and 10: 17 + 3 total power is 20, but a single 20-power attacker
    // kills only one of them.
    let two = [(1, 10), (2, 10)];
    assert!(!pump_allowed(PumpRule::Lethal, &two, &[17], 0, false));
    assert!(!attack_kills_all(&two, &[20], false));
    // 7 and 10 against 10 and 10: pumping the 7 makes both lethal.
    assert!(pump_allowed(PumpRule::Lethal, &two, &[7, 10], 0, false));
    assert!(attack_kills_all(&two, &[10, 10], false));
    // Pumping the 10 instead gives 13 + 7: still only one opponent dies.
    assert!(!pump_allowed(PumpRule::Lethal, &two, &[7, 10], 1, false));
    assert!(!attack_kills_all(&[], &[5], false));
    assert!(pump_allowed(PumpRule::Always, &two, &[0], 0, false));
    assert!(!pump_allowed(PumpRule::Never, &one, &[19], 0, false));
}

/// Baylen oracle audit critic fix (Jan 1, 2027): one pump puts three +1/+1 counters on
/// Baylen, so the power that could attack rises by 3 (and Baylen has trample). Before the
/// fix the counters never landed in planner games (131/131 same-turn pump pairs unchanged).
#[test]
fn baylen_pump_adds_three_power_on_the_verified_engine() {
    let baylen = compiled_card("baylen.compile.json", "Baylen, the Haymaker");
    let mut planner = Planner::new(&vanilla_deck(), 0, 1).unwrap();
    planner.tokens_policy = tokens::TokensPolicy::P24;
    let card = planner
        .state
        .register_card(baylen.clone(), ME, game::Zone::Battlefield)
        .unwrap();
    planner.state.game.object_mut(card).unwrap().summoning_sick = false;
    for _ in 0..4 {
        let token = planner
            .state
            .game
            .create_token("Rabbit", game::PlayerId::new(ME as u32))
            .unwrap();
        planner
            .state
            .definitions
            .insert(token, creature("Rabbit", vec![], 1, false));
    }
    planner.state.sync_zone_counts().unwrap();
    planner.state.game.turn.phase = game::Phase::PrecombatMain;
    planner.state.game.turn.step = game::Step::Main;
    let id = planner.state.legacy_object_id(card).unwrap();
    let power = |planner: &Planner| {
        planner
            .state
            .characteristics_for(&planner.state.registered_sources(), id)
            .unwrap()
            .power
    };
    let before = power(&planner);
    let attack_before = planner.attack_power().unwrap();
    assert!(planner.activate_tap_tokens().unwrap(), "no pump");
    assert_eq!(
        planner
            .policy_activations
            .get("Baylen, the Haymaker (Pump)")
            .copied(),
        Some(1)
    );
    assert_eq!(power(&planner), before + 3);
    assert_eq!(planner.attack_power().unwrap(), attack_before + 3);
    assert_eq!(
        planner
            .state
            .game
            .object(card)
            .unwrap()
            .counters
            .get("+1/+1"),
        Some(&3)
    );
    // The counters survive the next sync from the shared game.
    planner.state.sync_zone_counts().unwrap();
    assert_eq!(power(&planner), before + 3);
}

/// Baylen on the battlefield in a precombat main phase of a fresh planner game: `bears`
/// non-sick 2/2 creatures that can attack, `rabbits` 1/1 tokens (`ready`: not summoning sick,
/// so they could attack). Returns the planner and Baylen's power.
fn baylen_board(bears: usize, rabbits: usize, ready: bool) -> (Planner, i32) {
    let baylen = compiled_card("baylen.compile.json", "Baylen, the Haymaker");
    let mut planner = Planner::new(&vanilla_deck(), 0, 1).unwrap();
    let card = planner
        .state
        .register_card(baylen, ME, game::Zone::Battlefield)
        .unwrap();
    planner.state.game.object_mut(card).unwrap().summoning_sick = false;
    for _ in 0..bears {
        let bear = planner
            .state
            .register_card(
                creature("Bear", vec![], 2, false),
                ME,
                game::Zone::Battlefield,
            )
            .unwrap();
        planner.state.game.object_mut(bear).unwrap().summoning_sick = false;
    }
    for _ in 0..rabbits {
        let token = planner
            .state
            .game
            .create_token("Rabbit", game::PlayerId::new(ME as u32))
            .unwrap();
        planner
            .state
            .definitions
            .insert(token, creature("Rabbit", vec![], 1, false));
        planner.state.game.object_mut(token).unwrap().summoning_sick = !ready;
    }
    planner.state.sync_zone_counts().unwrap();
    planner.state.game.turn.phase = game::Phase::PrecombatMain;
    planner.state.game.turn.step = game::Step::Main;
    let id = planner.state.legacy_object_id(card).unwrap();
    let power = planner
        .state
        .characteristics_for(&planner.state.registered_sources(), id)
        .unwrap()
        .power;
    (planner, power)
}

fn baylen_activations(planner: &Planner, kind: &str) -> u32 {
    planner
        .policy_activations
        .get(&format!("Baylen, the Haymaker ({kind})"))
        .copied()
        .unwrap_or(0)
}

/// Critic fix (Jan 1, 2027): the default pump's lethal gate runs inside the activation and
/// uses the planner's per-opponent assignment: Baylen + two 2/2s against lives 2, 2 and
/// Baylen's power + 3 pumps (each opponent dies); 2, 2, power + 4 does not (a draw instead);
/// 3, 3, power + 1 does not either, although the pumped total power reaches the total life.
#[test]
fn baylen_default_pumps_only_when_every_opponent_dies() {
    for (lives, pump) in [([2, 2, 3], true), ([2, 2, 4], false), ([3, 3, 1], false)] {
        let (mut planner, power) = baylen_board(2, 4, false);
        planner.tokens_policy = tokens::TokensPolicy::DEFAULT;
        for (seat, life) in (1..4).zip(lives) {
            planner.state.players[seat].life = if seat == 3 { power + life } else { life };
        }
        assert!(planner.activate_tap_tokens().unwrap(), "{lives:?}");
        assert_eq!(
            baylen_activations(&planner, "Pump"),
            u32::from(pump),
            "{lives:?}"
        );
        assert_eq!(
            baylen_activations(&planner, "Draw"),
            u32::from(!pump),
            "{lives:?}"
        );
    }
}

/// The default precombat draw may tap tokens that could attack; P24 keeps them for combat
/// (and its pump needs four spare tokens).
#[test]
fn baylen_default_draw_taps_would_be_attackers_and_p24_does_not() {
    let (mut planner, _) = baylen_board(0, 3, true);
    planner.tokens_policy = tokens::TokensPolicy::DEFAULT;
    let hand = planner.hand().len();
    assert!(planner.activate_tap_tokens().unwrap());
    assert_eq!(baylen_activations(&planner, "Draw"), 1);
    assert_eq!(planner.hand().len(), hand + 1);
    let (mut planner, _) = baylen_board(0, 3, true);
    planner.tokens_policy = tokens::TokensPolicy::P24;
    assert!(!planner.activate_tap_tokens().unwrap());
}

/// Critic A round 2 (Jan 1, 2027; seed 8: three precombat draws tapped 9, 6 and 3 would-be
/// attackers of an attack that already killed everyone, and the win slipped a turn):
/// `draw-guard` keeps would-be attackers for combat while the attack already kills every
/// living opponent, counting double strike twice. Baylen, two 5-power double strikers and
/// three ready Rabbits against lives 10, 10 and Baylen's power + 1: the printed total power
/// (Baylen + 13) is below the total life (Baylen + 21), so P54 does not end the main phase,
/// but the double strikers kill the first two opponents and Baylen plus a Rabbit the third.
#[test]
fn baylen_draw_guard_keeps_attackers_when_the_attack_already_kills_all() {
    let double_striker = || {
        let mut card = creature("Double Striker", vec![], 5, false);
        card.abilities.push(Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::StaticSourceKeyword {
                keyword: crate::ir::Keyword::DoubleStrike,
            }],
        });
        card
    };
    let guard = tokens::TokensPolicy::parse("draw-guard").unwrap();
    assert!(guard.draw_guard && !tokens::TokensPolicy::P24.draw_guard);
    // (policy, third opponent's life above Baylen's power, draws)
    for (policy, third, draws) in [
        (guard, 1, false),
        (
            tokens::TokensPolicy::parse("no-draw-guard").unwrap(),
            1,
            true,
        ),
        (guard, 10, true),
    ] {
        let (mut planner, power) = baylen_board(0, 3, true);
        planner.tokens_policy = policy;
        for _ in 0..2 {
            let card = planner
                .state
                .register_card(double_striker(), ME, game::Zone::Battlefield)
                .unwrap();
            planner.state.game.object_mut(card).unwrap().summoning_sick = false;
        }
        planner.state.sync_zone_counts().unwrap();
        for (seat, life) in (1..4).zip([10, 10, power + third]) {
            planner.state.players[seat].life = life;
        }
        let life: i32 = (1..4).map(|seat| planner.state.players[seat].life).sum();
        assert!(
            planner.attack_power().unwrap() < life,
            "P54 would end the phase"
        );
        let hand = planner.hand().len();
        assert_eq!(planner.activate_tap_tokens().unwrap(), draws, "{third}");
        assert_eq!(baylen_activations(&planner, "Draw"), u32::from(draws));
        assert_eq!(planner.hand().len(), hand + usize::from(draws));
    }
}
