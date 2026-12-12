//! Executed scenarios for Bootleggers' Stash's land ability grant: "lands you control have
//! '{T}: Create a Treasure token.'" (`GrantAbilityToControlledLands` whose granted ability is
//! exactly `ir::land_treasure_ability`).
//!
//! Every scenario runs in a registered world (real card instances with definitions). A land
//! activates the granted ability through the engine's real activation path with its
//! effective definition (`GameState::effective_definition`: its own abilities followed by
//! the granted ones), so whether the ability exists is decided by the engine's layer-6 grant
//! (controller, land type, source on the battlefield with its abilities), never assumed.
//! Treasures are then sacrificed through their own mana ability. The whole shared game
//! (zones, objects, tokens), the stack, tapped permanents, mana pool, and the first engine
//! error are snapshotted, so the grant's filter, duration, cost, stack use, token, and the
//! Treasure's mana ability are all killed by executed behavior.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::activated::{world_card, world_definition};
use super::*;

/// One scripted action. `World(i)` indexes `StashScenario::world`; source copies (the card
/// under test) are owned and controlled by player 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StashStep {
    /// World permanent `i`'s controller activates its first granted ability (index = the
    /// number of its own abilities in its effective definition).
    ActivateGranted(usize),
    /// Source copy `i` activates "its own first granted ability" (it is not a land).
    ActivateGrantedOnSource(usize),
    /// Player 0 activates the mana ability of the `i`-th Treasure created (creation order),
    /// choosing `mana`.
    SacrificeTreasure(usize, ColoredMana),
    /// Put world card `i` onto the battlefield from its owner's hand (not cast).
    Put(usize),
    /// Put source copy `i` onto the battlefield from player 0's hand (not cast).
    PutSource(usize),
    /// Exile source copy `i`.
    ExileSource(usize),
    /// Source copy `i` loses all abilities.
    RemoveSourceAbilities(usize),
    /// Resolve the whole stack.
    ResolveAll,
}

#[derive(Clone, Debug)]
pub struct StashScenario {
    pub players: usize,
    pub active: usize,
    /// For each copy of the card under test: whether it starts on the battlefield
    /// (otherwise in player 0's hand).
    pub sources_on_battlefield: Vec<bool>,
    pub world: Vec<WorldCard>,
    pub steps: Vec<StashStep>,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn is_stash_family(ability: &Ability) -> bool {
    ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::GrantAbilityToControlledLands { .. }))
}

/// The index of the card's single land-Treasure grant, `Some(None)` if it has none, or
/// `None` if any family ability has an unsupported shape or appears twice.
fn family(card: &CardDefinition) -> Option<Option<usize>> {
    let mut found = None;
    for (index, ability) in card.abilities.iter().enumerate() {
        if !is_stash_family(ability) {
            continue;
        }
        let exact = ability.kind == AbilityKind::Static
            && ability.trigger.is_none()
            && ability.activation_condition.is_none()
            && ability.cost == Cost::None
            && ability.targets.is_empty()
            && matches!(
                ability.effects.as_slice(),
                [Effect::GrantAbilityToControlledLands { ability }]
                    if crate::ir::is_land_treasure_ability(ability)
            );
        if !exact || found.is_some() {
            return None;
        }
        found = Some(index);
    }
    Some(found)
}

fn land(name: &str, owner: usize, zone: WorldZone) -> WorldCard {
    world_card(name, vec![CardType::Land], owner, zone)
}

fn scenario(sources: &[bool], world: Vec<WorldCard>, steps: &[StashStep]) -> StashScenario {
    StashScenario {
        players: 2,
        active: 0,
        sources_on_battlefield: sources.to_vec(),
        world,
        steps: steps.to_vec(),
    }
}

type Case = (&'static str, StashScenario, Vec<&'static str>);

