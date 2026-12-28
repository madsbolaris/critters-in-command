//! Executed scenarios for the X-cost and convoke shapes, run in a registered world (real card
//! instances with definitions) through the engine's real paying cast paths:
//!
//! - Farmer Cotton (`ir::is_x_cost_etb_tokens_card`): a `{X}{G}{W}` creature cast with
//!   `GameState::cast_permanent_paying_mana_with_x` (X announced, the whole cost paid from the
//!   pool); its "when this enters, create X 1/1 white Halfling creature tokens and X Food
//!   tokens" trigger reads the X it was cast with (0 when put onto the battlefield; kept when
//!   the source leaves before the trigger resolves), and the Food tokens' "{2}, {T}, Sacrifice
//!   this artifact: You gain 3 life." is activated and resolved.
//! - March of the Multitudes and Chord of Calling (`ir::is_convoke_x_spell_card`): instants
//!   cast with `GameState::cast_spell_paying_mana`, paying with mana and convoke taps (each
//!   untapped creature its caster controls pays {1} or one mana of one of its colors;
//!   summoning sickness doesn't matter). March's Soldier tokens' lifelink is exercised in
//!   combat (unblocked, blocked, and blocking); Chord's library search is answered with
//!   `GameState::resolve_top_with_library_or_graveyard_choice` (mana value X or less,
//!   creature cards only, the library shuffled).
//!
//! The whole shared game (every zone in order, objects, token definitions), every engine
//! event, life totals, the stack, and mana pools are snapshotted, so each mutation is killed by
//! executed behavior. Unsupported shapes fail closed: `generate` returns `None`, which leaves
//! only the definition scenario.

