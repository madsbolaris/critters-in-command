//! Executed scenarios for the conditional and chosen-color mana sources, run in a registered
//! world (real card instances with definitions) through the engine's real activation, entry,
//! cast, payment, and counter paths:
//!
//! - Delighted Halfling (`ir::is_delighted_halfling_card`): `{T}: Add {C}`; `{T}: Add one mana
//!   of any color` that pays only for a legendary spell (colored symbols of its color or
//!   generic mana), never a nonlegendary spell or an activation cost, and a spell cast with it
//!   can't be countered (Counterspell does nothing); a summoning-sick Halfling can't tap; the
//!   mana empties at the end of the turn.
//! - Cavern of Souls (`ir::is_cavern_of_souls_card`): as it enters its controller chooses a
//!   creature type (required); `{T}: Add {C}`; `{T}: Add one mana of any color` that pays only
//!   for a creature spell of the chosen type, which then can't be countered.
//! - Nykthos, Shrine to Nyx (`ir::is_nykthos_card`): `{T}: Add {C}`; `{2}, {T}:` mana of the
//!   chosen color equal to its controller's devotion to it (their permanents' mana costs, not
//!   opponents' or cards in hand).
//! - Three Tree City (`ir::is_three_tree_city_card`): chooses a creature type as it enters;
//!   `{T}: Add {C}`; `{2}, {T}:` mana of the chosen color equal to the creatures its controller
//!   controls of that type (none: nothing, and no color is chosen).
//!
//! The whole shared game, every engine event, both players' pools (conditional mana
//! included), and the stack (with each spell's can't-be-countered flag) are snapshotted, so
//! each mutation is killed by executed behavior. Unsupported shapes fail closed: `generate`
//! returns `None`, which leaves only the definition scenario.

use super::*;
use crate::engine::ModeChoice;
use crate::ir::{Subtype, Supertype};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmZone {
    /// On the battlefield, not summoning sick.
    Battlefield,
    /// On the battlefield, summoning sick (it came under its controller's control this turn).
    BattlefieldSick,
    Hand,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Basic Forest (generated): "{T}: Add {G}."
    Forest,
    /// Counterspell (generated): {U}{U} "Counter target spell."
    Counterspell,
    /// Sungrass Prairie (generated): "{1}, {T}: Add {G}{W}." (an activation cost to pay).
    Prairie,
    /// "Legendary Bear": a legendary {1}{G} 2/2 Bear creature.
    LegendaryBear,
    /// "Green Bear": a nonlegendary {1}{G} 2/2 Bear creature.
    GreenBear,
    /// "Rabbit Scout": a {1}{G} 2/2 Rabbit creature.
    RabbitScout,
    /// "Elf Scout": a {1}{G} 2/2 Elf creature.
    ElfScout,
    /// "Rabbit Idol": a {1}{G} noncreature artifact (no creature type).
    GreenIdol,
    /// "Green Twins": a {G}{G} 2/2 Elf creature.
    GreenTwins,
    /// "Red Imp": a {R} 1/1 Imp creature.
    RedImp,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CmCard {
    pub role: CmRole,
    pub owner: usize,
    pub zone: CmZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CmStep {
    /// Add unrestricted mana to `player`'s pool.
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// `player` activates ability `ability` of world permanent `index`, choosing `choice`.
    Activate {
        index: usize,
        ability: usize,
        player: usize,
        choice: Option<ColoredMana>,
    },
    /// World card `index` enters from its owner's hand under its owner's control, answering
    /// an as-enters creature-type choice with `creature_type` (none queued if `None`).
    Put {
        index: usize,
        creature_type: Option<Subtype>,
    },
    /// `player` casts world permanent card `index` from their hand, paying from their pool.
    Cast { index: usize, player: usize },
    /// `player` casts Counterspell (world card `index`) for free, targeting the spell world
    /// card `target`.
    Counter {
        index: usize,
        player: usize,
        target: usize,
    },
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// End the turn.
    EndTurn,
}

#[derive(Clone, Debug)]
pub struct CmScenario {
    pub world: Vec<CmCard>,
    pub steps: Vec<CmStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Halfling,
    Cavern,
    Nykthos,
    ThreeTreeCity,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_conditional_mana_part(ability)
}

/// True if the card is one of this family's whole-card shapes.
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    crate::ir::is_conditional_mana_card(card)
}

fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_delighted_halfling_card(card) {
        return Some(Some(Shape::Halfling));
    }
    if crate::ir::is_cavern_of_souls_card(card) {
        return Some(Some(Shape::Cavern));
    }
    if crate::ir::is_nykthos_card(card) {
        return Some(Some(Shape::Nykthos));
    }
    if crate::ir::is_three_tree_city_card(card) {
        return Some(Some(Shape::ThreeTreeCity));
    }
    if card.abilities.iter().any(owns_ability) {
        return None;
    }
    Some(None)
}

