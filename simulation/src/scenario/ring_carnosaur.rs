//! Executed scenarios for The One Ring and Trumpeting Carnosaur, each run in a registered
//! world (real card instances with definitions) through the engine's real paths:
//!
//! - The One Ring (`ir::is_the_one_ring_card`): indestructible; when it enters, if it was cast
//!   (it entered as its own resolving spell), its controller gains protection from everything
//!   until their next turn begins — damage to them is prevented (a painland's damage, an
//!   opponent's Reckless-style damage) and they can't be targeted (Jeska's Will's opponent
//!   target); life loss still happens. At the beginning of its controller's upkeep they lose 1
//!   life per burden counter on it (read on resolution). `{T}`: put a burden counter on it,
//!   then draw a card per burden counter on it. A source that left the battlefield before its
//!   per-counter ability resolved fails closed (last known information is not modeled).
//! - Trumpeting Carnosaur (`ir::is_trumpeting_carnosaur_card`): trample; when it enters,
//!   discover 5, resolved only with explicit answers (cast the discovered card free or put it
//!   into hand, and the random bottom order of the rest; plain resolution fails closed);
//!   `{2}{R}`, discard it from hand: 3 damage to target creature (a planeswalker target fails
//!   closed: loyalty is not modeled).
//!
//! Library cards register in world order, so the last `Library` card of a player is on top.
//! The whole shared game, every engine event, the stack, and life totals are snapshotted, so
//! each mutation is killed by executed behavior. Unsupported shapes fail closed: `generate`
//! returns `None`, which leaves only the definition scenario.

