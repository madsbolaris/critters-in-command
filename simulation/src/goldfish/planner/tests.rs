use super::*;
use crate::ir::{Ability, Cost, Subtype, Supertype};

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
