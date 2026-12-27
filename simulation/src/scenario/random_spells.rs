//! Executed scenarios for Tibalt's Trickery and Reckless Handling, each run in a registered
//! world (real card instances with definitions) through the engine's real paths, with every
//! random outcome an explicit validated choice (nothing is random in the engine):
//!
//! - Tibalt's Trickery (`ir::is_tibalts_trickery_card`): cast with `GameState::
//!   cast_spell_with_choice` targeting a spell on the stack; resolved with `GameState::
//!   resolve_top_with_trickery_choice` (the random 1-3, the countered spell's controller's
//!   may-cast answer, the random bottom order). The countered spell's controller mills, exiles
//!   until a nonland card with a different name, may cast it for free (permanent cards only,
//!   like Cosmic Cube; an exiled instant fails closed), and bottoms the rest. A target spell
//!   that left the stack makes it do nothing; an uncounterable spell stays but the rest still
//!   happens (XMage ignores the counter's result).
//! - Reckless Handling (`ir::is_reckless_handling_card`): cast with `GameState::cast_spell`;
//!   resolved with `GameState::resolve_top_with_random_discard` (the tutor answer, then the
//!   random discard as an explicit card): fail to find is legal, the discard is from the hand
//!   as it is after the tutor, an empty hand discards nothing, and an artifact discard deals 2
//!   damage to each opponent (also in three- and four-player games).
//!
//! - Gamble (`ir::is_gamble_card`): cast with `GameState::cast_spell`; resolved with the same
//!   `resolve_top_with_random_discard` (the tutor for any card, no reveal, then the random
//!   discard as an explicit card): fail to find is legal, the discard is from the hand as it
//!   is after the tutor (the tutored card included), an empty hand discards nothing, and an
//!   artifact discard deals no damage (also in three- and four-player games).
//!
//! - Jeska's Will (`ir::is_jeskas_will_card`): cast with `GameState::cast_jeskas_will` (one
//!   mode, or both with a commander under the caster's control; the first mode targets an
//!   opponent player) and resolved with `resolve_top`: the first mode adds {R} per card in the
//!   target opponent's hand at resolution (nothing for an empty hand; a target that left the
//!   game makes that mode do nothing, and a spell with only that mode does nothing), the second
//!   exiles the top three cards of the library with permission to play them this turn (lands
//!   as the land drop, spells cast and paid normally) until cleanup.
//!
//! The whole shared game, every engine event, and the stack depth are snapshotted, so each
//! mutation is killed by executed behavior. Unsupported shapes fail closed: `generate` returns
//! `None`, which leaves only the definition scenario.

use super::*;
use crate::engine::{JeskasWillChoice, ModeChoice, TrickeryChoice};
use crate::game::LibrarySearchChoice;
use crate::ir::{Supertype, TargetSpec};

/// Which zone a world card starts in. Library cards of one owner are listed top first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RsZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RsRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// "Grizzly Bears", {1}{G} creature 2/2.
    Bears,
    /// "Silvercoat Lion", {1}{W} creature 2/2.
    Lion,
    /// "Island", a land.
    Island,
    /// "Murder Bolt", {1}{B} instant: "Destroy target creature."
    Bolt,
    /// Tyrranax Rex (this spell can't be countered), the pinned generated definition.
    Rex,
    /// "Test Commander", legendary {2}{G} creature 3/3, registered as its owner's commander.
    Commander,
    /// "Colorless Trinket", {2} artifact.
    Trinket,
    /// "Tin Construct", {2} artifact creature 1/1.
    Construct,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RsCard {
    pub role: RsRole,
    pub owner: usize,
    pub zone: RsZone,
}

/// One scripted action. Indexes are world indexes (a battlefield card's permanent, or a
/// spell's object on the stack).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RsStep {
    /// The player casts world instant or sorcery `index` from their hand with these targets.
    Cast {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// The player casts world creature `index` from their hand, paying its exact mana cost
    /// (added to their pool first).
    CastCreature { index: usize, player: usize },
    /// Resolve the top Tibalt's Trickery with these answers (`bottom` as world indexes).
    Trickery {
        random: Option<u8>,
        cast: Option<bool>,
        bottom: Vec<usize>,
    },
    /// Resolve the top Reckless Handling: tutor world card `search` (`None` fails to find),
    /// then discard world card `discard` at random (`None`: no discard).
    Reckless {
        search: Option<usize>,
        discard: Option<usize>,
    },
    /// Resolve the top Demonic Tutor with its search answer: tutor world card `search`
    /// (`None` declines, legal only when nothing can be found).
    Tutor { search: Option<usize> },
    /// The player casts world Jeska's Will `index` from their hand choosing the first mode
    /// with this opponent as its target (`None`: not chosen) and the second mode if `exile`.
    CastJeskasWill {
        index: usize,
        player: usize,
        opponent: Option<usize>,
        exile: bool,
    },
    /// The player plays world land `index` (from hand or exile) as their land drop.
    PlayLand { index: usize, player: usize },
    /// Pass the turn around the table back to the first player's precombat main phase.
    NextOwnMainPhase,
    /// This player leaves the game (a target that is no longer legal).
    Eliminate(usize),
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Exile world card `index` (a target leaving before resolution).
    Exile(usize),
}

#[derive(Clone, Debug)]
pub struct RsScenario {
    pub players: usize,
    pub world: Vec<RsCard>,
    pub steps: Vec<RsStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Trickery,
    Reckless,
    Gamble,
    DemonicTutor,
    EladamrisCall,
    Counter,
    Jeska,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_random_spell_family_part(ability)
        || crate::ir::is_jeskas_will_family_part(ability)
        || ability.effects.contains(&Effect::CounterTargetSpell)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_tibalts_trickery_card(card) {
        return Some(Some(Shape::Trickery));
    }
    if crate::ir::is_reckless_handling_card(card) {
        return Some(Some(Shape::Reckless));
    }
    if crate::ir::is_gamble_card(card) {
        return Some(Some(Shape::Gamble));
    }
    if crate::ir::is_demonic_tutor_card(card) {
        return Some(Some(Shape::DemonicTutor));
    }
    if crate::ir::is_eladamris_call_card(card) {
        return Some(Some(Shape::EladamrisCall));
    }
    if crate::ir::is_counter_target_spell_card(card) {
        return Some(Some(Shape::Counter));
    }
    if crate::ir::is_jeskas_will_card(card) {
        return Some(Some(Shape::Jeska));
    }
    if card.abilities.iter().any(owns_ability) {
        return None;
    }
    Some(None)
}

fn definition_of(
    name: &str,
    types: Vec<CardType>,
    cost: Vec<ManaSymbol>,
    power: i32,
    toughness: i32,
    abilities: Vec<Ability>,
) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types: types,
        subtypes: vec![],
        power,
        toughness,
        abilities,
        other_face: None,
    }
}

fn role_definition(card: &CardDefinition, role: RsRole) -> CardDefinition {
    use ManaSymbol::{Black, Generic, Green, White};
    match role {
        RsRole::UnderTest => card.clone(),
        RsRole::Bears => definition_of(
            "Grizzly Bears",
            vec![CardType::Creature],
            vec![Generic(1), Green],
            2,
            2,
            vec![],
        ),
        RsRole::Lion => definition_of(
            "Silvercoat Lion",
            vec![CardType::Creature],
            vec![Generic(1), White],
            2,
            2,
            vec![],
        ),
        RsRole::Island => definition_of("Island", vec![CardType::Land], vec![], 0, 0, vec![]),
        RsRole::Bolt => {
            let target: TargetSpec = crate::ir::creature_permanent_target();
            definition_of(
                "Murder Bolt",
                vec![CardType::Instant],
                vec![Generic(1), Black],
                0,
                0,
                vec![Ability {
                    kind: AbilityKind::Spell,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![target],
                    effects: vec![Effect::DestroyTarget],
                }],
            )
        }
        RsRole::Rex => crate::generated::tyrranax_rex::definition().clone(),
        RsRole::Commander => {
            let mut commander = definition_of(
                "Test Commander",
                vec![CardType::Creature],
                vec![Generic(2), Green],
                3,
                3,
                vec![],
            );
            commander.supertypes = vec![Supertype::Legendary];
            commander
        }
        RsRole::Trinket => definition_of(
            "Colorless Trinket",
            vec![CardType::Artifact],
            vec![Generic(2)],
            0,
            0,
            vec![],
        ),
        RsRole::Construct => definition_of(
            "Tin Construct",
            vec![CardType::Artifact, CardType::Creature],
            vec![Generic(2)],
            1,
            1,
            vec![],
        ),
    }
}

type Case = (&'static str, RsScenario, Vec<&'static str>);

fn card(role: RsRole, owner: usize, zone: RsZone) -> RsCard {
    RsCard { role, owner, zone }
}

fn library(owner: usize, roles: &[RsRole]) -> Vec<RsCard> {
    roles
        .iter()
        .map(|role| card(*role, owner, RsZone::Library))
        .collect()
}

fn trickery(random: Option<u8>, cast: Option<bool>, bottom: &[usize]) -> RsStep {
    RsStep::Trickery {
        random,
        cast,
        bottom: bottom.to_vec(),
    }
}

