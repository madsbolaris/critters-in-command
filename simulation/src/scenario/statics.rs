//! Executed scenarios for the entry statics, run in a registered world (real card instances
//! with definitions) through the engine's real cast, entry, and resolution paths:
//!
//! - Anointed Procession and Parallel Lives (`ir::is_token_doubler_card`): Farmer Cotton is
//!   cast for X and its enters trigger creates X Halflings and X Food under the caster's
//!   control; each doubler its controller controls doubles them (Parallel Lives only the
//!   creature tokens); an opponent's doubler or one in hand does nothing.
//! - Impact Tremors (`ir::is_impact_tremors_card`): each creature entering under its
//!   controller's control (cast, put onto the battlefield, or created as a token) triggers 1
//!   damage to each opponent; noncreature permanents and other players' creatures don't.
//! - Panharmonicon (`ir::is_panharmonicon_card`): an artifact or creature entering makes its
//!   controller's triggers of permanents (Farmer Cotton's own enters trigger, Impact Tremors)
//!   trigger an additional time per Panharmonicon.
//!
//! The whole shared game, every engine event, life totals, the stack, and mana pools are
//! snapshotted, so each mutation is killed by executed behavior. Unsupported shapes fail
//! closed: `generate` returns `None`, which leaves only the definition scenario.

use super::*;

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntZone {
    Battlefield,
    Hand,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Farmer Cotton (generated definition): `{X}{G}{W}`, "When Farmer Cotton enters, create X
    /// 1/1 white Halfling creature tokens and X Food tokens."
    FarmerCotton,
    /// Impact Tremors (generated definition).
    ImpactTremors,
    /// "Green Bear": a {1}{G} 2/2 green creature.
    GreenBear,
    /// "Stone": a {1} noncreature artifact.
    Stone,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntCard {
    pub role: EntRole,
    pub owner: usize,
    pub zone: EntZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntStep {
    /// Add mana to player 0's pool.
    AddMana { color: ColoredMana, amount: u8 },
    /// Player 0 casts world card `index` announcing X, paying from the pool.
    Cast { index: usize, x: u8 },
    /// World card `index` is put onto the battlefield under `controller`'s control (not cast).
    Put { index: usize, controller: usize },
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
}

#[derive(Clone, Debug)]
pub struct EntScenario {
    pub players: usize,
    pub world: Vec<EntCard>,
    pub steps: Vec<EntStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Doubler,
    Tremors,
    Panharmonicon,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_entry_statics_part(ability)
}

/// True if the card is one of this family's whole-card shapes.
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    crate::ir::is_entry_statics_card(card)
}

fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_token_doubler_card(card) {
        return Some(Some(Shape::Doubler));
    }
    if crate::ir::is_impact_tremors_card(card) {
        return Some(Some(Shape::Tremors));
    }
    if crate::ir::is_panharmonicon_card(card) {
        return Some(Some(Shape::Panharmonicon));
    }
    if card.abilities.iter().any(owns_ability) {
        return None;
    }
    Some(None)
}

fn role_definition(card: &CardDefinition, role: EntRole) -> CardDefinition {
    let plain = |name: &str, cost: Vec<ManaSymbol>, card_types, power, toughness| CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types,
        subtypes: vec![],
        power,
        toughness,
        abilities: vec![],
        other_face: None,
    };
    match role {
        EntRole::UnderTest => card.clone(),
        EntRole::FarmerCotton => crate::generated::farmer_cotton::definition().clone(),
        EntRole::ImpactTremors => crate::generated::impact_tremors::definition().clone(),
        EntRole::GreenBear => plain(
            "Green Bear",
            vec![ManaSymbol::Generic(1), ManaSymbol::Green],
            vec![CardType::Creature],
            2,
            2,
        ),
        EntRole::Stone => plain(
            "Stone",
            vec![ManaSymbol::Generic(1)],
            vec![CardType::Artifact],
            0,
            0,
        ),
    }
}

