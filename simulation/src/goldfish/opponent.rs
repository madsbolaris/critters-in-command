//! Opponent predictor: guesses what a player other than the goldfish would choose, from the
//! board in front of it.
//!
//! The goldfish runtime has no opponent agents. Wherever a card hands a decision to another
//! player (today: Coercive Portal's will-of-the-council vote; later: blocks, removal targets,
//! counterspells), the runtime asks this module instead of hard-coding an answer. The
//! interface is outcome-based and card-agnostic:
//!
//! 1. the caller builds one `Simulation` per option the deciding player has, by applying that
//!    option's rules effect to a clone of the current game (`apply_portal_outcome` for the
//!    vote) — so what survives, dies, or is drawn comes from the same rules code the game
//!    itself runs (indestructible permanents survive a destroy, a dead commander goes to the
//!    command zone, a Vaultborn Tyrant leaves a token copy), never from a separate guess;
//! 2. `choose_option` scores every outcome from the deciding player's perspective
//!    (`position_score`) and returns the best one; ties keep the first option, which callers
//!    put as the status quo / non-hostile choice.
//!
//! A future blocker or interaction predictor only has to enumerate its options as outcome
//! states and call `choose_option` (or `position_score` directly).
//!
//! ## Position score
//!
//! `position_score(voter)` = (`n` - 1) x `player_value(voter)` - the sum of every other living
//! player's `player_value`, where `n` is the number of living players. Each other player's
//! value is a threat spread over its `n` - 1 opponents, so this is the voter's value minus its
//! share of everyone else's (integer arithmetic, scaled by `n` - 1).
//!
//! `player_value` is a damage-equivalent estimate over a two-turn horizon (`HORIZON_TURNS`):
//!
//! - each creature the player controls: its power once per horizon turn in which it can
//!   attack (a summoning-sick creature without haste on its controller's own turn misses the
//!   first); characteristics are the current ones (`dynamic_characteristics`, so Bello's
//!   animated, indestructible, hasty 4/4 artifacts count on the goldfish's turn);
//! - each other nonland permanent: its mana value (one point per mana invested);
//! - each card in hand: `CARD_WEIGHT`;
//! - each Coercive Portal on the battlefield: `CARD_WEIGHT` (its next homage draw);
//! - the goldfish's commander in the command zone: the best of not recasting (0) and recasting
//!   it — the board value it adds (measured by putting it onto a clone's battlefield; counted
//!   for both horizon turns when its cost plus tax is payable right now, otherwise only for
//!   the second), minus that cost plus tax (one point per mana);
//! - a player who has lost: 0.
//!
//! Hidden information is respected: only hand *sizes* are read, never hand contents or the
//! library order (the homage outcome draws the real top card, but only the count matters).
//! The weights are named approximations recorded in `reports/archive/legacy-shortcuts.md`.

use super::*;

/// Damage-equivalent value of one card in hand (a named approximation, see the module docs).
pub(super) const CARD_WEIGHT: i64 = 3;
/// Turns of attacks a creature is valued for (this turn and the next).
pub(super) const HORIZON_TURNS: i64 = 2;

/// One player's vote in Coercive Portal's will-of-the-council vote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PortalVote {
    pub player: PlayerId,
    pub carnage: bool,
}

/// Living players in turn order starting with `first` (vote order, CR 701.38a /
/// XMage `VoteHandler`: starting with the ability's controller).
fn living_players_from(simulation: &Simulation, first: PlayerId) -> Result<Vec<PlayerId>> {
    let order = [GOLDFISH_PLAYER, OPPONENTS[0], OPPONENTS[1], OPPONENTS[2]];
    let start = order
        .iter()
        .position(|player| *player == first)
        .context("vote controller is not a seated player")?;
    let mut players = Vec::new();
    for offset in 0..order.len() {
        let player = order[(start + offset) % order.len()];
        if player_alive(simulation, player)? {
            players.push(player);
        }
    }
    Ok(players)
}

fn player_alive(simulation: &Simulation, player: PlayerId) -> Result<bool> {
    if player == GOLDFISH_PLAYER {
        return Ok(!simulation.state.player(GOLDFISH_PLAYER)?.eliminated
            && !matches!(
                simulation.outcome,
                GoldfishOutcome::DeckPlayerDefeated | GoldfishOutcome::EmptyLibrary
            ));
    }
    Ok(simulation.living_opponents.contains(&player))
}