/// Tibalt's Trickery's world: 0 Trickery (A's hand), 1 Grizzly Bears (B's hand), 2 Murder
/// Bolt (B's hand), 3 Tyrranax Rex (B's hand), 4 a second Trickery (A's hand), 5 Silvercoat
/// Lion (A's battlefield), 6 Grizzly Bears (A's hand), then B's library from index 7, top
/// first.
fn trickery_world(b_library: &[RsRole]) -> Vec<RsCard> {
    use RsRole::*;
    let mut world = vec![
        card(UnderTest, 0, RsZone::Hand),
        card(Bears, 1, RsZone::Hand),
        card(Bolt, 1, RsZone::Hand),
        card(Rex, 1, RsZone::Hand),
        card(UnderTest, 0, RsZone::Hand),
        card(Lion, 0, RsZone::Battlefield),
        card(Bears, 0, RsZone::Hand),
    ];
    world.extend(library(1, b_library));
    world
}

fn two_player(world: Vec<RsCard>, steps: Vec<RsStep>) -> RsScenario {
    RsScenario {
        players: 2,
        world,
        steps,
    }
}

fn cast(index: usize, player: usize, targets: Vec<usize>) -> RsStep {
    RsStep::Cast {
        index,
        player,
        targets,
    }
}

fn trickery_cases() -> Vec<Case> {
    use RsRole::*;
    use RsStep::*;
    // B's library: 7 Island, 8 Island, 9 Island, 10 Lion, 11 Island.
    let standard = || trickery_world(&[Island, Island, Island, Lion, Island]);
    let bears_then_trickery = || {
        vec![
            CastCreature {
                index: 1,
                player: 1,
            },
            cast(0, 0, vec![1]),
        ]
    };
    let with = |world: Vec<RsCard>, rest: Vec<RsStep>| {
        let mut steps = bears_then_trickery();
        steps.extend(rest);
        two_player(world, steps)
    };
    vec![
        (
            "random-one-mills-one-casts-lion",
            with(
                standard(),
                vec![trickery(Some(1), Some(true), &[9, 8]), ResolveAll],
            ),
            vec![
                "effect.counter",
                "random.mill",
                "effect.exile-until",
                "cast.free",
            ],
        ),
        (
            "random-two-mills-two",
            with(
                standard(),
                vec![trickery(Some(2), Some(true), &[]), ResolveAll],
            ),
            vec!["random.mill", "effect.bottom"],
        ),
        (
            "random-three-mills-three",
            with(
                standard(),
                vec![trickery(Some(3), Some(true), &[]), ResolveAll],
            ),
            vec!["random.mill", "effect.exile-until"],
        ),
        (
            "decline-bottoms-the-card-too",
            with(standard(), vec![trickery(Some(2), Some(false), &[10, 9])]),
            vec!["cast.decline", "effect.bottom"],
        ),
        (
            "same-name-is-skipped",
            with(
                trickery_world(&[Island, Bears, Lion, Island]),
                vec![trickery(Some(1), Some(true), &[]), ResolveAll],
            ),
            vec!["effect.exile-until", "filter.name"],
        ),
        (
            "all-lands-nothing-to-cast",
            with(
                trickery_world(&[Island, Island, Island, Island]),
                vec![trickery(Some(1), None, &[10, 8, 9])],
            ),
            vec!["effect.exile-until", "filter.nonland"],
        ),
        (
            "cast-answer-without-a-card-rejected",
            with(
                trickery_world(&[Island, Island, Island, Island]),
                vec![trickery(Some(1), Some(false), &[10, 8, 9])],
            ),
            vec!["cast.decline"],
        ),
        (
            "library-runs-out-while-milling",
            with(
                trickery_world(&[Island, Lion]),
                vec![trickery(Some(3), None, &[])],
            ),
            vec!["random.mill", "library.empty"],
        ),
        (
            "empty-library",
            with(trickery_world(&[]), vec![trickery(Some(2), None, &[])]),
            vec!["library.empty"],
        ),
        (
            "library-runs-out-while-exiling",
            with(
                trickery_world(&[Island, Island, Island]),
                vec![trickery(Some(1), None, &[9, 8])],
            ),
            vec!["library.empty", "effect.bottom"],
        ),
        (
            "uncounterable-spell-stays-rest-happens",
            two_player(
                trickery_world(&[Island, Lion]),
                vec![
                    CastCreature {
                        index: 3,
                        player: 1,
                    },
                    cast(0, 0, vec![3]),
                    trickery(Some(1), Some(true), &[]),
                    ResolveAll,
                ],
            ),
            vec!["effect.counter", "cast.free"],
        ),
        (
            "counters-an-instant",
            two_player(
                trickery_world(&[Island, Bolt, Lion]),
                vec![
                    cast(2, 1, vec![5]),
                    cast(0, 0, vec![2]),
                    trickery(Some(1), Some(true), &[]),
                    ResolveAll,
                ],
            ),
            vec!["effect.counter", "filter.name"],
        ),
        (
            "exiled-instant-free-cast-fails-closed",
            with(
                trickery_world(&[Island, Bolt, Lion]),
                vec![trickery(Some(1), Some(true), &[])],
            ),
            vec!["cast.free"],
        ),
        (
            "exiled-instant-may-be-declined",
            with(
                trickery_world(&[Island, Bolt, Lion]),
                vec![trickery(Some(1), Some(false), &[])],
            ),
            vec!["cast.decline"],
        ),
        (
            "target-gone-does-nothing",
            with(
                standard(),
                vec![Exile(1), trickery(Some(1), Some(true), &[])],
            ),
            vec!["target.legality"],
        ),
        (
            "second-trickery-fizzles",
            with(
                standard(),
                vec![
                    cast(4, 0, vec![1]),
                    trickery(Some(1), Some(false), &[10, 9, 8]),
                    trickery(Some(3), Some(true), &[]),
                ],
            ),
            vec!["target.legality"],
        ),
        (
            "counter-own-spell-mills-own-library",
            two_player(
                {
                    let mut world = trickery_world(&[]);
                    world.extend(library(0, &[Island, Trinket, Island]));
                    world
                },
                vec![
                    CastCreature {
                        index: 6,
                        player: 0,
                    },
                    cast(0, 0, vec![6]),
                    trickery(Some(1), Some(true), &[]),
                    ResolveAll,
                ],
            ),
            vec!["effect.counter", "player.controller"],
        ),
        (
            "missing-random-rejected",
            with(standard(), vec![trickery(None, Some(true), &[9, 8])]),
            vec!["random.choice"],
        ),
        (
            "random-zero-rejected",
            with(standard(), vec![trickery(Some(0), Some(true), &[])]),
            vec!["random.choice"],
        ),
        (
            "random-four-rejected",
            with(standard(), vec![trickery(Some(4), Some(true), &[])]),
            vec!["random.choice"],
        ),
        (
            "missing-cast-answer-rejected",
            with(standard(), vec![trickery(Some(1), None, &[9, 8])]),
            vec!["cast.decline"],
        ),
        (
            "incomplete-bottom-order-rejected",
            with(standard(), vec![trickery(Some(1), Some(true), &[9])]),
            vec!["effect.bottom"],
        ),
        (
            "duplicate-bottom-order-rejected",
            with(standard(), vec![trickery(Some(1), Some(true), &[9, 9])]),
            vec!["effect.bottom"],
        ),
        (
            "bottoming-the-cast-card-rejected",
            with(standard(), vec![trickery(Some(1), Some(true), &[9, 8, 10])]),
            vec!["effect.bottom"],
        ),
        (
            "order-for-a-single-card-rejected",
            with(standard(), vec![trickery(Some(2), Some(true), &[9])]),
            vec!["effect.bottom"],
        ),
        (
            "plain-resolution-needs-answers",
            with(standard(), vec![Resolve]),
            vec!["random.choice"],
        ),
        (
            "commander-exiled-fails-closed",
            with(
                trickery_world(&[Island, Commander, Lion]),
                vec![trickery(Some(1), Some(true), &[])],
            ),
            vec!["commander.fail-closed"],
        ),
        (
            "permanent-target-rejected",
            two_player(standard(), vec![cast(0, 0, vec![5])]),
            vec!["target.stack"],
        ),
        (
            "needs-a-target",
            two_player(standard(), vec![cast(0, 0, vec![])]),
            vec!["target.stack"],
        ),
    ]
}

/// Reckless Handling's world: 0 Reckless Handling (A's hand), then `hand` (A's hand), then
/// A's library, top first.
fn reckless_world(hand: &[RsRole], a_library: &[RsRole]) -> Vec<RsCard> {
    let mut world = vec![card(RsRole::UnderTest, 0, RsZone::Hand)];
    world.extend(hand.iter().map(|role| card(*role, 0, RsZone::Hand)));
    world.extend(library(0, a_library));
    world
}

fn reckless(search: Option<usize>, discard: Option<usize>) -> RsStep {
    RsStep::Reckless { search, discard }
}

