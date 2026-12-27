//! Versus mode (stage 1 of removing shortcut #1, passive opponents): the three pinned opponent
//! profiles (`opponents/`, The Ur-Dragon, Yuriko, Atraxa; 40 life each) take real turns
//! against the goldfish deck, and block its attackers.
//!
//! The passive goldfish benchmark is untouched: every entry point here is reached only when
//! `Simulation::versus` is set (`benchmark-versus`), and with it unset the runtime takes the
//! exact passive code paths (same result hash).
//!
//! ## Opponent cards
//!
//! An opponent's library is the existing virtual library (`etali_saga::OpponentLibrary`:
//! the profile's 99 cards shuffled from the opponent's own seeded stream, so Etali sees the
//! same top cards); its hand is a list of profile indexes (`Versus::hands`). A card becomes a
//! game object (`register_card`) only when it is played or cast. Each profile card is
//! classified once (`AgentUse`, `agent_use`):
//!
//! - `Land`: a land whose every ability the agent executes: mana abilities
//!   (`agent_mana_ability`), "enters tapped unless you pay N life" (shocklands), and a fetch
//!   (`{T}, pay N life, sacrifice: search for a land onto the battlefield`);
//! - `Permanent`: a nonland, non-planeswalker permanent whose abilities are mana abilities,
//!   static self keywords (flying, can't be blocked, ...), or Rings of Brighthearth's copy
//!   trigger (the agent always declines to pay for the copy: legal, never worse for the
//!   opponent here because its only activated abilities are fetches);
//! - `SearchSorcery`: a sorcery that searches its controller's library for one land and puts
//!   it onto the battlefield (Farseek, Nature's Lore, Three Visits);
//! - `Tutor`: Demonic Tutor;
//! - `HeldInteraction`: a supported instant (Counterspell, Negate, Swords to Plowshares, Path
//!   to Exile, Heroic Intervention). **Named approximation V3:** held, never cast (no stack or
//!   priority yet, shortcut #19);
//! - `HeldSupported`: a card with a verified definition the agent does not execute yet
//!   (Sarkhan Unbroken, Garruk's Uprising). **Named approximation V2:** held, never cast;
//! - `Unsupported`: no verified definition. **Named approximation V1:** a dead card in hand
//!   (never played or cast), discarded first.
//!
//! Every classification also requires the goldfish runtime preflight
//! (`validate_runtime_capabilities`), so the shared rules code (characteristics, untap, mana
//! planning of a stolen permanent) never meets an unvalidated shape.
//!
//! ## Opponent turn (`opponent_turn`)
//!
//! Untap (the shared untap step), draw (an empty library loses the game, CR 704.5b), first
//! main phase triggers (the goldfish's "each player's first main phase" ones), the goldfish's
//! instant-speed window (`forge_ring::opponent_turn_window`), then the agent's main phase:
//!
//! 1. one land drop (`choose_land`): the hand land adding the most colors the castable hand
//!    needs and no source adds yet, then untapped, then most colors. A shockland's 2 life is
//!    paid when the opponent has more than 10 life and the untapped land lets it cast a card
//!    it otherwise could not this turn. A fetch is cracked at once (1 life) for the best
//!    fetchable land by the same ranking. **V4:** only supported lands are found by searches
//!    (an unsupported land in the library is invisible to them).
//! 2. casts, repeatedly, the first payable card in the goldfish's generic cast priority: ramp
//!    first (mana permanents and land searches), then the highest mana value, hand order on
//!    ties (`cast_priority`). Demonic Tutor finds the highest-mana-value castable card not in
//!    hand (a land if the hand has none and the hand has a castable spell). Mana is paid by
//!    `plan_payment` (a legal assignment of untapped sources to the cost, sources without
//!    life or sacrifice costs preferred).
//! 3. combat (`opponent_combat`): see below.
//! 4. cleanup: discard to 7, dead cards first.
//!
//! **V5:** opponents never mulligan, have no commanders (all three are unsupported), and act
//! only in their first main phase.
//!
//! ## Combat
//!
//! Blocks (`choose_blocks`) and attacks (`choose_attackers`) are chosen with the opponent
//! predictor (`opponent::position_score`, versus value with life, see `opponent.rs`), by
//! applying each option to a clone through the same combat code the real game runs
//! (`combat_outcome`).
//!
//! - **Blocks:** each defending player, in seat order, takes the attackers aimed at it by
//!   descending power and gives each the option (no block first, then each untapped creature
//!   that can legally block it alone) with the best predicted outcome. **V6:** single blocks
//!   only (no double blocks, so a menace attacker is never blocked); greedy per attacker.
//! - **Attacks:** an opponent adds its untapped, non-sick creatures one at a time (descending
//!   power) while each addition improves its predicted outcome, the goldfish's blocks
//!   predicted by the same block policy. **V7:** opponents attack only the goldfish player
//!   (never each other) and do not value keeping a creature back as a future blocker.
//! - Damage: unblocked attackers damage the defending player; blocked pairs exchange damage
//!   (first strike, trample, protection, indestructible), lethal damage destroys
//!   (`exchange_blocked_damage`, dies triggers via `opponent::destroy_with_dies_triggers`).
//! - Coveted Jewel's "attack you and aren't blocked" trigger is resolved in both directions
//!   (`unblocked_attack_triggers`): the attacking player draws three and gains control of it.

use std::sync::LazyLock;

use super::*;
use etali_saga::OPPONENT_PROFILES;

mod interaction;
pub(super) use interaction::cast_interaction;

/// Opponent life below which a shockland's life payment is never made.
const SHOCK_LIFE_FLOOR: i32 = 10;

/// Versus-mode state: the opponents' hands (seat order, profile library indexes).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Versus {
    pub hands: [Vec<u16>; 3],
}

pub(super) fn count(simulation: &mut Simulation, name: &'static str) {
    count_n(simulation, name, 1);
}

fn count_n(simulation: &mut Simulation, name: &'static str, amount: usize) {
    *simulation.metrics.versus.entry(name).or_default() += amount;
}

fn seat(opponent: PlayerId) -> Result<usize> {
    OPPONENTS
        .iter()
        .position(|player| *player == opponent)
        .context("not an opponent seat")
}

fn versus(simulation: &Simulation) -> Result<&Versus> {
    simulation
        .versus
        .as_deref()
        .context("versus state missing outside versus mode")
}

fn versus_mut(simulation: &mut Simulation) -> Result<&mut Versus> {
    simulation
        .versus
        .as_deref_mut()
        .context("versus state missing outside versus mode")
}

/// Cards in an opponent's (virtual) hand; 0 outside versus mode.
pub(super) fn hand_size(simulation: &Simulation, opponent: PlayerId) -> usize {
    match (simulation.versus.as_deref(), seat(opponent)) {
        (Some(versus), Ok(index)) => versus.hands[index].len(),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------------------------
// Classification
// ---------------------------------------------------------------------------------------------

/// How the opponent agent uses a profile card (module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum AgentUse {
    Land,
    Permanent,
    SearchSorcery,
    Tutor,
    HeldInteraction,
    HeldSupported,
    Unsupported,
}

impl AgentUse {
    fn castable(self) -> bool {
        matches!(
            self,
            AgentUse::Permanent | AgentUse::SearchSorcery | AgentUse::Tutor
        )
    }
}

/// A mana ability the agent executes: `{T}` (optionally with a life payment or a sacrifice of
/// the source) adding one fixed type, one color of a choice, any color, or a commander-identity
/// color, optionally dealing damage to its controller (Talismans).
fn agent_mana_ability(ability: &Ability) -> bool {
    let cost_ok = match &ability.cost {
        Cost::TapSource => true,
        Cost::Composite(costs) => matches!(
            costs.as_slice(),
            [Cost::TapSource, Cost::PayLife(_)] | [Cost::TapSource, Cost::SacrificeSource]
        ),
        _ => false,
    };
    let adds = |effect: &Effect| match effect {
        Effect::AddMana { mana, .. } => game_mana(*mana).is_some(),
        Effect::AddManaAnyColor { .. } | Effect::AddManaCommanderIdentity { .. } => true,
        Effect::AddManaChoice { choices, .. } => {
            choices.iter().all(|choice| game_mana(*choice).is_some())
        }
        _ => false,
    };
    ability.kind == AbilityKind::Mana
        && cost_ok
        && ability.activation_condition.is_none()
        && ability.trigger.is_none()
        && ability.targets.is_empty()
        && match ability.effects.as_slice() {
            [add] => adds(add),
            [
                add,
                Effect::DealDamage {
                    player: AffectedPlayer::Controller,
                    ..
                },
            ] => adds(add),
            _ => false,
        }
}

/// A fetch ability: `{T}, pay N life, sacrifice this: search your library for one land with
/// one of the listed types and put it onto the battlefield (untapped), then shuffle`.
fn fetch_effect(ability: &Ability) -> Option<&crate::ir::SearchLibraryFilter> {
    if ability.kind != AbilityKind::Activated
        || ability.activation_condition.is_some()
        || !ability.targets.is_empty()
        || !matches!(
            &ability.cost,
            Cost::Composite(costs)
                if matches!(
                    costs.as_slice(),
                    [Cost::TapSource, Cost::PayLife(_), Cost::SacrificeSource]
                )
        )
    {
        return None;
    }
    land_search_filter(&ability.effects)
}

/// The filter of a single "search your library for one land, put it onto the battlefield
/// under your control" effect (optionally tapped), shuffling afterwards.
fn land_search_filter(effects: &[Effect]) -> Option<&crate::ir::SearchLibraryFilter> {
    match effects {
        [
            Effect::SearchLibraryPut {
                filter,
                maximum: 1,
                optional: false,
                shuffle: true,
                library_owner: AffectedPlayer::Controller,
                destination: crate::ir::Zone::Battlefield,
                destination_controller: AffectedPlayer::Controller,
                ..
            },
        ] => Some(filter),
        _ => None,
    }
}

fn search_tapped(effects: &[Effect]) -> bool {
    matches!(effects, [Effect::SearchLibraryPut { tapped: true, .. }])
}

fn agent_land(definition: &CardDefinition) -> bool {
    definition.card_types == [CardType::Land]
        && !definition.abilities.is_empty()
        && definition.abilities.iter().all(|ability| {
            agent_mana_ability(ability)
                || fetch_effect(ability).is_some()
                || matches!(
                    (ability.kind, ability.effects.as_slice()),
                    (
                        AbilityKind::Replacement,
                        [Effect::SelfEntry {
                            replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { .. },
                        }]
                    )
                )
        })
}

fn payable_cost_shape(cost: &[ManaSymbol]) -> bool {
    cost.iter()
        .all(|symbol| !matches!(symbol, ManaSymbol::X | ManaSymbol::PhyrexianGreen))
}

fn agent_permanent(definition: &CardDefinition) -> bool {
    is_nonland_permanent(definition)
        && !definition.card_types.contains(&CardType::Planeswalker)
        && !definition.card_types.contains(&CardType::Land)
        && definition.other_face.is_none()
        && !definition.mana_cost.is_empty()
        && payable_cost_shape(&definition.mana_cost)
        && definition.abilities.iter().all(|ability| {
            agent_mana_ability(ability)
                || (ability.kind == AbilityKind::Static
                    && ability.trigger.is_none()
                    && ability.cost == Cost::None
                    && ability.targets.is_empty()
                    && matches!(
                        ability.effects.as_slice(),
                        [Effect::StaticSourceKeyword { keyword }]
                            if matches!(
                                keyword,
                                Keyword::Flying
                                    | Keyword::Reach
                                    | Keyword::CantBeBlocked
                                    | Keyword::Menace
                                    | Keyword::Trample
                                    | Keyword::Vigilance
                                    | Keyword::Haste
                                    | Keyword::FirstStrike
                            )
                    ))
        })
        || (crate::ir::is_rings_of_brighthearth_card(definition)
            && payable_cost_shape(&definition.mana_cost))
}

fn classify(definition: Option<&CardDefinition>) -> AgentUse {
    let Some(definition) = definition else {
        return AgentUse::Unsupported;
    };
    if validate_runtime_capabilities(std::slice::from_ref(definition)).is_err() {
        return AgentUse::HeldSupported;
    }
    if agent_land(definition) {
        AgentUse::Land
    } else if agent_permanent(definition) {
        AgentUse::Permanent
    } else if definition.card_types == [CardType::Sorcery]
        && payable_cost_shape(&definition.mana_cost)
        && matches!(definition.abilities.as_slice(), [ability]
            if ability.kind == AbilityKind::Spell
                && ability.targets.is_empty()
                && land_search_filter(&ability.effects).is_some())
    {
        AgentUse::SearchSorcery
    } else if crate::ir::is_demonic_tutor_card(definition) {
        AgentUse::Tutor
    } else if definition.card_types.contains(&CardType::Instant) {
        AgentUse::HeldInteraction
    } else {
        AgentUse::HeldSupported
    }
}

/// `AgentUse` of every profile library card (seat order, library index order).
static AGENT_USE: LazyLock<Vec<Vec<AgentUse>>> = LazyLock::new(|| {
    OPPONENT_PROFILES
        .iter()
        .map(|profile| {
            profile
                .library
                .iter()
                .map(|card| classify(card.definition.as_ref()))
                .collect()
        })
        .collect()
});

pub(super) fn agent_use(seat: usize, index: u16) -> AgentUse {
    AGENT_USE[seat][usize::from(index)]
}

fn library_definition(seat: usize, index: u16) -> Result<&'static CardDefinition> {
    OPPONENT_PROFILES[seat].library[usize::from(index)]
        .definition
        .as_ref()
        .context("profile card has no definition")
}