fn creature(
    name: &str,
    cost: Vec<ManaSymbol>,
    legendary: bool,
    subtype: Subtype,
    power: i32,
) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: if legendary {
            vec![Supertype::Legendary]
        } else {
            vec![]
        },
        card_types: vec![CardType::Creature],
        subtypes: vec![subtype],
        power,
        toughness: power,
        abilities: vec![],
        other_face: None,
    }
}

fn role_definition(card: &CardDefinition, role: CmRole) -> CardDefinition {
    let bear = vec![ManaSymbol::Generic(1), ManaSymbol::Green];
    match role {
        CmRole::UnderTest => card.clone(),
        CmRole::Forest => crate::generated::forest::definition().clone(),
        CmRole::Counterspell => crate::generated::counterspell::definition().clone(),
        CmRole::Prairie => crate::generated::sungrass_prairie::definition().clone(),
        CmRole::LegendaryBear => creature(
            "Legendary Bear",
            bear,
            true,
            Subtype::Named("BEAR".into()),
            2,
        ),
        CmRole::GreenBear => creature("Green Bear", bear, false, Subtype::Named("BEAR".into()), 2),
        CmRole::RabbitScout => creature("Rabbit Scout", bear, false, Subtype::Rabbit, 2),
        CmRole::ElfScout => creature("Elf Scout", bear, false, Subtype::Named("ELF".into()), 2),
        CmRole::GreenIdol => CardDefinition {
            name: "Green Idol".into(),
            mana_cost: bear,
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![],
            other_face: None,
        },
        CmRole::GreenTwins => creature(
            "Green Twins",
            vec![ManaSymbol::Green, ManaSymbol::Green],
            false,
            Subtype::Named("ELF".into()),
            2,
        ),
        CmRole::RedImp => creature(
            "Red Imp",
            vec![ManaSymbol::Red],
            false,
            Subtype::Named("IMP".into()),
            1,
        ),
    }
}

type Case = (&'static str, CmScenario, Vec<&'static str>);

fn card(role: CmRole, owner: usize, zone: CmZone) -> CmCard {
    CmCard { role, owner, zone }
}

fn scenario(world: Vec<CmCard>, steps: Vec<CmStep>) -> CmScenario {
    CmScenario { world, steps }
}

fn tap(index: usize, ability: usize, choice: Option<ColoredMana>) -> CmStep {
    CmStep::Activate {
        index,
        ability,
        player: 0,
        choice,
    }
}

fn cast(index: usize) -> CmStep {
    CmStep::Cast { index, player: 0 }
}

/// Player 1 counters world spell `target` with Counterspell (world card `index`).
fn counter(index: usize, target: usize) -> CmStep {
    CmStep::Counter {
        index,
        player: 1,
        target,
    }
}

fn put(index: usize, creature_type: Option<Subtype>) -> CmStep {
    CmStep::Put {
        index,
        creature_type,
    }
}

const GREEN: Option<ColoredMana> = Some(ColoredMana::Green);

fn add(color: ColoredMana, amount: u8) -> CmStep {
    CmStep::AddMana {
        player: 0,
        color,
        amount,
    }
}

