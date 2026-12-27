//! Executed scenarios for the characteristic-defining power/toughness creatures, run in a
//! registered world (real card instances with definitions) through the engine's real entry
//! path and its layered characteristics:
//!
//! - Burrowguard Mentor (`ir::is_burrowguard_mentor_card`): its power and toughness are each
//!   the number of creatures its controller controls (itself included); artifacts, lands, and
//!   other players' creatures don't count, and the count follows the battlefield.
//! - Regal Bunnicorn (`ir::is_regal_bunnicorn_card`): its power and toughness are each the
//!   number of nonland permanents its controller controls (itself included).
//!
//! Every case probes the first world card under test on the battlefield, so the snapshot
//! records its current power/toughness and types, with the whole shared game and every engine
//! event, so each mutation is killed by executed behavior. Unsupported shapes fail closed:
//! `generate` returns `None`, which leaves only the definition scenario.

use super::*;

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdaRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// "Green Bear": a {1}{G} 2/2 green creature.
    GreenBear,
    /// "Stone": a {1} noncreature artifact.
    Stone,
    /// A basic Forest.
    Forest,
}

/// One world card, on the battlefield under `controller`'s control from the start
/// (`start: true`) or put onto the battlefield by a `Put` step later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CdaCard {
    pub role: CdaRole,
    pub controller: usize,
    pub start: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CdaStep {
    /// World card `index` (not yet on the battlefield) is put onto the battlefield.
    Put { index: usize },
    /// World card `index` gets +N/+N until end of turn (a resolving pump, layer 7c).
    Boost { index: usize, amount: i32 },
}

#[derive(Clone, Debug)]
pub struct CdaScenario {
    pub world: Vec<CdaCard>,
    pub steps: Vec<CdaStep>,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_cda_power_toughness_part(ability)
}

/// True if the card is one of this family's whole-card shapes.
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    crate::ir::is_cda_power_toughness_card(card)
}

fn role_definition(card: &CardDefinition, role: CdaRole) -> CardDefinition {
    let plain = |name: &str, cost: Vec<ManaSymbol>, card_types, subtypes, power, toughness| {
        CardDefinition {
            name: name.into(),
            mana_cost: cost,
            supertypes: vec![],
            card_types,
            subtypes,
            power,
            toughness,
            abilities: vec![],
            other_face: None,
        }
    };
    match role {
        CdaRole::UnderTest => card.clone(),
        CdaRole::GreenBear => plain(
            "Green Bear",
            vec![ManaSymbol::Generic(1), ManaSymbol::Green],
            vec![CardType::Creature],
            vec![],
            2,
            2,
        ),
        CdaRole::Stone => plain(
            "Stone",
            vec![ManaSymbol::Generic(1)],
            vec![CardType::Artifact],
            vec![],
            0,
            0,
        ),
        CdaRole::Forest => CardDefinition {
            supertypes: vec![crate::ir::Supertype::Basic],
            ..plain(
                "Forest",
                vec![],
                vec![CardType::Land],
                vec![Subtype::Forest],
                0,
                0,
            )
        },
    }
}

type Case = (&'static str, CdaScenario, Vec<&'static str>);

fn on(role: CdaRole, controller: usize) -> CdaCard {
    CdaCard {
        role,
        controller,
        start: true,
    }
}

fn later(role: CdaRole, controller: usize) -> CdaCard {
    CdaCard {
        role,
        controller,
        start: false,
    }
}

fn case(world: Vec<CdaCard>, steps: Vec<CdaStep>) -> CdaScenario {
    CdaScenario { world, steps }
}

