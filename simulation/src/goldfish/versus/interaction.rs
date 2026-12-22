//! Versus stage 1b: the goldfish casts its interaction cards against the opponent agents.
//!
//! In the passive goldfish these cards are held (`is_held_removal_instant`,
//! `is_held_alt_cost_modal_card`, `is_held_land_trigger_overload_card`, `is_held_x_sorcery`):
//! with no opposing permanents every legal target is the goldfish's own. In versus mode the
//! opponents control permanents and play lands, so `cast_interaction` casts them, reached only
//! when `Simulation::versus` is set (the passive benchmark never calls it: same result hash).
//!
//! ## When
//!
//! Once per main phase of the goldfish's own turn, at the end of the main-phase loop (when no
//! other policy acts any more: only leftover mana remains), before Tibalt's Trickery's
//! self-flip. Each cast moves the card from hand to the graveyard (Burgeoning: to the
//! battlefield) and the loop restarts, so this terminates. **I1 (timing):** the instants are
//! cast at sorcery speed in the goldfish's own main phase, never on an opponent's turn or in
//! response (legal; there is no stack or priority model yet, shortcut #19). Force of Vigor's
//! alternative cost (exile a green card, only on another player's turn) is therefore never
//! used; it is hard cast for {2}{G}{G}.
//!
//! ## Which card, mode, and targets (predictor targeting)
//!
//! Every option is applied to a clone of the game through the same resolution code the real
//! cast uses (`resolve`), and scored with the goldfish's predicted position
//! (`goldfish_score`: three times its `opponent::player_value` minus the sum of the opponents'
//! values, a dead opponent worth 0; a won game is best, a lost game worst). In the precombat
//! main phase each outcome (and the status quo) is first run through the goldfish's real
//! combat on the clone (`combat_phase`, the opponents' blocks predicted as in the game), so a
//! removed blocker or a creature that can't block is valued by the damage and the combat draws
//! it lets through. The best option is cast only if it scores strictly above not casting,
//! which keeps the card in hand (`CARD_WEIGHT`). Payments follow the other policy spells: the
//! card's cost must be payable (`plan_spell_mana_sources`) without tapping a creature that
//! could still attack.
//!
//! Options (targets are permanents a living opponent controls; a target with protection from
//! the spell's color is not legal; the goldfish never targets its own permanents, **I2**, a
//! legal under-use):
//!
//! - Abrade: 3 damage to a creature, or destroy an artifact;
//! - Beast Within: destroy a permanent, its controller creates a 3/3 green Beast;
//! - Chaos Warp: a permanent an opponent owns (a stolen Coveted Jewel is the goldfish's own
//!   card, **I2**); see below;
//! - Krosan Grip: destroy an artifact or enchantment (split second has no effect: no opponent
//!   responds);
//! - Force of Vigor: destroy one or two artifacts and/or enchantments (the best single target,
//!   then the best second target given it);
//! - Vandalblast: destroy an artifact ({R}), or overloaded ({4}{R}) each artifact the
//!   opponents control;
//! - Untimely Malfunction: destroy an artifact, or (precombat only) one or two creatures can't
//!   block this turn (best single, then best pair). Its second mode (change the target of a
//!   spell or ability with a single target) never has a target: opponents never cast targeted
//!   spells (V3);
//! - Subterranean Tremors: each X from 1 to the largest payable: X damage to each creature
//!   without flying (both sides), X >= 4 destroys all artifacts (Bello's animated
//!   indestructible ones survive on its turn), X >= 8 an 8/8 Lizard;
//! - Burgeoning: cast whenever payable (its only cost is the card; it has no other use), then
//!   each opponent land play puts the best land in hand (`best_land_drop`) onto the
//!   battlefield (`burgeoning_triggers`, the entry replacement declining life payments).
//!
//! Deaths use `opponent::destroy_with_dies_triggers` (indestructible permanents survive;
//! lethal damage is checked as a state-based action).
//!
//! ### Chaos Warp
//!
//! The target leaves the battlefield and its card returns to its owner's (virtual) library,
//! which is shuffled; then the owner reveals the top card. A permanent card the opponent agent
//! can play (`AgentUse::Land` or `AgentUse::Permanent`) enters the battlefield under its
//! control; any other card stays on top. **I3:** a revealed permanent card without an agent
//! definition (V1/V2) stays on top instead of entering (faster for the goldfish). **I4:** the
//! decision is made on a clone where the target is removed and nothing is revealed (the
//! library is hidden information); the real resolution reveals the real top card.
//!
//! ## Not cast (documented)
//!
//! Deflecting Swat, Heroic Intervention, and Tibalt's Trickery as a counterspell need an
//! opposing spell or ability on the stack. Opponents cast only permanents, land searches, and
//! Demonic Tutor at sorcery speed (V3: their instants are held), and nothing they cast targets
//! the goldfish's permanents, so a response window would have nothing to redirect, protect
//! against, or profitably counter. They stay held (Trickery keeps its self-flip policy).
//! A stack response window is deferred until opponents cast interaction (V3).

use super::*;

/// The interaction cards `cast_interaction` casts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Card {
    Abrade,
    BeastWithin,
    ChaosWarp,
    KrosanGrip,
    ForceOfVigor,
    Vandalblast,
    UntimelyMalfunction,
    SubterraneanTremors,
}