fn reckless_cases() -> Vec<Case> {
    use RsRole::*;
    use RsStep::*;
    let run = |players: usize, world: Vec<RsCard>, resolve: RsStep| RsScenario {
        players,
        world,
        steps: vec![cast(0, 0, vec![]), resolve],
    };
    // Library (from index 1 + hand size): Island, Trinket, Construct, Island.
    let stocked = [Island, Trinket, Construct, Island];
    vec![
        (
            "tutored-artifact-discarded-deals-damage",
            run(2, reckless_world(&[], &stocked), reckless(Some(2), Some(2))),
            vec!["effect.tutor", "effect.discard", "effect.damage"],
        ),
        (
            "nonartifact-discarded-no-damage",
            run(
                2,
                reckless_world(&[Bears], &stocked),
                reckless(Some(3), Some(1)),
            ),
            vec!["effect.discard", "effect.damage"],
        ),
        (
            "other-artifact-discarded-deals-damage",
            run(
                2,
                reckless_world(&[Construct], &stocked),
                reckless(Some(3), Some(1)),
            ),
            vec!["effect.discard", "effect.damage"],
        ),
        (
            "artifact-creature-tutored",
            run(
                2,
                reckless_world(&[Bears], &stocked),
                reckless(Some(4), Some(4)),
            ),
            vec!["effect.tutor", "filter.artifact"],
        ),
        (
            "fail-to-find-still-discards",
            run(
                2,
                reckless_world(&[Bears], &[Island, Island]),
                reckless(None, Some(1)),
            ),
            vec!["effect.tutor", "effect.discard"],
        ),
        (
            "may-fail-to-find-with-an-artifact-left",
            run(
                2,
                reckless_world(&[Trinket], &stocked),
                reckless(None, Some(1)),
            ),
            vec!["effect.tutor", "effect.damage"],
        ),
        (
            "fail-to-find-with-empty-hand",
            run(2, reckless_world(&[], &[Island]), reckless(None, None)),
            vec!["hand.empty"],
        ),
        (
            "empty-hand-discard-rejected",
            run(2, reckless_world(&[], &[Island]), reckless(None, Some(1))),
            vec!["hand.empty"],
        ),
        (
            "missing-discard-rejected",
            run(
                2,
                reckless_world(&[Bears], &stocked),
                reckless(Some(3), None),
            ),
            vec!["random.choice"],
        ),
        (
            "discard-from-library-rejected",
            run(
                2,
                reckless_world(&[Bears], &stocked),
                reckless(Some(3), Some(5)),
            ),
            vec!["effect.discard"],
        ),
        (
            "discard-itself-rejected",
            run(
                2,
                reckless_world(&[Bears], &stocked),
                reckless(Some(3), Some(0)),
            ),
            vec!["effect.discard"],
        ),
        (
            "nonartifact-search-rejected",
            run(
                2,
                reckless_world(&[Bears], &stocked),
                reckless(Some(2), Some(1)),
            ),
            vec!["filter.artifact"],
        ),
        (
            "plain-resolution-needs-answers",
            run(2, reckless_world(&[Bears], &stocked), Resolve),
            vec!["random.choice"],
        ),
        (
            "three-players-both-opponents-damaged",
            run(3, reckless_world(&[], &stocked), reckless(Some(2), Some(2))),
            vec!["effect.damage", "player.each-opponent"],
        ),
        (
            "four-players-every-opponent-damaged",
            run(
                4,
                reckless_world(&[Bears], &stocked),
                reckless(Some(3), Some(3)),
            ),
            vec!["effect.damage", "player.each-opponent"],
        ),
        (
            "trickery-answers-rejected",
            RsScenario {
                players: 2,
                world: reckless_world(&[Bears], &stocked),
                steps: vec![cast(0, 0, vec![]), trickery(Some(1), None, &[])],
            },
            vec!["random.choice"],
        ),
    ]
}

/// Counterspell's and Negate's cases, in Tibalt's Trickery's world (0 and 4: the counter
/// under test in A's hand; 1 Bears, 2 Murder Bolt, 3 Tyrranax Rex in B's hand; 5 Lion on
/// A's battlefield; 6 Bears in A's hand). The same scripts run for both cards: Negate's
/// noncreature filter makes its casts at creature spells illegal.
fn counter_cases() -> Vec<Case> {
    use RsRole::*;
    use RsStep::*;
    let world = || trickery_world(&[Island]);
    let bears = CastCreature {
        index: 1,
        player: 1,
    };
    let bolt_on_lion = cast(2, 1, vec![5]);
    vec![
        (
            "counters-a-creature-spell",
            two_player(
                world(),
                vec![bears.clone(), cast(0, 0, vec![1]), ResolveAll],
            ),
            vec!["effect.counter", "target.spell", "filter.noncreature"],
        ),
        (
            "counters-a-noncreature-spell",
            two_player(
                world(),
                vec![bolt_on_lion.clone(), cast(0, 0, vec![2]), ResolveAll],
            ),
            vec!["effect.counter", "target.spell", "filter.noncreature"],
        ),
        (
            "uncounterable-spell-stays",
            two_player(
                world(),
                vec![
                    CastCreature {
                        index: 3,
                        player: 1,
                    },
                    cast(0, 0, vec![3]),
                    ResolveAll,
                ],
            ),
            vec!["counter.prevented"],
        ),
        (
            "target-gone-does-nothing",
            two_player(
                world(),
                vec![bolt_on_lion.clone(), cast(0, 0, vec![2]), Exile(2), Resolve],
            ),
            vec!["target.legality"],
        ),
        (
            "second-counter-fizzles",
            two_player(
                world(),
                vec![
                    bolt_on_lion.clone(),
                    cast(0, 0, vec![2]),
                    cast(4, 0, vec![2]),
                    Resolve,
                    Resolve,
                ],
            ),
            vec!["target.legality", "effect.counter"],
        ),
        (
            "counters-a-counter",
            two_player(
                world(),
                vec![
                    bolt_on_lion.clone(),
                    cast(0, 0, vec![2]),
                    cast(4, 0, vec![0]),
                    ResolveAll,
                ],
            ),
            vec!["effect.counter", "target.spell"],
        ),
        (
            "counters-own-spell",
            two_player(
                world(),
                vec![
                    CastCreature {
                        index: 6,
                        player: 0,
                    },
                    cast(0, 0, vec![6]),
                    ResolveAll,
                ],
            ),
            vec!["effect.counter", "player.controller"],
        ),
        (
            "no-target-rejected",
            two_player(world(), vec![cast(0, 0, vec![])]),
            vec!["target.spell"],
        ),
        (
            "permanent-target-rejected",
            two_player(world(), vec![cast(0, 0, vec![5])]),
            vec!["target.spell"],
        ),
        (
            "commander-spell-fails-closed",
            two_player(
                {
                    let mut world = world();
                    world.push(card(Commander, 1, RsZone::Hand));
                    world
                },
                vec![
                    CastCreature {
                        index: 8,
                        player: 1,
                    },
                    cast(0, 0, vec![8]),
                    Resolve,
                ],
            ),
            vec!["commander.fail-closed"],
        ),
    ]
}

/// Demonic Tutor's cases: the Gamble world, resolved with a plain search answer: any card is
/// tutored (unrevealed, the library shuffled), nothing is discarded, and the search cannot be
/// declined while the library has a card.
fn demonic_tutor_cases() -> Vec<Case> {
    use RsRole::*;
    use RsStep::*;
    let run = |players: usize, world: Vec<RsCard>, resolve: RsStep| RsScenario {
        players,
        world,
        steps: vec![cast(0, 0, vec![]), resolve],
    };
    let tutor = |search: Option<usize>| Tutor { search };
    // Library (from index 1 + hand size): Island, Bears, Trinket, Island.
    let stocked = [Island, Bears, Trinket, Island];
    vec![
        (
            "tutors-a-land",
            run(2, reckless_world(&[], &stocked), tutor(Some(1))),
            vec!["effect.tutor", "filter.any"],
        ),
        (
            "tutors-a-creature-and-keeps-the-hand",
            run(2, reckless_world(&[Lion], &stocked), tutor(Some(3))),
            vec!["effect.tutor", "filter.any", "effect.no-discard"],
        ),
        (
            "tutors-an-artifact",
            run(2, reckless_world(&[Construct], &stocked), tutor(Some(4))),
            vec!["effect.tutor", "filter.any", "effect.no-discard"],
        ),
        (
            "unqualified-search-cannot-decline",
            run(2, reckless_world(&[Lion], &stocked), tutor(None)),
            vec!["effect.tutor", "filter.any"],
        ),
        (
            "fail-to-find-from-empty-library",
            run(2, reckless_world(&[Lion], &[]), tutor(None)),
            vec!["effect.tutor", "library.empty"],
        ),
        (
            "search-hand-card-rejected",
            run(2, reckless_world(&[Lion], &stocked), tutor(Some(1))),
            vec!["effect.tutor"],
        ),
        (
            "plain-resolution-takes-a-card",
            run(2, reckless_world(&[Lion], &stocked), Resolve),
            vec!["effect.tutor"],
        ),
        (
            "random-discard-answer-rejected",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(Some(3), Some(1)),
            ),
            vec!["effect.no-discard"],
        ),
        (
            "three-players-only-the-caster-searches",
            run(3, reckless_world(&[], &stocked), tutor(Some(2))),
            vec!["effect.tutor", "player.controller"],
        ),
    ]
}

