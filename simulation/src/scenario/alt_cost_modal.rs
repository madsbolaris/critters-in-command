//! Executed scenarios for Deflecting Swat, Force of Vigor, and Untimely Malfunction, each run in
//! a registered world (real card instances with definitions) through the engine's real paths:
//!
//! - Deflecting Swat (`ir::is_deflecting_swat_card`): cast normally
//!   (`GameState::cast_spell_with_choice`) or for its alternative cost
//!   (`GameState::cast_spell_with_alternative_cost`: without paying its mana cost, only while
//!   the caster controls a commander, any player's, on either player's turn) targeting a spell
//!   on the stack; on resolution (`GameState::resolve_top_with_retarget_choice`) each target of
//!   that spell may stay or change to another legal target for it (never one of its original
//!   targets, never a duplicate; hexproof, filters, and protection from the retargeted spell's
//!   colors checked from its controller's side), and the retargeted spell then resolves
//!   against its new targets. A target spell that left the stack makes Swat do nothing.
//! - Force of Vigor (`ir::is_force_of_vigor_card`): cast normally, or for its alternative cost
//!   only on another player's turn by exiling another green card (by mana cost; a gold card
//!   counts) from the caster's own hand; destroys up to two target artifacts and/or
//!   enchantments (zero targets resolves doing nothing, an illegal target is skipped, all
//!   illegal does nothing, indestructible survives).
//! - Untimely Malfunction (`ir::is_untimely_malfunction_card`): choose one — destroy target
//!   artifact; change the target of target spell with a single target (checked on cast and on
//!   resolution; the change is mandatory if another legal target exists, otherwise the target
//!   stays); one or two target creatures can't block this turn (checked with
//!   `GameState::validate_blocks`; ends in cleanup).
//!
//! Abilities on the stack have no target id in the engine, so "target ... ability" is only
//! exercised with spells (targeting an ability is not expressible and never approximated).
//! The whole shared game, every engine event, and the stack depth are snapshotted, so each
//! mutation is killed by executed behavior. Unsupported shapes fail closed: `generate` returns
//! `None`, which leaves only the definition scenario.

use super::*;
use crate::engine::ModeChoice;
use crate::ir::{Color, Supertype, TargetSpec};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcZone {
    Battlefield,
    Hand,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Legendary {2}{G} creature 3/3, registered as its owner's commander.
    Commander,
    /// {1}{B} instant: "Destroy target creature."
    Removal,
    /// {2}{B} instant: "Destroy one or two target creatures."
    DoubleRemoval,
    /// {1}{W} creature 2/2.
    Knight,
    /// {1}{G} creature 2/2 (a green card).
    Bear,
    /// {1}{R} creature 2/2 (a red card).
    Pup,
    /// {G}{R} creature 2/2 (a green and red card).
    Gold,
    /// {1}{U} creature 2/2 with hexproof.
    Veiled,
    /// {1}{W} creature 2/2 with protection from black.
    Warded,
    /// {2} artifact.
    Rock,
    /// {1}{W} enchantment.
    Charm,
    /// {2} artifact creature 1/1.
    Construct,
    /// {3} artifact with indestructible.
    Relic,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcCard {
    pub role: AcRole,
    pub owner: usize,
    pub zone: AcZone,
}

/// One scripted action. Targets and answers are world indexes (a battlefield card's
/// permanent, or a spell's object on the stack).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcStep {
    /// The player casts world spell `index` from their hand normally, with this mode and these
    /// targets.
    Cast {
        index: usize,
        player: usize,
        mode: usize,
        targets: Vec<usize>,
    },
    /// The player casts world spell `index` for its alternative cost, exiling world card
    /// `exile` if given.
    CastAlt {
        index: usize,
        player: usize,
        mode: usize,
        targets: Vec<usize>,
        exile: Option<usize>,
    },
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the top stack object with these retarget answers (`None` keeps a target).
    Retarget(Vec<Option<usize>>),
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// End the turn (the next player becomes active, in their precombat main phase).
    EndTurn,
    /// Check that world creature `blocker` may block world creature `attacker`.
    Block { attacker: usize, blocker: usize },
    /// Exile world card `index` (a target leaving before resolution).
    Exile(usize),
    /// The player gains control of world permanent `index`.
    GainControl { index: usize, player: usize },
}

#[derive(Clone, Debug)]
pub struct AcScenario {
    pub world: Vec<AcCard>,
    pub steps: Vec<AcStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Swat,
    Vigor,
    Malfunction,
    Maneuver,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_alt_cost_modal_family_part(ability) || crate::ir::is_alt_cost_modal_spell(ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_deflecting_swat_card(card) {
        return Some(Some(Shape::Swat));
    }
    if crate::ir::is_force_of_vigor_card(card) {
        return Some(Some(Shape::Vigor));
    }
    if crate::ir::is_untimely_malfunction_card(card) {
        return Some(Some(Shape::Malfunction));
    }
    if crate::ir::is_flawless_maneuver_card(card) {
        return Some(Some(Shape::Maneuver));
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

fn keyword(keyword: Keyword) -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::StaticSourceKeyword { keyword }],
    }
}

fn destroy_creatures(maximum: usize) -> Ability {
    let mut target: TargetSpec = crate::ir::creature_permanent_target();
    target.maximum = maximum;
    Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![target],
        effects: vec![Effect::DestroyTarget],
    }
}