/// The opponents' commander color identities (seat order), for Command Tower and Arcane
/// Signet: The Ur-Dragon WUBRG, Yuriko UB, Atraxa WUBG.
fn commander_identity(seat: usize) -> &'static [Mana] {
    const UR_DRAGON: [Mana; 5] = [Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green];
    const YURIKO: [Mana; 2] = [Mana::Blue, Mana::Black];
    const ATRAXA: [Mana; 4] = [Mana::White, Mana::Blue, Mana::Black, Mana::Green];
    match seat {
        0 => &UR_DRAGON,
        1 => &YURIKO,
        _ => &ATRAXA,
    }
}

// ---------------------------------------------------------------------------------------------
// Setup, draws, elimination
// ---------------------------------------------------------------------------------------------

/// Versus setup after the goldfish's own setup: shuffle the opponent libraries and deal each
/// opponent its 7-card opening hand from the top (no mulligans, V5).
pub(super) fn setup(simulation: &mut Simulation) -> Result<()> {
    etali_saga::materialize_opponent_libraries(simulation)?;
    let mut versus = Versus::default();
    for (index, library) in simulation.opponent_libraries.iter().enumerate() {
        let opening = OPENING_HAND_SIZE.min(library.order.len());
        if library.position != opening {
            bail!("versus setup: opponent library position is not the opening hand");
        }
        versus.hands[index] = library.order[..opening].to_vec();
    }
    simulation.versus = Some(Box::new(versus));
    Ok(())
}

/// An opponent draws `cards`; drawing from an empty library loses the game (CR 704.5b, as a
/// state-based action; the agent's draws happen only where it would be checked at once).
pub(super) fn draw(simulation: &mut Simulation, opponent: PlayerId, cards: u32) -> Result<()> {
    let index = seat(opponent)?;
    for _ in 0..cards {
        if !simulation.living_opponents.contains(&opponent) {
            return Ok(());
        }
        let library = &mut simulation.opponent_libraries[index];
        if library.position >= library.order.len() {
            count(simulation, "opponents_decked");
            return eliminate(simulation, opponent);
        }
        let card = library.order[library.position];
        library.position += 1;
        simulation.opponent_draws[index] += 1;
        versus_mut(simulation)?.hands[index].push(card);
        count(simulation, "opponent_cards_drawn");
        count(
            simulation,
            match agent_use(index, card) {
                AgentUse::Unsupported => "opponent_drawn_unsupported",
                AgentUse::HeldSupported => "opponent_drawn_held_supported",
                AgentUse::HeldInteraction => "opponent_drawn_held_interaction",
                _ => "opponent_drawn_usable",
            },
        );
    }
    Ok(())
}

/// An opponent leaves the game (CR 800.4a): its objects leave, control of others' permanents
/// returns (`etali_saga::remove_cards_of_eliminated_owners`).
pub(super) fn eliminate(simulation: &mut Simulation, opponent: PlayerId) -> Result<()> {
    simulation.living_opponents.remove(&opponent);
    simulation.state.player_mut(opponent)?.eliminated = true;
    etali_saga::remove_cards_of_eliminated_owners(simulation)?;
    if simulation.living_opponents.is_empty() {
        simulation.outcome = GoldfishOutcome::OpponentsDefeated;
    }
    Ok(())
}

fn check_opponent_life(simulation: &mut Simulation, opponent: PlayerId) -> Result<()> {
    if simulation.living_opponents.contains(&opponent)
        && simulation.state.player(opponent)?.life <= 0
    {
        count(simulation, "opponents_dead_to_own_payments");
        eliminate(simulation, opponent)?;
    }
    Ok(())
}

/// Register an opponent's hand card as a game object in its hand (it is about to be played
/// or cast), removing it from the virtual hand.
fn materialize_hand_card(
    simulation: &mut Simulation,
    opponent: PlayerId,
    hand_position: usize,
) -> Result<CardInstanceId> {
    let index = seat(opponent)?;
    let library_index = versus_mut(simulation)?.hands[index].remove(hand_position);
    materialize(simulation, opponent, library_index)
}

fn materialize(
    simulation: &mut Simulation,
    opponent: PlayerId,
    library_index: u16,
) -> Result<CardInstanceId> {
    let index = seat(opponent)?;
    let card = &OPPONENT_PROFILES[index].library[usize::from(library_index)];
    let definition = card
        .definition
        .clone()
        .context("materialized opponent card has no definition")?;
    let registered =
        simulation
            .state
            .register_card(card.name.clone(), opponent, Zone::Hand(opponent), false)?;
    Arc::make_mut(&mut simulation.definitions).insert(registered, definition);
    Ok(registered)
}

// ---------------------------------------------------------------------------------------------
// Mana
// ---------------------------------------------------------------------------------------------

/// One way an untapped source can be tapped: `amount` mana of `mana`, costing `life`
/// (life payment or damage to its controller) and maybe the source itself.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ManaOption {
    mana: Mana,
    amount: u32,
    life: i32,
}

#[derive(Clone, Debug)]
struct ManaSource {
    card: CardInstanceId,
    options: Vec<ManaOption>,
    sacrifice: bool,
}

impl ManaSource {
    /// Preference rank: sources without a life cost or sacrifice first.
    fn rank(&self) -> (bool, i32) {
        (
            self.sacrifice,
            self.options
                .iter()
                .map(|option| option.life)
                .min()
                .unwrap_or(0),
        )
    }
}

fn mana_options(seat: usize, ability: &Ability) -> Vec<ManaOption> {
    let damage: i32 = ability
        .effects
        .iter()
        .map(|effect| match effect {
            Effect::DealDamage { amount, .. } => i32::from(*amount),
            _ => 0,
        })
        .sum();
    let life_cost = match &ability.cost {
        Cost::Composite(costs) => costs
            .iter()
            .map(|cost| match cost {
                Cost::PayLife(amount) => i32::from(*amount),
                _ => 0,
            })
            .sum(),
        _ => 0,
    };
    let life = damage + life_cost;
    let all = [Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green];
    let mut options = Vec::new();
    for effect in &ability.effects {
        let (manas, amount): (Vec<Mana>, u8) = match effect {
            Effect::AddMana { mana, amount } => (game_mana(*mana).into_iter().collect(), *amount),
            Effect::AddManaAnyColor { amount } => (all.to_vec(), *amount),
            Effect::AddManaChoice { choices, amount } => (
                choices.iter().filter_map(|mana| game_mana(*mana)).collect(),
                *amount,
            ),
            Effect::AddManaCommanderIdentity { amount } => {
                (commander_identity(seat).to_vec(), *amount)
            }
            _ => continue,
        };
        for mana in manas {
            options.push(ManaOption {
                mana,
                amount: u32::from(amount),
                life,
            });
        }
    }
    options
}

/// The untapped mana sources `opponent` can tap now (summoning-sick creatures excluded).
fn mana_sources(simulation: &Simulation, opponent: PlayerId) -> Result<Vec<ManaSource>> {
    let index = seat(opponent)?;
    let mut sources = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != opponent || object.tapped || object.abilities_removed {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && object.summoning_sick
            && !characteristics.haste
        {
            continue;
        }
        let mut options = Vec::new();
        let mut sacrifice = false;
        for ability in &simulation.definitions[card].abilities {
            if ability.kind != AbilityKind::Mana {
                continue;
            }
            if !agent_mana_ability(ability) {
                bail!(
                    "{}: opponent-controlled mana ability outside the agent's shapes",
                    simulation.definitions[card].name
                );
            }
            sacrifice |= cost_contains_sacrifice(&ability.cost);
            options.extend(mana_options(index, ability));
        }
        if !options.is_empty() {
            sources.push(ManaSource {
                card: *card,
                options,
                sacrifice,
            });
        }
    }
    sources.sort_by_key(ManaSource::rank);
    Ok(sources)
}

