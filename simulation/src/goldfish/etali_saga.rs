//! Etali, Primal Conqueror and Urza's Saga in the goldfish runtime (both exact card shapes,
//! `ir::is_etali_card`, `ir::is_urzas_saga_card`). Policies and their measurements:
//! `reports/research/bello/etali-saga.md`.
//!
//! # Urza's Saga
//!
//! - **Lore counters (CR 714.3a-b).** As the Saga enters the battlefield it gets a lore
//!   counter (`saga_entered`, called from `queue_entry_triggers` for every entry path: a land
//!   drop, a put from Mole Module). As the goldfish's precombat main phase begins it gets
//!   another (`add_precombat_lore`, a turn-based action before the phase's triggers). Each
//!   counter triggers the chapter whose number the lore count reached.
//! - **Chapters I and II** resolve `Effect::SourceGainsAbility`: the ability is recorded in
//!   `Simulation::gained_abilities` for that object only (`gain_ability`), so it is lost when
//!   the Saga changes zones (CR 400.7). Chapter I's `{T}: Add {C}` joins the Saga's mana
//!   abilities (`gained_mana_abilities`, read by `battlefield_mana_abilities`). Chapter II's
//!   `{2},{T}: Create a 0/0 Construct ... +1/+1 for each artifact you control` is activated
//!   only by the Construct policy below.
//! - **Chapter III** searches the library for an artifact card with mana cost {0} or {1}, puts
//!   it onto the battlefield, then shuffles (`resolve_saga_search`; the choice ranks a
//!   renewable mana source by its {T} yield first, then mana value: Sol Ring, then Voltaic
//!   Key, then Lotus Petal).
//! - **Sacrifice (CR 714.4).** A Saga whose lore count reached its final chapter, with no
//!   chapter ability of it still pending, is sacrificed (`saga_state_based_actions`, after the
//!   pending abilities resolve).
//! - **The Construct** is the token's `Effect::BoostSourcePerArtifactYouControl`, read by
//!   `dynamic_characteristics` (the token itself counts: it is an artifact).
//!
//! Policies:
//!
//! - Land drop: the Saga is the first land played (`best_land_drop`): chapter III's Sol Ring
//!   comes two turns after it enters and its Constructs need it on the battlefield early.
//!   Measured against ranking it with the colorless lands and against playing it last.
//! - Construct: the `{2},{T}` activation is made with leftover mana (after every cast policy
//!   of the phase found nothing), postcombat only (a Construct made before combat can't
//!   attack anyway and combat draws may still give a better use of the mana), paid without
//!   the Saga itself (`activate_saga_construct`). The mana planner may tap the Saga for a
//!   spell first (casting outranks the Construct; reserving the Saga measured flat).
//! - Chapter III response: while chapter III is pending (after the other beginning-of-main
//!   triggers resolved) the goldfish makes a Construct if the {2} can be paid without the Saga
//!   and paying it keeps the turn's best castable play (`best_affordable_mana_value` with the
//!   Saga's {C} floated instead); otherwise it taps the Saga for {C} and keeps the mana for the
//!   main phase (the step does not end, so the mana stays in the pool) (`respond_to_chapter_three`).
//!
//! # Etali, Primal Conqueror
//!
//! - Cast like any castable permanent (mana value 7).
//! - **Enters trigger** (`resolve_etali_trigger`, XMage `EtaliPrimalConquerorEffect` order):
//!   each player in turn order from the goldfish exiles cards from the top of their library
//!   until a nonland card is exiled; then the goldfish may cast any number of the exiled
//!   nonland cards without paying their mana costs. Opponent libraries are their pinned
//!   decklists (`OPPONENT_PROFILES`), each shuffled from the `RngStream::OpponentLibrary`
//!   stream the first time an Etali needs it, with the 7-card opening hand and one card per
//!   opponent turn already drawn from the top (opponents take normal turns and draws, see
//!   `opponents/profiles.json`). Land / nonland comes from the printed card types extracted
//!   from the pinned XMage source (`opponents/library-types.json`).
//! - **What may be cast.** A hit is cast if its compiled definition passes the goldfish runtime
//!   preflight (`validate_runtime_capabilities`; an opponent card needs a supported definition
//!   in its profile's compile report, `reports/opponent-<id>.compile.json`) and it is a card the
//!   goldfish would cast: a free-castable permanent (`is_free_castable_permanent`), a
//!   castable land-search sorcery, or Demonic Tutor (its pick:
//!   `random_spells::choose_free_tutor_target`). Casting such a card for free never costs
//!   anything, so it is always beneficial. Every other hit stays exiled: unsupported opponent
//!   cards (no compiled definition: what is missing is listed in the report), held cards,
//!   instants. Permanents are cast first (highest mana value first), then land-search
//!   sorceries, then Demonic Tutor (it sees the board the other hits made); each spell
//!   resolves with its own entry triggers before the next.
//! - Cards owned by an opponent leave the game with that opponent (CR 800.4a,
//!   `remove_cards_of_eliminated_owners`).
//! - **Transform** `{9}{G/P}` (sorcery speed, `activate_etali_transform`): before combat, when
//!   Etali can attack this turn, the attack is not already lethal, and the transformed attack
//!   kills more opponents than the current one. {G} is paid with mana when possible, otherwise
//!   with 2 life (only if the goldfish stays above 2 life). The back face, Etali, Primal
//!   Sickness, is an 11/11 trample indestructible creature whose combat damage to a player also
//!   gives that many poison counters (`is_poison_attacker`); ten poison counters eliminate a
//!   player (CR 104.3d). The transformed permanent keeps its mana value 7 and is red and green
//!   (CR 712.8e, color indicator): its definition carries the front face's mana cost with
//!   {G/P} for the color (`transformed_definition`).