fn role_definition(card: &CardDefinition, role: AcRole) -> CardDefinition {
    use ManaSymbol::{Black, Blue, Generic, Green, Red, White};
    let creature = |name: &str, cost: Vec<ManaSymbol>, abilities: Vec<Ability>| {
        definition_of(name, vec![CardType::Creature], cost, 2, 2, abilities)
    };
    match role {
        AcRole::UnderTest => card.clone(),
        AcRole::Commander => {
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
        AcRole::Removal => definition_of(
            "Murder Bolt",
            vec![CardType::Instant],
            vec![Generic(1), Black],
            0,
            0,
            vec![destroy_creatures(1)],
        ),
        AcRole::DoubleRemoval => definition_of(
            "Twin Doom",
            vec![CardType::Instant],
            vec![Generic(2), Black],
            0,
            0,
            vec![destroy_creatures(2)],
        ),
        AcRole::Knight => creature("White Knight", vec![Generic(1), White], vec![]),
        AcRole::Bear => creature("Green Bear", vec![Generic(1), Green], vec![]),
        AcRole::Pup => creature("Red Pup", vec![Generic(1), Red], vec![]),
        AcRole::Gold => creature("Gold Hound", vec![Green, Red], vec![]),
        AcRole::Veiled => creature(
            "Veiled Drake",
            vec![Generic(1), Blue],
            vec![keyword(Keyword::Hexproof)],
        ),
        AcRole::Warded => creature(
            "Black Ward Knight",
            vec![Generic(1), White],
            vec![keyword(Keyword::ProtectionFrom(Color::Black))],
        ),
        AcRole::Rock => definition_of(
            "Colorless Trinket",
            vec![CardType::Artifact],
            vec![Generic(2)],
            0,
            0,
            vec![],
        ),
        AcRole::Charm => definition_of(
            "White Charm",
            vec![CardType::Enchantment],
            vec![Generic(1), White],
            0,
            0,
            vec![],
        ),
        AcRole::Construct => definition_of(
            "Tin Construct",
            vec![CardType::Artifact, CardType::Creature],
            vec![Generic(2)],
            1,
            1,
            vec![],
        ),
        AcRole::Relic => definition_of(
            "Unbreakable Relic",
            vec![CardType::Artifact],
            vec![Generic(3)],
            0,
            0,
            vec![keyword(Keyword::Indestructible)],
        ),
    }
}

type Case = (&'static str, AcScenario, Vec<&'static str>);

fn on(role: AcRole, owner: usize) -> AcCard {
    AcCard {
        role,
        owner,
        zone: AcZone::Battlefield,
    }
}

fn held(role: AcRole, owner: usize) -> AcCard {
    AcCard {
        role,
        owner,
        zone: AcZone::Hand,
    }
}

fn scenario(world: Vec<AcCard>, steps: Vec<AcStep>) -> AcScenario {
    AcScenario { world, steps }
}

fn cast(index: usize, player: usize, mode: usize, targets: Vec<usize>) -> AcStep {
    AcStep::Cast {
        index,
        player,
        mode,
        targets,
    }
}

fn cast_alt(index: usize, mode: usize, targets: Vec<usize>, exile: Option<usize>) -> AcStep {
    AcStep::CastAlt {
        index,
        player: 0,
        mode,
        targets,
        exile,
    }
}

fn retarget(answers: &[Option<usize>]) -> AcStep {
    AcStep::Retarget(answers.to_vec())
}

/// Deflecting Swat's world: 0 Swat (A's hand), 1 Commander (A's), 2 Murder Bolt (B's hand),
/// 3 White Knight (A's), 4 Green Bear (B's), 5 Veiled Drake (A's, hexproof), 6 Black Ward
/// Knight (A's, protection from black), 7 Colorless Trinket (A's), 8 Twin Doom (B's hand),
/// 9 Red Pup (B's), 10 a second Swat (A's hand).
fn swat_world(commander: Option<AcZone>) -> Vec<AcCard> {
    use AcRole::*;
    vec![
        held(UnderTest, 0),
        AcCard {
            role: Commander,
            owner: 0,
            zone: commander.unwrap_or(AcZone::Hand),
        },
        held(Removal, 1),
        on(Knight, 0),
        on(Bear, 1),
        on(Veiled, 0),
        on(Warded, 0),
        on(Rock, 0),
        held(DoubleRemoval, 1),
        on(Pup, 1),
        held(UnderTest, 0),
    ]
}

fn swat_cases() -> Vec<Case> {
    use AcStep::*;
    let with_commander = || swat_world(Some(AcZone::Battlefield));
    let bolt_at_knight = || cast(2, 1, 0, vec![3]);
    vec![
        (
            "free-with-commander-redirects",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[Some(4)]),
                    Resolve,
                ],
            ),
            vec!["cost.alternative", "effect.retarget"],
        ),
        (
            "free-on-opponents-turn",
            scenario(
                with_commander(),
                vec![
                    EndTurn,
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[Some(4)]),
                    Resolve,
                ],
            ),
            vec!["cost.alternative", "condition.commander"],
        ),
        (
            "free-without-commander-rejected",
            scenario(
                swat_world(None),
                vec![bolt_at_knight(), cast_alt(0, 0, vec![2], None)],
            ),
            vec!["condition.commander"],
        ),
        (
            "free-with-opponents-commander-rejected",
            scenario(
                {
                    let mut world = with_commander();
                    world[1].owner = 1;
                    world
                },
                vec![bolt_at_knight(), cast_alt(0, 0, vec![2], None)],
            ),
            vec!["condition.commander"],
        ),
        (
            "free-with-stolen-commander",
            scenario(
                {
                    let mut world = with_commander();
                    world[1].owner = 1;
                    world
                },
                vec![
                    GainControl {
                        index: 1,
                        player: 0,
                    },
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[Some(4)]),
                    Resolve,
                ],
            ),
            vec!["condition.commander"],
        ),
        (
            "free-with-exiled-card-rejected",
            scenario(
                with_commander(),
                vec![bolt_at_knight(), cast_alt(0, 0, vec![2], Some(10))],
            ),
            vec!["cost.alternative"],
        ),
        (
            "normal-cast-without-commander",
            scenario(
                swat_world(None),
                vec![
                    bolt_at_knight(),
                    cast(0, 0, 0, vec![2]),
                    retarget(&[Some(9)]),
                    Resolve,
                ],
            ),
            vec!["effect.retarget"],
        ),
        (
            "keep-the-target",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[None]),
                    Resolve,
                ],
            ),
            vec!["effect.retarget"],
        ),
        (
            "original-target-rejected",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[Some(3)]),
                ],
            ),
            vec!["effect.retarget"],
        ),
        (
            "hexproof-target-rejected",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[Some(5)]),
                ],
            ),
            vec!["effect.retarget", "target.legality"],
        ),
        (
            "protection-target-rejected",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[Some(6)]),
                ],
            ),
            vec!["effect.retarget", "target.legality"],
        ),
        (
            "noncreature-target-rejected",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[Some(7)]),
                ],
            ),
            vec!["effect.retarget", "target.legality"],
        ),
        (
            "two-targets-change-one",
            scenario(
                with_commander(),
                vec![
                    cast(8, 1, 0, vec![3, 4]),
                    cast_alt(0, 0, vec![8], None),
                    retarget(&[None, Some(9)]),
                    Resolve,
                ],
            ),
            vec!["effect.retarget"],
        ),
        (
            "two-targets-swap-rejected",
            scenario(
                with_commander(),
                vec![
                    cast(8, 1, 0, vec![3, 4]),
                    cast_alt(0, 0, vec![8], None),
                    retarget(&[Some(4), Some(3)]),
                ],
            ),
            vec!["effect.retarget"],
        ),
        (
            "two-targets-duplicate-rejected",
            scenario(
                with_commander(),
                vec![
                    cast(8, 1, 0, vec![3, 4]),
                    cast_alt(0, 0, vec![8], None),
                    retarget(&[Some(9), Some(9)]),
                ],
            ),
            vec!["effect.retarget"],
        ),
        (
            "wrong-answer-count-rejected",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    retarget(&[]),
                ],
            ),
            vec!["effect.retarget"],
        ),
        (
            "resolution-needs-answers",
            scenario(
                with_commander(),
                vec![bolt_at_knight(), cast_alt(0, 0, vec![2], None), Resolve],
            ),
            vec!["effect.retarget"],
        ),
        (
            "target-spell-gone-does-nothing",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    Exile(2),
                    retarget(&[Some(4)]),
                ],
            ),
            vec!["target.legality"],
        ),
        (
            "permanent-target-rejected",
            scenario(
                with_commander(),
                vec![bolt_at_knight(), cast_alt(0, 0, vec![3], None)],
            ),
            vec!["target.stack"],
        ),
        (
            "needs-a-target",
            scenario(
                with_commander(),
                vec![bolt_at_knight(), cast_alt(0, 0, vec![], None)],
            ),
            vec!["target.stack"],
        ),
        (
            "retargeting-a-swat-fails-closed",
            scenario(
                with_commander(),
                vec![
                    bolt_at_knight(),
                    cast_alt(0, 0, vec![2], None),
                    cast(10, 0, 0, vec![0]),
                    retarget(&[Some(2)]),
                ],
            ),
            vec!["target.stack"],
        ),
    ]
}

