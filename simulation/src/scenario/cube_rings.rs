//! Executed scenarios for the last two cards with no previously mapped ability constructor,
//! each run in a registered world (real card instances with definitions) through the engine's
//! real paths:
//!
//! - Cosmic Cube (`ir::is_cosmic_cube_card`): "Ward {2}. Whenever you attack, look at the top
//!   six cards of your library. You may cast a spell from among them with mana value less than
//!   or equal to the greatest power among attacking creatures you control without paying its
//!   mana cost. Put the rest on the bottom of your library in a random order." Attacks are
//!   declared with `GameState::attackers_declared`; the trigger resolves with
//!   `resolve_top_with_look_pick_choice` (the card cast, or none, and the random bottom order
//!   as a supplied permutation); the cast spell resolves through the stack. Ward triggers when
//!   an opponent's spell (`cast_spell_with_choice`) or activated ability targets the Cube and
//!   resolves with that player's pay/decline answer (`resolve_top_with_cost_choice`).
//! - Rings of Brighthearth (`ir::is_rings_of_brighthearth_card`): "Whenever you activate an
//!   ability, if it isn't a mana ability, you may pay {2}. If you do, copy that ability. You
//!   may choose new targets for the copy." Activations go through `GameState::activate`; the
//!   trigger resolves with `resolve_top_with_copy_choice` (pay or not, keep or replace the
//!   copy's targets).
//!
//! The whole shared game is snapshotted (zones in order, so library order is visible, objects,
//! controllers) together with every engine event, life totals, the stack depth, player 0's
//! mana, and the probed permanent's characteristics, so each mutation is killed by executed
//! behavior. Unsupported shapes fail closed: `generate` returns `None`, which leaves only the
//! definition scenario.

use super::activated::{world_card, world_definition};
use super::*;
use crate::engine::{LookPickChoice, ModeChoice};
use crate::game::CardInstanceId;
use crate::ir::{ObjectFilter, TargetSpec, TokenDefinition};

