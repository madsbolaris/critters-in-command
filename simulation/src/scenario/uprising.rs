//! Executed scenarios for Garruk's Uprising's three ability shapes:
//!
//! - a ferocious ETB draw: "when this enters, if you control a creature with power N or
//!   greater, draw M cards" (`EntersBattlefield` trigger, intervening-if
//!   `ControlsCreatureWithPowerAtLeast(N)`, single `DrawCards`);
//! - a controlled creature keyword grant: "creatures you control have <keyword>[, ...]"
//!   (one `GrantKeywordToCreatures`, or Akroma's Memorial's set of distinct keywords for the
//!   same creatures);
//! - a controlled creature-enters draw: "whenever a creature with power N or greater you
//!   control enters, draw M cards" (`ControlledCreatureEnters`, single `DrawCards`).
//!
//! Every scenario runs in a registered world (real card instances with definitions) through
//! the engine's real entry paths (a permanent spell resolving, a put onto the battlefield, a
//! put-from-hand trigger resolving several creatures at once), so triggers are queued by
//! scanning abilities, never assumed. The whole shared game (zones, objects, draws) is
//! snapshotted, plus the probed permanent's characteristics for keyword grants, so the
//! thresholds, intervening-if timing, draw amount, controller filter, keyword, and duration
//! are all killed by executed behavior.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::activated::{world_card, world_definition};
use super::*;
use crate::ir::{
    Condition, ControllerPredicate, PermanentFilter, SearchLibraryFilter, Trigger, TriggerEvent,
    TriggerScope, TurnCondition,
};

/// What a world card is beyond its plain characteristics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UprisingRole {
    Plain,
    /// A 1/1 creature with "when this enters, put any number of creature cards from your hand
    /// onto the battlefield" (Ghalta's shape), so several creatures enter at once.
    Caller,
    /// A noncreature enchantment: "artifacts you control are <power>/<power> creatures during
    /// your turn" (a layer-4/7b animation), so an entering artifact's power comes from a
    /// continuous effect.
    Animator {
        power: i32,
    },
}

#[derive(Clone, Debug)]
pub struct UprisingCard {
    pub card: WorldCard,
    pub role: UprisingRole,
}

/// One scripted action. `World(i)` indexes `UprisingScenario::world`, `Source(i)` the copies
/// of the card under test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UprisingStep {
    /// Cast source copy `i` from player 0's hand; the permanent spell resolves and enters.
    CastSource(usize),
    /// Put source copy `i` onto the battlefield from player 0's hand (not cast).
    PutSource(usize),
    /// Cast world card `i` from its owner's hand; the spell resolves and enters.
    Cast(usize),
    /// Put world card `i` onto the battlefield under its owner's control (not cast).
    Put(usize),
    /// Put `amount` +1/+1 counters on world permanent `i`.
    AddCounters(usize, u32),
    /// Exile world permanent `i`.
    Exile(usize),
    /// Exile source copy `i`.
    ExileSource(usize),
    /// Source copy `i` loses all abilities.
    RemoveSourceAbilities(usize),
    /// Begin the upkeep and then the precombat main phase.
    BeginSteps,
    /// Resolve the whole stack.
    ResolveAll,
}

/// Whose characteristics are recorded in the snapshot after the script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UprisingProbe {
    World(usize),
    Source(usize),
}

#[derive(Clone, Debug)]
pub struct UprisingScenario {
    pub players: usize,
    pub active: usize,
    /// For each copy of the card under test (owned by player 0): whether it starts on the
    /// battlefield (otherwise in player 0's hand).
    pub sources_on_battlefield: Vec<bool>,
    pub world: Vec<UprisingCard>,
    pub steps: Vec<UprisingStep>,
    pub probe: Option<UprisingProbe>,
}