/// Force of Vigor's world: 0 Vigor (A's hand), 1 Green Bear (A's hand), 2 Red Pup (A's hand),
/// 3 Gold Hound (A's hand), 4 Colorless Trinket (B's), 5 White Charm (B's), 6 White Knight
/// (B's), 7 Tin Construct (B's), 8 Unbreakable Relic (B's), 9 Colorless Trinket (A's),
/// 10 Green Bear (B's hand), 11 Green Bear (A's, on the battlefield).
fn vigor_world() -> Vec<AcCard> {
    use AcRole::*;
    vec![
        held(UnderTest, 0),
        held(Bear, 0),
        held(Pup, 0),
        held(Gold, 0),
        on(Rock, 1),
        on(Charm, 1),
        on(Knight, 1),
        on(Construct, 1),
        on(Relic, 1),
        on(Rock, 0),
        held(Bear, 1),
        on(Bear, 0),
    ]
}

fn vigor_cases() -> Vec<Case> {
    use AcStep::*;
    let on_their_turn = |steps: Vec<AcStep>| {
        let mut all = vec![EndTurn];
        all.extend(steps);
        scenario(vigor_world(), all)
    };
    let own = |steps: Vec<AcStep>| scenario(vigor_world(), steps);
    vec![
        (
            "exile-green-on-their-turn",
            on_their_turn(vec![cast_alt(0, 0, vec![4, 5], Some(1)), Resolve]),
            vec!["cost.alternative", "effect.destroy"],
        ),
        (
            "exile-on-own-turn-rejected",
            own(vec![cast_alt(0, 0, vec![4, 5], Some(1))]),
            vec!["condition.turn"],
        ),
        (
            "exile-red-card-rejected",
            on_their_turn(vec![cast_alt(0, 0, vec![4], Some(2))]),
            vec!["cost.color"],
        ),
        (
            "exile-gold-card",
            on_their_turn(vec![cast_alt(0, 0, vec![4], Some(3)), Resolve]),
            vec!["cost.color"],
        ),
        (
            "exile-nothing-rejected",
            on_their_turn(vec![cast_alt(0, 0, vec![4], None)]),
            vec!["cost.alternative"],
        ),
        (
            "exile-itself-rejected",
            on_their_turn(vec![cast_alt(0, 0, vec![4], Some(0))]),
            vec!["cost.alternative"],
        ),
        (
            "exile-opponents-card-rejected",
            on_their_turn(vec![cast_alt(0, 0, vec![4], Some(10))]),
            vec!["cost.alternative"],
        ),
        (
            "exile-battlefield-card-rejected",
            on_their_turn(vec![cast_alt(0, 0, vec![4], Some(11))]),
            vec!["cost.alternative"],
        ),
        (
            "normal-cast-two-targets",
            own(vec![cast(0, 0, 0, vec![4, 5]), Resolve]),
            vec!["effect.destroy", "target.count"],
        ),
        (
            "zero-targets",
            own(vec![cast(0, 0, 0, vec![]), Resolve]),
            vec!["target.count"],
        ),
        (
            "one-target",
            own(vec![cast(0, 0, 0, vec![5]), Resolve]),
            vec!["target.count"],
        ),
        (
            "three-targets-rejected",
            own(vec![cast(0, 0, 0, vec![4, 5, 7])]),
            vec!["target.count"],
        ),
        (
            "duplicate-target-rejected",
            own(vec![cast(0, 0, 0, vec![4, 4])]),
            vec!["target.count"],
        ),
        (
            "creature-rejected",
            own(vec![cast(0, 0, 0, vec![6])]),
            vec!["target.filter"],
        ),
        (
            "artifact-creature",
            own(vec![cast(0, 0, 0, vec![7]), Resolve]),
            vec!["target.filter"],
        ),
        (
            "own-artifact",
            own(vec![cast(0, 0, 0, vec![9]), Resolve]),
            vec!["target.filter"],
        ),
        (
            "indestructible-survives",
            own(vec![cast(0, 0, 0, vec![8, 4]), Resolve]),
            vec!["effect.destroy"],
        ),
        (
            "one-target-gone",
            own(vec![cast(0, 0, 0, vec![4, 5]), Exile(4), Resolve]),
            vec!["target.legality"],
        ),
        (
            "all-targets-gone",
            own(vec![cast(0, 0, 0, vec![4, 5]), Exile(4), Exile(5), Resolve]),
            vec!["target.legality"],
        ),
    ]
}

