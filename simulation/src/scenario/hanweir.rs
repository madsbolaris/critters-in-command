//! Executed scenarios for Hanweir Battlements' meld ability (`ir::is_hanweir_meld_ability`), run
//! in a registered world (real card instances with definitions) through the engine's real
//! activation and resolution paths. Its `{T}: Add {C}` and `{R},{T}` haste grant are covered by
//! the generic mana and activated-ability scenarios.
//!
//! `{3}{R}{R}, {T}`: if its controller both owns and controls Hanweir Battlements and a
//! permanent named Hanweir Garrison when the ability resolves (XMage `MeldEffect`), the two are
//! exiled and melded into Hanweir, the Writhing Township. The meld itself is not modeled:
//! resolving with the pair present fails closed (`EngineError::UnsupportedMeld`). Without the
//! pair (no Garrison, an opponent's Garrison, a Garrison elsewhere than the battlefield, the
//! Battlements gone), the ability resolves and does nothing; its costs stay paid.
//!
//! The whole shared game, every engine event, the stack, and mana pools are snapshotted, so
//! each mutation is killed by executed behavior. Unsupported shapes fail closed: `generate`
//! returns `None`, which leaves only the definition scenario.

use super::*;

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HwZone {
    Battlefield,
    Hand,
    Graveyard,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HwRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// "Hanweir Garrison": a {2}{R} 2/3 creature (only its name matters to the meld).
    Garrison,
    /// A {1}{R} 2/2 creature with another name.
    Bear,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HwCard {
    pub role: HwRole,
    pub owner: usize,
    pub zone: HwZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HwStep {
    /// Add mana to player 0's pool.
    AddMana { color: ColoredMana, amount: u8 },
    /// Activate ability `ability` of world permanent `index` (its controller's).
    Activate { index: usize, ability: usize },
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Move world card `index` to exile.
    Exile(usize),
    /// Tap world permanent `index`.
    Tap(usize),
    /// World permanent `index` comes under player `player`'s control.
    Control { index: usize, player: usize },
}

#[derive(Clone, Debug)]
pub struct HwScenario {
    pub players: usize,
    pub world: Vec<HwCard>,
    pub steps: Vec<HwStep>,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_hanweir_family_part(ability)
}

/// `Some(true)` for Hanweir Battlements, `Some(false)` if the card has no family part, or
/// `None` if a family part has an unsupported shape.
fn shape(card: &CardDefinition) -> Option<bool> {
    if crate::ir::is_hanweir_battlements_card(card) {
        return Some(true);
    }
    if card.abilities.iter().any(owns_ability) {
        return None;
    }
    Some(false)
}

fn creature(name: &str, cost: Vec<ManaSymbol>, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types: vec![CardType::Creature],
        subtypes: vec![],
        power,
        toughness,
        abilities: vec![],
        other_face: None,
    }
}

fn role_definition(card: &CardDefinition, role: HwRole) -> CardDefinition {
    use ManaSymbol::{Generic, Red};
    match role {
        HwRole::UnderTest => card.clone(),
        HwRole::Garrison => creature(crate::ir::HANWEIR_MELD_PARTNER, vec![Generic(2), Red], 2, 3),
        HwRole::Bear => creature("Red Bear", vec![Generic(1), Red], 2, 2),
    }
}

type Case = (&'static str, HwScenario, Vec<&'static str>);

/// The meld ability's index on Hanweir Battlements.
const MELD: usize = 2;

fn cases() -> Vec<Case> {
    use ColoredMana::{Colorless, Red};
    use HwRole::*;
    use HwStep::*;
    use HwZone::*;
    let card = |role, owner, zone| HwCard { role, owner, zone };
    let battlements = || card(UnderTest, 0, Battlefield);
    let scenario = |world: Vec<HwCard>, steps: Vec<HwStep>| HwScenario {
        players: 2,
        world,
        steps,
    };
    let mana = |color, amount| AddMana { color, amount };
    // Exactly {3}{R}{R} in the pool.
    let pay = || vec![mana(Red, 2), mana(Colorless, 3)];
    let then = |mut first: Vec<HwStep>, extra: Vec<HwStep>| {
        first.extend(extra);
        first
    };
    let meld = || {
        then(
            pay(),
            vec![Activate {
                index: 0,
                ability: MELD,
            }],
        )
    };
    let meld_resolved = || then(meld(), vec![Resolve]);
    vec![
        (
            "meld-on-stack",
            scenario(vec![battlements(), card(Garrison, 0, Battlefield)], meld()),
            vec!["ability.activated", "cost.mana", "cost.tap", "stack"],
        ),
        (
            "meld-with-garrison-fails-closed",
            scenario(
                vec![battlements(), card(Garrison, 0, Battlefield)],
                meld_resolved(),
            ),
            vec!["effect.meld", "condition.owns-controls-both"],
        ),
        (
            "meld-without-garrison-does-nothing",
            scenario(vec![battlements()], meld_resolved()),
            vec!["effect.meld", "condition.partner-absent"],
        ),
        (
            "meld-other-creature-does-nothing",
            scenario(
                vec![battlements(), card(Bear, 0, Battlefield)],
                meld_resolved(),
            ),
            vec!["effect.meld", "condition.partner-name"],
        ),
        (
            "meld-opponent-garrison-does-nothing",
            scenario(
                vec![battlements(), card(Garrison, 1, Battlefield)],
                meld_resolved(),
            ),
            vec!["effect.meld", "condition.partner-owner"],
        ),
        (
            "meld-garrison-owned-not-controlled-does-nothing",
            scenario(
                vec![battlements(), card(Garrison, 0, Battlefield)],
                then(
                    vec![Control {
                        index: 1,
                        player: 1,
                    }],
                    meld_resolved(),
                ),
            ),
            vec!["effect.meld", "condition.partner-controller"],
        ),
        (
            "meld-garrison-controlled-not-owned-does-nothing",
            scenario(
                vec![battlements(), card(Garrison, 1, Battlefield)],
                then(
                    vec![Control {
                        index: 1,
                        player: 0,
                    }],
                    meld_resolved(),
                ),
            ),
            vec!["effect.meld", "condition.partner-owner"],
        ),
        (
            "meld-battlements-controlled-not-owned-does-nothing",
            scenario(
                vec![
                    card(UnderTest, 1, Battlefield),
                    card(Garrison, 0, Battlefield),
                ],
                then(
                    vec![Control {
                        index: 0,
                        player: 0,
                    }],
                    meld_resolved(),
                ),
            ),
            vec!["effect.meld", "condition.source-owner"],
        ),
        (
            "meld-garrison-in-hand-does-nothing",
            scenario(
                vec![battlements(), card(Garrison, 0, Hand)],
                meld_resolved(),
            ),
            vec!["effect.meld", "condition.partner-zone"],
        ),
        (
            "meld-garrison-in-graveyard-does-nothing",
            scenario(
                vec![battlements(), card(Garrison, 0, Graveyard)],
                meld_resolved(),
            ),
            vec!["effect.meld", "condition.partner-zone"],
        ),
        (
            "meld-garrison-left-before-resolution",
            scenario(
                vec![battlements(), card(Garrison, 0, Battlefield)],
                then(meld(), vec![Exile(1), Resolve]),
            ),
            vec!["effect.meld", "resolution.recheck"],
        ),
        (
            "meld-battlements-left-before-resolution",
            scenario(
                vec![battlements(), card(Garrison, 0, Battlefield)],
                then(meld(), vec![Exile(0), Resolve]),
            ),
            vec!["effect.meld", "source.left"],
        ),
        (
            "meld-needs-five-mana",
            scenario(
                vec![battlements(), card(Garrison, 0, Battlefield)],
                vec![
                    mana(Red, 2),
                    mana(Colorless, 2),
                    Activate {
                        index: 0,
                        ability: MELD,
                    },
                ],
            ),
            vec!["cost.mana"],
        ),
        (
            "meld-needs-two-red",
            scenario(
                vec![battlements(), card(Garrison, 0, Battlefield)],
                vec![
                    mana(Red, 1),
                    mana(Colorless, 4),
                    Activate {
                        index: 0,
                        ability: MELD,
                    },
                ],
            ),
            vec!["cost.mana"],
        ),
        (
            "meld-extra-mana-remains",
            scenario(
                vec![battlements()],
                then(
                    vec![mana(Red, 3), mana(Colorless, 3)],
                    vec![
                        Activate {
                            index: 0,
                            ability: MELD,
                        },
                        Resolve,
                    ],
                ),
            ),
            vec!["cost.mana"],
        ),
        (
            "meld-needs-untapped-source",
            scenario(
                vec![battlements(), card(Garrison, 0, Battlefield)],
                then(vec![Tap(0)], meld()),
            ),
            vec!["cost.tap"],
        ),
        (
            "meld-twice-needs-untap",
            scenario(
                vec![battlements()],
                then(
                    meld_resolved(),
                    then(
                        pay(),
                        vec![Activate {
                            index: 0,
                            ability: MELD,
                        }],
                    ),
                ),
            ),
            vec!["cost.tap"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    if !shape(card)? {
        return Some(vec![]);
    }
    Some(
        cases()
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("hanweir-battlements-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::Hanweir { case },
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

fn activate_world(
    state: &mut GameState,
    card: game::CardInstanceId,
    ability_index: usize,
) -> Result<(), EngineError> {
    let definition = state
        .definitions
        .get(&card)
        .ok_or(EngineError::MissingDefinition)?
        .clone();
    if state.game.zone_of(card).map_err(EngineError::Game)? != game::Zone::Battlefield {
        return Err(EngineError::UnknownPermanent);
    }
    let controller = state
        .game
        .object(card)
        .map_err(EngineError::Game)?
        .controller
        .get() as usize;
    let source = state.legacy_object_id(card)?;
    state.activate(
        &definition,
        ability_index,
        controller,
        source,
        &[],
        &[],
        None,
    )
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &HwScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            HwZone::Battlefield => game::Zone::Battlefield,
            HwZone::Hand => game::Zone::Hand(player(entry.owner)),
            HwZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        if entry.zone == HwZone::Battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match step {
            HwStep::AddMana { color, amount } => add_mana(state, *color, *amount).err(),
            HwStep::Activate { index, ability } => {
                activate_world(state, world[*index], *ability).err()
            }
            HwStep::Resolve => state.resolve_top(None).err(),
            HwStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            HwStep::Tap(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .tapped = true;
                state.sync_zone_counts()?;
                None
            }
            HwStep::Control { index, player: to } => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .controller = player(*to);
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

pub(super) fn execute(card: &CardDefinition, case: &HwScenario) -> ScenarioSnapshot {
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

    fn battlements() -> CardDefinition {
        crate::generated::hanweir_battlements::definition().clone()
    }

    struct Played {
        state: GameState,
        error: Option<EngineError>,
        world: Vec<game::CardInstanceId>,
    }

    impl Played {
        fn zone(&self, index: usize) -> game::Zone {
            self.state.game.zone_of(self.world[index]).unwrap()
        }

        fn tapped(&self, index: usize) -> bool {
            self.state.game.object(self.world[index]).unwrap().tapped
        }

        fn pool(&self) -> u8 {
            self.state.players[0].mana.values().sum()
        }
    }

    fn play(id: &str) -> Played {
        let card = battlements();
        let scenarios = generate_scenarios(&card);
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("hanweir-battlements-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::Hanweir { case } = &scenario.action else {
            panic!("{id} is not a Hanweir scenario");
        };
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, &card, case, &mut world).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    #[test]
    fn meld_goes_on_the_stack_paying_its_costs() {
        let played = play("meld-on-stack");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        assert!(played.tapped(0));
        assert_eq!(played.pool(), 0);
    }

    #[test]
    fn meld_with_an_owned_controlled_garrison_fails_closed() {
        let played = play("meld-with-garrison-fails-closed");
        assert_eq!(played.error, Some(EngineError::UnsupportedMeld));
    }

    #[test]
    fn meld_without_the_pair_does_nothing() {
        for id in [
            "meld-without-garrison-does-nothing",
            "meld-other-creature-does-nothing",
            "meld-opponent-garrison-does-nothing",
            "meld-garrison-owned-not-controlled-does-nothing",
            "meld-garrison-controlled-not-owned-does-nothing",
            "meld-battlements-controlled-not-owned-does-nothing",
            "meld-garrison-in-hand-does-nothing",
            "meld-garrison-in-graveyard-does-nothing",
            "meld-garrison-left-before-resolution",
        ] {
            let played = play(id);
            assert_eq!(played.error, None, "{id}");
            assert!(played.state.stack.is_empty(), "{id}");
            assert_eq!(played.zone(0), game::Zone::Battlefield, "{id}");
            assert!(played.tapped(0), "{id}");
            assert_eq!(played.pool(), 0, "{id}");
        }
        let played = play("meld-battlements-left-before-resolution");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(0), game::Zone::Exile);
        assert_eq!(played.zone(1), game::Zone::Battlefield);
    }

    #[test]
    fn meld_costs_are_enforced() {
        for id in [
            "meld-needs-five-mana",
            "meld-needs-two-red",
            "meld-needs-untapped-source",
            "meld-twice-needs-untap",
        ] {
            assert!(play(id).error.is_some(), "{id}");
        }
        let played = play("meld-extra-mana-remains");
        assert_eq!(played.error, None);
        assert_eq!(played.pool(), 1);
    }

    #[test]
    fn near_miss_shapes_are_not_generated() {
        let mut card = battlements();
        card.abilities.swap(1, 2);
        assert!(generate(&card).is_none());
    }

    #[test]
    fn every_mutation_is_killed() {
        let card = battlements();
        let scenarios = generate_scenarios(&card);
        for mutation in mana_permanent_mutations(&card) {
            let suite = if mutation.requires_behavioral_kill {
                &scenarios[1..]
            } else {
                &scenarios[..]
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "survived: {}",
                mutation.description
            );
        }
    }
}