use std::sync::LazyLock;

use super::*;

// ---------------------------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------------------------

pub(super) fn count(simulation: &mut Simulation, name: &'static str) {
    *simulation.metrics.etali_saga.entry(name).or_default() += 1;
}

/// Resolve pending abilities until the stack is back to `depth` (abilities below `depth` are
/// older and still waiting, e.g. the Etali trigger's caller or a pending chapter III).
fn resolve_to_depth(simulation: &mut Simulation, depth: usize) -> Result<()> {
    while simulation.ability_stack.len() > depth {
        resolve_top_ability(simulation, LibrarySearchChoice::FirstLegal, false)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Urza's Saga
// ---------------------------------------------------------------------------------------------

const LORE: &str = "lore";

pub(super) fn is_urzas_saga(definition: &CardDefinition) -> bool {
    crate::ir::is_urzas_saga_card(definition)
}

fn lore(simulation: &Simulation, card: CardInstanceId) -> Result<u32> {
    Ok(simulation
        .state
        .object(card)?
        .counters
        .get(LORE)
        .copied()
        .unwrap_or_default())
}

/// The abilities `card` gained for as long as it stays this object.
fn gained(simulation: &Simulation, card: CardInstanceId) -> Result<&[Ability]> {
    let object = simulation.state.card(card)?.object_id.get();
    Ok(simulation
        .gained_abilities
        .get(&card)
        .filter(|(id, _)| *id == object)
        .map_or(&[], |(_, abilities)| abilities.as_slice()))
}

/// The gained mana abilities of a battlefield permanent (Urza's Saga's chapter I).
pub(super) fn gained_mana_abilities(
    simulation: &Simulation,
    card: CardInstanceId,
) -> Result<Vec<Ability>> {
    if simulation.gained_abilities.is_empty() || simulation.state.object(card)?.abilities_removed {
        return Ok(Vec::new());
    }
    Ok(gained(simulation, card)?
        .iter()
        .filter(|ability| ability.kind == AbilityKind::Mana)
        .cloned()
        .collect())
}

fn construct_ability(simulation: &Simulation, card: CardInstanceId) -> Result<Option<Ability>> {
    if simulation.state.object(card)?.abilities_removed {
        return Ok(None);
    }
    Ok(gained(simulation, card)?
        .iter()
        .find(|ability| ability.kind == AbilityKind::Activated)
        .cloned())
}

/// `Effect::SourceGainsAbility` (chapters I and II).
pub(super) fn gain_ability(
    simulation: &mut Simulation,
    source: CardInstanceId,
    ability: &Ability,
) -> Result<()> {
    if simulation.state.zone_of(source)? != Zone::Battlefield {
        return Ok(());
    }
    let object = simulation.state.card(source)?.object_id.get();
    let entry = simulation
        .gained_abilities
        .entry(source)
        .or_insert_with(|| (object, Vec::new()));
    if entry.0 != object {
        *entry = (object, Vec::new());
    }
    entry.1.push(ability.clone());
    Ok(())
}

/// Add a lore counter to `saga` and queue the chapter whose number it reached.
fn add_lore_counter(simulation: &mut Simulation, saga: CardInstanceId) -> Result<()> {
    simulation.state.add_counter(saga, LORE, 1)?;
    let reached = lore(simulation, saga)?;
    let controller = simulation.state.object(saga)?.controller;
    for ability in &simulation.definitions[&saga].abilities {
        if let Some(crate::ir::Trigger {
            event: TriggerEvent::SagaChapter { chapter },
            ..
        }) = &ability.trigger
            && u32::from(*chapter) == reached
        {
            simulation.ability_stack.push(PendingAbility {
                controller,
                effects: ability.effects.clone(),
                source: Some(saga),
                intervening_if: None,
            });
        }
    }
    Ok(())
}

/// "As this Saga enters, add a lore counter" (`queue_entry_triggers`, every entry path).
pub(super) fn saga_entered(simulation: &mut Simulation, card: CardInstanceId) -> Result<()> {
    if !is_urzas_saga(&simulation.definitions[&card])
        || simulation.state.object(card)?.abilities_removed
    {
        return Ok(());
    }
    count(simulation, "saga_entered");
    add_lore_counter(simulation, card)
}

/// CR 714.3b: as the goldfish's precombat main phase begins, each Saga it controls gets a lore
/// counter. The chapters go on the stack with the phase's other triggers
/// (`run_first_main_triggers` resolves them all; the chapters were put first, so they resolve
/// after the beginning-of-main triggers).
pub(super) fn add_precombat_lore(simulation: &mut Simulation) -> Result<()> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER {
        return Ok(());
    }
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let object = simulation.state.object(card)?;
        if object.controller == GOLDFISH_PLAYER
            && !object.abilities_removed
            && is_urzas_saga(&simulation.definitions[&card])
        {
            add_lore_counter(simulation, card)?;
        }
    }
    Ok(())
}