/// A payment: (source index, option index) per tapped source.
type Payment = Vec<(usize, usize)>;

/// A legal assignment of `sources` to `cost` (colored and `{C}` symbols matched to sources
/// that can make them, generic paid by what is left), preferring sources without life or
/// sacrifice costs, never paying the life total to 0 or below. `None` if unpayable.
fn plan_payment(sources: &[ManaSource], cost: &[ManaSymbol], life: i32) -> Option<Payment> {
    // Hybrid {G/W}: the first single-color reading (green first) that is payable.
    if let Some(index) = cost
        .iter()
        .position(|symbol| *symbol == ManaSymbol::HybridGreenWhite)
    {
        return [ManaSymbol::Green, ManaSymbol::White]
            .into_iter()
            .find_map(|color| {
                let mut reading = cost.to_vec();
                reading[index] = color;
                plan_payment(sources, &reading, life)
            });
    }
    let mut specific: Vec<Mana> = Vec::new();
    let mut generic = 0u32;
    for symbol in cost {
        match symbol {
            ManaSymbol::Generic(amount) => generic += u32::from(*amount),
            ManaSymbol::X | ManaSymbol::PhyrexianGreen => return None,
            other => specific.push(game_mana(*other)?),
        }
    }
    // Multi-mana sources (Sol Ring, a stolen Coveted Jewel) choose one option up front: try
    // every combination (there are at most a handful); unit sources are matched.
    let multi: Vec<usize> = (0..sources.len())
        .filter(|index| {
            sources[*index]
                .options
                .iter()
                .any(|option| option.amount > 1)
        })
        .collect();
    let mut best: Option<((usize, i32, usize), Payment)> = None;
    let combinations: usize = multi
        .iter()
        .map(|index| sources[*index].options.len() + 1)
        .product();
    for combination in 0..combinations.min(4096) {
        let mut choice = combination;
        let mut payment: Payment = Vec::new();
        let mut remaining_specific = specific.clone();
        let mut remaining_generic = generic;
        let mut life_paid = 0;
        for index in &multi {
            let options = sources[*index].options.len() + 1;
            let pick = choice % options;
            choice /= options;
            if pick == 0 {
                continue;
            }
            let option = &sources[*index].options[pick - 1];
            let mut amount = option.amount;
            while amount > 0 {
                if let Some(position) = remaining_specific
                    .iter()
                    .position(|mana| *mana == option.mana)
                {
                    remaining_specific.remove(position);
                } else if remaining_generic > 0 {
                    remaining_generic -= 1;
                } else {
                    break;
                }
                amount -= 1;
            }
            if amount == option.amount {
                // Useless here: this combination wastes the source.
                payment.clear();
                life_paid = i32::MAX;
                break;
            }
            life_paid += option.life;
            payment.push((*index, pick - 1));
        }
        if life_paid == i32::MAX {
            continue;
        }
        let units: Vec<usize> = (0..sources.len())
            .filter(|index| !multi.contains(index))
            .collect();
        // Kuhn matching of the remaining specific symbols to unit sources (preference order).
        let mut matched: Vec<Option<(usize, usize)>> = vec![None; remaining_specific.len()];
        let mut owner: BTreeMap<usize, usize> = BTreeMap::new();
        let mut feasible = true;
        for symbol in 0..remaining_specific.len() {
            let mut visited = BTreeSet::new();
            if !augment(
                symbol,
                &remaining_specific,
                sources,
                &units,
                &mut matched,
                &mut owner,
                &mut visited,
            ) {
                feasible = false;
                break;
            }
        }
        if !feasible {
            continue;
        }
        for (source, option) in matched.into_iter().flatten() {
            life_paid += sources[source].options[option].life;
            payment.push((source, option));
        }
        for source in units {
            if remaining_generic == 0 {
                break;
            }
            if owner.contains_key(&source) {
                continue;
            }
            let option = (0..sources[source].options.len())
                .min_by_key(|option| sources[source].options[*option].life)?;
            life_paid += sources[source].options[option].life;
            remaining_generic =
                remaining_generic.saturating_sub(sources[source].options[option].amount);
            payment.push((source, option));
        }
        if remaining_generic > 0 || life_paid >= life {
            continue;
        }
        let sacrifices = payment
            .iter()
            .filter(|(source, _)| sources[*source].sacrifice)
            .count();
        let key = (sacrifices, life_paid, payment.len());
        if best.as_ref().is_none_or(|(best_key, _)| key < *best_key) {
            best = Some((key, payment));
        }
    }
    best.map(|(_, payment)| payment)
}

fn augment(
    symbol: usize,
    symbols: &[Mana],
    sources: &[ManaSource],
    units: &[usize],
    matched: &mut [Option<(usize, usize)>],
    owner: &mut BTreeMap<usize, usize>,
    visited: &mut BTreeSet<usize>,
) -> bool {
    for &source in units {
        let Some(option) = sources[source]
            .options
            .iter()
            .enumerate()
            .filter(|(_, option)| option.mana == symbols[symbol])
            .min_by_key(|(_, option)| option.life)
            .map(|(index, _)| index)
        else {
            continue;
        };
        if !visited.insert(source) {
            continue;
        }
        let free = match owner.get(&source).copied() {
            None => true,
            Some(other) => augment(other, symbols, sources, units, matched, owner, visited),
        };
        if free {
            owner.insert(source, symbol);
            matched[symbol] = Some((source, option));
            return true;
        }
    }
    false
}

fn can_pay(simulation: &Simulation, opponent: PlayerId, cost: &[ManaSymbol]) -> Result<bool> {
    let sources = mana_sources(simulation, opponent)?;
    let life = simulation.state.player(opponent)?.life;
    Ok(plan_payment(&sources, cost, life).is_some())
}

/// Pay `cost` for `opponent` (tap, life, sacrifice). Errors if unpayable.
fn pay(simulation: &mut Simulation, opponent: PlayerId, cost: &[ManaSymbol]) -> Result<()> {
    let sources = mana_sources(simulation, opponent)?;
    let life = simulation.state.player(opponent)?.life;
    let payment = plan_payment(&sources, cost, life).context("agent paid an unpayable cost")?;
    for (source, option) in payment {
        let source = &sources[source];
        let option = &source.options[option];
        if !simulation.state.tap(source.card)? {
            bail!("agent tapped a tapped mana source");
        }
        simulation.state.player_mut(opponent)?.life -= option.life;
        if source.sacrifice {
            let owner = simulation.state.card(source.card)?.owner;
            simulation
                .state
                .move_card(source.card, Zone::Graveyard(owner))?;
        }
        count_n(simulation, "opponent_mana_spent", option.amount as usize);
    }
    check_opponent_life(simulation, opponent)
}

// ---------------------------------------------------------------------------------------------
// Main phase: land drop and casts
// ---------------------------------------------------------------------------------------------

/// The colors `definition` can add (`mana_options`), and whether it may enter untapped.
fn land_profile(seat: usize, definition: &CardDefinition) -> (BTreeSet<Mana>, bool) {
    let mut colors = BTreeSet::new();
    for ability in &definition.abilities {
        if agent_mana_ability(ability) {
            colors.extend(
                mana_options(seat, ability)
                    .into_iter()
                    .map(|option| option.mana),
            );
        }
    }
    (colors, true)
}

/// The colors a fetch can find now (supported lands in the library matching its filter).
fn fetchable_colors(
    simulation: &Simulation,
    seat: usize,
    filter: &crate::ir::SearchLibraryFilter,
) -> BTreeSet<Mana> {
    let library = &simulation.opponent_libraries[seat];
    let mut colors = BTreeSet::new();
    for index in &library.order[library.position..] {
        if agent_use(seat, *index) != AgentUse::Land {
            continue;
        }
        let Ok(definition) = library_definition(seat, *index) else {
            continue;
        };
        if filter.matches(definition) && definition.card_types.contains(&CardType::Land) {
            colors.extend(land_profile(seat, definition).0);
        }
    }
    colors
}

/// Colored symbols the castable hand needs.
fn needed_colors(simulation: &Simulation, seat: usize) -> Result<BTreeSet<Mana>> {
    let mut needed = BTreeSet::new();
    for card in &versus(simulation)?.hands[seat] {
        if !agent_use(seat, *card).castable() {
            continue;
        }
        for symbol in &library_definition(seat, *card)?.mana_cost {
            if !matches!(symbol, ManaSymbol::Generic(_))
                && let Some(mana) = game_mana(*symbol)
            {
                needed.insert(mana);
            }
        }
    }
    Ok(needed)
}

fn produced_colors(simulation: &Simulation, opponent: PlayerId) -> Result<BTreeSet<Mana>> {
    let index = seat(opponent)?;
    let mut colors = BTreeSet::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller != opponent {
            continue;
        }
        for ability in &simulation.definitions[card].abilities {
            if agent_mana_ability(ability) {
                colors.extend(
                    mana_options(index, ability)
                        .into_iter()
                        .map(|option| option.mana),
                );
            }
        }
    }
    Ok(colors)
}

/// Land ranking key: new needed colors, then enters untapped, then colors (larger is better).
fn land_rank(
    simulation: &Simulation,
    seat: usize,
    definition: &CardDefinition,
    needed: &BTreeSet<Mana>,
    produced: &BTreeSet<Mana>,
) -> (usize, bool, usize) {
    let mut colors = land_profile(seat, definition).0;
    for ability in &definition.abilities {
        if let Some(filter) = fetch_effect(ability) {
            colors.extend(fetchable_colors(simulation, seat, filter));
        }
    }
    let new_needed = colors
        .iter()
        .filter(|mana| needed.contains(mana) && !produced.contains(mana))
        .count();
    let untapped = !definition.abilities.iter().any(|ability| {
        matches!(
            ability.effects.as_slice(),
            [Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::TappedUnless { .. }
            }]
        )
    });
    (new_needed, untapped, colors.len())
}

fn has_life_entry(definition: &CardDefinition) -> bool {
    definition.abilities.iter().any(|ability| {
        matches!(
            ability.effects.as_slice(),
            [Effect::SelfEntry {
                replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { .. }
            }]
        )
    })
}

/// Castable hand cards (hand positions) payable right now.
fn castable_now(simulation: &Simulation, opponent: PlayerId) -> Result<BTreeSet<usize>> {
    let index = seat(opponent)?;
    let mut castable = BTreeSet::new();
    for (position, card) in versus(simulation)?.hands[index].iter().enumerate() {
        if agent_use(index, *card).castable()
            && can_pay(
                simulation,
                opponent,
                &library_definition(index, *card)?.mana_cost,
            )?
        {
            castable.insert(position);
        }
    }
    Ok(castable)
}