impl Card {
    fn counter(self) -> &'static str {
        match self {
            Card::Abrade => "interaction_cast_abrade",
            Card::BeastWithin => "interaction_cast_beast_within",
            Card::ChaosWarp => "interaction_cast_chaos_warp",
            Card::KrosanGrip => "interaction_cast_krosan_grip",
            Card::ForceOfVigor => "interaction_cast_force_of_vigor",
            Card::Vandalblast => "interaction_cast_vandalblast",
            Card::UntimelyMalfunction => "interaction_cast_untimely_malfunction",
            Card::SubterraneanTremors => "interaction_cast_subterranean_tremors",
        }
    }
}

fn card_kind(definition: &CardDefinition) -> Option<Card> {
    if crate::ir::is_krosan_grip_card(definition) {
        return Some(Card::KrosanGrip);
    }
    if crate::ir::is_force_of_vigor_card(definition) {
        return Some(Card::ForceOfVigor);
    }
    if crate::ir::is_untimely_malfunction_card(definition) {
        return Some(Card::UntimelyMalfunction);
    }
    if crate::ir::is_vandalblast_card(definition) {
        return Some(Card::Vandalblast);
    }
    if is_held_x_sorcery(definition) {
        return Some(Card::SubterraneanTremors);
    }
    if definition.card_types != [CardType::Instant] {
        return None;
    }
    let [spell] = definition.abilities.as_slice() else {
        return None;
    };
    if crate::ir::is_destroy_and_beast_spell(spell) {
        Some(Card::BeastWithin)
    } else if crate::ir::is_modal_damage_or_destroy_artifact_spell(spell) {
        Some(Card::Abrade)
    } else if crate::ir::is_chaos_warp_spell(spell) {
        Some(Card::ChaosWarp)
    } else {
        None
    }
}

/// How one cast resolves (module docs).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Choice {
    /// Abrade's damage mode.
    Damage(CardInstanceId),
    /// Destroy these targets (one, or Force of Vigor's two).
    Destroy(Vec<CardInstanceId>),
    /// Beast Within.
    DestroyBeast(CardInstanceId),
    /// Chaos Warp.
    Warp(CardInstanceId),
    /// Vandalblast's overload.
    Overload,
    /// Untimely Malfunction's "one or two target creatures can't block this turn".
    CantBlock(Vec<CardInstanceId>),
    /// Subterranean Tremors with this X.
    Tremors(u8),
}

fn on_battlefield(simulation: &Simulation, card: CardInstanceId) -> Result<bool> {
    Ok(
        simulation.state.contains_card(card)
            && simulation.state.zone_of(card)? == Zone::Battlefield,
    )
}

/// Permanents a living opponent controls that `spell` may target: matching any of
/// `card_types` (empty: any permanent), without protection from the spell's colors.
fn opponent_targets(
    simulation: &Simulation,
    spell: CardInstanceId,
    card_types: &[CardType],
) -> Result<Vec<CardInstanceId>> {
    let colors = permanent_colors(simulation, spell);
    let mut targets = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let controller = simulation.state.object(*card)?.controller;
        if !simulation.living_opponents.contains(&controller) {
            continue;
        }
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if (card_types.is_empty()
            || card_types
                .iter()
                .any(|card_type| characteristics.card_types.contains(card_type)))
            && !colors_overlap(&characteristics.protection_from, &colors)
        {
            targets.push(*card);
        }
    }
    Ok(targets)
}

/// The goldfish's predicted position (module docs).
fn goldfish_score(simulation: &Simulation) -> Result<i64> {
    match simulation.outcome {
        GoldfishOutcome::OpponentsDefeated => return Ok(i64::MAX / 4),
        GoldfishOutcome::DeckPlayerDefeated | GoldfishOutcome::EmptyLibrary => {
            return Ok(i64::MIN / 4);
        }
        GoldfishOutcome::TurnLimit => {}
    }
    if simulation.living_opponents.is_empty() {
        return Ok(i64::MAX / 4);
    }
    let seats = i64::try_from(OPPONENTS.len())?;
    let mut score = seats * opponent::player_value(simulation, GOLDFISH_PLAYER)?;
    for opponent in OPPONENTS {
        score -= opponent::player_value(simulation, opponent)?;
    }
    Ok(score)
}

/// `goldfish_score` after the goldfish's combat (precombat) or as is (module docs).
fn lookahead_score(simulation: &Simulation, precombat: bool) -> Result<i64> {
    if !precombat || simulation.outcome != GoldfishOutcome::TurnLimit {
        return goldfish_score(simulation);
    }
    let mut combat = simulation.clone();
    oracle::suspended(|| combat_phase(&mut combat))?;
    goldfish_score(&combat)
}

/// Pay `card`'s cost (`symbols` + `tax` generic) with a plan that taps no creature that could
/// still attack, and put it on the stack. `false`: not payable that way (nothing changed). The
/// game may end during the payment (a mana ability's life payment): the caller checks.
fn pay_and_stack(
    simulation: &mut Simulation,
    card: CardInstanceId,
    symbols: &[ManaSymbol],
    tax: u32,
) -> Result<bool> {
    let Some(plan) = plan_spell_mana_sources(simulation, card, symbols, tax)? else {
        return Ok(false);
    };
    for (source, _) in &plan {
        if could_still_attack(simulation, *source)? {
            return Ok(false);
        }
    }
    for (source, ability) in plan {
        if !pay_mana_activation_cost(simulation, source, &ability.cost)? {
            bail!("validated interaction mana plan became unpayable");
        }
        execute_mana_ability(simulation, source, &ability, Some(symbols))?;
        check_player_defeat(simulation, GOLDFISH_PLAYER)?;
        resolve_pending_abilities(simulation)?;
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(true);
        }
    }
    pay_cost(&mut simulation.state, symbols, tax, false)?;
    record_spell_cast(simulation, symbols, tax)?;
    simulation.state.move_card(card, Zone::Stack)?;
    simulation.state.object_mut(card)?.controller = GOLDFISH_PLAYER;
    Ok(true)
}

