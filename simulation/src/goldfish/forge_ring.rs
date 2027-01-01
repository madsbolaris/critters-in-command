//! Mystic Forge and The One Ring in the goldfish runtime (both exact card shapes,
//! `ir::is_mystic_forge_card`, `ir::is_the_one_ring_card`). Policies and their measurements:
//! `reports/research/bello/forge-ring.md`.
//!
//! # Mystic Forge
//!
//! - **Look at the top card any time** (`LookAtTopCardOfLibraryAnyTime`): while the goldfish
//!   controls a Mystic Forge on the battlefield with its abilities, the policy may read the top
//!   card of its library (`forge_top_card`). Nothing reads the top card otherwise.
//! - **Cast artifact and colorless spells from the top of the library**
//!   (`CastArtifactAndColorlessSpellsFromTopOfLibrary`, XMage `PlayFromTopOfLibraryEffect`):
//!   the top card joins the playable cards (`playable_cards`) when it passes
//!   `ir::is_mystic_forge_castable` (nonland, a mana cost, artifact or colorless). It is then
//!   cast through the ordinary cast paths (`cast_next_permanent`, `cast_coercive_portal`):
//!   costs paid with mana, sorcery timing (the goldfish's main phase, empty stack). Only the
//!   current top card is ever castable, and the permission ends when the Forge leaves or loses
//!   its abilities. Sequencing: among cards of equal cast priority (`cast_priority_order`), the
//!   top card goes first (casting it reveals the next card, which may be castable too, while a
//!   hand card keeps). Casting the top card before everything else measured slower.
//! - **`{T}, Pay 1 life: Exile the top card of your library`** (`activate_forge_exile`):
//!   only when the top card is dead (`top_card_is_dead`): a card the goldfish never plays
//!   (`is_never_played_card`), or a land while the hand already holds
//!   `DEAD_LAND_HAND_LANDS` lands to play. Exiling a live card is card disadvantage, so it is
//!   never done. The Forge must not be needed as an attacker (`attack_outvalues_tap_activation`:
//!   under Bello, Bard of the Brambles it is a 4/4 with a combat-damage draw on the goldfish's
//!   turns), and the goldfish keeps more than `LIFE_FLOOR` life after paying. It is tried in the
//!   goldfish's main phases (before lands and casts) and on the opponents' turns.
//!
//! # The One Ring
//!
//! - **`{T}: Put a burden counter on The One Ring, then draw a card for each burden counter`**
//!   (`activate_ring_draw`): the counter is added, then the goldfish draws as many cards as
//!   the Ring has burden counters on resolution. The burden upkeep trigger (one life lost per
//!   counter, life loss not damage) runs in `resolve_top_ability` and is counted in the
//!   metrics.
//! - Policy: the Ring draws at instant speed on the opponents' turns only
//!   (`opponent_turn_window`), whenever it is untapped there. On the goldfish's own turn an
//!   animated Ring attacks (4 damage and Bello's combat draw), and a Ring that is not a creature
//!   waits for the opponents' turns: a draw in the goldfish's own turn measured slower (a
//!   precombat draw taps a Ring that a Bello cast later would have animated, and cards drawn
//!   postcombat meet the goldfish's own cleanup discard first), as did drawing instead of
//!   attacking. The cost is modelled exactly: the draw is made only while the projected burden
//!   loss over `LIFE_HORIZON` upkeeps leaves more than `LIFE_FLOOR` life, and only while the
//!   library keeps `LIBRARY_RESERVE` cards plus one per goldfish nonland permanent (a bound on
//!   the next turn's combat draws) beyond the draw: a draw from an empty library loses the game.
//!   There is no hand-size cap: capping the draws measured slower despite cleanup discards.
//! - **Protection** ("when The One Ring enters, if you cast it"): unchanged (see
//!   `is_cast_only_ring` in the parent module).
//!
//! # Untap interactions
//!
//! Unwinding Clock untaps the goldfish's artifacts during each other player's untap step
//! (`GameState::perform_untap_step`). The opponent-turn window runs after each opponent's
//! untap step, so with a Clock the Ring draws and the Forge exiles once per opponent turn, and
//! both are untapped again for the goldfish's own turn. Without a Clock, a Ring or Forge left
//! untapped at the end of the goldfish's turn is used once, on the first opponent turn (the
//! timing within the opponents' turns changes nothing: passive opponents never act).
//! Voltaic Key never untaps the Ring or the Forge (its policy untaps only mana sources).

use super::*;