/// Eladamri's Call's cases: the Gamble world, resolved with a plain search answer: only a
/// creature card (an artifact creature included) is tutored, revealed, the library shuffled;
/// the search may fail to find; nothing is discarded; two copies stack and resolve in order.
fn eladamris_call_cases() -> Vec<Case> {
    use RsRole::*;
    use RsStep::*;
    let run = |players: usize, world: Vec<RsCard>, resolve: RsStep| RsScenario {
        players,
        world,
        steps: vec![cast(0, 0, vec![]), resolve],
    };
    let tutor = |search: Option<usize>| Tutor { search };
    // Library (from index 1 + hand size): Island, Bears, Trinket, Construct, Lion.
    let stocked = [Island, Bears, Trinket, Construct, Lion];
    vec![
        (
            "tutors-a-creature-revealed",
            run(2, reckless_world(&[], &stocked), tutor(Some(2))),
            vec!["effect.tutor", "filter.creature", "effect.reveal"],
        ),
        (
            "tutors-an-artifact-creature",
            run(2, reckless_world(&[Lion], &stocked), tutor(Some(5))),
            vec!["effect.tutor", "filter.creature", "effect.no-discard"],
        ),
        (
            "tutors-a-white-creature",
            run(2, reckless_world(&[], &stocked), tutor(Some(5))),
            vec!["effect.tutor", "filter.creature"],
        ),
        (
            "noncreature-artifact-rejected",
            run(2, reckless_world(&[], &stocked), tutor(Some(3))),
            vec!["filter.creature"],
        ),
        (
            "land-rejected",
            run(2, reckless_world(&[], &stocked), tutor(Some(1))),
            vec!["filter.creature"],
        ),
        (
            "may-fail-to-find",
            run(2, reckless_world(&[Lion], &stocked), tutor(None)),
            vec!["effect.tutor", "library.fail-to-find"],
        ),
        (
            "no-creature-finds-nothing",
            run(2, reckless_world(&[], &[Island, Trinket]), tutor(None)),
            vec!["effect.tutor", "filter.creature"],
        ),
        (
            "search-hand-card-rejected",
            run(2, reckless_world(&[Lion], &stocked), tutor(Some(1))),
            vec!["effect.tutor"],
        ),
        (
            "plain-resolution-takes-first-creature",
            run(2, reckless_world(&[], &stocked), Resolve),
            vec!["effect.tutor"],
        ),
        (
            "random-discard-answer-rejected",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(Some(3), Some(1)),
            ),
            vec!["effect.no-discard"],
        ),
        (
            "three-players-only-the-caster-searches",
            run(3, reckless_world(&[], &stocked), tutor(Some(2))),
            vec!["effect.tutor", "player.controller"],
        ),
        (
            "two-copies-resolve-in-order",
            RsScenario {
                players: 2,
                world: reckless_world(&[UnderTest], &stocked),
                steps: vec![
                    cast(0, 0, vec![]),
                    cast(1, 0, vec![]),
                    tutor(Some(3)),
                    tutor(Some(6)),
                ],
            },
            vec!["effect.tutor", "stack.order"],
        ),
    ]
}

/// Gamble's cases: the same world and resolution step as Reckless Handling's, but any card is
/// tutored (unrevealed) and the random discard never deals damage.
fn gamble_cases() -> Vec<Case> {
    use RsRole::*;
    use RsStep::*;
    let run = |players: usize, world: Vec<RsCard>, resolve: RsStep| RsScenario {
        players,
        world,
        steps: vec![cast(0, 0, vec![]), resolve],
    };
    // Library (from index 1 + hand size): Island, Bears, Trinket, Island.
    let stocked = [Island, Bears, Trinket, Island];
    vec![
        (
            "tutored-card-discarded",
            run(2, reckless_world(&[], &stocked), reckless(Some(4), Some(4))),
            vec!["effect.tutor", "effect.discard", "filter.any"],
        ),
        (
            "tutored-land-kept-other-card-discarded",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(Some(2), Some(1)),
            ),
            vec!["effect.tutor", "effect.discard", "filter.any"],
        ),
        (
            "tutored-creature-card",
            run(2, reckless_world(&[], &stocked), reckless(Some(2), Some(2))),
            vec!["effect.tutor", "filter.any"],
        ),
        (
            "artifact-discard-deals-no-damage",
            run(
                2,
                reckless_world(&[Construct], &stocked),
                reckless(Some(4), Some(1)),
            ),
            vec!["effect.discard", "effect.no-damage"],
        ),
        (
            "tutored-artifact-discarded-deals-no-damage",
            run(2, reckless_world(&[], &stocked), reckless(Some(3), Some(3))),
            vec!["effect.discard", "effect.no-damage"],
        ),
        (
            "unqualified-search-cannot-decline",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(None, Some(1)),
            ),
            vec!["effect.tutor", "filter.any"],
        ),
        (
            "fail-to-find-from-empty-library-still-discards",
            run(2, reckless_world(&[Lion], &[]), reckless(None, Some(1))),
            vec!["effect.tutor", "effect.discard", "library.empty"],
        ),
        (
            "fail-to-find-with-empty-hand",
            run(2, reckless_world(&[], &[]), reckless(None, None)),
            vec!["hand.empty"],
        ),
        (
            "empty-hand-discard-rejected",
            run(2, reckless_world(&[], &[]), reckless(None, Some(0))),
            vec!["hand.empty"],
        ),
        (
            "missing-discard-rejected",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(Some(3), None),
            ),
            vec!["random.choice"],
        ),
        (
            "discard-from-library-rejected",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(Some(3), Some(5)),
            ),
            vec!["effect.discard"],
        ),
        (
            "discard-itself-rejected",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(Some(3), Some(0)),
            ),
            vec!["effect.discard"],
        ),
        (
            "search-hand-card-rejected",
            run(
                2,
                reckless_world(&[Lion], &stocked),
                reckless(Some(1), Some(1)),
            ),
            vec!["effect.tutor"],
        ),
        (
            "plain-resolution-needs-answers",
            run(2, reckless_world(&[Lion], &stocked), Resolve),
            vec!["random.choice"],
        ),
        (
            "trickery-answers-rejected",
            RsScenario {
                players: 2,
                world: reckless_world(&[Lion], &stocked),
                steps: vec![cast(0, 0, vec![]), trickery(Some(1), None, &[])],
            },
            vec!["random.choice"],
        ),
        (
            "three-players-artifact-discard-no-damage",
            run(
                3,
                reckless_world(&[Construct], &stocked),
                reckless(Some(4), Some(1)),
            ),
            vec!["effect.no-damage", "player.each-opponent"],
        ),
        (
            "four-players-artifact-discard-no-damage",
            run(4, reckless_world(&[], &stocked), reckless(Some(3), Some(3))),
            vec!["effect.no-damage", "player.each-opponent"],
        ),
    ]
}

/// Jeska's Will's world: 0 the spell (A's hand), then A's hand, B's hand, C's hand (three
/// players only when `c_hand` is nonempty or `players == 3` is requested by the case), A's
/// battlefield, B's battlefield, and finally A's library, top first.
fn jeska_world(
    a_hand: &[RsRole],
    b_hand: &[RsRole],
    a_battlefield: &[RsRole],
    a_library: &[RsRole],
) -> Vec<RsCard> {
    let mut world = vec![card(RsRole::UnderTest, 0, RsZone::Hand)];
    world.extend(a_hand.iter().map(|role| card(*role, 0, RsZone::Hand)));
    world.extend(b_hand.iter().map(|role| card(*role, 1, RsZone::Hand)));
    world.extend(
        a_battlefield
            .iter()
            .map(|role| card(*role, 0, RsZone::Battlefield)),
    );
    world.extend(library(0, a_library));
    world
}

fn jeska(opponent: Option<usize>, exile: bool) -> RsStep {
    RsStep::CastJeskasWill {
        index: 0,
        player: 0,
        opponent,
        exile,
    }
}