/// Cost of casting `card` with `choice` (`symbols`, additional generic).
fn choice_cost(
    simulation: &Simulation,
    card: CardInstanceId,
    choice: &Choice,
) -> Result<(Vec<ManaSymbol>, u32)> {
    let cost = match choice {
        Choice::Overload => {
            let ability = simulation.definitions[&card]
                .abilities
                .iter()
                .find(|ability| crate::ir::is_vandalblast_overload(ability))
                .context("Vandalblast without its overload")?;
            let Cost::Mana(symbols) = &ability.cost else {
                bail!("Vandalblast's overload cost is not a mana cost");
            };
            return Ok((symbols.clone(), 0));
        }
        Choice::Tremors(x) => simulation.state.casting_cost_with_x(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
            Some(*x),
        )?,
        _ => simulation.state.casting_cost(
            card,
            GOLDFISH_PLAYER,
            &simulation.definitions,
            &crate::game::CostReductionChoice::Maximum,
        )?,
    };
    Ok((cost.symbols, cost.additional_generic))
}

/// Destroy the targets still on the battlefield that aren't indestructible (dies triggers,
/// entry triggers of created tokens).
fn destroy(simulation: &mut Simulation, targets: &[CardInstanceId]) -> Result<()> {
    let mut victims = Vec::new();
    for card in targets {
        if on_battlefield(simulation, *card)?
            && !victims.contains(card)
            && !dynamic_characteristics(simulation, *card)?.indestructible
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
                "interaction_goldfish_permanents_destroyed"
            } else {
                "interaction_opponent_permanents_destroyed"
            },
        );
    }
    let before = battlefield_objects(simulation)?;
    opponent::destroy_with_dies_triggers(simulation, &victims)?;
    queue_entry_triggers(simulation, &before)?;
    resolve_pending_abilities(simulation)
}

/// State-based actions for damage (CR 704.5g): creatures with lethal damage that aren't
/// indestructible are destroyed.
fn destroy_lethally_damaged(simulation: &mut Simulation) -> Result<()> {
    let mut victims = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let characteristics = dynamic_characteristics(simulation, card)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && simulation.state.object(card)?.marked_damage > 0
            && lethal_remaining(simulation, card)? == 0
        {
            victims.push(card);
        }
    }
    destroy(simulation, &victims)
}

/// Create one token from `token` for `controller` (its colors recorded, entry triggers
/// resolved).
fn create_token(
    simulation: &mut Simulation,
    token: &crate::ir::TokenDefinition,
    controller: PlayerId,
) -> Result<()> {
    let definition = token.card_definition();
    let before = battlefield_objects(simulation)?;
    let created = simulation
        .state
        .create_token(token.name.clone(), controller)?;
    Arc::make_mut(&mut simulation.definitions).insert(created, definition.clone());
    simulation
        .token_colors
        .insert(created, token.colors.clone());
    simulation
        .state
        .apply_token_entry_animations(created, &definition, &simulation.definitions)?;
    queue_entry_triggers(simulation, &before)?;
    resolve_pending_abilities(simulation)
}

/// The spell ability of an interaction card (its only `AbilityKind::Spell`, or for
/// Vandalblast the non-overload one).
fn spell_ability(definition: &CardDefinition) -> Result<&Ability> {
    definition
        .abilities
        .iter()
        .find(|ability| ability.kind == AbilityKind::Spell && ability.cost == Cost::None)
        .context("interaction card without a spell ability")
}