/// Whether the top pending ability is a Saga's chapter III (the response window).
pub(super) fn top_is_chapter_three(simulation: &Simulation) -> Option<CardInstanceId> {
    let top = simulation.ability_stack.last()?;
    matches!(
        top.effects.as_slice(),
        [Effect::SearchLibraryPutArtifactWithManaCost { .. }]
    )
    .then_some(top.source)
    .flatten()
}

/// The response to a pending chapter III (see the module docs).
pub(super) fn respond_to_chapter_three(
    simulation: &mut Simulation,
    saga: CardInstanceId,
) -> Result<()> {
    if simulation.state.zone_of(saga)? != Zone::Battlefield
        || simulation.state.turn.active_player != GOLDFISH_PLAYER
        || !tap_symbol_available(simulation, saga, GOLDFISH_PLAYER)?
    {
        return Ok(());
    }
    // Option A: make a Construct now, if that keeps the turn's best castable play.
    if construct_ability(simulation, saga)?.is_some() {
        let mut construct = simulation.clone();
        if make_construct(&mut construct, saga)? {
            let mut float = simulation.clone();
            float_saga_mana(&mut float, saga)?;
            if best_affordable_mana_value(&construct)? >= best_affordable_mana_value(&float)? {
                *simulation = construct;
                count(simulation, "saga_construct_response");
                return Ok(());
            }
        }
    }
    // Option B: tap the Saga for {C} and keep it in the pool.
    if float_saga_mana(simulation, saga)? {
        count(simulation, "saga_float_response");
    }
    Ok(())
}

fn float_saga_mana(simulation: &mut Simulation, saga: CardInstanceId) -> Result<bool> {
    let Some(ability) = battlefield_mana_abilities(simulation, saga)?
        .into_iter()
        .find(|ability| supported_mana_ability(ability) && cost_taps_source(&ability.cost))
    else {
        return Ok(false);
    };
    let depth = simulation.ability_stack.len();
    if !pay_mana_activation_cost(simulation, saga, &ability.cost)? {
        return Ok(false);
    }
    execute_mana_ability(simulation, saga, &ability, None)?;
    resolve_to_depth(simulation, depth)?;
    Ok(true)
}