/// Untimely Malfunction's world: 0 Malfunction (A's hand), 1 Colorless Trinket (B's), 2 White
/// Knight (B's), 3 Green Bear (B's), 4 Red Pup (B's), 5 Murder Bolt (B's hand), 6 Gold Hound
/// (A's), 7 Twin Doom (B's hand), 8 Tin Construct (B's), 9 Unbreakable Relic (B's), 10 Veiled
/// Drake (A's, hexproof), 11 Commander (A's).
/// Flawless Maneuver's world: 0 Maneuver (A's hand), 1 Commander (A's, in `commander` or in
/// hand), 2 Murder Bolt (B's hand), 3 White Knight (A's), 4 Green Bear (B's), 5 Tin Construct
/// (A's artifact creature), 6 Twin Doom (B's hand), 7 a second Murder Bolt (B's hand), 8
/// Colorless Trinket (A's noncreature artifact, never granted indestructible).
fn maneuver_world(commander: Option<AcZone>) -> Vec<AcCard> {
    use AcRole::*;
    vec![
        held(UnderTest, 0),
        AcCard {
            role: Commander,
            owner: 0,
            zone: commander.unwrap_or(AcZone::Hand),
        },
        held(Removal, 1),
        on(Knight, 0),
        on(Bear, 1),
        on(Construct, 0),
        held(DoubleRemoval, 1),
        held(Removal, 1),
        on(Rock, 0),
    ]
}