/// Resolve the cast `card` (on the stack) with `choice`, then put it into its owner's
/// graveyard. `reveal`: Chaos Warp reveals the owner's real top card (false for predictions,
/// I4).
fn resolve(
    simulation: &mut Simulation,
    card: CardInstanceId,
    choice: &Choice,
    reveal: bool,
) -> Result<()> {
    let definition = simulation.definitions[&card].clone();
    let spell = spell_ability(&definition)?;
    match choice {
        Choice::Damage(target) => {
            let [Effect::Modal { modes }] = spell.effects.as_slice() else {
                bail!("Abrade without its modes");
            };
            let [Effect::DealDamageToTarget { amount }] = modes[0].effects.as_slice() else {
                bail!("Abrade's first mode is not damage");
            };
            if on_battlefield(simulation, *target)? {
                simulation.state.mark_damage(*target, u32::from(*amount))?;
                destroy_lethally_damaged(simulation)?;
            }
        }
        Choice::Destroy(targets) => destroy(simulation, targets)?,
        Choice::DestroyBeast(target) => {
            let [_, Effect::CreateTokenForTargetController { token, amount }] =
                spell.effects.as_slice()
            else {
                bail!("Beast Within without its token");
            };
            if on_battlefield(simulation, *target)? {
                let controller = simulation.state.object(*target)?.controller;
                destroy(simulation, &[*target])?;
                if simulation.outcome == GoldfishOutcome::TurnLimit
                    && simulation.living_opponents.contains(&controller)
                {
                    for _ in 0..*amount {
                        create_token(simulation, token, controller)?;
                    }
                }
            }
        }
        Choice::Warp(target) => warp(simulation, *target, reveal)?,
        Choice::Overload => {
            let mut victims = Vec::new();
            for target in simulation.state.cards_in(Zone::Battlefield) {
                let controller = simulation.state.object(*target)?.controller;
                if controller != GOLDFISH_PLAYER
                    && dynamic_characteristics(simulation, *target)?
                        .card_types
                        .contains(&CardType::Artifact)
                {
                    victims.push(*target);
                }
            }
            destroy(simulation, &victims)?;
        }
        Choice::CantBlock(targets) => {
            for target in targets {
                if on_battlefield(simulation, *target)? {
                    simulation.state.object_mut(*target)?.cant_block_this_turn = true;
                }
            }
        }
        Choice::Tremors(x) => tremors(simulation, card, spell, *x)?,
    }
    if simulation.state.contains_card(card) && simulation.state.zone_of(card)? == Zone::Stack {
        let owner = simulation.state.card(card)?.owner;
        simulation.state.move_card(card, Zone::Graveyard(owner))?;
    }
    unattach_illegal_equipment(simulation)?;
    put_illegal_auras_into_graveyards(simulation)?;
    simulation.state.validate_invariants()?;
    Ok(())
}

/// Subterranean Tremors with X (module docs).
fn tremors(
    simulation: &mut Simulation,
    card: CardInstanceId,
    spell: &Ability,
    x: u8,
) -> Result<()> {
    let [
        Effect::DamageEachCreatureX { .. },
        Effect::IfXAtLeast {
            threshold: destroy_at,
            ..
        },
        Effect::IfXAtLeast {
            threshold: token_at,
            effects: create,
        },
    ] = spell.effects.as_slice()
    else {
        bail!("Subterranean Tremors without its effects");
    };
    let [Effect::CreateToken { token, amount }] = create.as_slice() else {
        bail!("Subterranean Tremors' token effect has another shape");
    };
    let colors = permanent_colors(simulation, card);
    for target in simulation.state.cards_in(Zone::Battlefield).to_vec() {
        let characteristics = dynamic_characteristics(simulation, target)?;
        if characteristics.card_types.contains(&CardType::Creature)
            && !characteristics.flying
            && !colors_overlap(&characteristics.protection_from, &colors)
            && x > 0
        {
            simulation.state.mark_damage(target, u32::from(x))?;
        }
    }
    if u32::from(x) >= u32::from(*destroy_at) {
        let mut artifacts = Vec::new();
        for target in simulation.state.cards_in(Zone::Battlefield) {
            if dynamic_characteristics(simulation, *target)?
                .card_types
                .contains(&CardType::Artifact)
            {
                artifacts.push(*target);
            }
        }
        destroy(simulation, &artifacts)?;
    }
    if u32::from(x) >= u32::from(*token_at) && simulation.outcome == GoldfishOutcome::TurnLimit {
        for _ in 0..*amount {
            create_token(simulation, token, GOLDFISH_PLAYER)?;
        }
    }
    destroy_lethally_damaged(simulation)
}

/// Chaos Warp (module docs, I3/I4).
fn warp(simulation: &mut Simulation, target: CardInstanceId, reveal: bool) -> Result<()> {
    if !on_battlefield(simulation, target)? {
        return Ok(());
    }
    let owner = simulation.state.card(target)?.owner;
    let index = seat(owner)?;
    let token = simulation.state.is_token(target);
    let name = simulation.definitions[&target].name.clone();
    simulation.state.move_card(target, Zone::Library(owner))?;
    count(simulation, "chaos_warp_permanents_shuffled");
    if !token {
        // The card returns to the virtual library: a profile index with its name that is
        // neither in the library nor in the hand (identical cards are interchangeable).
        let library = &simulation.opponent_libraries[index];
        let hand = &versus(simulation)?.hands[index];
        let remaining: BTreeSet<u16> = library.order[library.position..]
            .iter()
            .chain(hand.iter())
            .copied()
            .collect();
        let profile = &OPPONENT_PROFILES[index].library;
        let returned = (0..u16::try_from(profile.len())?)
            .find(|position| {
                profile[usize::from(*position)].name == name && !remaining.contains(position)
            })
            .context("a Chaos Warp target's card has no profile index outside the library")?;
        // The order vector keeps every drawn index before `position`; a drawn returned card is
        // taken out of that prefix. A card a land search took is no longer in the order at
        // all (`search_land`). Either way it is added to the unshuffled rest.
        let library = &mut simulation.opponent_libraries[index];
        if let Some(drawn_at) = library.order[..library.position]
            .iter()
            .position(|card| *card == returned)
        {
            library.order.remove(drawn_at);
            library.position -= 1;
        }
        library.order.push(returned);
    }
    shuffle_library(simulation, index)?;
    if !reveal {
        return Ok(());
    }
    let library = &simulation.opponent_libraries[index];
    let Some(&top) = library.order.get(library.position) else {
        return Ok(());
    };
    let card = &OPPONENT_PROFILES[index].library[usize::from(top)];
    if !card.permanent {
        count(simulation, "chaos_warp_revealed_nonpermanent");
        return Ok(());
    }
    if !matches!(agent_use(index, top), AgentUse::Land | AgentUse::Permanent) {
        count(simulation, "chaos_warp_revealed_unsupported_permanent");
        return Ok(());
    }
    simulation.opponent_libraries[index].position += 1;
    let entered = materialize(simulation, owner, top)?;
    let choice = if has_life_entry(&simulation.definitions[&entered]) {
        EntryChoice::Decline
    } else {
        EntryChoice::FirstLegal
    };
    let before = battlefield_objects(simulation)?;
    simulation
        .state
        .enter_battlefield(entered, owner, &simulation.definitions, choice, false)?;
    queue_entry_triggers(simulation, &before)?;
    resolve_pending_abilities(simulation)?;
    count(simulation, "chaos_warp_revealed_permanent_entered");
    Ok(())
}