/// Thresholds and indexes of the card's family abilities.
#[derive(Clone, Copy, Debug, Default)]
struct Family {
    ferocious: Option<(usize, u8)>,
    grant: Option<usize>,
    creature_enters: Option<(usize, u8)>,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn is_uprising_family(ability: &Ability) -> bool {
    // Jacked Rabbit's Ravenous "if X is 5 or more" draw belongs to `xcost`.
    if ability
        .trigger
        .as_ref()
        .is_some_and(|trigger| matches!(trigger.condition, Some(Condition::XAtLeast(_))))
    {
        return false;
    }
    ability.effects.iter().any(|effect| {
        matches!(effect, Effect::GrantKeywordToCreatures { .. })
            || (matches!(effect, Effect::DrawCards { .. })
                && ability.trigger.as_ref().is_some_and(|trigger| {
                    // Unconditional ETB draws belong to the `etb_draw` family.
                    trigger.event == TriggerEvent::EntersBattlefield && trigger.condition.is_some()
                }))
    }) || ability.trigger.as_ref().is_some_and(|trigger| {
        matches!(trigger.event, TriggerEvent::ControlledCreatureEnters { .. })
            || (trigger.event == TriggerEvent::EntersBattlefield
                && matches!(
                    trigger.condition,
                    Some(Condition::ControlsCreatureWithPowerAtLeast(_))
                ))
    })
}

fn plain_metadata(ability: &Ability) -> bool {
    ability.cost == Cost::None
        && ability.activation_condition.is_none()
        && ability.targets.is_empty()
}

fn draws(ability: &Ability) -> bool {
    matches!(ability.effects.as_slice(), [Effect::DrawCards { amount }] if *amount > 0)
}

/// The family's abilities, or `None` if any family ability has an unsupported shape or a
/// kind appears twice.
fn family(card: &CardDefinition) -> Option<Family> {
    let mut family = Family::default();
    for (index, ability) in card.abilities.iter().enumerate() {
        if !is_uprising_family(ability) {
            continue;
        }
        if !plain_metadata(ability) {
            return None;
        }
        match (&ability.kind, &ability.trigger, ability.effects.as_slice()) {
            (
                AbilityKind::Triggered,
                Some(Trigger {
                    event: TriggerEvent::EntersBattlefield,
                    condition: Some(Condition::ControlsCreatureWithPowerAtLeast(power)),
                    scope: TriggerScope::Controller,
                }),
                _,
            ) if draws(ability) && *power > 0 && family.ferocious.is_none() => {
                family.ferocious = Some((index, *power));
            }
            (
                AbilityKind::Triggered,
                Some(Trigger {
                    event: TriggerEvent::ControlledCreatureEnters { minimum_power },
                    condition: None,
                    scope: TriggerScope::Controller,
                }),
                _,
            ) if draws(ability) && *minimum_power > 0 && family.creature_enters.is_none() => {
                family.creature_enters = Some((index, *minimum_power));
            }
            // One keyword (Garruk's Uprising) or a distinct-keyword set for the same
            // creatures (Akroma's Memorial).
            (AbilityKind::Static, None, effects)
                if crate::ir::is_keyword_grant_set(effects) && family.grant.is_none() =>
            {
                family.grant = Some(index);
            }
            _ => return None,
        }
    }
    Some(family)
}

fn creature(name: &str, power: i32, owner: usize, zone: WorldZone) -> UprisingCard {
    let mut card = world_card(name, vec![CardType::Creature], owner, zone);
    card.power = power;
    card.toughness = power.max(1);
    UprisingCard {
        card,
        role: UprisingRole::Plain,
    }
}

fn artifact(name: &str, power: i32, owner: usize, zone: WorldZone) -> UprisingCard {
    let mut card = world_card(name, vec![CardType::Artifact], owner, zone);
    card.power = power;
    card.toughness = power;
    UprisingCard {
        card,
        role: UprisingRole::Plain,
    }
}

fn caller(owner: usize) -> UprisingCard {
    let mut card = world_card("Caller", vec![CardType::Creature], owner, WorldZone::Hand);
    card.power = 1;
    card.toughness = 1;
    UprisingCard {
        card,
        role: UprisingRole::Caller,
    }
}

fn animator(power: i32) -> UprisingCard {
    UprisingCard {
        card: world_card(
            "Animator",
            vec![CardType::Enchantment],
            0,
            WorldZone::Battlefield,
        ),
        role: UprisingRole::Animator { power },
    }
}

/// Three cards in each player's library, so draws are observable.
fn libraries(players: usize) -> Vec<UprisingCard> {
    (0..players)
        .flat_map(|owner| {
            (0..3).map(move |index| UprisingCard {
                card: world_card(
                    &format!("Library {owner}-{index}"),
                    vec![CardType::Enchantment],
                    owner,
                    WorldZone::Library,
                ),
                role: UprisingRole::Plain,
            })
        })
        .collect()
}

/// A scenario whose world is `cards` (indexed from 0) followed by both players' libraries.
fn scenario(
    sources_on_battlefield: &[bool],
    cards: Vec<UprisingCard>,
    steps: &[UprisingStep],
) -> UprisingScenario {
    let mut world = cards;
    world.extend(libraries(2));
    UprisingScenario {
        players: 2,
        active: 0,
        sources_on_battlefield: sources_on_battlefield.to_vec(),
        world,
        steps: steps.to_vec(),
        probe: None,
    }
}

type Case = (String, UprisingScenario, Vec<&'static str>);

fn push(cases: &mut Vec<Case>, id: &str, case: UprisingScenario, nodes: &[&'static str]) {
    cases.push((id.to_owned(), case, nodes.to_vec()));
}

fn ferocious_cases(power: u8) -> Vec<Case> {
    use UprisingStep::*;
    use WorldZone::{Battlefield, Hand, Library};
    let big = i32::from(power);
    let small = big - 1;
    let mut cases = Vec::new();
    let nodes = ["trigger.enters", "condition.ferocious", "effect.draw"];
    push(
        &mut cases,
        "cast-with-big-creature-draws",
        scenario(
            &[false],
            vec![creature("Own Big", big, 0, Battlefield)],
            &[CastSource(0), ResolveAll],
        ),
        &nodes,
    );
    push(
        &mut cases,
        "put-with-bigger-creature-draws",
        scenario(
            &[false],
            vec![creature("Own Bigger", big + 1, 0, Battlefield)],
            &[PutSource(0), ResolveAll],
        ),
        &[nodes[0], nodes[1], nodes[2], "trigger.enters-any-way"],
    );
    push(
        &mut cases,
        "small-creature-no-trigger",
        scenario(
            &[false],
            vec![creature("Own Small", small, 0, Battlefield)],
            &[CastSource(0), ResolveAll],
        ),
        &["condition.ferocious", "condition.intervening-if"],
    );
    push(
        &mut cases,
        "opponent-big-creature-no-trigger",
        scenario(
            &[false],
            vec![
                creature("Own Small", small, 0, Battlefield),
                creature("Opponent Big", big, 1, Battlefield),
            ],
            &[CastSource(0), ResolveAll],
        ),
        &["condition.ferocious", "condition.controller"],
    );
    push(
        &mut cases,
        "noncreature-power-ignored",
        scenario(
            &[false],
            vec![artifact("Own Relic", big, 0, Battlefield)],
            &[CastSource(0), ResolveAll],
        ),
        &["condition.ferocious", "condition.creature"],
    );
    push(
        &mut cases,
        "counters-make-ferocious",
        scenario(
            &[false],
            vec![creature("Own Small", small, 0, Battlefield)],
            &[AddCounters(0, 1), CastSource(0), ResolveAll],
        ),
        &["condition.ferocious", "condition.current-power"],
    );
    push(
        &mut cases,
        "animated-artifact-makes-ferocious",
        scenario(
            &[false],
            vec![animator(big), artifact("Own Relic", 0, 0, Battlefield)],
            &[CastSource(0), ResolveAll],
        ),
        &["condition.ferocious", "condition.current-power"],
    );
    // CR 603.4: checked again on resolution.
    push(
        &mut cases,
        "big-creature-leaves-before-resolution-no-draw",
        scenario(
            &[false],
            vec![creature("Own Big", big, 0, Battlefield)],
            &[CastSource(0), Exile(0), ResolveAll],
        ),
        &["condition.intervening-if", "condition.resolution"],
    );
    push(
        &mut cases,
        "becomes-ferocious-after-entry-no-trigger",
        scenario(
            &[false],
            vec![creature("Own Small", small, 0, Battlefield)],
            &[CastSource(0), AddCounters(0, 1), ResolveAll],
        ),
        &["condition.intervening-if", "condition.trigger-time"],
    );
    push(
        &mut cases,
        "source-leaves-before-resolution-still-draws",
        scenario(
            &[false],
            vec![creature("Own Big", big, 0, Battlefield)],
            &[CastSource(0), ExileSource(0), ResolveAll],
        ),
        &["trigger.source-independent", "effect.draw"],
    );
    push(
        &mut cases,
        "empty-library-draw-attempted",
        {
            let mut case = scenario(
                &[false],
                vec![creature("Own Big", big, 0, Battlefield)],
                &[CastSource(0), ResolveAll],
            );
            case.world
                .retain(|card| !(card.card.zone == Library && card.card.owner == 0));
            case
        },
        &["effect.draw", "draw.empty-library"],
    );
    push(
        &mut cases,
        "put-on-opponent-turn-draws",
        {
            let mut case = scenario(
                &[false],
                vec![creature("Own Big", big, 0, Battlefield)],
                &[PutSource(0), ResolveAll],
            );
            case.active = 1;
            case
        },
        &["trigger.controller", "effect.draw"],
    );
    // Only entering triggers it.
    push(
        &mut cases,
        "already-on-battlefield-no-trigger",
        scenario(
            &[true],
            vec![
                creature("Own Big", big, 0, Battlefield),
                creature("Own Hand Small", small, 0, Hand),
            ],
            &[BeginSteps],
        ),
        &["trigger.enters-only"],
    );
    cases
}

fn creature_enters_cases(power: u8) -> Vec<Case> {
    use UprisingStep::*;
    use WorldZone::{Battlefield, Hand, Library};
    let big = i32::from(power);
    let small = big - 1;
    let mut cases = Vec::new();
    let nodes = ["trigger.creature-enters", "filter.power", "effect.draw"];
    push(
        &mut cases,
        "put-big-creature-draws",
        scenario(
            &[true],
            vec![creature("Hand Big", big, 0, Hand)],
            &[Put(0), ResolveAll],
        ),
        &nodes,
    );
    push(
        &mut cases,
        "put-bigger-creature-draws",
        scenario(
            &[true],
            vec![creature("Hand Bigger", big + 1, 0, Hand)],
            &[Put(0), ResolveAll],
        ),
        &nodes,
    );
    push(
        &mut cases,
        "cast-big-creature-draws",
        scenario(
            &[true],
            vec![creature("Hand Big", big, 0, Hand)],
            &[Cast(0), ResolveAll],
        ),
        &[nodes[0], nodes[2], "trigger.enters-any-way"],
    );
    push(
        &mut cases,
        "small-creature-no-trigger",
        scenario(
            &[true],
            vec![creature("Hand Small", small, 0, Hand)],
            &[Put(0), ResolveAll],
        ),
        &["filter.power"],
    );
    push(
        &mut cases,
        "noncreature-power-no-trigger",
        scenario(
            &[true],
            vec![artifact("Hand Relic", big, 0, Hand)],
            &[Put(0), ResolveAll],
        ),
        &["filter.creature"],
    );
    push(
        &mut cases,
        "opponent-big-creature-no-trigger",
        scenario(
            &[true],
            vec![creature("Opponent Hand Big", big, 1, Hand)],
            &[Put(0), ResolveAll],
        ),
        &["filter.controller"],
    );
    push(
        &mut cases,
        "own-creature-on-opponent-turn-draws",
        {
            let mut case = scenario(
                &[true],
                vec![creature("Hand Big", big, 0, Hand)],
                &[Put(0), ResolveAll],
            );
            case.active = 1;
            case
        },
        &["filter.controller", "trigger.any-turn"],
    );
    push(
        &mut cases,
        "simultaneous-entries-trigger-separately",
        scenario(
            &[true],
            vec![
                caller(0),
                creature("Hand Big", big, 0, Hand),
                creature("Hand Bigger", big + 1, 0, Hand),
                creature("Hand Small", small, 0, Hand),
            ],
            &[Put(0), ResolveAll],
        ),
        &["trigger.per-creature", "filter.power", "effect.draw"],
    );
    push(
        &mut cases,
        "second-copy-triggers-too",
        scenario(
            &[true, true],
            vec![creature("Hand Big", big, 0, Hand)],
            &[Put(0), ResolveAll],
        ),
        &["trigger.per-source", "effect.draw"],
    );
    push(
        &mut cases,
        "source-leaves-before-resolution-still-draws",
        scenario(
            &[true],
            vec![creature("Hand Big", big, 0, Hand)],
            &[Put(0), ExileSource(0), ResolveAll],
        ),
        &["trigger.source-independent", "effect.draw"],
    );
    push(
        &mut cases,
        "creature-leaves-before-resolution-still-draws",
        scenario(
            &[true],
            vec![creature("Hand Big", big, 0, Hand)],
            &[Put(0), Exile(0), ResolveAll],
        ),
        &["trigger.no-intervening-if", "effect.draw"],
    );
    push(
        &mut cases,
        "grows-after-entry-no-trigger",
        scenario(
            &[true],
            vec![creature("Hand Small", small, 0, Hand)],
            &[Put(0), AddCounters(0, 1), ResolveAll],
        ),
        &["filter.power", "trigger.entry-time"],
    );
    push(
        &mut cases,
        "animated-artifact-enters-draws",
        scenario(
            &[true],
            vec![animator(big), artifact("Hand Relic", 0, 0, Hand)],
            &[Put(1), ResolveAll],
        ),
        &["filter.power", "filter.current-characteristics"],
    );
    push(
        &mut cases,
        "source-abilities-removed-no-trigger",
        scenario(
            &[true],
            vec![creature("Hand Big", big, 0, Hand)],
            &[RemoveSourceAbilities(0), Put(0), ResolveAll],
        ),
        &["trigger.abilities-removed"],
    );
    push(
        &mut cases,
        "source-in-hand-no-trigger",
        scenario(
            &[false],
            vec![creature("Hand Big", big, 0, Hand)],
            &[Put(0), ResolveAll],
        ),
        &["trigger.battlefield-only"],
    );
    push(
        &mut cases,
        "empty-library-draw-attempted",
        {
            let mut case = scenario(
                &[true],
                vec![creature("Hand Big", big, 0, Hand)],
                &[Put(0), ResolveAll],
            );
            case.world
                .retain(|card| !(card.card.zone == Library && card.card.owner == 0));
            case
        },
        &["effect.draw", "draw.empty-library"],
    );
    // An entering creature already on the battlefield does not re-trigger at step starts.
    push(
        &mut cases,
        "creature-already-on-battlefield-no-trigger",
        scenario(
            &[true],
            vec![creature("Own Big", big, 0, Battlefield)],
            &[BeginSteps],
        ),
        &["trigger.enters-only"],
    );
    cases
}

fn grant_cases() -> Vec<Case> {
    use UprisingProbe::{Source, World};
    use UprisingStep::*;
    use WorldZone::{Battlefield, Hand};
    let mut cases = Vec::new();
    let probed = |sources: &[bool],
                  cards: Vec<UprisingCard>,
                  steps: &[UprisingStep],
                  probe: UprisingProbe,
                  active: usize| {
        let mut case = scenario(sources, cards, steps);
        case.probe = Some(probe);
        case.active = active;
        case
    };
    let nodes = ["effect.keyword-grant", "filter.controller"];
    let both = || {
        vec![
            creature("Own Creature", 2, 0, Battlefield),
            creature("Opponent Creature", 2, 1, Battlefield),
            artifact("Own Relic", 0, 0, Battlefield),
        ]
    };
    for (id, steps, probe, active, nodes) in [
        ("own-creature-has-keyword", vec![], World(0), 0, &nodes[..]),
        (
            "own-creature-on-opponent-turn-has-keyword",
            vec![],
            World(0),
            1,
            &nodes[..],
        ),
        (
            "opponent-creature-lacks-keyword",
            vec![],
            World(1),
            0,
            &nodes[..],
        ),
        (
            "own-noncreature-lacks-keyword",
            vec![],
            World(2),
            0,
            &["filter.creature"][..],
        ),
        (
            "source-itself-lacks-keyword",
            vec![],
            Source(0),
            0,
            &["filter.creature"][..],
        ),
        (
            "source-left-keyword-gone",
            vec![ExileSource(0)],
            World(0),
            0,
            &["duration.source"][..],
        ),
        (
            "source-abilities-removed-keyword-gone",
            vec![RemoveSourceAbilities(0)],
            World(0),
            0,
            &["duration.source", "effect.abilities-removed"][..],
        ),
    ] {
        push(
            &mut cases,
            id,
            probed(&[true], both(), &steps, probe, active),
            nodes,
        );
    }
    push(
        &mut cases,
        "source-in-hand-grants-nothing",
        probed(&[false], both(), &[], World(0), 0),
        &["duration.source"],
    );
    push(
        &mut cases,
        "source-enters-later-grants",
        probed(&[false], both(), &[PutSource(0), ResolveAll], World(0), 0),
        &["duration.source", "effect.keyword-grant"],
    );
    push(
        &mut cases,
        "entering-creature-gains-keyword",
        probed(
            &[true],
            vec![creature("Hand Creature", 2, 0, Hand)],
            &[Put(0), ResolveAll],
            World(0),
            0,
        ),
        &["effect.keyword-grant", "effect.continuous"],
    );
    push(
        &mut cases,
        "animated-artifact-gains-keyword",
        probed(
            &[true],
            vec![animator(3), artifact("Own Relic", 0, 0, Battlefield)],
            &[],
            World(1),
            0,
        ),
        &["effect.keyword-grant", "layer.after-animation"],
    );
    cases
}

/// Scenarios for the family's abilities, or `None` if any has an unsupported shape (fail
/// closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let family = family(card)?;
    let mut groups = Vec::new();
    if let Some((index, power)) = family.ferocious {
        groups.push((index, "ferocious", ferocious_cases(power)));
    }
    if let Some(index) = family.grant {
        groups.push((index, "grant", grant_cases()));
    }
    if let Some((index, power)) = family.creature_enters {
        groups.push((index, "creature-enters", creature_enters_cases(power)));
    }
    let mut scenarios = Vec::new();
    for (ability_index, family, cases) in groups {
        for (id, case, nodes) in cases {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-{family}-{id}"),
                ScenarioSetup::valid(ability_index, 0),
                ScenarioAction::Uprising { case },
                nodes.into_iter().map(str::to_owned).collect(),
            ));
        }
    }
    Some(scenarios)
}