fn jeska_cases() -> Vec<Case> {
    use RsRole::*;
    use RsStep::*;
    let two = |world: Vec<RsCard>, steps: Vec<RsStep>| RsScenario {
        players: 2,
        world,
        steps,
    };
    // Library for the exile cases (from the library's first index): Island, Bears, Trinket,
    // Lion (the fourth card stays on the library).
    let stocked = [Island, Bears, Trinket, Lion];
    let mut cases: Vec<Case> = Vec::new();
    // Mode one: one {R} per card in the target opponent's hand.
    cases.push((
        "mode-one-adds-red-per-card-in-opponent-hand",
        two(
            jeska_world(&[], &[Bears, Lion, Island], &[], &[]),
            vec![jeska(Some(1), false), Resolve],
        ),
        vec!["mode.first", "effect.mana", "player.target-opponent"],
    ));
    cases.push((
        "mode-one-empty-opponent-hand-adds-nothing",
        two(
            jeska_world(&[], &[], &[], &[]),
            vec![jeska(Some(1), false), Resolve],
        ),
        vec!["mode.first", "hand.empty"],
    ));
    cases.push((
        "mode-one-does-not-count-own-hand",
        two(
            jeska_world(&[Bears, Lion], &[Island], &[], &[]),
            vec![jeska(Some(1), false), Resolve],
        ),
        vec!["mode.first", "effect.mana"],
    ));
    cases.push((
        "mode-one-counts-the-hand-on-resolution",
        two(
            jeska_world(&[], &[Bears, Lion], &[], &[]),
            vec![jeska(Some(1), false), Exile(2), Resolve],
        ),
        vec!["mode.first", "effect.mana", "resolution.recheck"],
    ));
    cases.push((
        "mode-one-does-not-exile-or-draw",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![jeska(Some(1), false), Resolve],
        ),
        vec!["mode.first", "mode.exclusive"],
    ));
    // Mode two: exile the top three cards and play them this turn.
    cases.push((
        "mode-two-exiles-top-three-and-they-can-be-played",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![
                jeska(None, true),
                Resolve,
                PlayLand {
                    index: 2,
                    player: 0,
                },
                CastCreature {
                    index: 3,
                    player: 0,
                },
            ],
        ),
        vec!["mode.second", "effect.exile", "effect.play-from-exile"],
    ));
    cases.push((
        "mode-two-exiled-nonland-cannot-be-played-by-the-opponent",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![
                jeska(None, true),
                Resolve,
                CastCreature {
                    index: 3,
                    player: 1,
                },
            ],
        ),
        vec!["mode.second", "effect.play-from-exile"],
    ));
    cases.push((
        "mode-two-fourth-card-is-not-exiled-or-playable",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![
                jeska(None, true),
                Resolve,
                CastCreature {
                    index: 5,
                    player: 0,
                },
            ],
        ),
        vec!["mode.second", "effect.exile"],
    ));
    cases.push((
        "mode-two-permission-ends-at-end-of-turn",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![
                jeska(None, true),
                Resolve,
                NextOwnMainPhase,
                CastCreature {
                    index: 3,
                    player: 0,
                },
            ],
        ),
        vec!["mode.second", "effect.duration"],
    ));
    cases.push((
        "mode-two-short-library-exiles-what-is-there",
        two(
            jeska_world(&[], &[], &[], &[Island, Bears]),
            vec![jeska(None, true), Resolve],
        ),
        vec!["mode.second", "library.short"],
    ));
    cases.push((
        "mode-two-empty-library-does-nothing",
        two(
            jeska_world(&[], &[], &[], &[]),
            vec![jeska(None, true), Resolve],
        ),
        vec!["mode.second", "library.empty"],
    ));
    cases.push((
        "mode-two-does-not-add-mana",
        two(
            jeska_world(&[], &[Bears, Lion], &[], &stocked),
            vec![jeska(None, true), Resolve],
        ),
        vec!["mode.second", "mode.exclusive"],
    ));
    // Both modes need a commander under the caster's control as the spell is cast.
    cases.push((
        "both-modes-with-a-commander",
        two(
            jeska_world(&[], &[Bears, Lion], &[Commander], &stocked),
            vec![jeska(Some(1), true), Resolve],
        ),
        vec![
            "mode.both",
            "condition.commander",
            "effect.mana",
            "effect.exile",
        ],
    ));
    cases.push((
        "both-modes-without-a-commander-rejected",
        two(
            jeska_world(&[], &[Bears, Lion], &[Bears], &stocked),
            vec![jeska(Some(1), true)],
        ),
        vec!["mode.both", "condition.commander"],
    ));
    cases.push((
        "both-modes-with-only-the-opponents-commander-rejected",
        two(
            {
                let mut world = jeska_world(&[], &[Bears, Lion], &[], &stocked);
                world.push(card(Commander, 1, RsZone::Battlefield));
                world
            },
            vec![jeska(Some(1), true)],
        ),
        vec!["mode.both", "condition.commander"],
    ));
    cases.push((
        "one-mode-with-a-commander-is-still-legal",
        two(
            jeska_world(&[], &[Bears], &[Commander], &stocked),
            vec![jeska(Some(1), false), Resolve],
        ),
        vec!["mode.first", "condition.commander"],
    ));
    cases.push((
        "no-mode-rejected",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![jeska(None, false)],
        ),
        vec!["mode.none"],
    ));
    // Targets: another player in the game.
    cases.push((
        "targeting-yourself-rejected",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![jeska(Some(0), false)],
        ),
        vec!["player.target-opponent"],
    ));
    cases.push((
        "targeting-a-missing-player-rejected",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![jeska(Some(5), false)],
        ),
        vec!["player.target-opponent"],
    ));
    cases.push((
        "three-players-target-the-larger-hand",
        RsScenario {
            players: 3,
            world: {
                let mut world = jeska_world(&[], &[Bears], &[], &[]);
                world.extend([Lion, Island, Trinket].map(|role| card(role, 2, RsZone::Hand)));
                world
            },
            steps: vec![jeska(Some(2), false), Resolve],
        },
        vec![
            "mode.first",
            "player.target-opponent",
            "player.each-opponent",
        ],
    ));
    cases.push((
        "three-players-target-the-smaller-hand",
        RsScenario {
            players: 3,
            world: {
                let mut world = jeska_world(&[], &[Bears], &[], &[]);
                world.extend([Lion, Island, Trinket].map(|role| card(role, 2, RsZone::Hand)));
                world
            },
            steps: vec![jeska(Some(1), false), Resolve],
        },
        vec![
            "mode.first",
            "player.target-opponent",
            "player.each-opponent",
        ],
    ));
    // A target that left the game is illegal on resolution.
    cases.push((
        "only-mode-with-an-eliminated-target-does-nothing",
        RsScenario {
            players: 3,
            world: {
                let mut world = jeska_world(&[], &[Bears, Lion], &[], &stocked);
                world.extend([Island].map(|role| card(role, 2, RsZone::Hand)));
                world
            },
            steps: vec![jeska(Some(1), false), Eliminate(1), Resolve],
        },
        vec!["mode.first", "resolution.recheck"],
    ));
    cases.push((
        "both-modes-with-an-eliminated-target-still-exiles",
        RsScenario {
            players: 3,
            world: {
                let mut world = jeska_world(&[], &[Bears, Lion], &[Commander], &stocked);
                world.extend([Island].map(|role| card(role, 2, RsZone::Hand)));
                world
            },
            steps: vec![jeska(Some(1), true), Eliminate(1), Resolve],
        },
        vec!["mode.both", "resolution.recheck", "effect.exile"],
    ));
    // The generic cast paths cannot cast it.
    cases.push((
        "plain-cast-needs-a-mode-choice",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![cast(0, 0, vec![])],
        ),
        vec!["mode.none"],
    ));
    cases.push((
        "single-mode-cast-path-rejects-the-player-target",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![cast(0, 0, vec![1])],
        ),
        vec!["player.target-opponent"],
    ));
    cases.push((
        "trickery-answers-rejected",
        two(
            jeska_world(&[], &[Bears], &[], &stocked),
            vec![jeska(Some(1), false), trickery(Some(1), None, &[])],
        ),
        vec!["random.choice"],
    ));
    cases
}

