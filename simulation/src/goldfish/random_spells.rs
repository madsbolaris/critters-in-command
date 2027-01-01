//! Goldfish policies for the random spells: Gamble, Reckless Handling, and Tibalt's Trickery.
//!
//! Research summary (Dec 21, 2026; sources in `simulation/reports/research/bello/random-spells.md`):
//!
//! - Gamble / Reckless Handling: the tutored card goes to hand *before* the random discard,
//!   with no window in between, so the tutored card itself is at risk. With `n` other cards in
//!   hand and additive card values, the expected gain over not casting is
//!   `(n·V(target) − ΣV(others)) / (n+1)`: cast iff the target is worth more than the average
//!   card it may displace (hand size cancels). An empty hand always discards the target.
//!   Community advice ("deploy expendable cards first", "small hand", "graveyard as a
//!   resource") reduces to the same rule: what matters is the value of what is still in hand.
//!   Bello's list has no graveyard recursion besides Trading Post (whose return activation the
//!   goldfish never uses), so a discarded card is valued as lost.
//! - Tibalt's Trickery: in real games a red counterspell for an opponent's key spell. The
//!   goldfish's opponents never cast anything, so its only use is countering the goldfish's
//!   own expendable spell to flip the next nonland card of the library for free (the banned
//!   Modern "Trickery" deck's line). With a dead fodder card and mana that would otherwise go
//!   unspent, the trade is two dead cards for a random free permanent.
//!
//! Every random outcome is drawn from its own stream (`RngStream::RandomDiscard`,
//! `RngStream::RandomNumber`, keyed bottom orders on `RngStream::BottomOrder`), so the result
//! is a pure function of the seed and the decisions.

use anyhow::{Context, Result, bail};

use super::{
    CardInstanceId, CardType, Effect, GOLDFISH_PLAYER, GoldfishOutcome, MoveOptions, Phase,
    Simulation, Step, Zone, ZonePosition, battlefield_objects, check_player_defeat,
    could_still_attack, execute_mana_ability, goldfish_object_matches, is_castable_card,
    is_free_castable_permanent, is_never_played_card, is_playable_land, is_policy_cast_spell,
    mana_value, pay_cost, pay_mana_activation_cost, plan_spell_mana_sources, playable_cards,
    queue_entry_triggers, record_spell_cast, resolve_colorless_cast_triggers,
    resolve_pending_abilities,
};
use crate::game::{EntryChoice, LibrarySearchChoice, RngStream};
use crate::ir::{CardDefinition, ManaSymbol};

/// Value of a playable land in hand, in the mana-value units the rest of the policy ranks cards
/// by (tutors take the highest mana value, casts go highest mana value first): a land drop is
/// worth about a two-mana land-search sorcery (Rampant Growth, Farseek, Nature's Lore put one
/// land onto the battlefield for two mana).
const LAND_VALUE: u32 = 2;
/// Lands in hand that still have value: the next two turns' land drops. Later lands are
/// surplus (the median game ends on turn 9 and a land drop is made on ~all early turns).
const LANDS_WANTED: usize = 2;

/// Gamble or Reckless Handling: the random-discard tutors.
pub(super) fn is_random_tutor_card(card: &CardDefinition) -> bool {
    crate::ir::is_gamble_card(card) || crate::ir::is_reckless_handling_card(card)
}

/// The value of a set of hand cards (`LAND_VALUE`, `LANDS_WANTED`): nonland cards the goldfish
/// may still cast are worth their mana value, never-played cards nothing, and the first
/// `LANDS_WANTED` playable lands `LAND_VALUE` each.
fn hand_value(simulation: &Simulation, cards: &[CardInstanceId]) -> Result<u32> {
    let mut total = 0u32;
    let mut lands = 0usize;
    for card in cards {
        let definition = &simulation.definitions[card];
        if is_playable_land(definition) {
            lands += 1;
        } else if !is_never_played_card(definition) {
            total += mana_value(&definition.mana_cost)?;
        }
    }
    let lands = u32::try_from(lands.min(LANDS_WANTED)).context("land count")?;
    Ok(total + LAND_VALUE * lands)
}