/// A world card's role beyond its plain characteristics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrRole {
    Plain,
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Cosmic Cube (its generated definition), when the card under test is Rings.
    Cube,
    /// Rings of Brighthearth (its generated definition), a second copy.
    Rings,
    /// "{T}: Destroy target artifact." (a targeted non-mana activated ability).
    ArtifactDestroyer,
    /// "{T}: This deals 1 damage to target creature." (a targeted non-mana activated ability).
    Pinger,
    /// "{T}: Create a Treasure token." (an untargeted non-mana activated ability).
    TreasureMaker,
    /// "{T}: Add {G}." (a mana ability).
    GreenSource,
    /// "Sacrifice this: Draw a card." (an activated ability whose source leaves as a cost).
    SacrificeDraw,
    /// An instant: "Destroy target artifact."
    Shatter,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrStep {
    /// Add mana to a player's pool.
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// End the turn (the next player becomes active), then go to that turn's precombat main.
    EndTurn,
    /// The active player declares these world permanents as attackers.
    Attack(Vec<usize>),
    /// Player activates world permanent `index`'s first non-mana activated ability, targeting
    /// world permanents `targets`.
    Activate {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Player activates world permanent `index`'s first mana ability.
    TapForMana { index: usize, player: usize },
    /// Player casts world instant `index` from their hand targeting world permanents.
    CastTargeted {
        index: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the top object answering a "pay?" prompt.
    ResolvePay(bool),
    /// Resolve the top Cosmic Cube trigger: the card cast (or none) and the bottom order.
    ResolveLook {
        pick: Option<usize>,
        bottom: Vec<usize>,
    },
    /// Resolve the top Rings trigger: pay or not, and the copy's new targets (or keep).
    ResolveCopy {
        pay: bool,
        targets: Option<Vec<usize>>,
    },
    /// Exile a world card.
    Exile(usize),
    /// World permanent `index` loses all abilities.
    RemoveAbilities(usize),
}

#[derive(Clone, Debug)]
pub struct CrScenario {
    pub players: usize,
    pub world: Vec<(WorldCard, CrRole)>,
    /// Filler instants registered at the bottom of every player's library, before the world's
    /// library cards (the last registered library card is on top).
    pub library: usize,
    /// World battlefield permanents that start summoning sick (all others don't).
    pub sick: Vec<usize>,
    pub steps: Vec<CrStep>,
    /// The world permanent whose characteristics are snapshotted.
    pub probe: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    CosmicCube,
    Rings,
}

fn mentions_family(effect: &Effect) -> bool {
    match effect {
        Effect::CounterTargetingObjectUnlessItsControllerPays { .. }
        | Effect::LookAtTopMayCastFreeByGreatestAttackingPower { .. }
        | Effect::CopyTriggeringAbility => true,
        Effect::DoIfCostPaid { effect, .. } => mentions_family(effect),
        _ => false,
    }
}

/// True if the ability has any part of this family.
fn is_family_ability(ability: &Ability) -> bool {
    ability.trigger.as_ref().is_some_and(|trigger| {
        matches!(
            trigger.event,
            crate::ir::TriggerEvent::YouAttack
                | crate::ir::TriggerEvent::BecomesTargetOfOpponentObject
                | crate::ir::TriggerEvent::YouActivateNonManaAbility
        )
    }) || ability.effects.iter().any(mentions_family)
}

/// True if a sibling scenario family must leave this ability to `generate` here.
pub(super) fn owns_ability(ability: &Ability) -> bool {
    is_family_ability(ability)
}

/// True if a sibling scenario family must leave this card to `generate` here.
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    card.abilities.iter().any(is_family_ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if !owns_card(card) {
        return Some(None);
    }
    if crate::ir::is_cosmic_cube_card(card) {
        return Some(Some(Shape::CosmicCube));
    }
    if crate::ir::is_rings_of_brighthearth_card(card) {
        return Some(Some(Shape::Rings));
    }
    None
}

fn entry(
    name: &str,
    card_types: Vec<CardType>,
    owner: usize,
    zone: WorldZone,
) -> (WorldCard, CrRole) {
    (world_card(name, card_types, owner, zone), CrRole::Plain)
}

fn role(mut entry: (WorldCard, CrRole), role: CrRole) -> (WorldCard, CrRole) {
    entry.1 = role;
    entry
}

fn costing(mut entry: (WorldCard, CrRole), mana_value: u8) -> (WorldCard, CrRole) {
    entry.0.mana_value = mana_value;
    entry
}

fn noncreature(
    name: &str,
    card_type: CardType,
    owner: usize,
    zone: WorldZone,
) -> (WorldCard, CrRole) {
    let mut entry = entry(name, vec![card_type], owner, zone);
    entry.0.power = 0;
    entry.0.toughness = 0;
    entry
}

fn creature(
    name: &str,
    power: i32,
    toughness: i32,
    owner: usize,
    zone: WorldZone,
) -> (WorldCard, CrRole) {
    let mut entry = entry(name, vec![CardType::Creature], owner, zone);
    entry.0.power = power;
    entry.0.toughness = toughness;
    entry
}

fn under_test(owner: usize, zone: WorldZone) -> (WorldCard, CrRole) {
    role(
        noncreature("Card under test", CardType::Artifact, owner, zone),
        CrRole::UnderTest,
    )
}

type Case = (&'static str, CrScenario, Vec<&'static str>);

// ---------------------------------------------------------------------------------------
// Cosmic Cube
// ---------------------------------------------------------------------------------------

const CUBE: usize = 0;
const BEAR: usize = 1;
const BEAR_TWO: usize = 2;
const GIANT: usize = 3;
const SICK: usize = 4;
const OPPONENT_BEAR: usize = 5;
const SHATTER: usize = 6;
const OPPONENT_DESTROYER: usize = 7;
const DESTROYER: usize = 8;
const WALL: usize = 9;
// Library, bottom to top: SEVENTH is not looked at; TOP is the top card.
const SEVENTH: usize = 10;
const FIVE_DROP: usize = 11;
const SORCERY: usize = 12;
const FOUR_DROP: usize = 13;
const LAND: usize = 14;
const TWO_DROP: usize = 15;
const ZERO_DROP: usize = 16;
const TOP: usize = ZERO_DROP;

/// The Cosmic Cube world. Library order (top first): a {0} artifact, a two-mana creature, a
/// land, a four-mana artifact, a one-mana sorcery, a five-mana creature, then a one-mana
/// creature that is not looked at.
fn cube_world() -> Vec<(WorldCard, CrRole)> {
    vec![
        under_test(0, WorldZone::Battlefield),
        creature("Bear", 2, 2, 0, WorldZone::Battlefield),
        creature("Bear Two", 2, 2, 0, WorldZone::Battlefield),
        creature("Giant", 4, 4, 0, WorldZone::Battlefield),
        creature("Sick Titan", 6, 6, 0, WorldZone::Battlefield),
        creature("Opponent Bear", 2, 2, 1, WorldZone::Battlefield),
        role(
            entry("Shatter", vec![CardType::Instant], 1, WorldZone::Hand),
            CrRole::Shatter,
        ),
        role(
            noncreature(
                "Opponent Destroyer",
                CardType::Artifact,
                1,
                WorldZone::Battlefield,
            ),
            CrRole::ArtifactDestroyer,
        ),
        role(
            noncreature("Destroyer", CardType::Artifact, 0, WorldZone::Battlefield),
            CrRole::ArtifactDestroyer,
        ),
        creature("Wall", 0, 4, 0, WorldZone::Battlefield),
        costing(creature("Seventh", 1, 1, 0, WorldZone::Library), 1),
        costing(creature("Five Drop", 5, 5, 0, WorldZone::Library), 5),
        costing(
            entry("Sorcery", vec![CardType::Sorcery], 0, WorldZone::Library),
            1,
        ),
        costing(
            noncreature("Four Drop", CardType::Artifact, 0, WorldZone::Library),
            4,
        ),
        noncreature("Library Land", CardType::Land, 0, WorldZone::Library),
        costing(creature("Two Drop", 2, 2, 0, WorldZone::Library), 2),
        costing(
            noncreature("Zero Drop", CardType::Artifact, 0, WorldZone::Library),
            0,
        ),
    ]
}

fn cube(steps: Vec<CrStep>, probe: Option<usize>) -> CrScenario {
    CrScenario {
        players: 2,
        world: cube_world(),
        library: 2,
        sick: vec![SICK],
        steps,
        probe,
    }
}

/// The looked-at cards (top first) except `pick`.
fn rest_except(pick: Option<usize>) -> Vec<usize> {
    [TOP, TWO_DROP, LAND, FOUR_DROP, SORCERY, FIVE_DROP]
        .into_iter()
        .filter(|card| Some(*card) != pick)
        .collect()
}

fn look(pick: Option<usize>) -> CrStep {
    CrStep::ResolveLook {
        pick,
        bottom: rest_except(pick),
    }
}

fn attack_bear_giant() -> CrStep {
    CrStep::Attack(vec![BEAR, GIANT])
}

fn shatter_cube() -> CrStep {
    CrStep::CastTargeted {
        index: SHATTER,
        player: 1,
        targets: vec![CUBE],
    }
}

fn opponent_mana(amount: u8) -> CrStep {
    CrStep::AddMana {
        player: 1,
        color: ColoredMana::Colorless,
        amount,
    }
}

fn cube_cases() -> Vec<Case> {
    let mut in_hand = cube(vec![attack_bear_giant()], None);
    in_hand.world[CUBE].0.zone = WorldZone::Hand;
    let mut short_library = cube(
        vec![
            attack_bear_giant(),
            CrStep::ResolveLook {
                pick: Some(TWO_DROP),
                bottom: vec![TOP, LAND],
            },
        ],
        None,
    );
    short_library.library = 0;
    for index in [SEVENTH, FIVE_DROP, SORCERY, FOUR_DROP] {
        short_library.world[index].0.zone = WorldZone::Graveyard;
    }
    let mut opponents_cube = cube(
        vec![CrStep::EndTurn, CrStep::Attack(vec![OPPONENT_BEAR])],
        None,
    );
    opponents_cube.world[CUBE].0.owner = 1;
    vec![
        (
            "is-a-five-mana-artifact",
            cube(vec![], Some(CUBE)),
            vec!["card.characteristics"],
        ),
        (
            "attack-triggers-once",
            cube(vec![attack_bear_giant()], None),
            vec!["trigger.you-attack", "trigger.once"],
        ),
        (
            "single-attacker-triggers",
            cube(vec![CrStep::Attack(vec![BEAR])], None),
            vec!["trigger.you-attack"],
        ),
        (
            "no-attackers-no-trigger",
            cube(vec![CrStep::Attack(vec![])], None),
            vec!["trigger.you-attack"],
        ),
        (
            "opponent-attack-no-trigger",
            cube(
                vec![CrStep::EndTurn, CrStep::Attack(vec![OPPONENT_BEAR])],
                None,
            ),
            vec!["trigger.you-attack"],
        ),
        (
            "opponents-cube-triggers-for-them",
            opponents_cube,
            vec!["trigger.you-attack"],
        ),
        (
            "sick-creature-cannot-attack",
            cube(vec![CrStep::Attack(vec![SICK])], None),
            vec!["trigger.you-attack"],
        ),
        (
            "casts-four-drop-with-power-four",
            cube(
                vec![attack_bear_giant(), look(Some(FOUR_DROP)), CrStep::Resolve],
                Some(FOUR_DROP),
            ),
            vec!["effect.cast-free", "effect.greatest-power", "effect.bottom"],
        ),
        (
            "cast-spell-uses-the-stack",
            cube(vec![attack_bear_giant(), look(Some(TWO_DROP))], None),
            vec!["effect.cast-free"],
        ),
        (
            "mana-value-above-greatest-power-illegal",
            cube(vec![attack_bear_giant(), look(Some(FIVE_DROP))], None),
            vec!["effect.greatest-power"],
        ),
        (
            "greatest-power-is-not-a-sum",
            cube(
                vec![CrStep::Attack(vec![BEAR, BEAR_TWO]), look(Some(FOUR_DROP))],
                None,
            ),
            vec!["effect.greatest-power"],
        ),
        (
            "two-bears-cast-two-drop",
            cube(
                vec![
                    CrStep::Attack(vec![BEAR, BEAR_TWO]),
                    look(Some(TWO_DROP)),
                    CrStep::Resolve,
                ],
                Some(TWO_DROP),
            ),
            vec!["effect.greatest-power", "effect.cast-free"],
        ),
        (
            "power-read-on-resolution",
            cube(
                vec![
                    attack_bear_giant(),
                    CrStep::Exile(GIANT),
                    look(Some(FOUR_DROP)),
                ],
                None,
            ),
            vec!["effect.greatest-power"],
        ),
        (
            "power-on-resolution-allows-two-drop",
            cube(
                vec![
                    attack_bear_giant(),
                    CrStep::Exile(GIANT),
                    look(Some(TWO_DROP)),
                ],
                None,
            ),
            vec!["effect.greatest-power"],
        ),
        (
            "zero-power-casts-zero-drop",
            cube(
                vec![
                    CrStep::Attack(vec![WALL]),
                    look(Some(ZERO_DROP)),
                    CrStep::Resolve,
                ],
                Some(ZERO_DROP),
            ),
            vec!["effect.greatest-power"],
        ),
        (
            "zero-power-rejects-two-drop",
            cube(vec![CrStep::Attack(vec![WALL]), look(Some(TWO_DROP))], None),
            vec!["effect.greatest-power"],
        ),
        (
            "may-decline-all-to-bottom",
            cube(vec![attack_bear_giant(), look(None)], None),
            vec!["effect.may", "effect.bottom"],
        ),
        (
            "seventh-card-not-looked-at",
            cube(vec![attack_bear_giant(), look(Some(SEVENTH))], None),
            vec!["effect.top-six"],
        ),
        (
            "land-cannot-be-cast",
            cube(vec![attack_bear_giant(), look(Some(LAND))], None),
            vec!["effect.spell-only"],
        ),
        (
            "bottom-must-be-exactly-the-rest",
            cube(
                vec![
                    attack_bear_giant(),
                    CrStep::ResolveLook {
                        pick: Some(TWO_DROP),
                        bottom: rest_except(None),
                    },
                ],
                None,
            ),
            vec!["effect.bottom"],
        ),
        (
            "free-sorcery-fails-closed",
            cube(vec![attack_bear_giant(), look(Some(SORCERY))], None),
            vec!["effect.cast-free"],
        ),
        (
            "short-library-looks-at-all",
            short_library,
            vec!["effect.top-six"],
        ),
        (
            "abilities-removed-no-trigger",
            cube(
                vec![CrStep::RemoveAbilities(CUBE), attack_bear_giant()],
                None,
            ),
            vec!["trigger.on-battlefield"],
        ),
        (
            "in-hand-no-trigger",
            in_hand,
            vec!["trigger.on-battlefield"],
        ),
        (
            "ward-triggers-on-opponent-spell",
            cube(vec![shatter_cube()], None),
            vec!["ward.trigger"],
        ),
        (
            "ward-counters-when-declined",
            cube(
                vec![opponent_mana(2), shatter_cube(), CrStep::ResolvePay(false)],
                Some(CUBE),
            ),
            vec!["ward.counter"],
        ),
        (
            "ward-paid-spell-resolves",
            cube(
                vec![
                    opponent_mana(2),
                    shatter_cube(),
                    CrStep::ResolvePay(true),
                    CrStep::Resolve,
                ],
                Some(CUBE),
            ),
            vec!["ward.pay", "ward.cost"],
        ),
        (
            "ward-unpayable-counters",
            cube(vec![shatter_cube(), CrStep::Resolve], Some(CUBE)),
            vec!["ward.counter"],
        ),
        (
            "ward-one-mana-is-not-enough",
            cube(
                vec![opponent_mana(1), shatter_cube(), CrStep::ResolvePay(true)],
                Some(CUBE),
            ),
            vec!["ward.cost"],
        ),
        (
            "ward-three-mana-leaves-one",
            cube(
                vec![opponent_mana(3), shatter_cube(), CrStep::ResolvePay(true)],
                Some(CUBE),
            ),
            vec!["ward.cost"],
        ),
        (
            "ward-counters-opponent-ability",
            cube(
                vec![
                    CrStep::Activate {
                        index: OPPONENT_DESTROYER,
                        player: 1,
                        targets: vec![CUBE],
                    },
                    CrStep::ResolvePay(false),
                ],
                Some(CUBE),
            ),
            vec!["ward.trigger", "ward.counter"],
        ),
        (
            "own-ability-no-ward",
            cube(
                vec![
                    CrStep::Activate {
                        index: DESTROYER,
                        player: 0,
                        targets: vec![CUBE],
                    },
                    CrStep::Resolve,
                ],
                Some(CUBE),
            ),
            vec!["ward.opponent-only"],
        ),
        (
            "ward-abilities-removed",
            cube(vec![CrStep::RemoveAbilities(CUBE), shatter_cube()], None),
            vec!["ward.trigger"],
        ),
        (
            "ward-other-target-no-trigger",
            cube(
                vec![CrStep::CastTargeted {
                    index: SHATTER,
                    player: 1,
                    targets: vec![DESTROYER],
                }],
                None,
            ),
            vec!["ward.trigger"],
        ),
    ]
}

// ---------------------------------------------------------------------------------------
// Rings of Brighthearth
// ---------------------------------------------------------------------------------------

const RINGS: usize = 0;
const PINGER: usize = 1;
const TREASURE_MAKER: usize = 2;
const GREEN_ROCK: usize = 3;
const OPPONENT_ELF: usize = 4;
const OPPONENT_OGRE: usize = 5;
const OPPONENT_PINGER: usize = 6;
const RINGS_DESTROYER: usize = 7;
const OPPONENT_RELIC: usize = 8;
const OPPONENT_CUBE: usize = 9;
const SECOND_RINGS: usize = 10;
const SACRIFICE_DRAW: usize = 11;

fn rings_world() -> Vec<(WorldCard, CrRole)> {
    vec![
        under_test(0, WorldZone::Battlefield),
        role(
            creature("Pinger", 1, 1, 0, WorldZone::Battlefield),
            CrRole::Pinger,
        ),
        role(
            noncreature(
                "Treasure Maker",
                CardType::Artifact,
                0,
                WorldZone::Battlefield,
            ),
            CrRole::TreasureMaker,
        ),
        role(
            noncreature("Green Rock", CardType::Artifact, 0, WorldZone::Battlefield),
            CrRole::GreenSource,
        ),
        creature("Opponent Elf", 1, 1, 1, WorldZone::Battlefield),
        creature("Opponent Ogre", 3, 3, 1, WorldZone::Battlefield),
        role(
            creature("Opponent Pinger", 1, 1, 1, WorldZone::Battlefield),
            CrRole::Pinger,
        ),
        role(
            noncreature("Destroyer", CardType::Artifact, 0, WorldZone::Battlefield),
            CrRole::ArtifactDestroyer,
        ),
        noncreature(
            "Opponent Relic",
            CardType::Artifact,
            1,
            WorldZone::Battlefield,
        ),
        role(
            noncreature("Opponent Cube", CardType::Artifact, 1, WorldZone::Hand),
            CrRole::Cube,
        ),
        role(
            noncreature("Second Rings", CardType::Artifact, 0, WorldZone::Hand),
            CrRole::Rings,
        ),
        role(
            noncreature(
                "Sacrifice Draw",
                CardType::Artifact,
                0,
                WorldZone::Battlefield,
            ),
            CrRole::SacrificeDraw,
        ),
    ]
}

fn rings(steps: Vec<CrStep>, probe: Option<usize>) -> CrScenario {
    CrScenario {
        players: 2,
        world: rings_world(),
        library: 3,
        sick: vec![],
        steps,
        probe,
    }
}

fn mana(amount: u8) -> CrStep {
    CrStep::AddMana {
        player: 0,
        color: ColoredMana::Colorless,
        amount,
    }
}

fn activate(index: usize, targets: Vec<usize>) -> CrStep {
    CrStep::Activate {
        index,
        player: 0,
        targets,
    }
}

fn pay(targets: Option<Vec<usize>>) -> CrStep {
    CrStep::ResolveCopy { pay: true, targets }
}

fn rings_cases() -> Vec<Case> {
    let mut in_hand = rings(vec![mana(2), activate(TREASURE_MAKER, vec![])], None);
    in_hand.world[RINGS].0.zone = WorldZone::Hand;
    let mut two_rings = rings(
        vec![
            mana(4),
            activate(TREASURE_MAKER, vec![]),
            pay(None),
            CrStep::Resolve,
            pay(None),
            CrStep::Resolve,
            CrStep::Resolve,
        ],
        None,
    );
    two_rings.world[SECOND_RINGS].0.zone = WorldZone::Battlefield;
    let mut ward_copy = rings(
        vec![
            mana(2),
            activate(RINGS_DESTROYER, vec![OPPONENT_RELIC]),
            pay(Some(vec![OPPONENT_CUBE])),
        ],
        None,
    );
    ward_copy.world[OPPONENT_CUBE].0.zone = WorldZone::Battlefield;
    let mut ward_and_rings = rings(
        vec![mana(2), activate(RINGS_DESTROYER, vec![OPPONENT_CUBE])],
        None,
    );
    ward_and_rings.world[OPPONENT_CUBE].0.zone = WorldZone::Battlefield;
    vec![
        (
            "is-a-three-mana-artifact",
            rings(vec![], Some(RINGS)),
            vec!["card.characteristics"],
        ),
        (
            "activation-triggers",
            rings(vec![activate(TREASURE_MAKER, vec![])], None),
            vec!["trigger.activate"],
        ),
        (
            "mana-ability-no-trigger",
            rings(
                vec![CrStep::TapForMana {
                    index: GREEN_ROCK,
                    player: 0,
                }],
                None,
            ),
            vec!["trigger.not-mana"],
        ),
        (
            "pay-copies-untargeted-ability",
            rings(
                vec![
                    mana(2),
                    activate(TREASURE_MAKER, vec![]),
                    pay(None),
                    CrStep::Resolve,
                    CrStep::Resolve,
                ],
                None,
            ),
            vec!["effect.pay", "effect.copy"],
        ),
        (
            "copy-goes-on-the-stack",
            rings(
                vec![mana(2), activate(TREASURE_MAKER, vec![]), pay(None)],
                None,
            ),
            vec!["effect.copy", "copy.not-activated"],
        ),
        (
            "decline-no-copy",
            rings(
                vec![
                    mana(2),
                    activate(TREASURE_MAKER, vec![]),
                    CrStep::ResolveCopy {
                        pay: false,
                        targets: None,
                    },
                    CrStep::Resolve,
                ],
                None,
            ),
            vec!["effect.may"],
        ),
        (
            "cannot-pay-no-copy",
            rings(
                vec![activate(TREASURE_MAKER, vec![]), pay(None), CrStep::Resolve],
                None,
            ),
            vec!["effect.pay"],
        ),
        (
            "one-mana-is-not-enough",
            rings(
                vec![mana(1), activate(TREASURE_MAKER, vec![]), pay(None)],
                None,
            ),
            vec!["effect.pay"],
        ),
        (
            "three-mana-leaves-one",
            rings(
                vec![mana(3), activate(TREASURE_MAKER, vec![]), pay(None)],
                None,
            ),
            vec!["effect.pay"],
        ),
        (
            "copy-keeps-targets",
            rings(
                vec![
                    mana(2),
                    activate(PINGER, vec![OPPONENT_ELF]),
                    pay(None),
                    CrStep::Resolve,
                    CrStep::Resolve,
                ],
                None,
            ),
            vec!["copy.targets"],
        ),
        (
            "copy-new-target",
            rings(
                vec![
                    mana(2),
                    activate(PINGER, vec![OPPONENT_ELF]),
                    pay(Some(vec![OPPONENT_OGRE])),
                    CrStep::Resolve,
                    CrStep::Resolve,
                ],
                Some(OPPONENT_OGRE),
            ),
            vec!["copy.new-targets"],
        ),
        (
            "copy-new-target-must-be-legal",
            rings(
                vec![
                    mana(2),
                    activate(PINGER, vec![OPPONENT_ELF]),
                    pay(Some(vec![OPPONENT_RELIC])),
                ],
                None,
            ),
            vec!["copy.new-targets"],
        ),
        (
            "untargeted-copy-takes-no-targets",
            rings(
                vec![
                    mana(2),
                    activate(TREASURE_MAKER, vec![]),
                    pay(Some(vec![OPPONENT_ELF])),
                ],
                None,
            ),
            vec!["copy.new-targets"],
        ),
        (
            "copy-after-source-sacrificed",
            rings(
                vec![
                    mana(2),
                    activate(SACRIFICE_DRAW, vec![]),
                    pay(None),
                    CrStep::Resolve,
                    CrStep::Resolve,
                ],
                None,
            ),
            vec!["copy.last-known", "copy.costs-not-paid"],
        ),
        (
            "opponent-activation-no-trigger",
            rings(
                vec![CrStep::Activate {
                    index: OPPONENT_PINGER,
                    player: 1,
                    targets: vec![PINGER],
                }],
                None,
            ),
            vec!["trigger.you"],
        ),
        (
            "abilities-removed-no-trigger",
            rings(
                vec![
                    CrStep::RemoveAbilities(RINGS),
                    activate(TREASURE_MAKER, vec![]),
                ],
                None,
            ),
            vec!["trigger.on-battlefield"],
        ),
        (
            "in-hand-no-trigger",
            in_hand,
            vec!["trigger.on-battlefield"],
        ),
        (
            "two-rings-two-copies",
            two_rings,
            vec!["trigger.each", "effect.copy"],
        ),
        (
            "copy-onto-opponent-ward-fails-closed",
            ward_copy,
            vec!["copy.ward"],
        ),
        (
            "ward-and-rings-together-fail-closed",
            ward_and_rings,
            vec!["copy.ward"],
        ),
        (
            "copy-destroys-another-artifact",
            {
                let mut case = rings(
                    vec![
                        mana(2),
                        activate(RINGS_DESTROYER, vec![OPPONENT_RELIC]),
                        pay(Some(vec![TREASURE_MAKER])),
                        CrStep::Resolve,
                        CrStep::Resolve,
                    ],
                    None,
                );
                case.world[OPPONENT_CUBE].0.zone = WorldZone::Hand;
                case
            },
            vec!["copy.new-targets", "copy.controller"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::CosmicCube => ("cosmic-cube", cube_cases()),
        Shape::Rings => ("rings-of-brighthearth", rings_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::CubeRings { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn plain_ability(kind: AbilityKind, cost: Cost, effects: Vec<Effect>) -> Ability {
    Ability {
        kind,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects,
    }
}

fn single_target(card_types: Vec<CardType>) -> TargetSpec {
    TargetSpec {
        zones: vec![crate::ir::Zone::Battlefield],
        filter: ObjectFilter {
            controller: None,
            owner: None,
            card_types,
            subtypes: vec![],
            excluded_card_types: vec![],
            excluded_subtypes: vec![],
            token: None,
            basic: None,
            minimum_mana_value: None,
            maximum_mana_value: None,
            land_alternative_nonbasic: false,
        },
        minimum: 1,
        maximum: 1,
    }
}

fn world_entry_definition(
    card: &CardDefinition,
    entry: &WorldCard,
    role: CrRole,
) -> CardDefinition {
    match role {
        CrRole::UnderTest => return card.clone(),
        CrRole::Cube => return crate::generated::cosmic_cube::definition().clone(),
        CrRole::Rings => return crate::generated::rings_of_brighthearth::definition().clone(),
        _ => {}
    }
    let mut definition = world_definition(entry);
    if entry.mana_value == 0 && !entry.card_types.contains(&CardType::Land) {
        // A {0} card has a mana cost (mana value 0), unlike a land.
        definition.mana_cost = vec![ManaSymbol::Generic(0)];
    }
    if entry.card_types.contains(&CardType::Land) {
        definition.mana_cost = vec![];
    }
    match role {
        CrRole::Plain | CrRole::UnderTest | CrRole::Cube | CrRole::Rings => {}
        CrRole::ArtifactDestroyer => {
            let mut ability = plain_ability(
                AbilityKind::Activated,
                Cost::TapSource,
                vec![Effect::DestroyTarget],
            );
            ability.targets = vec![single_target(vec![CardType::Artifact])];
            definition.abilities.push(ability);
        }
        CrRole::Pinger => {
            let mut ability = plain_ability(
                AbilityKind::Activated,
                Cost::TapSource,
                vec![Effect::DealDamageToTarget { amount: 1 }],
            );
            ability.targets = vec![single_target(vec![CardType::Creature])];
            definition.abilities.push(ability);
        }
        CrRole::TreasureMaker => definition.abilities.push(plain_ability(
            AbilityKind::Activated,
            Cost::TapSource,
            vec![Effect::CreateToken {
                token: TokenDefinition::treasure(),
                amount: 1,
            }],
        )),
        CrRole::GreenSource => definition.abilities.push(plain_ability(
            AbilityKind::Mana,
            Cost::TapSource,
            vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            }],
        )),
        CrRole::SacrificeDraw => definition.abilities.push(plain_ability(
            AbilityKind::Activated,
            Cost::SacrificeSource,
            vec![Effect::DrawCards { amount: 1 }],
        )),
        CrRole::Shatter => {
            let mut ability =
                plain_ability(AbilityKind::Spell, Cost::None, vec![Effect::DestroyTarget]);
            ability.targets = vec![single_target(vec![CardType::Artifact])];
            definition.abilities.push(ability);
        }
    }
    definition
}

fn add_mana(
    state: &mut GameState,
    player: usize,
    color: ColoredMana,
    amount: u8,
) -> Result<(), EngineError> {
    *state.players[player].mana.entry(color).or_default() += amount;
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
        .player_mut(game::PlayerId::new(player as u32))
        .map_err(EngineError::Game)?
        .add_mana(shared, u32::from(amount))
        .map_err(EngineError::Game)
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &CrScenario,
    world: &mut Vec<CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for owner in 0..case.players {
        for index in 0..case.library {
            let filler = world_card(
                &format!("Library {owner}-{index}"),
                vec![CardType::Instant],
                owner,
                WorldZone::Library,
            );
            state.register_card(
                world_definition(&filler),
                owner,
                game::Zone::Library(player(owner)),
            )?;
        }
    }
    for (index, (entry, role)) in case.world.iter().enumerate() {
        let zone = match entry.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = world_entry_definition(card, entry, *role);
        let id = state.register_card(definition, entry.owner, zone)?;
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = case.sick.contains(&index);
            object.tapped = entry.tapped;
        }
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    let ids = |state: &GameState, indexes: &[usize]| {
        indexes
            .iter()
            .map(|index| state.legacy_object_id(world[*index]))
            .collect::<Result<Vec<_>, _>>()
    };
    for step in &case.steps {
        let error = match step {
            CrStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            CrStep::EndTurn => {
                state.end_turn();
                state.game.turn.phase = game::Phase::PrecombatMain;
                state.game.turn.step = game::Step::Main;
                state.sync_zone_counts()?;
                None
            }
            CrStep::Attack(attackers) => match ids(state, attackers) {
                Ok(attackers) => state.attackers_declared(&attackers).err(),
                Err(error) => Some(error),
            },
            CrStep::Activate {
                index,
                player,
                targets,
            } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                match (
                    ids(state, targets),
                    definition
                        .abilities
                        .iter()
                        .position(|ability| ability.kind == AbilityKind::Activated),
                ) {
                    (Ok(targets), Some(ability)) => state
                        .activate(&definition, ability, *player, id, &[], &targets, None)
                        .err(),
                    (Err(error), _) => Some(error),
                    (_, None) => Some(EngineError::UnknownAbility),
                }
            }
            CrStep::TapForMana { index, player } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                match definition
                    .abilities
                    .iter()
                    .position(|ability| ability.kind == AbilityKind::Mana)
                {
                    Some(ability) => state
                        .activate(&definition, ability, *player, id, &[], &[], None)
                        .err(),
                    None => Some(EngineError::UnknownAbility),
                }
            }
            CrStep::CastTargeted {
                index,
                player,
                targets,
            } => match ids(state, targets) {
                Ok(targets) => state
                    .cast_spell_with_choice(world[*index], *player, ModeChoice { mode: 0, targets })
                    .err(),
                Err(error) => Some(error),
            },
            CrStep::Resolve => state.resolve_top(None).err(),
            CrStep::ResolvePay(pay) => state.resolve_top_with_cost_choice(*pay).err(),
            CrStep::ResolveLook { pick, bottom } => state
                .resolve_top_with_look_pick_choice(LookPickChoice {
                    pick: pick.map(|index| world[index]),
                    bottom_order: bottom.iter().map(|index| world[*index]).collect(),
                })
                .err(),
            CrStep::ResolveCopy { pay, targets } => {
                let targets = match targets {
                    Some(targets) => match ids(state, targets) {
                        Ok(targets) => Some(targets),
                        Err(error) => return Ok(Some(error)),
                    },
                    None => None,
                };
                state.resolve_top_with_copy_choice(*pay, targets).err()
            }
            CrStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            CrStep::RemoveAbilities(index) => {
                state
                    .game
                    .object_mut(world[*index])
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

pub(super) fn execute(card: &CardDefinition, case: &CrScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            let probed = case
                .probe
                .and_then(|index| world.get(index))
                .and_then(|card| state.registered_permanents.get(card))
                .copied();
            let characteristics = probed.and_then(|id| {
                state
                    .characteristics_for(&state.registered_sources(), id)
                    .ok()
            });
            snapshot(&state, error, characteristics.as_ref())
        }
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

    fn cube_card() -> CardDefinition {
        crate::generated::cosmic_cube::definition().clone()
    }

    fn rings_card() -> CardDefinition {
        crate::generated::rings_of_brighthearth::definition().clone()
    }

    fn cards() -> [CardDefinition; 2] {
        [cube_card(), rings_card()]
    }

    fn run_case(card: &CardDefinition, id: &str) -> ScenarioSnapshot {
        let scenario = generate_scenarios(card)
            .into_iter()
            .find(|scenario| scenario.id.ends_with(id))
            .unwrap_or_else(|| panic!("missing scenario {id}"));
        let ScenarioAction::CubeRings { case } = &scenario.action else {
            panic!("{id} is not a cube/rings scenario");
        };
        execute(card, case)
    }

    fn game_json(snapshot: &ScenarioSnapshot) -> serde_json::Value {
        serde_json::from_str(
            snapshot
                .search_game_json
                .as_ref()
                .expect("registered world"),
        )
        .unwrap()
    }

    fn zone_of(snapshot: &ScenarioSnapshot, name: &str) -> String {
        game_json(snapshot)[0]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry[1]["name"] == name)
            .unwrap_or_else(|| panic!("no card {name}"))[2]
            .to_string()
    }

    fn tokens(snapshot: &ScenarioSnapshot) -> usize {
        snapshot
            .events
            .iter()
            .filter(|event| matches!(event, Event::TokenCreated(..)))
            .count()
    }

    fn error(snapshot: &ScenarioSnapshot) -> Option<&str> {
        snapshot.activation_error.as_deref()
    }

    fn has_event(snapshot: &ScenarioSnapshot, predicate: impl Fn(&Event) -> bool) -> bool {
        snapshot.events.iter().any(predicate)
    }

    #[test]
    fn every_card_generates_only_this_family_and_passes() {
        for card in cards() {
            card.validate().unwrap();
            let scenarios = generate_scenarios(&card);
            let family = scenarios
                .iter()
                .filter(|scenario| matches!(scenario.action, ScenarioAction::CubeRings { .. }))
                .count();
            assert!(family > 20, "{}", card.name);
            let others: Vec<_> = scenarios
                .iter()
                .skip(1)
                .filter(|scenario| !matches!(scenario.action, ScenarioAction::CubeRings { .. }))
                .map(|scenario| scenario.id.clone())
                .collect();
            assert!(others.is_empty(), "{}: {others:?}", card.name);
            assert!(verify_scenarios(&card, &scenarios).is_empty());
            for scenario in &scenarios[1..] {
                let ScenarioAction::CubeRings { case } = &scenario.action else {
                    unreachable!();
                };
                let snapshot = execute(&card, case);
                assert!(
                    !snapshot
                        .activation_error
                        .as_deref()
                        .is_some_and(|error| error.starts_with("setup")),
                    "{}: {:?}",
                    scenario.id,
                    snapshot.activation_error
                );
            }
        }
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in cards() {
            let scenarios = generate_scenarios(&card);
            let mutations = mana_permanent_mutations(&card);
            assert!(mutations.len() >= 8, "{}", card.name);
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

    #[test]
    fn cosmic_cube_attack_trigger_casts_free_and_bottoms_the_rest() {
        let card = cube_card();
        let attack = run_case(&card, "attack-triggers-once");
        assert_eq!(error(&attack), None);
        assert_eq!(attack.stack_depth, 1);
        for id in ["no-attackers-no-trigger", "opponent-attack-no-trigger"] {
            let snapshot = run_case(&card, id);
            assert_eq!(error(&snapshot), None, "{id}");
            assert_eq!(snapshot.stack_depth, 0, "{id}");
        }
        // The opponent's Cube triggers for the opponent's attack.
        assert_eq!(
            run_case(&card, "opponents-cube-triggers-for-them").stack_depth,
            1
        );
        assert_eq!(
            error(&run_case(&card, "sick-creature-cannot-attack")),
            Some("InvalidAttack")
        );
        let cast = run_case(&card, "casts-four-drop-with-power-four");
        assert_eq!(error(&cast), None);
        assert_eq!(zone_of(&cast, "Four Drop"), "\"Battlefield\"");
        assert!(has_event(&cast, |event| matches!(
            event,
            Event::CastWithoutPayingManaCost(0, _, 4)
        )));
        assert!(has_event(&cast, |event| matches!(
            event,
            Event::CardsPutOnLibraryBottom(0, cards) if cards.len() == 5
        )));
        let on_stack = run_case(&card, "cast-spell-uses-the-stack");
        assert_eq!(on_stack.stack_depth, 1);
        assert_eq!(zone_of(&on_stack, "Two Drop"), "\"Stack\"");
        for id in [
            "mana-value-above-greatest-power-illegal",
            "greatest-power-is-not-a-sum",
            "power-read-on-resolution",
            "zero-power-rejects-two-drop",
            "seventh-card-not-looked-at",
            "land-cannot-be-cast",
            "bottom-must-be-exactly-the-rest",
        ] {
            let snapshot = run_case(&card, id);
            assert_eq!(error(&snapshot), Some("IllegalSelection"), "{id}");
            // Nothing changed: the trigger is still waiting.
            assert_eq!(snapshot.stack_depth, 1, "{id}");
        }
        assert_eq!(
            error(&run_case(&card, "power-on-resolution-allows-two-drop")),
            None
        );
        let zero = run_case(&card, "zero-power-casts-zero-drop");
        assert_eq!(error(&zero), None);
        assert_eq!(zone_of(&zero, "Zero Drop"), "\"Battlefield\"");
        let declined = run_case(&card, "may-decline-all-to-bottom");
        assert_eq!(error(&declined), None);
        assert!(has_event(&declined, |event| matches!(
            event,
            Event::FreeCastDeclined(0, 4)
        )));
        assert_eq!(
            error(&run_case(&card, "free-sorcery-fails-closed")),
            Some("UnsupportedCopyOrFreeCast")
        );
        assert_eq!(error(&run_case(&card, "short-library-looks-at-all")), None);
        for id in ["abilities-removed-no-trigger", "in-hand-no-trigger"] {
            assert_eq!(run_case(&card, id).stack_depth, 0, "{id}");
        }
    }

    #[test]
    fn cosmic_cube_ward_counters_unless_paid() {
        let card = cube_card();
        let triggered = run_case(&card, "ward-triggers-on-opponent-spell");
        assert_eq!(error(&triggered), None);
        assert_eq!(triggered.stack_depth, 2);
        let declined = run_case(&card, "ward-counters-when-declined");
        assert_eq!(error(&declined), None);
        assert_eq!(declined.stack_depth, 0);
        assert!(zone_of(&declined, "Shatter").contains("Graveyard"));
        assert!(declined.permanent_card_types.contains(&CardType::Artifact));
        let paid = run_case(&card, "ward-paid-spell-resolves");
        assert_eq!(error(&paid), None);
        assert!(zone_of(&paid, "Cosmic Cube").contains("Graveyard"));
        assert!(has_event(&paid, |event| matches!(
            event,
            Event::WardCostPaid(1)
        )));
        for id in ["ward-unpayable-counters", "ward-one-mana-is-not-enough"] {
            let snapshot = run_case(&card, id);
            assert_eq!(error(&snapshot), None, "{id}");
            assert!(has_event(&snapshot, |event| matches!(
                event,
                Event::CounteredByWard(0)
            )));
        }
        let ability = run_case(&card, "ward-counters-opponent-ability");
        assert_eq!(error(&ability), None);
        assert_eq!(ability.stack_depth, 0);
        assert!(ability.permanent_card_types.contains(&CardType::Artifact));
        let own = run_case(&card, "own-ability-no-ward");
        assert_eq!(error(&own), None);
        assert!(zone_of(&own, "Cosmic Cube").contains("Graveyard"));
        for id in ["ward-abilities-removed", "ward-other-target-no-trigger"] {
            assert_eq!(run_case(&card, id).stack_depth, 1, "{id}");
        }
    }

    #[test]
    fn rings_copies_activated_abilities() {
        let card = rings_card();
        assert_eq!(run_case(&card, "activation-triggers").stack_depth, 2);
        assert_eq!(run_case(&card, "mana-ability-no-trigger").stack_depth, 0);
        let copied = run_case(&card, "pay-copies-untargeted-ability");
        assert_eq!(error(&copied), None);
        assert_eq!(tokens(&copied), 2);
        assert!(copied.mana.iter().all(|(_, amount)| *amount == 0));
        let on_stack = run_case(&card, "copy-goes-on-the-stack");
        // The copy is not activated: no second Rings trigger.
        assert_eq!(on_stack.stack_depth, 2);
        let declined = run_case(&card, "decline-no-copy");
        assert_eq!(tokens(&declined), 1);
        assert_eq!(declined.mana, vec![(ColoredMana::Colorless, 2)]);
        for id in ["cannot-pay-no-copy", "one-mana-is-not-enough"] {
            let snapshot = run_case(&card, id);
            assert_eq!(error(&snapshot), None, "{id}");
            assert!(has_event(&snapshot, |event| matches!(
                event,
                Event::OptionalCostUnpayable(_)
            )));
        }
        let kept = run_case(&card, "copy-keeps-targets");
        assert_eq!(error(&kept), None);
        assert!(zone_of(&kept, "Opponent Elf").contains("Graveyard"));
        assert!(has_event(&kept, |event| matches!(
            event,
            Event::AbilityFizzled
        )));
        let retargeted = run_case(&card, "copy-new-target");
        assert_eq!(error(&retargeted), None);
        assert!(zone_of(&retargeted, "Opponent Elf").contains("Graveyard"));
        assert_eq!(zone_of(&retargeted, "Opponent Ogre"), "\"Battlefield\"");
        assert!(has_event(&retargeted, |event| matches!(
            event,
            Event::DamageDealt(_, 1)
        )));
        assert_eq!(
            error(&run_case(&card, "copy-new-target-must-be-legal")),
            Some("IllegalSelection")
        );
        assert_eq!(
            error(&run_case(&card, "untargeted-copy-takes-no-targets")),
            Some("WrongSelectionCount")
        );
        let sacrificed = run_case(&card, "copy-after-source-sacrificed");
        assert_eq!(error(&sacrificed), None);
        // Second Rings is in hand; the ability and its copy each drew.
        assert_eq!(sacrificed.hand_cards, 3);
        assert_eq!(
            run_case(&card, "opponent-activation-no-trigger").stack_depth,
            1
        );
        for id in ["abilities-removed-no-trigger", "in-hand-no-trigger"] {
            assert_eq!(run_case(&card, id).stack_depth, 1, "{id}");
        }
        let two = run_case(&card, "two-rings-two-copies");
        assert_eq!(error(&two), None);
        assert_eq!(tokens(&two), 3);
        for id in [
            "copy-onto-opponent-ward-fails-closed",
            "ward-and-rings-together-fail-closed",
        ] {
            assert_eq!(
                error(&run_case(&card, id)),
                Some("UnsupportedCopyOrFreeCast"),
                "{id}"
            );
        }
        let destroyed = run_case(&card, "copy-destroys-another-artifact");
        assert_eq!(error(&destroyed), None);
        assert!(zone_of(&destroyed, "Opponent Relic").contains("Graveyard"));
        assert!(zone_of(&destroyed, "Treasure Maker").contains("Graveyard"));
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let mut cube = cube_card();
        cube.abilities.swap(0, 1);
        assert!(generate_scenarios(&cube).len() <= 1);
        let mut rings = rings_card();
        rings.card_types.push(CardType::Creature);
        assert!(generate_scenarios(&rings).len() <= 1);
    }
}
