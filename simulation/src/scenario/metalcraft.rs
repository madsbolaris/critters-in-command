//! Executed scenarios for Inventors' Fair's two metalcraft shapes:
//!
//! - a metalcraft upkeep life gain: "at the beginning of your upkeep, if you control N or more
//!   artifacts, you gain M life" (`Upkeep` trigger, controller scope, intervening-if
//!   `ControlsArtifactsAtLeast(N)`, single `ChangeLife` for the controller);
//! - a metalcraft tutor: "{G}, {T}, Sacrifice this: search your library for an artifact card,
//!   reveal it, put it into your hand, then shuffle. Activate only if you control N or more
//!   artifacts" (`ControlsArtifactsAtLeast(N)` activation restriction, generic mana, tap,
//!   sacrifice, single revealed artifact `SearchLibraryPutInHand`).
//!
//! Every scenario runs in a registered world (the card under test is registered first, so it
//! is the snapshot's source) through the engine's real paths: `begin_step` queues the upkeep
//! trigger by scanning abilities, `activate` checks the restriction and pays the costs, and
//! resolution searches the real library. The whole shared game (zones, objects, life, mana,
//! events including reveals and shuffles) is snapshotted, so the threshold, what counts as an
//! artifact, whose artifacts count, intervening-if timing, the life amount, every cost
//! component, the filter, reveal, and destination are all killed by executed behavior.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::activated::{world_card, world_definition};
use super::*;
use crate::ir::{AffectedPlayer, Condition, SearchLibraryFilter, TriggerEvent, TriggerScope};

/// One scripted action. `World(i)` arguments index `MetalcraftScenario::world`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetalcraftStep {
    /// Enter the active player's upkeep and queue its beginning-of-step triggers.
    Upkeep,
    /// Enter the active player's draw step and queue its beginning-of-step triggers.
    Draw,
    /// Add this much colorless mana to player 0's pool.
    Fund(u8),
    /// Player 0 activates the card's ability at this index.
    Activate(usize),
    /// Resolve the whole stack, searching with the scenario's choice.
    ResolveAll,
    /// Put world card `i` (in its owner's hand) onto the battlefield.
    Put(usize),
    /// Move world permanent `i` to its owner's graveyard.
    Remove(usize),
    /// The card under test loses all abilities.
    RemoveSourceAbilities,
}

#[derive(Clone, Debug)]
pub struct MetalcraftScenario {
    pub players: usize,
    pub active: usize,
    pub source_tapped: bool,
    pub world: Vec<WorldCard>,
    pub steps: Vec<MetalcraftStep>,
    pub choice: CardChoice,
}

/// True if the ability is gated by an artifact count (as a trigger's intervening-if or an
/// activation restriction), in any shape.
pub(super) fn is_metalcraft_family(ability: &Ability) -> bool {
    fn mentions(condition: Option<&Condition>) -> bool {
        match condition {
            Some(Condition::ControlsArtifactsAtLeast(_)) => true,
            Some(Condition::And(conditions) | Condition::Or(conditions)) => {
                conditions.iter().any(|condition| mentions(Some(condition)))
            }
            Some(Condition::Not(condition)) => mentions(Some(condition)),
            _ => false,
        }
    }
    mentions(ability.activation_condition.as_ref())
        || mentions(
            ability
                .trigger
                .as_ref()
                .and_then(|trigger| trigger.condition.as_ref()),
        )
}

#[derive(Clone, Copy, Debug, Default)]
struct Family {
    /// (ability index, artifact threshold, life gained)
    upkeep: Option<(usize, u8, i16)>,
    /// (ability index, artifact threshold, generic mana cost)
    tutor: Option<(usize, u8, u8)>,
}

fn upkeep_shape(ability: &Ability) -> Option<(u8, i16)> {
    let trigger = ability.trigger.as_ref()?;
    let Some(Condition::ControlsArtifactsAtLeast(count)) = trigger.condition else {
        return None;
    };
    let [
        Effect::ChangeLife {
            player: AffectedPlayer::Controller,
            amount,
        },
    ] = ability.effects.as_slice()
    else {
        return None;
    };
    (ability.kind == AbilityKind::Triggered
        && trigger.event == TriggerEvent::Upkeep
        && trigger.scope == TriggerScope::Controller
        && ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
        && count > 0
        && *amount > 0)
        .then_some((count, *amount))
}