fn uprising_definition(card: &UprisingCard) -> CardDefinition {
    let mut definition = world_definition(&card.card);
    match card.role {
        UprisingRole::Plain => {}
        UprisingRole::Caller => definition.abilities.push(Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::PutFromHandOntoBattlefield {
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Creature],
                    subtypes_any: vec![],
                    basic: None,
                },
                optional: true,
                tapped: false,
                maximum: None,
            }],
        }),
        UprisingRole::Animator { power } => definition.abilities.push(Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::AnimatePermanents {
                condition: TurnCondition::YourTurn,
                filter: PermanentFilter {
                    controller: ControllerPredicate::You,
                    token: false,
                    untapped: false,
                    card_types: vec![CardType::Artifact],
                    excluded_subtypes: vec![],
                    minimum_mana_value: None,
                },
                power,
                toughness: power,
                subtype: Subtype::Rabbit,
                keywords: vec![],
                combat_damage_draw: 0,
            }],
        }),
    }
    definition
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 32;

fn cast(
    state: &mut GameState,
    card: game::CardInstanceId,
    controller: usize,
) -> Result<Option<EngineError>, EngineError> {
    state
        .game
        .move_card(card, game::Zone::Stack)
        .map_err(EngineError::Game)?;
    state
        .game
        .object_mut(card)
        .map_err(EngineError::Game)?
        .controller = game::PlayerId::new(controller as u32);
    state.stack.push(crate::engine::StackObject {
        controller,
        source_id: 1,
        effects: vec![],
        spell_card: Some(card),
        targets: Vec::new(),
        target_specs: Vec::new(),
        intervening_if: None,
        source_colors: Vec::new(),
        x_value: None,
        reference: None,
        target_player: None,
        cant_be_countered: false,
    });
    state.events.push(Event::SpellPutOnStack(card, controller));
    state.sync_zone_counts()?;
    Ok(state.resolve_top(None).err())
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions and the probed characteristics.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &UprisingScenario,
) -> Result<(Option<EngineError>, Option<PermanentCharacteristics>), EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    let mut sources = Vec::new();
    for on_battlefield in &case.sources_on_battlefield {
        let zone = if *on_battlefield {
            game::Zone::Battlefield
        } else {
            game::Zone::Hand(player(0))
        };
        let id = state.register_card(card.clone(), 0, zone)?;
        if *on_battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        sources.push(id);
    }
    let mut world = Vec::with_capacity(case.world.len());
    for entry in &case.world {
        let zone = match entry.card.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.card.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.card.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.card.owner)),
        };
        let id = state.register_card(uprising_definition(entry), entry.card.owner, zone)?;
        if entry.card.zone == WorldZone::Battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        world.push(id);
    }
    state.active_player = case.active;
    state.game.turn.active_player = player(case.active);
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match *step {
            UprisingStep::CastSource(index) => cast(state, sources[index], 0)?,
            UprisingStep::PutSource(index) => state
                .enter_battlefield(sources[index], 0, game::EntryChoice::FirstLegal, false)
                .err(),
            UprisingStep::Cast(index) => cast(state, world[index], case.world[index].card.owner)?,
            UprisingStep::Put(index) => state
                .enter_battlefield(
                    world[index],
                    case.world[index].card.owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            UprisingStep::AddCounters(index, amount) => {
                *state
                    .game
                    .object_mut(world[index])
                    .map_err(EngineError::Game)?
                    .counters
                    .entry("+1/+1".into())
                    .or_default() += amount;
                state.sync_zone_counts()?;
                None
            }
            UprisingStep::Exile(index) => {
                state
                    .game
                    .move_card(world[index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            UprisingStep::ExileSource(index) => {
                state
                    .game
                    .move_card(sources[index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            UprisingStep::RemoveSourceAbilities(index) => {
                state
                    .game
                    .object_mut(sources[index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            UprisingStep::BeginSteps => {
                let mut error = None;
                for (phase, game_step, event) in [
                    (
                        game::Phase::Beginning,
                        game::Step::Upkeep,
                        TriggerEvent::Upkeep,
                    ),
                    (
                        game::Phase::PrecombatMain,
                        game::Step::Main,
                        TriggerEvent::BeginningOfFirstMain,
                    ),
                ] {
                    state.game.turn.phase = phase;
                    state.game.turn.step = game_step;
                    if let Err(failure) = state.begin_step(event) {
                        error = Some(failure);
                        break;
                    }
                    if let Some(failure) = resolve_all(state)? {
                        error = Some(failure);
                        break;
                    }
                }
                error
            }
            UprisingStep::ResolveAll => resolve_all(state)?,
        };
        if error.is_some() {
            return Ok((error, None));
        }
    }
    let probed = match case.probe {
        None => None,
        Some(probe) => {
            let card = match probe {
                UprisingProbe::World(index) => world[index],
                UprisingProbe::Source(index) => sources[index],
            };
            let id = state.legacy_object_id(card)?;
            Some(state.characteristics_for(&state.registered_sources(), id)?)
        }
    };
    Ok((None, probed))
}

fn resolve_all(state: &mut GameState) -> Result<Option<EngineError>, EngineError> {
    for _ in 0..MAX_RESOLUTIONS {
        if state.stack.is_empty() {
            return Ok(None);
        }
        if let Err(error) =
            state.resolve_top_with_search_choice(None, LibrarySearchChoice::FirstLegal)
        {
            return Ok(Some(error));
        }
    }
    Err(EngineError::Game(game::GameError::InvariantViolation(
        "Garruk's Uprising scenario exceeded its resolution bound".into(),
    )))
}

pub(super) fn execute(card: &CardDefinition, case: &UprisingScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    match run(&mut state, card, case) {
        Ok((error, probed)) => snapshot(&state, error, probed.as_ref()),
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

    /// Garruk's Uprising exactly as the extractor produces it from the pinned source.
    fn garruk() -> CardDefinition {
        crate::generated::garruks_uprising::definition().clone()
    }

    fn case_of<'a>(scenarios: &'a [Scenario], id: &str) -> &'a UprisingScenario {
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::Uprising { case } = &scenario.action else {
            panic!("{id} is not an Uprising scenario");
        };
        case
    }

    fn play(
        card: &CardDefinition,
        case: &UprisingScenario,
    ) -> (
        GameState,
        Option<EngineError>,
        Option<PermanentCharacteristics>,
    ) {
        let mut state = GameState::new(case.players);
        let (error, probed) = run(&mut state, card, case).expect("setup succeeds");
        (state, error, probed)
    }

    fn drawn(state: &GameState) -> usize {
        state
            .events
            .iter()
            .filter(|event| matches!(event, Event::CardDrawn(0)))
            .count()
    }

    #[test]
    fn garruk_family_has_all_three_shapes() {
        let family = family(&garruk()).expect("supported");
        assert_eq!(family.ferocious, Some((0, 4)));
        assert_eq!(family.grant, Some(1));
        assert_eq!(family.creature_enters, Some((2, 4)));
    }

    #[test]
    fn ferocious_etb_draws_only_with_a_big_creature_at_trigger_and_resolution() {
        let card = garruk();
        let scenarios = generate_scenarios(&card);
        for (suffix, expected) in [
            ("cast-with-big-creature-draws", 1),
            ("put-with-bigger-creature-draws", 1),
            ("small-creature-no-trigger", 0),
            ("opponent-big-creature-no-trigger", 0),
            ("noncreature-power-ignored", 0),
            ("counters-make-ferocious", 1),
            ("animated-artifact-makes-ferocious", 1),
            ("big-creature-leaves-before-resolution-no-draw", 0),
            ("becomes-ferocious-after-entry-no-trigger", 0),
            ("source-leaves-before-resolution-still-draws", 1),
            ("put-on-opponent-turn-draws", 1),
            ("already-on-battlefield-no-trigger", 0),
        ] {
            let (state, error, _) = play(
                &card,
                case_of(&scenarios, &format!("ability-0-ferocious-{suffix}")),
            );
            assert_eq!(error, None, "{suffix}");
            assert!(state.stack.is_empty(), "{suffix}");
            assert_eq!(drawn(&state), expected, "{suffix}: {:?}", state.events);
        }
        // Triggered but countered on resolution versus never triggered.
        let (state, _, _) = play(
            &card,
            case_of(
                &scenarios,
                "ability-0-ferocious-big-creature-leaves-before-resolution-no-draw",
            ),
        );
        assert!(state.events.contains(&Event::AbilityPutOnStack(0)));
        let (state, _, _) = play(
            &card,
            case_of(
                &scenarios,
                "ability-0-ferocious-becomes-ferocious-after-entry-no-trigger",
            ),
        );
        assert!(!state.events.contains(&Event::AbilityPutOnStack(0)));
        let (state, _, _) = play(
            &card,
            case_of(
                &scenarios,
                "ability-0-ferocious-empty-library-draw-attempted",
            ),
        );
        assert!(state.players[0].attempted_empty_draw);
    }

    #[test]
    fn creature_enters_draws_once_per_big_controlled_creature() {
        let card = garruk();
        let scenarios = generate_scenarios(&card);
        for (suffix, expected) in [
            ("put-big-creature-draws", 1),
            ("put-bigger-creature-draws", 1),
            ("cast-big-creature-draws", 1),
            ("small-creature-no-trigger", 0),
            ("noncreature-power-no-trigger", 0),
            ("opponent-big-creature-no-trigger", 0),
            ("own-creature-on-opponent-turn-draws", 1),
            ("simultaneous-entries-trigger-separately", 2),
            ("second-copy-triggers-too", 2),
            ("source-leaves-before-resolution-still-draws", 1),
            ("creature-leaves-before-resolution-still-draws", 1),
            ("grows-after-entry-no-trigger", 0),
            ("animated-artifact-enters-draws", 1),
            ("source-abilities-removed-no-trigger", 0),
            ("source-in-hand-no-trigger", 0),
            ("creature-already-on-battlefield-no-trigger", 0),
        ] {
            let (state, error, _) = play(
                &card,
                case_of(&scenarios, &format!("ability-2-creature-enters-{suffix}")),
            );
            assert_eq!(error, None, "{suffix}");
            assert!(state.stack.is_empty(), "{suffix}");
            assert_eq!(drawn(&state), expected, "{suffix}: {:?}", state.events);
        }
        // Each simultaneous big creature has its own trigger.
        let (state, _, _) = play(
            &card,
            case_of(
                &scenarios,
                "ability-2-creature-enters-simultaneous-entries-trigger-separately",
            ),
        );
        let triggers = state
            .events
            .iter()
            .filter(|event| **event == Event::AbilityPutOnStack(2))
            .count();
        assert_eq!(triggers, 2);
        let (state, _, _) = play(
            &card,
            case_of(
                &scenarios,
                "ability-2-creature-enters-empty-library-draw-attempted",
            ),
        );
        assert!(state.players[0].attempted_empty_draw);
    }

    #[test]
    fn keyword_grant_covers_only_controlled_creatures_while_present() {
        let card = garruk();
        let scenarios = generate_scenarios(&card);
        for (suffix, expected) in [
            ("own-creature-has-keyword", true),
            ("own-creature-on-opponent-turn-has-keyword", true),
            ("opponent-creature-lacks-keyword", false),
            ("own-noncreature-lacks-keyword", false),
            ("source-itself-lacks-keyword", false),
            ("source-left-keyword-gone", false),
            ("source-abilities-removed-keyword-gone", false),
            ("source-in-hand-grants-nothing", false),
            ("source-enters-later-grants", true),
            ("entering-creature-gains-keyword", true),
            ("animated-artifact-gains-keyword", true),
        ] {
            let (_, error, probed) = play(
                &card,
                case_of(&scenarios, &format!("ability-1-grant-{suffix}")),
            );
            assert_eq!(error, None, "{suffix}");
            let probed = probed.expect("probed");
            assert_eq!(probed.trample, expected, "{suffix}");
            assert!(!probed.flying && !probed.haste, "{suffix}");
        }
    }

    #[test]
    fn garruk_scenarios_verify_and_kill_every_mutation() {
        let card = garruk();
        let scenarios = generate_scenarios(&card);
        let uprising = scenarios
            .iter()
            .filter(|scenario| matches!(scenario.action, ScenarioAction::Uprising { .. }))
            .count();
        assert!(uprising >= 40, "{uprising}");
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(&card);
        for description in [
            "lower ferocious threshold",
            "raise ferocious threshold",
            "remove ferocious intervening-if",
            "ferocious ETB draws more",
            "ETB trigger fires at upkeep instead",
            "ETB trigger fires at first main phase instead",
            "ETB trigger fires on death instead",
            "remove ETB trigger",
            "ferocious ETB becomes creature-enters trigger",
            "lower creature-enters threshold",
            "raise creature-enters threshold",
            "creature-enters draws more",
            "creature-enters becomes an ETB trigger",
            "creature-enters fires at upkeep instead",
            "creature-enters gains a ferocious intervening-if",
            "remove creature-enters trigger",
            "change granted keyword",
            "grant keyword to every creature",
            "grant keyword to opponents' creatures",
            "remove creature keyword grant",
            "make creature keyword grant activated",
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
    fn unsupported_shapes_fail_closed_to_the_definition_only() {
        let base = garruk();
        let mutate = |index: usize, change: &dyn Fn(&mut Ability)| {
            let mut card = base.clone();
            change(&mut card.abilities[index]);
            card
        };
        let cards = [
            // An unconditional draw belongs to the ETB-draw family; with a
            // second draw it is supported by neither family.
            mutate(0, &|ability| {
                ability.trigger.as_mut().unwrap().condition = None;
                ability.effects.push(Effect::DrawCards { amount: 1 });
            }),
            mutate(0, &|ability| {
                ability.trigger.as_mut().unwrap().condition = Some(Condition::YourTurn)
            }),
            mutate(0, &|ability| {
                ability.trigger.as_mut().unwrap().scope = TriggerScope::EachPlayer
            }),
            mutate(0, &|ability| {
                ability.effects.push(Effect::DrawCards { amount: 1 })
            }),
            mutate(0, &|ability| {
                ability.effects = vec![Effect::DrawCards { amount: 0 }]
            }),
            mutate(0, &|ability| ability.cost = Cost::TapSource),
            mutate(1, &|ability| ability.kind = AbilityKind::Activated),
            mutate(1, &|ability| {
                ability.effects.push(Effect::DrawCards { amount: 1 })
            }),
            mutate(2, &|ability| {
                ability.trigger.as_mut().unwrap().condition =
                    Some(Condition::ControlsCreatureWithPowerAtLeast(4))
            }),
            mutate(2, &|ability| {
                ability.trigger.as_mut().unwrap().scope = TriggerScope::EachPlayer
            }),
            mutate(2, &|ability| ability.effects = vec![Effect::UntapSource]),
            mutate(2, &|ability| {
                ability.trigger.as_mut().unwrap().event =
                    TriggerEvent::ControlledCreatureEnters { minimum_power: 0 }
            }),
            mutate(2, &|ability| {
                ability.activation_condition = Some(Condition::YourTurn)
            }),
            {
                let mut card = base.clone();
                card.abilities.push(base.abilities[2].clone());
                card
            },
        ];
        for card in cards {
            let scenarios = generate_scenarios(&card);
            assert_eq!(scenarios.len(), 1, "{:?}", card.abilities);
            assert!(scenarios[0].expected.definition_json.is_some());
        }
    }

    /// Akroma's Memorial exactly as the extractor produces it from the pinned source.
    fn akroma() -> CardDefinition {
        crate::generated::akromas_memorial::definition().clone()
    }

    #[test]
    fn akroma_grants_every_keyword_only_to_controlled_creatures_while_present() {
        use crate::ir::Color;
        let card = akroma();
        let scenarios = generate_scenarios(&card);
        for (suffix, expected) in [
            ("own-creature-has-keyword", true),
            ("own-creature-on-opponent-turn-has-keyword", true),
            ("opponent-creature-lacks-keyword", false),
            ("own-noncreature-lacks-keyword", false),
            ("source-itself-lacks-keyword", false),
            ("source-left-keyword-gone", false),
            ("source-abilities-removed-keyword-gone", false),
            ("source-in-hand-grants-nothing", false),
            ("source-enters-later-grants", true),
            ("entering-creature-gains-keyword", true),
            ("animated-artifact-gains-keyword", true),
        ] {
            let (_, error, probed) = play(
                &card,
                case_of(&scenarios, &format!("ability-0-grant-{suffix}")),
            );
            assert_eq!(error, None, "{suffix}");
            let probed = probed.expect("probed");
            for (name, value) in [
                ("flying", probed.flying),
                ("first strike", probed.first_strike),
                ("vigilance", probed.vigilance),
                ("trample", probed.trample),
                ("haste", probed.haste),
            ] {
                assert_eq!(value, expected, "{suffix}: {name}");
            }
            let protection = if expected {
                vec![Color::Black, Color::Red]
            } else {
                vec![]
            };
            assert_eq!(probed.protection_from, protection, "{suffix}");
            assert!(!probed.reach && !probed.indestructible, "{suffix}");
        }
    }

    #[test]
    fn akroma_scenarios_verify_and_kill_every_mutation() {
        let card = akroma();
        let scenarios = generate_scenarios(&card);
        assert!(scenarios.len() > 11, "{}", scenarios.len());
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(&card);
        let count = |description: &str| {
            mutations
                .iter()
                .filter(|mutation| mutation.description == description)
                .count()
        };
        assert_eq!(count("drop one granted keyword"), 7);
        assert_eq!(count("change one granted keyword"), 7);
        for description in [
            "grant keyword set to every creature",
            "grant keyword set to opponents' creatures",
            "remove creature keyword set grant",
            "make creature keyword set grant activated",
        ] {
            assert_eq!(count(description), 1, "{description}");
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
    fn keyword_sets_with_duplicates_or_mixed_controllers_fail_closed() {
        let base = akroma();
        let mut duplicate = base.clone();
        duplicate.abilities[0]
            .effects
            .push(base.abilities[0].effects[0].clone());
        let mut mixed = base.clone();
        mixed.abilities[0].effects[1] = Effect::GrantKeywordToCreatures {
            keyword: Keyword::FirstStrike,
            controller: ControllerPredicate::Any,
        };
        let mut extra = base.clone();
        extra.abilities[0]
            .effects
            .push(Effect::DrawCards { amount: 1 });
        for card in [duplicate, mixed, extra] {
            assert!(card.validate().is_err(), "{:?}", card.abilities);
            assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
        }
    }
}