/// Whether a shockland entering now should be paid for (module docs).
fn pay_for_untapped(
    simulation: &Simulation,
    opponent: PlayerId,
    card: CardInstanceId,
) -> Result<bool> {
    if simulation.state.player(opponent)?.life <= SHOCK_LIFE_FLOOR {
        return Ok(false);
    }
    let mut paid = simulation.clone();
    paid.state.enter_battlefield(
        card,
        opponent,
        &paid.definitions,
        EntryChoice::FirstLegal,
        false,
    )?;
    let mut declined = simulation.clone();
    declined.state.enter_battlefield(
        card,
        opponent,
        &declined.definitions,
        EntryChoice::Decline,
        false,
    )?;
    let with = castable_now(&paid, opponent)?;
    let without = castable_now(&declined, opponent)?;
    Ok(!with.is_subset(&without))
}

fn entry_choice(
    simulation: &Simulation,
    opponent: PlayerId,
    card: CardInstanceId,
) -> Result<EntryChoice> {
    if has_life_entry(&simulation.definitions[&card]) {
        let pay = pay_for_untapped(simulation, opponent, card)?;
        Ok(if pay {
            EntryChoice::FirstLegal
        } else {
            EntryChoice::Decline
        })
    } else {
        Ok(EntryChoice::FirstLegal)
    }
}

fn play_land(simulation: &mut Simulation, opponent: PlayerId) -> Result<()> {
    let index = seat(opponent)?;
    if simulation.state.player(opponent)?.land_plays_used
        >= simulation
            .state
            .land_play_limit(opponent, &simulation.definitions)?
    {
        return Ok(());
    }
    let needed = needed_colors(simulation, index)?;
    let produced = produced_colors(simulation, opponent)?;
    let mut best: Option<((usize, bool, usize), usize)> = None;
    let mut unsupported_land = false;
    for (position, card) in versus(simulation)?.hands[index].iter().enumerate() {
        if agent_use(index, *card) != AgentUse::Land {
            unsupported_land |= OPPONENT_PROFILES[index].library[usize::from(*card)].land;
            continue;
        }
        let rank = land_rank(
            simulation,
            index,
            library_definition(index, *card)?,
            &needed,
            &produced,
        );
        if best.is_none_or(|(best_rank, _)| rank > best_rank) {
            best = Some((rank, position));
        }
    }
    let Some((_, position)) = best else {
        if unsupported_land {
            count(simulation, "opponent_land_drop_missed_unsupported");
        }
        return Ok(());
    };
    let card = materialize_hand_card(simulation, opponent, position)?;
    let choice = entry_choice(simulation, opponent, card)?;
    simulation.state.play_land(
        card,
        opponent,
        &simulation.definitions,
        choice,
        simulation.ability_stack.is_empty(),
    )?;
    count(simulation, "opponent_lands_played");
    count(
        simulation,
        [
            "lands_played_ur_dragon",
            "lands_played_yuriko",
            "lands_played_atraxa",
        ][index],
    );
    check_opponent_life(simulation, opponent)?;
    if !simulation.living_opponents.contains(&opponent) {
        return Ok(());
    }
    // The goldfish's "whenever an opponent plays a land" triggers (Burgeoning) resolve before
    // the opponent acts again (it has priority first but never responds).
    interaction::burgeoning_triggers(simulation)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(());
    }
    crack_fetch(simulation, opponent, card)
}

/// Crack a fetchland the opponent controls at once (module docs).
fn crack_fetch(
    simulation: &mut Simulation,
    opponent: PlayerId,
    card: CardInstanceId,
) -> Result<()> {
    if !simulation.living_opponents.contains(&opponent)
        || simulation.state.zone_of(card)? != Zone::Battlefield
    {
        return Ok(());
    }
    let definition = simulation.definitions[&card].clone();
    let Some((ability, filter)) = definition
        .abilities
        .iter()
        .find_map(|ability| fetch_effect(ability).map(|filter| (ability, filter.clone())))
    else {
        return Ok(());
    };
    let life_cost: i32 = match &ability.cost {
        Cost::Composite(costs) => costs
            .iter()
            .map(|cost| match cost {
                Cost::PayLife(amount) => i32::from(*amount),
                _ => 0,
            })
            .sum(),
        _ => 0,
    };
    if simulation.state.object(card)?.tapped || simulation.state.player(opponent)?.life <= life_cost
    {
        return Ok(());
    }
    simulation.state.tap(card)?;
    simulation.state.player_mut(opponent)?.life -= life_cost;
    let owner = simulation.state.card(card)?.owner;
    simulation.state.move_card(card, Zone::Graveyard(owner))?;
    count(simulation, "opponent_fetches");
    if rings_copy_declined(simulation, opponent)? {
        count(simulation, "opponent_rings_copies_declined");
    }
    search_land(simulation, opponent, &filter, false)
}