use super::*;
use crate::engine::{DiscoverChoice, JeskasWillChoice};
use crate::ir::{Supertype, TriggerEvent};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RcZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RcRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Basic Forest: "{T}: Add {G}."
    Forest,
    /// {1}{G} creature 2/2.
    Bear,
    /// {5}{G} creature 6/6 (mana value 6: never discovered by discover 5).
    Giant,
    /// {2}{G}{G}{G} creature 5/5 (mana value exactly 5).
    Wurm,
    /// {2} artifact (colorless, not a creature).
    Rock,
    /// {U} instant: "Draw a card."
    Instant,
    /// {2}{W} creature 2/4 with indestructible.
    Indestructible,
    /// Karplusan Forest (pinned XMage definition): `{T}: Add {C}`; `{T}: Add {R}` or `{G}`,
    /// and it deals 1 damage to you.
    Painland,
    /// Jeska's Will (pinned XMage definition).
    JeskasWill,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RcCard {
    pub role: RcRole,
    pub owner: usize,
    pub zone: RcZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RcStep {
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// Player casts world permanent `index` from hand, paying its whole cost.
    Cast { index: usize, player: usize },
    /// Put world card `index` onto the battlefield under its owner's control (not cast).
    Put(usize),
    /// Put `amount` burden counters on world permanent `index` (setup).
    Burden { index: usize, amount: u32 },
    /// The active player's upkeep begins: its triggers go on the stack.
    Upkeep,
    /// The active player's precombat main phase.
    Main,
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the top stack object, a Discover, with these answers (world indices).
    Discover {
        cast: Option<bool>,
        bottom: Vec<usize>,
    },
    /// Activate ability `ability` of world permanent `index` (controller's), with an
    /// optional mana choice.
    Activate {
        index: usize,
        ability: usize,
        mana: Option<ColoredMana>,
    },
    /// Activate ability `ability` of world card `index` from its owner's hand, targeting
    /// world permanents `targets` (possibly none, or more than one: the engine validates).
    ActivateFromHand {
        index: usize,
        ability: usize,
        targets: Vec<usize>,
    },
    /// Player casts world Jeska's Will `index` choosing its first mode against `opponent`.
    CastJeskas {
        index: usize,
        player: usize,
        opponent: usize,
    },
    /// Move world card `index` to exile.
    Exile(usize),
    /// Tap world permanent `index`.
    Tap(usize),
    /// Untap world permanent `index`.
    Untap(usize),
    /// End the turn (the next player becomes active, in their precombat main phase).
    EndTurn,
}

#[derive(Clone, Debug)]
pub struct RcScenario {
    pub players: usize,
    pub world: Vec<RcCard>,
    pub steps: Vec<RcStep>,
    /// World permanent whose characteristics are snapshotted.
    pub probe: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Ring,
    Carnosaur,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_ring_carnosaur_family_part(ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_the_one_ring_card(card) {
        return Some(Some(Shape::Ring));
    }
    if crate::ir::is_trumpeting_carnosaur_card(card) {
        return Some(Some(Shape::Carnosaur));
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

fn plain(kind: AbilityKind, cost: Cost, effects: Vec<Effect>) -> Ability {
    Ability {
        kind,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects,
    }
}

fn role_definition(card: &CardDefinition, role: RcRole) -> CardDefinition {
    use ManaSymbol::{Generic, Green, White};
    match role {
        RcRole::UnderTest => card.clone(),
        RcRole::Forest => {
            let mut forest = definition_of(
                "Forest",
                vec![CardType::Land],
                vec![],
                0,
                0,
                vec![plain(
                    AbilityKind::Mana,
                    Cost::TapSource,
                    vec![Effect::AddMana {
                        mana: ManaSymbol::Green,
                        amount: 1,
                    }],
                )],
            );
            forest.supertypes = vec![Supertype::Basic];
            forest.subtypes = vec![crate::ir::Subtype::Forest];
            forest
        }
        RcRole::Bear => definition_of(
            "Green Bear",
            vec![CardType::Creature],
            vec![Generic(1), Green],
            2,
            2,
            vec![],
        ),
        RcRole::Giant => definition_of(
            "Green Giant",
            vec![CardType::Creature],
            vec![Generic(5), Green],
            6,
            6,
            vec![],
        ),
        RcRole::Wurm => definition_of(
            "Green Wurm",
            vec![CardType::Creature],
            vec![Generic(2), Green, Green, Green],
            5,
            5,
            vec![],
        ),
        RcRole::Rock => definition_of(
            "Colorless Trinket",
            vec![CardType::Artifact],
            vec![Generic(2)],
            0,
            0,
            vec![],
        ),
        RcRole::Instant => definition_of(
            "Quick Study",
            vec![CardType::Instant],
            vec![ManaSymbol::Blue],
            0,
            0,
            vec![plain(
                AbilityKind::Spell,
                Cost::None,
                vec![Effect::DrawCards { amount: 1 }],
            )],
        ),
        RcRole::Indestructible => definition_of(
            "Stalwart Knight",
            vec![CardType::Creature],
            vec![Generic(2), White],
            2,
            4,
            vec![plain(
                AbilityKind::Static,
                Cost::None,
                vec![Effect::StaticSourceKeyword {
                    keyword: Keyword::Indestructible,
                }],
            )],
        ),
        RcRole::Painland => crate::generated::karplusan_forest::definition().clone(),
        RcRole::JeskasWill => crate::generated::jeskas_will::definition().clone(),
    }
}

fn card(role: RcRole, owner: usize, zone: RcZone) -> RcCard {
    RcCard { role, owner, zone }
}

type Case = (&'static str, RcScenario, Vec<&'static str>);

fn scenario(world: Vec<RcCard>, steps: Vec<RcStep>) -> RcScenario {
    RcScenario {
        players: 2,
        world,
        steps,
        probe: None,
    }
}

fn probed(mut case: RcScenario, probe: usize) -> RcScenario {
    case.probe = Some(probe);
    case
}

fn mana(color: ColoredMana, amount: u8) -> RcStep {
    RcStep::AddMana {
        player: 0,
        color,
        amount,
    }
}

fn cast(index: usize) -> RcStep {
    RcStep::Cast { index, player: 0 }
}

fn activate(index: usize, ability: usize) -> RcStep {
    RcStep::Activate {
        index,
        ability,
        mana: None,
    }
}

/// Activate The One Ring's `{T}` ability (ability 3; it uses the stack) and resolve it.
fn tap_ring() -> Vec<RcStep> {
    vec![activate(0, 3), RcStep::Resolve]
}

fn ring_cases() -> Vec<Case> {
    use ColoredMana::{Colorless, Red};
    use RcRole::*;
    use RcStep::*;
    use RcZone::*;
    let in_hand = || card(UnderTest, 0, Hand);
    let ring = || card(UnderTest, 0, Battlefield);
    let top = |role| card(role, 0, Library);
    let library = || vec![top(Forest), top(Bear), top(Rock), top(Forest)];
    let with = |mut world: Vec<RcCard>, extra: Vec<RcCard>| {
        world.extend(extra);
        world
    };
    // Cast the Ring from hand and resolve it: its ETB trigger goes on the stack.
    let cast_ring = || vec![mana(Colorless, 4), cast(0), Resolve];
    let cast_and_protect = || {
        let mut steps = cast_ring();
        steps.push(Resolve);
        steps
    };
    let then = |mut first: Vec<RcStep>, extra: Vec<RcStep>| {
        first.extend(extra);
        first
    };
    let painland = |owner| card(Painland, owner, Battlefield);
    vec![
        (
            "cast-ring-triggers-protection",
            scenario(with(vec![in_hand()], library()), cast_ring()),
            vec!["trigger.etb", "condition.cast", "stack"],
        ),
        (
            "cast-ring-gains-protection",
            scenario(with(vec![in_hand()], library()), cast_and_protect()),
            vec!["effect.protection-everything", "player.controller"],
        ),
        (
            "ring-costs-four",
            scenario(
                with(vec![in_hand()], library()),
                vec![mana(Colorless, 3), cast(0)],
            ),
            vec!["cost.mana"],
        ),
        (
            "put-ring-does-not-trigger",
            scenario(with(vec![in_hand()], library()), vec![Put(0)]),
            vec!["condition.cast", "condition.not-cast"],
        ),
        (
            "protection-prevents-painland-damage",
            scenario(
                with(vec![in_hand(), painland(0)], library()),
                then(
                    cast_and_protect(),
                    vec![RcStep::Activate {
                        index: 1,
                        ability: 1,
                        mana: Some(Red),
                    }],
                ),
            ),
            vec!["effect.protection-everything", "damage.prevented"],
        ),
        (
            "unprotected-painland-deals-damage",
            scenario(
                with(vec![ring(), painland(0)], library()),
                vec![RcStep::Activate {
                    index: 1,
                    ability: 1,
                    mana: Some(Red),
                }],
            ),
            vec!["damage.prevented", "condition.not-cast"],
        ),
        (
            "protection-prevents-targeting-by-opponent",
            scenario(
                with(
                    vec![in_hand(), card(JeskasWill, 1, Hand), card(Bear, 0, Hand)],
                    library(),
                ),
                then(
                    cast_and_protect(),
                    vec![CastJeskas {
                        index: 1,
                        player: 1,
                        opponent: 0,
                    }],
                ),
            ),
            vec!["effect.protection-everything", "targeting.prevented"],
        ),
        (
            "unprotected-player-can-be-targeted",
            scenario(
                with(
                    vec![ring(), card(JeskasWill, 1, Hand), card(Bear, 0, Hand)],
                    library(),
                ),
                vec![
                    CastJeskas {
                        index: 1,
                        player: 1,
                        opponent: 0,
                    },
                    Resolve,
                ],
            ),
            vec!["targeting.prevented", "condition.not-cast"],
        ),
        (
            "protection-lasts-through-opponents-turn",
            scenario(
                with(vec![in_hand(), painland(0)], library()),
                then(
                    cast_and_protect(),
                    vec![
                        EndTurn,
                        RcStep::Activate {
                            index: 1,
                            ability: 1,
                            mana: Some(Red),
                        },
                    ],
                ),
            ),
            vec!["duration.until-your-next-turn"],
        ),
        (
            "protection-ends-at-your-next-turn",
            scenario(
                with(vec![in_hand(), painland(0)], library()),
                then(
                    cast_and_protect(),
                    vec![
                        EndTurn,
                        EndTurn,
                        RcStep::Activate {
                            index: 1,
                            ability: 1,
                            mana: Some(Red),
                        },
                    ],
                ),
            ),
            vec!["duration.until-your-next-turn"],
        ),
        (
            "protection-does-not-stop-ring-life-loss",
            scenario(
                with(vec![in_hand()], library()),
                then(
                    cast_and_protect(),
                    vec![
                        Burden {
                            index: 0,
                            amount: 2,
                        },
                        Upkeep,
                        Resolve,
                    ],
                ),
            ),
            vec!["effect.lose-life", "rule.life-loss-not-damage"],
        ),
        (
            "protection-gained-even-if-ring-leaves",
            scenario(
                with(vec![in_hand()], library()),
                then(cast_ring(), vec![Exile(0), Resolve]),
            ),
            vec!["condition.cast", "fail-closed.last-known"],
        ),
        (
            "tap-adds-burden-and-draws-one",
            scenario(with(vec![ring()], library()), tap_ring()),
            vec!["effect.burden", "effect.draw-per-counter", "cost.tap"],
        ),
        (
            "second-tap-draws-two",
            scenario(
                with(vec![ring()], library()),
                [tap_ring(), vec![Untap(0)], tap_ring()].concat(),
            ),
            vec!["effect.burden", "effect.draw-per-counter"],
        ),
        (
            "existing-burden-draws-counters-plus-one",
            scenario(
                with(vec![ring()], library()),
                [
                    vec![Burden {
                        index: 0,
                        amount: 2,
                    }],
                    tap_ring(),
                ]
                .concat(),
            ),
            vec!["effect.draw-per-counter", "quantity.after-counter"],
        ),
        (
            "tapped-ring-cannot-activate",
            scenario(with(vec![ring()], library()), vec![Tap(0), activate(0, 3)]),
            vec!["cost.tap"],
        ),
        (
            "tap-ability-uses-the-stack",
            scenario(with(vec![ring()], library()), vec![activate(0, 3)]),
            vec!["ability.activated", "stack"],
        ),
        (
            "draw-with-short-library-attempts-empty-draw",
            scenario(
                vec![ring(), top(Forest)],
                [
                    vec![Burden {
                        index: 0,
                        amount: 1,
                    }],
                    tap_ring(),
                ]
                .concat(),
            ),
            vec!["effect.draw-per-counter", "quantity.library-size"],
        ),
        (
            "upkeep-with-no-burden-loses-nothing",
            scenario(with(vec![ring()], library()), vec![Upkeep, Resolve]),
            vec!["trigger.upkeep", "effect.lose-life"],
        ),
        (
            "upkeep-trigger-uses-stack",
            scenario(
                with(vec![ring()], library()),
                vec![
                    Burden {
                        index: 0,
                        amount: 3,
                    },
                    Upkeep,
                ],
            ),
            vec!["trigger.upkeep", "stack"],
        ),
        (
            "upkeep-loses-one-per-burden",
            scenario(
                with(vec![ring()], library()),
                vec![
                    Burden {
                        index: 0,
                        amount: 3,
                    },
                    Upkeep,
                    Resolve,
                ],
            ),
            vec!["trigger.upkeep", "effect.lose-life", "quantity.per-counter"],
        ),
        (
            "tapped-ring-still-costs-life",
            scenario(
                with(vec![ring()], library()),
                vec![
                    Burden {
                        index: 0,
                        amount: 2,
                    },
                    Tap(0),
                    Upkeep,
                    Resolve,
                ],
            ),
            vec!["condition.none", "effect.lose-life"],
        ),
        (
            "upkeep-counts-on-resolution",
            scenario(
                with(vec![ring()], library()),
                vec![
                    Burden {
                        index: 0,
                        amount: 1,
                    },
                    Upkeep,
                    Burden {
                        index: 0,
                        amount: 2,
                    },
                    Resolve,
                ],
            ),
            vec!["effect.lose-life", "quantity.on-resolution"],
        ),
        (
            "opponents-upkeep-does-not-trigger",
            scenario(
                with(vec![ring()], library()),
                vec![
                    Burden {
                        index: 0,
                        amount: 2,
                    },
                    EndTurn,
                    Upkeep,
                ],
            ),
            vec!["trigger.your-upkeep"],
        ),
        (
            "opponents-ring-costs-them-life",
            scenario(
                vec![card(UnderTest, 1, Battlefield), card(Forest, 1, Library)],
                vec![
                    Burden {
                        index: 0,
                        amount: 2,
                    },
                    EndTurn,
                    Upkeep,
                    Resolve,
                ],
            ),
            vec!["trigger.your-upkeep", "player.controller"],
        ),
        (
            "upkeep-after-ring-left-fails-closed",
            scenario(
                with(vec![ring()], library()),
                vec![
                    Burden {
                        index: 0,
                        amount: 2,
                    },
                    Upkeep,
                    Exile(0),
                    Resolve,
                ],
            ),
            vec!["fail-closed.last-known"],
        ),
        (
            "ring-in-hand-does-not-trigger",
            scenario(with(vec![in_hand()], library()), vec![Upkeep]),
            vec!["zone.battlefield"],
        ),
        (
            "ring-is-indestructible",
            probed(scenario(vec![ring()], vec![]), 0),
            vec!["keyword.indestructible"],
        ),
    ]
}

fn carnosaur_cases() -> Vec<Case> {
    use ColoredMana::{Colorless, Green, Red};
    use RcRole::*;
    use RcStep::*;
    use RcZone::*;
    let in_hand = || card(UnderTest, 0, Hand);
    let carnosaur = || card(UnderTest, 0, Battlefield);
    let top = |role| card(role, 0, Library);
    let with = |mut world: Vec<RcCard>, extra: Vec<RcCard>| {
        world.extend(extra);
        world
    };
    // Cast it from hand ({4}{R}{R}) and resolve the creature spell: the trigger waits.
    let cast_it = || vec![mana(Red, 2), mana(Colorless, 4), cast(0), Resolve];
    let then = |mut first: Vec<RcStep>, extra: Vec<RcStep>| {
        first.extend(extra);
        first
    };
    let discover = |cast: Option<bool>, bottom: Vec<usize>| Discover { cast, bottom };
    let shot = |target: usize| ActivateFromHand {
        index: 0,
        ability: 2,
        targets: vec![target],
    };
    let pay_shot = || vec![mana(Red, 1), mana(Colorless, 2)];
    vec![
        (
            "cast-triggers-discover",
            scenario(
                with(vec![in_hand()], vec![top(Forest), top(Bear)]),
                cast_it(),
            ),
            vec!["trigger.etb", "stack"],
        ),
        (
            "plain-resolution-fails-closed",
            scenario(
                with(vec![in_hand()], vec![top(Forest), top(Bear)]),
                then(cast_it(), vec![Resolve]),
            ),
            vec!["choice.random", "fail-closed.discover"],
        ),
        (
            "put-onto-battlefield-also-discovers",
            scenario(
                with(vec![in_hand()], vec![top(Forest), top(Bear)]),
                vec![Put(0)],
            ),
            vec!["trigger.etb", "condition.none"],
        ),
        (
            "tapped-carnosaur-still-discovers",
            scenario(
                with(vec![in_hand()], vec![top(Bear)]),
                then(cast_it(), vec![Tap(0), discover(Some(false), vec![])]),
            ),
            vec!["condition.none", "discover.hand"],
        ),
        (
            "discover-to-hand",
            scenario(
                with(vec![in_hand()], vec![top(Bear)]),
                then(cast_it(), vec![discover(Some(false), vec![])]),
            ),
            vec!["discover.hand", "discover.first-nonland"],
        ),
        (
            "discover-cast-free",
            scenario(
                with(vec![in_hand()], vec![top(Bear)]),
                then(cast_it(), vec![discover(Some(true), vec![]), Resolve]),
            ),
            vec!["discover.cast-free", "cost.free"],
        ),
        (
            "discover-skips-lands-to-bottom",
            scenario(
                with(
                    vec![in_hand()],
                    vec![top(Rock), top(Bear), top(Forest), top(Forest)],
                ),
                then(cast_it(), vec![discover(Some(false), vec![4, 3])]),
            ),
            vec![
                "discover.skip-land",
                "discover.bottom-random",
                "zone.library-bottom",
            ],
        ),
        (
            "discover-bottom-order-is-explicit",
            scenario(
                with(
                    vec![in_hand()],
                    vec![top(Rock), top(Bear), top(Forest), top(Forest)],
                ),
                then(cast_it(), vec![discover(Some(false), vec![3, 4])]),
            ),
            vec!["discover.bottom-random", "choice.random"],
        ),
        (
            "discover-wrong-bottom-set-fails-closed",
            scenario(
                with(
                    vec![in_hand()],
                    vec![top(Rock), top(Bear), top(Forest), top(Forest)],
                ),
                then(cast_it(), vec![discover(Some(false), vec![4])]),
            ),
            vec!["discover.bottom-random", "fail-closed.discover"],
        ),
        (
            "discover-skips-mana-value-six",
            scenario(
                with(vec![in_hand()], vec![top(Bear), top(Giant)]),
                then(cast_it(), vec![discover(Some(false), vec![])]),
            ),
            vec!["discover.mana-value", "quantity.five"],
        ),
        (
            "discover-takes-mana-value-five",
            scenario(
                with(vec![in_hand()], vec![top(Bear), top(Wurm)]),
                then(cast_it(), vec![discover(Some(false), vec![])]),
            ),
            vec!["discover.mana-value", "quantity.five"],
        ),
        (
            "discover-noncreature-artifact",
            scenario(
                with(vec![in_hand()], vec![top(Bear), top(Rock)]),
                then(cast_it(), vec![discover(Some(true), vec![]), Resolve]),
            ),
            vec!["discover.first-nonland", "discover.cast-free"],
        ),
        (
            "discover-instant-to-hand",
            scenario(
                with(vec![in_hand()], vec![top(Bear), top(Instant)]),
                then(cast_it(), vec![discover(Some(false), vec![])]),
            ),
            vec!["discover.hand", "discover.first-nonland"],
        ),
        (
            "discover-instant-free-cast-fails-closed",
            scenario(
                with(vec![in_hand()], vec![top(Bear), top(Instant)]),
                then(cast_it(), vec![discover(Some(true), vec![])]),
            ),
            vec!["discover.cast-free", "fail-closed.free-cast"],
        ),
        (
            "discover-missing-cast-answer-fails-closed",
            scenario(
                with(vec![in_hand()], vec![top(Bear)]),
                then(cast_it(), vec![discover(None, vec![])]),
            ),
            vec!["choice.random", "fail-closed.discover"],
        ),
        (
            "discover-only-lands-exiles-all-to-bottom",
            scenario(
                with(vec![in_hand()], vec![top(Forest), top(Forest)]),
                then(cast_it(), vec![discover(None, vec![1, 2])]),
            ),
            vec!["discover.none-found", "discover.bottom-random"],
        ),
        (
            "discover-cast-answer-without-card-fails-closed",
            scenario(
                with(vec![in_hand()], vec![top(Forest)]),
                then(cast_it(), vec![discover(Some(false), vec![])]),
            ),
            vec!["discover.none-found", "fail-closed.discover"],
        ),
        (
            "discover-empty-library",
            scenario(
                vec![in_hand()],
                then(cast_it(), vec![discover(None, vec![])]),
            ),
            vec!["discover.none-found", "quantity.library-size"],
        ),
        (
            "discover-is-controllers-library",
            scenario(
                vec![in_hand(), card(Bear, 1, Library), top(Forest), top(Rock)],
                then(cast_it(), vec![discover(Some(false), vec![])]),
            ),
            vec!["player.controller", "discover.first-nonland"],
        ),
        (
            "carnosaur-is-a-7-6-trampler",
            probed(scenario(vec![carnosaur()], vec![]), 0),
            vec!["pt", "keyword.trample"],
        ),
        (
            "costs-four-red-red",
            scenario(
                with(vec![in_hand()], vec![top(Bear)]),
                vec![mana(Red, 1), mana(Colorless, 5), cast(0)],
            ),
            vec!["cost.mana"],
        ),
        (
            "hand-ability-deals-three-to-creature",
            scenario(
                vec![in_hand(), card(Wurm, 1, Battlefield)],
                then(pay_shot(), vec![shot(1), Resolve]),
            ),
            vec!["effect.damage-target", "quantity.three", "zone.hand"],
        ),
        (
            "hand-ability-kills-three-toughness",
            scenario(
                vec![in_hand(), card(Bear, 1, Battlefield)],
                then(pay_shot(), vec![shot(1), Resolve]),
            ),
            vec!["effect.damage-target", "rule.lethal-damage"],
        ),
        (
            "hand-ability-discards-as-cost",
            scenario(
                vec![in_hand(), card(Bear, 1, Battlefield)],
                then(pay_shot(), vec![shot(1)]),
            ),
            vec!["cost.discard-source", "stack"],
        ),
        (
            "hand-ability-needs-red",
            scenario(
                vec![in_hand(), card(Bear, 1, Battlefield)],
                vec![mana(Green, 1), mana(Colorless, 2), shot(1)],
            ),
            vec!["cost.mana"],
        ),
        (
            "hand-ability-needs-three-mana",
            scenario(
                vec![in_hand(), card(Bear, 1, Battlefield)],
                vec![mana(Red, 1), mana(Colorless, 1), shot(1)],
            ),
            vec!["cost.mana"],
        ),
        (
            "hand-ability-not-from-battlefield",
            scenario(
                vec![carnosaur(), card(Bear, 1, Battlefield)],
                then(pay_shot(), vec![shot(1)]),
            ),
            vec!["zone.hand"],
        ),
        (
            "hand-ability-cannot-target-noncreature",
            scenario(
                vec![in_hand(), card(Rock, 1, Battlefield)],
                then(pay_shot(), vec![shot(1)]),
            ),
            vec!["target.creature-or-planeswalker"],
        ),
        (
            "hand-ability-requires-a-target",
            scenario(
                vec![in_hand(), card(Bear, 1, Battlefield)],
                then(
                    pay_shot(),
                    vec![ActivateFromHand {
                        index: 0,
                        ability: 2,
                        targets: vec![],
                    }],
                ),
            ),
            vec!["target.required"],
        ),
        (
            "hand-ability-has-exactly-one-target",
            scenario(
                vec![
                    in_hand(),
                    card(Bear, 1, Battlefield),
                    card(Wurm, 1, Battlefield),
                ],
                then(
                    pay_shot(),
                    vec![ActivateFromHand {
                        index: 0,
                        ability: 2,
                        targets: vec![1, 2],
                    }],
                ),
            ),
            vec!["target.count"],
        ),
        (
            "hand-ability-cannot-target-land",
            scenario(
                vec![in_hand(), card(Forest, 1, Battlefield)],
                then(pay_shot(), vec![shot(1)]),
            ),
            vec!["target.creature-or-planeswalker"],
        ),
        (
            "hand-ability-indestructible-survives",
            scenario(
                vec![in_hand(), card(Indestructible, 1, Battlefield)],
                then(pay_shot(), vec![shot(1), Resolve]),
            ),
            vec!["effect.damage-target", "keyword.indestructible"],
        ),
        (
            "hand-ability-can-target-own-creature",
            scenario(
                vec![in_hand(), card(Bear, 0, Battlefield)],
                then(pay_shot(), vec![shot(1), Resolve]),
            ),
            vec!["target.any-controller"],
        ),
        (
            "hand-ability-fizzles-if-target-gone",
            scenario(
                vec![in_hand(), card(Bear, 1, Battlefield)],
                then(pay_shot(), vec![shot(1), Exile(1), Resolve]),
            ),
            vec!["target.recheck"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::Ring => ("the-one-ring", ring_cases()),
        Shape::Carnosaur => ("trumpeting-carnosaur", carnosaur_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::RingCarnosaur { case },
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

fn set_step(
    state: &mut GameState,
    phase: game::Phase,
    step: game::Step,
) -> Result<(), EngineError> {
    state.game.turn.phase = phase;
    state.game.turn.step = step;
    state.sync_zone_counts()
}

fn activate_world(
    state: &mut GameState,
    card: game::CardInstanceId,
    ability_index: usize,
    mana_choice: Option<ColoredMana>,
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
        mana_choice,
    )
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &RcScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            RcZone::Battlefield => game::Zone::Battlefield,
            RcZone::Hand => game::Zone::Hand(player(entry.owner)),
            RcZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        if entry.zone == RcZone::Battlefield {
            state
                .game
                .object_mut(id)
                .map_err(EngineError::Game)?
                .summoning_sick = false;
        }
        world.push(id);
    }
    set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
    for step in &case.steps {
        let error = match step {
            RcStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            RcStep::Cast { index, player } => state
                .cast_permanent_paying_mana(world[*index], *player)
                .err(),
            RcStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            RcStep::Burden { index, amount } => {
                let object = state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?;
                let current = object
                    .counters
                    .entry(
                        crate::ir::CounterType::Burden
                            .game_counter_name()
                            .to_owned(),
                    )
                    .or_default();
                *current += *amount;
                state.sync_zone_counts()?;
                None
            }
            RcStep::Upkeep => {
                set_step(state, game::Phase::Beginning, game::Step::Upkeep)?;
                state.begin_step(TriggerEvent::Upkeep).err()
            }
            RcStep::Main => {
                set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
                None
            }
            RcStep::Resolve => state.resolve_top(None).err(),
            RcStep::Discover { cast, bottom } => state
                .resolve_top_with_discover_choice(DiscoverChoice {
                    cast: *cast,
                    bottom_order: bottom.iter().map(|index| world[*index]).collect(),
                })
                .err(),
            RcStep::Activate {
                index,
                ability,
                mana,
            } => activate_world(state, world[*index], *ability, *mana).err(),
            RcStep::ActivateFromHand {
                index,
                ability,
                targets,
            } => {
                let targets = targets
                    .iter()
                    .map(|target| state.legacy_object_id(world[*target]))
                    .collect::<Result<Vec<_>, _>>()?;
                state
                    .activate_from_hand(world[*index], *ability, case.world[*index].owner, &targets)
                    .err()
            }
            RcStep::CastJeskas {
                index,
                player,
                opponent,
            } => state
                .cast_jeskas_will(
                    world[*index],
                    *player,
                    JeskasWillChoice {
                        opponent: Some(*opponent),
                        exile: false,
                    },
                )
                .err(),
            RcStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            RcStep::Tap(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .tapped = true;
                state.sync_zone_counts()?;
                None
            }
            RcStep::Untap(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .tapped = false;
                state.sync_zone_counts()?;
                None
            }
            RcStep::EndTurn => {
                state.end_turn();
                set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
                None
            }
        };
        if error.is_some() {
            return Ok(error);
        }
    }
    Ok(None)
}

pub(super) fn execute(card: &CardDefinition, case: &RcScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            let characteristics = case
                .probe
                .and_then(|index| world.get(index).copied())
                .and_then(|card| state.registered_permanents.get(&card).copied())
                .and_then(|id| {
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

    fn ring() -> CardDefinition {
        crate::generated::the_one_ring::definition().clone()
    }

    fn carnosaur() -> CardDefinition {
        crate::generated::trumpeting_carnosaur::definition().clone()
    }

    fn case_of<'a>(scenarios: &'a [Scenario], family: &str, id: &str) -> &'a RcScenario {
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("{family}-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::RingCarnosaur { case } = &scenario.action else {
            panic!("{id} is not a ring/carnosaur scenario");
        };
        case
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

        fn life(&self, player: usize) -> i32 {
            self.state.players[player].life
        }

        fn burden(&self, index: usize) -> u32 {
            self.state
                .counters_on(self.world[index], crate::ir::CounterType::Burden)
                .unwrap()
        }
    }

    fn play(card: &CardDefinition, family: &str, id: &str) -> Played {
        let scenarios = generate_scenarios(card);
        let case = case_of(&scenarios, family, id);
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world).expect("setup");
        Played {
            state,
            error,
            world,
        }
    }

    fn gp(index: u32) -> game::PlayerId {
        game::PlayerId::new(index)
    }

    const RING: &str = "the-one-ring";
    const DINO: &str = "trumpeting-carnosaur";

    #[test]
    fn cast_ring_protects_its_controller_until_their_next_turn() {
        let card = ring();
        let played = play(&card, RING, "cast-ring-triggers-protection");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        let played = play(&card, RING, "cast-ring-gains-protection");
        assert_eq!(played.error, None);
        assert!(played.state.protected_players.contains(&0));
        assert!(!played.state.protected_players.contains(&1));
        let played = play(&card, RING, "put-ring-does-not-trigger");
        assert_eq!(played.error, None);
        assert!(played.state.stack.is_empty());
        assert!(played.state.protected_players.is_empty());
        let played = play(&card, RING, "ring-costs-four");
        assert_eq!(played.error, Some(EngineError::CannotPayMana));
        // Damage is prevented while protected, dealt otherwise.
        let played = play(&card, RING, "protection-prevents-painland-damage");
        assert_eq!(played.error, None);
        assert_eq!(played.life(0), 40);
        let played = play(&card, RING, "unprotected-painland-deals-damage");
        assert_eq!(played.error, None);
        assert_eq!(played.life(0), 39);
        let played = play(&card, RING, "protection-lasts-through-opponents-turn");
        assert_eq!(played.error, None);
        assert_eq!(played.life(0), 40);
        let played = play(&card, RING, "protection-ends-at-your-next-turn");
        assert_eq!(played.error, None);
        assert_eq!(played.life(0), 39);
        assert!(played.state.protected_players.is_empty());
        // Targeting.
        let played = play(&card, RING, "protection-prevents-targeting-by-opponent");
        assert_eq!(played.error, Some(EngineError::IllegalSelection));
        assert_eq!(played.zone(1), game::Zone::Hand(gp(1)));
        let played = play(&card, RING, "unprotected-player-can-be-targeted");
        assert_eq!(played.error, None);
        // Life loss is not damage.
        let played = play(&card, RING, "protection-does-not-stop-ring-life-loss");
        assert_eq!(played.error, None);
        assert_eq!(played.life(0), 38);
        // The protection trigger's "if you cast it" is rechecked from the Ring itself.
        let played = play(&card, RING, "protection-gained-even-if-ring-leaves");
        assert_eq!(
            played.error,
            Some(EngineError::UnsupportedSourceLastKnownInformation)
        );
    }

    #[test]
    fn ring_burden_draws_and_costs_life() {
        let card = ring();
        let played = play(&card, RING, "tap-adds-burden-and-draws-one");
        assert_eq!(played.error, None);
        assert_eq!(played.burden(0), 1);
        assert_eq!(played.state.game.cards_in(game::Zone::Hand(gp(0))).len(), 1);
        let played = play(&card, RING, "second-tap-draws-two");
        assert_eq!(played.error, None);
        assert_eq!(played.burden(0), 2);
        assert_eq!(played.state.game.cards_in(game::Zone::Hand(gp(0))).len(), 3);
        let played = play(&card, RING, "existing-burden-draws-counters-plus-one");
        assert_eq!(played.error, None);
        assert_eq!(played.state.game.cards_in(game::Zone::Hand(gp(0))).len(), 3);
        let played = play(&card, RING, "tapped-ring-cannot-activate");
        assert!(played.error.is_some());
        let played = play(&card, RING, "draw-with-short-library-attempts-empty-draw");
        assert_eq!(played.error, None);
        assert!(played.state.players[0].attempted_empty_draw);
        let played = play(&card, RING, "upkeep-with-no-burden-loses-nothing");
        assert_eq!(played.error, None);
        assert_eq!(played.life(0), 40);
        let played = play(&card, RING, "upkeep-loses-one-per-burden");
        assert_eq!(played.error, None);
        assert_eq!(played.life(0), 37);
        let played = play(&card, RING, "upkeep-counts-on-resolution");
        assert_eq!(played.life(0), 37);
        let played = play(&card, RING, "opponents-upkeep-does-not-trigger");
        assert!(played.state.stack.is_empty());
        let played = play(&card, RING, "opponents-ring-costs-them-life");
        assert_eq!(played.error, None);
        assert_eq!(played.life(1), 38);
        assert_eq!(played.life(0), 40);
        let played = play(&card, RING, "upkeep-after-ring-left-fails-closed");
        assert_eq!(
            played.error,
            Some(EngineError::UnsupportedSourceLastKnownInformation)
        );
    }

    #[test]
    fn carnosaur_discovers_with_explicit_answers() {
        let card = carnosaur();
        let played = play(&card, DINO, "cast-triggers-discover");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        let played = play(&card, DINO, "plain-resolution-fails-closed");
        assert_eq!(played.error, Some(EngineError::MissingRandomChoice));
        let played = play(&card, DINO, "put-onto-battlefield-also-discovers");
        assert_eq!(played.state.stack.len(), 1);
        let played = play(&card, DINO, "discover-to-hand");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(1), game::Zone::Hand(gp(0)));
        let played = play(&card, DINO, "discover-cast-free");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(1), game::Zone::Battlefield);
        assert!(
            played.state.players[0]
                .mana
                .values()
                .all(|amount| *amount == 0)
        );
        // Top is the last library card: Forest (4), Forest (3)... world [0, Rock 1, Bear 2,
        // Forest 3, Forest 4]: exiles 4, 3, then Bear 2; Rock stays.
        let played = play(&card, DINO, "discover-skips-lands-to-bottom");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(2), game::Zone::Hand(gp(0)));
        let library = played.state.game.cards_in(game::Zone::Library(gp(0)));
        assert_eq!(library.len(), 3);
        let played = play(&card, DINO, "discover-wrong-bottom-set-fails-closed");
        assert_eq!(played.error, Some(EngineError::InvalidDiscoverChoice));
        let played = play(&card, DINO, "discover-skips-mana-value-six");
        assert_eq!(played.zone(1), game::Zone::Hand(gp(0)));
        assert_eq!(played.zone(2), game::Zone::Library(gp(0)));
        let played = play(&card, DINO, "discover-takes-mana-value-five");
        assert_eq!(played.zone(2), game::Zone::Hand(gp(0)));
        let played = play(&card, DINO, "discover-instant-free-cast-fails-closed");
        assert_eq!(played.error, Some(EngineError::UnsupportedCopyOrFreeCast));
        let played = play(&card, DINO, "discover-missing-cast-answer-fails-closed");
        assert_eq!(played.error, Some(EngineError::MissingRandomChoice));
        let played = play(&card, DINO, "discover-only-lands-exiles-all-to-bottom");
        assert_eq!(played.error, None);
        let played = play(
            &card,
            DINO,
            "discover-cast-answer-without-card-fails-closed",
        );
        assert_eq!(played.error, Some(EngineError::InvalidDiscoverChoice));
        let played = play(&card, DINO, "discover-empty-library");
        assert_eq!(played.error, None);
        let played = play(&card, DINO, "discover-is-controllers-library");
        assert_eq!(played.zone(3), game::Zone::Hand(gp(0)));
        assert_eq!(played.zone(1), game::Zone::Library(gp(1)));
    }

    #[test]
    fn carnosaur_hand_ability_deals_three() {
        let card = carnosaur();
        let played = play(&card, DINO, "hand-ability-deals-three-to-creature");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(0), game::Zone::Graveyard(gp(0)));
        assert_eq!(played.zone(1), game::Zone::Battlefield);
        let played = play(&card, DINO, "hand-ability-kills-three-toughness");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(1), game::Zone::Graveyard(gp(1)));
        let played = play(&card, DINO, "hand-ability-discards-as-cost");
        assert_eq!(played.zone(0), game::Zone::Graveyard(gp(0)));
        assert_eq!(played.state.stack.len(), 1);
        for (id, zone) in [
            ("hand-ability-needs-red", game::Zone::Hand(gp(0))),
            ("hand-ability-needs-three-mana", game::Zone::Hand(gp(0))),
            ("hand-ability-not-from-battlefield", game::Zone::Battlefield),
            (
                "hand-ability-cannot-target-noncreature",
                game::Zone::Hand(gp(0)),
            ),
            ("hand-ability-cannot-target-land", game::Zone::Hand(gp(0))),
        ] {
            let played = play(&card, DINO, id);
            assert!(played.error.is_some(), "{id}");
            assert_eq!(played.zone(0), zone, "{id}");
            assert!(played.state.stack.is_empty(), "{id}");
        }
        let played = play(&card, DINO, "hand-ability-indestructible-survives");
        assert_eq!(played.zone(1), game::Zone::Battlefield);
    }

    #[test]
    fn every_mutation_is_killed() {
        for card in [ring(), carnosaur()] {
            let scenarios = generate_scenarios(&card);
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