/// Expected hand-value gain of tutoring `target` into `hand` and then discarding one card of
/// the result uniformly at random, times the number of outcomes (`hand.len() + 1`): exact
/// enumeration over the actual hand. Positive iff casting beats not casting.
fn tutor_gain_scaled(
    simulation: &Simulation,
    hand: &[CardInstanceId],
    target: CardInstanceId,
) -> Result<i64> {
    let mut after: Vec<CardInstanceId> = hand.to_vec();
    after.push(target);
    let before = i64::from(hand_value(simulation, hand)?);
    let outcomes = i64::try_from(after.len()).context("hand size")?;
    let mut total = 0i64;
    for index in 0..after.len() {
        let mut kept = after.clone();
        kept.remove(index);
        total += i64::from(hand_value(simulation, &kept)?);
    }
    Ok(total - outcomes * before)
}

/// Whether a library card could be cast right now from the hand with the untapped sources.
fn castable_now(simulation: &Simulation, card: CardInstanceId) -> Result<bool> {
    let definition = &simulation.definitions[&card];
    if !is_castable_card(definition) {
        return Ok(false);
    }
    let cost = simulation.state.casting_cost(
        card,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        &crate::game::CostReductionChoice::Maximum,
    )?;
    Ok(
        plan_spell_mana_sources(simulation, card, &cost.symbols, cost.additional_generic)?
            .is_some(),
    )
}

/// The tutor's pick (after its cost is paid, with the tutor on the stack): among library cards
/// matching `filter` that are worth anything in hand, the greatest expected gain
/// (`tutor_gain_scaled`); a card castable with the mana still available wins ties, then the
/// lowest instance id. `None` if no pick has a positive gain.
fn choose_random_tutor_target(
    simulation: &Simulation,
    filter: &crate::ir::SearchLibraryFilter,
) -> Result<Option<(CardInstanceId, i64)>> {
    let hand = simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .to_vec();
    let mut best: Option<(i64, CardInstanceId)> = None;
    let mut seen = std::collections::BTreeSet::new();
    for card in simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)) {
        let definition = &simulation.definitions[card];
        if !filter.matches(definition)
            || is_never_played_card(definition)
            || !seen.insert(definition.name.clone())
        {
            continue;
        }
        let gain = tutor_gain_scaled(simulation, &hand, *card)?;
        if gain <= 0 {
            continue;
        }
        if !castable_now(simulation, *card)? {
            continue;
        }
        if best.is_none_or(|(best_gain, best_card)| {
            gain > best_gain || (gain == best_gain && *card < best_card)
        }) {
            best = Some((gain, *card));
        }
    }
    Ok(best.map(|(gain, card)| (card, gain)))
}

/// Demonic Tutor's pick when Etali casts it for free (the tutor is on the stack; nothing is
/// discarded): among library cards worth anything in hand (`hand_value` of the hand plus the
/// card, over the hand alone), a card castable now with the mana still available first, then
/// the greatest gain, then the lowest instance id. `None` if no card adds value; any card must
/// still be taken if the library has one (an unqualified search cannot fail to find), so the
/// caller then takes the lowest instance id.
pub(super) fn choose_free_tutor_target(simulation: &Simulation) -> Result<Option<CardInstanceId>> {
    let hand = simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .to_vec();
    let before = hand_value(simulation, &hand)?;
    let mut best: Option<((bool, u32), CardInstanceId)> = None;
    let mut seen = std::collections::BTreeSet::new();
    for card in simulation.state.cards_in(Zone::Library(GOLDFISH_PLAYER)) {
        let definition = &simulation.definitions[card];
        if is_never_played_card(definition) || !seen.insert(definition.name.clone()) {
            continue;
        }
        let mut after = hand.clone();
        after.push(*card);
        let gain = hand_value(simulation, &after)?.saturating_sub(before);
        if gain == 0 {
            continue;
        }
        let key = (castable_now(simulation, *card)?, gain);
        if best.is_none_or(|(best_key, best_card)| {
            key > best_key || (key == best_key && *card < best_card)
        }) {
            best = Some((key, *card));
        }
    }
    Ok(best.map(|(_, card)| card))
}