/// Rings of Brighthearth under `opponent`'s control triggers on its non-mana activations; the
/// agent always declines to pay for the copy (module docs).
fn rings_copy_declined(simulation: &Simulation, opponent: PlayerId) -> Result<bool> {
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller == opponent
            && !object.abilities_removed
            && crate::ir::is_rings_of_brighthearth_card(&simulation.definitions[card])
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Search `opponent`'s library for the best supported land matching `filter` (land ranking),
/// put it onto the battlefield (tapped if `tapped`), then shuffle.
fn search_land(
    simulation: &mut Simulation,
    opponent: PlayerId,
    filter: &crate::ir::SearchLibraryFilter,
    tapped: bool,
) -> Result<()> {
    let index = seat(opponent)?;
    let needed = needed_colors(simulation, index)?;
    let produced = produced_colors(simulation, opponent)?;
    let library = &simulation.opponent_libraries[index];
    let mut best: Option<((usize, bool, usize), usize)> = None;
    let mut unsupported_match = false;
    for position in library.position..library.order.len() {
        let card = library.order[position];
        let profile_card = &OPPONENT_PROFILES[index].library[usize::from(card)];
        if agent_use(index, card) != AgentUse::Land {
            unsupported_match |= profile_card.land && profile_card.definition.is_none();
            continue;
        }
        let definition = library_definition(index, card)?;
        if !filter.matches(definition) || !definition.card_types.contains(&CardType::Land) {
            continue;
        }
        let rank = land_rank(simulation, index, definition, &needed, &produced);
        if best.is_none_or(|(best_rank, _)| rank > best_rank) {
            best = Some((rank, position));
        }
    }
    if let Some((_, position)) = best {
        let card = simulation.opponent_libraries[index].order.remove(position);
        let registered = materialize(simulation, opponent, card)?;
        let choice = if tapped {
            EntryChoice::Decline
        } else {
            entry_choice(simulation, opponent, registered)?
        };
        simulation.state.enter_battlefield(
            registered,
            opponent,
            &simulation.definitions,
            choice,
            tapped,
        )?;
        count(simulation, "opponent_lands_searched");
        check_opponent_life(simulation, opponent)?;
    } else {
        count(
            simulation,
            if unsupported_match {
                "opponent_search_failed_unsupported_only"
            } else {
                "opponent_search_failed"
            },
        );
    }
    shuffle_library(simulation, index)
}

fn shuffle_library(simulation: &mut Simulation, index: usize) -> Result<()> {
    let library = &mut simulation.opponent_libraries[index];
    let position = library.position;
    let mut rest = library.order.split_off(position);
    simulation.state.rng.shuffle_in(
        crate::game::RngStream::OpponentLibrary(OPPONENTS[index]),
        &mut rest,
    )?;
    simulation.opponent_libraries[index].order.extend(rest);
    Ok(())
}

fn is_ramp(definition: &CardDefinition) -> bool {
    definition.abilities.iter().any(agent_mana_ability)
        || definition
            .abilities
            .iter()
            .any(|ability| land_search_filter(&ability.effects).is_some())
}

/// Hand positions of castable cards in cast priority: ramp first, then highest mana value,
/// then hand order (the goldfish's generic cast priority).
fn cast_priority(simulation: &Simulation, index: usize) -> Result<Vec<usize>> {
    let mut ordered = Vec::new();
    for (position, card) in versus(simulation)?.hands[index].iter().enumerate() {
        if !agent_use(index, *card).castable() {
            continue;
        }
        let definition = library_definition(index, *card)?;
        ordered.push((
            !is_ramp(definition),
            std::cmp::Reverse(mana_value(&definition.mana_cost)?),
            position,
        ));
    }
    ordered.sort();
    Ok(ordered
        .into_iter()
        .map(|(_, _, position)| position)
        .collect())
}

fn cast_next(simulation: &mut Simulation, opponent: PlayerId) -> Result<bool> {
    let index = seat(opponent)?;
    for position in cast_priority(simulation, index)? {
        let library_index = versus(simulation)?.hands[index][position];
        let definition = library_definition(index, library_index)?;
        if !can_pay(simulation, opponent, &definition.mana_cost)? {
            continue;
        }
        let use_kind = agent_use(index, library_index);
        let card = materialize_hand_card(simulation, opponent, position)?;
        pay(simulation, opponent, &definition.mana_cost)?;
        if !simulation.living_opponents.contains(&opponent) {
            return Ok(false);
        }
        simulation.state.move_card(card, Zone::Stack)?;
        count(simulation, "opponent_spells_cast");
        count(
            simulation,
            [
                "spells_cast_ur_dragon",
                "spells_cast_yuriko",
                "spells_cast_atraxa",
            ][index],
        );
        match use_kind {
            AgentUse::Permanent => {
                let before = battlefield_objects(simulation)?;
                simulation.state.enter_battlefield(
                    card,
                    opponent,
                    &simulation.definitions,
                    EntryChoice::FirstLegal,
                    false,
                )?;
                queue_entry_triggers(simulation, &before)?;
                if !simulation.ability_stack.is_empty() {
                    bail!("an opponent permanent's entry put abilities on the stack");
                }
                count(
                    simulation,
                    if definition.card_types.contains(&CardType::Creature) {
                        "opponent_creatures_cast"
                    } else {
                        "opponent_noncreature_permanents_cast"
                    },
                );
            }
            AgentUse::SearchSorcery => {
                let effects = &definition.abilities[0].effects;
                let filter = land_search_filter(effects)
                    .context("search sorcery without a land search")?
                    .clone();
                let tapped = search_tapped(effects);
                simulation
                    .state
                    .move_card(card, Zone::Graveyard(opponent))?;
                search_land(simulation, opponent, &filter, tapped)?;
                count(simulation, "opponent_land_search_spells");
            }
            AgentUse::Tutor => {
                simulation
                    .state
                    .move_card(card, Zone::Graveyard(opponent))?;
                tutor(simulation, opponent)?;
                count(simulation, "opponent_tutors");
            }
            _ => bail!("agent cast a card it does not cast"),
        }
        return Ok(true);
    }
    Ok(false)
}

/// Demonic Tutor for an opponent (module docs).
fn tutor(simulation: &mut Simulation, opponent: PlayerId) -> Result<()> {
    let index = seat(opponent)?;
    let hand = &versus(simulation)?.hands[index];
    let hand_has_land = hand
        .iter()
        .any(|card| agent_use(index, *card) == AgentUse::Land);
    let library = &simulation.opponent_libraries[index];
    let mut best: Option<((bool, u32), usize)> = None;
    for position in library.position..library.order.len() {
        let card = library.order[position];
        let use_kind = agent_use(index, card);
        let key = if use_kind.castable() && use_kind != AgentUse::Tutor {
            (
                true,
                mana_value(&library_definition(index, card)?.mana_cost)?,
            )
        } else if use_kind == AgentUse::Land && !hand_has_land {
            (false, 0)
        } else {
            continue;
        };
        if best.is_none_or(|(best_key, _)| key > best_key) {
            best = Some((key, position));
        }
    }
    if let Some((_, position)) = best {
        let card = simulation.opponent_libraries[index].order.remove(position);
        versus_mut(simulation)?.hands[index].push(card);
    }
    shuffle_library(simulation, index)
}

/// The opponent's discard to hand size (dead cards first, then held, then the lowest mana
/// value), CR 514.1.
fn cleanup(simulation: &mut Simulation, opponent: PlayerId) -> Result<()> {
    let index = seat(opponent)?;
    while versus(simulation)?.hands[index].len() > MAX_HAND_SIZE {
        let hand = &versus(simulation)?.hands[index];
        let mut worst: Option<((u8, u32), usize)> = None;
        for (position, card) in hand.iter().enumerate() {
            let rank = match agent_use(index, *card) {
                AgentUse::Unsupported => 0,
                AgentUse::HeldSupported => 1,
                AgentUse::HeldInteraction => 2,
                AgentUse::Land => 3,
                _ => 4,
            };
            let value = match library_definition(index, *card) {
                Ok(definition) => mana_value(&definition.mana_cost)?,
                Err(_) => 0,
            };
            if worst.is_none_or(|(key, _)| (rank, value) < key) {
                worst = Some(((rank, value), position));
            }
        }
        let (_, position) = worst.context("discard from an empty hand")?;
        versus_mut(simulation)?.hands[index].remove(position);
        count(simulation, "opponent_discards");
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Opponent turn
// ---------------------------------------------------------------------------------------------

/// The active opponent's turn after its untap step (module docs). Returns with the outcome
/// set if the game ended.
pub(super) fn opponent_turn(simulation: &mut Simulation) -> Result<()> {
    let opponent = simulation.state.turn.active_player;
    count(
        simulation,
        ["turns_ur_dragon", "turns_yuriko", "turns_atraxa"][seat(opponent)?],
    );
    transition_to(simulation, Phase::Beginning, Step::Upkeep)?;
    transition_to(simulation, Phase::Beginning, Step::Draw)?;
    draw(simulation, opponent, 1)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit
        || !simulation.living_opponents.contains(&opponent)
    {
        return Ok(());
    }
    transition_to(simulation, Phase::PrecombatMain, Step::Main)?;
    run_first_main_triggers(simulation)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(());
    }
    forge_ring::opponent_turn_window(simulation)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(());
    }
    // Back to the main phase (the window may have moved steps? it does not; re-assert).
    simulation.state.turn.phase = Phase::PrecombatMain;
    simulation.state.turn.step = Step::Main;
    play_land(simulation, opponent)?;
    while simulation.outcome == GoldfishOutcome::TurnLimit
        && simulation.living_opponents.contains(&opponent)
        && cast_next(simulation, opponent)?
    {}
    if simulation.outcome != GoldfishOutcome::TurnLimit
        || !simulation.living_opponents.contains(&opponent)
    {
        return Ok(());
    }
    opponent_combat(simulation, opponent)?;
    if simulation.outcome != GoldfishOutcome::TurnLimit {
        return Ok(());
    }
    transition_to(simulation, Phase::PostcombatMain, Step::Main)?;
    cleanup(simulation, opponent)
}

// ---------------------------------------------------------------------------------------------
// Combat
// ---------------------------------------------------------------------------------------------

fn colors_overlap(protection: &[crate::ir::Color], colors: &[crate::ir::Color]) -> bool {
    colors.iter().any(|color| protection.contains(color))
}

/// Whether `blocker` (controlled by `defender`) can block `attacker` alone (V6: single blocks).
fn can_block(
    simulation: &Simulation,
    defender: PlayerId,
    blocker: CardInstanceId,
    attacker: CardInstanceId,
) -> Result<bool> {
    if simulation.state.zone_of(blocker)? != Zone::Battlefield
        || simulation.state.zone_of(attacker)? != Zone::Battlefield
    {
        return Ok(false);
    }
    let object = simulation.state.object(blocker)?;
    if object.controller != defender || object.tapped || object.cant_block_this_turn {
        return Ok(false);
    }
    let blocking = dynamic_characteristics(simulation, blocker)?;
    let attacking = dynamic_characteristics(simulation, attacker)?;
    if !blocking.card_types.contains(&CardType::Creature)
        || !attacking.card_types.contains(&CardType::Creature)
        || attacking.cant_be_blocked
        || attacking.menace
        || (attacking.flying && !blocking.flying && !blocking.reach)
        || colors_overlap(
            &attacking.protection_from,
            &permanent_colors(simulation, blocker),
        )
    {
        return Ok(false);
    }
    Ok(true)
}

/// The opponent's creatures that could block on the goldfish's turn (untapped, allowed to
/// block); used by the goldfish's attack planning (`assign_attack_targets`, V9).
pub(super) fn potential_blockers(simulation: &Simulation, opponent: PlayerId) -> Result<usize> {
    let mut blockers = 0;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller == opponent
            && !object.tapped
            && !object.cant_block_this_turn
            && dynamic_characteristics(simulation, *card)?
                .card_types
                .contains(&CardType::Creature)
        {
            blockers += 1;
        }
    }
    Ok(blockers)
}

/// Lethal damage still needed to destroy `card` (CR 702.19b: the trample assignment rule).
fn lethal_remaining(simulation: &Simulation, card: CardInstanceId) -> Result<i32> {
    let characteristics = dynamic_characteristics(simulation, card)?;
    let marked = i32::try_from(simulation.state.object(card)?.marked_damage)?;
    Ok((characteristics.toughness - marked).max(0))
}

/// Whether `striker`'s first-strike damage destroys `victim` before it deals regular damage.
fn dies_to_first_strike(
    simulation: &Simulation,
    striker: CardInstanceId,
    victim: CardInstanceId,
) -> Result<bool> {
    let strike = dynamic_characteristics(simulation, striker)?;
    let target = dynamic_characteristics(simulation, victim)?;
    if !strike.first_strike
        || target.first_strike
        || target.indestructible
        || colors_overlap(
            &target.protection_from,
            &permanent_colors(simulation, striker),
        )
    {
        return Ok(false);
    }
    Ok(strike.power.max(0) >= lethal_remaining(simulation, victim)? && strike.power > 0)
}

/// Combat damage a blocked attacker deals to the player it attacks: only a trampler's excess
/// over lethal damage to its blocker (all of it if the blocker is gone, CR 702.19e), none if
/// the blocker's first strike kills it first.
pub(super) fn blocked_player_damage(
    simulation: &Simulation,
    attacker: CardInstanceId,
    blocker: CardInstanceId,
    characteristics: &DynamicCharacteristics,
) -> Result<i32> {
    if !characteristics.trample {
        return Ok(0);
    }
    let power = characteristics.power.max(0);
    let blocker_present = simulation.state.zone_of(blocker)? == Zone::Battlefield
        && dynamic_characteristics(simulation, blocker)?
            .card_types
            .contains(&CardType::Creature);
    if !blocker_present {
        return Ok(power);
    }
    if dies_to_first_strike(simulation, blocker, attacker)? {
        return Ok(0);
    }
    Ok((power - lethal_remaining(simulation, blocker)?).max(0))
}

/// Blocked pairs exchange combat damage (first strike, trample assignment, protection), then
/// creatures with lethal damage that aren't indestructible are destroyed (CR 704.5g).
pub(super) fn exchange_blocked_damage(
    simulation: &mut Simulation,
    blocks: &BTreeMap<CardInstanceId, CardInstanceId>,
) -> Result<()> {
    let mut marks: Vec<(CardInstanceId, u32)> = Vec::new();
    for (attacker, blocker) in blocks {
        let on_field = |card: CardInstanceId| -> Result<bool> {
            Ok(simulation.state.zone_of(card)? == Zone::Battlefield
                && dynamic_characteristics(simulation, card)?
                    .card_types
                    .contains(&CardType::Creature))
        };
        if !on_field(*attacker)? || !on_field(*blocker)? {
            continue;
        }
        let attacking = dynamic_characteristics(simulation, *attacker)?;
        let blocking = dynamic_characteristics(simulation, *blocker)?;
        let attacker_dies_first = dies_to_first_strike(simulation, *blocker, *attacker)?;
        let blocker_dies_first = dies_to_first_strike(simulation, *attacker, *blocker)?;
        if !attacker_dies_first
            && !colors_overlap(
                &blocking.protection_from,
                &permanent_colors(simulation, *attacker),
            )
        {
            let mut amount = attacking.power.max(0);
            if attacking.trample {
                amount = amount.min(lethal_remaining(simulation, *blocker)?);
            }
            if amount > 0 {
                marks.push((*blocker, u32::try_from(amount)?));
            }
        }
        if !blocker_dies_first
            && !colors_overlap(
                &attacking.protection_from,
                &permanent_colors(simulation, *blocker),
            )
            && blocking.power > 0
        {
            marks.push((*attacker, u32::try_from(blocking.power)?));
        }
    }
    for (card, amount) in marks {
        simulation.state.mark_damage(card, amount)?;
    }
    let mut victims = Vec::new();
    for card in blocks.keys().chain(blocks.values()) {
        if simulation.state.zone_of(*card)? != Zone::Battlefield || victims.contains(card) {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && !characteristics.indestructible
            && simulation.state.object(*card)?.marked_damage > 0
            && lethal_remaining(simulation, *card)? == 0
        {
            victims.push(*card);
        }
    }
    if victims.is_empty() {
        return Ok(());
    }
    for card in &victims {
        let controller = simulation.state.object(*card)?.controller;
        count(
            simulation,
            if controller == GOLDFISH_PLAYER {
                "goldfish_creatures_died_in_combat"
            } else {
                "opponent_creatures_died_in_combat"
            },
        );
    }
    let before = battlefield_objects(simulation)?;
    opponent::destroy_with_dies_triggers(simulation, &victims)?;
    queue_entry_triggers(simulation, &before)?;
    resolve_pending_abilities(simulation)
}

/// Coveted Jewel's "whenever one or more creatures an opponent controls attack you and aren't
/// blocked, that player draws three cards and gains control of this. Untap it." for every
/// defending player with an unblocked attacker (checked once, after blockers).
pub(super) fn unblocked_attack_triggers(
    simulation: &mut Simulation,
    attacks: &[(CardInstanceId, PlayerId)],
    blocks: &BTreeMap<CardInstanceId, CardInstanceId>,
) -> Result<()> {
    let active = simulation.state.turn.active_player;
    let mut defenders = BTreeSet::new();
    for (attacker, defender) in attacks {
        if !blocks.contains_key(attacker)
            && simulation.state.zone_of(*attacker)? == Zone::Battlefield
            && simulation.state.object(*attacker)?.controller == active
        {
            defenders.insert(*defender);
        }
    }
    for defender in defenders {
        for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
            if simulation.outcome != GoldfishOutcome::TurnLimit {
                return Ok(());
            }
            let object = simulation.state.object(card)?;
            if object.controller != defender || object.abilities_removed {
                continue;
            }
            let triggers: Vec<u8> = simulation.definitions[&card]
                .abilities
                .iter()
                .filter(|ability| crate::ir::is_attack_steal_trigger(ability))
                .filter_map(|ability| match ability.effects.first() {
                    Some(Effect::PlayerDrawsCards { amount, .. }) => Some(*amount),
                    _ => None,
                })
                .collect();
            for amount in triggers {
                if active == GOLDFISH_PLAYER {
                    draw_cards(simulation, amount)?;
                    count(simulation, "jewel_retaken_by_goldfish");
                } else {
                    draw(simulation, active, u32::from(amount))?;
                    count(simulation, "jewel_stolen_by_opponent");
                }
                if simulation.state.zone_of(card)? == Zone::Battlefield
                    && !simulation.state.player(active)?.eliminated
                {
                    simulation.state.gain_control(card, active)?;
                    simulation.state.set_tapped(card, false)?;
                }
            }
        }
    }
    Ok(())
}