/// Scenarios for the card, `Some(vec![])` if it has no family part, or `None` if it has an
/// unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Trickery => ("tibalts-trickery", trickery_cases()),
        Shape::Reckless => ("reckless-handling", reckless_cases()),
        Shape::Gamble => ("gamble", gamble_cases()),
        Shape::DemonicTutor => ("demonic-tutor", demonic_tutor_cases()),
        Shape::EladamrisCall => ("eladamris-call", eladamris_call_cases()),
        Shape::Counter => ("counter", counter_cases()),
        Shape::Jeska => ("jeskas-will", jeska_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::RandomSpells { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

/// Upper bound on stack objects resolved per `ResolveAll`.
const MAX_RESOLUTIONS: usize = 16;

fn set_main(state: &mut GameState) -> Result<(), EngineError> {
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()
}

/// The target id of world card `index`: its permanent on the battlefield, otherwise its
/// current object's legacy id (a spell on the stack, or a card elsewhere that no target spec
/// accepts).
fn target_id(
    state: &GameState,
    world: &[game::CardInstanceId],
    index: usize,
) -> Result<ObjectId, EngineError> {
    let card = *world.get(index).ok_or(EngineError::IllegalSelection)?;
    if state.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield
        && let Some(id) = state.registered_permanents.get(&card)
    {
        return Ok(*id);
    }
    state.legacy_object_id(card)
}

fn world_card(
    world: &[game::CardInstanceId],
    index: usize,
) -> Result<game::CardInstanceId, EngineError> {
    world
        .get(index)
        .copied()
        .ok_or(EngineError::IllegalSelection)
}

fn add_cost_mana(
    state: &mut GameState,
    player: usize,
    card: game::CardInstanceId,
) -> Result<(), EngineError> {
    let cost = state
        .definitions
        .get(&card)
        .ok_or(EngineError::MissingDefinition)?
        .mana_cost
        .clone();
    for symbol in cost {
        let (color, shared, amount) = match symbol {
            ManaSymbol::Generic(amount) => (ColoredMana::Colorless, game::Mana::Colorless, amount),
            ManaSymbol::White => (ColoredMana::White, game::Mana::White, 1),
            ManaSymbol::Blue => (ColoredMana::Blue, game::Mana::Blue, 1),
            ManaSymbol::Black => (ColoredMana::Black, game::Mana::Black, 1),
            ManaSymbol::Red => (ColoredMana::Red, game::Mana::Red, 1),
            ManaSymbol::Green => (ColoredMana::Green, game::Mana::Green, 1),
            _ => return Err(EngineError::UnsupportedCost),
        };
        *state.players[player].mana.entry(color).or_default() += amount;
        state
            .game
            .player_mut(game::PlayerId::new(player as u32))
            .map_err(EngineError::Game)?
            .add_mana(shared, u32::from(amount))
            .map_err(EngineError::Game)?;
    }
    Ok(())
}

fn step_error(
    state: &mut GameState,
    world: &[game::CardInstanceId],
    step: &RsStep,
) -> Result<Option<EngineError>, EngineError> {
    Ok(match step {
        RsStep::Cast {
            index,
            player,
            targets,
        } => {
            let targets = targets
                .iter()
                .map(|index| target_id(state, world, *index))
                .collect::<Result<Vec<_>, _>>()?;
            let spell = world_card(world, *index)?;
            if targets.is_empty()
                && state.definitions.get(&spell).is_some_and(|definition| {
                    definition
                        .abilities
                        .iter()
                        .all(|ability| ability.targets.is_empty())
                })
            {
                state.cast_spell(spell, *player).err()
            } else {
                state
                    .cast_spell_with_choice(spell, *player, ModeChoice { mode: 0, targets })
                    .err()
            }
        }
        RsStep::CastCreature { index, player } => {
            let creature = world_card(world, *index)?;
            add_cost_mana(state, *player, creature)?;
            state.cast_permanent_paying_mana(creature, *player).err()
        }
        RsStep::Trickery {
            random,
            cast,
            bottom,
        } => {
            let bottom_order = bottom
                .iter()
                .map(|index| world_card(world, *index))
                .collect::<Result<Vec<_>, _>>()?;
            state
                .resolve_top_with_trickery_choice(TrickeryChoice {
                    random: *random,
                    cast: *cast,
                    bottom_order,
                })
                .err()
        }
        RsStep::Tutor { search } => {
            let search = match search {
                Some(index) => LibrarySearchChoice::Select(vec![world_card(world, *index)?]),
                None => LibrarySearchChoice::Decline,
            };
            state.resolve_top_with_search_choice(None, search).err()
        }
        RsStep::Reckless { search, discard } => {
            let search = match search {
                Some(index) => LibrarySearchChoice::Select(vec![world_card(world, *index)?]),
                None => LibrarySearchChoice::Decline,
            };
            let discard = discard.map(|index| world_card(world, index)).transpose()?;
            state.resolve_top_with_random_discard(search, discard).err()
        }
        RsStep::CastJeskasWill {
            index,
            player,
            opponent,
            exile,
        } => state
            .cast_jeskas_will(
                world_card(world, *index)?,
                *player,
                JeskasWillChoice {
                    opponent: *opponent,
                    exile: *exile,
                },
            )
            .err(),
        RsStep::PlayLand { index, player } => state
            .play_land(
                world_card(world, *index)?,
                *player,
                game::EntryChoice::FirstLegal,
            )
            .err(),
        RsStep::NextOwnMainPhase => {
            for _ in 0..state.players.len() {
                state.end_turn();
            }
            set_main(state)?;
            None
        }
        RsStep::Eliminate(player) => {
            state
                .game
                .player_mut(game::PlayerId::new(*player as u32))
                .map_err(EngineError::Game)?
                .eliminated = true;
            None
        }
        RsStep::Resolve => state.resolve_top(None).err(),
        RsStep::ResolveAll => {
            let mut error = None;
            for _ in 0..MAX_RESOLUTIONS {
                if state.stack.is_empty() {
                    break;
                }
                if let Err(failure) = state.resolve_top(None) {
                    error = Some(failure);
                    break;
                }
            }
            error
        }
        RsStep::Exile(index) => {
            state
                .game
                .move_card(world_card(world, *index)?, game::Zone::Exile)
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
            None
        }
    })
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &RsScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    for entry in &case.world {
        let owner = game::PlayerId::new(entry.owner as u32);
        let zone = match entry.zone {
            RsZone::Battlefield => game::Zone::Battlefield,
            RsZone::Hand => game::Zone::Hand(owner),
            RsZone::Library => game::Zone::Library(owner),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(
            definition,
            entry.owner,
            zone,
            entry.role == RsRole::Commander,
        )?;
        if entry.zone == RsZone::Battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        world.push(id);
    }
    // Library cards are listed top first: moving each to the bottom in listed order leaves
    // the first listed on top.
    for (entry, id) in case.world.iter().zip(world.iter()) {
        if entry.zone == RsZone::Library {
            state
                .game
                .move_within_library_to_bottom(game::PlayerId::new(entry.owner as u32), *id)
                .map_err(EngineError::Game)?;
        }
    }
    set_main(state)?;
    for step in &case.steps {
        if let Some(error) = step_error(state, world, step)? {
            return Ok(Some(error));
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &RsScenario) -> ScenarioSnapshot {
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
    use crate::engine::Event;
    use crate::{mutation::mana_permanent_mutations, verifier::verify_scenarios};

    fn trickery_card() -> CardDefinition {
        crate::generated::tibalts_trickery::definition().clone()
    }

    fn reckless_card() -> CardDefinition {
        crate::generated::reckless_handling::definition().clone()
    }

    fn gamble_card() -> CardDefinition {
        crate::generated::gamble::definition().clone()
    }

    fn jeskas_card() -> CardDefinition {
        crate::generated::jeskas_will::definition().clone()
    }

    fn jes(id: &str) -> Played {
        play(&jeskas_card(), jeska_cases(), id)
    }

    fn red(played: &Played, player: usize) -> u8 {
        played.state.players[player]
            .mana
            .get(&ColoredMana::Red)
            .copied()
            .unwrap_or(0)
    }

    fn gam(id: &str) -> Played {
        play(&gamble_card(), gamble_cases(), id)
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

        /// The library of `owner`, top first, as world indexes.
        fn library(&self, owner: u32) -> Vec<usize> {
            self.state
                .game
                .cards_in(game::Zone::Library(game::PlayerId::new(owner)))
                .iter()
                .rev()
                .map(|card| self.world.iter().position(|id| id == card).unwrap())
                .collect()
        }
    }

    fn play(card: &CardDefinition, cases: Vec<Case>, id: &str) -> Played {
        let (_, case, _) = cases
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, &case, &mut world).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    fn trick(id: &str) -> Played {
        play(&trickery_card(), trickery_cases(), id)
    }

    fn reck(id: &str) -> Played {
        play(&reckless_card(), reckless_cases(), id)
    }

    fn graveyard(owner: u32) -> game::Zone {
        game::Zone::Graveyard(game::PlayerId::new(owner))
    }

    #[test]
    fn trickery_counters_mills_the_random_number_and_casts_free() {
        let one = trick("random-one-mills-one-casts-lion");
        assert_eq!(one.error, None);
        assert_eq!(one.zone(1), graveyard(1));
        assert_eq!(one.zone(7), graveyard(1));
        assert_eq!(one.zone(10), game::Zone::Battlefield);
        assert_eq!(one.zone(0), graveyard(0));
        // Islands 8 and 9 were exiled, then bottomed in the given order (9, then 8
        // bottommost) under the untouched Island 11.
        assert_eq!(one.library(1), vec![11, 9, 8]);
        assert!(one.state.game.cards_in(game::Zone::Exile).is_empty());
        assert!(one.state.events.contains(&Event::RandomNumberChosen(1)));
        let two = trick("random-two-mills-two");
        assert_eq!(two.error, None);
        assert_eq!(two.zone(8), graveyard(1));
        assert_eq!(two.zone(9), game::Zone::Library(game::PlayerId::new(1)));
        assert_eq!(two.library(1), vec![11, 9]);
        let three = trick("random-three-mills-three");
        assert_eq!(three.zone(9), graveyard(1));
        assert_eq!(three.zone(10), game::Zone::Battlefield);
        assert_eq!(three.library(1), vec![11]);
        let declined = trick("decline-bottoms-the-card-too");
        assert_eq!(declined.error, None);
        assert_eq!(declined.library(1), vec![11, 10, 9]);
    }

    #[test]
    fn trickery_exiles_until_a_nonland_card_with_another_name() {
        let skipped = trick("same-name-is-skipped");
        assert_eq!(skipped.error, None);
        // The library's Grizzly Bears (8) shares the countered spell's name: exiled, bottomed.
        assert_eq!(skipped.zone(9), game::Zone::Battlefield);
        assert_eq!(skipped.library(1), vec![10, 8]);
        let lands = trick("all-lands-nothing-to-cast");
        assert_eq!(lands.error, None);
        assert_eq!(lands.library(1), vec![10, 8, 9]);
        assert_eq!(lands.state.stack.len(), 0);
        let instant = trick("counters-an-instant");
        assert_eq!(instant.error, None);
        assert_eq!(instant.zone(5), game::Zone::Battlefield);
        // "Murder Bolt" in the library (8) shares the countered instant's name.
        assert_eq!(instant.zone(9), game::Zone::Battlefield);
        assert_eq!(instant.library(1), vec![8]);
        for (id, error) in [
            (
                "cast-answer-without-a-card-rejected",
                EngineError::IllegalSelection,
            ),
            (
                "exiled-instant-free-cast-fails-closed",
                EngineError::UnsupportedCopyOrFreeCast,
            ),
            (
                "commander-exiled-fails-closed",
                EngineError::UnsupportedRandomSpellShape,
            ),
        ] {
            let failed = trick(id);
            assert_eq!(failed.error, Some(error), "{id}");
            // Failure leaves the state unchanged: Trickery and its target still on the stack.
            assert_eq!(failed.state.stack.len(), 2, "{id}");
        }
        let declined = trick("exiled-instant-may-be-declined");
        assert_eq!(declined.error, None);
        assert_eq!(declined.library(1), vec![9, 8]);
    }

    #[test]
    fn trickery_handles_short_libraries_uncounterable_and_gone_targets() {
        let short = trick("library-runs-out-while-milling");
        assert_eq!(short.error, None);
        assert_eq!(short.zone(8), graveyard(1));
        assert!(short.library(1).is_empty());
        assert_eq!(trick("empty-library").error, None);
        let exiling = trick("library-runs-out-while-exiling");
        assert_eq!(exiling.library(1), vec![9, 8]);
        let rex = trick("uncounterable-spell-stays-rest-happens");
        assert_eq!(rex.error, None);
        assert_eq!(rex.zone(3), game::Zone::Battlefield);
        assert_eq!(rex.zone(7), graveyard(1));
        assert_eq!(rex.zone(8), game::Zone::Battlefield);
        let gone = trick("target-gone-does-nothing");
        assert_eq!(gone.error, None);
        assert_eq!(gone.zone(7), game::Zone::Library(game::PlayerId::new(1)));
        assert_eq!(gone.state.events.last(), Some(&Event::AbilityFizzled));
        let second = trick("second-trickery-fizzles");
        assert_eq!(second.error, None);
        assert_eq!(second.zone(4), graveyard(0));
        assert_eq!(second.zone(0), graveyard(0));
        // Only the second Trickery milled (one card); the first did nothing.
        assert_eq!(second.zone(7), graveyard(1));
        assert_eq!(second.library(1), vec![11, 10, 9, 8]);
        let own = trick("counter-own-spell-mills-own-library");
        assert_eq!(own.error, None);
        assert_eq!(own.zone(7), graveyard(0));
        assert_eq!(own.zone(8), game::Zone::Battlefield);
        assert_eq!(own.zone(6), graveyard(0));
    }

    #[test]
    fn trickery_rejects_bad_answers() {
        for (id, error) in [
            ("missing-random-rejected", EngineError::MissingRandomChoice),
            ("random-zero-rejected", EngineError::InvalidRandomChoice),
            ("random-four-rejected", EngineError::InvalidRandomChoice),
            (
                "missing-cast-answer-rejected",
                EngineError::MissingRandomChoice,
            ),
            (
                "incomplete-bottom-order-rejected",
                EngineError::IllegalSelection,
            ),
            (
                "duplicate-bottom-order-rejected",
                EngineError::IllegalSelection,
            ),
            (
                "bottoming-the-cast-card-rejected",
                EngineError::IllegalSelection,
            ),
            (
                "order-for-a-single-card-rejected",
                EngineError::IllegalSelection,
            ),
            (
                "plain-resolution-needs-answers",
                EngineError::MissingRandomChoice,
            ),
            ("permanent-target-rejected", EngineError::IllegalSelection),
            ("needs-a-target", EngineError::MissingTarget),
        ] {
            assert_eq!(trick(id).error, Some(error), "{id}");
        }
    }

    #[test]
    fn reckless_tutors_discards_at_random_and_damages_on_artifacts() {
        let tutored = reck("tutored-artifact-discarded-deals-damage");
        assert_eq!(tutored.error, None);
        assert_eq!(tutored.zone(2), graveyard(0));
        assert_eq!(tutored.state.players[0].life, 40);
        assert_eq!(tutored.state.players[1].life, 38);
        let bears = reck("nonartifact-discarded-no-damage");
        assert_eq!(bears.zone(1), graveyard(0));
        assert_eq!(bears.zone(3), game::Zone::Hand(game::PlayerId::new(0)));
        assert_eq!(bears.state.players[1].life, 40);
        let construct = reck("other-artifact-discarded-deals-damage");
        assert_eq!(construct.state.players[1].life, 38);
        let failed = reck("fail-to-find-still-discards");
        assert_eq!(failed.error, None);
        assert_eq!(failed.zone(1), graveyard(0));
        let empty = reck("fail-to-find-with-empty-hand");
        assert_eq!(empty.error, None);
        assert_eq!(empty.zone(0), graveyard(0));
        let three = reck("three-players-both-opponents-damaged");
        assert_eq!(
            three
                .state
                .players
                .iter()
                .map(|player| player.life)
                .collect::<Vec<_>>(),
            vec![40, 38, 38]
        );
        let four = reck("four-players-every-opponent-damaged");
        assert_eq!(
            four.state
                .players
                .iter()
                .map(|player| player.life)
                .collect::<Vec<_>>(),
            vec![40, 38, 38, 38]
        );
        for (id, error) in [
            ("empty-hand-discard-rejected", EngineError::IllegalSelection),
            ("missing-discard-rejected", EngineError::MissingRandomChoice),
            (
                "discard-from-library-rejected",
                EngineError::IllegalSelection,
            ),
            ("discard-itself-rejected", EngineError::IllegalSelection),
            (
                "plain-resolution-needs-answers",
                EngineError::MissingRandomChoice,
            ),
            (
                "trickery-answers-rejected",
                EngineError::UnexpectedRandomChoice,
            ),
        ] {
            let rejected = reck(id);
            assert_eq!(rejected.error, Some(error), "{id}");
            assert_eq!(rejected.state.stack.len(), 1, "{id}");
        }
        assert!(matches!(
            reck("nonartifact-search-rejected").error,
            Some(EngineError::Game(_))
        ));
    }

    fn counter_card(negate: bool) -> CardDefinition {
        if negate {
            crate::generated::negate::definition().clone()
        } else {
            crate::generated::counterspell::definition().clone()
        }
    }

    #[test]
    fn counterspell_and_negate_counter_target_spells() {
        for negate in [false, true] {
            let card = counter_card(negate);
            card.validate().unwrap();
            let play = |id: &str| play(&card, counter_cases(), id);
            // A creature spell: Counterspell counters it, Negate cannot target it.
            let creature = play("counters-a-creature-spell");
            if negate {
                assert!(creature.error.is_some());
                assert_eq!(creature.zone(1), game::Zone::Stack);
            } else {
                assert_eq!(creature.error, None);
                assert_eq!(creature.zone(1), graveyard(1));
                assert_eq!(creature.zone(0), graveyard(0));
            }
            // A noncreature spell: both counter it, so the Lion survives.
            let bolt = play("counters-a-noncreature-spell");
            assert_eq!(bolt.error, None);
            assert_eq!(bolt.zone(2), graveyard(1));
            assert_eq!(bolt.zone(5), game::Zone::Battlefield);
            // Tyrranax Rex can't be countered: Counterspell resolves and Rex still enters.
            let rex = play("uncounterable-spell-stays");
            if !negate {
                assert_eq!(rex.error, None);
                assert_eq!(rex.zone(3), game::Zone::Battlefield);
                assert!(
                    rex.state
                        .events
                        .iter()
                        .any(|event| matches!(event, Event::CounterPrevented(_)))
                );
            }
            // The target left the stack: the counter does nothing.
            let gone = play("target-gone-does-nothing");
            assert_eq!(gone.error, None);
            assert_eq!(gone.zone(0), graveyard(0));
            assert_eq!(gone.state.events.last(), Some(&Event::AbilityFizzled));
            // Two counters at one spell: the second (on top) counters it, the first fizzles.
            let second = play("second-counter-fizzles");
            assert_eq!(second.error, None);
            assert_eq!(second.zone(2), graveyard(1));
            assert_eq!(second.zone(0), graveyard(0));
            assert_eq!(second.zone(4), graveyard(0));
            // Countering the counter lets Murder Bolt resolve: the Lion dies.
            let counter = play("counters-a-counter");
            assert_eq!(counter.error, None);
            assert_eq!(counter.zone(0), graveyard(0));
            assert_eq!(counter.zone(5), graveyard(0));
            // Targets that are not spells are rejected.
            assert!(play("no-target-rejected").error.is_some());
            assert!(play("permanent-target-rejected").error.is_some());
        }
    }

    #[test]
    fn gamble_tutors_any_card_and_discards_at_random_without_damage() {
        // The tutored Trinket (artifact) is discarded: no damage, no reveal, library shuffled.
        let tutored = gam("tutored-card-discarded");
        assert_eq!(tutored.error, None);
        assert_eq!(tutored.zone(4), graveyard(0));
        assert_eq!(tutored.zone(0), graveyard(0));
        assert_eq!(tutored.state.players[1].life, 40);
        assert!(tutored.state.events.iter().any(|event| matches!(
            event,
            Event::LibrarySearchResolved {
                revealed,
                shuffled: true,
                ..
            } if revealed.is_empty()
        )));
        assert!(
            tutored
                .state
                .events
                .iter()
                .all(|event| !matches!(event, Event::PlayerDealtDamage(..)))
        );
        // Another card in hand is discarded; the tutored creature stays in hand.
        let kept = gam("tutored-land-kept-other-card-discarded");
        assert_eq!(kept.error, None);
        assert_eq!(kept.zone(2), game::Zone::Hand(game::PlayerId::new(0)));
        assert_eq!(kept.zone(1), graveyard(0));
        // Artifact discards deal no damage in any player count.
        for id in [
            "artifact-discard-deals-no-damage",
            "three-players-artifact-discard-no-damage",
            "four-players-artifact-discard-no-damage",
        ] {
            let played = gam(id);
            assert_eq!(played.error, None, "{id}");
            assert!(
                played.state.players.iter().all(|player| player.life == 40),
                "{id}"
            );
        }
        // "A card" is unqualified: with a card available the search can't be declined; with an
        // empty library it fails to find and still discards; an empty hand discards nothing.
        let declined = gam("unqualified-search-cannot-decline");
        assert!(matches!(declined.error, Some(EngineError::Game(_))));
        let none = gam("fail-to-find-from-empty-library-still-discards");
        assert_eq!(none.error, None);
        assert_eq!(none.zone(1), graveyard(0));
        let empty = gam("fail-to-find-with-empty-hand");
        assert_eq!(empty.error, None);
        assert!(
            empty
                .state
                .events
                .iter()
                .all(|event| !matches!(event, Event::CardDiscardedAtRandom(..)))
        );
        for (id, error) in [
            ("empty-hand-discard-rejected", EngineError::IllegalSelection),
            ("missing-discard-rejected", EngineError::MissingRandomChoice),
            (
                "discard-from-library-rejected",
                EngineError::IllegalSelection,
            ),
            ("discard-itself-rejected", EngineError::IllegalSelection),
            (
                "plain-resolution-needs-answers",
                EngineError::MissingRandomChoice,
            ),
            (
                "trickery-answers-rejected",
                EngineError::UnexpectedRandomChoice,
            ),
        ] {
            let rejected = gam(id);
            assert_eq!(rejected.error, Some(error), "{id}");
            assert_eq!(rejected.state.stack.len(), 1, "{id}");
        }
        assert!(matches!(
            gam("search-hand-card-rejected").error,
            Some(EngineError::Game(_))
        ));
    }

    #[test]
    fn jeskas_will_first_mode_adds_red_per_card_in_the_targets_hand() {
        let three = jes("mode-one-adds-red-per-card-in-opponent-hand");
        assert_eq!(three.error, None);
        assert_eq!(red(&three, 0), 3);
        assert_eq!(three.state.players[0].mana.len(), 1);
        assert_eq!(three.zone(0), graveyard(0));
        assert!(three.state.game.cards_in(game::Zone::Exile).is_empty());
        assert_eq!(red(&jes("mode-one-empty-opponent-hand-adds-nothing"), 0), 0);
        // Only the target's hand counts, at resolution.
        assert_eq!(red(&jes("mode-one-does-not-count-own-hand"), 0), 1);
        assert_eq!(red(&jes("mode-one-counts-the-hand-on-resolution"), 0), 1);
        let exiles = jes("mode-one-does-not-exile-or-draw");
        assert!(exiles.state.game.cards_in(game::Zone::Exile).is_empty());
        // Three players: the chosen opponent's hand, not the other's.
        assert_eq!(red(&jes("three-players-target-the-larger-hand"), 0), 3);
        assert_eq!(red(&jes("three-players-target-the-smaller-hand"), 0), 1);
    }

    #[test]
    fn jeskas_will_second_mode_exiles_three_and_they_may_be_played_this_turn() {
        let played = jes("mode-two-exiles-top-three-and-they-can-be-played");
        assert_eq!(played.error, None);
        // Island (2) played as the land drop, Bears (3) cast from exile and resolved? It is on
        // the stack; Trinket (4) stays exiled, Lion (5) stays on the library.
        assert_eq!(played.zone(2), game::Zone::Battlefield);
        assert_eq!(played.zone(3), game::Zone::Stack);
        assert_eq!(played.zone(4), game::Zone::Exile);
        assert_eq!(played.zone(5), game::Zone::Library(game::PlayerId::new(0)));
        assert_eq!(red(&played, 0), 0);
        for id in [
            "mode-two-exiled-nonland-cannot-be-played-by-the-opponent",
            "mode-two-fourth-card-is-not-exiled-or-playable",
            "mode-two-permission-ends-at-end-of-turn",
        ] {
            let rejected = jes(id);
            assert!(rejected.error.is_some(), "{id}");
        }
        let short = jes("mode-two-short-library-exiles-what-is-there");
        assert_eq!(short.error, None);
        assert_eq!(short.zone(1), game::Zone::Exile);
        assert_eq!(short.zone(2), game::Zone::Exile);
        assert_eq!(jes("mode-two-empty-library-does-nothing").error, None);
        assert_eq!(red(&jes("mode-two-does-not-add-mana"), 0), 0);
    }

    #[test]
    fn jeskas_will_both_modes_need_a_commander_and_targets_are_rechecked() {
        let both = jes("both-modes-with-a-commander");
        assert_eq!(both.error, None);
        assert_eq!(red(&both, 0), 2);
        assert_eq!(both.zone(4), game::Zone::Exile);
        assert_eq!(both.zone(5), game::Zone::Exile);
        assert_eq!(both.zone(6), game::Zone::Exile);
        for id in [
            "both-modes-without-a-commander-rejected",
            "both-modes-with-only-the-opponents-commander-rejected",
        ] {
            let rejected = jes(id);
            assert_eq!(
                rejected.error,
                Some(EngineError::BothModesUnavailable),
                "{id}"
            );
            assert!(rejected.state.stack.is_empty(), "{id}");
            assert_eq!(rejected.zone(0), game::Zone::Hand(game::PlayerId::new(0)));
        }
        assert_eq!(red(&jes("one-mode-with-a-commander-is-still-legal"), 0), 1);
        for (id, error) in [
            ("no-mode-rejected", EngineError::MissingModeChoice),
            ("targeting-yourself-rejected", EngineError::IllegalSelection),
            (
                "targeting-a-missing-player-rejected",
                EngineError::UnknownPlayer,
            ),
            (
                "plain-cast-needs-a-mode-choice",
                EngineError::MissingModeChoice,
            ),
            (
                "single-mode-cast-path-rejects-the-player-target",
                EngineError::UnsupportedTarget,
            ),
            (
                "trickery-answers-rejected",
                EngineError::UnexpectedRandomChoice,
            ),
        ] {
            assert_eq!(jes(id).error, Some(error), "{id}");
        }
        // The only mode with an eliminated target does nothing; the other mode still resolves.
        let only = jes("only-mode-with-an-eliminated-target-does-nothing");
        assert_eq!(only.error, None);
        assert_eq!(red(&only, 0), 0);
        assert!(only.state.events.contains(&Event::AbilityFizzled));
        let with_exile = jes("both-modes-with-an-eliminated-target-still-exiles");
        assert_eq!(with_exile.error, None);
        assert_eq!(red(&with_exile, 0), 0);
        assert!(!with_exile.state.game.cards_in(game::Zone::Exile).is_empty());
        assert!(!with_exile.state.events.contains(&Event::AbilityFizzled));
    }

    #[test]
    fn generated_definitions_validate() {
        trickery_card().validate().unwrap();
        reckless_card().validate().unwrap();
        gamble_card().validate().unwrap();
        jeskas_card().validate().unwrap();
    }

    #[test]
    fn random_spell_scenarios_verify_and_kill_every_mutation() {
        for (card, minimum_scenarios, minimum_mutations) in [
            (trickery_card(), 29, 4),
            (reckless_card(), 16, 6),
            (gamble_card(), 17, 8),
            (jeskas_card(), 25, 10),
        ] {
            let scenarios = generate_scenarios(&card);
            assert!(
                scenarios.len() >= minimum_scenarios,
                "{} {}",
                card.name,
                scenarios.len()
            );
            let failures = verify_scenarios(&card, &scenarios);
            assert!(failures.is_empty(), "{failures:?}");
            let mutations = mana_permanent_mutations(&card);
            assert!(
                mutations.len() >= minimum_mutations,
                "{} {}",
                card.name,
                mutations.len()
            );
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
            assert!(survivors.is_empty(), "{}: {survivors:?}", card.name);
        }
    }

    #[test]
    fn unsupported_shapes_fail_closed_to_the_definition_only() {
        let mut cards = Vec::new();
        for base in [
            trickery_card(),
            reckless_card(),
            gamble_card(),
            jeskas_card(),
        ] {
            let mut extra = base.clone();
            extra.abilities.push(base.abilities[0].clone());
            cards.push(extra);
            let mut changed = base.clone();
            changed.card_types = vec![CardType::Artifact];
            cards.push(changed);
        }
        let mut three_damage = reckless_card();
        three_damage.abilities[0].effects[1] =
            Effect::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 3 };
        cards.push(three_damage);
        for card in cards {
            // A card that is not exactly one of the two shapes either fails validation or
            // yields only the definition scenario.
            if card.validate().is_ok() {
                assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
            }
        }
    }
}