/// Resolve a Demonic Tutor the goldfish cast for free (Etali): search for
/// `choose_free_tutor_target` (or, if no card adds value, the lowest instance id; nothing
/// only from an empty library), put it into the hand, shuffle, and move the tutor to its
/// owner's graveyard.
pub(super) fn resolve_free_tutor(simulation: &mut Simulation, card: CardInstanceId) -> Result<()> {
    let definition = simulation.definitions[&card].clone();
    let [search @ Effect::SearchLibraryPutInHand { .. }] =
        definition.abilities[0].effects.as_slice()
    else {
        bail!("free tutor has an unexpected shape");
    };
    let selected = match choose_free_tutor_target(simulation)? {
        Some(target) => Some(target),
        None => simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .iter()
            .copied()
            .min(),
    };
    let candidates = simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .to_vec();
    let selected = super::oracle_tutor_pick(
        &mut simulation.state,
        &simulation.definitions,
        selected,
        &candidates,
    )?;
    let choice = match selected {
        Some(target) => LibrarySearchChoice::Select(vec![target]),
        None => LibrarySearchChoice::Decline,
    };
    simulation.state.search_library_put_in_hand(
        GOLDFISH_PLAYER,
        search,
        &simulation.definitions,
        choice,
    )?;
    super::etali_saga::count(simulation, "etali_free_tutors");
    let owner = simulation.state.card(card)?.owner;
    simulation.state.move_card(card, Zone::Graveyard(owner))?;
    simulation.state.validate_invariants()?;
    Ok(())
}

/// Sorcery-timing check shared by both policies.
fn own_main_phase_with_empty_stack(simulation: &Simulation) -> bool {
    simulation.state.turn.active_player == GOLDFISH_PLAYER
        && matches!(
            simulation.state.turn.phase,
            Phase::PrecombatMain | Phase::PostcombatMain
        )
        && simulation.state.turn.step == Step::Main
        && simulation.ability_stack.is_empty()
        && simulation.outcome == GoldfishOutcome::TurnLimit
}

/// How paying for a spell went (`pay_spell`).
enum Payment {
    Paid,
    /// The payment itself ended the game (a life payment or damage); the state is final.
    GameEnded,
    /// Not payable, or (before combat) the payment would tap a creature that could attack.
    Declined,
}