fn cases() -> Vec<Case> {
    use StashStep::*;
    use WorldZone::{Battlefield, Hand};
    let own = || vec![land("Own Land", 0, Battlefield)];
    let make = [ActivateGranted(0), ResolveAll];
    let mut cases: Vec<Case> = vec![
        (
            "own-land-creates-treasure",
            scenario(&[true], own(), &make),
            vec!["effect.ability-grant", "effect.create-token", "cost.tap"],
        ),
        (
            "granted-ability-uses-stack",
            scenario(&[true], own(), &[ActivateGranted(0)]),
            vec!["ability.activated", "stack"],
        ),
        (
            "own-land-on-opponent-turn-creates-treasure",
            {
                let mut case = scenario(&[true], own(), &make);
                case.active = 1;
                case
            },
            vec!["effect.ability-grant", "timing.instant-speed"],
        ),
        (
            "opponent-land-has-no-ability",
            scenario(&[true], vec![land("Opponent Land", 1, Battlefield)], &make),
            vec!["filter.controller"],
        ),
        (
            "own-nonland-has-no-ability",
            scenario(
                &[true],
                vec![world_card(
                    "Own Relic",
                    vec![CardType::Artifact],
                    0,
                    Battlefield,
                )],
                &make,
            ),
            vec!["filter.land"],
        ),
        (
            "own-land-creature-has-ability",
            scenario(
                &[true],
                vec![world_card(
                    "Own Dryad Arbor",
                    vec![CardType::Land, CardType::Creature],
                    0,
                    Battlefield,
                )],
                &make,
            ),
            vec!["filter.land"],
        ),
        (
            "source-itself-has-no-ability",
            scenario(&[true], own(), &[ActivateGrantedOnSource(0), ResolveAll]),
            vec!["filter.land"],
        ),
        (
            "tapped-land-cannot-activate",
            {
                let mut world = own();
                world[0].tapped = true;
                scenario(&[true], world, &make)
            },
            vec!["cost.tap"],
        ),
        (
            "same-land-twice-fails",
            scenario(
                &[true],
                own(),
                &[ActivateGranted(0), ResolveAll, ActivateGranted(0)],
            ),
            vec!["cost.tap"],
        ),
        (
            "two-lands-two-treasures",
            scenario(
                &[true],
                vec![
                    land("Own Land", 0, Battlefield),
                    land("Own Land B", 0, Battlefield),
                ],
                &[ActivateGranted(0), ActivateGranted(1), ResolveAll],
            ),
            vec!["effect.ability-grant", "effect.create-token"],
        ),
        (
            "land-entered-this-turn-can-activate",
            scenario(
                &[true],
                vec![land("Fresh Land", 0, Hand)],
                &[Put(0), ActivateGranted(0), ResolveAll],
            ),
            vec!["effect.ability-grant", "effect.continuous"],
        ),
        (
            "source-left-no-ability",
            scenario(
                &[true],
                own(),
                &[ExileSource(0), ActivateGranted(0), ResolveAll],
            ),
            vec!["duration.source"],
        ),
        (
            "source-abilities-removed-no-ability",
            scenario(
                &[true],
                own(),
                &[RemoveSourceAbilities(0), ActivateGranted(0), ResolveAll],
            ),
            vec!["duration.source", "effect.abilities-removed"],
        ),
        (
            "source-in-hand-grants-nothing",
            scenario(&[false], own(), &make),
            vec!["duration.source"],
        ),
        (
            "source-enters-later-grants",
            scenario(
                &[false],
                own(),
                &[PutSource(0), ActivateGranted(0), ResolveAll],
            ),
            vec!["duration.source", "effect.ability-grant"],
        ),
        (
            "source-leaves-in-response-treasure-still-created",
            scenario(
                &[true],
                own(),
                &[ActivateGranted(0), ExileSource(0), ResolveAll],
            ),
            vec!["stack", "effect.create-token"],
        ),
        (
            "two-sources-grant-two-abilities-one-treasure-each",
            scenario(&[true, true], own(), &make),
            vec!["effect.ability-grant", "effect.create-token"],
        ),
    ];
    for (id, mana) in [
        ("treasure-sacrificed-for-red", ColoredMana::Red),
        ("treasure-sacrificed-for-green", ColoredMana::Green),
        ("treasure-sacrificed-for-white", ColoredMana::White),
    ] {
        cases.push((
            id,
            scenario(
                &[true],
                own(),
                &[ActivateGranted(0), ResolveAll, SacrificeTreasure(0, mana)],
            ),
            vec!["token.treasure", "effect.mana-any-color", "cost.sacrifice"],
        ));
    }
    cases.push((
        "treasure-sacrificed-twice-fails",
        scenario(
            &[true],
            own(),
            &[
                ActivateGranted(0),
                ResolveAll,
                SacrificeTreasure(0, ColoredMana::Red),
                SacrificeTreasure(0, ColoredMana::Red),
            ],
        ),
        vec!["token.treasure", "cost.sacrifice"],
    ));
    cases.push((
        "treasure-works-after-source-left",
        scenario(
            &[true],
            own(),
            &[
                ActivateGranted(0),
                ResolveAll,
                ExileSource(0),
                SacrificeTreasure(0, ColoredMana::Blue),
            ],
        ),
        vec!["token.treasure", "duration.source"],
    ));
    cases.push((
        "treasure-colorless-choice",
        scenario(
            &[true],
            own(),
            &[
                ActivateGranted(0),
                ResolveAll,
                SacrificeTreasure(0, ColoredMana::Colorless),
            ],
        ),
        vec!["token.treasure", "effect.mana-any-color"],
    ));
    cases
}

