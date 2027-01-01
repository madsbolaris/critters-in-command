//! Planeswalkers in the goldfish runtime (exact card shapes, `ir::is_planeswalker_card`; today
//! Sarkhan Unbroken). The goldfish's own decks contain none: a planeswalker reaches the
//! goldfish only as an Etali, Primal Conqueror hit cast for free from an opponent's library,
//! so it is controlled (not owned) by the goldfish.
//!
//! # Rules
//!
//! - **Loyalty (CR 306.5b).** It enters with its printed loyalty as loyalty counters (the entry
//!   replacement `EntryReplacement::WithCounters { counter: Loyalty }`, applied by the shared
//!   entry path).
//! - **Loyalty abilities (CR 606).** Activated only by its controller, at sorcery speed (the
//!   goldfish's own main phase with an empty stack), at most one per planeswalker per turn
//!   (`ObjectState::loyalty_activated_turn`; a planeswalker that changes zones is a new object).
//!   The cost is paid first: +N puts N loyalty counters, -N removes N and can't be paid with
//!   fewer. The Immortal Sun forbids activating them while it is on the battlefield with its
//!   abilities.
//! - **0 loyalty (CR 704.5i).** A planeswalker whose cost removed its last loyalty counter is
//!   put into its owner's graveyard before its ability resolves; the ability still resolves.
//! - **Damage and attacks.** Damage to a planeswalker removes loyalty and creatures can attack
//!   it (the rules engine models both, `engine::GameState::damage_planeswalker` and
//!   `deal_unblocked_combat_damage_to_planeswalker`); in a goldfish game nothing ever damages
//!   or attacks the goldfish's planeswalkers (passive opponents), so the runtime has no such
//!   path.
//!
//! # Sarkhan Unbroken's abilities
//!
//! - +1: draw a card (an empty library ends the game, as every draw), then add one mana of any
//!   color: the color the goldfish's hand (and commander in the command zone) demands most
//!   (`color_demand`; ties in `COLOR_ORDER`, green first). The mana stays in the pool for the
//!   rest of the phase.
//! - -2: create a 4/4 red Dragon creature token with flying.
//! - -8: search for every Dragon card in the library (all of them: putting permanents onto the
//!   battlefield for free is never worse), put them onto the battlefield, then shuffle.
//!
//! # Policy: which ability (the predictor)
//!
//! Each main phase, before lands and casts (so the +1's mana can pay for this phase's spells),
//! every planeswalker the goldfish controls that may activate a loyalty ability builds one
//! outcome per payable ability, by running that activation in full on a clone of the game,
//! plus the status quo (no activation) first. The opponent predictor's position score for the
//! goldfish (`opponent::choose_option`, the value function of `reports/archive/legacy-shortcuts.md`
//! P1-P2) picks the outcome; a tie keeps the earlier option. So the -2's Dragon (4 damage on
//! the next turn) beats the +1's card (3), but not when the -2 would leave 0 loyalty and lose
//! the planeswalker's own value (its mana value, like every noncreature permanent); the +1's
//! mana and the loyalty count itself are not valued (named approximations).

use super::*;

pub(super) fn count(simulation: &mut Simulation, name: &'static str) {
    *simulation.metrics.etali_saga.entry(name).or_default() += 1;
}

fn loyalty(simulation: &Simulation, card: CardInstanceId) -> Result<u32> {
    Ok(simulation
        .state
        .object(card)?
        .counters
        .get(crate::ir::CounterType::Loyalty.game_counter_name())
        .copied()
        .unwrap_or_default())
}