/// Pay the casting costs of `cards`, cast in this order, on `next` and record each cast. The
/// costs are planned and paid together (mana abilities, then the combined cost), so the first
/// spell's payment never spends a colour a later one needs: a legal choice of which mana pays
/// the first spell.
fn pay_spells(next: &mut Simulation, cards: &[CardInstanceId]) -> Result<Payment> {
    let mut costs = Vec::new();
    let mut symbols = Vec::new();
    let mut additional = 0u32;
    for card in cards {
        let cost = next.state.casting_cost(
            *card,
            GOLDFISH_PLAYER,
            &next.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?;
        if cost.symbols.contains(&ManaSymbol::X) {
            return Ok(Payment::Declined);
        }
        symbols.extend(cost.symbols.iter().cloned());
        additional += cost.additional_generic;
        costs.push(cost);
    }
    let Some(&first) = cards.first() else {
        bail!("no spell to pay for");
    };
    let Some(plan) = plan_spell_mana_sources(next, first, &symbols, additional)? else {
        return Ok(Payment::Declined);
    };
    for (mana_source, _) in &plan {
        if could_still_attack(next, *mana_source)? {
            return Ok(Payment::Declined);
        }
    }
    for (mana_source, mana_ability) in plan {
        if !pay_mana_activation_cost(next, mana_source, &mana_ability.cost)? {
            bail!("validated spell mana plan became unpayable");
        }
        execute_mana_ability(next, mana_source, &mana_ability, Some(&symbols))?;
        check_player_defeat(next, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(next)?;
        if next.outcome != GoldfishOutcome::TurnLimit {
            return Ok(Payment::GameEnded);
        }
    }
    pay_cost(&mut next.state, &symbols, additional, false)?;
    for cost in costs {
        record_spell_cast(next, &cost.symbols, cost.additional_generic)?;
    }
    Ok(Payment::Paid)
}

/// Goldfish policy for Gamble and Reckless Handling (`is_random_tutor_card`), tried in a main
/// phase of its own turn once nothing castable is left (`cast_next_permanent`), so the cards
/// the turn deploys anyway are out of the hand before the random discard. The cost is paid on
/// a copy; the tutor picks `choose_random_tutor_target` and the spell is cast only if that
/// pick's expected gain over the actual hand is positive (or, for Reckless Handling with an
/// otherwise empty hand, if the certain artifact discard's damage defeats an opponent).
///
/// Resolution, in XMage's order: search (the library is shuffled), then, if the hand is not
/// empty, discard one card chosen by a keyed pick on `RngStream::RandomDiscard`; Reckless
/// Handling deals its damage to each opponent if that card is an artifact. Returns whether a
/// spell was cast.
pub(super) fn cast_random_tutor(simulation: &mut Simulation) -> Result<bool> {
    if !own_main_phase_with_empty_stack(simulation) {
        return Ok(false);
    }
    let candidates: Vec<CardInstanceId> = playable_cards(simulation)?
        .into_iter()
        .filter(|card| is_random_tutor_card(&simulation.definitions[card]))
        .collect();
    for card in candidates {
        let definition = simulation.definitions[&card].clone();
        let [
            search @ Effect::SearchLibraryPutInHand { filter, .. },
            discard,
        ] = definition.abilities[0].effects.as_slice()
        else {
            bail!("random tutor has an unexpected shape");
        };
        let damage = match discard {
            Effect::DiscardAtRandomIfArtifactDamageEachOpponent { amount } => Some(*amount),
            Effect::DiscardAtRandom => None,
            _ => bail!("random tutor has an unexpected discard"),
        };
        let mut next = simulation.clone();
        match pay_spells(&mut next, &[card])? {
            Payment::Declined => continue,
            Payment::GameEnded => {
                next.state.validate_invariants()?;
                *simulation = next;
                return Ok(true);
            }
            Payment::Paid => {}
        }
        next.state.move_card(card, Zone::Stack)?;
        next.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
        let pick = choose_random_tutor_target(&next, filter)?;
        let hand_empty = next.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).is_empty();
        let burn_kills = damage.is_some_and(|amount| {
            hand_empty
                && next.living_opponents.iter().any(|opponent| {
                    next.state
                        .player(*opponent)
                        .is_ok_and(|player| player.life <= i32::from(amount))
                })
        });
        let selected = match pick {
            Some((target, _)) => Some(target),
            None if burn_kills => next
                .state
                .cards_in(Zone::Library(GOLDFISH_PLAYER))
                .iter()
                .copied()
                .filter(|library_card| filter.matches(&next.definitions[library_card]))
                .min(),
            None => continue,
        };
        let candidates: Vec<CardInstanceId> = next
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .iter()
            .copied()
            .filter(|library_card| filter.matches(&next.definitions[library_card]))
            .collect();
        // A lethal burn pick (no castable target) stands; otherwise the policy preference.
        let selected = if pick.is_none() {
            super::oracle_tutor_pick_exact(
                &mut next.state,
                &next.definitions,
                selected,
                &candidates,
            )?
        } else {
            super::oracle_tutor_pick(&mut next.state, &next.definitions, selected, &candidates)?
        };
        let result = next.state.search_library_put_in_hand(
            GOLDFISH_PLAYER,
            search,
            &next.definitions,
            LibrarySearchChoice::Select(selected.into_iter().collect()),
        )?;
        next.metrics.random_tutor_casts += 1;
        let hand = next.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)).to_vec();
        if let Some(discarded) = next.state.rng.choose_keyed(RngStream::RandomDiscard, &hand) {
            if result.selected.contains(&discarded) {
                next.metrics.random_tutor_target_discarded += 1;
            }
            let is_commander = next.state.card(discarded)?.commander;
            next.state.move_card_with(
                discarded,
                Zone::Graveyard(GOLDFISH_PLAYER),
                MoveOptions {
                    position: ZonePosition::Top,
                    commander_replacement: is_commander,
                },
            )?;
            let artifact = next.definitions[&discarded]
                .card_types
                .contains(&CardType::Artifact);
            if let (Some(amount), true) = (damage, artifact) {
                next.metrics.reckless_damage_triggers += 1;
                let opponents: Vec<_> = next.living_opponents.iter().copied().collect();
                for opponent in opponents {
                    let player = next.state.player_mut(opponent)?;
                    player.life = player
                        .life
                        .checked_sub(i32::from(amount))
                        .context("life total underflow")?;
                    check_player_defeat(&mut next, opponent)?;
                }
                if next.living_opponents.is_empty() {
                    next.outcome = GoldfishOutcome::OpponentsDefeated;
                }
            }
        }
        let owner = next.state.card(card)?.owner;
        next.state.move_card(card, Zone::Graveyard(owner))?;
        next.state.validate_invariants()?;
        *simulation = next;
        return Ok(true);
    }
    Ok(false)
}