/// Pay `{2},{T}` (the {2} without the Saga) and create the Construct. Returns false (nothing
/// changed) when the {2} can't be paid.
fn make_construct(simulation: &mut Simulation, saga: CardInstanceId) -> Result<bool> {
    let Some(ability) = construct_ability(simulation, saga)? else {
        return Ok(false);
    };
    if !tap_symbol_available(simulation, saga, GOLDFISH_PLAYER)? {
        return Ok(false);
    }
    let cost = activation_mana_cost(&ability.cost, "Urza's Saga Construct")?;
    let Some(plan) = plan_mana_sources_excluding(simulation, &cost, 0, Some(saga), false)? else {
        return Ok(false);
    };
    // Before combat, never tap a creature that could still attack for it.
    for (source, _) in &plan {
        if could_still_attack(simulation, *source)? {
            return Ok(false);
        }
    }
    let depth = simulation.ability_stack.len();
    for (source, mana_ability) in &plan {
        if !pay_mana_activation_cost(simulation, *source, &mana_ability.cost)? {
            bail!("validated Construct mana plan became unpayable");
        }
        execute_mana_ability(simulation, *source, mana_ability, Some(&cost))?;
        check_player_defeat(simulation, GOLDFISH_PLAYER)?;
        resolve_to_depth(simulation, depth)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(true);
        }
    }
    pay_cost(&mut simulation.state, &cost, 0, false)?;
    if !tap_permanent(simulation, saga)? {
        bail!("Urza's Saga was already tapped");
    }
    resolve_to_depth(simulation, depth)?;
    let [Effect::CreateToken { token, amount }] = ability.effects.as_slice() else {
        bail!("Urza's Saga's chapter II ability is not a token creation");
    };
    let before = battlefield_objects(simulation)?;
    for _ in 0..*amount {
        let created = simulation
            .state
            .create_token(token.name.clone(), GOLDFISH_PLAYER)?;
        Arc::make_mut(&mut simulation.definitions).insert(created, token.card_definition());
        simulation
            .token_colors
            .insert(created, token.colors.clone());
        simulation.state.apply_token_entry_animations(
            created,
            &token.card_definition(),
            &simulation.definitions,
        )?;
    }
    queue_entry_triggers(simulation, &before)?;
    resolve_to_depth(simulation, depth)?;
    count(simulation, "saga_constructs");
    simulation.state.validate_invariants()?;
    Ok(true)
}

/// The leftover-mana Construct policy (`main_phase`, gated "saga-construct").
pub(super) fn activate_saga_construct(simulation: &mut Simulation) -> Result<bool> {
    if simulation.gained_abilities.is_empty()
        || simulation.state.turn.active_player != GOLDFISH_PLAYER
        || simulation.living_opponents.is_empty()
        || simulation.state.turn.phase != Phase::PostcombatMain
    {
        return Ok(false);
    }
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        if simulation.state.object(card)?.controller != GOLDFISH_PLAYER
            || construct_ability(simulation, card)?.is_none()
        {
            continue;
        }
        let mut next = simulation.clone();
        if make_construct(&mut next, card)? {
            *simulation = next;
            return Ok(true);
        }
    }
    Ok(false)
}

/// Chapter III: "Search your library for an artifact card with mana cost {0} or {1}, put it
/// onto the battlefield, then shuffle."
pub(super) fn resolve_saga_search(
    simulation: &mut Simulation,
    controller: PlayerId,
    costs: &[Vec<ManaSymbol>],
) -> Result<()> {
    if controller != GOLDFISH_PLAYER {
        bail!("Urza's Saga search of a passive opponent reached runtime");
    }
    let mut best: Option<((u32, bool, u32), CardInstanceId)> = None;
    // Oracle only: every eligible artifact with its key.
    let mut ranked: Vec<((u32, bool, u32), CardInstanceId)> = Vec::new();
    for card in simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .iter()
        .rev()
    {
        let definition = &simulation.definitions[card];
        if !definition.card_types.contains(&CardType::Artifact)
            || !costs.contains(&definition.mana_cost)
        {
            continue;
        }
        let mut renewable = 0u32;
        let mut sacrifices = false;
        for ability in &definition.abilities {
            if ability.kind != AbilityKind::Mana {
                continue;
            }
            if cost_contains_sacrifice(&ability.cost) {
                sacrifices = true;
                continue;
            }
            for effect in &ability.effects {
                if let Effect::AddMana { amount, .. } = effect {
                    renewable += u32::from(*amount);
                }
            }
        }
        let key = (renewable, !sacrifices, mana_value(&definition.mana_cost)?);
        if oracle::active() {
            ranked.push((key, *card));
        }
        if best.as_ref().is_none_or(|(best_key, _)| key > *best_key) {
            best = Some((key, *card));
        }
    }
    // Oracle (`DecisionKind::Target`): another artifact (best keys first, at most 5).
    if let Some((key, pick)) = best
        && oracle::active()
    {
        ranked.sort_by_key(|entry| std::cmp::Reverse(entry.0));
        let cards: Vec<CardInstanceId> = ranked.into_iter().map(|(_, card)| card).collect();
        if let Some(chosen) = choose_by_name(
            oracle::DecisionKind::Target,
            pick,
            &cards,
            |card| format!("saga {}", simulation.definitions[card].name),
            Some(5),
        ) {
            best = Some((key, chosen));
        }
    }
    if let Some((_, card)) = best {
        simulation.state.enter_battlefield(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            EntryChoice::FirstLegal,
            false,
        )?;
        count(simulation, "saga_tutors");
        let name: &'static str = match simulation.definitions[&card].name.as_str() {
            "Sol Ring" => "saga_tutor_sol_ring",
            "Voltaic Key" => "saga_tutor_voltaic_key",
            "Lotus Petal" => "saga_tutor_lotus_petal",
            _ => "saga_tutor_other",
        };
        count(simulation, name);
    }
    simulation.state.shuffle_library(GOLDFISH_PLAYER)?;
    apply_oracle_resample(&mut simulation.state)?;
    Ok(())
}