/// Flawless Maneuver's cases: cast normally or for free while its caster controls a commander
/// (any player's, on either player's turn); on resolution the creatures its controller
/// controls (an artifact creature and the commander included) gain indestructible until
/// cleanup, so B's destroy spells don't destroy them; the opponent's creatures, creatures
/// controlled only after resolution, and creatures destroyed while it is on the stack are not
/// protected.
fn maneuver_cases() -> Vec<Case> {
    use AcStep::*;
    let with_commander = || maneuver_world(Some(AcZone::Battlefield));
    let free = || cast_alt(0, 0, vec![], None);
    let bolt = |target: usize| cast(2, 1, 0, vec![target]);
    vec![
        (
            "free-with-commander-protects",
            scenario(with_commander(), vec![free(), Resolve, bolt(3), Resolve]),
            vec!["cost.alternative", "effect.indestructible"],
        ),
        (
            "normal-cast-protects",
            scenario(
                maneuver_world(None),
                vec![cast(0, 0, 0, vec![]), Resolve, bolt(3), Resolve],
            ),
            vec!["cost.mana", "effect.indestructible"],
        ),
        (
            "free-without-commander-rejected",
            scenario(maneuver_world(None), vec![free(), Resolve]),
            vec!["condition.commander"],
        ),
        (
            "free-with-opponents-commander-rejected",
            scenario(
                {
                    let mut world = with_commander();
                    world[1].owner = 1;
                    world
                },
                vec![free(), Resolve],
            ),
            vec!["condition.commander"],
        ),
        (
            "free-with-stolen-commander",
            scenario(
                {
                    let mut world = with_commander();
                    world[1].owner = 1;
                    world
                },
                vec![
                    GainControl {
                        index: 1,
                        player: 0,
                    },
                    free(),
                    Resolve,
                    bolt(3),
                    Resolve,
                ],
            ),
            vec!["condition.commander", "effect.indestructible"],
        ),
        (
            "free-on-opponents-turn",
            scenario(
                with_commander(),
                vec![EndTurn, free(), Resolve, bolt(3), Resolve],
            ),
            vec!["cost.alternative", "spell.instant"],
        ),
        (
            "commander-protected",
            scenario(with_commander(), vec![free(), Resolve, bolt(1), Resolve]),
            vec!["effect.indestructible", "filter.controlled-creature"],
        ),
        (
            "artifact-creature-protected",
            scenario(with_commander(), vec![free(), Resolve, bolt(5), Resolve]),
            vec!["filter.controlled-creature"],
        ),
        (
            "opponent-creature-unprotected",
            scenario(with_commander(), vec![free(), Resolve, bolt(4), Resolve]),
            vec!["effect.controller"],
        ),
        (
            "without-maneuver-dies",
            scenario(with_commander(), vec![bolt(3), Resolve]),
            vec!["effect.indestructible"],
        ),
        (
            "double-removal-after",
            scenario(
                with_commander(),
                vec![free(), Resolve, cast(6, 1, 0, vec![3, 5]), Resolve],
            ),
            vec!["effect.indestructible", "filter.controlled-creature"],
        ),
        (
            "grant-ends-at-cleanup",
            scenario(
                with_commander(),
                vec![free(), Resolve, EndTurn, bolt(3), Resolve],
            ),
            vec!["effect.duration"],
        ),
        (
            "controlled-after-resolution-unprotected",
            scenario(
                with_commander(),
                vec![
                    free(),
                    Resolve,
                    GainControl {
                        index: 4,
                        player: 0,
                    },
                    bolt(4),
                    Resolve,
                ],
            ),
            vec!["effect.fixed-set"],
        ),
        (
            "controlled-before-resolution-protected",
            scenario(
                with_commander(),
                vec![
                    free(),
                    GainControl {
                        index: 4,
                        player: 0,
                    },
                    Resolve,
                    bolt(4),
                    Resolve,
                ],
            ),
            vec!["effect.fixed-set", "effect.on-resolution"],
        ),
        (
            "destroyed-in-response-dies",
            scenario(with_commander(), vec![free(), bolt(3), ResolveAll]),
            vec!["spell.stack", "effect.on-resolution"],
        ),
        (
            "protects-against-two-removals",
            scenario(
                with_commander(),
                vec![
                    free(),
                    Resolve,
                    bolt(3),
                    Resolve,
                    cast(7, 1, 0, vec![3]),
                    Resolve,
                ],
            ),
            vec!["effect.indestructible"],
        ),
        (
            "target-rejected",
            scenario(with_commander(), vec![cast_alt(0, 0, vec![3], None)]),
            vec!["target.count"],
        ),
    ]
}

fn malfunction_world() -> Vec<AcCard> {
    use AcRole::*;
    vec![
        held(UnderTest, 0),
        on(Rock, 1),
        on(Knight, 1),
        on(Bear, 1),
        on(Pup, 1),
        held(Removal, 1),
        on(Gold, 0),
        held(DoubleRemoval, 1),
        on(Construct, 1),
        on(Relic, 1),
        on(Veiled, 0),
        on(Commander, 0),
    ]
}

/// A world where Murder Bolt's only legal creature target is A's Gold Hound: 0 Malfunction,
/// 1 Murder Bolt (B's hand), 2 Gold Hound (A's), 3 Veiled Drake (A's, hexproof), 4 Black Ward
/// Knight (B's, protection from black), 5 Colorless Trinket (B's).
fn lonely_world() -> Vec<AcCard> {
    use AcRole::*;
    vec![
        held(UnderTest, 0),
        held(Removal, 1),
        on(Gold, 0),
        on(Veiled, 0),
        on(Warded, 1),
        on(Rock, 1),
    ]
}