/// Whether every target of `card`'s spell (or, for a modal spell, of at least one mode) can be
/// chosen among battlefield permanents, so the card can legally be cast; stack targets never
/// count (the goldfish's stack is empty when the policy runs). Permanent spells have no spell
/// targets.
fn targets_choosable(simulation: &Simulation, card: &CardDefinition) -> Result<bool> {
    let battlefield = simulation.state.cards_in(Zone::Battlefield).to_vec();
    let spec_ok = |spec: &crate::ir::TargetSpec| -> Result<bool> {
        if spec.minimum == 0 {
            return Ok(true);
        }
        if spec.zones != [crate::ir::Zone::Battlefield] {
            return Ok(false);
        }
        let mut count = 0usize;
        for permanent in &battlefield {
            if goldfish_object_matches(simulation, *permanent, &spec.filter)? {
                count += 1;
            }
        }
        Ok(count >= spec.minimum)
    };
    for ability in &card.abilities {
        if ability.kind != crate::ir::AbilityKind::Spell {
            continue;
        }
        for spec in &ability.targets {
            if !spec_ok(spec)? {
                return Ok(false);
            }
        }
        for effect in &ability.effects {
            if let Effect::Modal { modes } = effect {
                let mut any = false;
                for mode in modes {
                    let mut all = true;
                    for spec in &mode.targets {
                        all &= spec_ok(spec)?;
                    }
                    any |= all;
                }
                if !any {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

/// A card Tibalt's Trickery may counter as fodder: a nonland, never-played card the goldfish
/// will not otherwise cast (worth nothing in a goldfish game), with a plain mana cost (no
/// `{X}`), no split second (it could not be responded to), and choosable targets.
fn is_trickery_fodder(simulation: &Simulation, card: CardInstanceId) -> Result<bool> {
    let definition = &simulation.definitions[&card];
    if definition.card_types.contains(&CardType::Land)
        || !is_never_played_card(definition)
        || is_policy_cast_spell(definition)
        || simulation.state.card(card)?.commander
        || definition.mana_cost.is_empty()
        || definition.mana_cost.contains(&ManaSymbol::X)
        || definition
            .abilities
            .iter()
            .any(|ability| ability.effects.contains(&Effect::SplitSecond))
    {
        return Ok(false);
    }
    targets_choosable(simulation, definition)
}

/// Goldfish policy for Tibalt's Trickery (`ir::is_tibalts_trickery_card`), tried once nothing
/// else (casts, last-resort spells, activations) uses the turn's mana: cast the cheapest
/// fodder card (`is_trickery_fodder`), then counter it with Trickery. Resolution, in XMage's
/// order (`TibaltsTrickeryEffect`): the fodder goes to the graveyard; 1, 2, or 3 (one draw of
/// `RngStream::RandomNumber`) cards are milled; cards are exiled from the top until a nonland
/// card with a name different from the fodder's; that card is cast without paying its mana
/// cost if it is a free-castable permanent (`is_free_castable_permanent`), otherwise declined;
/// the cards still exiled go to the bottom in a keyed random order (`RngStream::BottomOrder`).
/// As in `resolve_discover`, the exile step is implicit (the cards wait in the library).
///
/// Before combat neither payment may tap a creature that could still attack. Returns whether
/// Trickery was cast.
pub(super) fn cast_trickery_flip(simulation: &mut Simulation) -> Result<bool> {
    if !own_main_phase_with_empty_stack(simulation) {
        return Ok(false);
    }
    let playable = playable_cards(simulation)?;
    let Some(trickery) = playable
        .iter()
        .copied()
        .find(|card| crate::ir::is_tibalts_trickery_card(&simulation.definitions[card]))
    else {
        return Ok(false);
    };
    let mut fodder = Vec::new();
    for card in &playable {
        if *card != trickery && is_trickery_fodder(simulation, *card)? {
            let value = mana_value(&simulation.definitions[card].mana_cost)?;
            fodder.push((value, *card));
        }
    }
    fodder.sort_unstable();
    for (_, victim) in fodder {
        let mut next = simulation.clone();
        match pay_spells(&mut next, &[victim, trickery])? {
            Payment::Declined => continue,
            Payment::GameEnded => {
                next.state.validate_invariants()?;
                *simulation = next;
                return Ok(true);
            }
            Payment::Paid => {}
        }
        next.state.move_card(victim, Zone::Stack)?;
        next.state.object_mut(victim)?.controller = GOLDFISH_PLAYER;
        resolve_colorless_cast_triggers(&mut next, victim)?;
        next.state.move_card(trickery, Zone::Stack)?;
        next.state.object_mut(trickery)?.controller = GOLDFISH_PLAYER;
        resolve_trickery(&mut next, trickery, victim)?;
        next.state.validate_invariants()?;
        *simulation = next;
        return Ok(true);
    }
    Ok(false)
}

/// Resolve Tibalt's Trickery countering `victim` (see `cast_trickery_flip`).
fn resolve_trickery(
    simulation: &mut Simulation,
    trickery: CardInstanceId,
    victim: CardInstanceId,
) -> Result<()> {
    simulation.metrics.trickery_flips += 1;
    let victim_owner = simulation.state.card(victim)?.owner;
    simulation
        .state
        .move_card(victim, Zone::Graveyard(victim_owner))?;
    let victim_name = simulation.definitions[&victim].name.clone();
    let mill = 1 + simulation
        .state
        .rng
        .choose_index_in(RngStream::RandomNumber, 3)?;
    for _ in 0..mill {
        let Some(top) = simulation
            .state
            .cards_in(Zone::Library(GOLDFISH_PLAYER))
            .last()
            .copied()
        else {
            break;
        };
        if simulation.state.card(top)?.commander {
            bail!("a commander in the library has no goldfish Trickery support");
        }
        simulation
            .state
            .move_card(top, Zone::Graveyard(GOLDFISH_PLAYER))?;
    }
    let library: Vec<CardInstanceId> = simulation
        .state
        .cards_in(Zone::Library(GOLDFISH_PLAYER))
        .iter()
        .rev()
        .copied()
        .collect();
    let mut exiled = Vec::new();
    let mut hit = None;
    for card in library {
        if simulation.state.card(card)?.commander {
            bail!("a commander in the library has no goldfish Trickery support");
        }
        let definition = &simulation.definitions[&card];
        exiled.push(card);
        if !definition.card_types.contains(&CardType::Land) && definition.name != victim_name {
            hit = Some(card);
            break;
        }
    }
    let cast = hit.filter(|card| is_free_castable_permanent(&simulation.definitions[card]));
    if let Some(card) = cast {
        exiled.retain(|exiled_card| *exiled_card != card);
        simulation.state.move_card(card, Zone::Stack)?;
        simulation.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
        resolve_colorless_cast_triggers(simulation, card)?;
        simulation.metrics.trickery_free_casts += 1;
    }
    simulation
        .state
        .rng
        .shuffle_keyed(RngStream::BottomOrder, &mut exiled);
    for card in exiled {
        simulation
            .state
            .move_within_library_to_bottom(GOLDFISH_PLAYER, card)?;
    }
    let owner = simulation.state.card(trickery)?.owner;
    simulation
        .state
        .move_card(trickery, Zone::Graveyard(owner))?;
    if let Some(card) = cast {
        let before = battlefield_objects(simulation)?;
        simulation.state.enter_battlefield(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            EntryChoice::FirstLegal,
            false,
        )?;
        simulation.permanents_cast += 1;
        simulation.resolving_cast = Some(card);
        queue_entry_triggers(simulation, &before)?;
        simulation.resolving_cast = None;
        resolve_pending_abilities(simulation)?;
    }
    Ok(())
}