/// Combat damage of an opponent's attack on the goldfish (V7: opponents attack only the
/// goldfish): unblocked attackers damage the goldfish (prevented while it has protection from
/// everything, The One Ring), blocked pairs exchange damage.
fn opponent_damage_step(
    simulation: &mut Simulation,
    attacks: &[(CardInstanceId, PlayerId)],
    blocks: &BTreeMap<CardInstanceId, CardInstanceId>,
) -> Result<()> {
    let active = simulation.state.turn.active_player;
    for (attacker, defender) in attacks {
        if *defender != GOLDFISH_PLAYER {
            bail!("an opponent attacked a player other than the goldfish");
        }
        if simulation.state.zone_of(*attacker)? != Zone::Battlefield
            || simulation.state.object(*attacker)?.controller != active
        {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *attacker)?;
        if !characteristics.card_types.contains(&CardType::Creature) {
            continue;
        }
        let damage = match blocks.get(attacker) {
            Some(blocker) => {
                blocked_player_damage(simulation, *attacker, *blocker, &characteristics)?
            }
            None => characteristics.power.max(0),
        };
        if damage > 0 && !simulation.protected_until_next_turn {
            simulation.state.player_mut(GOLDFISH_PLAYER)?.life -= damage;
            count_n(simulation, "damage_to_goldfish", usize::try_from(damage)?);
        }
    }
    if !blocks.is_empty() {
        exchange_blocked_damage(simulation, blocks)?;
    }
    if simulation.state.player(GOLDFISH_PLAYER)?.life <= 0 {
        simulation.outcome = GoldfishOutcome::DeckPlayerDefeated;
    }
    Ok(())
}

/// The game after a combat with these attacks and blocks, through the real combat code
/// (attack triggers, damage, deaths, and the goldfish's combat draws). Attackers must already
/// be tapped.
fn combat_outcome(
    simulation: &Simulation,
    attacks: &[(CardInstanceId, PlayerId)],
    blocks: &BTreeMap<CardInstanceId, CardInstanceId>,
) -> Result<Simulation> {
    let mut outcome = simulation.clone();
    unblocked_attack_triggers(&mut outcome, attacks, blocks)?;
    if outcome.outcome != GoldfishOutcome::TurnLimit {
        return Ok(outcome);
    }
    if outcome.state.turn.active_player == GOLDFISH_PLAYER {
        let attackers: Vec<CardInstanceId> = attacks.iter().map(|(card, _)| *card).collect();
        let targets: Vec<PlayerId> = attacks.iter().map(|(_, target)| *target).collect();
        let (draws, _mole) = combat_damage_step(&mut outcome, &attackers, &targets, blocks)?;
        if outcome.outcome == GoldfishOutcome::TurnLimit {
            draw_cards(&mut outcome, u8::try_from(draws.min(255))?)?;
        }
    } else {
        opponent_damage_step(&mut outcome, attacks, blocks)?;
    }
    Ok(outcome)
}

/// `defender`'s blocks against the attackers aimed at it (module docs), given the blocks
/// already declared by other defenders.
fn choose_blocks(
    simulation: &Simulation,
    defender: PlayerId,
    attacks: &[(CardInstanceId, PlayerId)],
    blocks: &mut BTreeMap<CardInstanceId, CardInstanceId>,
) -> Result<()> {
    let mut blockers: Vec<CardInstanceId> = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller == defender
            && !object.tapped
            && !object.cant_block_this_turn
            && dynamic_characteristics(simulation, *card)?
                .card_types
                .contains(&CardType::Creature)
        {
            blockers.push(*card);
        }
    }
    if blockers.is_empty() {
        return Ok(());
    }
    let mut aimed: Vec<(i32, CardInstanceId)> = Vec::new();
    for (attacker, target) in attacks {
        if *target == defender {
            aimed.push((
                -dynamic_characteristics(simulation, *attacker)?.power,
                *attacker,
            ));
        }
    }
    aimed.sort();
    for (_, attacker) in aimed {
        let mut options: Vec<Option<CardInstanceId>> = vec![None];
        for blocker in &blockers {
            if can_block(simulation, defender, *blocker, attacker)? {
                options.push(Some(*blocker));
            }
        }
        if options.len() == 1 {
            continue;
        }
        let mut outcomes = Vec::new();
        for option in &options {
            let mut trial = blocks.clone();
            if let Some(blocker) = option {
                trial.insert(attacker, *blocker);
            }
            outcomes.push(combat_outcome(simulation, attacks, &trial)?);
        }
        if let Some(blocker) = options[opponent::choose_option(&outcomes, defender)?] {
            blocks.insert(attacker, blocker);
            blockers.retain(|card| *card != blocker);
        }
    }
    Ok(())
}

/// Oracle hook for the goldfish's blocks (`DecisionKind::Block`): the predictor's blocks, no
/// blocks, or the predictor's blocks with one block dropped (at most 3 such alternatives);
/// when the predictor blocks nothing, a single block by the first legal blocker of each of
/// the first 3 attackers that has one.
fn oracle_blocks(
    simulation: &mut Simulation,
    attacks: &[(CardInstanceId, PlayerId)],
    blocks: BTreeMap<CardInstanceId, CardInstanceId>,
) -> Result<BTreeMap<CardInstanceId, CardInstanceId>> {
    if !oracle::active() {
        return Ok(blocks);
    }
    let mut options: Vec<(String, BTreeMap<CardInstanceId, CardInstanceId>)> =
        vec![("predicted blocks".to_owned(), blocks.clone())];
    if blocks.is_empty() {
        let mut blockers = Vec::new();
        for card in simulation.state.cards_in(Zone::Battlefield) {
            let object = simulation.state.object(*card)?;
            if object.controller == GOLDFISH_PLAYER
                && !object.tapped
                && dynamic_characteristics(simulation, *card)?
                    .card_types
                    .contains(&CardType::Creature)
            {
                blockers.push(*card);
            }
        }
        for (attacker, target) in attacks {
            if *target != GOLDFISH_PLAYER || options.len() > 3 {
                continue;
            }
            for blocker in &blockers {
                if can_block(simulation, GOLDFISH_PLAYER, *blocker, *attacker)? {
                    options.push((
                        format!(
                            "block {} with {}",
                            simulation.definitions[attacker].name,
                            simulation.definitions[blocker].name
                        ),
                        BTreeMap::from([(*attacker, *blocker)]),
                    ));
                    break;
                }
            }
        }
        if options.len() == 1 {
            return Ok(blocks);
        }
    } else {
        options.push(("no blocks".to_owned(), BTreeMap::new()));
    }
    if blocks.len() > 1 {
        for (attacker, blocker) in blocks.iter().take(3) {
            let mut fewer = blocks.clone();
            fewer.remove(attacker);
            options.push((
                format!(
                    "drop {} blocking {}",
                    simulation.definitions[blocker].name, simulation.definitions[attacker].name
                ),
                fewer,
            ));
        }
    }
    let index = oracle::decide(oracle::DecisionKind::Block, options.len(), || {
        options.iter().map(|(label, _)| label.clone()).collect()
    });
    apply_oracle_resample(&mut simulation.state)?;
    Ok(options.swap_remove(index).1)
}

/// Every defending opponent's blocks against the goldfish's attacks (seat order).
pub(super) fn declare_blockers(
    simulation: &mut Simulation,
    attacks: &[(CardInstanceId, PlayerId)],
) -> Result<BTreeMap<CardInstanceId, CardInstanceId>> {
    let mut blocks = BTreeMap::new();
    for defender in OPPONENTS {
        if simulation.living_opponents.contains(&defender)
            && attacks.iter().any(|(_, target)| *target == defender)
        {
            choose_blocks(simulation, defender, attacks, &mut blocks)?;
        }
    }
    count_blocks(simulation, &blocks, "opponent_blocks")?;
    Ok(blocks)
}

fn count_blocks(
    simulation: &mut Simulation,
    blocks: &BTreeMap<CardInstanceId, CardInstanceId>,
    name: &'static str,
) -> Result<()> {
    count_n(simulation, name, blocks.len());
    Ok(())
}