/// Scenarios for the land-Treasure grant, `Some(vec![])` if the card has none, or `None` if
/// it has an unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(index) = family(card)? else {
        return Some(Vec::new());
    };
    Some(
        cases()
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("ability-{index}-land-treasure-{id}"),
                    ScenarioSetup::valid(index, 0),
                    ScenarioAction::Stash { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 32;

fn resolve_all(state: &mut GameState) -> Result<Option<EngineError>, EngineError> {
    for _ in 0..MAX_RESOLUTIONS {
        if state.stack.is_empty() {
            return Ok(None);
        }
        if let Err(error) = state.resolve_top(None) {
            return Ok(Some(error));
        }
    }
    Err(EngineError::Game(game::GameError::InvariantViolation(
        "Bootleggers' Stash scenario exceeded its resolution bound".into(),
    )))
}

/// Activate the first ability granted to `card` (registered, on the battlefield) by its
/// controller.
fn activate_granted(state: &mut GameState, card: game::CardInstanceId) -> Option<EngineError> {
    let attempt = (|| {
        let own = state
            .definitions
            .get(&card)
            .ok_or(EngineError::MissingDefinition)?
            .abilities
            .len();
        let definition = state.effective_definition(card)?;
        let controller = state
            .game
            .object(card)
            .map_err(EngineError::Game)?
            .controller;
        let source = state.legacy_object_id(card)?;
        state.activate(
            &definition,
            own,
            controller.get() as usize,
            source,
            &[],
            &[],
            None,
        )
    })();
    attempt.err()
}

fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &StashScenario,
) -> Result<Option<EngineError>, EngineError> {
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
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let id = state.register_card(world_definition(entry), entry.owner, zone)?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = false;
            object.tapped = entry.tapped;
        }
        world.push(id);
    }
    state.active_player = case.active;
    state.game.turn.active_player = player(case.active);
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match *step {
            StashStep::ActivateGranted(index) => activate_granted(state, world[index]),
            StashStep::ActivateGrantedOnSource(index) => activate_granted(state, sources[index]),
            StashStep::SacrificeTreasure(index, mana) => {
                let created = state
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        Event::TokenCreated(token, _) => Some(*token),
                        _ => None,
                    })
                    .nth(index);
                match created {
                    None => Some(EngineError::UnknownPermanent),
                    Some(token) => (|| {
                        if state.game.zone_of(token).map_err(EngineError::Game)?
                            != game::Zone::Battlefield
                        {
                            return Err(EngineError::UnknownPermanent);
                        }
                        let definition = state
                            .definitions
                            .get(&token)
                            .ok_or(EngineError::MissingDefinition)?
                            .clone();
                        let source = state.legacy_object_id(token)?;
                        state.activate(&definition, 0, 0, source, &[], &[], Some(mana))
                    })()
                    .err(),
                }
            }
            StashStep::Put(index) => state
                .enter_battlefield(
                    world[index],
                    case.world[index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            StashStep::PutSource(index) => state
                .enter_battlefield(sources[index], 0, game::EntryChoice::FirstLegal, false)
                .err(),
            StashStep::ExileSource(index) => {
                state
                    .game
                    .move_card(sources[index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            StashStep::RemoveSourceAbilities(index) => {
                state
                    .game
                    .object_mut(sources[index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            StashStep::ResolveAll => resolve_all(state)?,
        };
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &StashScenario) -> ScenarioSnapshot {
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

    /// Bootleggers' Stash exactly as the extractor produces it from the pinned source.
    fn stash() -> CardDefinition {
        crate::generated::bootleggers_stash::definition().clone()
    }

    fn case_of<'a>(scenarios: &'a [Scenario], id: &str) -> &'a StashScenario {
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("ability-0-land-treasure-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::Stash { case } = &scenario.action else {
            panic!("{id} is not a Stash scenario");
        };
        case
    }

    fn play(card: &CardDefinition, case: &StashScenario) -> (GameState, Option<EngineError>) {
        let mut state = GameState::new(case.players);
        let error = run(&mut state, card, case).expect("setup");
        (state, error)
    }

    fn treasures(state: &GameState) -> usize {
        state
            .token_definitions
            .iter()
            .filter(|(card, token)| {
                **token == crate::ir::TokenDefinition::treasure()
                    && state.game.zone_of(**card).ok() == Some(game::Zone::Battlefield)
            })
            .count()
    }

    #[test]
    fn lands_you_control_create_treasures_only_while_the_stash_is_present() {
        let card = stash();
        let scenarios = generate_scenarios(&card);
        for (id, error, made) in [
            ("own-land-creates-treasure", false, 1),
            ("granted-ability-uses-stack", false, 0),
            ("own-land-on-opponent-turn-creates-treasure", false, 1),
            ("opponent-land-has-no-ability", true, 0),
            ("own-nonland-has-no-ability", true, 0),
            ("own-land-creature-has-ability", false, 1),
            ("source-itself-has-no-ability", true, 0),
            ("tapped-land-cannot-activate", true, 0),
            ("same-land-twice-fails", true, 1),
            ("two-lands-two-treasures", false, 2),
            ("land-entered-this-turn-can-activate", false, 1),
            ("source-left-no-ability", true, 0),
            ("source-abilities-removed-no-ability", true, 0),
            ("source-in-hand-grants-nothing", true, 0),
            ("source-enters-later-grants", false, 1),
            ("source-leaves-in-response-treasure-still-created", false, 1),
            (
                "two-sources-grant-two-abilities-one-treasure-each",
                false,
                1,
            ),
        ] {
            let (state, actual) = play(&card, case_of(&scenarios, id));
            assert_eq!(actual.is_some(), error, "{id}: {actual:?}");
            assert_eq!(treasures(&state), made, "{id}");
        }
        let (state, _) = play(&card, case_of(&scenarios, "granted-ability-uses-stack"));
        assert_eq!(state.stack.len(), 1);
    }

    #[test]
    fn treasures_sacrifice_for_one_mana_of_any_color() {
        let card = stash();
        let scenarios = generate_scenarios(&card);
        for (id, mana) in [
            ("treasure-sacrificed-for-red", ColoredMana::Red),
            ("treasure-sacrificed-for-green", ColoredMana::Green),
            ("treasure-sacrificed-for-white", ColoredMana::White),
            ("treasure-works-after-source-left", ColoredMana::Blue),
        ] {
            let (state, error) = play(&card, case_of(&scenarios, id));
            assert_eq!(error, None, "{id}");
            assert_eq!(treasures(&state), 0, "{id}");
            assert_eq!(state.players[0].mana.get(&mana), Some(&1), "{id}");
        }
        let (state, error) = play(
            &card,
            case_of(&scenarios, "treasure-sacrificed-twice-fails"),
        );
        assert!(error.is_some());
        assert_eq!(state.players[0].mana.get(&ColoredMana::Red), Some(&1));
    }

    #[test]
    fn stash_scenarios_verify_and_kill_every_mutation() {
        let card = stash();
        let scenarios = generate_scenarios(&card);
        assert!(scenarios.len() > 20, "{}", scenarios.len());
        let failures = verify_scenarios(&card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(&card);
        assert!(mutations.len() >= 8, "{}", mutations.len());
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
        let base = stash();
        let mutate = |change: &dyn Fn(&mut Ability)| {
            let mut card = base.clone();
            change(&mut card.abilities[0]);
            card
        };
        let cards = [
            mutate(&|ability| ability.kind = AbilityKind::Activated),
            mutate(&|ability| ability.cost = Cost::TapSource),
            mutate(&|ability| ability.effects.push(Effect::DrawCards { amount: 1 })),
            mutate(&|ability| {
                let Effect::GrantAbilityToControlledLands { ability } = &mut ability.effects[0]
                else {
                    unreachable!()
                };
                ability.cost = Cost::None;
            }),
            {
                let mut card = base.clone();
                card.abilities.push(base.abilities[0].clone());
                card
            },
        ];
        for card in cards {
            assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
        }
    }
}