/// CR 714.4: sacrifice each Saga whose lore count reached its final chapter, unless one of its
/// chapter abilities is still pending.
pub(super) fn saga_state_based_actions(simulation: &mut Simulation) -> Result<()> {
    if simulation.gained_abilities.is_empty() {
        return Ok(());
    }
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        if !is_urzas_saga(&simulation.definitions[&card])
            || simulation.state.object(card)?.abilities_removed
            || lore(simulation, card)? < 3
            || simulation
                .ability_stack
                .iter()
                .any(|pending| pending.source == Some(card))
        {
            continue;
        }
        let owner = simulation.state.card(card)?.owner;
        simulation.state.move_card(card, Zone::Graveyard(owner))?;
        simulation.gained_abilities.remove(&card);
        count(simulation, "saga_sacrificed");
    }
    Ok(())
}

/// "This creature gets +1/+1 for each artifact you control" (the Construct token): the
/// artifacts `controller` controls, by printed card types (nothing in the goldfish deck adds or
/// removes the artifact type).
pub(super) fn artifacts_controlled(simulation: &Simulation, controller: PlayerId) -> Result<i32> {
    let mut artifacts = 0i32;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller == controller
            && simulation.definitions[card]
                .card_types
                .contains(&CardType::Artifact)
        {
            artifacts += 1;
        }
    }
    Ok(artifacts)
}

// ---------------------------------------------------------------------------------------------
// Etali: opponent libraries
// ---------------------------------------------------------------------------------------------

#[derive(Debug)]
pub(super) struct LibraryCard {
    pub name: String,
    pub land: bool,
    /// A permanent card (its front face's types, `library-types.json`): Chaos Warp's reveal.
    pub permanent: bool,
    pub definition: Option<CardDefinition>,
    /// The compiled definition passes the goldfish runtime preflight
    /// (`validate_runtime_capabilities`) and is a card the goldfish casts for free
    /// (`free_cast_kind`).
    pub castable: bool,
}