/// The opponent's attacking creatures (module docs, V7).
fn choose_attackers(simulation: &Simulation, opponent: PlayerId) -> Result<Vec<CardInstanceId>> {
    let mut candidates: Vec<(i32, CardInstanceId)> = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != opponent || object.tapped {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && (!object.summoning_sick || characteristics.haste)
            && characteristics.power > 0
        {
            candidates.push((-characteristics.power, *card));
        }
    }
    candidates.sort();
    let mut chosen: Vec<CardInstanceId> = Vec::new();
    let mut current = opponent::position_score(simulation, opponent)?;
    for (_, card) in candidates {
        let mut trial = chosen.clone();
        trial.push(card);
        let outcome = attack_outcome(simulation, &trial)?;
        let score = opponent::position_score(&outcome, opponent)?;
        if score > current {
            current = score;
            chosen = trial;
        }
    }
    Ok(chosen)
}

/// Declare `attackers` (tapping those without vigilance), predict the goldfish's blocks, and
/// return the combat's outcome.
fn attack_outcome(simulation: &Simulation, attackers: &[CardInstanceId]) -> Result<Simulation> {
    let mut declared = simulation.clone();
    let attacks = declare_attack(&mut declared, attackers)?;
    let mut blocks = BTreeMap::new();
    choose_blocks(&declared, GOLDFISH_PLAYER, &attacks, &mut blocks)?;
    combat_outcome(&declared, &attacks, &blocks)
}

fn declare_attack(
    simulation: &mut Simulation,
    attackers: &[CardInstanceId],
) -> Result<Vec<(CardInstanceId, PlayerId)>> {
    let mut attacks = Vec::new();
    for card in attackers {
        if !dynamic_characteristics(simulation, *card)?.vigilance {
            simulation.state.tap(*card)?;
        }
        attacks.push((*card, GOLDFISH_PLAYER));
    }
    Ok(attacks)
}