/// Index of the option whose outcome is best for `chooser` (`position_score`); ties keep the
/// earliest option.
pub(super) fn choose_option(outcomes: &[Simulation], chooser: PlayerId) -> Result<usize> {
    let mut best: Option<(i64, usize)> = None;
    for (index, outcome) in outcomes.iter().enumerate() {
        let score = position_score(outcome, chooser)?;
        if best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, index));
        }
    }
    best.map(|(_, index)| index)
        .context("an opponent decision needs at least one option")
}

/// The chooser's value minus its share of every other living player's value (module docs).
pub(super) fn position_score(simulation: &Simulation, player: PlayerId) -> Result<i64> {
    // Versus mode: losing the game is worse than any position (passive mode keeps the
    // original score, where a lost chooser simply has value 0).
    if simulation.versus.is_some() && !player_alive(simulation, player)? {
        return Ok(i64::MIN / 4);
    }
    let players = [GOLDFISH_PLAYER, OPPONENTS[0], OPPONENTS[1], OPPONENTS[2]];
    let mut living = Vec::new();
    for candidate in players {
        if player_alive(simulation, candidate)? {
            living.push(candidate);
        }
    }
    let others = i64::try_from(living.len().saturating_sub(1)).context("player count")?;
    let mut score = player_value(simulation, player)? * others.max(1);
    for other in living {
        if other != player {
            score -= player_value(simulation, other)?;
        }
    }
    Ok(score)
}

/// `player`'s damage-equivalent value over the horizon (module docs).
pub(super) fn player_value(simulation: &Simulation, player: PlayerId) -> Result<i64> {
    if !player_alive(simulation, player)? {
        return Ok(0);
    }
    let mut value = board_value(simulation, player, HORIZON_TURNS)?;
    let hand = simulation.state.cards_in(Zone::Hand(player)).len()
        + super::versus::hand_size(simulation, player);
    value += CARD_WEIGHT * i64::try_from(hand).context("hand size")?;
    if player == GOLDFISH_PLAYER {
        value += commander_recast_value(simulation)?;
    }
    if simulation.versus.is_some() {
        // Versus mode (V8): life counts, in half-points of the damage-equivalent value: each
        // life point down to 20 is worth half a point, each point at 20 or below a full point
        // (losing life matters more the closer the player is to dying).
        let life = i64::from(simulation.state.player(player)?.life.max(0));
        value = value * 2 + 2 * life.min(LIFE_PRESSURE) + (life - LIFE_PRESSURE).max(0);
    }
    Ok(value)
}

/// Versus mode: life at or below which each point counts double (`player_value`).
pub(super) const LIFE_PRESSURE: i64 = 20;

/// Board part of `player_value`: creatures by power per attack turn (at most `max_turns`),
/// other nonland permanents by mana value, Coercive Portal's next draw.
fn board_value(simulation: &Simulation, player: PlayerId, max_turns: i64) -> Result<i64> {
    let mut value = 0i64;
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let object = simulation.state.object(*card)?;
        if object.controller != player {
            continue;
        }
        let definition = &simulation.definitions[card];
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if characteristics.card_types.contains(&CardType::Creature) {
            let misses_first_attack = simulation.state.turn.active_player == player
                && object.summoning_sick
                && !characteristics.haste;
            let turns = if misses_first_attack {
                max_turns.min(HORIZON_TURNS - 1)
            } else {
                max_turns
            };
            let attacks = i64::from(characteristics.power.max(0)) * turns;
            // Versus mode (V8): a creature is worth at least its mana value, so a mana
            // creature (Birds of Paradise) is not a free chump blocker.
            value += if simulation.versus.is_some() {
                attacks.max(i64::from(mana_value(&definition.mana_cost)?))
            } else {
                attacks
            };
        } else if !characteristics.card_types.contains(&CardType::Land) {
            value += i64::from(mana_value(&definition.mana_cost)?);
        }
        if crate::ir::is_coercive_portal_card(definition) && !object.abilities_removed {
            value += CARD_WEIGHT;
        }
    }
    Ok(value)
}