#[derive(Debug)]
pub(super) struct OpponentProfile {
    /// The 99 library cards (commander excluded), decklist order.
    pub library: Vec<LibraryCard>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OpponentLibrary {
    /// Library order, top first, as indexes into the profile's `library`.
    pub order: Vec<u16>,
    /// Cards already drawn or exiled from the top.
    pub position: usize,
}

fn load_profile(
    id: &'static str,
    commander: &str,
    compiled: &str,
    types: &crate::importer::OpponentLibraryTypes,
) -> Result<OpponentProfile> {
    let compiled: CompiledDeck = serde_json::from_str(compiled)?;
    let entries = types
        .profiles
        .get(id)
        .with_context(|| format!("library types missing profile {id}"))?;
    let mut library = Vec::new();
    for entry in entries {
        if entry.name == commander {
            continue;
        }
        let definition = compiled
            .cards
            .iter()
            .find(|card| card.name == entry.name)
            .with_context(|| format!("{id}: {} missing from the compiled profile", entry.name))?
            .definition
            .clone();
        let castable = definition.as_ref().is_some_and(|definition| {
            validate_runtime_capabilities(std::slice::from_ref(definition)).is_ok()
                && free_cast_kind(definition).is_some()
        });
        for _ in 0..entry.quantity {
            library.push(LibraryCard {
                name: entry.name.clone(),
                land: entry.card_types.contains(&CardType::Land),
                permanent: entry.card_types.iter().any(|card_type| {
                    matches!(
                        card_type,
                        CardType::Land
                            | CardType::Creature
                            | CardType::Artifact
                            | CardType::Enchantment
                            | CardType::Planeswalker
                            | CardType::Battle
                    )
                }),
                definition: definition.clone(),
                castable,
            });
        }
    }
    if library.len() != 99 {
        bail!("{id}: opponent library has {} cards, not 99", library.len());
    }
    Ok(OpponentProfile { library })
}

/// The three pinned opponent profiles, in seat order (`OPPONENTS`).
pub(super) static OPPONENT_PROFILES: LazyLock<Vec<OpponentProfile>> = LazyLock::new(|| {
    let types: crate::importer::OpponentLibraryTypes =
        serde_json::from_str(include_str!("../../opponents/library-types.json"))
            .expect("opponent library types parse");
    [
        (
            "ur-dragon",
            "The Ur-Dragon",
            include_str!("../../reports/opponent-ur-dragon.compile.json"),
        ),
        (
            "yuriko",
            "Yuriko, the Tiger's Shadow",
            include_str!("../../reports/opponent-yuriko.compile.json"),
        ),
        (
            "atraxa",
            "Atraxa, Praetors' Voice",
            include_str!("../../reports/opponent-atraxa.compile.json"),
        ),
    ]
    .into_iter()
    .map(|(id, commander, compiled)| {
        load_profile(id, commander, compiled, &types).expect("opponent profile loads")
    })
    .collect()
});

fn seat(opponent: PlayerId) -> Result<usize> {
    OPPONENTS
        .iter()
        .position(|player| *player == opponent)
        .context("not an opponent seat")
}

/// An opponent's draw (opening hand or draw step): the library's top card leaves it.
pub(super) fn opponent_draws(simulation: &mut Simulation, opponent: PlayerId, cards: u32) {
    if let Ok(index) = seat(opponent) {
        simulation.opponent_draws[index] += cards;
        if let Some(library) = simulation.opponent_libraries.get_mut(index) {
            library.position += cards as usize;
        }
    }
}

/// Shuffle every opponent library (first use only), each from its own stream.
pub(super) fn materialize_opponent_libraries(simulation: &mut Simulation) -> Result<()> {
    if !simulation.opponent_libraries.is_empty() {
        return Ok(());
    }
    for (index, profile) in OPPONENT_PROFILES.iter().enumerate() {
        let mut order: Vec<u16> = (0..u16::try_from(profile.library.len())?).collect();
        simulation.state.rng.shuffle_in(
            crate::game::RngStream::OpponentLibrary(OPPONENTS[index]),
            &mut order,
        )?;
        simulation.opponent_libraries.push(OpponentLibrary {
            order,
            position: simulation.opponent_draws[index] as usize,
        });
    }
    Ok(())
}

/// How the goldfish casts a card for free (`free_cast_kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum FreeCast {
    /// Demonic Tutor (`ir::is_demonic_tutor_card`): its search picks
    /// `random_spells::choose_free_tutor_target`.
    Tutor,
    /// A castable land-search sorcery.
    SearchSorcery,
    /// A free-castable permanent.
    Permanent,
}

/// A card the goldfish casts for free: a free-castable permanent, a castable land-search
/// sorcery, or Demonic Tutor.
fn free_cast_kind(definition: &CardDefinition) -> Option<FreeCast> {
    if is_free_castable_permanent(definition) {
        Some(FreeCast::Permanent)
    } else if definition.card_types == [CardType::Sorcery] && is_castable_card(definition) {
        Some(FreeCast::SearchSorcery)
    } else if crate::ir::is_demonic_tutor_card(definition) {
        Some(FreeCast::Tutor)
    } else {
        None
    }
}