/// Life the goldfish keeps after a Forge exile or a projected Ring burden loss.
const LIFE_FLOOR: i32 = 10;
/// Upkeeps of burden loss projected for a Ring draw (the burden after the draw, each upkeep).
const LIFE_HORIZON: i32 = 3;
/// Library cards that must remain after a Ring draw, besides `combat_draw_bound`.
const LIBRARY_RESERVE: usize = 5;
/// Lands to play already in hand for a land on top of the library to count as dead.
const DEAD_LAND_HAND_LANDS: usize = 2;

const MYSTIC_FORGE: &str = "Mystic Forge";
const THE_ONE_RING: &str = "The One Ring";

pub(super) fn count(simulation: &mut Simulation, name: &'static str, amount: usize) {
    *simulation.metrics.forge_ring.entry(name).or_default() += amount;
}

/// The battlefield permanents controlled by the goldfish with their abilities, named `name`,
/// that satisfy `is_card` (the exact shape; the name is only a cheap prefilter), in battlefield
/// order.
fn controlled_with_abilities(
    simulation: &Simulation,
    name: &str,
    is_card: fn(&CardDefinition) -> bool,
) -> Result<Vec<CardInstanceId>> {
    let mut found = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let definition = &simulation.definitions[card];
        if definition.name != name {
            continue;
        }
        let object = simulation.state.object(*card)?;
        if object.controller == GOLDFISH_PLAYER && !object.abilities_removed && is_card(definition)
        {
            found.push(*card);
        }
    }
    Ok(found)
}

/// The top card of the goldfish's library when a Mystic Forge lets it look at it (the goldfish
/// controls a battlefield Mystic Forge with its abilities); `None` otherwise or when the library
/// is empty.
pub(super) fn forge_top_card(simulation: &Simulation) -> Result<Option<CardInstanceId>> {
    if controlled_with_abilities(simulation, MYSTIC_FORGE, crate::ir::is_mystic_forge_card)?
        .is_empty()
    {
        return Ok(None);
    }
    Ok(simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .last()
        .copied())
}

/// The top card of the library, if a Mystic Forge lets the goldfish cast it
/// (`ir::is_mystic_forge_castable`; timing and costs are checked by the cast paths).
pub(super) fn forge_castable_top(simulation: &Simulation) -> Result<Option<CardInstanceId>> {
    Ok(forge_top_card(simulation)?
        .filter(|card| crate::ir::is_mystic_forge_castable(&simulation.definitions[card])))
}

/// Record a cast from the top of the library (call before the card leaves the library).
pub(super) fn note_cast_origin(simulation: &mut Simulation, card: CardInstanceId) -> Result<()> {
    if simulation.state.zone_of(card)? == Zone::Library(GOLDFISH_PLAYER) {
        count(simulation, "forge-top-casts", 1);
    }
    Ok(())
}

/// A top card the goldfish would rather not draw: one it never plays, or a land while the hand
/// already holds `DEAD_LAND_HAND_LANDS` lands to play.
fn top_card_is_dead(simulation: &Simulation, card: CardInstanceId) -> bool {
    let definition = &simulation.definitions[&card];
    if is_never_played_card(definition) {
        return true;
    }
    is_playable_land(definition)
        && simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .iter()
            .filter(|card| is_playable_land(&simulation.definitions[card]))
            .count()
            >= DEAD_LAND_HAND_LANDS
}

/// Whether `source`'s `{T}` can be used now by the policy: untapped and able to tap, not
/// prohibited by name, and not worth more as an attacker this turn.
fn tap_ability_usable(simulation: &Simulation, source: CardInstanceId) -> Result<bool> {
    Ok(tap_symbol_available(simulation, source, GOLDFISH_PLAYER)?
        && !simulation
            .state
            .prohibited_activated_names
            .contains(&simulation.definitions[&source].name)
        && !attack_outvalues_tap_activation(simulation, source, &Cost::TapSource)?)
}