use super::*;
use crate::engine::{ConvokeTap, LibraryOrGraveyardChoice, ModeChoice};
use crate::ir::Color;

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XcZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XcRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// "Green Bear": a {1}{G} 2/2 green creature.
    GreenBear,
    /// "White Bear": a {1}{W} 2/2 white creature.
    WhiteBear,
    /// "Red Bear": a {1}{R} 2/2 red creature.
    RedBear,
    /// "Gray Golem": a {2} 2/2 colorless creature.
    Golem,
    /// "Green Elf": a {G} 1/1 green creature (mana value 1).
    Elf,
    /// "Green Giant": a {2}{G} 3/3 green creature (mana value 3).
    Giant,
    /// "Stone": a {1} noncreature artifact (mana value 1).
    Stone,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XcCard {
    pub role: XcRole,
    pub owner: usize,
    pub zone: XcZone,
    pub tapped: bool,
    /// Summoning sick (it came under its controller's control this turn).
    pub sick: bool,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XcStep {
    /// Add mana to player 0's pool.
    AddMana { color: ColoredMana, amount: u8 },
    /// Player 0 casts world card `index` announcing X, tapping these world creatures for
    /// convoke (each paying generic or the given color).
    Cast {
        index: usize,
        x: u8,
        convoke: Vec<(usize, Option<Color>)>,
    },
    /// World card `index` is put onto the battlefield under player 0's control (not cast).
    Put(usize),
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Resolve the top object answering a library search: the world card chosen (or none).
    ResolveSearch(Option<usize>),
    /// Resolve the top object answering a library-or-graveyard search with "don't search the
    /// library" (only a graveyard search would allow it).
    ResolveWithoutSearching,
    /// Move world card `index` to exile.
    Exile(usize),
    /// Player 0 activates the ability of their `n`th (zero-based, creation order) Food token.
    ActivateFood(usize),
    /// Player 0's `n`th token named "Soldier Token" deals unblocked combat damage to player 1.
    SoldierUnblocked(usize),
    /// Player 0's `n`th Soldier token attacks player 1 and is blocked by world creature `index`.
    SoldierBlocked { soldier: usize, blocker: usize },
    /// World creature `attacker` (player 1's, active) attacks player 0 and is blocked by player
    /// 0's `n`th Soldier token.
    SoldierBlocks { attacker: usize, soldier: usize },
    /// The given player becomes the active player.
    SetActive(usize),
    /// Pass the turn around the table back to player 0's precombat main phase (player 0's
    /// creatures are no longer summoning sick).
    NextOwnTurn,
    /// Player 0 declares world creature `index` as its only attacker.
    Attack(usize),
}

#[derive(Clone, Debug)]
pub struct XcScenario {
    pub players: usize,
    pub world: Vec<XcCard>,
    pub steps: Vec<XcStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    FarmerCotton,
    March,
    Chord,
    JackedRabbit,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_etb_x_tokens_trigger(ability)
        || crate::ir::is_convoke_ability(ability)
        || crate::ir::is_chord_of_calling_spell(ability)
}

/// True if the card is one of this family's whole-card shapes (so every one of its abilities
/// belongs to this family).
pub(super) fn owns_card(card: &CardDefinition) -> bool {
    crate::ir::is_x_cost_etb_tokens_card(card)
        || crate::ir::is_convoke_x_spell_card(card)
        || crate::ir::is_jacked_rabbit_card(card)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    // Springleaf Parade's X-token trigger belongs to `statics` with its mana grant.
    if crate::ir::is_springleaf_parade_card(card) {
        return Some(None);
    }
    // Clever Concealment's convoke belongs to `statics` with its phase-out spell.
    if crate::ir::is_clever_concealment_card(card) {
        return Some(None);
    }
    if crate::ir::is_x_cost_etb_tokens_card(card) {
        return Some(Some(Shape::FarmerCotton));
    }
    if crate::ir::is_jacked_rabbit_card(card) {
        return Some(Some(Shape::JackedRabbit));
    }
    if crate::ir::is_convoke_x_spell_card(card) {
        return Some(Some(
            if crate::ir::is_chord_of_calling_spell(&card.abilities[1]) {
                Shape::Chord
            } else {
                Shape::March
            },
        ));
    }
    if card.abilities.iter().any(owns_ability) {
        return None;
    }
    Some(None)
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

fn role_definition(card: &CardDefinition, role: XcRole) -> CardDefinition {
    use ManaSymbol::{Generic, Green, White};
    match role {
        XcRole::UnderTest => card.clone(),
        XcRole::GreenBear => creature("Green Bear", vec![Generic(1), Green], 2, 2),
        XcRole::WhiteBear => creature("White Bear", vec![Generic(1), White], 2, 2),
        XcRole::RedBear => creature("Red Bear", vec![Generic(1), ManaSymbol::Red], 2, 2),
        XcRole::Golem => creature("Gray Golem", vec![Generic(2)], 2, 2),
        XcRole::Elf => creature("Green Elf", vec![Green], 1, 1),
        XcRole::Giant => creature("Green Giant", vec![Generic(2), Green], 3, 3),
        XcRole::Stone => CardDefinition {
            card_types: vec![CardType::Artifact],
            power: 0,
            toughness: 0,
            ..creature("Stone", vec![Generic(1)], 0, 0)
        },
    }
}

type Case = (&'static str, XcScenario, Vec<&'static str>);

fn card(role: XcRole, owner: usize, zone: XcZone) -> XcCard {
    XcCard {
        role,
        owner,
        zone,
        tapped: false,
        sick: false,
    }
}

fn scenario(world: Vec<XcCard>, steps: Vec<XcStep>) -> XcScenario {
    XcScenario {
        players: 2,
        world,
        steps,
    }
}

fn mana(color: ColoredMana, amount: u8) -> XcStep {
    XcStep::AddMana { color, amount }
}

fn cast(x: u8) -> XcStep {
    XcStep::Cast {
        index: 0,
        x,
        convoke: vec![],
    }
}

fn convoke(x: u8, taps: Vec<(usize, Option<Color>)>) -> XcStep {
    XcStep::Cast {
        index: 0,
        x,
        convoke: taps,
    }
}

fn then(mut first: Vec<XcStep>, extra: Vec<XcStep>) -> Vec<XcStep> {
    first.extend(extra);
    first
}

fn farmer_cotton_cases() -> Vec<Case> {
    use ColoredMana::{Colorless, Green, White};
    use XcStep::*;
    let world = || vec![card(XcRole::UnderTest, 0, XcZone::Hand)];
    // {X}{G}{W} with X paid in colorless.
    let pay = |x: u8| {
        let mut steps = vec![mana(Green, 1), mana(White, 1)];
        if x > 0 {
            steps.push(mana(Colorless, x));
        }
        steps
    };
    let cast_resolved = |x: u8| then(pay(x), vec![cast(x), ResolveAll]);
    vec![
        (
            "x-zero-creates-nothing",
            scenario(world(), cast_resolved(0)),
            vec!["cost.x", "trigger.enters", "effect.create-x"],
        ),
        (
            "x-one-creates-one-of-each",
            scenario(world(), cast_resolved(1)),
            vec!["cost.x", "effect.create-x", "token.halfling", "token.food"],
        ),
        (
            "x-three-creates-three-of-each",
            scenario(world(), cast_resolved(3)),
            vec!["cost.x", "effect.create-x"],
        ),
        (
            "x-unpaid-fails",
            scenario(world(), then(pay(1), vec![cast(2)])),
            vec!["cost.x", "cost.mana"],
        ),
        (
            "colors-required",
            scenario(world(), vec![mana(Colorless, 4), cast(1)]),
            vec!["cost.mana"],
        ),
        (
            "extra-mana-remains",
            scenario(world(), then(pay(3), vec![cast(1), ResolveAll])),
            vec!["cost.x", "cost.mana"],
        ),
        (
            "trigger-uses-stack",
            scenario(world(), then(pay(2), vec![cast(2), Resolve])),
            vec!["trigger.enters", "ability.stack"],
        ),
        (
            "source-left-keeps-x",
            scenario(
                world(),
                then(pay(2), vec![cast(2), Resolve, Exile(0), Resolve]),
            ),
            vec!["effect.create-x", "x.last-known"],
        ),
        (
            "put-onto-battlefield-x-is-zero",
            scenario(world(), vec![Put(0), ResolveAll]),
            vec!["trigger.enters", "x.not-cast"],
        ),
        (
            "no-convoke",
            scenario(
                vec![
                    card(XcRole::UnderTest, 0, XcZone::Hand),
                    card(XcRole::GreenBear, 0, XcZone::Battlefield),
                ],
                then(pay(0), vec![convoke(1, vec![(1, None)])]),
            ),
            vec!["cost.convoke"],
        ),
        (
            "food-gains-three-life",
            scenario(
                world(),
                then(
                    cast_resolved(1),
                    vec![mana(Colorless, 2), ActivateFood(0), Resolve],
                ),
            ),
            vec!["token.food", "ability.food", "effect.gain-life"],
        ),
        (
            "food-uses-stack-and-is-sacrificed",
            scenario(
                world(),
                then(cast_resolved(2), vec![mana(Colorless, 2), ActivateFood(0)]),
            ),
            vec!["ability.food", "cost.sacrifice", "cost.tap"],
        ),
        (
            "food-needs-two-mana",
            scenario(
                world(),
                then(cast_resolved(1), vec![mana(Colorless, 1), ActivateFood(0)]),
            ),
            vec!["ability.food", "cost.mana"],
        ),
        (
            "two-foods-two-activations",
            scenario(
                world(),
                then(
                    cast_resolved(2),
                    vec![
                        mana(Colorless, 4),
                        ActivateFood(0),
                        Resolve,
                        ActivateFood(0),
                        Resolve,
                    ],
                ),
            ),
            vec!["ability.food", "effect.gain-life"],
        ),
    ]
}

/// Jacked Rabbit: 0 the card (A's hand), 1-3 Stones (A's library, for the Ravenous draw), 4
/// Green Bear (A's battlefield).
fn jacked_rabbit_cases() -> Vec<Case> {
    use ColoredMana::{Colorless, White};
    use XcStep::*;
    let world = || {
        vec![
            card(XcRole::UnderTest, 0, XcZone::Hand),
            card(XcRole::Stone, 0, XcZone::Library),
            card(XcRole::Stone, 0, XcZone::Library),
            card(XcRole::Stone, 0, XcZone::Library),
            card(XcRole::GreenBear, 0, XcZone::Battlefield),
        ]
    };
    // {X}{1}{W}: {W} plus X + 1 colorless.
    let pay = |x: u8| vec![mana(White, 1), mana(Colorless, x + 1)];
    let cast_resolved = |x: u8| then(pay(x), vec![cast(x), ResolveAll]);
    let attack = |x: u8| then(cast_resolved(x), vec![NextOwnTurn, Attack(0)]);
    vec![
        (
            "x-zero-no-counters",
            scenario(world(), cast_resolved(0)),
            vec!["cost.x", "ravenous.counters", "ravenous.no-draw"],
        ),
        (
            "x-three-three-counters",
            scenario(world(), cast_resolved(3)),
            vec!["cost.x", "ravenous.counters", "ravenous.no-draw"],
        ),
        (
            "x-four-no-draw",
            scenario(world(), cast_resolved(4)),
            vec!["ravenous.counters", "ravenous.threshold"],
        ),
        (
            "x-five-draws",
            scenario(world(), cast_resolved(5)),
            vec!["ravenous.counters", "ravenous.threshold", "effect.draw"],
        ),
        (
            "x-five-draw-uses-stack",
            scenario(world(), then(pay(5), vec![cast(5), Resolve])),
            vec!["ravenous.counters", "trigger.enters", "ability.stack"],
        ),
        (
            "x-five-draw-kept-when-source-leaves",
            scenario(
                world(),
                then(pay(5), vec![cast(5), Resolve, Exile(0), Resolve]),
            ),
            vec!["ravenous.threshold", "x.last-known"],
        ),
        (
            "put-onto-battlefield-x-is-zero",
            scenario(world(), vec![Put(0), ResolveAll]),
            vec!["ravenous.counters", "x.not-cast"],
        ),
        (
            "x-unpaid-fails",
            scenario(world(), then(pay(1), vec![cast(2)])),
            vec!["cost.x", "cost.mana"],
        ),
        (
            "attack-creates-tokens-equal-to-power",
            scenario(world(), then(attack(2), vec![ResolveAll])),
            vec![
                "trigger.attacks",
                "effect.tokens-equal-power",
                "token.rabbit",
            ],
        ),
        (
            "attack-x-zero-one-token",
            scenario(world(), then(attack(0), vec![ResolveAll])),
            vec!["trigger.attacks", "effect.tokens-equal-power"],
        ),
        (
            "attack-trigger-uses-stack",
            scenario(world(), attack(1)),
            vec!["trigger.attacks", "ability.stack"],
        ),
        (
            "attack-source-gone-fails-closed",
            scenario(world(), then(attack(1), vec![Exile(0), Resolve])),
            vec!["effect.tokens-equal-power", "source.last-known-unmodeled"],
        ),
        (
            "other-attacker-no-trigger",
            scenario(
                world(),
                then(cast_resolved(1), vec![NextOwnTurn, Attack(4)]),
            ),
            vec!["trigger.attacks", "source.this"],
        ),
        (
            "summoning-sick-cannot-attack",
            scenario(world(), then(cast_resolved(1), vec![Attack(0)])),
            vec!["combat.summoning-sickness"],
        ),
    ]
}

/// Battlefield creatures for the convoke cases: 1-3 Green Bears, 4 White Bear, 5 Gray Golem,
/// 6 a tapped Green Bear, 7 an opponent's Green Bear, 8 a summoning-sick Green Bear, 9 a
/// noncreature Stone, 10 Red Bear (world 0 is the card under test).
fn convoke_world() -> Vec<XcCard> {
    use XcRole::*;
    use XcZone::Battlefield;
    vec![
        card(UnderTest, 0, XcZone::Hand),
        card(GreenBear, 0, Battlefield),
        card(GreenBear, 0, Battlefield),
        card(GreenBear, 0, Battlefield),
        card(WhiteBear, 0, Battlefield),
        card(Golem, 0, Battlefield),
        XcCard {
            tapped: true,
            ..card(GreenBear, 0, Battlefield)
        },
        card(GreenBear, 1, Battlefield),
        XcCard {
            sick: true,
            ..card(GreenBear, 0, Battlefield)
        },
        card(Stone, 0, Battlefield),
        card(RedBear, 0, Battlefield),
    ]
}

/// Convoke cases shared by both convoke spells, for a cost of `{X}` plus `colored` (each a
/// colored symbol of the spell's cost, the first of color `first`), given a convoke-world
/// creature of that color (`matching`) and a colored one without it (`other`). `finish`
/// resolves the cast spell.
fn convoke_cases(
    colored: &[ColoredMana],
    first: Color,
    matching: usize,
    other: usize,
    finish: XcStep,
) -> Vec<Case> {
    use ColoredMana::Colorless;
    let pay_colored = |skip: usize| -> Vec<XcStep> {
        colored[skip..]
            .iter()
            .map(|color| mana(*color, 1))
            .collect()
    };
    let resolved = |cast: XcStep| -> Vec<XcStep> { vec![cast, finish.clone()] };
    vec![
        (
            "convoke-pays-colored",
            scenario(
                convoke_world(),
                then(
                    pay_colored(1),
                    resolved(convoke(0, vec![(matching, Some(first))])),
                ),
            ),
            vec!["cost.convoke", "convoke.colored"],
        ),
        (
            "convoke-pays-generic",
            scenario(
                convoke_world(),
                then(
                    pay_colored(0),
                    resolved(convoke(2, vec![(other, None), (5, None)])),
                ),
            ),
            vec!["cost.convoke", "convoke.generic"],
        ),
        (
            "convoke-and-mana-together",
            scenario(
                convoke_world(),
                then(
                    then(pay_colored(1), vec![mana(Colorless, 1)]),
                    resolved(convoke(2, vec![(matching, Some(first)), (5, None)])),
                ),
            ),
            vec!["cost.convoke", "cost.x"],
        ),
        (
            "convoke-wrong-color",
            scenario(
                convoke_world(),
                then(pay_colored(1), vec![convoke(0, vec![(other, Some(first))])]),
            ),
            vec!["cost.convoke", "convoke.colored"],
        ),
        (
            "convoke-color-not-in-cost",
            scenario(
                convoke_world(),
                then(
                    pay_colored(0),
                    vec![convoke(1, vec![(10, Some(Color::Red))])],
                ),
            ),
            vec!["cost.convoke", "convoke.colored"],
        ),
        (
            "convoke-colorless-cannot-pay-colored",
            scenario(
                convoke_world(),
                then(pay_colored(1), vec![convoke(0, vec![(5, Some(first))])]),
            ),
            vec!["cost.convoke", "convoke.colored"],
        ),
        (
            "convoke-overpays",
            scenario(
                convoke_world(),
                then(pay_colored(0), vec![convoke(0, vec![(5, None)])]),
            ),
            vec!["cost.convoke"],
        ),
        (
            "convoke-tapped-creature",
            scenario(
                convoke_world(),
                then(pay_colored(0), vec![convoke(1, vec![(6, None)])]),
            ),
            vec!["cost.convoke", "convoke.untapped"],
        ),
        (
            "convoke-opponents-creature",
            scenario(
                convoke_world(),
                then(pay_colored(0), vec![convoke(1, vec![(7, None)])]),
            ),
            vec!["cost.convoke", "convoke.controller"],
        ),
        (
            "convoke-summoning-sick-creature",
            scenario(
                convoke_world(),
                then(pay_colored(0), resolved(convoke(1, vec![(8, None)]))),
            ),
            vec!["cost.convoke", "convoke.summoning-sickness"],
        ),
        (
            "convoke-noncreature",
            scenario(
                convoke_world(),
                then(pay_colored(0), vec![convoke(1, vec![(9, None)])]),
            ),
            vec!["cost.convoke", "convoke.creature"],
        ),
        (
            "convoke-same-creature-twice",
            scenario(
                convoke_world(),
                then(pay_colored(0), vec![convoke(2, vec![(5, None), (5, None)])]),
            ),
            vec!["cost.convoke"],
        ),
        (
            "no-convoke-pays-only-mana",
            scenario(
                convoke_world(),
                then(
                    then(pay_colored(0), vec![mana(Colorless, 2)]),
                    resolved(cast(2)),
                ),
            ),
            vec!["cost.x", "cost.mana"],
        ),
        (
            "x-unpaid-fails",
            scenario(
                convoke_world(),
                then(
                    then(pay_colored(0), vec![mana(Colorless, 1)]),
                    vec![cast(2)],
                ),
            ),
            vec!["cost.x", "cost.mana"],
        ),
        (
            "colors-required",
            scenario(
                convoke_world(),
                then(pay_colored(1), vec![mana(Colorless, 1), cast(0)]),
            ),
            vec!["cost.mana"],
        ),
    ]
}

fn march_cases() -> Vec<Case> {
    use ColoredMana::{Colorless, Green, White};
    use XcStep::*;
    let world = || vec![card(XcRole::UnderTest, 0, XcZone::Hand)];
    // {X}{G}{W}{W} with X paid in colorless.
    let pay = |x: u8| {
        let mut steps = vec![mana(Green, 1), mana(White, 2)];
        if x > 0 {
            steps.push(mana(Colorless, x));
        }
        steps
    };
    let cast_resolved = |x: u8| then(pay(x), vec![cast(x), ResolveAll]);
    let mut cases = vec![
        (
            "x-zero-creates-nothing",
            scenario(world(), cast_resolved(0)),
            vec!["cost.x", "effect.create-x"],
        ),
        (
            "x-one-creates-one",
            scenario(world(), cast_resolved(1)),
            vec!["effect.create-x", "token.soldier"],
        ),
        (
            "x-three-creates-three",
            scenario(world(), cast_resolved(3)),
            vec!["effect.create-x"],
        ),
        (
            "on-the-stack",
            scenario(world(), then(pay(2), vec![cast(2)])),
            vec!["stack"],
        ),
        (
            "lifelink-unblocked",
            scenario(world(), then(cast_resolved(2), vec![SoldierUnblocked(1)])),
            vec!["keyword.lifelink", "combat.unblocked"],
        ),
        (
            "lifelink-blocked",
            scenario(
                vec![
                    card(XcRole::UnderTest, 0, XcZone::Hand),
                    card(XcRole::GreenBear, 1, XcZone::Battlefield),
                ],
                then(
                    cast_resolved(1),
                    vec![SoldierBlocked {
                        soldier: 0,
                        blocker: 1,
                    }],
                ),
            ),
            vec!["keyword.lifelink", "combat.blocked"],
        ),
        (
            "lifelink-blocking",
            scenario(
                vec![
                    card(XcRole::UnderTest, 0, XcZone::Hand),
                    card(XcRole::Elf, 1, XcZone::Battlefield),
                ],
                then(
                    cast_resolved(1),
                    vec![
                        SetActive(1),
                        SoldierBlocks {
                            attacker: 1,
                            soldier: 0,
                        },
                    ],
                ),
            ),
            vec!["keyword.lifelink", "combat.blocking"],
        ),
    ];
    // White is the first colored symbol paid by convoke (world 4: White Bear); Green Bear 1
    // is green.
    cases.extend(convoke_cases(
        &[White, White, Green],
        Color::White,
        4,
        1,
        ResolveAll,
    ));
    cases
}

fn chord_cases() -> Vec<Case> {
    use ColoredMana::{Colorless, Green};
    use XcStep::*;
    // World 0 the spell; library 1 Green Elf (MV 1), 2 Green Bear (MV 2), 3 Green Giant
    // (MV 3), 4 Stone (noncreature MV 1), 5 an opponent's Green Bear (their library).
    let world = || {
        vec![
            card(XcRole::UnderTest, 0, XcZone::Hand),
            card(XcRole::Elf, 0, XcZone::Library),
            card(XcRole::GreenBear, 0, XcZone::Library),
            card(XcRole::Giant, 0, XcZone::Library),
            card(XcRole::Stone, 0, XcZone::Library),
            card(XcRole::GreenBear, 1, XcZone::Library),
        ]
    };
    let pay = |x: u8| {
        let mut steps = vec![mana(Green, 3)];
        if x > 0 {
            steps.push(mana(Colorless, x));
        }
        steps
    };
    let search = |x: u8, pick: Option<usize>| then(pay(x), vec![cast(x), ResolveSearch(pick)]);
    let mut cases = vec![
        (
            "x-zero-finds-nothing",
            scenario(world(), search(0, None)),
            vec!["cost.x", "effect.search", "effect.shuffle"],
        ),
        (
            "x-two-finds-two",
            scenario(world(), search(2, Some(2))),
            vec![
                "effect.search",
                "effect.put-onto-battlefield",
                "filter.mana-value",
            ],
        ),
        (
            "x-two-finds-one",
            scenario(world(), search(2, Some(1))),
            vec!["effect.search", "filter.mana-value"],
        ),
        (
            "x-two-may-find-nothing",
            scenario(world(), search(2, None)),
            vec!["effect.search", "effect.shuffle"],
        ),
        (
            "x-two-cannot-find-three",
            scenario(world(), search(2, Some(3))),
            vec!["filter.mana-value"],
        ),
        (
            "x-three-finds-three",
            scenario(world(), search(3, Some(3))),
            vec!["filter.mana-value"],
        ),
        (
            "noncreature-not-found",
            scenario(world(), search(1, Some(4))),
            vec!["filter.creature"],
        ),
        (
            "opponents-library-not-searched",
            scenario(world(), search(2, Some(5))),
            vec!["filter.library-owner"],
        ),
        (
            "on-the-stack",
            scenario(world(), then(pay(1), vec![cast(1)])),
            vec!["stack"],
        ),
        (
            "library-is-always-searched",
            scenario(
                world(),
                then(pay(1), vec![cast(1), ResolveWithoutSearching]),
            ),
            vec!["effect.search", "effect.shuffle"],
        ),
        (
            "unanswered-search-fails-closed",
            scenario(world(), then(pay(1), vec![cast(1), Resolve])),
            vec!["effect.search"],
        ),
    ];
    // Green Bear 1 pays {G}; White Bear 4 is white.
    cases.extend(convoke_cases(
        &[Green, Green, Green],
        Color::Green,
        1,
        4,
        ResolveSearch(None),
    ));
    cases
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::FarmerCotton => ("x-etb-tokens", farmer_cotton_cases()),
        Shape::March => ("convoke-x-tokens", march_cases()),
        Shape::Chord => ("convoke-x-search", chord_cases()),
        Shape::JackedRabbit => ("jacked-rabbit", jacked_rabbit_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::XCost { case },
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

/// Player 0's `n`th battlefield token (creation order) named `name`.
fn token_named(
    state: &GameState,
    name: &str,
    n: usize,
) -> Result<(game::CardInstanceId, ObjectId), EngineError> {
    let card = state
        .token_definitions
        .iter()
        .filter(|(card, token)| {
            token.name == name
                && state.game.zone_of(**card) == Ok(game::Zone::Battlefield)
                && state
                    .game
                    .object(**card)
                    .is_ok_and(|object| object.controller == game::PlayerId::new(0))
        })
        .map(|(card, _)| *card)
        .nth(n)
        .ok_or(EngineError::UnknownPermanent)?;
    Ok((card, state.legacy_object_id(card)?))
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 32;

fn step(
    state: &mut GameState,
    step: &XcStep,
    world: &[game::CardInstanceId],
) -> Result<Option<EngineError>, EngineError> {
    Ok(match step {
        XcStep::AddMana { color, amount } => add_mana(state, *color, *amount).err(),
        XcStep::Cast { index, x, convoke } => {
            let card = world[*index];
            let taps = convoke
                .iter()
                .map(|(creature, color)| {
                    Ok(ConvokeTap {
                        creature: state.legacy_object_id(world[*creature])?,
                        color: *color,
                    })
                })
                .collect::<Result<Vec<_>, EngineError>>()?;
            let definition = state
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?;
            let spell = definition
                .card_types
                .iter()
                .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery));
            let x_cost = definition.mana_cost.contains(&ManaSymbol::X);
            if spell {
                state
                    .cast_spell_paying_mana(
                        card,
                        0,
                        ModeChoice {
                            mode: 0,
                            targets: vec![],
                        },
                        x_cost.then_some(*x),
                        &taps,
                    )
                    .err()
            } else {
                state
                    .cast_permanent_paying_mana_with_x(card, 0, *x, &taps)
                    .err()
            }
        }
        XcStep::Put(index) => state
            .enter_battlefield(world[*index], 0, game::EntryChoice::FirstLegal, false)
            .err(),
        XcStep::Resolve => state.resolve_top(None).err(),
        XcStep::ResolveAll => {
            for _ in 0..MAX_RESOLUTIONS {
                if state.stack.is_empty() {
                    return Ok(None);
                }
                if let Err(error) = state.resolve_top(None) {
                    return Ok(Some(error));
                }
            }
            return Err(EngineError::Game(game::GameError::InvariantViolation(
                "X-cost scenario exceeded its resolution bound".into(),
            )));
        }
        XcStep::ResolveSearch(pick) => state
            .resolve_top_with_library_or_graveyard_choice(LibraryOrGraveyardChoice {
                search_library: true,
                library_card: pick.map(|index| world[index]),
                graveyard_card: None,
            })
            .err(),
        XcStep::ResolveWithoutSearching => state
            .resolve_top_with_library_or_graveyard_choice(LibraryOrGraveyardChoice {
                search_library: false,
                library_card: None,
                graveyard_card: None,
            })
            .err(),
        XcStep::Exile(index) => {
            state
                .game
                .move_card(world[*index], game::Zone::Exile)
                .map_err(EngineError::Game)?;
            state.sync_zone_counts()?;
            None
        }
        XcStep::ActivateFood(n) => (|| {
            let (card, source) = token_named(state, "Food Token", *n)?;
            let definition = state
                .definitions
                .get(&card)
                .ok_or(EngineError::MissingDefinition)?
                .clone();
            state.activate(&definition, 0, 0, source, &[], &[], None)
        })()
        .err(),
        XcStep::SoldierUnblocked(n) => (|| {
            let (_, soldier) = token_named(state, "Soldier Token", *n)?;
            state.deal_unblocked_combat_damage(soldier, 1)
        })()
        .err(),
        XcStep::SoldierBlocked { soldier, blocker } => (|| {
            let (_, soldier) = token_named(state, "Soldier Token", *soldier)?;
            let blocker = state.legacy_object_id(world[*blocker])?;
            state.deal_blocked_combat_damage(soldier, 1, &[blocker])
        })()
        .err(),
        XcStep::SoldierBlocks { attacker, soldier } => (|| {
            let (_, soldier) = token_named(state, "Soldier Token", *soldier)?;
            let attacker = state.legacy_object_id(world[*attacker])?;
            state.deal_blocked_combat_damage(attacker, 0, &[soldier])
        })()
        .err(),
        XcStep::NextOwnTurn => {
            for _ in 0..state.players.len() {
                state.end_turn();
            }
            state.game.turn.phase = game::Phase::PrecombatMain;
            state.game.turn.step = game::Step::Main;
            state.sync_zone_counts()?;
            None
        }
        XcStep::Attack(index) => {
            let attacker = state.legacy_object_id(world[*index])?;
            state.game.turn.phase = game::Phase::Combat;
            state.game.turn.step = game::Step::DeclareAttackers;
            state.attackers_declared(&[attacker]).err()
        }
        XcStep::SetActive(player) => {
            state.active_player = *player;
            state.game.turn.active_player = game::PlayerId::new(*player as u32);
            None
        }
    })
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &XcScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            XcZone::Battlefield => game::Zone::Battlefield,
            XcZone::Hand => game::Zone::Hand(player(entry.owner)),
            XcZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        if entry.zone == XcZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = entry.sick;
            object.tapped = entry.tapped;
        }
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

pub(super) fn execute(card: &CardDefinition, case: &XcScenario) -> ScenarioSnapshot {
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
        world: Vec<game::CardInstanceId>,
    }

    impl Played {
        fn tokens(&self, name: &str) -> usize {
            self.state
                .token_definitions
                .iter()
                .filter(|(card, token)| {
                    token.name == name
                        && self.state.game.zone_of(**card) == Ok(game::Zone::Battlefield)
                })
                .count()
        }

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

    fn play(card: &CardDefinition, id: &str) -> Played {
        let scenarios = generate_scenarios(card);
        let scenario = scenarios
            .iter()
            .find(|scenario| {
                scenario.id.ends_with(&format!("-{id}"))
                    && matches!(scenario.action, ScenarioAction::XCost { .. })
            })
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::XCost { case } = &scenario.action else {
            unreachable!()
        };
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    fn cotton() -> CardDefinition {
        crate::generated::farmer_cotton::definition().clone()
    }

    fn chord() -> CardDefinition {
        crate::generated::chord_of_calling::definition().clone()
    }

    fn march() -> CardDefinition {
        crate::generated::march_of_the_multitudes::definition().clone()
    }

    #[test]
    fn farmer_cotton_creates_x_halflings_and_x_food() {
        let card = cotton();
        for (id, count) in [
            ("x-zero-creates-nothing", 0),
            ("x-one-creates-one-of-each", 1),
            ("x-three-creates-three-of-each", 3),
            ("source-left-keeps-x", 2),
            ("put-onto-battlefield-x-is-zero", 0),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Halfling Token"), count, "{id}");
            assert_eq!(played.tokens("Food Token"), count, "{id}");
            assert!(played.state.stack.is_empty(), "{id}");
        }
        let played = play(&card, "trigger-uses-stack");
        assert_eq!(played.state.stack.len(), 1);
        assert_eq!(played.state.stack[0].x_value, Some(2));
        assert_eq!(played.zone(0), game::Zone::Battlefield);
        assert_eq!(played.tokens("Halfling Token"), 0);
        assert_eq!(play(&card, "extra-mana-remains").pool(), 2);
    }

    #[test]
    fn farmer_cotton_costs_are_enforced() {
        let card = cotton();
        assert_eq!(
            play(&card, "x-unpaid-fails").error,
            Some(EngineError::CannotPayMana)
        );
        assert_eq!(
            play(&card, "colors-required").error,
            Some(EngineError::CannotPayMana)
        );
        assert_eq!(
            play(&card, "no-convoke").error,
            Some(EngineError::UnsupportedCost)
        );
    }

    #[test]
    fn food_gains_three_life_paying_its_costs() {
        let card = cotton();
        let played = play(&card, "food-gains-three-life");
        assert_eq!(played.error, None);
        assert_eq!(played.state.players[0].life, 43);
        assert_eq!(played.tokens("Food Token"), 0);
        assert_eq!(played.pool(), 0);
        let played = play(&card, "food-uses-stack-and-is-sacrificed");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        assert_eq!(played.tokens("Food Token"), 1);
        assert_eq!(played.state.players[0].life, 40);
        assert!(play(&card, "food-needs-two-mana").error.is_some());
        let played = play(&card, "two-foods-two-activations");
        assert_eq!(played.error, None);
        assert_eq!(played.state.players[0].life, 46);
    }

    #[test]
    fn chord_searches_for_a_creature_with_mana_value_at_most_x() {
        let card = chord();
        let played = play(&card, "x-two-finds-two");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(2), game::Zone::Battlefield);
        assert_eq!(
            played.zone(0),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
        assert_eq!(
            play(&card, "x-two-finds-one").zone(1),
            game::Zone::Battlefield
        );
        assert_eq!(
            play(&card, "x-three-finds-three").zone(3),
            game::Zone::Battlefield
        );
        for id in [
            "x-two-cannot-find-three",
            "noncreature-not-found",
            "opponents-library-not-searched",
        ] {
            assert_eq!(
                play(&card, id).error,
                Some(EngineError::IllegalSelection),
                "{id}"
            );
        }
        assert_eq!(
            play(&card, "unanswered-search-fails-closed").error,
            Some(EngineError::MissingSearchChoice)
        );
    }

    #[test]
    fn convoke_taps_creatures_to_pay() {
        for card in [chord(), march()] {
            let played = play(&card, "convoke-pays-colored");
            assert_eq!(played.error, None, "{}", card.name);
            assert_eq!(played.pool(), 0);
            let played = play(&card, "convoke-pays-generic");
            assert_eq!(played.error, None, "{}", card.name);
            assert!(played.tapped(5));
            let played = play(&card, "convoke-summoning-sick-creature");
            assert_eq!(played.error, None, "{}", card.name);
            assert!(played.tapped(8));
            for id in [
                "convoke-wrong-color",
                "convoke-color-not-in-cost",
                "convoke-colorless-cannot-pay-colored",
                "convoke-overpays",
                "convoke-tapped-creature",
                "convoke-opponents-creature",
                "convoke-noncreature",
            ] {
                let played = play(&card, id);
                assert_eq!(
                    played.error,
                    Some(EngineError::IllegalSelection),
                    "{} {id}",
                    card.name
                );
                assert!(!played.tapped(5), "{} {id}", card.name);
            }
            assert_eq!(
                play(&card, "convoke-same-creature-twice").error,
                Some(EngineError::DuplicateSelection)
            );
            assert_eq!(play(&card, "no-convoke-pays-only-mana").error, None);
        }
    }

    #[test]
    fn march_soldiers_have_lifelink() {
        let card = march();
        assert_eq!(
            play(&card, "x-three-creates-three").tokens("Soldier Token"),
            3
        );
        let played = play(&card, "lifelink-unblocked");
        assert_eq!(played.error, None);
        assert_eq!(played.state.players[0].life, 41);
        assert_eq!(played.state.players[1].life, 39);
        let played = play(&card, "lifelink-blocked");
        assert_eq!(played.error, None);
        assert_eq!(played.state.players[0].life, 41);
        assert_eq!(played.tokens("Soldier Token"), 0);
        let played = play(&card, "lifelink-blocking");
        assert_eq!(played.error, None);
        assert_eq!(played.state.players[0].life, 41);
    }

    fn rabbit() -> CardDefinition {
        crate::generated::jacked_rabbit::definition().clone()
    }

    #[test]
    fn jacked_rabbit_ravenous_and_attack_tokens() {
        let card = rabbit();
        card.validate().unwrap();
        let counters = |played: &Played| {
            played
                .state
                .game
                .object(played.world[0])
                .map(|object| object.counters.get("+1/+1").copied().unwrap_or(0))
                .unwrap_or(0)
        };
        let hand = |played: &Played| played.state.players[0].hand_cards;
        for (id, expected_counters, expected_hand) in [
            ("x-zero-no-counters", 0, 0),
            ("x-three-three-counters", 3, 0),
            ("x-four-no-draw", 4, 0),
            ("x-five-draws", 5, 1),
            ("put-onto-battlefield-x-is-zero", 0, 0),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(
                (counters(&played), hand(&played)),
                (expected_counters, expected_hand),
                "{id}"
            );
            assert_eq!(played.zone(0), game::Zone::Battlefield, "{id}");
        }
        let played = play(&card, "x-five-draw-uses-stack");
        assert_eq!((played.state.stack.len(), hand(&played)), (1, 0));
        let played = play(&card, "x-five-draw-kept-when-source-leaves");
        assert_eq!((played.error.clone(), hand(&played)), (None, 1));
        // Power 1 + X counters.
        for (id, tokens) in [
            ("attack-creates-tokens-equal-to-power", 3),
            ("attack-x-zero-one-token", 1),
            ("attack-trigger-uses-stack", 0),
            ("other-attacker-no-trigger", 0),
        ] {
            let played = play(&card, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.tokens("Rabbit Token"), tokens, "{id}");
        }
        assert_eq!(
            play(&card, "attack-trigger-uses-stack").state.stack.len(),
            1
        );
        assert_eq!(
            play(&card, "attack-source-gone-fails-closed").error,
            Some(EngineError::UnsupportedSourceLastKnownInformation)
        );
        assert_eq!(
            play(&card, "summoning-sick-cannot-attack").error,
            Some(EngineError::InvalidAttack)
        );
        assert!(play(&card, "x-unpaid-fails").error.is_some());
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in [cotton(), chord(), march(), rabbit()] {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 10, "{}", card.name);
            for mutation in mana_permanent_mutations(&card) {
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