/// Resolve Etali's enters trigger (module docs).
pub(super) fn resolve_etali_trigger(
    simulation: &mut Simulation,
    controller: PlayerId,
) -> Result<()> {
    if controller != GOLDFISH_PLAYER {
        bail!("Etali trigger of a passive opponent reached runtime");
    }
    count(simulation, "etali_triggers");
    let mut hits: Vec<(CardInstanceId, FreeCast)> = Vec::new();
    // The goldfish's own library.
    while let Some(&top) = simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .last()
    {
        simulation.state.move_card(top, Zone::Exile)?;
        let definition = &simulation.definitions[&top];
        if definition.card_types.contains(&CardType::Land) {
            count(simulation, "etali_own_lands_exiled");
            continue;
        }
        match free_cast_kind(definition) {
            Some(kind) => hits.push((top, kind)),
            None => count(simulation, "etali_own_hit_not_cast"),
        }
        break;
    }
    materialize_opponent_libraries(simulation)?;
    for (index, opponent) in OPPONENTS.into_iter().enumerate() {
        if simulation.state.player(opponent)?.eliminated {
            continue;
        }
        let profile = &OPPONENT_PROFILES[index];
        let mut hit = None;
        {
            let library = &mut simulation.opponent_libraries[index];
            while library.position < library.order.len() {
                let card = &profile.library[usize::from(library.order[library.position])];
                library.position += 1;
                if !card.land {
                    hit = Some(card);
                    break;
                }
            }
        }
        let Some(card) = hit else {
            continue;
        };
        count(simulation, "etali_opponent_hits");
        let castable = card.definition.as_ref().filter(|_| card.castable);
        let Some(definition) = castable else {
            count(
                simulation,
                if card.definition.is_some() {
                    "etali_opponent_hit_supported_not_cast"
                } else {
                    "etali_opponent_hit_unsupported"
                },
            );
            continue;
        };
        let definition = definition.clone();
        let registered =
            simulation
                .state
                .register_card(card.name.clone(), opponent, Zone::Exile, false)?;
        let kind = free_cast_kind(&definition).context("castable hit has no free-cast kind")?;
        Arc::make_mut(&mut simulation.definitions).insert(registered, definition);
        hits.push((registered, kind));
    }
    // Permanents first (highest mana value first), then land-search sorceries, then Demonic
    // Tutor last (it sees the board the other hits made); stable otherwise.
    let mut ordered = Vec::new();
    for (card, kind) in hits {
        let value = mana_value(&simulation.definitions[&card].mana_cost)?;
        ordered.push((std::cmp::Reverse((kind, value)), card, kind));
    }
    ordered.sort_by_key(|(key, _, _)| *key);
    for (_, card, kind) in ordered {
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        let depth = simulation.ability_stack.len();
        let owner = simulation.state.card(card)?.owner;
        simulation.state.move_card(card, Zone::Stack)?;
        simulation.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
        resolve_colorless_cast_triggers(simulation, card)?;
        count(
            simulation,
            if owner == GOLDFISH_PLAYER {
                "etali_own_free_casts"
            } else {
                "etali_opponent_free_casts"
            },
        );
        let before = battlefield_objects(simulation)?;
        if kind == FreeCast::Permanent {
            simulation.state.enter_battlefield(
                card,
                GOLDFISH_PLAYER,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )?;
            simulation.permanents_cast += 1;
            simulation.resolving_cast = Some(card);
        } else if kind == FreeCast::Tutor {
            super::random_spells::resolve_free_tutor(simulation, card)?;
        } else {
            let effects = simulation.definitions[&card].abilities[0].effects.clone();
            resolve_search_spell(simulation, card, GOLDFISH_PLAYER, &effects, false)?;
        }
        queue_entry_triggers(simulation, &before)?;
        simulation.resolving_cast = None;
        resolve_to_depth(simulation, depth)?;
    }
    Ok(())
}