fn tutor_shape(ability: &Ability) -> Option<(u8, u8)> {
    let Some(Condition::ControlsArtifactsAtLeast(count)) = ability.activation_condition else {
        return None;
    };
    let Cost::Composite(costs) = &ability.cost else {
        return None;
    };
    let [Cost::Mana(symbols), Cost::TapSource, Cost::SacrificeSource] = costs.as_slice() else {
        return None;
    };
    let mut generic = 0u8;
    for symbol in symbols {
        let ManaSymbol::Generic(amount) = symbol else {
            return None;
        };
        generic = generic.checked_add(*amount)?;
    }
    let [
        Effect::SearchLibraryPutInHand {
            filter:
                SearchLibraryFilter {
                    card_types,
                    subtypes_any,
                    basic: None,
                },
            reveal: true,
        },
    ] = ability.effects.as_slice()
    else {
        return None;
    };
    (ability.kind == AbilityKind::Activated
        && ability.trigger.is_none()
        && ability.targets.is_empty()
        && count > 0
        && generic > 0
        && card_types.as_slice() == [CardType::Artifact]
        && subtypes_any.is_empty())
    .then_some((count, generic))
}

fn family(card: &CardDefinition) -> Option<Family> {
    let mut family = Family::default();
    for (index, ability) in card.abilities.iter().enumerate() {
        if !is_metalcraft_family(ability) {
            continue;
        }
        if let Some((count, amount)) = upkeep_shape(ability)
            && family.upkeep.is_none()
        {
            family.upkeep = Some((index, count, amount));
        } else if let Some((count, generic)) = tutor_shape(ability)
            && family.tutor.is_none()
        {
            family.tutor = Some((index, count, generic));
        } else {
            return None;
        }
    }
    Some(family)
}

fn artifact(name: &str, owner: usize, zone: WorldZone) -> WorldCard {
    world_card(name, vec![CardType::Artifact], owner, zone)
}

/// `count` artifacts player 0 controls, named "Artifact 0", "Artifact 1", ...
fn artifacts(count: u8) -> Vec<WorldCard> {
    (0..count)
        .map(|index| artifact(&format!("Artifact {index}"), 0, WorldZone::Battlefield))
        .collect()
}

/// Nonartifact permanents player 0 controls: a creature, an enchantment, and a land.
fn nonartifacts() -> Vec<WorldCard> {
    [
        ("Bystander creature", CardType::Creature),
        ("Bystander enchantment", CardType::Enchantment),
        ("Bystander land", CardType::Land),
    ]
    .into_iter()
    .map(|(name, kind)| world_card(name, vec![kind], 0, WorldZone::Battlefield))
    .collect()
}

fn base(world: Vec<WorldCard>, steps: &[MetalcraftStep]) -> MetalcraftScenario {
    MetalcraftScenario {
        players: 2,
        active: 0,
        source_tapped: false,
        world,
        steps: steps.to_vec(),
        choice: CardChoice::FirstLegal,
    }
}