/// Value of the goldfish's commander waiting in the command zone (module docs); 0 when it is
/// anywhere else or recasting it is not worth its cost.
fn commander_recast_value(simulation: &Simulation) -> Result<i64> {
    let commander = simulation.commander;
    if simulation.state.zone_of(commander)? != Zone::Command(GOLDFISH_PLAYER)
        || !is_nonland_permanent(&simulation.definitions[&commander])
    {
        return Ok(0);
    }
    let cost = simulation.state.casting_cost(
        commander,
        GOLDFISH_PLAYER,
        &simulation.definitions,
        &crate::game::CostReductionChoice::Maximum,
    )?;
    let total_cost = i64::from(mana_value(&cost.symbols)?) + i64::from(cost.additional_generic);
    let payable_now = plan_spell_mana_sources(
        simulation,
        commander,
        &cost.symbols,
        cost.additional_generic,
    )?
    .is_some();
    let turns = if payable_now {
        HORIZON_TURNS
    } else {
        HORIZON_TURNS - 1
    };
    let mut recast = simulation.clone();
    recast.ability_stack.clear();
    recast.state.cast_commander(commander, GOLDFISH_PLAYER)?;
    recast.state.enter_battlefield(
        commander,
        GOLDFISH_PLAYER,
        &recast.definitions,
        EntryChoice::FirstLegal,
        false,
    )?;
    let gain = board_value(&recast, GOLDFISH_PLAYER, turns)?
        - board_value(simulation, GOLDFISH_PLAYER, turns)?;
    Ok((gain - total_cost).max(0))
}

/// Apply Coercive Portal's vote result (`Effect::VoteCarnageOrHomage`, the engine's
/// `resolve_carnage_or_homage`) to the goldfish game. Homage (or a tie): the goldfish draws a
/// card. Carnage: the Portal is sacrificed if it is still on the battlefield under the
/// goldfish's control, then every nonland permanent is destroyed simultaneously except the
/// indestructible ones (`dynamic_characteristics`: Bello's animated artifacts and
/// enchantments are indestructible on the goldfish's turn, The One Ring always); a commander
/// put into a graveyard returns to the command zone (CR 903.9a, the goldfish always chooses
/// it); a non-token Vaultborn Tyrant's dies trigger creates its artifact token copy (the
/// engine's `resolve_artifact_token_copy`); any other dies trigger fails closed. Detached
/// Auras and Equipment are cleaned up (CR 704.5m/n). Entry triggers of the created tokens are
/// left to the caller (`before` snapshot).
pub(super) fn apply_portal_outcome(
    simulation: &mut Simulation,
    source: CardInstanceId,
    carnage: bool,
) -> Result<()> {
    if !carnage {
        return draw_cards(simulation, 1);
    }
    if simulation.state.zone_of(source)? == Zone::Battlefield
        && simulation.state.object(source)?.controller == GOLDFISH_PLAYER
    {
        if source == simulation.commander {
            bail!("sacrificing a commander Coercive Portal has no goldfish support");
        }
        let owner = simulation.state.card(source)?.owner;
        simulation.state.move_card(source, Zone::Graveyard(owner))?;
    }
    let mut victims = Vec::new();
    for card in simulation.state.cards_in(Zone::Battlefield) {
        let characteristics = dynamic_characteristics(simulation, *card)?;
        if !characteristics.card_types.contains(&CardType::Land) && !characteristics.indestructible
        {
            victims.push(*card);
        }
    }
    destroy_with_dies_triggers(simulation, &victims)
}