fn malfunction_cases() -> Vec<Case> {
    use AcStep::*;
    let world = |steps: Vec<AcStep>| scenario(malfunction_world(), steps);
    let bolt_at_hound = || cast(5, 1, 0, vec![6]);
    vec![
        (
            "destroy-artifact",
            world(vec![cast(0, 0, 0, vec![1]), Resolve]),
            vec!["mode.destroy"],
        ),
        (
            "destroy-artifact-creature",
            world(vec![cast(0, 0, 0, vec![8]), Resolve]),
            vec!["mode.destroy"],
        ),
        (
            "destroy-creature-rejected",
            world(vec![cast(0, 0, 0, vec![2])]),
            vec!["mode.destroy", "target.filter"],
        ),
        (
            "destroy-indestructible",
            world(vec![cast(0, 0, 0, vec![9]), Resolve]),
            vec!["mode.destroy"],
        ),
        (
            "change-the-target",
            world(vec![
                bolt_at_hound(),
                cast(0, 0, 1, vec![5]),
                retarget(&[Some(2)]),
                Resolve,
            ]),
            vec!["mode.change", "effect.retarget"],
        ),
        (
            "change-is-mandatory",
            world(vec![
                bolt_at_hound(),
                cast(0, 0, 1, vec![5]),
                retarget(&[None]),
            ]),
            vec!["mode.change", "effect.retarget"],
        ),
        (
            "change-to-original-rejected",
            world(vec![
                bolt_at_hound(),
                cast(0, 0, 1, vec![5]),
                retarget(&[Some(6)]),
            ]),
            vec!["mode.change", "effect.retarget"],
        ),
        (
            "change-to-hexproof-rejected",
            world(vec![
                bolt_at_hound(),
                cast(0, 0, 1, vec![5]),
                retarget(&[Some(10)]),
            ]),
            vec!["mode.change", "target.legality"],
        ),
        (
            "no-other-target-stays",
            scenario(
                lonely_world(),
                vec![
                    cast(1, 1, 0, vec![2]),
                    cast(0, 0, 1, vec![1]),
                    retarget(&[None]),
                    Resolve,
                ],
            ),
            vec!["mode.change", "effect.retarget"],
        ),
        (
            "no-other-target-change-rejected",
            scenario(
                lonely_world(),
                vec![
                    cast(1, 1, 0, vec![2]),
                    cast(0, 0, 1, vec![1]),
                    retarget(&[Some(4)]),
                ],
            ),
            vec!["mode.change", "target.legality"],
        ),
        (
            "two-target-spell-rejected",
            world(vec![cast(7, 1, 0, vec![6, 2]), cast(0, 0, 1, vec![7])]),
            vec!["mode.change", "target.single"],
        ),
        (
            "one-target-twin-doom",
            world(vec![
                cast(7, 1, 0, vec![6]),
                cast(0, 0, 1, vec![7]),
                retarget(&[Some(3)]),
                Resolve,
            ]),
            vec!["mode.change", "target.single"],
        ),
        (
            "target-spell-gone-does-nothing",
            world(vec![
                bolt_at_hound(),
                cast(0, 0, 1, vec![5]),
                Exile(5),
                retarget(&[Some(2)]),
            ]),
            vec!["mode.change", "target.legality"],
        ),
        (
            "change-needs-answers",
            world(vec![bolt_at_hound(), cast(0, 0, 1, vec![5]), Resolve]),
            vec!["mode.change"],
        ),
        (
            "change-targets-a-permanent-rejected",
            world(vec![cast(0, 0, 1, vec![2])]),
            vec!["mode.change", "target.stack"],
        ),
        (
            "cant-block-one",
            world(vec![
                cast(0, 0, 2, vec![2]),
                Resolve,
                Block {
                    attacker: 6,
                    blocker: 3,
                },
                Block {
                    attacker: 6,
                    blocker: 2,
                },
            ]),
            vec!["mode.cant-block"],
        ),
        (
            "cant-block-two",
            world(vec![
                cast(0, 0, 2, vec![2, 3]),
                Resolve,
                Block {
                    attacker: 6,
                    blocker: 4,
                },
                Block {
                    attacker: 6,
                    blocker: 3,
                },
            ]),
            vec!["mode.cant-block", "target.count"],
        ),
        (
            "cant-block-three-rejected",
            world(vec![cast(0, 0, 2, vec![2, 3, 4])]),
            vec!["target.count"],
        ),
        (
            "cant-block-needs-a-target",
            world(vec![cast(0, 0, 2, vec![])]),
            vec!["target.count"],
        ),
        (
            "cant-block-noncreature-rejected",
            world(vec![cast(0, 0, 2, vec![1])]),
            vec!["target.filter"],
        ),
        (
            "cant-block-ends-at-cleanup",
            world(vec![
                cast(0, 0, 2, vec![2]),
                Resolve,
                EndTurn,
                Block {
                    attacker: 6,
                    blocker: 2,
                },
            ]),
            vec!["mode.cant-block", "duration.turn"],
        ),
        (
            "cant-block-one-target-gone",
            world(vec![
                cast(0, 0, 2, vec![2, 3]),
                Exile(2),
                Resolve,
                Block {
                    attacker: 6,
                    blocker: 3,
                },
            ]),
            vec!["mode.cant-block", "target.legality"],
        ),
        (
            "mode-out-of-range-rejected",
            world(vec![cast(0, 0, 3, vec![2])]),
            vec!["mode.count"],
        ),
        (
            "no-alternative-cost",
            world(vec![cast_alt(0, 0, vec![1], None)]),
            vec!["cost.alternative"],
        ),
    ]
}