type Case = (String, MetalcraftScenario, Vec<&'static str>);

fn push(cases: &mut Vec<Case>, id: &str, case: MetalcraftScenario, nodes: &[&'static str]) {
    cases.push((id.to_owned(), case, nodes.to_vec()));
}

fn upkeep_cases(count: u8) -> Vec<Case> {
    use MetalcraftStep::*;
    let below = count - 1;
    let mut cases = Vec::new();
    let run = [Upkeep, ResolveAll];
    push(
        &mut cases,
        "exactly-threshold",
        base(artifacts(count), &run),
        &["trigger.upkeep", "condition.threshold", "effect.gain-life"],
    );
    push(
        &mut cases,
        "below-threshold",
        base(artifacts(below), &run),
        &["condition.threshold", "trigger.intervening-if"],
    );
    push(
        &mut cases,
        "above-threshold",
        base(artifacts(count + 2), &run),
        &["condition.threshold", "effect.gain-life"],
    );
    push(
        &mut cases,
        "no-permanents",
        base(vec![], &run),
        &["condition.threshold"],
    );
    let mut opponents = artifacts(below);
    opponents.extend((0..2).map(|index| {
        artifact(
            &format!("Opponent artifact {index}"),
            1,
            WorldZone::Battlefield,
        )
    }));
    push(
        &mut cases,
        "opponent-artifacts-do-not-count",
        base(opponents, &run),
        &["condition.controller"],
    );
    let mut mixed = artifacts(below);
    mixed.extend(nonartifacts());
    push(
        &mut cases,
        "nonartifacts-do-not-count",
        base(mixed, &run),
        &["condition.artifact-type"],
    );
    let mut creature = artifacts(below);
    creature.push(world_card(
        "Artifact creature",
        vec![CardType::Artifact, CardType::Creature],
        0,
        WorldZone::Battlefield,
    ));
    push(
        &mut cases,
        "artifact-creature-counts",
        base(creature, &run),
        &["condition.artifact-type"],
    );
    let mut opponent_turn = base(artifacts(count), &run);
    opponent_turn.active = 1;
    push(
        &mut cases,
        "opponent-upkeep",
        opponent_turn,
        &["trigger.scope"],
    );
    push(
        &mut cases,
        "draw-step",
        base(artifacts(count), &[Draw, ResolveAll]),
        &["trigger.upkeep"],
    );
    let mut tapped = base(artifacts(count), &run);
    tapped.source_tapped = true;
    push(&mut cases, "source-tapped", tapped, &["trigger.upkeep"]);
    push(
        &mut cases,
        "artifact-leaves-before-resolution",
        base(artifacts(count), &[Upkeep, Remove(0), ResolveAll]),
        &["trigger.resolution-recheck"],
    );
    let mut late = artifacts(below);
    late.push(artifact("Late artifact", 0, WorldZone::Hand));
    push(
        &mut cases,
        "artifact-enters-before-resolution",
        base(late, &[Upkeep, Put(usize::from(below)), ResolveAll]),
        &["trigger.intervening-if"],
    );
    push(
        &mut cases,
        "on-stack",
        base(artifacts(count), &[Upkeep]),
        &["trigger.upkeep", "timing.stack"],
    );
    push(
        &mut cases,
        "abilities-removed",
        base(
            artifacts(count),
            &[RemoveSourceAbilities, Upkeep, ResolveAll],
        ),
        &["trigger.upkeep"],
    );
    cases
}

/// Library contents for player 0 (and one card for player 1), appended after `prefix`.
/// Returns the world and the index of the plain artifact card.
fn tutor_world(prefix: Vec<WorldCard>) -> (Vec<WorldCard>, usize) {
    let mut world = prefix;
    let target = world.len();
    world.push(artifact("Library artifact", 0, WorldZone::Library));
    world.push(world_card(
        "Library artifact creature",
        vec![CardType::Artifact, CardType::Creature],
        0,
        WorldZone::Library,
    ));
    world.push(world_card(
        "Library creature",
        vec![CardType::Creature],
        0,
        WorldZone::Library,
    ));
    let mut land = world_card(
        "Library basic land",
        vec![CardType::Land],
        0,
        WorldZone::Library,
    );
    land.basic = true;
    land.mana_value = 0;
    world.push(land);
    world.push(artifact("Opponent library artifact", 1, WorldZone::Library));
    (world, target)
}

fn tutor_cases(ability_index: usize, count: u8, generic: u8) -> Vec<Case> {
    use MetalcraftStep::*;
    let below = count - 1;
    let activate = [Fund(generic), Activate(ability_index), ResolveAll];
    let mut cases = Vec::new();
    let with = |prefix: Vec<WorldCard>, steps: &[MetalcraftStep]| {
        let (world, target) = tutor_world(prefix);
        let mut case = base(world, steps);
        case.choice = CardChoice::Select(vec![target]);
        (case, target)
    };
    let (valid, target) = with(artifacts(count), &activate);
    push(
        &mut cases,
        "valid",
        valid.clone(),
        &[
            "condition.threshold",
            "cost.mana",
            "cost.tap",
            "cost.sacrifice",
            "effect.search",
            "effect.reveal",
            "effect.hand",
        ],
    );
    let mut first_legal = valid.clone();
    first_legal.choice = CardChoice::FirstLegal;
    push(&mut cases, "first-legal", first_legal, &["effect.filter"]);
    push(
        &mut cases,
        "select-artifact-creature",
        {
            let mut case = valid.clone();
            case.choice = CardChoice::Select(vec![target + 1]);
            case
        },
        &["effect.filter"],
    );
    for (suffix, offset) in [("select-creature", 2), ("select-basic-land", 3)] {
        let mut case = valid.clone();
        case.choice = CardChoice::Select(vec![target + offset]);
        push(&mut cases, suffix, case, &["effect.filter"]);
    }
    let mut foreign = valid.clone();
    foreign.choice = CardChoice::Select(vec![target + 4]);
    push(
        &mut cases,
        "select-opponent-card",
        foreign,
        &["effect.zone-owner"],
    );
    let mut decline = valid.clone();
    decline.choice = CardChoice::Decline;
    push(
        &mut cases,
        "decline",
        decline,
        &["effect.optional", "effect.shuffle"],
    );
    let mut none = artifacts(count);
    none.push(world_card(
        "Library creature",
        vec![CardType::Creature],
        0,
        WorldZone::Library,
    ));
    let mut no_artifact = base(none, &activate);
    no_artifact.choice = CardChoice::FirstLegal;
    push(
        &mut cases,
        "no-artifact-in-library",
        no_artifact,
        &["effect.filter", "effect.optional"],
    );
    push(
        &mut cases,
        "below-threshold",
        with(artifacts(below), &activate).0,
        &["condition.threshold", "restriction.activation"],
    );
    push(
        &mut cases,
        "above-threshold",
        with(artifacts(count + 2), &activate).0,
        &["condition.threshold"],
    );
    let mut opponents = artifacts(below);
    opponents.extend((0..2).map(|index| {
        artifact(
            &format!("Opponent artifact {index}"),
            1,
            WorldZone::Battlefield,
        )
    }));
    push(
        &mut cases,
        "opponent-artifacts-do-not-count",
        with(opponents, &activate).0,
        &["condition.controller"],
    );
    let mut mixed = artifacts(below);
    mixed.extend(nonartifacts());
    push(
        &mut cases,
        "nonartifacts-do-not-count",
        with(mixed, &activate).0,
        &["condition.artifact-type"],
    );
    let mut creature = artifacts(below);
    creature.push(world_card(
        "Artifact creature",
        vec![CardType::Artifact, CardType::Creature],
        0,
        WorldZone::Battlefield,
    ));
    push(
        &mut cases,
        "artifact-creature-counts",
        with(creature, &activate).0,
        &["condition.artifact-type"],
    );
    push(
        &mut cases,
        "artifact-leaves-in-response",
        with(
            artifacts(count),
            &[
                Fund(generic),
                Activate(ability_index),
                Remove(0),
                ResolveAll,
            ],
        )
        .0,
        &["restriction.activation-only"],
    );
    push(
        &mut cases,
        "short-mana",
        with(
            artifacts(count),
            &[Fund(generic - 1), Activate(ability_index), ResolveAll],
        )
        .0,
        &["cost.mana"],
    );
    push(
        &mut cases,
        "extra-mana",
        with(
            artifacts(count),
            &[Fund(generic + 1), Activate(ability_index), ResolveAll],
        )
        .0,
        &["cost.mana"],
    );
    let mut tapped = valid.clone();
    tapped.source_tapped = true;
    push(&mut cases, "source-tapped", tapped, &["cost.tap"]);
    push(
        &mut cases,
        "on-stack",
        with(artifacts(count), &[Fund(generic), Activate(ability_index)]).0,
        &["timing.stack", "cost.sacrifice"],
    );
    push(
        &mut cases,
        "twice",
        with(
            artifacts(count),
            &[
                Fund(generic.saturating_mul(2)),
                Activate(ability_index),
                ResolveAll,
                Activate(ability_index),
                ResolveAll,
            ],
        )
        .0,
        &["cost.sacrifice"],
    );
    let mut opponent_turn = valid.clone();
    opponent_turn.active = 1;
    push(
        &mut cases,
        "opponent-turn",
        opponent_turn,
        &["timing.instant-speed"],
    );
    push(
        &mut cases,
        "abilities-removed",
        with(
            artifacts(count),
            &[
                RemoveSourceAbilities,
                Fund(generic),
                Activate(ability_index),
                ResolveAll,
            ],
        )
        .0,
        &["restriction.abilities-removed"],
    );
    cases
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let family = family(card)?;
    let mut groups = Vec::new();
    if let Some((index, count, _)) = family.upkeep {
        groups.push((index, "metalcraft-upkeep", upkeep_cases(count)));
    }
    if let Some((index, count, generic)) = family.tutor {
        groups.push((
            index,
            "metalcraft-tutor",
            tutor_cases(index, count, generic),
        ));
    }
    let mut scenarios = Vec::new();
    for (ability_index, family, cases) in groups {
        for (id, case, nodes) in cases {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-{family}-{id}"),
                ScenarioSetup::valid(ability_index, 0),
                ScenarioAction::Metalcraft { case },
                nodes.into_iter().map(str::to_owned).collect(),
            ));
        }
    }
    Some(scenarios)
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 32;

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &MetalcraftScenario,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    let source = state.register_card(card.clone(), 0, game::Zone::Battlefield)?;
    {
        let object = state.game.object_mut(source).map_err(EngineError::Game)?;
        object.summoning_sick = false;
        object.tapped = case.source_tapped;
    }
    let mut world = Vec::with_capacity(case.world.len());
    for entry in &case.world {
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let id = state.register_card(world_definition(entry), entry.owner, zone)?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.tapped = entry.tapped;
            object.summoning_sick = false;
        }
        world.push(id);
    }
    state.active_player = case.active;
    state.game.turn.active_player = player(case.active);
    state.sync_zone_counts()?;
    let choice = match &case.choice {
        CardChoice::FirstLegal => LibrarySearchChoice::FirstLegal,
        CardChoice::Decline => LibrarySearchChoice::Decline,
        CardChoice::Select(indexes) => {
            LibrarySearchChoice::Select(indexes.iter().map(|index| world[*index]).collect())
        }
    };
    for step in &case.steps {
        let error = match *step {
            MetalcraftStep::Upkeep | MetalcraftStep::Draw => {
                let (game_step, event) = if *step == MetalcraftStep::Upkeep {
                    (game::Step::Upkeep, TriggerEvent::Upkeep)
                } else {
                    (game::Step::Draw, TriggerEvent::Draw)
                };
                state.game.turn.phase = game::Phase::Beginning;
                state.game.turn.step = game_step;
                state.begin_step(event).err()
            }
            MetalcraftStep::Fund(amount) => {
                *state.players[0]
                    .mana
                    .entry(ColoredMana::Colorless)
                    .or_default() += amount;
                state
                    .game
                    .player_mut(player(0))
                    .map_err(EngineError::Game)?
                    .add_mana(game::Mana::Colorless, u32::from(amount))
                    .map_err(EngineError::Game)?;
                None
            }
            MetalcraftStep::Activate(index) => {
                let source_id = state.legacy_object_id(source)?;
                state
                    .activate(card, index, 0, source_id, &[], &[], None)
                    .err()
            }
            MetalcraftStep::ResolveAll => {
                let mut error = None;
                let mut resolved = 0;
                while !state.stack.is_empty() {
                    if resolved == MAX_RESOLUTIONS {
                        return Err(EngineError::Game(game::GameError::InvariantViolation(
                            "metalcraft scenario exceeded its resolution bound".into(),
                        )));
                    }
                    resolved += 1;
                    if let Err(failure) = state.resolve_top_with_search_choice(None, choice.clone())
                    {
                        error = Some(failure);
                        break;
                    }
                }
                error
            }
            MetalcraftStep::Put(index) => state
                .enter_battlefield(
                    world[index],
                    case.world[index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            MetalcraftStep::Remove(index) => {
                state
                    .game
                    .move_card(
                        world[index],
                        game::Zone::Graveyard(player(case.world[index].owner)),
                    )
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            MetalcraftStep::RemoveSourceAbilities => {
                state
                    .game
                    .object_mut(source)
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
        };
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &MetalcraftScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    match run(&mut state, card, case) {
        Ok(error) => snapshot(&state, error, None),
        Err(setup) => {
            let mut result = snapshot(&state, None, None);
            result.activation_error = Some(format!("setup: {setup:?}"));
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    fn fair() -> CardDefinition {
        crate::generated::inventors_fair::definition().clone()
    }

    fn expected<'a>(scenarios: &'a [Scenario], suffix: &str) -> &'a ScenarioSnapshot {
        &scenarios
            .iter()
            .find(|scenario| scenario.id.ends_with(suffix))
            .unwrap_or_else(|| panic!("missing {suffix}"))
            .expected
    }

    #[test]
    fn upkeep_gains_life_only_with_metalcraft_at_trigger_and_resolution() {
        let scenarios = generate_scenarios(&fair());
        let life = |suffix: &str| expected(&scenarios, suffix).life_totals.clone();
        let start = life("upkeep-no-permanents")[0];
        for (suffix, gained) in [
            ("upkeep-exactly-threshold", 1),
            ("upkeep-above-threshold", 1),
            ("upkeep-artifact-creature-counts", 1),
            ("upkeep-source-tapped", 1),
            ("upkeep-below-threshold", 0),
            ("upkeep-opponent-artifacts-do-not-count", 0),
            ("upkeep-nonartifacts-do-not-count", 0),
            ("upkeep-opponent-upkeep", 0),
            ("upkeep-draw-step", 0),
            ("upkeep-artifact-leaves-before-resolution", 0),
            ("upkeep-artifact-enters-before-resolution", 0),
            ("upkeep-abilities-removed", 0),
            ("upkeep-on-stack", 0),
        ] {
            assert_eq!(life(suffix), [start + gained, start], "{suffix}");
        }
        assert_eq!(expected(&scenarios, "upkeep-on-stack").stack_depth, 1);
    }

    #[test]
    fn tutor_requires_metalcraft_on_activation_only_and_pays_every_cost() {
        let scenarios = generate_scenarios(&fair());
        let error = |suffix: &str| expected(&scenarios, suffix).activation_error.clone();
        for suffix in [
            "tutor-valid",
            "tutor-first-legal",
            "tutor-select-artifact-creature",
            "tutor-above-threshold",
            "tutor-artifact-creature-counts",
            "tutor-artifact-leaves-in-response",
            "tutor-extra-mana",
            "tutor-opponent-turn",
        ] {
            let snapshot = expected(&scenarios, suffix);
            assert_eq!(snapshot.activation_error, None, "{suffix}");
            assert_eq!(snapshot.hand_cards, 1, "{suffix}");
            assert!(
                snapshot.events.iter().any(|event| matches!(
                    event,
                    Event::LibrarySearchResolved { selected, revealed, shuffled: true }
                        if selected.len() == 1 && revealed == selected
                )),
                "{suffix}"
            );
        }
        for suffix in [
            "tutor-below-threshold",
            "tutor-opponent-artifacts-do-not-count",
            "tutor-nonartifacts-do-not-count",
        ] {
            assert_eq!(
                error(suffix).as_deref(),
                Some("ActivationConditionNotMet"),
                "{suffix}"
            );
        }
        assert_eq!(error("tutor-short-mana").as_deref(), Some("CannotPayMana"));
        assert!(error("tutor-source-tapped").is_some());
        assert!(error("tutor-abilities-removed").is_some());
        // Sacrificed by the first activation: the second cannot be activated.
        assert!(error("tutor-twice").is_some());
        assert_eq!(expected(&scenarios, "tutor-twice").hand_cards, 1);
        for suffix in [
            "tutor-select-creature",
            "tutor-select-basic-land",
            "tutor-select-opponent-card",
        ] {
            assert!(
                error(suffix).unwrap().contains("InvalidLibrarySearch"),
                "{suffix}"
            );
        }
        for suffix in ["tutor-decline", "tutor-no-artifact-in-library"] {
            let snapshot = expected(&scenarios, suffix);
            assert_eq!(snapshot.activation_error, None, "{suffix}");
            assert_eq!(snapshot.hand_cards, 0, "{suffix}");
        }
        let on_stack = expected(&scenarios, "tutor-on-stack");
        assert_eq!(on_stack.stack_depth, 1);
        assert!(on_stack.mana.iter().all(|(_, amount)| *amount == 0));
        assert_eq!(
            expected(&scenarios, "tutor-extra-mana").mana,
            [(ColoredMana::Colorless, 1)]
        );
    }

    #[test]
    fn inventors_fair_scenarios_verify_and_kill_every_mutation() {
        let card = fair();
        let scenarios = generate_scenarios(&card);
        let metalcraft = scenarios
            .iter()
            .filter(|scenario| matches!(scenario.action, ScenarioAction::Metalcraft { .. }))
            .count();
        assert!(metalcraft >= 30, "{metalcraft}");
        // The mana ability keeps its own executed scenarios.
        assert!(
            scenarios
                .iter()
                .any(|scenario| scenario.id.starts_with("ability-1-"))
        );
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(&card);
        for description in [
            "lower metalcraft upkeep threshold",
            "raise metalcraft upkeep threshold",
            "remove metalcraft intervening-if",
            "metalcraft upkeep triggers on every player's upkeep",
            "metalcraft upkeep gains more life",
            "metalcraft upkeep loses life instead",
            "metalcraft upkeep gives life to opponents",
            "lower metalcraft activation threshold",
            "raise metalcraft activation threshold",
            "metalcraft restriction becomes ferocious",
            "remove activation condition",
            "remove composite cost component",
            "increase activation generic cost",
            "decrease activation generic cost",
            "change card-type filter",
            "invert search-to-hand reveal",
            "make activated effect a mana ability",
            "trigger at the other beginning-phase step",
        ] {
            assert!(
                mutations
                    .iter()
                    .any(|mutation| mutation.description == description),
                "missing mutation {description}"
            );
        }
        let survivors = mutations
            .iter()
            .filter(|mutation| {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios[..]
                };
                verify_scenarios(&mutation.card, suite).is_empty()
            })
            .map(|mutation| mutation.description)
            .collect::<Vec<_>>();
        assert!(survivors.is_empty(), "{survivors:?}");
    }

    #[test]
    fn unsupported_metalcraft_shapes_fail_closed_to_the_definition_only() {
        let base = fair();
        let mutate = |index: usize, change: &dyn Fn(&mut Ability)| {
            let mut card = base.clone();
            change(&mut card.abilities[index]);
            card
        };
        for card in [
            mutate(0, &|ability| {
                ability.trigger.as_mut().unwrap().event = TriggerEvent::Draw
            }),
            mutate(0, &|ability| {
                ability.trigger.as_mut().unwrap().scope = TriggerScope::EachPlayer
            }),
            mutate(0, &|ability| {
                ability.effects = vec![Effect::DrawCards { amount: 1 }]
            }),
            mutate(2, &|ability| ability.cost = Cost::TapSource),
            mutate(2, &|ability| {
                ability.effects = vec![Effect::SearchLibraryPutInHand {
                    filter: SearchLibraryFilter {
                        card_types: vec![CardType::Creature],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: true,
                }]
            }),
            mutate(2, &|ability| {
                ability.activation_condition = Some(Condition::Not(Box::new(
                    Condition::ControlsArtifactsAtLeast(3),
                )))
            }),
        ] {
            assert!(generate(&card).is_none(), "{:?}", card.abilities);
            assert_eq!(generate_scenarios(&card).len(), 1);
        }
    }
}