/// The active opponent's combat (module docs).
fn opponent_combat(simulation: &mut Simulation, opponent: PlayerId) -> Result<()> {
    transition_to(simulation, Phase::Combat, Step::BeginCombat)?;
    simulation.state.turn.begin_combat();
    transition_to(simulation, Phase::Combat, Step::DeclareAttackers)?;
    let attackers = choose_attackers(simulation, opponent)?;
    if !attackers.is_empty() {
        count(simulation, "opponent_attacks");
        count_n(simulation, "opponent_attackers", attackers.len());
        let attacks = declare_attack(simulation, &attackers)?;
        let mut blocks = BTreeMap::new();
        choose_blocks(simulation, GOLDFISH_PLAYER, &attacks, &mut blocks)?;
        let blocks = oracle_blocks(simulation, &attacks, blocks)?;
        count_blocks(simulation, &blocks, "goldfish_blocks")?;
        transition_to(simulation, Phase::Combat, Step::DeclareBlockers)?;
        unblocked_attack_triggers(simulation, &attacks, &blocks)?;
        if simulation.outcome == GoldfishOutcome::TurnLimit {
            transition_to(simulation, Phase::Combat, Step::CombatDamage)?;
            opponent_damage_step(simulation, &attacks, &blocks)?;
        }
    }
    while simulation.state.turn.phase == Phase::Combat {
        simulation.state.turn.finish_combat();
    }
    simulation.state.validate_invariants()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(seat: usize, kind: AgentUse) -> BTreeSet<&'static str> {
        OPPONENT_PROFILES[seat]
            .library
            .iter()
            .enumerate()
            .filter(|(index, _)| agent_use(seat, *index as u16) == kind)
            .map(|(_, card)| card.name.as_str())
            .collect()
    }

    #[test]
    fn agent_classifies_every_supported_profile_card() {
        let set = |names: &[&'static str]| names.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(
            names(0, AgentUse::Permanent),
            set(&["Arcane Signet", "Birds of Paradise", "Sol Ring"])
        );
        assert_eq!(
            names(0, AgentUse::SearchSorcery),
            set(&["Farseek", "Nature's Lore", "Three Visits"])
        );
        assert_eq!(
            names(0, AgentUse::HeldSupported),
            set(&["Garruk's Uprising", "Sarkhan Unbroken"])
        );
        assert_eq!(names(0, AgentUse::Land).len(), 21);
        assert_eq!(
            names(1, AgentUse::Land),
            set(&["Command Tower", "Island", "Swamp", "Watery Grave"])
        );
        assert_eq!(
            names(1, AgentUse::Permanent),
            set(&[
                "Arcane Signet",
                "Lotus Petal",
                "Mist-Cloaked Herald",
                "Ornithopter",
                "Slither Blade",
                "Sol Ring",
                "Talisman of Dominance",
                "Triton Shorestalker",
            ])
        );
        assert_eq!(
            names(1, AgentUse::HeldInteraction),
            set(&["Counterspell", "Negate"])
        );
        assert_eq!(names(2, AgentUse::Land).len(), 15);
        assert!(names(2, AgentUse::Permanent).contains("Rings of Brighthearth"));
        for seat in 0..3 {
            assert_eq!(names(seat, AgentUse::Tutor), set(&["Demonic Tutor"]));
            // Every card with a verified definition is classified as something other than
            // unsupported, and every card without one is unsupported.
            for (index, card) in OPPONENT_PROFILES[seat].library.iter().enumerate() {
                assert_eq!(
                    card.definition.is_none(),
                    agent_use(seat, index as u16) == AgentUse::Unsupported,
                    "{}",
                    card.name
                );
            }
        }
    }

    fn option(mana: Mana, amount: u32, life: i32) -> ManaOption {
        ManaOption { mana, amount, life }
    }

    fn source(_card: u64, options: Vec<ManaOption>, sacrifice: bool) -> ManaSource {
        // `plan_payment` never reads the card; any registered id will do.
        let mut state = GameState::new([GOLDFISH_PLAYER], 1).unwrap();
        let card = state
            .register_card("Source", GOLDFISH_PLAYER, Zone::Battlefield, false)
            .unwrap();
        ManaSource {
            card,
            options,
            sacrifice,
        }
    }

    #[test]
    fn payment_matches_colors_and_prefers_free_sources() {
        let island = source(1, vec![option(Mana::Blue, 1, 0)], false);
        let talisman = source(
            2,
            vec![
                option(Mana::Colorless, 1, 0),
                option(Mana::Blue, 1, 1),
                option(Mana::Black, 1, 1),
            ],
            false,
        );
        let sol_ring = source(3, vec![option(Mana::Colorless, 2, 0)], false);
        let petal = source(
            4,
            [Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green]
                .into_iter()
                .map(|mana| option(mana, 1, 0))
                .collect(),
            true,
        );
        let sources = vec![island.clone(), talisman.clone(), sol_ring.clone(), petal];
        // {U}{B}: the Island and the Talisman's {B} (1 life) rather than sacrificing the Petal.
        let payment = plan_payment(&sources, &[ManaSymbol::Blue, ManaSymbol::Black], 40).unwrap();
        let mut used: Vec<(usize, usize)> = payment.clone();
        used.sort_unstable();
        assert_eq!(used, vec![(0, 0), (1, 2)]);
        // {2}: Sol Ring alone.
        assert_eq!(
            plan_payment(&sources, &[ManaSymbol::Generic(2)], 40).unwrap(),
            vec![(2, 0)]
        );
        // {U}{U}{B} needs the Petal: the only third blue-or-black source.
        let payment = plan_payment(
            &sources,
            &[ManaSymbol::Blue, ManaSymbol::Blue, ManaSymbol::Black],
            40,
        )
        .unwrap();
        assert!(payment.iter().any(|(source, _)| *source == 3));
        // {B}{B} with only the Talisman making black (no Petal): unpayable.
        assert!(
            plan_payment(
                &[island.clone(), talisman.clone(), sol_ring.clone()],
                &[ManaSymbol::Black, ManaSymbol::Black],
                40
            )
            .is_none()
        );
        // Never pays life down to 0.
        assert!(plan_payment(&[talisman], &[ManaSymbol::Black], 1).is_none());
        // X and Phyrexian symbols are never paid by the agent.
        assert!(plan_payment(&[sol_ring], &[ManaSymbol::X], 40).is_none());
    }

    #[test]
    fn stolen_jewel_pays_three_of_one_color() {
        let jewel = source(
            1,
            [Mana::White, Mana::Blue, Mana::Black, Mana::Red, Mana::Green]
                .into_iter()
                .map(|mana| option(mana, 3, 0))
                .collect(),
            false,
        );
        let cost = [ManaSymbol::Green, ManaSymbol::Green, ManaSymbol::Generic(1)];
        assert_eq!(
            plan_payment(std::slice::from_ref(&jewel), &cost, 40).unwrap(),
            vec![(0, 4)]
        );
        assert!(plan_payment(&[jewel], &[ManaSymbol::Green, ManaSymbol::Red], 40).is_none());
    }

    fn creature(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
        CardDefinition {
            name: name.into(),
            mana_cost: vec![ManaSymbol::Generic(1), ManaSymbol::Blue],
            supertypes: vec![],
            card_types: vec![CardType::Creature],
            subtypes: vec![],
            power,
            toughness,
            abilities: keywords
                .iter()
                .map(|keyword| Ability {
                    kind: AbilityKind::Static,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::StaticSourceKeyword { keyword: *keyword }],
                })
                .collect(),
            other_face: None,
        }
    }

    fn versus_game() -> Simulation {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/reports/dumpster-dig.compile.json"
        );
        let deck: CompiledDeck = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let definitions = expand_deck(&deck).unwrap();
        let commander = resolve_commander_index(&deck, "Bello, Bard of the Brambles").unwrap();
        let mut simulation = prepare_game(&definitions, commander, 7).unwrap();
        setup(&mut simulation).unwrap();
        simulation
    }

    fn battlefield(
        simulation: &mut Simulation,
        definition: CardDefinition,
        controller: PlayerId,
    ) -> CardInstanceId {
        let card = simulation
            .state
            .register_card(
                definition.name.clone(),
                controller,
                Zone::Battlefield,
                false,
            )
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(card, definition);
        simulation.state.object_mut(card).unwrap().summoning_sick = false;
        card
    }

    #[test]
    fn blocks_respect_flying_unblockable_menace_and_protection() {
        let mut simulation = versus_game();
        let defender = OPPONENTS[0];
        let ground = battlefield(&mut simulation, creature("Ground", 2, 2, &[]), defender);
        let flier = battlefield(
            &mut simulation,
            creature("Flier", 1, 1, &[Keyword::Flying]),
            defender,
        );
        let attacker = |simulation: &mut Simulation, keywords: &[Keyword]| {
            battlefield(
                simulation,
                creature("Attacker", 3, 3, keywords),
                GOLDFISH_PLAYER,
            )
        };
        let plain = attacker(&mut simulation, &[]);
        let flying = attacker(&mut simulation, &[Keyword::Flying]);
        let unblockable = attacker(&mut simulation, &[Keyword::CantBeBlocked]);
        let menace = attacker(&mut simulation, &[Keyword::Menace]);
        let pro_blue = attacker(
            &mut simulation,
            &[Keyword::ProtectionFrom(crate::ir::Color::Blue)],
        );
        let ok = |simulation: &Simulation, blocker, attacker| {
            can_block(simulation, defender, blocker, attacker).unwrap()
        };
        assert!(ok(&simulation, ground, plain));
        assert!(ok(&simulation, flier, plain));
        assert!(!ok(&simulation, ground, flying));
        assert!(ok(&simulation, flier, flying));
        assert!(!ok(&simulation, ground, unblockable));
        assert!(!ok(&simulation, ground, menace));
        // The test creatures cost {1}{U}: blue blockers can't block protection from blue.
        assert!(!ok(&simulation, ground, pro_blue));
        simulation.state.object_mut(ground).unwrap().tapped = true;
        assert!(!ok(&simulation, ground, plain));
    }

    #[test]
    fn defenders_block_to_survive_and_to_win_trades() {
        let mut simulation = versus_game();
        let defender = OPPONENTS[0];
        simulation.state.player_mut(defender).unwrap().life = 3;
        let wall = battlefield(&mut simulation, creature("Wall", 0, 1, &[]), defender);
        let attacker = battlefield(
            &mut simulation,
            creature("Attacker", 4, 4, &[]),
            GOLDFISH_PLAYER,
        );
        let attacks = [(attacker, defender)];
        // Lethal otherwise: the defender chump-blocks.
        let mut blocks = BTreeMap::new();
        choose_blocks(&simulation, defender, &attacks, &mut blocks).unwrap();
        assert_eq!(blocks.get(&attacker), Some(&wall));
        // A blocker that kills the attacker and survives blocks even at 40 life.
        let mut simulation = versus_game();
        let killer = battlefield(&mut simulation, creature("Killer", 3, 5, &[]), defender);
        let small = battlefield(
            &mut simulation,
            creature("Small", 2, 2, &[]),
            GOLDFISH_PLAYER,
        );
        let attacks = [(small, defender)];
        let mut blocks = BTreeMap::new();
        choose_blocks(&simulation, defender, &attacks, &mut blocks).unwrap();
        assert_eq!(blocks.get(&small), Some(&killer));
        // And the real damage step: the attacker dies, the blocker survives, no player damage.
        exchange_blocked_damage(&mut simulation, &blocks).unwrap();
        assert_eq!(
            simulation.state.zone_of(small).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(simulation.state.zone_of(killer).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.state.player(defender).unwrap().life, 40);
    }

    #[test]
    fn trample_first_strike_and_indestructible_damage() {
        let mut simulation = versus_game();
        let defender = OPPONENTS[1];
        let chump = battlefield(&mut simulation, creature("Chump", 1, 2, &[]), defender);
        let trampler = battlefield(
            &mut simulation,
            creature("Trampler", 5, 5, &[Keyword::Trample]),
            GOLDFISH_PLAYER,
        );
        let characteristics = dynamic_characteristics(&simulation, trampler).unwrap();
        assert_eq!(
            blocked_player_damage(&simulation, trampler, chump, &characteristics).unwrap(),
            3
        );
        let striker = battlefield(
            &mut simulation,
            creature("Striker", 2, 1, &[Keyword::FirstStrike]),
            defender,
        );
        let fragile = battlefield(
            &mut simulation,
            creature("Fragile", 4, 1, &[Keyword::Trample]),
            GOLDFISH_PLAYER,
        );
        let fragile_characteristics = dynamic_characteristics(&simulation, fragile).unwrap();
        // The first striker kills the trampler before it deals damage.
        assert_eq!(
            blocked_player_damage(&simulation, fragile, striker, &fragile_characteristics).unwrap(),
            0
        );
        let blocks = BTreeMap::from([(fragile, striker)]);
        exchange_blocked_damage(&mut simulation, &blocks).unwrap();
        assert_eq!(
            simulation.state.zone_of(fragile).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(
            simulation.state.zone_of(striker).unwrap(),
            Zone::Battlefield
        );
        let wall = battlefield(
            &mut simulation,
            creature("Wall", 0, 1, &[Keyword::Indestructible]),
            defender,
        );
        let blocks = BTreeMap::from([(trampler, wall)]);
        exchange_blocked_damage(&mut simulation, &blocks).unwrap();
        assert_eq!(simulation.state.zone_of(wall).unwrap(), Zone::Battlefield);
    }

    fn coveted_jewel() -> CardDefinition {
        crate::generated::coveted_jewel::definition().clone()
    }

    #[test]
    fn coveted_jewel_is_stolen_by_an_unblocked_attack_and_taken_back() {
        let mut simulation = versus_game();
        let thief = OPPONENTS[1];
        let jewel = battlefield(&mut simulation, coveted_jewel(), GOLDFISH_PLAYER);
        simulation.state.object_mut(jewel).unwrap().tapped = true;
        let rogue = battlefield(
            &mut simulation,
            creature("Rogue", 1, 1, &[Keyword::CantBeBlocked]),
            thief,
        );
        simulation.state.turn.active_player = thief;
        let hand = hand_size(&simulation, thief);
        // The opponent attacks: an unblockable 1/1 steals the Jewel.
        assert_eq!(choose_attackers(&simulation, thief).unwrap(), vec![rogue]);
        let attacks = declare_attack(&mut simulation, &[rogue]).unwrap();
        unblocked_attack_triggers(&mut simulation, &attacks, &BTreeMap::new()).unwrap();
        assert_eq!(hand_size(&simulation, thief), hand + 3);
        assert_eq!(simulation.state.object(jewel).unwrap().controller, thief);
        assert!(!simulation.state.object(jewel).unwrap().tapped);
        // Its new controller can tap it for three mana of one color.
        assert!(
            can_pay(
                &simulation,
                thief,
                &[ManaSymbol::Blue, ManaSymbol::Generic(2)]
            )
            .unwrap()
        );
        // The goldfish's unblocked attack takes it back and draws three.
        simulation.state.turn.active_player = GOLDFISH_PLAYER;
        let bear = battlefield(
            &mut simulation,
            creature("Bear", 2, 2, &[]),
            GOLDFISH_PLAYER,
        );
        let goldfish_hand = simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len();
        unblocked_attack_triggers(&mut simulation, &[(bear, thief)], &BTreeMap::new()).unwrap();
        assert_eq!(
            simulation.state.object(jewel).unwrap().controller,
            GOLDFISH_PLAYER
        );
        assert_eq!(
            simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).len(),
            goldfish_hand + 3
        );
        // A stolen Jewel returns to the goldfish when the thief leaves the game.
        simulation.state.gain_control(jewel, thief).unwrap();
        eliminate(&mut simulation, thief).unwrap();
        assert_eq!(
            simulation.state.object(jewel).unwrap().controller,
            GOLDFISH_PLAYER
        );
        assert_eq!(simulation.state.zone_of(rogue).unwrap(), Zone::Exile);
    }

    fn library_index(seat: usize, name: &str) -> u16 {
        OPPONENT_PROFILES[seat]
            .library
            .iter()
            .position(|card| card.name == name)
            .unwrap() as u16
    }

    #[test]
    fn opponent_main_phase_plays_a_land_then_casts_ramp() {
        let mut simulation = versus_game();
        let opponent = OPPONENTS[0];
        let dead = library_index(0, "Rhystic Study");
        versus_mut(&mut simulation).unwrap().hands[0] = vec![
            dead,
            library_index(0, "Forest"),
            library_index(0, "Sol Ring"),
        ];
        simulation.state.turn.active_player = opponent;
        simulation.state.turn.phase = Phase::PrecombatMain;
        simulation.state.turn.step = Step::Main;
        play_land(&mut simulation, opponent).unwrap();
        assert!(cast_next(&mut simulation, opponent).unwrap());
        assert!(!cast_next(&mut simulation, opponent).unwrap());
        assert_eq!(versus(&simulation).unwrap().hands[0], vec![dead]);
        let names: BTreeSet<String> = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| simulation.state.object(**card).unwrap().controller == opponent)
            .map(|card| simulation.definitions[card].name.clone())
            .collect();
        assert_eq!(
            names,
            ["Forest", "Sol Ring"]
                .into_iter()
                .map(String::from)
                .collect()
        );
        // Cleanup discards the dead card first.
        versus_mut(&mut simulation).unwrap().hands[0] = vec![library_index(0, "Forest"); 7]
            .into_iter()
            .chain([dead])
            .collect();
        cleanup(&mut simulation, opponent).unwrap();
        assert!(!versus(&simulation).unwrap().hands[0].contains(&dead));
    }

    #[test]
    fn fetchland_finds_a_supported_land_and_shuffles() {
        let mut simulation = versus_game();
        let opponent = OPPONENTS[2];
        versus_mut(&mut simulation).unwrap().hands[2] = vec![library_index(2, "Windswept Heath")];
        simulation.state.turn.active_player = opponent;
        simulation.state.turn.phase = Phase::PrecombatMain;
        simulation.state.turn.step = Step::Main;
        let library = simulation.opponent_libraries[2].order.len();
        play_land(&mut simulation, opponent).unwrap();
        let lands: Vec<String> = simulation
            .state
            .cards_in(Zone::Battlefield)
            .iter()
            .filter(|card| simulation.state.object(**card).unwrap().controller == opponent)
            .map(|card| simulation.definitions[card].name.clone())
            .collect();
        assert_eq!(lands.len(), 1);
        assert_ne!(lands[0], "Windswept Heath");
        assert_eq!(simulation.opponent_libraries[2].order.len(), library - 1);
        assert_eq!(simulation.state.player(opponent).unwrap().life, 39);
    }

    #[test]
    fn versus_games_are_deterministic_and_leave_the_passive_game_unchanged() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/reports/dumpster-dig.compile.json"
        );
        let deck: CompiledDeck = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let definitions = expand_deck(&deck).unwrap();
        let commander = resolve_commander_index(&deck, "Bello, Bard of the Brambles").unwrap();
        let mut opponent_casts = 0;
        for seed in 1..=12 {
            let (first, metrics) = simulate_mode(&definitions, commander, seed, 40, true).unwrap();
            let (second, _) = simulate_mode(&definitions, commander, seed, 40, true).unwrap();
            assert_eq!(first, second);
            assert_ne!(first.outcome, GoldfishOutcome::TurnLimit);
            opponent_casts += metrics
                .versus
                .get("opponent_spells_cast")
                .copied()
                .unwrap_or(0);
            let (passive, passive_metrics) =
                simulate_mode(&definitions, commander, seed, 40, false).unwrap();
            assert_eq!(
                passive,
                simulate(&definitions, commander, seed, 40).unwrap()
            );
            assert!(passive_metrics.versus.is_empty());
        }
        assert!(opponent_casts > 0);
    }
}