/// Whether a battlefield permanent with intact abilities forbids loyalty abilities (The
/// Immortal Sun).
fn loyalty_abilities_forbidden(simulation: &Simulation) -> Result<bool> {
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.abilities_removed {
            continue;
        }
        if simulation.definitions[card]
            .abilities
            .iter()
            .any(|ability| {
                ability.kind == AbilityKind::Static
                    && ability.effects == [Effect::PlayersCantActivateLoyaltyAbilities]
            })
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The loyalty abilities of `card` the goldfish may activate now (module docs): indexes of
/// abilities whose loyalty cost is payable.
fn activatable(simulation: &Simulation, card: CardInstanceId) -> Result<Vec<usize>> {
    let definition = &simulation.definitions[&card];
    let object = simulation.state.object(card)?;
    if !crate::ir::is_planeswalker_card(definition)
        || object.controller != GOLDFISH_PLAYER
        || object.abilities_removed
        || object.loyalty_activated_turn == Some(simulation.state.turn.number)
    {
        return Ok(vec![]);
    }
    let current = loyalty(simulation, card)?;
    Ok(definition
        .abilities
        .iter()
        .enumerate()
        .filter_map(|(index, ability)| match ability.cost {
            Cost::Loyalty(amount) if amount >= 0 || current >= u32::from(amount.unsigned_abs()) => {
                Some(index)
            }
            _ => None,
        })
        .collect())
}

/// The color the +1's "one mana of any color" adds (module docs).
fn chosen_color(simulation: &Simulation) -> Result<Mana> {
    let demand = color_demand(simulation)?;
    let mut best = 0;
    for index in 1..demand.len() {
        if demand[index] > demand[best] {
            best = index;
        }
    }
    Ok(match COLOR_ORDER[best] {
        crate::ir::Color::White => Mana::White,
        crate::ir::Color::Blue => Mana::Blue,
        crate::ir::Color::Black => Mana::Black,
        crate::ir::Color::Red => Mana::Red,
        crate::ir::Color::Green => Mana::Green,
    })
}

/// Activate loyalty ability `index` of the goldfish's planeswalker `card` and resolve it fully
/// (module docs). Callers checked `activatable`.
fn activate_loyalty(simulation: &mut Simulation, card: CardInstanceId, index: usize) -> Result<()> {
    let definition = simulation.definitions[&card].clone();
    let ability = &definition.abilities[index];
    let Cost::Loyalty(amount) = ability.cost else {
        bail!("not a loyalty ability");
    };
    // Pay the cost (CR 606.4) and record the activation (CR 606.3).
    let current = loyalty(simulation, card)?;
    let remaining = if amount >= 0 {
        current + u32::from(amount.unsigned_abs())
    } else {
        current
            .checked_sub(u32::from(amount.unsigned_abs()))
            .context("loyalty cost not payable")?
    };
    let turn = simulation.state.turn.number;
    let object = simulation.state.object_mut(card)?;
    let name = crate::ir::CounterType::Loyalty.game_counter_name();
    if remaining == 0 {
        object.counters.remove(name);
    } else {
        object.counters.insert(name.to_owned(), remaining);
    }
    object.loyalty_activated_turn = Some(turn);
    count(
        simulation,
        match amount {
            1 => "planeswalker_plus_one",
            -2 => "planeswalker_minus_two",
            -8 => "planeswalker_minus_eight",
            _ => "planeswalker_other",
        },
    );
    // 0 loyalty: put into its owner's graveyard before the ability resolves (CR 704.5i).
    if remaining == 0 {
        let owner = simulation.state.card(card)?.owner;
        simulation.state.move_card(card, Zone::Graveyard(owner))?;
        count(simulation, "planeswalker_died");
    }
    let depth = simulation.ability_stack.len();
    for effect in &ability.effects {
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
        match effect {
            Effect::DrawCards { amount } => draw_cards(simulation, *amount)?,
            Effect::AddManaAnyColor { amount } => {
                let color = chosen_color(simulation)?;
                simulation
                    .state
                    .player_mut(GOLDFISH_PLAYER)?
                    .add_mana(color, u32::from(*amount))?;
            }
            Effect::CreateToken { token, amount } => {
                let before = battlefield_objects(simulation)?;
                for _ in 0..*amount {
                    let created = simulation
                        .state
                        .create_token(token.name.clone(), GOLDFISH_PLAYER)?;
                    Arc::make_mut(&mut simulation.definitions)
                        .insert(created, token.card_definition());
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
            }
            Effect::SearchLibraryPut { .. } => {
                let before = battlefield_objects(simulation)?;
                let result = simulation.state.resolve_library_search_with_entry_choice(
                    GOLDFISH_PLAYER,
                    effect,
                    &simulation.definitions,
                    LibrarySearchChoice::FirstLegal,
                    EntryChoice::ConserveLife,
                )?;
                for _ in &result.selected {
                    count(simulation, "planeswalker_dragons_put");
                }
                queue_entry_triggers(simulation, &before)?;
            }
            _ => bail!("unsupported loyalty ability effect reached runtime: {effect:?}"),
        }
    }
    while simulation.ability_stack.len() > depth {
        resolve_top_ability(simulation, LibrarySearchChoice::FirstLegal, false)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            break;
        }
    }
    simulation.state.validate_invariants()?;
    Ok(())
}

/// The planeswalker policy (`main_phase`, gated "planeswalker"; module docs): activate one
/// loyalty ability of one goldfish planeswalker if the predictor prefers it to not
/// activating. Each activation uses up that planeswalker's activation for the turn, so the
/// main-phase loop terminates.
pub(super) fn activate_planeswalkers(simulation: &mut Simulation) -> Result<bool> {
    if simulation.state.turn.active_player != GOLDFISH_PLAYER
        || !matches!(
            simulation.state.turn.phase,
            Phase::PrecombatMain | Phase::PostcombatMain
        )
        || !simulation.ability_stack.is_empty()
        || simulation.living_opponents.is_empty()
    {
        return Ok(false);
    }
    let walkers: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Battlefield)
        .iter()
        .copied()
        .filter(|card| crate::ir::is_planeswalker_card(&simulation.definitions[card]))
        .collect();
    if walkers.is_empty() || loyalty_abilities_forbidden(simulation)? {
        return Ok(false);
    }
    for card in walkers {
        let options = activatable(simulation, card)?;
        if options.is_empty() {
            continue;
        }
        let mut outcomes = vec![simulation.clone()];
        for index in &options {
            let mut next = simulation.clone();
            activate_loyalty(&mut next, card, *index)?;
            outcomes.push(next);
        }
        let best = opponent::choose_option(&outcomes, GOLDFISH_PLAYER)?;
        if best == 0 {
            continue;
        }
        *simulation = outcomes.swap_remove(best);
        return Ok(true);
    }
    Ok(false)
}