/// CR 800.4a: when a player leaves the game, every object they own leaves it too (the
/// opponents' cards the goldfish cast with Etali; moved to exile, where nothing in a goldfish
/// game looks).
pub(super) fn remove_cards_of_eliminated_owners(simulation: &mut Simulation) -> Result<()> {
    if simulation.opponent_libraries.is_empty() {
        return Ok(());
    }
    // Control effects that gave an eliminated player control of another player's permanent
    // end (CR 800.4a): versus mode only (a stolen Coveted Jewel returns to the goldfish).
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let controller = simulation.state.object(card)?.controller;
        let owner = simulation.state.card(card)?.owner;
        if controller != owner
            && simulation.state.player(controller)?.eliminated
            && !simulation.state.player(owner)?.eliminated
        {
            simulation.state.set_controller(card, owner)?;
        }
    }
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let owner = simulation.state.card(card)?.owner;
        if owner != GOLDFISH_PLAYER && simulation.state.player(owner)?.eliminated {
            let etali_cast = simulation.state.object(card)?.controller == GOLDFISH_PLAYER;
            simulation.state.move_card(card, Zone::Exile)?;
            if etali_cast {
                count(simulation, "etali_owner_left_game");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Etali: transform and poison
// ---------------------------------------------------------------------------------------------

/// Etali, Primal Sickness as a battlefield definition: the back face with the front face's
/// mana cost, its {G} as {G/P}, so the permanent keeps mana value 7 (CR 712.8e) and is red and
/// green (its color indicator).
fn transformed_definition(front: &CardDefinition) -> Result<CardDefinition> {
    let Some(crate::ir::OtherFace::TransformBack { face, .. }) = front.other_face.as_deref() else {
        bail!("Etali has no transform back face");
    };
    let mut back = face.clone();
    back.mana_cost = vec![
        ManaSymbol::Generic(5),
        ManaSymbol::Red,
        ManaSymbol::PhyrexianGreen,
    ];
    Ok(back)
}

/// Whether `card`'s combat damage to a player also gives poison counters (Etali, Primal
/// Sickness, with its abilities).
pub(super) fn is_poison_attacker(simulation: &Simulation, card: CardInstanceId) -> bool {
    if simulation.transformed.is_empty()
        || simulation
            .state
            .object(card)
            .is_ok_and(|object| object.abilities_removed)
    {
        return false;
    }
    simulation.definitions[&card]
        .abilities
        .iter()
        .any(|ability| {
            ability.kind == AbilityKind::Triggered
                && ability
                    .effects
                    .contains(&Effect::DamagedPlayerGetsPoisonCountersEqualToDamage)
        })
}

/// A transformed permanent that left the battlefield is its front face again (CR 712.8d).
pub(super) fn restore_transformed(simulation: &mut Simulation) -> Result<()> {
    if simulation.transformed.is_empty() {
        return Ok(());
    }
    for (card, (object, front)) in simulation.transformed.clone() {
        if simulation.state.zone_of(card)? != Zone::Battlefield
            || simulation.state.card(card)?.object_id.get() != object
        {
            Arc::make_mut(&mut simulation.definitions).insert(card, front);
            simulation.transformed.remove(&card);
        }
    }
    Ok(())
}

/// Opponents an attack declared now would eliminate (`attack_would_be_lethal`'s counting).
fn opponents_killed(simulation: &Simulation) -> Result<usize> {
    super::attack_kills(simulation).map(|killed| killed.len())
}

/// The transform policy (module docs; gated "etali-transform").
pub(super) fn activate_etali_transform(simulation: &mut Simulation) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || simulation.state.turn.phase != Phase::PrecombatMain
        || simulation.living_opponents.is_empty()
    {
        return Ok(false);
    }
    let etalis: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Battlefield)
        .iter()
        .copied()
        .filter(|card| {
            crate::ir::is_etali_card(&simulation.definitions[card])
                && simulation.state.object(*card).is_ok_and(|object| {
                    object.controller == GOLDFISH_PLAYER && !object.abilities_removed
                })
        })
        .collect();
    for etali in etalis {
        if !could_still_attack(simulation, etali)? {
            continue;
        }
        let killed_now = opponents_killed(simulation)?;
        if killed_now >= simulation.living_opponents.len() {
            return Ok(false);
        }
        for (cost, life) in [
            (vec![ManaSymbol::Generic(9), ManaSymbol::Green], 0),
            (vec![ManaSymbol::Generic(9)], 2),
        ] {
            if life > 0 && simulation.state.player(GOLDFISH_PLAYER)?.life <= life + 2 {
                continue;
            }
            let Some(plan) = plan_mana_sources_excluding(simulation, &cost, 0, Some(etali), false)?
            else {
                continue;
            };
            let mut next = simulation.clone();
            let depth = next.ability_stack.len();
            let mut ended = false;
            for (source, mana_ability) in &plan {
                if !pay_mana_activation_cost(&mut next, *source, &mana_ability.cost)? {
                    bail!("validated transform mana plan became unpayable");
                }
                execute_mana_ability(&mut next, *source, mana_ability, Some(&cost))?;
                check_player_defeat(&mut next, GOLDFISH_PLAYER)?;
                resolve_to_depth(&mut next, depth)?;
                if next.outcome != GoldfishOutcome::TurnLimit {
                    ended = true;
                    break;
                }
            }
            if ended || next.state.zone_of(etali)? != Zone::Battlefield {
                continue;
            }
            pay_cost(&mut next.state, &cost, 0, false)?;
            if life > 0 {
                next.state.player_mut(GOLDFISH_PLAYER)?.life -= life;
            }
            let front = next.definitions[&etali].clone();
            let back = transformed_definition(&front)?;
            Arc::make_mut(&mut next.definitions).insert(etali, back);
            let object = next.state.card(etali)?.object_id.get();
            next.transformed.insert(etali, (object, front));
            if opponents_killed(&next)? <= killed_now {
                continue;
            }
            next.state.validate_invariants()?;
            *simulation = next;
            count(simulation, "etali_transforms");
            if life > 0 {
                count(simulation, "etali_transform_paid_life");
            }
            return Ok(true);
        }
    }
    Ok(false)
}