/// Scenarios for the card, `Some(vec![])` if it has no family part, or `None` if it has an
/// unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Swat => ("deflecting-swat", swat_cases()),
        Shape::Vigor => ("force-of-vigor", vigor_cases()),
        Shape::Malfunction => ("untimely-malfunction", malfunction_cases()),
        Shape::Maneuver => ("flawless-maneuver", maneuver_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::AltCostModal { case },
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

fn targets_of(
    state: &GameState,
    world: &[game::CardInstanceId],
    indexes: &[usize],
) -> Result<Vec<ObjectId>, EngineError> {
    indexes
        .iter()
        .map(|index| target_id(state, world, *index))
        .collect()
}

fn step_error(
    state: &mut GameState,
    world: &[game::CardInstanceId],
    step: &AcStep,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    Ok(match step {
        AcStep::Cast {
            index,
            player,
            mode,
            targets,
        } => {
            let targets = targets_of(state, world, targets)?;
            state
                .cast_spell_with_choice(
                    world[*index],
                    *player,
                    ModeChoice {
                        mode: *mode,
                        targets,
                    },
                )
                .err()
        }
        AcStep::CastAlt {
            index,
            player,
            mode,
            targets,
            exile,
        } => {
            let targets = targets_of(state, world, targets)?;
            state
                .cast_spell_with_alternative_cost(
                    world[*index],
                    *player,
                    ModeChoice {
                        mode: *mode,
                        targets,
                    },
                    exile.map(|exiled| world[exiled]),
                )
                .err()
        }
        AcStep::Resolve => state.resolve_top(None).err(),
        AcStep::Retarget(answers) => {
            let answers = answers
                .iter()
                .map(|answer| {
                    answer
                        .map(|index| target_id(state, world, index))
                        .transpose()
                })
                .collect::<Result<Vec<_>, _>>()?;
            state.resolve_top_with_retarget_choice(answers).err()
        }
        AcStep::ResolveAll => {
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
        AcStep::EndTurn => {
            state.end_turn();
            set_main(state)?;
            None
        }
        AcStep::Block { attacker, blocker } => {
            let attacker = target_id(state, world, *attacker)?;
            let blocker = target_id(state, world, *blocker)?;
            state.validate_blocks(&[(attacker, blocker)]).err()
        }
        AcStep::Exile(index) => {
            state
                .game
                .move_card(world[*index], game::Zone::Exile)
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
            None
        }
        AcStep::GainControl { index, player: to } => {
            state
                .game
                .gain_control(world[*index], player(*to))
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
            None
        }
    })
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &AcScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    for entry in &case.world {
        let zone = match entry.zone {
            AcZone::Battlefield => game::Zone::Battlefield,
            AcZone::Hand => game::Zone::Hand(game::PlayerId::new(entry.owner as u32)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(
            definition,
            entry.owner,
            zone,
            entry.role == AcRole::Commander,
        )?;
        if entry.zone == AcZone::Battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        world.push(id);
    }
    set_main(state)?;
    for step in &case.steps {
        if let Some(error) = step_error(state, world, step)? {
            return Ok(Some(error));
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &AcScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(2);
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

    fn swat() -> CardDefinition {
        crate::generated::deflecting_swat::definition().clone()
    }

    fn vigor() -> CardDefinition {
        crate::generated::force_of_vigor::definition().clone()
    }

    fn malfunction() -> CardDefinition {
        crate::generated::untimely_malfunction::definition().clone()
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
    }

    fn play(card: &CardDefinition, cases: Vec<Case>, id: &str) -> Played {
        let (_, case, _) = cases
            .into_iter()
            .find(|(name, _, _)| *name == id)
            .unwrap_or_else(|| panic!("missing {id}"));
        let mut state = GameState::new(2);
        let mut world = Vec::new();
        let error = run(&mut state, card, &case, &mut world).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    fn graveyard(owner: u32) -> game::Zone {
        game::Zone::Graveyard(game::PlayerId::new(owner))
    }

    #[test]
    fn swat_redirects_a_spell_for_free_with_a_commander() {
        let played = play(&swat(), swat_cases(), "free-with-commander-redirects");
        assert_eq!(played.error, None);
        // Murder Bolt was redirected from A's Knight to B's Bear.
        assert_eq!(played.zone(3), game::Zone::Battlefield);
        assert_eq!(played.zone(4), graveyard(1));
        assert_eq!(played.zone(0), graveyard(0));
        assert!(
            played
                .state
                .events
                .contains(&Event::CastWithAlternativeCost(played.world[0], 0))
        );
        for (id, error) in [
            (
                "free-without-commander-rejected",
                Some(EngineError::AlternativeCostUnavailable),
            ),
            (
                "free-with-opponents-commander-rejected",
                Some(EngineError::AlternativeCostUnavailable),
            ),
            ("free-with-stolen-commander", None),
            ("free-on-opponents-turn", None),
            (
                "free-with-exiled-card-rejected",
                Some(EngineError::InvalidAlternativeCostPayment),
            ),
            ("normal-cast-without-commander", None),
            (
                "original-target-rejected",
                Some(EngineError::IllegalSelection),
            ),
            (
                "hexproof-target-rejected",
                Some(EngineError::IllegalSelection),
            ),
            (
                "protection-target-rejected",
                Some(EngineError::IllegalSelection),
            ),
            (
                "noncreature-target-rejected",
                Some(EngineError::IllegalSelection),
            ),
            (
                "two-targets-swap-rejected",
                Some(EngineError::IllegalSelection),
            ),
            (
                "two-targets-duplicate-rejected",
                Some(EngineError::DuplicateSelection),
            ),
            (
                "wrong-answer-count-rejected",
                Some(EngineError::WrongSelectionCount),
            ),
            (
                "resolution-needs-answers",
                Some(EngineError::MissingRetargetChoice),
            ),
            (
                "permanent-target-rejected",
                Some(EngineError::IllegalSelection),
            ),
            ("needs-a-target", Some(EngineError::MissingTarget)),
            (
                "retargeting-a-swat-fails-closed",
                Some(EngineError::UnsupportedRetarget),
            ),
        ] {
            assert_eq!(play(&swat(), swat_cases(), id).error, error, "{id}");
        }
    }

    #[test]
    fn swat_keeps_changes_one_of_two_and_fizzles_without_its_target() {
        let kept = play(&swat(), swat_cases(), "keep-the-target");
        assert_eq!(kept.error, None);
        assert_eq!(kept.zone(3), graveyard(0));
        assert!(
            !kept
                .state
                .events
                .iter()
                .any(|event| matches!(event, Event::StackTargetsChanged(..)))
        );
        let two = play(&swat(), swat_cases(), "two-targets-change-one");
        assert_eq!(two.error, None);
        assert_eq!(two.zone(3), graveyard(0));
        assert_eq!(two.zone(4), game::Zone::Battlefield);
        assert_eq!(two.zone(9), graveyard(1));
        let gone = play(&swat(), swat_cases(), "target-spell-gone-does-nothing");
        assert_eq!(gone.error, None);
        assert_eq!(gone.state.events.last(), Some(&Event::AbilityFizzled));
        assert_eq!(gone.zone(0), graveyard(0));
    }

    #[test]
    fn vigor_pays_by_exiling_another_green_card_only_on_their_turn() {
        let played = play(&vigor(), vigor_cases(), "exile-green-on-their-turn");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(1), game::Zone::Exile);
        assert_eq!(played.zone(4), graveyard(1));
        assert_eq!(played.zone(5), graveyard(1));
        let gold = play(&vigor(), vigor_cases(), "exile-gold-card");
        assert_eq!(gold.error, None);
        assert_eq!(gold.zone(3), game::Zone::Exile);
        for id in [
            "exile-red-card-rejected",
            "exile-nothing-rejected",
            "exile-itself-rejected",
            "exile-opponents-card-rejected",
            "exile-battlefield-card-rejected",
        ] {
            let rejected = play(&vigor(), vigor_cases(), id);
            assert_eq!(
                rejected.error,
                Some(EngineError::InvalidAlternativeCostPayment),
                "{id}"
            );
            assert_eq!(rejected.zone(0), game::Zone::Hand(game::PlayerId::new(0)));
            assert!(rejected.state.game.cards_in(game::Zone::Exile).is_empty());
        }
        assert_eq!(
            play(&vigor(), vigor_cases(), "exile-on-own-turn-rejected").error,
            Some(EngineError::AlternativeCostUnavailable)
        );
    }

    #[test]
    fn vigor_destroys_up_to_two_legal_targets() {
        let zero = play(&vigor(), vigor_cases(), "zero-targets");
        assert_eq!(zero.error, None);
        assert_eq!(zero.zone(0), graveyard(0));
        assert_eq!(zero.zone(4), game::Zone::Battlefield);
        let relic = play(&vigor(), vigor_cases(), "indestructible-survives");
        assert_eq!(relic.zone(8), game::Zone::Battlefield);
        assert_eq!(relic.zone(4), graveyard(1));
        let partial = play(&vigor(), vigor_cases(), "one-target-gone");
        assert_eq!(partial.error, None);
        assert_eq!(partial.zone(5), graveyard(1));
        let none = play(&vigor(), vigor_cases(), "all-targets-gone");
        assert_eq!(none.state.events.last(), Some(&Event::AbilityFizzled));
        for (id, error) in [
            ("three-targets-rejected", EngineError::WrongSelectionCount),
            ("duplicate-target-rejected", EngineError::DuplicateSelection),
            ("creature-rejected", EngineError::IllegalSelection),
        ] {
            assert_eq!(play(&vigor(), vigor_cases(), id).error, Some(error), "{id}");
        }
    }

    #[test]
    fn malfunction_changes_a_single_target_when_another_exists() {
        let changed = play(&malfunction(), malfunction_cases(), "change-the-target");
        assert_eq!(changed.error, None);
        assert_eq!(changed.zone(6), game::Zone::Battlefield);
        assert_eq!(changed.zone(2), graveyard(1));
        let stays = play(&malfunction(), malfunction_cases(), "no-other-target-stays");
        assert_eq!(stays.error, None);
        assert_eq!(stays.zone(2), graveyard(0));
        for (id, error) in [
            ("change-is-mandatory", EngineError::IllegalSelection),
            ("change-to-original-rejected", EngineError::IllegalSelection),
            ("change-to-hexproof-rejected", EngineError::IllegalSelection),
            (
                "no-other-target-change-rejected",
                EngineError::IllegalSelection,
            ),
            ("two-target-spell-rejected", EngineError::IllegalSelection),
            ("change-needs-answers", EngineError::MissingRetargetChoice),
            (
                "change-targets-a-permanent-rejected",
                EngineError::IllegalSelection,
            ),
            ("mode-out-of-range-rejected", EngineError::IllegalSelection),
            (
                "no-alternative-cost",
                EngineError::AlternativeCostUnavailable,
            ),
        ] {
            assert_eq!(
                play(&malfunction(), malfunction_cases(), id).error,
                Some(error),
                "{id}"
            );
        }
        let twin = play(&malfunction(), malfunction_cases(), "one-target-twin-doom");
        assert_eq!(twin.error, None);
        assert_eq!(twin.zone(3), graveyard(1));
    }

    #[test]
    fn malfunction_stops_blocks_until_cleanup() {
        let one = play(&malfunction(), malfunction_cases(), "cant-block-one");
        // Green Bear may still block; the White Knight can't.
        assert_eq!(one.error, Some(EngineError::IllegalSelection));
        let two = play(&malfunction(), malfunction_cases(), "cant-block-two");
        assert_eq!(two.error, Some(EngineError::IllegalSelection));
        let later = play(
            &malfunction(),
            malfunction_cases(),
            "cant-block-ends-at-cleanup",
        );
        assert_eq!(later.error, None);
        let gone = play(
            &malfunction(),
            malfunction_cases(),
            "cant-block-one-target-gone",
        );
        assert_eq!(gone.error, Some(EngineError::IllegalSelection));
        assert_eq!(
            play(
                &malfunction(),
                malfunction_cases(),
                "cant-block-three-rejected"
            )
            .error,
            Some(EngineError::WrongSelectionCount)
        );
        assert_eq!(
            play(
                &malfunction(),
                malfunction_cases(),
                "cant-block-needs-a-target"
            )
            .error,
            Some(EngineError::MissingTarget)
        );
    }

    #[test]
    fn alt_cost_modal_scenarios_verify_and_kill_every_mutation() {
        for (card, minimum_scenarios, minimum_mutations) in
            [(swat(), 21, 8), (vigor(), 20, 11), (malfunction(), 25, 10)]
        {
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
        for base in [swat(), vigor(), malfunction()] {
            let mut extra = base.clone();
            extra.abilities.push(base.abilities[0].clone());
            cards.push(extra);
            let mut changed = base.clone();
            changed.card_types = vec![CardType::Sorcery];
            cards.push(changed);
        }
        let mut red = vigor();
        red.abilities[0].effects = vec![Effect::AlternativeCost {
            condition: crate::ir::Condition::Not(Box::new(crate::ir::Condition::YourTurn)),
            cost: crate::ir::AlternativeSpellCost::ExileCardFromHand { color: Color::Red },
        }];
        cards.push(red);
        for card in cards {
            // A card that is not exactly one of the three shapes either fails validation or
            // yields only the definition scenario.
            if card.validate().is_ok() {
                assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
            }
        }
    }
}