/// Mystic Forge's `{T}, Pay 1 life: Exile the top card of your library.` when the top card is
/// dead (`top_card_is_dead`). Returns whether it was activated.
pub(super) fn activate_forge_exile(simulation: &mut Simulation) -> Result<bool> {
    if simulation.outcome != GoldfishOutcome::TurnLimit || !simulation.ability_stack.is_empty() {
        return Ok(false);
    }
    let Some(top) = forge_top_card(simulation)? else {
        return Ok(false);
    };
    if !top_card_is_dead(simulation, top) {
        return Ok(false);
    }
    let player = simulation.state.player(GOLDFISH_PLAYER)?;
    if player.life_payments_prohibited || player.life - 1 <= LIFE_FLOOR {
        return Ok(false);
    }
    for forge in
        controlled_with_abilities(simulation, MYSTIC_FORGE, crate::ir::is_mystic_forge_card)?
    {
        if !tap_ability_usable(simulation, forge)? {
            continue;
        }
        if !tap_permanent(simulation, forge)? {
            bail!("usable Mystic Forge could not be tapped");
        }
        simulation.state.player_mut(GOLDFISH_PLAYER)?.life -= 1;
        // The ability resolves: the top card then (unchanged, nothing responds) is exiled.
        let top = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .last()
            .copied()
            .context("Mystic Forge exile lost its top card")?;
        if simulation.state.card(top)?.commander {
            bail!("Mystic Forge exiling the commander has no goldfish support");
        }
        simulation.state.move_card(top, Zone::Exile)?;
        count(simulation, "forge-exiles", 1);
        resolve_pending_abilities(simulation)?;
        return Ok(true);
    }
    Ok(false)
}

fn burden_counters(simulation: &Simulation, ring: CardInstanceId) -> Result<u32> {
    Ok(simulation
        .state
        .object(ring)?
        .counters
        .get(crate::ir::CounterType::Burden.game_counter_name())
        .copied()
        .unwrap_or_default())
}

/// An upper bound on the cards one goldfish turn's combat can draw: its nonland permanents
/// (under Bello, Bard of the Brambles each attacking creature draws on combat damage).
fn combat_draw_bound(simulation: &Simulation) -> Result<usize> {
    let mut bound = 0usize;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        if simulation.state.object(*card)?.controller == GOLDFISH_PLAYER
            && !simulation.definitions[card]
                .card_types
                .contains(&CardType::Land)
        {
            bound += 1;
        }
    }
    Ok(bound)
}

/// The One Ring's burden draw on an opponent's turn, when the policy allows it (module docs).
/// Returns whether it was activated.
pub(super) fn activate_ring_draw(simulation: &mut Simulation) -> Result<bool> {
    if simulation.outcome != GoldfishOutcome::TurnLimit
        || !simulation.ability_stack.is_empty()
        || simulation.state.turn.active_player == GOLDFISH_PLAYER
    {
        return Ok(false);
    }
    for ring in
        controlled_with_abilities(simulation, THE_ONE_RING, crate::ir::is_the_one_ring_card)?
    {
        if !tap_ability_usable(simulation, ring)? {
            continue;
        }
        let after = burden_counters(simulation, ring)?
            .checked_add(1)
            .context("burden counter overflow")?;
        let library = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .len();
        let reserve = LIBRARY_RESERVE + combat_draw_bound(simulation)?;
        let life = simulation.state.player(GOLDFISH_PLAYER)?.life;
        let projected_loss = i32::try_from(after)
            .ok()
            .and_then(|after| after.checked_mul(LIFE_HORIZON))
            .context("burden projection overflow")?;
        if (after as usize).saturating_add(reserve) > library || life - projected_loss <= LIFE_FLOOR
        {
            continue;
        }
        if !tap_permanent(simulation, ring)? {
            bail!("usable The One Ring could not be tapped");
        }
        // Resolution: the counter first, then one card per burden counter on the Ring.
        simulation.state.add_counter(
            ring,
            crate::ir::CounterType::Burden.game_counter_name(),
            1,
        )?;
        let draws =
            u8::try_from(burden_counters(simulation, ring)?).context("burden draw exceeds u8")?;
        let before = simulation.cards_drawn;
        draw_cards(simulation, draws)?;
        let drawn = simulation.cards_drawn - before;
        count(simulation, "ring-draw-activations", 1);
        count(simulation, "ring-cards-drawn", drawn);
        resolve_pending_abilities(simulation)?;
        return Ok(true);
    }
    Ok(false)
}

/// The goldfish's instant-speed actions on an opponent's turn (after that opponent's untap
/// step): Ring draws, then Forge exiles, each as long as the policy takes it. Every action taps
/// its source, so this terminates. In oracle mode the window is its own gate scope (like a main
/// phase, `oracle::begin_main_phase`).
pub(super) fn opponent_turn_window(simulation: &mut Simulation) -> Result<()> {
    oracle::begin_main_phase();
    loop {
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
        if gated(simulation, "ring-draw", activate_ring_draw)? {
            continue;
        }
        if gated(simulation, "forge-exile", activate_forge_exile)? {
            continue;
        }
        return Ok(());
    }
}