/// Destroy `victims` simultaneously (the caller has already excluded indestructible ones):
/// dies triggers are checked before anything moves (CR 603.10a) and only a non-token
/// Vaultborn Tyrant's is supported (its artifact token copy, the engine's
/// `resolve_artifact_token_copy`); any other dies trigger fails closed. The goldfish's
/// commander put into a graveyard returns to the command zone (CR 903.9a, the goldfish always
/// chooses it). Detached Auras and Equipment are cleaned up (CR 704.5m/n). Entry triggers of
/// the created tokens are left to the caller.
pub(super) fn destroy_with_dies_triggers(
    simulation: &mut Simulation,
    victims: &[CardInstanceId],
) -> Result<()> {
    // Dies triggers are checked before anything moves (leaves-the-battlefield abilities
    // look back, CR 603.10a).
    let mut token_copies = Vec::new();
    for card in victims {
        let object = simulation.state.object(*card)?;
        if object.abilities_removed {
            continue;
        }
        let definition = &simulation.definitions[card];
        for ability in &definition.abilities {
            let dies = ability
                .trigger
                .as_ref()
                .is_some_and(|trigger| trigger.event == TriggerEvent::Dies);
            if !dies {
                continue;
            }
            if ability.effects != [Effect::CreateArtifactTokenCopyOfSource]
                || !crate::ir::is_vaultborn_tyrant_card(definition)
            {
                bail!("a dies trigger other than Vaultborn Tyrant's has no goldfish runtime");
            }
            if !simulation.state.is_token(*card) {
                token_copies.push((object.controller, definition.clone()));
            }
        }
    }
    simulation.state.destroy_permanents(victims)?;
    if simulation.state.zone_of(simulation.commander)? == Zone::Graveyard(GOLDFISH_PLAYER) {
        simulation
            .state
            .move_card(simulation.commander, Zone::Command(GOLDFISH_PLAYER))?;
    }
    for (controller, mut definition) in token_copies {
        if !definition.card_types.contains(&CardType::Artifact) {
            definition.card_types.insert(0, CardType::Artifact);
        }
        let created = simulation
            .state
            .create_token(definition.name.clone(), controller)?;
        Arc::make_mut(&mut simulation.definitions).insert(created, definition.clone());
        // Vaultborn Tyrant is green; a token copy copies its mana cost, hence its color.
        simulation
            .token_colors
            .insert(created, vec![crate::ir::Color::Green]);
        simulation.state.apply_token_entry_animations(
            created,
            &definition,
            &simulation.definitions,
        )?;
    }
    unattach_illegal_equipment(simulation)?;
    put_illegal_auras_into_graveyards(simulation)
}

/// The game state after the vote resolves one way, entry triggers included, as the predictor
/// sees it (pending abilities below the vote are set aside: they are the same either way).
pub(super) fn portal_outcome_state(
    simulation: &Simulation,
    source: CardInstanceId,
    carnage: bool,
) -> Result<Simulation> {
    let mut outcome = simulation.clone();
    outcome.ability_stack.clear();
    let before = battlefield_objects(&outcome)?;
    apply_portal_outcome(&mut outcome, source, carnage)?;
    if outcome.outcome == GoldfishOutcome::TurnLimit {
        queue_entry_triggers(&mut outcome, &before)?;
        resolve_pending_abilities(&mut outcome)?;
    }
    Ok(outcome)
}

/// Predict every living player's vote, in vote order (starting with the goldfish, the
/// ability's controller). Each player votes sincerely for the outcome `choose_option` prefers
/// (homage first, so an indifferent player votes homage).
pub(super) fn predict_portal_votes(
    simulation: &Simulation,
    source: CardInstanceId,
) -> Result<Vec<PortalVote>> {
    let outcomes = [
        portal_outcome_state(simulation, source, false)?,
        portal_outcome_state(simulation, source, true)?,
    ];
    living_players_from(simulation, GOLDFISH_PLAYER)?
        .into_iter()
        .map(|player| {
            Ok(PortalVote {
                player,
                carnage: choose_option(&outcomes, player)? == 1,
            })
        })
        .collect()
}

/// Whether the votes elect carnage: strictly more carnage than homage votes.
pub(super) fn carnage_wins(votes: &[PortalVote]) -> bool {
    let carnage = votes.iter().filter(|vote| vote.carnage).count();
    carnage > votes.len() - carnage
}

/// Resolve Coercive Portal's upkeep vote in the live game: predict the votes, apply the
/// result, record it in the metrics. Returns whether carnage won.
pub(super) fn resolve_portal_vote(
    simulation: &mut Simulation,
    source: CardInstanceId,
) -> Result<bool> {
    let votes = predict_portal_votes(simulation, source)?;
    let carnage = carnage_wins(&votes);
    if carnage {
        simulation.metrics.portal_carnage += 1;
    } else {
        simulation.metrics.portal_homage += 1;
    }
    apply_portal_outcome(simulation, source, carnage)?;
    Ok(carnage)
}