/// The options for `card` right now (module docs).
fn options(
    simulation: &Simulation,
    card: CardInstanceId,
    kind: Card,
    precombat: bool,
) -> Result<Vec<Choice>> {
    let destroy_each = |targets: Vec<CardInstanceId>| -> Vec<Choice> {
        targets
            .into_iter()
            .map(|target| Choice::Destroy(vec![target]))
            .collect()
    };
    Ok(match kind {
        Card::Abrade => {
            let mut options: Vec<Choice> =
                opponent_targets(simulation, card, &[CardType::Creature])?
                    .into_iter()
                    .map(Choice::Damage)
                    .collect();
            options.extend(destroy_each(opponent_targets(
                simulation,
                card,
                &[CardType::Artifact],
            )?));
            options
        }
        Card::BeastWithin => opponent_targets(simulation, card, &[])?
            .into_iter()
            .map(Choice::DestroyBeast)
            .collect(),
        Card::ChaosWarp => {
            let mut options = Vec::new();
            for target in opponent_targets(simulation, card, &[])? {
                if simulation.state.card(target)?.owner != GOLDFISH_PLAYER {
                    options.push(Choice::Warp(target));
                }
            }
            options
        }
        Card::KrosanGrip | Card::ForceOfVigor => destroy_each(opponent_targets(
            simulation,
            card,
            &[CardType::Artifact, CardType::Enchantment],
        )?),
        Card::Vandalblast => {
            let artifacts = opponent_targets(simulation, card, &[CardType::Artifact])?;
            let mut options = if artifacts.is_empty() {
                Vec::new()
            } else {
                vec![Choice::Overload]
            };
            options.splice(0..0, destroy_each(artifacts));
            options
        }
        Card::UntimelyMalfunction => {
            let mut options =
                destroy_each(opponent_targets(simulation, card, &[CardType::Artifact])?);
            if precombat {
                for target in opponent_targets(simulation, card, &[CardType::Creature])? {
                    let object = simulation.state.object(target)?;
                    if !object.tapped && !object.cant_block_this_turn {
                        options.push(Choice::CantBlock(vec![target]));
                    }
                }
            }
            options
        }
        Card::SubterraneanTremors => {
            let payable = |simulation: &Simulation, x: u8| -> Result<bool> {
                let (symbols, tax) = choice_cost(simulation, card, &Choice::Tremors(x))?;
                let Some(plan) = plan_spell_mana_sources(simulation, card, &symbols, tax)? else {
                    return Ok(false);
                };
                for (source, _) in &plan {
                    if could_still_attack(simulation, *source)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            };
            match largest_payable_x(simulation, &payable)? {
                Some(largest) => (1..=largest).map(Choice::Tremors).collect(),
                None => Vec::new(),
            }
        }
    })
}

/// The game after casting `card` with `choice` (`None`: not payable). `reveal` as `resolve`.
fn cast_outcome(
    simulation: &Simulation,
    card: CardInstanceId,
    choice: &Choice,
    reveal: bool,
) -> Result<Option<Simulation>> {
    let (symbols, tax) = choice_cost(simulation, card, choice)?;
    let mut next = simulation.clone();
    if !pay_and_stack(&mut next, card, &symbols, tax)? {
        return Ok(None);
    }
    if next.outcome == GoldfishOutcome::TurnLimit {
        resolve(&mut next, card, choice, reveal)?;
    }
    Ok(Some(next))
}

/// Force of Vigor's and Untimely Malfunction's second target (module docs): the best single
/// target's option extended by each other target of the same mode.
fn paired(best: &Choice, singles: &[Choice]) -> Vec<Choice> {
    let mut pairs = Vec::new();
    for other in singles {
        match (best, other) {
            (Choice::Destroy(first), Choice::Destroy(second)) if first != second => {
                pairs.push(Choice::Destroy(vec![first[0], second[0]]));
            }
            (Choice::CantBlock(first), Choice::CantBlock(second)) if first != second => {
                pairs.push(Choice::CantBlock(vec![first[0], second[0]]));
            }
            _ => {}
        }
    }
    pairs
}

/// Cast Burgeoning from hand if payable (module docs). Returns whether it was cast.
fn cast_burgeoning(simulation: &mut Simulation) -> Result<bool> {
    let Some(card) = simulation
        .state
        .cards_in(Zone::Hand(GOLDFISH_PLAYER))
        .iter()
        .copied()
        .find(|card| crate::ir::is_burgeoning_card(&simulation.definitions[card]))
    else {
        return Ok(false);
    };
    let cost = simulation.state.casting_cost(
        card,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        &crate::game::CostReductionChoice::Maximum,
    )?;
    let mut next = simulation.clone();
    if !pay_and_stack(&mut next, card, &cost.symbols, cost.additional_generic)? {
        return Ok(false);
    }
    if next.outcome == GoldfishOutcome::TurnLimit {
        let before = battlefield_objects(&next)?;
        next.state.enter_battlefield(
            card,
            GOLDFISH_PLAYER,
            &next.definitions,
            EntryChoice::FirstLegal,
            false,
        )?;
        next.permanents_cast += 1;
        next.resolving_cast = Some(card);
        queue_entry_triggers(&mut next, &before)?;
        next.resolving_cast = None;
        resolve_pending_abilities(&mut next)?;
        count(&mut next, "interaction_cast_burgeoning");
    }
    next.state.validate_invariants()?;
    *simulation = next;
    Ok(true)
}

/// Versus-mode policy for the goldfish's interaction cards (module docs). Returns whether a
/// card was cast.
pub(in crate::goldfish) fn cast_interaction(simulation: &mut Simulation) -> Result<bool> {
    if simulation.versus.is_none()
        || simulation.state.turn.active_player != GOLDFISH_PLAYER
        || !matches!(
            simulation.state.turn.phase,
            Phase::PrecombatMain | Phase::PostcombatMain
        )
        || simulation.state.turn.step != Step::Main
        || !simulation.ability_stack.is_empty()
        || simulation.outcome != GoldfishOutcome::TurnLimit
        || simulation.living_opponents.is_empty()
    {
        return Ok(false);
    }
    if cast_burgeoning(simulation)? {
        return Ok(true);
    }
    let mut cards: Vec<(CardInstanceId, Card)> = Vec::new();
    for card in simulation.state.cards_in(Zone::Hand(GOLDFISH_PLAYER)) {
        if let Some(kind) = card_kind(&simulation.definitions[card]) {
            // One copy of each card is enough (identical copies have identical options).
            if !cards.iter().any(|(_, seen)| *seen == kind) {
                cards.push((*card, kind));
            }
        }
    }
    if cards.is_empty() {
        return Ok(false);
    }
    let precombat = simulation.state.turn.phase == Phase::PrecombatMain;
    let baseline = lookahead_score(simulation, precombat)?;
    if baseline == i64::MAX / 4 {
        // The attack already wins the game: nothing to improve.
        return Ok(false);
    }
    let mut best: Option<(i64, CardInstanceId, Card, Choice, Simulation)> = None;
    for (card, kind) in cards {
        let singles = options(simulation, card, kind, precombat)?;
        let mut best_single: Option<(i64, Choice)> = None;
        let evaluate = |choice: Choice,
                        best: &mut Option<(i64, CardInstanceId, Card, Choice, Simulation)>|
         -> Result<Option<i64>> {
            let Some(outcome) = cast_outcome(simulation, card, &choice, false)? else {
                return Ok(None);
            };
            let score = lookahead_score(&outcome, precombat)?;
            if score > baseline && best.as_ref().is_none_or(|(top, ..)| score > *top) {
                *best = Some((score, card, kind, choice, outcome));
            }
            Ok(Some(score))
        };
        for choice in &singles {
            if let Some(score) = evaluate(choice.clone(), &mut best)?
                && best_single.as_ref().is_none_or(|(top, _)| score > *top)
            {
                best_single = Some((score, choice.clone()));
            }
        }
        if matches!(kind, Card::ForceOfVigor | Card::UntimelyMalfunction)
            && let Some((_, single)) = &best_single
        {
            for pair in paired(single, &singles) {
                evaluate(pair, &mut best)?;
            }
        }
    }
    let Some((_, card, kind, choice, outcome)) = best else {
        return Ok(false);
    };
    *simulation = if matches!(choice, Choice::Warp(_)) {
        // I4: the decision ignored the reveal; the real cast reveals the real top card.
        cast_outcome(simulation, card, &choice, true)?
            .context("a chosen Chaos Warp became unpayable")?
    } else {
        outcome
    };
    count(simulation, "interaction_cast");
    count(simulation, kind.counter());
    if precombat {
        count(simulation, "interaction_cast_precombat");
    }
    Ok(true)
}

/// Burgeoning's "whenever an opponent plays a land, you may put a land card from your hand onto
/// the battlefield", after an opponent's land play: for each Burgeoning the goldfish controls
/// (with its abilities), the best land in hand (`best_land_drop`) enters (shocklands decline
/// the life payment: `EntryChoice::ConserveLife`, as the goldfish's own land drops). Any other
/// goldfish trigger on an opponent's land play fails closed.
pub(super) fn burgeoning_triggers(simulation: &mut Simulation) -> Result<()> {
    let mut triggers = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != GOLDFISH_PLAYER || object.abilities_removed {
            continue;
        }
        for ability in &simulation.definitions[card].abilities {
            if ability.trigger.as_ref().map(|trigger| trigger.event)
                != Some(TriggerEvent::OpponentPlaysLand)
            {
                continue;
            }
            if !crate::ir::is_burgeoning_trigger(ability) {
                bail!("an opponent land play trigger of the goldfish has no versus runtime");
            }
            triggers.push(ability.effects[0].clone());
        }
    }
    for effect in triggers {
        if simulation.outcome != GoldfishOutcome::TurnLimit {
            return Ok(());
        }
        let lands: Vec<CardInstanceId> = simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .iter()
            .copied()
            .filter(|card| is_playable_land(&simulation.definitions[card]))
            .collect();
        if lands.is_empty() {
            count(simulation, "burgeoning_triggers_without_land");
            continue;
        }
        let land = best_land_drop(simulation, &lands)?;
        let before = battlefield_objects(simulation)?;
        simulation.state.put_from_hand_onto_battlefield(
            GOLDFISH_PLAYER,
            &effect,
            &simulation.definitions,
            LibrarySearchChoice::Select(vec![land]),
            EntryChoice::ConserveLife,
        )?;
        check_player_defeat(simulation, GOLDFISH_PLAYER)?;
        queue_entry_triggers(simulation, &before)?;
        resolve_pending_abilities(simulation)?;
        count(simulation, "burgeoning_lands_put");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        // An empty goldfish hand: each test adds the cards it needs.
        for card in simulation
            .state
            .cards_in(Zone::Hand(GOLDFISH_PLAYER))
            .to_vec()
        {
            simulation
                .state
                .move_card(card, Zone::Library(GOLDFISH_PLAYER))
                .unwrap();
        }
        simulation
    }

    fn register(
        simulation: &mut Simulation,
        definition: CardDefinition,
        controller: PlayerId,
        zone: Zone,
    ) -> CardInstanceId {
        let card = simulation
            .state
            .register_card(definition.name.clone(), controller, zone, false)
            .unwrap();
        Arc::make_mut(&mut simulation.definitions).insert(card, definition);
        if zone == Zone::Battlefield {
            simulation.state.object_mut(card).unwrap().summoning_sick = false;
        }
        card
    }

    fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
        CardDefinition {
            name: name.into(),
            mana_cost: vec![ManaSymbol::Generic(1), ManaSymbol::Blue],
            supertypes: vec![],
            card_types: vec![CardType::Creature],
            subtypes: vec![],
            power,
            toughness,
            abilities: vec![],
            other_face: None,
        }
    }

    /// One opponent left at `life` with an untapped 0/2 blocker; the goldfish has an untapped
    /// 3/3 and two Mountains, in its precombat main phase, holding `spell`.
    fn blocker_game(
        life: i32,
        spell: CardDefinition,
    ) -> (Simulation, CardInstanceId, CardInstanceId) {
        let mut simulation = versus_game();
        eliminate(&mut simulation, OPPONENTS[1]).unwrap();
        eliminate(&mut simulation, OPPONENTS[2]).unwrap();
        let defender = OPPONENTS[0];
        simulation.state.player_mut(defender).unwrap().life = life;
        let wall = register(
            &mut simulation,
            creature("Wall", 0, 2),
            defender,
            Zone::Battlefield,
        );
        register(
            &mut simulation,
            creature("Bear", 3, 3),
            GOLDFISH_PLAYER,
            Zone::Battlefield,
        );
        for _ in 0..2 {
            register(
                &mut simulation,
                crate::generated::mountain::definition().clone(),
                GOLDFISH_PLAYER,
                Zone::Battlefield,
            );
        }
        let spell = register(
            &mut simulation,
            spell,
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        simulation.state.turn.active_player = GOLDFISH_PLAYER;
        simulation.state.turn.phase = Phase::PrecombatMain;
        simulation.state.turn.step = Step::Main;
        (simulation, wall, spell)
    }

    #[test]
    fn abrade_kills_the_blocker_that_stops_a_lethal_attack() {
        let (mut simulation, wall, abrade) =
            blocker_game(3, crate::generated::abrade::definition().clone());
        assert!(cast_interaction(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(wall).unwrap(),
            Zone::Graveyard(OPPONENTS[0])
        );
        assert_eq!(
            simulation.state.zone_of(abrade).unwrap(),
            Zone::Graveyard(GOLDFISH_PLAYER)
        );
        assert_eq!(simulation.metrics.versus["interaction_cast_abrade"], 1);
        // The attack now wins.
        combat_phase(&mut simulation).unwrap();
        assert_eq!(simulation.outcome, GoldfishOutcome::OpponentsDefeated);
    }

    #[test]
    fn untimely_malfunction_stops_the_blocker_from_blocking() {
        let (mut simulation, wall, _) = blocker_game(
            3,
            crate::generated::untimely_malfunction::definition().clone(),
        );
        assert!(cast_interaction(&mut simulation).unwrap());
        assert!(simulation.state.object(wall).unwrap().cant_block_this_turn);
        assert_eq!(simulation.state.zone_of(wall).unwrap(), Zone::Battlefield);
        combat_phase(&mut simulation).unwrap();
        assert_eq!(simulation.outcome, GoldfishOutcome::OpponentsDefeated);
    }

    #[test]
    fn removal_is_held_when_it_is_not_worth_the_card() {
        // At 40 life, killing a 0/2 and letting 3 damage through is worth less than the card.
        let (mut simulation, wall, abrade) =
            blocker_game(40, crate::generated::abrade::definition().clone());
        assert!(!cast_interaction(&mut simulation).unwrap());
        assert_eq!(simulation.state.zone_of(wall).unwrap(), Zone::Battlefield);
        assert_eq!(
            simulation.state.zone_of(abrade).unwrap(),
            Zone::Hand(GOLDFISH_PLAYER)
        );
    }

    #[test]
    fn passive_mode_never_casts_interaction() {
        let (mut simulation, _, _) =
            blocker_game(3, crate::generated::abrade::definition().clone());
        simulation.versus = None;
        assert!(!cast_interaction(&mut simulation).unwrap());
    }

    #[test]
    fn burgeoning_puts_a_land_when_an_opponent_plays_one() {
        let mut simulation = versus_game();
        register(
            &mut simulation,
            crate::generated::burgeoning::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Battlefield,
        );
        let forest = register(
            &mut simulation,
            crate::generated::forest::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        let opponent = OPPONENTS[0];
        let forest_index = OPPONENT_PROFILES[0]
            .library
            .iter()
            .position(|card| card.name == "Forest")
            .unwrap() as u16;
        versus_mut(&mut simulation).unwrap().hands[0] = vec![forest_index];
        simulation.state.turn.active_player = opponent;
        simulation.state.turn.phase = Phase::PrecombatMain;
        simulation.state.turn.step = Step::Main;
        play_land(&mut simulation, opponent).unwrap();
        assert_eq!(simulation.state.zone_of(forest).unwrap(), Zone::Battlefield);
        assert_eq!(simulation.metrics.versus["burgeoning_lands_put"], 1);
        // Not a land play of the goldfish's.
        assert_eq!(
            simulation
                .state
                .player(GOLDFISH_PLAYER)
                .unwrap()
                .land_plays_used,
            0
        );
    }

    #[test]
    fn burgeoning_is_cast_with_leftover_mana() {
        let mut simulation = versus_game();
        register(
            &mut simulation,
            crate::generated::forest::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Battlefield,
        );
        let burgeoning = register(
            &mut simulation,
            crate::generated::burgeoning::definition().clone(),
            GOLDFISH_PLAYER,
            Zone::Hand(GOLDFISH_PLAYER),
        );
        simulation.state.turn.active_player = GOLDFISH_PLAYER;
        simulation.state.turn.phase = Phase::PostcombatMain;
        simulation.state.turn.step = Step::Main;
        assert!(cast_interaction(&mut simulation).unwrap());
        assert_eq!(
            simulation.state.zone_of(burgeoning).unwrap(),
            Zone::Battlefield
        );
    }

    #[test]
    fn chaos_warp_returns_the_card_to_the_virtual_library() {
        let mut simulation = versus_game();
        let owner = OPPONENTS[0];
        let sol_ring = OPPONENT_PROFILES[0]
            .library
            .iter()
            .position(|card| card.name == "Sol Ring")
            .unwrap() as u16;
        // Make Sol Ring a drawn card (in the drawn prefix) held in hand.
        let library = &mut simulation.opponent_libraries[0];
        let at = library
            .order
            .iter()
            .position(|card| *card == sol_ring)
            .unwrap();
        library.order.swap(0, at);
        let hand: Vec<u16> = library.order[..library.position].to_vec();
        versus_mut(&mut simulation).unwrap().hands[0] = hand;
        let card = materialize_hand_card(&mut simulation, owner, 0).unwrap();
        simulation
            .state
            .enter_battlefield(
                card,
                owner,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        let position = simulation.opponent_libraries[0].position;
        warp(&mut simulation, card, true).unwrap();
        assert_eq!(
            simulation.state.zone_of(card).unwrap(),
            Zone::Library(owner)
        );
        let library = &simulation.opponent_libraries[0];
        let unique: BTreeSet<u16> = library.order.iter().copied().collect();
        assert_eq!(unique.len(), 99);
        assert_eq!(library.order.len(), 99);
        let entered = simulation
            .metrics
            .versus
            .get("chaos_warp_revealed_permanent_entered")
            .copied()
            .unwrap_or(0);
        // The returned card left the drawn prefix; a revealed permanent that entered was drawn.
        assert_eq!(library.position, position - 1 + entered);
        if entered == 0 {
            assert!(library.order[library.position..].contains(&sol_ring));
        }
    }

    #[test]
    fn chaos_warp_returns_a_searched_land_to_the_virtual_library() {
        // A land search removes the card's index from the order (`search_land`): warping that
        // land must put the index back without a drawn-prefix entry.
        let mut simulation = versus_game();
        let owner = OPPONENTS[0];
        let library = &mut simulation.opponent_libraries[0];
        let at = library.position
            + library.order[library.position..]
                .iter()
                .position(|card| OPPONENT_PROFILES[0].library[usize::from(*card)].name == "Forest")
                .unwrap();
        let searched = library.order.remove(at);
        let card = materialize(&mut simulation, owner, searched).unwrap();
        simulation
            .state
            .enter_battlefield(
                card,
                owner,
                &simulation.definitions,
                EntryChoice::FirstLegal,
                false,
            )
            .unwrap();
        warp(&mut simulation, card, false).unwrap();
        assert_eq!(
            simulation.state.zone_of(card).unwrap(),
            Zone::Library(owner)
        );
        let library = &simulation.opponent_libraries[0];
        let unique: BTreeSet<u16> = library.order.iter().copied().collect();
        assert_eq!(unique.len(), 99);
        assert_eq!(library.order.len(), 99);
    }
}