fn cases() -> Vec<Case> {
    use CdaRole::{Forest, GreenBear, Stone, UnderTest};
    vec![
        (
            "alone-counts-itself",
            case(vec![on(UnderTest, 0)], vec![]),
            vec!["the source counts itself: 1/1 alone"],
        ),
        (
            "counts-your-creatures",
            case(
                vec![on(UnderTest, 0), on(GreenBear, 0), on(GreenBear, 0)],
                vec![],
            ),
            vec!["each creature you control counts"],
        ),
        (
            "artifact",
            case(vec![on(UnderTest, 0), on(Stone, 0)], vec![]),
            vec!["a noncreature artifact you control (nonland permanent)"],
        ),
        (
            "lands-dont-count",
            case(vec![on(UnderTest, 0), on(Forest, 0), on(Forest, 0)], vec![]),
            vec!["lands you control never count"],
        ),
        (
            "opponents-permanents-dont-count",
            case(
                vec![on(UnderTest, 0), on(GreenBear, 1), on(Stone, 1)],
                vec![],
            ),
            vec!["other players' permanents never count"],
        ),
        (
            "count-follows-battlefield",
            case(
                vec![on(UnderTest, 0), later(GreenBear, 0), later(Stone, 0)],
                vec![CdaStep::Put { index: 1 }, CdaStep::Put { index: 2 }],
            ),
            vec!["permanents entering later change the count continuously"],
        ),
        (
            "pump-applies-on-top",
            case(
                vec![on(UnderTest, 0), on(GreenBear, 0)],
                vec![CdaStep::Boost {
                    index: 0,
                    amount: 3,
                }],
            ),
            vec!["a +N/+N pump (layer 7c) applies on top of the defined base"],
        ),
        (
            "two-copies-count-each-other",
            case(vec![on(UnderTest, 0), on(UnderTest, 0)], vec![]),
            vec!["two copies count each other (no recursion)"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    if !owns_card(card) {
        if card.abilities.iter().any(owns_ability) {
            return None;
        }
        return Some(vec![]);
    }
    Some(
        cases()
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("cda-power-toughness-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::CdaPowerToughness { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn step(
    state: &mut GameState,
    step: &CdaStep,
    world: &[game::CardInstanceId],
) -> Result<Option<EngineError>, EngineError> {
    Ok(match step {
        CdaStep::Put { index } => state
            .enter_battlefield(world[*index], 0, game::EntryChoice::FirstLegal, false)
            .err(),
        CdaStep::Boost { index, amount } => state
            .game
            .boost_until_end_of_turn(world[*index], *amount, *amount)
            .map_err(EngineError::Game)
            .err(),
    })
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &CdaScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<(Option<EngineError>, Option<PermanentCharacteristics>), EngineError> {
    for entry in &case.world {
        let owner = game::PlayerId::new(entry.controller as u32);
        let zone = if entry.start {
            game::Zone::Battlefield
        } else {
            game::Zone::Hand(owner)
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.controller, zone, false)?;
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for entry in &case.steps {
        let error = step(state, entry, world)?;
        if error.is_some() {
            return Ok((error, None));
        }
    }
    let probe = world[0];
    let probed = if state.game.zone_of(probe) == Ok(game::Zone::Battlefield) {
        let id = state.legacy_object_id(probe)?;
        Some(state.characteristics_for(&state.registered_sources(), id)?)
    } else {
        None
    };
    Ok((None, probed))
}

pub(super) fn execute(card: &CardDefinition, case: &CdaScenario) -> ScenarioSnapshot {
    let players = 1 + case
        .world
        .iter()
        .map(|entry| entry.controller)
        .max()
        .unwrap_or(0)
        .max(1);
    let mut state = GameState::new(players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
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

    fn probe(card: &CardDefinition, id: &str) -> (Option<i32>, Option<i32>) {
        let scenarios = generate_scenarios(card);
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("cda-power-toughness-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(scenario.expected.activation_error, None, "{id}");
        (
            scenario.expected.permanent_power,
            scenario.expected.permanent_toughness,
        )
    }

    fn mentor() -> CardDefinition {
        crate::generated::burrowguard_mentor::definition().clone()
    }

    fn bunnicorn() -> CardDefinition {
        crate::generated::regal_bunnicorn::definition().clone()
    }

    #[test]
    fn shapes_match_generated_definitions() {
        assert!(crate::ir::is_burrowguard_mentor_card(&mentor()));
        assert!(crate::ir::is_regal_bunnicorn_card(&bunnicorn()));
        assert_eq!(mentor().validate(), Ok(()));
        assert_eq!(bunnicorn().validate(), Ok(()));
    }

    #[test]
    fn power_toughness_follow_their_counts() {
        // (case, Burrowguard Mentor, Regal Bunnicorn)
        for (id, mentor_size, bunnicorn_size) in [
            ("alone-counts-itself", 1, 1),
            ("counts-your-creatures", 3, 3),
            ("artifact", 1, 2),
            ("lands-dont-count", 1, 1),
            ("opponents-permanents-dont-count", 1, 1),
            ("count-follows-battlefield", 2, 3),
            ("pump-applies-on-top", 5, 5),
            ("two-copies-count-each-other", 2, 2),
        ] {
            assert_eq!(
                probe(&mentor(), id),
                (Some(mentor_size), Some(mentor_size)),
                "mentor {id}"
            );
            assert_eq!(
                probe(&bunnicorn(), id),
                (Some(bunnicorn_size), Some(bunnicorn_size)),
                "bunnicorn {id}"
            );
        }
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in [mentor(), bunnicorn()] {
            let scenarios = generate_scenarios(&card);
            let mutations = mana_permanent_mutations(&card);
            assert!(mutations.len() >= 4, "{}", card.name);
            for mutation in mutations {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios[..]
                };
                assert!(
                    !verify_scenarios(&mutation.card, suite).is_empty(),
                    "{}: {} survived",
                    card.name,
                    mutation.description
                );
            }
        }
    }
}