/// Delighted Halfling's cases. World: 0 Halfling (battlefield), 1 Forest (battlefield), 2
/// Legendary Bear, 3 Green Bear (A's hand), 4 Counterspell (B's hand), 5 Sungrass Prairie
/// (A's battlefield), plus a second, summoning-sick Halfling (6) where needed.
fn halfling_cases() -> Vec<Case> {
    use CmRole::*;
    use CmZone::{Battlefield, BattlefieldSick, Hand};
    let world = |sick: bool| {
        let mut world = vec![
            card(UnderTest, 0, Battlefield),
            card(Forest, 0, Battlefield),
            card(LegendaryBear, 0, Hand),
            card(GreenBear, 0, Hand),
            card(Counterspell, 1, Hand),
            card(Prairie, 0, Battlefield),
        ];
        if sick {
            world.push(card(UnderTest, 0, BattlefieldSick));
        }
        world
    };
    let forest = tap(1, 0, None);
    vec![
        (
            "tap-for-colorless",
            scenario(world(false), vec![tap(0, 0, None)]),
            vec!["ability.mana", "effect.mana-colorless", "cost.tap"],
        ),
        (
            "conditional-mana-in-pool",
            scenario(world(false), vec![tap(0, 1, Some(ColoredMana::Blue))]),
            vec!["ability.mana", "effect.conditional-any-color", "cost.tap"],
        ),
        (
            "colorless-choice-rejected",
            scenario(world(false), vec![tap(0, 1, Some(ColoredMana::Colorless))]),
            vec!["effect.conditional-any-color"],
        ),
        (
            "casts-legendary-spell",
            scenario(
                world(false),
                vec![
                    tap(0, 1, GREEN),
                    forest.clone(),
                    cast(2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["condition.legendary-spell", "effect.conditional-any-color"],
        ),
        (
            "pays-legendary-generic",
            scenario(
                world(false),
                vec![
                    tap(0, 1, Some(ColoredMana::Red)),
                    forest.clone(),
                    cast(2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["condition.legendary-spell", "payment.generic"],
        ),
        (
            "cannot-cast-nonlegendary",
            scenario(
                world(false),
                vec![tap(0, 1, GREEN), forest.clone(), cast(3)],
            ),
            vec!["condition.legendary-spell"],
        ),
        (
            "nonlegendary-leaves-it-unspent",
            scenario(
                world(false),
                vec![
                    tap(0, 1, GREEN),
                    forest.clone(),
                    add(ColoredMana::Colorless, 1),
                    cast(3),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["condition.legendary-spell"],
        ),
        (
            "legendary-spell-cant-be-countered",
            scenario(
                world(false),
                vec![
                    tap(0, 1, GREEN),
                    forest.clone(),
                    cast(2),
                    counter(4, 2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["rider.cant-be-countered"],
        ),
        (
            "colorless-paid-spell-is-countered",
            scenario(
                world(false),
                vec![
                    tap(0, 0, None),
                    forest.clone(),
                    cast(2),
                    counter(4, 2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["rider.cant-be-countered", "effect.mana-colorless"],
        ),
        (
            "cannot-pay-activation",
            scenario(world(false), vec![tap(0, 1, GREEN), tap(5, 0, None)]),
            vec!["condition.spell-only"],
        ),
        (
            "summoning-sick-cannot-tap",
            scenario(world(true), vec![tap(6, 1, GREEN)]),
            vec!["cost.tap", "summoning-sickness"],
        ),
        (
            "taps-once",
            scenario(world(false), vec![tap(0, 1, GREEN), tap(0, 0, None)]),
            vec!["cost.tap"],
        ),
        (
            "mana-empties-at-end-of-turn",
            scenario(world(false), vec![tap(0, 1, GREEN), CmStep::EndTurn]),
            vec!["mana.empties"],
        ),
    ]
}

/// Cavern of Souls' cases. World: 0 Cavern (A's hand), 1 Forest (battlefield), 2 Rabbit
/// Scout, 3 Elf Scout, 4 Green Idol (A's hand), 5 Counterspell (B's hand), 6 Sungrass Prairie
/// (A's battlefield).
fn cavern_cases() -> Vec<Case> {
    use CmRole::*;
    use CmZone::{Battlefield, Hand};
    let world = || {
        vec![
            card(UnderTest, 0, Hand),
            card(Forest, 0, Battlefield),
            card(RabbitScout, 0, Hand),
            card(ElfScout, 0, Hand),
            card(GreenIdol, 0, Hand),
            card(Counterspell, 1, Hand),
            card(Prairie, 0, Battlefield),
        ]
    };
    let enter = put(0, Some(Subtype::Rabbit));
    let forest = tap(1, 0, None);
    vec![
        (
            "enters-choosing-type",
            scenario(world(), vec![enter.clone()]),
            vec!["entry.choose-creature-type"],
        ),
        (
            "requires-type-choice",
            scenario(world(), vec![put(0, None)]),
            vec!["entry.choose-creature-type"],
        ),
        (
            "tap-for-colorless",
            scenario(world(), vec![enter.clone(), tap(0, 1, None)]),
            vec!["ability.mana", "effect.mana-colorless", "cost.tap"],
        ),
        (
            "casts-chosen-type",
            scenario(
                world(),
                vec![
                    enter.clone(),
                    tap(0, 2, GREEN),
                    forest.clone(),
                    cast(2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["condition.chosen-type", "effect.conditional-any-color"],
        ),
        (
            "pays-chosen-type-generic",
            scenario(
                world(),
                vec![
                    enter.clone(),
                    tap(0, 2, Some(ColoredMana::White)),
                    forest.clone(),
                    cast(2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["condition.chosen-type", "payment.generic"],
        ),
        (
            "cannot-cast-other-type",
            scenario(
                world(),
                vec![enter.clone(), tap(0, 2, GREEN), forest.clone(), cast(3)],
            ),
            vec!["condition.chosen-type"],
        ),
        (
            "elf-choice-casts-elf",
            scenario(
                world(),
                vec![
                    put(0, Some(Subtype::Named("ELF".into()))),
                    tap(0, 2, GREEN),
                    forest.clone(),
                    cast(3),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["condition.chosen-type", "entry.choose-creature-type"],
        ),
        (
            "cannot-cast-noncreature",
            scenario(
                world(),
                vec![enter.clone(), tap(0, 2, GREEN), forest.clone(), cast(4)],
            ),
            vec!["condition.creature-spell"],
        ),
        (
            "chosen-type-spell-cant-be-countered",
            scenario(
                world(),
                vec![
                    enter.clone(),
                    tap(0, 2, GREEN),
                    forest.clone(),
                    cast(2),
                    counter(5, 2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["rider.cant-be-countered"],
        ),
        (
            "colorless-paid-spell-is-countered",
            scenario(
                world(),
                vec![
                    enter.clone(),
                    tap(0, 1, None),
                    forest.clone(),
                    cast(2),
                    counter(5, 2),
                    CmStep::ResolveAll,
                ],
            ),
            vec!["rider.cant-be-countered", "effect.mana-colorless"],
        ),
        (
            "cannot-pay-activation",
            scenario(
                world(),
                vec![enter.clone(), tap(0, 2, GREEN), tap(6, 0, None)],
            ),
            vec!["condition.spell-only"],
        ),
        (
            "taps-once",
            scenario(world(), vec![enter, tap(0, 2, GREEN), tap(0, 1, None)]),
            vec!["cost.tap"],
        ),
    ]
}

/// Nykthos's cases. World: 0 Nykthos (battlefield), 1 Green Bear, 2 Green Twins, 3 Red Imp
/// (A's battlefield), 4 Green Twins (B's battlefield), 5 Green Twins (A's hand).
fn nykthos_cases() -> Vec<Case> {
    use CmRole::*;
    use CmZone::{Battlefield, Hand};
    let world = || {
        vec![
            card(UnderTest, 0, Battlefield),
            card(GreenBear, 0, Battlefield),
            card(GreenTwins, 0, Battlefield),
            card(RedImp, 0, Battlefield),
            card(GreenTwins, 1, Battlefield),
            card(GreenTwins, 0, Hand),
        ]
    };
    let two = add(ColoredMana::Colorless, 2);
    vec![
        (
            "tap-for-colorless",
            scenario(world(), vec![tap(0, 0, None)]),
            vec!["ability.mana", "effect.mana-colorless", "cost.tap"],
        ),
        (
            "devotion-to-green",
            scenario(world(), vec![two.clone(), tap(0, 1, GREEN)]),
            vec!["effect.devotion", "cost.mana", "cost.tap"],
        ),
        (
            "devotion-to-red",
            scenario(
                world(),
                vec![two.clone(), tap(0, 1, Some(ColoredMana::Red))],
            ),
            vec!["effect.devotion"],
        ),
        (
            "devotion-zero-adds-nothing",
            scenario(
                world(),
                vec![two.clone(), tap(0, 1, Some(ColoredMana::Blue))],
            ),
            vec!["effect.devotion"],
        ),
        (
            "green-mana-pays-the-two",
            scenario(world(), vec![add(ColoredMana::Green, 2), tap(0, 1, GREEN)]),
            vec!["effect.devotion", "cost.mana"],
        ),
        (
            "needs-two-mana",
            scenario(
                world(),
                vec![add(ColoredMana::Colorless, 1), tap(0, 1, GREEN)],
            ),
            vec!["cost.mana"],
        ),
        (
            "needs-a-color-choice",
            scenario(world(), vec![two.clone(), tap(0, 1, None)]),
            vec!["effect.devotion"],
        ),
        (
            "colorless-choice-rejected",
            scenario(
                world(),
                vec![two.clone(), tap(0, 1, Some(ColoredMana::Colorless))],
            ),
            vec!["effect.devotion"],
        ),
        (
            "taps-once",
            scenario(
                world(),
                vec![
                    add(ColoredMana::Colorless, 4),
                    tap(0, 1, GREEN),
                    tap(0, 1, GREEN),
                ],
            ),
            vec!["cost.tap"],
        ),
    ]
}

/// Three Tree City's cases. World: 0 Three Tree City (A's hand), 1 and 2 Rabbit Scout, 3 Elf
/// Scout (A's battlefield), 4 Rabbit Scout (B's battlefield), 5 Rabbit Scout (A's hand).
fn three_tree_city_cases() -> Vec<Case> {
    use CmRole::*;
    use CmZone::{Battlefield, Hand};
    let world = |rabbits: usize| {
        let mut world = vec![card(UnderTest, 0, Hand)];
        for index in 0..2 {
            world.push(if index < rabbits {
                card(RabbitScout, 0, Battlefield)
            } else {
                card(RabbitScout, 0, Hand)
            });
        }
        world.extend([
            card(ElfScout, 0, Battlefield),
            card(RabbitScout, 1, Battlefield),
            card(RabbitScout, 0, Hand),
        ]);
        world
    };
    let enter = put(0, Some(Subtype::Rabbit));
    let two = add(ColoredMana::Colorless, 2);
    vec![
        (
            "enters-choosing-type",
            scenario(world(2), vec![enter.clone()]),
            vec!["entry.choose-creature-type"],
        ),
        (
            "requires-type-choice",
            scenario(world(2), vec![put(0, None)]),
            vec!["entry.choose-creature-type"],
        ),
        (
            "tap-for-colorless",
            scenario(world(2), vec![enter.clone(), tap(0, 1, None)]),
            vec!["ability.mana", "effect.mana-colorless", "cost.tap"],
        ),
        (
            "counts-chosen-type",
            scenario(
                world(2),
                vec![
                    enter.clone(),
                    two.clone(),
                    tap(0, 2, Some(ColoredMana::White)),
                ],
            ),
            vec!["effect.count-chosen-type", "cost.mana", "cost.tap"],
        ),
        (
            "counts-one-rabbit",
            scenario(world(1), vec![enter.clone(), two.clone(), tap(0, 2, GREEN)]),
            vec!["effect.count-chosen-type"],
        ),
        (
            "elf-choice-counts-elves",
            scenario(
                world(2),
                vec![
                    put(0, Some(Subtype::Named("ELF".into()))),
                    two.clone(),
                    tap(0, 2, GREEN),
                ],
            ),
            vec!["effect.count-chosen-type", "entry.choose-creature-type"],
        ),
        (
            "none-adds-nothing",
            scenario(
                world(2),
                vec![
                    put(0, Some(Subtype::Named("GOBLIN".into()))),
                    two.clone(),
                    tap(0, 2, None),
                ],
            ),
            vec!["effect.count-chosen-type"],
        ),
        (
            "needs-two-mana",
            scenario(
                world(2),
                vec![
                    enter.clone(),
                    add(ColoredMana::Colorless, 1),
                    tap(0, 2, GREEN),
                ],
            ),
            vec!["cost.mana"],
        ),
        (
            "needs-a-color-choice",
            scenario(world(2), vec![enter.clone(), two.clone(), tap(0, 2, None)]),
            vec!["effect.count-chosen-type"],
        ),
        (
            "taps-once",
            scenario(
                world(2),
                vec![
                    enter,
                    add(ColoredMana::Colorless, 4),
                    tap(0, 2, GREEN),
                    tap(0, 2, GREEN),
                ],
            ),
            vec!["cost.tap"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Halfling => ("delighted-halfling", halfling_cases()),
        Shape::Cavern => ("cavern-of-souls", cavern_cases()),
        Shape::Nykthos => ("nykthos", nykthos_cases()),
        Shape::ThreeTreeCity => ("three-tree-city", three_tree_city_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::ConditionalMana { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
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

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 64;

fn object_id(state: &GameState, card: game::CardInstanceId) -> Result<ObjectId, EngineError> {
    if state.game.zone_of(card).map_err(EngineError::Game)? == game::Zone::Battlefield
        && let Some(id) = state.registered_permanents.get(&card)
    {
        return Ok(*id);
    }
    state.legacy_object_id(card)
}

fn step(
    state: &mut GameState,
    step: &CmStep,
    world: &[game::CardInstanceId],
    case: &CmScenario,
) -> Result<Option<EngineError>, EngineError> {
    Ok(match step {
        CmStep::AddMana {
            player,
            color,
            amount,
        } => add_mana(state, *player, *color, *amount).err(),
        CmStep::Activate {
            index,
            ability,
            player,
            choice,
        } => {
            let definition = state.effective_definition(world[*index])?;
            let id = object_id(state, world[*index])?;
            state
                .activate(&definition, *ability, *player, id, &[], &[], *choice)
                .err()
        }
        CmStep::Put {
            index,
            creature_type,
        } => {
            if let Some(creature_type) = creature_type {
                state.queue_creature_type_choice(creature_type.clone());
            }
            state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err()
        }
        CmStep::Cast { index, player } => state
            .cast_permanent_paying_mana(world[*index], *player)
            .err(),
        CmStep::Counter {
            index,
            player,
            target,
        } => {
            let target = state.legacy_object_id(world[*target])?;
            state
                .cast_spell_with_choice(
                    world[*index],
                    *player,
                    ModeChoice {
                        mode: 0,
                        targets: vec![target],
                    },
                )
                .err()
        }
        CmStep::ResolveAll => {
            for _ in 0..MAX_RESOLUTIONS {
                if state.stack.is_empty() {
                    return Ok(None);
                }
                if let Err(error) = state.resolve_top(None) {
                    return Ok(Some(error));
                }
            }
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "conditional-mana scenario exceeded its resolution bound".into(),
            )));
        }
        CmStep::EndTurn => {
            state.end_turn();
            None
        }
    })
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &CmScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            CmZone::Battlefield | CmZone::BattlefieldSick => game::Zone::Battlefield,
            CmZone::Hand => game::Zone::Hand(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        if zone == game::Zone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = entry.zone == CmZone::BattlefieldSick;
        }
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for entry in &case.steps {
        let error = step(state, entry, world, case)?;
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &CmScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(2);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            let mut result = snapshot(&state, error, None);
            let engine = serde_json::to_string(&(&state.players, &state.stack))
                .expect("engine state serializes");
            result.search_game_json = Some(format!(
                "{}\n{engine}",
                result.search_game_json.unwrap_or_default()
            ));
            result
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

    struct Played {
        state: GameState,
        error: Option<EngineError>,
        world: Vec<game::CardInstanceId>,
    }

    impl Played {
        fn zone(&self, index: usize) -> game::Zone {
            self.state.game.zone_of(self.world[index]).expect("zone")
        }

        fn pool(&self, player: usize) -> Vec<(ColoredMana, u8)> {
            self.state.players[player]
                .mana
                .iter()
                .map(|(color, amount)| (*color, *amount))
                .collect()
        }

        fn conditional(&self) -> Vec<ColoredMana> {
            self.state.players[0]
                .conditional_mana
                .iter()
                .map(|unit| unit.color)
                .collect()
        }

        fn countered(&self) -> bool {
            self.state
                .events
                .iter()
                .any(|event| matches!(event, Event::TargetSpellCountered(_)))
        }

        fn prevented(&self) -> bool {
            self.state
                .events
                .iter()
                .any(|event| matches!(event, Event::CounterPrevented(_)))
        }

        fn tapped(&self, index: usize) -> bool {
            self.state
                .game
                .object(self.world[index])
                .expect("object")
                .tapped
        }
    }

    fn play(card: &CardDefinition, id: &str) -> Played {
        let scenarios = generate_scenarios(card);
        let scenario = scenarios
            .iter()
            .find(|scenario| {
                scenario.id.ends_with(&format!("-{id}"))
                    && matches!(scenario.action, ScenarioAction::ConditionalMana { .. })
            })
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::ConditionalMana { case } = &scenario.action else {
            unreachable!()
        };
        let mut state = GameState::new(2);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    fn halfling() -> CardDefinition {
        crate::generated::delighted_halfling::definition().clone()
    }

    fn cavern() -> CardDefinition {
        crate::generated::cavern_of_souls::definition().clone()
    }

    fn nykthos() -> CardDefinition {
        crate::generated::nykthos_shrine_to_nyx::definition().clone()
    }

    fn city() -> CardDefinition {
        crate::generated::three_tree_city::definition().clone()
    }

    use ColoredMana::{Blue, Colorless, Green, Red, White};

    #[test]
    fn delighted_halfling_mana_casts_only_uncounterable_legendary_spells() {
        let card = halfling();
        let played = play(&card, "tap-for-colorless");
        assert_eq!(played.error, None);
        assert_eq!(played.pool(0), vec![(Colorless, 1)]);
        let played = play(&card, "conditional-mana-in-pool");
        assert_eq!(played.error, None);
        assert_eq!(played.pool(0), vec![]);
        assert_eq!(played.conditional(), vec![Blue]);
        assert_eq!(
            play(&card, "colorless-choice-rejected").error,
            Some(EngineError::InvalidManaChoice)
        );
        for id in ["casts-legendary-spell", "pays-legendary-generic"] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.zone(2), game::Zone::Battlefield, "{id}");
            assert_eq!(played.conditional(), vec![], "{id}");
            assert_eq!(played.pool(0), vec![], "{id}");
        }
        let played = play(&card, "cannot-cast-nonlegendary");
        assert_eq!(played.error, Some(EngineError::CannotPayMana));
        assert_eq!(played.zone(3), game::Zone::Hand(game::PlayerId::new(0)));
        let played = play(&card, "nonlegendary-leaves-it-unspent");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(3), game::Zone::Battlefield);
        assert_eq!(played.conditional(), vec![Green]);
        let played = play(&card, "legendary-spell-cant-be-countered");
        assert_eq!(played.error, None);
        assert!(played.prevented() && !played.countered());
        assert_eq!(played.zone(2), game::Zone::Battlefield);
        let played = play(&card, "colorless-paid-spell-is-countered");
        assert_eq!(played.error, None);
        assert!(played.countered() && !played.prevented());
        assert_eq!(
            played.zone(2),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
        let played = play(&card, "cannot-pay-activation");
        assert_eq!(played.error, Some(EngineError::CannotPayMana));
        assert!(!played.tapped(5));
        assert_eq!(
            play(&card, "summoning-sick-cannot-tap").error,
            Some(EngineError::IllegalSelection)
        );
        assert!(play(&card, "taps-once").error.is_some());
        let played = play(&card, "mana-empties-at-end-of-turn");
        assert_eq!(played.error, None);
        assert_eq!(played.conditional(), vec![]);
    }

    #[test]
    fn cavern_of_souls_mana_casts_only_uncounterable_creatures_of_the_chosen_type() {
        let card = cavern();
        let played = play(&card, "enters-choosing-type");
        assert_eq!(played.error, None);
        assert_eq!(
            played.state.chosen_creature_types.get(&played.world[0]),
            Some(&"RABBIT".to_owned())
        );
        assert_eq!(
            play(&card, "requires-type-choice").error,
            Some(EngineError::MissingCreatureTypeChoice)
        );
        assert_eq!(
            play(&card, "tap-for-colorless").pool(0),
            vec![(Colorless, 1)]
        );
        for (id, index) in [
            ("casts-chosen-type", 2),
            ("pays-chosen-type-generic", 2),
            ("elf-choice-casts-elf", 3),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.zone(index), game::Zone::Battlefield, "{id}");
            assert_eq!(played.conditional(), vec![], "{id}");
        }
        for id in ["cannot-cast-other-type", "cannot-cast-noncreature"] {
            assert_eq!(
                play(&card, id).error,
                Some(EngineError::CannotPayMana),
                "{id}"
            );
        }
        let played = play(&card, "chosen-type-spell-cant-be-countered");
        assert!(played.prevented() && !played.countered());
        assert_eq!(played.zone(2), game::Zone::Battlefield);
        let played = play(&card, "colorless-paid-spell-is-countered");
        assert!(played.countered() && !played.prevented());
        assert_eq!(
            play(&card, "cannot-pay-activation").error,
            Some(EngineError::CannotPayMana)
        );
        assert!(play(&card, "taps-once").error.is_some());
    }

    #[test]
    fn nykthos_adds_devotion_to_the_chosen_color() {
        let card = nykthos();
        assert_eq!(
            play(&card, "tap-for-colorless").pool(0),
            vec![(Colorless, 1)]
        );
        // Green Bear {1}{G} and Green Twins {G}{G}: three; B's Twins and the Twins in hand
        // don't count.
        for (id, pool) in [
            ("devotion-to-green", vec![(Green, 3)]),
            ("devotion-to-red", vec![(Red, 1)]),
            ("devotion-zero-adds-nothing", vec![]),
            ("green-mana-pays-the-two", vec![(Green, 3)]),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.pool(0), pool, "{id}");
            assert!(played.tapped(0), "{id}");
        }
        assert_eq!(
            play(&card, "needs-two-mana").error,
            Some(EngineError::CannotPayMana)
        );
        assert_eq!(
            play(&card, "needs-a-color-choice").error,
            Some(EngineError::MissingManaChoice)
        );
        assert_eq!(
            play(&card, "colorless-choice-rejected").error,
            Some(EngineError::InvalidManaChoice)
        );
        let played = play(&card, "taps-once");
        assert!(played.error.is_some());
        assert_eq!(played.pool(0), vec![(Green, 3), (Colorless, 2)]);
    }

    #[test]
    fn three_tree_city_adds_one_mana_per_creature_of_the_chosen_type() {
        let card = city();
        assert_eq!(play(&card, "enters-choosing-type").error, None);
        assert_eq!(
            play(&card, "requires-type-choice").error,
            Some(EngineError::MissingCreatureTypeChoice)
        );
        assert_eq!(
            play(&card, "tap-for-colorless").pool(0),
            vec![(Colorless, 1)]
        );
        for (id, pool) in [
            ("counts-chosen-type", vec![(White, 2)]),
            ("counts-one-rabbit", vec![(Green, 1)]),
            ("elf-choice-counts-elves", vec![(Green, 1)]),
            ("none-adds-nothing", vec![]),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.pool(0), pool, "{id}");
            assert!(played.tapped(0), "{id}");
        }
        assert_eq!(
            play(&card, "needs-two-mana").error,
            Some(EngineError::CannotPayMana)
        );
        assert_eq!(
            play(&card, "needs-a-color-choice").error,
            Some(EngineError::MissingManaChoice)
        );
        assert!(play(&card, "taps-once").error.is_some());
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in [halfling(), cavern(), nykthos(), city()] {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 8, "{}", card.name);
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