type Case = (&'static str, EntScenario, Vec<&'static str>);

fn card(role: EntRole, owner: usize, zone: EntZone) -> EntCard {
    EntCard { role, owner, zone }
}

fn scenario(players: usize, world: Vec<EntCard>, steps: Vec<EntStep>) -> EntScenario {
    EntScenario {
        players,
        world,
        steps,
    }
}

/// Pay and cast Farmer Cotton (world card `index`) for X, then resolve everything.
fn cotton(index: usize, x: u8) -> Vec<EntStep> {
    let mut steps = vec![
        EntStep::AddMana {
            color: ColoredMana::Green,
            amount: 1,
        },
        EntStep::AddMana {
            color: ColoredMana::White,
            amount: 1,
        },
    ];
    if x > 0 {
        steps.push(EntStep::AddMana {
            color: ColoredMana::Colorless,
            amount: x,
        });
    }
    steps.extend([EntStep::Cast { index, x }, EntStep::ResolveAll]);
    steps
}

fn put(index: usize, controller: usize) -> EntStep {
    EntStep::Put { index, controller }
}

fn doubler_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, UnderTest};
    use EntZone::{Battlefield, Hand};
    let world = |doublers: &[(usize, EntZone)]| {
        let mut world = vec![card(FarmerCotton, 0, Hand)];
        world.extend(
            doublers
                .iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    vec![
        (
            "one-doubler-x-one",
            scenario(2, world(&[(0, Battlefield)]), cotton(0, 1)),
            vec!["effect.double-tokens", "filter.token-type"],
        ),
        (
            "one-doubler-x-two",
            scenario(2, world(&[(0, Battlefield)]), cotton(0, 2)),
            vec!["effect.double-tokens", "filter.token-type"],
        ),
        (
            "two-doublers-multiply",
            scenario(
                2,
                world(&[(0, Battlefield), (0, Battlefield)]),
                cotton(0, 1),
            ),
            vec!["effect.double-tokens", "replacement.stacking"],
        ),
        (
            "x-zero-creates-none",
            scenario(2, world(&[(0, Battlefield)]), cotton(0, 0)),
            vec!["effect.double-tokens"],
        ),
        (
            "opponents-doubler-does-nothing",
            scenario(2, world(&[(1, Battlefield)]), cotton(0, 1)),
            vec!["effect.double-tokens", "controller.you"],
        ),
        (
            "doubler-in-hand-does-nothing",
            scenario(2, world(&[(0, Hand)]), cotton(0, 1)),
            vec!["duration.battlefield"],
        ),
        (
            "doubler-for-each-controller",
            scenario(
                2,
                world(&[(0, Battlefield), (1, Battlefield)]),
                cotton(0, 2),
            ),
            vec!["effect.double-tokens", "controller.you"],
        ),
    ]
}

fn tremors_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, GreenBear, Stone, UnderTest};
    use EntZone::{Battlefield, Hand};
    let world = |tremors: &[(usize, EntZone)]| {
        let mut world = vec![
            card(GreenBear, 0, Hand),
            card(Stone, 0, Hand),
            card(FarmerCotton, 0, Hand),
        ];
        world.extend(
            tremors
                .iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    vec![
        (
            "creature-enters-damages-each-opponent",
            scenario(
                3,
                world(&[(0, Battlefield)]),
                vec![put(0, 0), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "effect.damage-opponents"],
        ),
        (
            "trigger-uses-stack",
            scenario(3, world(&[(0, Battlefield)]), vec![put(0, 0)]),
            vec!["trigger.creature-enters", "ability.stack"],
        ),
        (
            "opponents-creature-no-trigger",
            scenario(
                3,
                world(&[(0, Battlefield)]),
                vec![put(0, 1), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "controller.you"],
        ),
        (
            "opponents-tremors-damages-you",
            scenario(
                3,
                world(&[(1, Battlefield)]),
                vec![put(0, 1), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "effect.damage-opponents"],
        ),
        (
            "noncreature-no-trigger",
            scenario(
                3,
                world(&[(0, Battlefield)]),
                vec![put(1, 0), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "filter.creature"],
        ),
        (
            "cast-creature-and-tokens-each-trigger",
            scenario(3, world(&[(0, Battlefield)]), cotton(2, 2)),
            vec![
                "trigger.creature-enters",
                "trigger.tokens",
                "filter.creature",
            ],
        ),
        (
            "two-tremors-two-triggers",
            scenario(
                3,
                world(&[(0, Battlefield), (0, Battlefield)]),
                vec![put(0, 0), EntStep::ResolveAll],
            ),
            vec!["trigger.creature-enters", "effect.damage-opponents"],
        ),
        (
            "tremors-in-hand-no-trigger",
            scenario(3, world(&[(0, Hand)]), vec![put(0, 0), EntStep::ResolveAll]),
            vec!["duration.battlefield"],
        ),
        (
            "tremors-entering-no-trigger",
            scenario(3, world(&[(0, Hand)]), vec![put(3, 0), EntStep::ResolveAll]),
            vec!["trigger.creature-enters", "filter.creature"],
        ),
    ]
}

fn panharmonicon_cases() -> Vec<Case> {
    use EntRole::{FarmerCotton, GreenBear, ImpactTremors, Stone, UnderTest};
    use EntZone::{Battlefield, Hand};
    let world = |pans: &[(usize, EntZone)], tremors: Option<usize>| {
        let mut world = vec![
            card(FarmerCotton, 0, Hand),
            card(GreenBear, 0, Hand),
            card(Stone, 0, Hand),
        ];
        if let Some(owner) = tremors {
            world.push(card(ImpactTremors, owner, Battlefield));
        } else {
            world.push(card(Stone, 1, Hand));
        }
        world.extend(
            pans.iter()
                .map(|(owner, zone)| card(UnderTest, *owner, *zone)),
        );
        world
    };
    vec![
        (
            "enters-trigger-twice",
            scenario(2, world(&[(0, Battlefield)], None), cotton(0, 1)),
            vec!["effect.additional-trigger", "trigger.self-enters"],
        ),
        (
            "both-triggers-on-stack",
            scenario(
                2,
                world(&[(0, Battlefield)], None),
                vec![
                    EntStep::AddMana {
                        color: ColoredMana::Green,
                        amount: 1,
                    },
                    EntStep::AddMana {
                        color: ColoredMana::White,
                        amount: 1,
                    },
                    EntStep::AddMana {
                        color: ColoredMana::Colorless,
                        amount: 2,
                    },
                    EntStep::Cast { index: 0, x: 2 },
                    EntStep::Resolve,
                ],
            ),
            vec!["effect.additional-trigger", "ability.stack"],
        ),
        (
            "two-panharmonicons-three-times",
            scenario(
                2,
                world(&[(0, Battlefield), (0, Battlefield)], None),
                cotton(0, 1),
            ),
            vec!["effect.additional-trigger", "replacement.stacking"],
        ),
        (
            "opponents-panharmonicon-does-nothing",
            scenario(2, world(&[(1, Battlefield)], None), cotton(0, 1)),
            vec!["effect.additional-trigger", "controller.you"],
        ),
        (
            "panharmonicon-in-hand-does-nothing",
            scenario(2, world(&[(0, Hand)], None), cotton(0, 1)),
            vec!["duration.battlefield"],
        ),
        (
            "creature-enters-tremors-twice",
            scenario(
                2,
                world(&[(0, Battlefield)], Some(0)),
                vec![put(1, 0), EntStep::ResolveAll],
            ),
            vec!["effect.additional-trigger", "trigger.other-permanent"],
        ),
        (
            "tokens-each-trigger-tremors-twice",
            scenario(2, world(&[(0, Battlefield)], Some(0)), cotton(0, 1)),
            vec!["effect.additional-trigger", "trigger.tokens"],
        ),
        (
            "opponents-tremors-not-doubled",
            scenario(
                2,
                world(&[(0, Battlefield)], Some(1)),
                vec![put(1, 1), EntStep::ResolveAll],
            ),
            vec!["effect.additional-trigger", "controller.you"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Doubler => ("token-doubler", doubler_cases()),
        Shape::Tremors => ("impact-tremors", tremors_cases()),
        Shape::Panharmonicon => ("panharmonicon", panharmonicon_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::EntryStatics { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn add_mana(state: &mut GameState, color: ColoredMana, amount: u8) -> Result<(), EngineError> {
    *state.players[0].mana.entry(color).or_default() += amount;
    let shared = match color {
        ColoredMana::White => game::Mana::White,
        ColoredMana::Blue => game::Mana::Blue,
        ColoredMana::Black => game::Mana::Black,
        ColoredMana::Red => game::Mana::Red,
        ColoredMana::Green => game::Mana::Green,
        ColoredMana::Colorless => game::Mana::Colorless,
    };
    state
        .game
        .player_mut(game::PlayerId::new(0))
        .map_err(EngineError::Game)?
        .add_mana(shared, u32::from(amount))
        .map_err(EngineError::Game)
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 64;

fn step(
    state: &mut GameState,
    step: &EntStep,
    world: &[game::CardInstanceId],
) -> Result<Option<EngineError>, EngineError> {
    Ok(match step {
        EntStep::AddMana { color, amount } => add_mana(state, *color, *amount).err(),
        EntStep::Cast { index, x } => state
            .cast_permanent_paying_mana_with_x(world[*index], 0, *x, &[])
            .err(),
        EntStep::Put { index, controller } => state
            .enter_battlefield(
                world[*index],
                *controller,
                game::EntryChoice::FirstLegal,
                false,
            )
            .err(),
        EntStep::Resolve => state.resolve_top(None).err(),
        EntStep::ResolveAll => {
            for _ in 0..MAX_RESOLUTIONS {
                if state.stack.is_empty() {
                    return Ok(None);
                }
                if let Err(error) = state.resolve_top(None) {
                    return Ok(Some(error));
                }
            }
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "entry-statics scenario exceeded its resolution bound".into(),
            )));
        }
    })
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &EntScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            EntZone::Battlefield => game::Zone::Battlefield,
            EntZone::Hand => game::Zone::Hand(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for entry in &case.steps {
        let error = step(state, entry, world)?;
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &EntScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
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

    struct Played {
        state: GameState,
        error: Option<EngineError>,
    }

    impl Played {
        fn tokens(&self, name: &str, controller: usize) -> usize {
            self.state
                .token_definitions
                .iter()
                .filter(|(card, token)| {
                    token.name == name
                        && self.state.game.zone_of(**card) == Ok(game::Zone::Battlefield)
                        && self.state.game.object(**card).is_ok_and(|object| {
                            object.controller == game::PlayerId::new(controller as u32)
                        })
                })
                .count()
        }

        fn life(&self) -> Vec<i32> {
            self.state
                .players
                .iter()
                .map(|player| player.life)
                .collect()
        }
    }

    fn play(card: &CardDefinition, id: &str) -> Played {
        let scenarios = generate_scenarios(card);
        let scenario = scenarios
            .iter()
            .find(|scenario| {
                scenario.id.ends_with(&format!("-{id}"))
                    && matches!(scenario.action, ScenarioAction::EntryStatics { .. })
            })
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::EntryStatics { case } = &scenario.action else {
            unreachable!()
        };
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world).expect("setup");
        Played { state, error }
    }

    fn procession() -> CardDefinition {
        crate::generated::anointed_procession::definition().clone()
    }

    fn lives() -> CardDefinition {
        crate::generated::parallel_lives::definition().clone()
    }

    fn tremors() -> CardDefinition {
        crate::generated::impact_tremors::definition().clone()
    }

    fn panharmonicon() -> CardDefinition {
        crate::generated::panharmonicon::definition().clone()
    }

    #[test]
    fn doublers_double_tokens_under_their_controller() {
        // (case, Halflings, Food with Anointed Procession, Food with Parallel Lives)
        for (id, halflings, food, lives_food) in [
            ("one-doubler-x-one", 2, 2, 1),
            ("one-doubler-x-two", 4, 4, 2),
            ("two-doublers-multiply", 4, 4, 1),
            ("x-zero-creates-none", 0, 0, 0),
            ("opponents-doubler-does-nothing", 1, 1, 1),
            ("doubler-in-hand-does-nothing", 1, 1, 1),
            ("doubler-for-each-controller", 4, 4, 2),
        ] {
            let played = play(&procession(), id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), halflings, "{id}");
            assert_eq!(played.tokens("Food Token", 0), food, "{id}");
            assert_eq!(played.tokens("Halfling Token", 1), 0, "{id}");
            let played = play(&lives(), id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), halflings, "{id}");
            assert_eq!(played.tokens("Food Token", 0), lives_food, "{id}");
        }
    }

    #[test]
    fn impact_tremors_damages_each_opponent_per_creature() {
        let card = tremors();
        for (id, life) in [
            ("creature-enters-damages-each-opponent", vec![40, 39, 39]),
            ("trigger-uses-stack", vec![40, 40, 40]),
            ("opponents-creature-no-trigger", vec![40, 40, 40]),
            ("opponents-tremors-damages-you", vec![39, 40, 39]),
            ("noncreature-no-trigger", vec![40, 40, 40]),
            ("cast-creature-and-tokens-each-trigger", vec![40, 37, 37]),
            ("two-tremors-two-triggers", vec![40, 38, 38]),
            ("tremors-in-hand-no-trigger", vec![40, 40, 40]),
            ("tremors-entering-no-trigger", vec![40, 40, 40]),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.life(), life, "{id}");
        }
        assert_eq!(play(&card, "trigger-uses-stack").state.stack.len(), 1);
    }

    #[test]
    fn panharmonicon_adds_entry_trigger_instances() {
        let card = panharmonicon();
        for (id, tokens, life) in [
            ("enters-trigger-twice", 2, vec![40, 40]),
            ("two-panharmonicons-three-times", 3, vec![40, 40]),
            ("opponents-panharmonicon-does-nothing", 1, vec![40, 40]),
            ("panharmonicon-in-hand-does-nothing", 1, vec![40, 40]),
            ("creature-enters-tremors-twice", 0, vec![40, 38]),
            // Cotton (2 triggers) and two Halflings (2 each) = 6 damage; Food doesn't trigger.
            ("tokens-each-trigger-tremors-twice", 2, vec![40, 34]),
            ("opponents-tremors-not-doubled", 0, vec![39, 40]),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token", 0), tokens, "{id}");
            assert_eq!(played.tokens("Food Token", 0), tokens, "{id}");
            assert_eq!(played.life(), life, "{id}");
        }
        let played = play(&card, "both-triggers-on-stack");
        assert_eq!(played.state.stack.len(), 2);
        assert!(
            played
                .state
                .stack
                .iter()
                .all(|object| object.x_value == Some(2))
        );
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in [procession(), lives(), tremors(), panharmonicon()] {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 6, "{}", card.name);
            let mutations = mana_permanent_mutations(&card);
            assert!(!mutations.is_empty(), "{}", card.name);
            for mutation in mutations {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios[..]
                };
                assert!(
                    !verify_scenarios(&mutation.card, suite).is_empty(),
                    "{} survived: {}",
                    card.name,
                    mutation.description
                );
            }
        }
    }
}
