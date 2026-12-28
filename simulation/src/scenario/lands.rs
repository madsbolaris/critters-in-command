//! Executed scenarios for Command Beacon, Horizon of Progress, and Forsaken Monument, each run
//! in a registered world (real card instances with definitions) through the engine's real
//! paths:
//!
//! - Command Beacon (`ir::is_command_beacon_card`): `{T}: Add {C}` and `{T}, Sacrifice this:
//!   Put your commander into your hand from the command zone.` The activation goes on the stack
//!   with the sacrifice and tap already paid; on resolution the controller's single commander
//!   in the command zone moves to their hand (nothing if it is elsewhere or belongs to another
//!   player; two commanders fail closed).
//! - Horizon of Progress (`ir::is_horizon_of_progress_card`): `{T}, Pay 1 life: Add one mana of
//!   any type that a land you control could produce` (a mana ability over the other lands'
//!   current mana abilities, tapped or not, opponents' lands never; colorless counts only if
//!   some land makes it; with no producible type it fails closed), `{3}, {T}: You may put a land
//!   card from your hand onto the battlefield tapped`, and `{1}, {T}, Sacrifice this: Draw a
//!   card.`
//! - Forsaken Monument (`ir::is_forsaken_monument_card`): colorless creatures you control get
//!   +2/+2; whenever you tap a permanent for {C} (a mana ability with a {T} cost that produced
//!   colorless mana, once per activation) add an additional {C}; whenever you cast a colorless
//!   spell you gain 2 life.
//!
//! The whole shared game (zones in order, objects, players), every engine event, the stack, the
//! mana pool, and the probed permanent's characteristics are snapshotted, so each mutation is
//! killed by executed behavior. Unsupported shapes fail closed: `generate` returns `None`,
//! which leaves only the definition scenario.

use super::*;
use crate::ir::{Subtype, Supertype};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LdZone {
    Battlefield,
    Hand,
    Graveyard,
    Library,
    /// The owner's command zone (the card is registered as their commander).
    Command,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LdRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Basic Forest: "{T}: Add {G}."
    Forest,
    /// "{T}: Add {C}."
    Wastes,
    /// "{T}: Add one mana of any color."
    AnyColorLand,
    /// "{T}: Add one mana of any color in your commander's color identity."
    CommanderLand,
    /// "{T}: Add {R} or {G}."
    RedGreenLand,
    /// A land with no abilities.
    PlainLand,
    /// Yavimaya, Cradle of Growth (its generated definition): each land is a Forest.
    Yavimaya,
    /// {1} artifact, "{T}: Add one mana of any color."
    AnyColorRock,
    /// {1} artifact, "{T}: Add {C}{C}."
    SolRing,
    /// {1} artifact, "Sacrifice this: Add {C}." (no {T} cost)
    SacrificeForColorless,
    /// {2} artifact creature 2/2 (colorless).
    ColorlessCreature,
    /// {G} creature 2/2 (green).
    GreenCreature,
    /// {2} artifact (colorless, not a creature).
    ColorlessArtifact,
    /// Legendary {2}{G} creature 3/3 (a commander when it starts in the command zone).
    Commander,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LdCard {
    pub role: LdRole,
    pub owner: usize,
    pub zone: LdZone,
    pub tapped: bool,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LdStep {
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    SetLife {
        player: usize,
        life: i32,
    },
    SetCommanderColors {
        player: usize,
        colors: Vec<ColoredMana>,
    },
    /// Player activates ability `ability` (index into the effective definition) of world
    /// permanent `index`, choosing `choice` if the mana effect needs one.
    Activate {
        index: usize,
        ability: usize,
        player: usize,
        choice: Option<ColoredMana>,
    },
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Resolve the top object declining an optional put from the hand.
    ResolveDecline,
    /// Player casts world nonland permanent `index` from their hand, paying its whole cost.
    Cast {
        index: usize,
        player: usize,
    },
    /// Put world card `index` from its owner's hand onto the battlefield (not cast).
    Put(usize),
    Exile(usize),
    RemoveAbilities(usize),
    /// End the turn (the next player becomes active).
    EndTurn,
}

#[derive(Clone, Debug)]
pub struct LdScenario {
    pub world: Vec<LdCard>,
    /// Filler cards registered in player 0's library.
    pub library: usize,
    pub steps: Vec<LdStep>,
    /// The world permanent whose characteristics are snapshotted.
    pub probe: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    CommandBeacon,
    Horizon,
    Canopy,
    Pool,
    Prairie,
    Bastion,
    Monument,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_lands_family_part(ability)
        || crate::ir::is_sungrass_prairie_mana_ability(ability)
        || crate::ir::is_wooded_bastion_filter_ability(ability)
        || crate::ir::is_horizon_put_land_ability(ability)
        || crate::ir::is_horizon_draw_ability(ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if !card.abilities.iter().any(owns_ability) {
        return Some(None);
    }
    if crate::ir::is_command_beacon_card(card) {
        return Some(Some(Shape::CommandBeacon));
    }
    if crate::ir::is_horizon_of_progress_card(card) {
        return Some(Some(Shape::Horizon));
    }
    if crate::ir::is_horizon_canopy_card(card) {
        return Some(Some(Shape::Canopy));
    }
    if crate::ir::is_reflecting_pool_card(card) {
        return Some(Some(Shape::Pool));
    }
    if crate::ir::is_sungrass_prairie_card(card) {
        return Some(Some(Shape::Prairie));
    }
    if crate::ir::is_wooded_bastion_card(card) {
        return Some(Some(Shape::Bastion));
    }
    if crate::ir::is_forsaken_monument_card(card) {
        return Some(Some(Shape::Monument));
    }
    None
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

fn mana_ability(cost: Cost, effect: Effect) -> Ability {
    plain(AbilityKind::Mana, cost, vec![effect])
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

fn role_definition(card: &CardDefinition, role: LdRole) -> CardDefinition {
    let add = |mana, amount| Effect::AddMana { mana, amount };
    match role {
        LdRole::UnderTest => card.clone(),
        LdRole::Forest => {
            let mut forest = definition_of(
                "Forest",
                vec![CardType::Land],
                vec![],
                0,
                0,
                vec![mana_ability(Cost::TapSource, add(ManaSymbol::Green, 1))],
            );
            forest.supertypes = vec![Supertype::Basic];
            forest.subtypes = vec![Subtype::Forest];
            forest
        }
        LdRole::Wastes => definition_of(
            "Wastes",
            vec![CardType::Land],
            vec![],
            0,
            0,
            vec![mana_ability(Cost::TapSource, add(ManaSymbol::Colorless, 1))],
        ),
        LdRole::AnyColorLand => definition_of(
            "Rainbow Land",
            vec![CardType::Land],
            vec![],
            0,
            0,
            vec![mana_ability(
                Cost::TapSource,
                Effect::AddManaAnyColor { amount: 1 },
            )],
        ),
        LdRole::CommanderLand => definition_of(
            "Identity Land",
            vec![CardType::Land],
            vec![],
            0,
            0,
            vec![mana_ability(
                Cost::TapSource,
                Effect::AddManaCommanderIdentity { amount: 1 },
            )],
        ),
        LdRole::RedGreenLand => definition_of(
            "Gruul Land",
            vec![CardType::Land],
            vec![],
            0,
            0,
            vec![mana_ability(
                Cost::TapSource,
                Effect::AddManaChoice {
                    choices: vec![ManaSymbol::Red, ManaSymbol::Green],
                    amount: 1,
                },
            )],
        ),
        LdRole::PlainLand => {
            definition_of("Plain Land", vec![CardType::Land], vec![], 0, 0, vec![])
        }
        LdRole::Yavimaya => crate::generated::yavimaya_cradle_of_growth::definition().clone(),
        LdRole::AnyColorRock => definition_of(
            "Rainbow Rock",
            vec![CardType::Artifact],
            vec![ManaSymbol::Generic(1)],
            0,
            0,
            vec![mana_ability(
                Cost::TapSource,
                Effect::AddManaAnyColor { amount: 1 },
            )],
        ),
        LdRole::SolRing => definition_of(
            "Sol Ring Copy",
            vec![CardType::Artifact],
            vec![ManaSymbol::Generic(1)],
            0,
            0,
            vec![mana_ability(Cost::TapSource, add(ManaSymbol::Colorless, 2))],
        ),
        LdRole::SacrificeForColorless => definition_of(
            "Sacrifice Rock",
            vec![CardType::Artifact],
            vec![ManaSymbol::Generic(1)],
            0,
            0,
            vec![mana_ability(
                Cost::SacrificeSource,
                add(ManaSymbol::Colorless, 1),
            )],
        ),
        LdRole::ColorlessCreature => definition_of(
            "Colorless Golem",
            vec![CardType::Artifact, CardType::Creature],
            vec![ManaSymbol::Generic(2)],
            2,
            2,
            vec![],
        ),
        LdRole::GreenCreature => definition_of(
            "Green Bear",
            vec![CardType::Creature],
            vec![ManaSymbol::Green],
            2,
            2,
            vec![],
        ),
        LdRole::ColorlessArtifact => definition_of(
            "Colorless Trinket",
            vec![CardType::Artifact],
            vec![ManaSymbol::Generic(2)],
            0,
            0,
            vec![],
        ),
        LdRole::Commander => {
            let mut commander = definition_of(
                "Test Commander",
                vec![CardType::Creature],
                vec![ManaSymbol::Generic(2), ManaSymbol::Green],
                3,
                3,
                vec![],
            );
            commander.supertypes = vec![Supertype::Legendary];
            commander
        }
    }
}

fn card(role: LdRole, owner: usize, zone: LdZone) -> LdCard {
    LdCard {
        role,
        owner,
        zone,
        tapped: false,
    }
}

fn tapped(mut card: LdCard) -> LdCard {
    card.tapped = true;
    card
}

type Case = (&'static str, LdScenario, Vec<&'static str>);

fn scenario(world: Vec<LdCard>, steps: Vec<LdStep>) -> LdScenario {
    LdScenario {
        world,
        library: 0,
        steps,
        probe: None,
    }
}

fn probed(mut case: LdScenario, index: usize) -> LdScenario {
    case.probe = Some(index);
    case
}

fn mana(color: ColoredMana, amount: u8) -> LdStep {
    LdStep::AddMana {
        player: 0,
        color,
        amount,
    }
}

fn activate(index: usize, ability: usize) -> LdStep {
    LdStep::Activate {
        index,
        ability,
        player: 0,
        choice: None,
    }
}

fn activate_choosing(index: usize, ability: usize, choice: ColoredMana) -> LdStep {
    LdStep::Activate {
        index,
        ability,
        player: 0,
        choice: Some(choice),
    }
}

fn activate_as(index: usize, ability: usize, player: usize) -> LdStep {
    LdStep::Activate {
        index,
        ability,
        player,
        choice: None,
    }
}

fn beacon_cases() -> Vec<Case> {
    use LdRole::*;
    use LdStep::*;
    use LdZone::*;
    let beacon = || card(UnderTest, 0, Battlefield);
    let commander = |owner| card(Commander, owner, Command);
    vec![
        (
            "mana-ability-adds-colorless",
            scenario(vec![beacon()], vec![activate(0, 0)]),
            vec!["ability.mana", "effect.mana-colorless", "cost.tap"],
        ),
        (
            "activation-uses-stack",
            scenario(vec![beacon(), commander(0)], vec![activate(0, 1)]),
            vec!["ability.activated", "stack"],
        ),
        (
            "activation-pays-tap-and-sacrifice",
            scenario(vec![beacon(), commander(0)], vec![activate(0, 1)]),
            vec!["cost.tap", "cost.sacrifice"],
        ),
        (
            "returns-commander-to-hand",
            scenario(vec![beacon(), commander(0)], vec![activate(0, 1), Resolve]),
            vec!["effect.command-zone-to-hand", "zone.command", "zone.hand"],
        ),
        (
            "returns-commander-after-source-gone",
            scenario(vec![beacon(), commander(0)], vec![activate(0, 1), Resolve]),
            vec!["cost.sacrifice", "effect.command-zone-to-hand"],
        ),
        (
            "instant-speed-on-opponents-turn",
            scenario(
                vec![beacon(), commander(0)],
                vec![EndTurn, activate(0, 1), Resolve],
            ),
            vec!["timing.instant-speed", "effect.command-zone-to-hand"],
        ),
        (
            "commander-on-battlefield-stays",
            scenario(
                vec![beacon(), card(Commander, 0, Battlefield)],
                vec![activate(0, 1), Resolve],
            ),
            vec!["zone.command"],
        ),
        (
            "commander-in-hand-stays",
            scenario(
                vec![beacon(), card(Commander, 0, Hand)],
                vec![activate(0, 1), Resolve],
            ),
            vec!["zone.command"],
        ),
        (
            "no-commander-nothing-happens",
            scenario(vec![beacon()], vec![activate(0, 1), Resolve]),
            vec!["effect.command-zone-to-hand", "cost.sacrifice"],
        ),
        (
            "opponents-commander-not-returned",
            scenario(vec![beacon(), commander(1)], vec![activate(0, 1), Resolve]),
            vec!["filter.owner"],
        ),
        (
            "returns-only-own-commander",
            scenario(
                vec![beacon(), commander(1), commander(0)],
                vec![activate(0, 1), Resolve],
            ),
            vec!["filter.owner", "effect.command-zone-to-hand"],
        ),
        (
            "two-commanders-fail-closed",
            scenario(
                vec![beacon(), commander(0), commander(0)],
                vec![activate(0, 1), Resolve],
            ),
            vec!["effect.command-zone-to-hand", "choice.partner"],
        ),
        (
            "tapped-beacon-cannot-activate",
            scenario(vec![tapped(beacon()), commander(0)], vec![activate(0, 1)]),
            vec!["cost.tap"],
        ),
        (
            "tapped-beacon-cannot-make-mana",
            scenario(vec![tapped(beacon())], vec![activate(0, 0)]),
            vec!["cost.tap"],
        ),
        (
            "beacon-in-hand-cannot-activate",
            scenario(
                vec![card(UnderTest, 0, Hand), commander(0)],
                vec![activate(0, 1)],
            ),
            vec!["zone.battlefield"],
        ),
        (
            "opponent-cannot-activate",
            scenario(vec![beacon(), commander(0)], vec![activate_as(0, 1, 1)]),
            vec!["cost.controller"],
        ),
        (
            "abilities-removed-cannot-activate",
            scenario(
                vec![beacon(), commander(0)],
                vec![RemoveAbilities(0), activate(0, 1)],
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "mana-then-activation-needs-untap",
            scenario(
                vec![beacon(), commander(0)],
                vec![activate(0, 0), activate(0, 1)],
            ),
            vec!["cost.tap", "ability.mana"],
        ),
    ]
}

fn horizon_cases() -> Vec<Case> {
    use LdRole::*;
    use LdStep::*;
    use LdZone::*;
    let horizon = || card(UnderTest, 0, Battlefield);
    let mut cases: Vec<Case> = vec![
        (
            "single-type-is-automatic-green",
            scenario(
                vec![horizon(), card(Forest, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["effect.mana-land-types", "cost.pay-life", "cost.tap"],
        ),
        (
            "single-type-is-automatic-colorless",
            scenario(
                vec![horizon(), card(Wastes, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["effect.mana-land-types", "effect.mana-colorless"],
        ),
        (
            "mana-ability-pays-one-life-and-skips-stack",
            scenario(
                vec![horizon(), card(Forest, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["ability.mana", "cost.pay-life"],
        ),
        (
            "two-types-need-a-choice",
            scenario(
                vec![
                    horizon(),
                    card(Forest, 0, Battlefield),
                    card(Wastes, 0, Battlefield),
                ],
                vec![activate(0, 0)],
            ),
            vec!["effect.mana-choice"],
        ),
        (
            "two-types-choose-colorless",
            scenario(
                vec![
                    horizon(),
                    card(Forest, 0, Battlefield),
                    card(Wastes, 0, Battlefield),
                ],
                vec![activate_choosing(0, 0, ColoredMana::Colorless)],
            ),
            vec!["effect.mana-choice", "effect.mana-colorless"],
        ),
        (
            "two-types-choose-green",
            scenario(
                vec![
                    horizon(),
                    card(Forest, 0, Battlefield),
                    card(Wastes, 0, Battlefield),
                ],
                vec![activate_choosing(0, 0, ColoredMana::Green)],
            ),
            vec!["effect.mana-choice", "effect.mana-color"],
        ),
        (
            "unproducible-choice-rejected",
            scenario(
                vec![
                    horizon(),
                    card(Forest, 0, Battlefield),
                    card(Wastes, 0, Battlefield),
                ],
                vec![activate_choosing(0, 0, ColoredMana::Red)],
            ),
            vec!["effect.mana-choice"],
        ),
        (
            "any-color-land-offers-every-color",
            scenario(
                vec![horizon(), card(AnyColorLand, 0, Battlefield)],
                vec![activate_choosing(0, 0, ColoredMana::Blue)],
            ),
            vec!["effect.mana-land-types", "effect.mana-any-color"],
        ),
        (
            "any-color-land-does-not-offer-colorless",
            scenario(
                vec![horizon(), card(AnyColorLand, 0, Battlefield)],
                vec![activate_choosing(0, 0, ColoredMana::Colorless)],
            ),
            vec!["effect.mana-any-color", "effect.mana-colorless"],
        ),
        (
            "any-color-land-needs-a-choice",
            scenario(
                vec![horizon(), card(AnyColorLand, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["effect.mana-choice"],
        ),
        (
            "choice-land-types",
            scenario(
                vec![horizon(), card(RedGreenLand, 0, Battlefield)],
                vec![activate_choosing(0, 0, ColoredMana::Red)],
            ),
            vec!["effect.mana-land-types"],
        ),
        (
            "choice-land-excludes-other-colors",
            scenario(
                vec![horizon(), card(RedGreenLand, 0, Battlefield)],
                vec![activate_choosing(0, 0, ColoredMana::White)],
            ),
            vec!["effect.mana-land-types"],
        ),
        (
            "tapped-land-still-counts",
            scenario(
                vec![
                    horizon(),
                    card(Wastes, 0, Battlefield),
                    tapped(card(AnyColorLand, 0, Battlefield)),
                ],
                vec![activate_choosing(0, 0, ColoredMana::Red)],
            ),
            vec!["effect.mana-land-types"],
        ),
        (
            "opponents-land-not-counted",
            scenario(
                vec![horizon(), card(Forest, 1, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["filter.controller"],
        ),
        (
            "opponents-land-adds-nothing-beside-own",
            scenario(
                vec![
                    horizon(),
                    card(Wastes, 0, Battlefield),
                    card(AnyColorLand, 1, Battlefield),
                ],
                vec![activate_choosing(0, 0, ColoredMana::Red)],
            ),
            vec!["filter.controller", "effect.mana-choice"],
        ),
        (
            "no-other-land-fails-closed",
            scenario(vec![horizon()], vec![activate(0, 0)]),
            vec!["effect.mana-land-types", "filter.source-excluded"],
        ),
        (
            "nonland-mana-source-not-counted",
            scenario(
                vec![
                    horizon(),
                    card(Wastes, 0, Battlefield),
                    card(AnyColorRock, 0, Battlefield),
                ],
                vec![activate_choosing(0, 0, ColoredMana::Red)],
            ),
            vec!["filter.land"],
        ),
        (
            "land-without-mana-ability-adds-no-type",
            scenario(
                vec![
                    horizon(),
                    card(Wastes, 0, Battlefield),
                    card(PlainLand, 0, Battlefield),
                ],
                vec![activate(0, 0)],
            ),
            vec!["effect.mana-land-types"],
        ),
        (
            "land-in-hand-not-counted",
            scenario(
                vec![
                    horizon(),
                    card(Wastes, 0, Battlefield),
                    card(AnyColorLand, 0, Hand),
                ],
                vec![activate_choosing(0, 0, ColoredMana::Red)],
            ),
            vec!["zone.battlefield"],
        ),
        (
            "commander-identity-land-types",
            scenario(
                vec![horizon(), card(CommanderLand, 0, Battlefield)],
                vec![
                    SetCommanderColors {
                        player: 0,
                        colors: vec![ColoredMana::Red, ColoredMana::Green],
                    },
                    activate_choosing(0, 0, ColoredMana::Red),
                ],
            ),
            vec!["effect.mana-land-types", "effect.mana-commander-identity"],
        ),
        (
            "commander-identity-excludes-other-colors",
            scenario(
                vec![horizon(), card(CommanderLand, 0, Battlefield)],
                vec![
                    SetCommanderColors {
                        player: 0,
                        colors: vec![ColoredMana::Red, ColoredMana::Green],
                    },
                    activate_choosing(0, 0, ColoredMana::Blue),
                ],
            ),
            vec!["effect.mana-commander-identity"],
        ),
        (
            "yavimaya-makes-every-land-a-forest",
            scenario(
                vec![horizon(), card(Yavimaya, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["effect.mana-land-types", "effect.continuous"],
        ),
        (
            "yavimaya-forest-without-mana-ability",
            scenario(
                vec![
                    horizon(),
                    card(PlainLand, 0, Battlefield),
                    card(Yavimaya, 0, Battlefield),
                ],
                vec![activate(0, 0)],
            ),
            vec!["effect.mana-land-types", "effect.continuous"],
        ),
        (
            "land-without-abilities-not-counted",
            scenario(
                vec![
                    horizon(),
                    card(Wastes, 0, Battlefield),
                    card(AnyColorLand, 0, Battlefield),
                ],
                vec![
                    RemoveAbilities(2),
                    activate_choosing(0, 0, ColoredMana::Red),
                ],
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "other-land-left-battlefield-not-counted",
            scenario(
                vec![
                    horizon(),
                    card(Wastes, 0, Battlefield),
                    card(AnyColorLand, 0, Battlefield),
                ],
                vec![Exile(2), activate_choosing(0, 0, ColoredMana::Red)],
            ),
            vec!["zone.battlefield"],
        ),
        (
            "second-horizon-fails-closed",
            scenario(
                vec![horizon(), horizon(), card(Forest, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["filter.source-excluded", "choice.unmodeled"],
        ),
        (
            "tapped-horizon-cannot-make-mana",
            scenario(
                vec![tapped(horizon()), card(Forest, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["cost.tap"],
        ),
        (
            "cannot-pay-life-at-zero",
            scenario(
                vec![horizon(), card(Forest, 0, Battlefield)],
                vec![SetLife { player: 0, life: 0 }, activate(0, 0)],
            ),
            vec!["cost.pay-life"],
        ),
        (
            "pays-last-life-point",
            scenario(
                vec![horizon(), card(Forest, 0, Battlefield)],
                vec![SetLife { player: 0, life: 1 }, activate(0, 0)],
            ),
            vec!["cost.pay-life"],
        ),
        (
            "opponent-cannot-use-horizon",
            scenario(
                vec![horizon(), card(Forest, 0, Battlefield)],
                vec![activate_as(0, 0, 1)],
            ),
            vec!["cost.controller"],
        ),
        (
            "abilities-removed-horizon-cannot-make-mana",
            scenario(
                vec![horizon(), card(Forest, 0, Battlefield)],
                vec![RemoveAbilities(0), activate(0, 0)],
            ),
            vec!["effect.ability-removal"],
        ),
    ];
    // {3}, {T}: may put a land card from your hand onto the battlefield tapped.
    let put = |hand: Vec<LdCard>, steps: Vec<LdStep>| {
        let mut world = vec![horizon()];
        world.extend(hand);
        scenario(world, steps)
    };
    cases.extend([
        (
            "put-land-uses-stack",
            put(
                vec![card(Forest, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 3), activate(0, 1)],
            ),
            vec!["ability.activated", "stack", "cost.mana", "cost.tap"],
        ),
        (
            "put-land-enters-tapped",
            put(
                vec![card(Forest, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 3), activate(0, 1), Resolve],
            ),
            vec!["effect.put-from-hand", "entry.tapped"],
        ),
        (
            "put-land-declined",
            put(
                vec![card(Forest, 0, Hand)],
                vec![
                    mana(ColoredMana::Colorless, 3),
                    activate(0, 1),
                    ResolveDecline,
                ],
            ),
            vec!["effect.put-from-hand", "choice.optional"],
        ),
        (
            "put-nonbasic-land",
            put(
                vec![card(Wastes, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 3), activate(0, 1), Resolve],
            ),
            vec!["effect.put-from-hand", "filter.basic"],
        ),
        (
            "put-land-without-land-in-hand",
            put(
                vec![card(ColorlessArtifact, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 3), activate(0, 1), Resolve],
            ),
            vec!["filter.card-type"],
        ),
        (
            "put-land-empty-hand",
            put(
                vec![],
                vec![mana(ColoredMana::Colorless, 3), activate(0, 1), Resolve],
            ),
            vec!["effect.put-from-hand"],
        ),
        (
            "put-land-puts-only-one",
            put(
                vec![card(Forest, 0, Hand), card(Wastes, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 3), activate(0, 1), Resolve],
            ),
            vec!["effect.put-from-hand", "quantity.maximum"],
        ),
        (
            "put-land-needs-three-mana",
            put(
                vec![card(Forest, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 2), activate(0, 1)],
            ),
            vec!["cost.mana"],
        ),
        (
            "put-land-not-with-four-mana-spent-extra",
            put(
                vec![card(Forest, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 4), activate(0, 1), Resolve],
            ),
            vec!["cost.mana"],
        ),
        (
            "put-land-taps-horizon",
            put(
                vec![card(Forest, 0, Hand)],
                vec![
                    mana(ColoredMana::Colorless, 6),
                    activate(0, 1),
                    Resolve,
                    activate(0, 1),
                ],
            ),
            vec!["cost.tap"],
        ),
        (
            "put-land-opponents-land-in-their-hand-stays",
            put(
                vec![card(Forest, 1, Hand)],
                vec![mana(ColoredMana::Colorless, 3), activate(0, 1), Resolve],
            ),
            vec!["filter.owner"],
        ),
        (
            "put-land-instant-speed",
            put(
                vec![card(Forest, 0, Hand)],
                vec![
                    EndTurn,
                    mana(ColoredMana::Colorless, 3),
                    activate(0, 1),
                    Resolve,
                ],
            ),
            vec!["timing.instant-speed"],
        ),
    ]);
    cases.extend(draw_cases());
    cases
}

/// Reflecting Pool: Horizon of Progress's mana-type cases (its ability 0 is the same effect),
/// without the life-payment cases, plus cases showing that no life is paid.
fn pool_cases() -> Vec<Case> {
    use LdRole::*;
    use LdStep::*;
    use LdZone::*;
    let pool = || card(UnderTest, 0, Battlefield);
    let mut cases: Vec<Case> = horizon_cases()
        .into_iter()
        .filter(|(id, _, _)| {
            !id.starts_with("put-")
                && !id.starts_with("draw")
                && !matches!(
                    *id,
                    "cannot-pay-life-at-zero"
                        | "pays-last-life-point"
                        | "mana-ability-pays-one-life-and-skips-stack"
                )
        })
        .map(|(id, case, nodes)| {
            let nodes = nodes
                .into_iter()
                .filter(|node| *node != "cost.pay-life")
                .collect();
            (id, case, nodes)
        })
        .collect();
    cases.extend([
        (
            "mana-ability-pays-no-life-and-skips-stack",
            scenario(
                vec![pool(), card(Forest, 0, Battlefield)],
                vec![activate(0, 0)],
            ),
            vec!["ability.mana", "cost.no-life"],
        ),
        (
            "works-at-zero-life",
            scenario(
                vec![pool(), card(Forest, 0, Battlefield)],
                vec![SetLife { player: 0, life: 0 }, activate(0, 0)],
            ),
            vec!["cost.no-life"],
        ),
        (
            "taps-once-per-turn",
            scenario(
                vec![pool(), card(Forest, 0, Battlefield)],
                vec![activate(0, 0), activate(0, 0)],
            ),
            vec!["cost.tap"],
        ),
    ]);
    cases
}

/// Sungrass Prairie: `{1}, {T}: Add {G}{W}.` (a mana ability: no stack; the {1} is paid from
/// the pool as it is activated, by any type of mana).
fn prairie_cases() -> Vec<Case> {
    use LdRole::*;
    use LdStep::*;
    use LdZone::*;
    let prairie = || card(UnderTest, 0, Battlefield);
    vec![
        (
            "pays-one-colorless-adds-green-and-white",
            scenario(
                vec![prairie()],
                vec![mana(ColoredMana::Colorless, 1), activate(0, 0)],
            ),
            vec!["ability.mana", "cost.mana", "cost.tap", "effect.mana-color"],
        ),
        (
            "pays-with-colored-mana",
            scenario(
                vec![prairie()],
                vec![mana(ColoredMana::Red, 1), activate(0, 0)],
            ),
            vec!["cost.mana", "effect.mana-amount"],
        ),
        (
            "green-pays-and-is-replaced",
            scenario(
                vec![prairie()],
                vec![mana(ColoredMana::Green, 1), activate(0, 0)],
            ),
            vec!["cost.mana", "effect.mana-color"],
        ),
        (
            "forest-funds-prairie",
            scenario(
                vec![prairie(), card(Forest, 0, Battlefield)],
                vec![activate(1, 0), activate(0, 0)],
            ),
            vec!["cost.mana", "cost.tap"],
        ),
        (
            "cannot-activate-without-mana",
            scenario(vec![prairie()], vec![activate(0, 0)]),
            vec!["cost.mana"],
        ),
        (
            "two-mana-keeps-one",
            scenario(
                vec![prairie()],
                vec![mana(ColoredMana::Colorless, 2), activate(0, 0)],
            ),
            vec!["cost.mana", "effect.mana-amount"],
        ),
        (
            "tapped-prairie-cannot-make-mana",
            scenario(
                vec![tapped(prairie())],
                vec![mana(ColoredMana::Colorless, 1), activate(0, 0)],
            ),
            vec!["cost.tap"],
        ),
        (
            "taps-once-per-turn",
            scenario(
                vec![prairie()],
                vec![
                    mana(ColoredMana::Colorless, 2),
                    activate(0, 0),
                    activate(0, 0),
                ],
            ),
            vec!["cost.tap"],
        ),
        (
            "opponent-cannot-use-prairie",
            scenario(
                vec![prairie()],
                vec![
                    AddMana {
                        player: 1,
                        color: ColoredMana::Colorless,
                        amount: 1,
                    },
                    activate_as(0, 0, 1),
                ],
            ),
            vec!["cost.controller"],
        ),
        (
            "abilities-removed-prairie-cannot-make-mana",
            scenario(
                vec![prairie()],
                vec![
                    mana(ColoredMana::Colorless, 1),
                    RemoveAbilities(0),
                    activate(0, 0),
                ],
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "no-life-paid",
            scenario(
                vec![prairie()],
                vec![
                    SetLife { player: 0, life: 1 },
                    mana(ColoredMana::Colorless, 1),
                    activate(0, 0),
                ],
            ),
            vec!["cost.no-life"],
        ),
    ]
}

/// Wooded Bastion: `{T}: Add {C}.` (ability 0) and `{G/W}, {T}: Add {G}{G}` / `{G}{W}` /
/// `{W}{W}` (abilities 1-3; mana abilities: no stack; the hybrid cost is paid from the pool
/// with green or white mana as it is activated, never with another color or colorless).
fn bastion_cases() -> Vec<Case> {
    use LdRole::*;
    use LdStep::*;
    use LdZone::*;
    let bastion = || card(UnderTest, 0, Battlefield);
    let mut cases = vec![(
        "taps-for-colorless",
        scenario(vec![bastion()], vec![activate(0, 0)]),
        vec!["ability.mana", "cost.tap", "effect.mana-color"],
    )];
    for (ability, white, green) in [
        (
            1,
            "white-pays-for-green-green",
            "green-pays-for-green-green",
        ),
        (
            2,
            "white-pays-for-green-white",
            "green-pays-for-green-white",
        ),
        (
            3,
            "white-pays-for-white-white",
            "green-pays-for-white-white",
        ),
    ] {
        cases.push((
            white,
            scenario(
                vec![bastion()],
                vec![mana(ColoredMana::White, 1), activate(0, ability)],
            ),
            vec![
                "ability.mana",
                "cost.mana",
                "cost.hybrid",
                "effect.mana-color",
            ],
        ));
        cases.push((
            green,
            scenario(
                vec![bastion()],
                vec![mana(ColoredMana::Green, 1), activate(0, ability)],
            ),
            vec!["cost.mana", "cost.hybrid", "effect.mana-amount"],
        ));
    }
    cases.extend([
        (
            "red-cannot-pay-hybrid",
            scenario(
                vec![bastion()],
                vec![mana(ColoredMana::Red, 1), activate(0, 1)],
            ),
            vec!["cost.hybrid"],
        ),
        (
            "colorless-cannot-pay-hybrid",
            scenario(
                vec![bastion()],
                vec![mana(ColoredMana::Colorless, 1), activate(0, 3)],
            ),
            vec!["cost.hybrid"],
        ),
        (
            "cannot-filter-without-mana",
            scenario(vec![bastion()], vec![activate(0, 2)]),
            vec!["cost.mana"],
        ),
        (
            "forest-funds-the-filter",
            scenario(
                vec![bastion(), card(Forest, 0, Battlefield)],
                vec![activate(1, 0), activate(0, 3)],
            ),
            vec!["cost.mana", "cost.tap"],
        ),
        (
            "two-green-keeps-one",
            scenario(
                vec![bastion()],
                vec![mana(ColoredMana::Green, 2), activate(0, 2)],
            ),
            vec!["cost.mana", "effect.mana-amount"],
        ),
        (
            "mixed-pool-pays-one",
            scenario(
                vec![bastion()],
                vec![
                    mana(ColoredMana::Green, 1),
                    mana(ColoredMana::White, 1),
                    mana(ColoredMana::Red, 1),
                    activate(0, 1),
                ],
            ),
            vec!["cost.hybrid", "effect.mana-amount"],
        ),
        (
            "tapped-bastion-cannot-filter",
            scenario(
                vec![tapped(bastion())],
                vec![mana(ColoredMana::Green, 1), activate(0, 1)],
            ),
            vec!["cost.tap"],
        ),
        (
            "colorless-then-filter-taps-once",
            scenario(
                vec![bastion()],
                vec![mana(ColoredMana::Green, 1), activate(0, 0), activate(0, 2)],
            ),
            vec!["cost.tap"],
        ),
        (
            "filters-once-per-turn",
            scenario(
                vec![bastion()],
                vec![mana(ColoredMana::Green, 2), activate(0, 1), activate(0, 3)],
            ),
            vec!["cost.tap"],
        ),
        (
            "opponent-cannot-use-bastion",
            scenario(
                vec![bastion()],
                vec![
                    AddMana {
                        player: 1,
                        color: ColoredMana::Green,
                        amount: 1,
                    },
                    activate_as(0, 1, 1),
                ],
            ),
            vec!["cost.controller"],
        ),
        (
            "abilities-removed-bastion-cannot-filter",
            scenario(
                vec![bastion()],
                vec![
                    mana(ColoredMana::Green, 1),
                    RemoveAbilities(0),
                    activate(0, 1),
                ],
            ),
            vec!["effect.ability-removal"],
        ),
    ]);
    cases
}

/// `{1}, {T}, Sacrifice this: Draw a card.` as ability 2 of the card under test (Horizon of
/// Progress and Horizon Canopy share it).
fn draw_cases() -> Vec<Case> {
    use LdRole::*;
    use LdStep::*;
    use LdZone::*;
    let horizon = || card(UnderTest, 0, Battlefield);
    // {1}, {T}, Sacrifice this: Draw a card.
    let draw = |steps: Vec<LdStep>| {
        let mut case = scenario(vec![horizon()], steps);
        case.library = 3;
        case
    };
    vec![
        (
            "draw-uses-stack",
            draw(vec![mana(ColoredMana::Colorless, 1), activate(0, 2)]),
            vec!["ability.activated", "stack", "cost.sacrifice", "cost.mana"],
        ),
        (
            "draw-draws-one-card",
            draw(vec![
                mana(ColoredMana::Colorless, 1),
                activate(0, 2),
                Resolve,
            ]),
            vec!["effect.draw", "cost.sacrifice"],
        ),
        (
            "draw-needs-mana",
            draw(vec![activate(0, 2)]),
            vec!["cost.mana"],
        ),
        (
            "draw-with-two-mana-keeps-extra",
            draw(vec![
                mana(ColoredMana::Colorless, 2),
                activate(0, 2),
                Resolve,
            ]),
            vec!["cost.mana"],
        ),
        (
            "draw-tapped-horizon-fails",
            {
                let mut case = draw(vec![mana(ColoredMana::Colorless, 1), activate(0, 2)]);
                case.world[0] = tapped(case.world[0]);
                case
            },
            vec!["cost.tap"],
        ),
        (
            "draw-instant-speed",
            draw(vec![
                EndTurn,
                mana(ColoredMana::Colorless, 1),
                activate(0, 2),
                Resolve,
            ]),
            vec!["timing.instant-speed"],
        ),
    ]
}

fn monument_cases() -> Vec<Case> {
    use LdRole::*;
    use LdStep::*;
    use LdZone::*;
    let monument = || card(UnderTest, 0, Battlefield);
    let mut cases: Vec<Case> = Vec::new();
    // Whenever you tap a permanent for {C}, add an additional {C}.
    cases.extend([
        (
            "colorless-tap-adds-an-additional-colorless",
            scenario(
                vec![monument(), card(Wastes, 0, Battlefield)],
                vec![activate(1, 0)],
            ),
            vec!["trigger.tapped-for-mana", "effect.mana-colorless"],
        ),
        (
            "colorless-pair-adds-one-additional",
            scenario(
                vec![monument(), card(SolRing, 0, Battlefield)],
                vec![activate(1, 0)],
            ),
            vec!["trigger.tapped-for-mana", "quantity.once-per-tap"],
        ),
        (
            "green-tap-adds-nothing",
            scenario(
                vec![monument(), card(Forest, 0, Battlefield)],
                vec![activate(1, 0)],
            ),
            vec!["filter.colorless"],
        ),
        (
            "two-colorless-taps-two-additional",
            scenario(
                vec![
                    monument(),
                    card(Wastes, 0, Battlefield),
                    card(SolRing, 0, Battlefield),
                ],
                vec![activate(1, 0), activate(2, 0)],
            ),
            vec!["trigger.tapped-for-mana", "quantity.once-per-tap"],
        ),
        (
            "any-color-choice-adds-nothing",
            scenario(
                vec![monument(), card(AnyColorLand, 0, Battlefield)],
                vec![activate_choosing(1, 0, ColoredMana::Red)],
            ),
            vec!["filter.colorless"],
        ),
        (
            "second-tap-of-the-same-source-fails",
            scenario(
                vec![monument(), card(Wastes, 0, Battlefield)],
                vec![activate(1, 0), activate(1, 0)],
            ),
            vec!["cost.tap"],
        ),
        (
            "sacrifice-mana-ability-adds-nothing",
            scenario(
                vec![monument(), card(SacrificeForColorless, 0, Battlefield)],
                vec![activate(1, 0)],
            ),
            vec!["cost.tap", "filter.mana-ability-with-tap-cost"],
        ),
        (
            "opponents-tap-does-not-trigger",
            scenario(
                vec![monument(), card(Wastes, 1, Battlefield)],
                vec![activate_as(1, 0, 1)],
            ),
            vec!["filter.controller"],
        ),
        (
            "opponents-monument-does-not-trigger-for-me",
            scenario(
                vec![
                    card(UnderTest, 1, Battlefield),
                    card(Wastes, 0, Battlefield),
                ],
                vec![activate(1, 0)],
            ),
            vec!["filter.controller"],
        ),
        (
            "two-monuments-add-two-additional",
            scenario(
                vec![monument(), monument(), card(Wastes, 0, Battlefield)],
                vec![activate(2, 0)],
            ),
            vec!["trigger.tapped-for-mana", "quantity.once-per-tap"],
        ),
        (
            "tapped-source-adds-nothing",
            scenario(
                vec![monument(), tapped(card(Wastes, 0, Battlefield))],
                vec![activate(1, 0)],
            ),
            vec!["cost.tap"],
        ),
        (
            "abilities-removed-adds-nothing",
            scenario(
                vec![monument(), card(Wastes, 0, Battlefield)],
                vec![RemoveAbilities(0), activate(1, 0)],
            ),
            vec!["effect.ability-removal", "duration.source"],
        ),
        (
            "monument-left-adds-nothing",
            scenario(
                vec![monument(), card(Wastes, 0, Battlefield)],
                vec![Exile(0), activate(1, 0)],
            ),
            vec!["duration.source"],
        ),
        (
            "monument-in-hand-adds-nothing",
            scenario(
                vec![card(UnderTest, 0, Hand), card(Wastes, 0, Battlefield)],
                vec![activate(1, 0)],
            ),
            vec!["duration.source"],
        ),
        (
            "tap-trigger-does-not-use-stack",
            scenario(
                vec![monument(), card(Wastes, 0, Battlefield)],
                vec![activate(1, 0)],
            ),
            vec!["ability.mana-trigger", "stack"],
        ),
    ]);
    // Colorless creatures you control get +2/+2.
    cases.extend([
        (
            "colorless-creature-gets-boost",
            probed(
                scenario(
                    vec![monument(), card(ColorlessCreature, 0, Battlefield)],
                    vec![],
                ),
                1,
            ),
            vec!["effect.pt", "filter.colorless", "filter.creature"],
        ),
        (
            "green-creature-gets-nothing",
            probed(
                scenario(
                    vec![monument(), card(GreenCreature, 0, Battlefield)],
                    vec![],
                ),
                1,
            ),
            vec!["filter.colorless"],
        ),
        (
            "colorless-noncreature-gets-nothing",
            probed(
                scenario(
                    vec![monument(), card(ColorlessArtifact, 0, Battlefield)],
                    vec![],
                ),
                1,
            ),
            vec!["filter.creature"],
        ),
        (
            "opponents-colorless-creature-gets-nothing",
            probed(
                scenario(
                    vec![monument(), card(ColorlessCreature, 1, Battlefield)],
                    vec![],
                ),
                1,
            ),
            vec!["filter.controller"],
        ),
        (
            "two-monuments-stack-boosts",
            probed(
                scenario(
                    vec![
                        monument(),
                        monument(),
                        card(ColorlessCreature, 0, Battlefield),
                    ],
                    vec![],
                ),
                2,
            ),
            vec!["effect.pt"],
        ),
        (
            "creature-entering-later-gets-boost",
            probed(
                scenario(
                    vec![monument(), card(ColorlessCreature, 0, Hand)],
                    vec![Put(1)],
                ),
                1,
            ),
            vec!["effect.continuous", "effect.pt"],
        ),
        (
            "boost-ends-when-monument-leaves",
            probed(
                scenario(
                    vec![monument(), card(ColorlessCreature, 0, Battlefield)],
                    vec![Exile(0)],
                ),
                1,
            ),
            vec!["duration.source"],
        ),
        (
            "boost-ends-when-abilities-removed",
            probed(
                scenario(
                    vec![monument(), card(ColorlessCreature, 0, Battlefield)],
                    vec![RemoveAbilities(0)],
                ),
                1,
            ),
            vec!["duration.source", "effect.ability-removal"],
        ),
        (
            "monument-in-hand-boosts-nothing",
            probed(
                scenario(
                    vec![
                        card(UnderTest, 0, Hand),
                        card(ColorlessCreature, 0, Battlefield),
                    ],
                    vec![],
                ),
                1,
            ),
            vec!["duration.source"],
        ),
    ]);
    // Whenever you cast a colorless spell, you gain 2 life.
    let cast = |index: usize, player: usize| Cast { index, player };
    cases.extend([
        (
            "colorless-spell-triggers-life-gain",
            scenario(
                vec![monument(), card(ColorlessArtifact, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 2), cast(1, 0)],
            ),
            vec!["trigger.spell-cast", "stack", "filter.colorless"],
        ),
        (
            "colorless-spell-gains-two-life",
            scenario(
                vec![monument(), card(ColorlessArtifact, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 2), cast(1, 0), ResolveAll],
            ),
            vec!["effect.gain-life", "trigger.spell-cast"],
        ),
        (
            "colorless-creature-spell-gains-life",
            scenario(
                vec![monument(), card(ColorlessCreature, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 2), cast(1, 0), ResolveAll],
            ),
            vec!["effect.gain-life", "filter.colorless"],
        ),
        (
            "green-spell-gains-nothing",
            scenario(
                vec![monument(), card(GreenCreature, 0, Hand)],
                vec![mana(ColoredMana::Green, 1), cast(1, 0), ResolveAll],
            ),
            vec!["filter.colorless"],
        ),
        (
            "opponents-colorless-spell-gains-nothing",
            scenario(
                vec![monument(), card(ColorlessArtifact, 1, Hand)],
                vec![
                    LdStep::AddMana {
                        player: 1,
                        color: ColoredMana::Colorless,
                        amount: 2,
                    },
                    cast(1, 1),
                    ResolveAll,
                ],
            ),
            vec!["filter.controller"],
        ),
        (
            "opponents-monument-gains-me-nothing",
            scenario(
                vec![
                    card(UnderTest, 1, Battlefield),
                    card(ColorlessArtifact, 0, Hand),
                ],
                vec![mana(ColoredMana::Colorless, 2), cast(1, 0), ResolveAll],
            ),
            vec!["filter.controller"],
        ),
        (
            "two-colorless-spells-gain-four-life",
            scenario(
                vec![
                    monument(),
                    card(ColorlessArtifact, 0, Hand),
                    card(ColorlessCreature, 0, Hand),
                ],
                vec![
                    mana(ColoredMana::Colorless, 4),
                    cast(1, 0),
                    ResolveAll,
                    cast(2, 0),
                    ResolveAll,
                ],
            ),
            vec!["effect.gain-life", "quantity.per-spell"],
        ),
        (
            "two-monuments-gain-four-life",
            scenario(
                vec![monument(), monument(), card(ColorlessArtifact, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 2), cast(2, 0), ResolveAll],
            ),
            vec!["effect.gain-life", "quantity.per-source"],
        ),
        (
            "abilities-removed-gains-nothing",
            scenario(
                vec![monument(), card(ColorlessArtifact, 0, Hand)],
                vec![
                    RemoveAbilities(0),
                    mana(ColoredMana::Colorless, 2),
                    cast(1, 0),
                    ResolveAll,
                ],
            ),
            vec!["effect.ability-removal", "duration.source"],
        ),
        (
            "monument-cast-does-not-trigger-itself",
            scenario(
                vec![card(UnderTest, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 5), cast(0, 0), ResolveAll],
            ),
            vec!["duration.source", "zone.battlefield"],
        ),
        (
            "life-gain-resolves-before-the-spell",
            scenario(
                vec![monument(), card(ColorlessArtifact, 0, Hand)],
                vec![mana(ColoredMana::Colorless, 2), cast(1, 0), Resolve],
            ),
            vec!["stack.order", "effect.gain-life"],
        ),
    ]);
    cases
}

/// Scenarios for the card, `Some(vec![])` if it has no family part, or `None` if it has an
/// unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, cases) = match shape {
        Shape::CommandBeacon => ("command-beacon", beacon_cases()),
        Shape::Horizon => ("horizon-of-progress", horizon_cases()),
        Shape::Canopy => ("horizon-canopy", draw_cases()),
        Shape::Pool => ("reflecting-pool", pool_cases()),
        Shape::Prairie => ("sungrass-prairie", prairie_cases()),
        Shape::Bastion => ("wooded-bastion", bastion_cases()),
        Shape::Monument => ("forsaken-monument", monument_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::Lands { case },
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

/// Upper bound on stack objects resolved per `ResolveAll`.
const MAX_RESOLUTIONS: usize = 16;

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &LdScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for index in 0..case.library {
        let filler = definition_of(
            &format!("Library {index}"),
            vec![CardType::Instant],
            vec![],
            0,
            0,
            vec![],
        );
        state.register_card(filler, 0, game::Zone::Library(player(0)))?;
    }
    for entry in &case.world {
        let zone = match entry.zone {
            LdZone::Battlefield => game::Zone::Battlefield,
            LdZone::Hand => game::Zone::Hand(player(entry.owner)),
            LdZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
            LdZone::Library => game::Zone::Library(player(entry.owner)),
            LdZone::Command => game::Zone::Command(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(
            definition,
            entry.owner,
            zone,
            entry.zone == LdZone::Command,
        )?;
        if entry.zone == LdZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = false;
            object.tapped = entry.tapped;
        }
        world.push(id);
    }
    state.game.turn.phase = game::Phase::PrecombatMain;
    state.game.turn.step = game::Step::Main;
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match step {
            LdStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            LdStep::SetLife { player, life } => {
                state.players[*player].life = *life;
                state
                    .game
                    .player_mut(game::PlayerId::new(*player as u32))
                    .map_err(EngineError::Game)?
                    .life = *life;
                None
            }
            LdStep::SetCommanderColors { player, colors } => {
                state.players[*player].commander_colors = colors.clone();
                None
            }
            LdStep::Activate {
                index,
                ability,
                player,
                choice,
            } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                state
                    .activate(&definition, *ability, *player, id, &[], &[], *choice)
                    .err()
            }
            LdStep::Resolve => state.resolve_top(None).err(),
            LdStep::ResolveAll => {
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
            LdStep::ResolveDecline => state
                .resolve_top_with_search_choice(None, game::LibrarySearchChoice::Decline)
                .err(),
            LdStep::Cast { index, player } => state
                .cast_permanent_paying_mana(world[*index], *player)
                .err(),
            LdStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            LdStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            LdStep::RemoveAbilities(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            LdStep::EndTurn => {
                state.end_turn();
                state.game.turn.phase = game::Phase::PrecombatMain;
                state.game.turn.step = game::Step::Main;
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

pub(super) fn execute(card: &CardDefinition, case: &LdScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(2);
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

    fn beacon() -> CardDefinition {
        crate::generated::command_beacon::definition().clone()
    }

    fn horizon() -> CardDefinition {
        crate::generated::horizon_of_progress::definition().clone()
    }

    fn monument() -> CardDefinition {
        crate::generated::forsaken_monument::definition().clone()
    }

    fn case_of<'a>(scenarios: &'a [Scenario], family: &str, id: &str) -> &'a LdScenario {
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("{family}-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::Lands { case } = &scenario.action else {
            panic!("{id} is not a lands scenario");
        };
        case
    }

    fn play(card: &CardDefinition, case: &LdScenario) -> (GameState, Option<EngineError>) {
        let mut state = GameState::new(2);
        let mut world = Vec::new();
        let error = run(&mut state, card, case, &mut world).expect("setup");
        (state, error)
    }

    fn zone_of(
        state: &GameState,
        index: usize,
        case: &LdScenario,
        card: &CardDefinition,
    ) -> game::Zone {
        // World cards register in order after the library fillers.
        let mut state = state.clone();
        let _ = (&mut state, case, card);
        let id = *state
            .definitions
            .keys()
            .filter(|id| !state.definitions[id].name.starts_with("Library"))
            .nth(index)
            .expect("world card");
        state.game.zone_of(id).unwrap()
    }

    #[test]
    fn wooded_bastion_filters_hybrid_from_green_or_white_only() {
        let card = crate::generated::wooded_bastion::definition().clone();
        assert!(crate::ir::is_wooded_bastion_card(&card));
        assert!(card.validate().is_ok());
        let scenarios = generate_scenarios(&card);
        let pool = |id: &str| {
            let (state, error) = play(&card, case_of(&scenarios, "wooded-bastion", id));
            let mut pool: Vec<_> = state.players[0]
                .mana
                .iter()
                .filter(|(_, amount)| **amount > 0)
                .map(|(color, amount)| (*color, *amount))
                .collect();
            pool.sort();
            (pool, error.is_some())
        };
        use ColoredMana::{Colorless as C, Green as G, Red as R, White as W};
        assert_eq!(pool("taps-for-colorless"), (vec![(C, 1)], false));
        assert_eq!(pool("white-pays-for-green-green"), (vec![(G, 2)], false));
        assert_eq!(pool("green-pays-for-green-green"), (vec![(G, 2)], false));
        let mut mixed = vec![(G, 1), (W, 1)];
        mixed.sort();
        assert_eq!(pool("white-pays-for-green-white"), (mixed.clone(), false));
        assert_eq!(pool("green-pays-for-green-white"), (mixed, false));
        assert_eq!(pool("green-pays-for-white-white"), (vec![(W, 2)], false));
        assert_eq!(pool("red-cannot-pay-hybrid"), (vec![(R, 1)], true));
        assert_eq!(pool("colorless-cannot-pay-hybrid"), (vec![(C, 1)], true));
        assert!(pool("cannot-filter-without-mana").1);
        assert_eq!(pool("forest-funds-the-filter"), (vec![(W, 2)], false));
        assert_eq!(
            pool("two-green-keeps-one")
                .0
                .iter()
                .map(|(_, n)| n)
                .sum::<u8>(),
            3
        );
        assert!(pool("tapped-bastion-cannot-filter").1);
        assert!(pool("colorless-then-filter-taps-once").1);
        assert!(pool("filters-once-per-turn").1);
        assert!(pool("opponent-cannot-use-bastion").1);
        assert!(pool("abilities-removed-bastion-cannot-filter").1);
    }

    #[test]
    fn beacon_returns_exactly_the_controllers_single_commander() {
        let card = beacon();
        let scenarios = generate_scenarios(&card);
        for (id, error, hand, stack) in [
            ("mana-ability-adds-colorless", None, 0, 0),
            ("activation-uses-stack", None, 0, 1),
            ("returns-commander-to-hand", None, 1, 0),
            ("instant-speed-on-opponents-turn", None, 1, 0),
            ("commander-on-battlefield-stays", None, 0, 0),
            ("commander-in-hand-stays", None, 1, 0),
            ("no-commander-nothing-happens", None, 0, 0),
            ("opponents-commander-not-returned", None, 0, 0),
            ("returns-only-own-commander", None, 1, 0),
            (
                "two-commanders-fail-closed",
                Some(EngineError::AmbiguousCommander),
                0,
                1,
            ),
            (
                "tapped-beacon-cannot-activate",
                Some(EngineError::IllegalSelection),
                0,
                0,
            ),
            (
                "beacon-in-hand-cannot-activate",
                Some(EngineError::UnknownPermanent),
                1,
                0,
            ),
            (
                "opponent-cannot-activate",
                Some(EngineError::IllegalSelection),
                0,
                0,
            ),
            (
                "abilities-removed-cannot-activate",
                Some(EngineError::AbilitiesRemoved),
                0,
                0,
            ),
            (
                "mana-then-activation-needs-untap",
                Some(EngineError::IllegalSelection),
                0,
                0,
            ),
        ] {
            let (state, actual) = play(&card, case_of(&scenarios, "command-beacon", id));
            assert_eq!(actual, error, "{id}");
            assert_eq!(state.players[0].hand_cards, hand, "{id}");
            assert_eq!(state.stack.len(), stack, "{id}");
        }
        // The commander really moved out of the command zone, the Beacon was sacrificed.
        let case = case_of(&scenarios, "command-beacon", "returns-commander-to-hand");
        let (state, _) = play(&card, case);
        assert_eq!(
            zone_of(&state, 1, case, &card),
            game::Zone::Hand(game::PlayerId::new(0))
        );
        assert_eq!(
            zone_of(&state, 0, case, &card),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
        let case = case_of(
            &scenarios,
            "command-beacon",
            "opponents-commander-not-returned",
        );
        let (state, _) = play(&card, case);
        assert_eq!(
            zone_of(&state, 1, case, &card),
            game::Zone::Command(game::PlayerId::new(1))
        );
    }

    #[test]
    fn horizon_makes_one_type_other_lands_you_control_could_produce() {
        let card = horizon();
        let scenarios = generate_scenarios(&card);
        let family = "horizon-of-progress";
        for (id, error, mana, life) in [
            (
                "single-type-is-automatic-green",
                None,
                Some(ColoredMana::Green),
                39,
            ),
            (
                "single-type-is-automatic-colorless",
                None,
                Some(ColoredMana::Colorless),
                39,
            ),
            (
                "two-types-need-a-choice",
                Some(EngineError::MissingManaChoice),
                None,
                40,
            ),
            (
                "two-types-choose-colorless",
                None,
                Some(ColoredMana::Colorless),
                39,
            ),
            ("two-types-choose-green", None, Some(ColoredMana::Green), 39),
            (
                "unproducible-choice-rejected",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "any-color-land-offers-every-color",
                None,
                Some(ColoredMana::Blue),
                39,
            ),
            (
                "any-color-land-does-not-offer-colorless",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "choice-land-excludes-other-colors",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            ("tapped-land-still-counts", None, Some(ColoredMana::Red), 39),
            (
                "opponents-land-not-counted",
                Some(EngineError::UnmodeledLandManaTypes),
                None,
                40,
            ),
            (
                "opponents-land-adds-nothing-beside-own",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "no-other-land-fails-closed",
                Some(EngineError::UnmodeledLandManaTypes),
                None,
                40,
            ),
            (
                "nonland-mana-source-not-counted",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "land-without-mana-ability-adds-no-type",
                None,
                Some(ColoredMana::Colorless),
                39,
            ),
            (
                "land-in-hand-not-counted",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "commander-identity-land-types",
                None,
                Some(ColoredMana::Red),
                39,
            ),
            (
                "commander-identity-excludes-other-colors",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "yavimaya-makes-every-land-a-forest",
                None,
                Some(ColoredMana::Green),
                39,
            ),
            (
                "yavimaya-forest-without-mana-ability",
                None,
                Some(ColoredMana::Green),
                39,
            ),
            (
                "land-without-abilities-not-counted",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "other-land-left-battlefield-not-counted",
                Some(EngineError::InvalidManaChoice),
                None,
                40,
            ),
            (
                "second-horizon-fails-closed",
                Some(EngineError::UnmodeledLandManaTypes),
                None,
                40,
            ),
            (
                "tapped-horizon-cannot-make-mana",
                Some(EngineError::IllegalSelection),
                None,
                40,
            ),
            (
                "cannot-pay-life-at-zero",
                Some(EngineError::CannotPayLife),
                None,
                0,
            ),
            ("pays-last-life-point", None, Some(ColoredMana::Green), 0),
            (
                "opponent-cannot-use-horizon",
                Some(EngineError::IllegalSelection),
                None,
                40,
            ),
            (
                "abilities-removed-horizon-cannot-make-mana",
                Some(EngineError::AbilitiesRemoved),
                None,
                40,
            ),
        ] {
            let (state, actual) = play(&card, case_of(&scenarios, family, id));
            assert_eq!(actual, error, "{id}");
            assert_eq!(state.stack.len(), 0, "{id}");
            let pool: Vec<_> = state.players[0]
                .mana
                .iter()
                .map(|(c, n)| (*c, *n))
                .collect();
            assert_eq!(
                pool,
                mana.map(|color| vec![(color, 1)]).unwrap_or_default(),
                "{id}"
            );
            assert_eq!(state.players[0].life, life, "{id}");
        }
    }

    #[test]
    fn horizon_puts_a_land_tapped_and_draws_by_sacrifice() {
        let card = horizon();
        let scenarios = generate_scenarios(&card);
        let family = "horizon-of-progress";
        for (id, error, hand, stack, mana) in [
            ("put-land-uses-stack", None, 1, 1, 0),
            ("put-land-enters-tapped", None, 0, 0, 0),
            ("put-land-declined", None, 1, 0, 0),
            ("put-land-without-land-in-hand", None, 1, 0, 0),
            ("put-land-empty-hand", None, 0, 0, 0),
            ("put-land-puts-only-one", None, 1, 0, 0),
            (
                "put-land-needs-three-mana",
                Some(EngineError::CannotPayMana),
                1,
                0,
                2,
            ),
            ("put-land-not-with-four-mana-spent-extra", None, 0, 0, 1),
            (
                "put-land-taps-horizon",
                Some(EngineError::IllegalSelection),
                0,
                0,
                3,
            ),
            ("put-land-instant-speed", None, 0, 0, 0),
            ("draw-uses-stack", None, 0, 1, 0),
            ("draw-draws-one-card", None, 1, 0, 0),
            ("draw-needs-mana", Some(EngineError::CannotPayMana), 0, 0, 0),
            ("draw-with-two-mana-keeps-extra", None, 1, 0, 1),
            (
                "draw-tapped-horizon-fails",
                Some(EngineError::IllegalSelection),
                0,
                0,
                1,
            ),
            ("draw-instant-speed", None, 1, 0, 0),
        ] {
            let (state, actual) = play(&card, case_of(&scenarios, family, id));
            assert_eq!(actual, error, "{id}");
            assert_eq!(state.players[0].hand_cards, hand, "{id}");
            assert_eq!(state.stack.len(), stack, "{id}");
            let total: u8 = state.players[0].mana.values().sum();
            assert_eq!(total, mana, "{id}");
        }
        // The land that was put enters tapped; the Horizon is sacrificed by the draw.
        let case = case_of(&scenarios, family, "put-land-enters-tapped");
        let (state, _) = play(&card, case);
        assert_eq!(zone_of(&state, 1, case, &card), game::Zone::Battlefield);
        let land = *state
            .registered_permanents
            .get(&state.game.cards_in(game::Zone::Battlefield)[1])
            .unwrap();
        assert!(state.permanents[&land].tapped);
        let case = case_of(&scenarios, family, "draw-draws-one-card");
        let (state, _) = play(&card, case);
        assert_eq!(
            zone_of(&state, 0, case, &card),
            game::Zone::Graveyard(game::PlayerId::new(0))
        );
    }

    #[test]
    fn monument_adds_one_colorless_per_colorless_tap_and_boosts_colorless_creatures() {
        let card = monument();
        let scenarios = generate_scenarios(&card);
        let family = "forsaken-monument";
        let pool = |state: &GameState| -> u8 { state.players[0].mana.values().sum() };
        for (id, total) in [
            ("colorless-tap-adds-an-additional-colorless", 2),
            ("colorless-pair-adds-one-additional", 3),
            ("green-tap-adds-nothing", 1),
            ("two-colorless-taps-two-additional", 5),
            ("any-color-choice-adds-nothing", 1),
            ("sacrifice-mana-ability-adds-nothing", 1),
            ("opponents-tap-does-not-trigger", 0),
            ("opponents-monument-does-not-trigger-for-me", 1),
            ("two-monuments-add-two-additional", 3),
            ("abilities-removed-adds-nothing", 1),
            ("monument-left-adds-nothing", 1),
            ("monument-in-hand-adds-nothing", 1),
        ] {
            let (state, error) = play(&card, case_of(&scenarios, family, id));
            assert_eq!(error, None, "{id}");
            assert_eq!(pool(&state), total, "{id}");
            assert_eq!(state.stack.len(), 0, "{id}");
        }
        // The additional mana is colorless.
        let (state, _) = play(
            &card,
            case_of(
                &scenarios,
                family,
                "colorless-tap-adds-an-additional-colorless",
            ),
        );
        assert_eq!(state.players[0].mana.get(&ColoredMana::Colorless), Some(&2));
        // Opponent's own tap event produced exactly one mana (no extra) for player 1.
        let (state, _) = play(
            &card,
            case_of(&scenarios, family, "opponents-tap-does-not-trigger"),
        );
        assert_eq!(
            state
                .events
                .iter()
                .filter(|event| matches!(event, Event::ManaAdded(1, _, _)))
                .count(),
            1
        );
        for (id, size) in [
            ("colorless-creature-gets-boost", 4),
            ("green-creature-gets-nothing", 2),
            ("colorless-noncreature-gets-nothing", 0),
            ("opponents-colorless-creature-gets-nothing", 2),
            ("two-monuments-stack-boosts", 6),
            ("creature-entering-later-gets-boost", 4),
            ("boost-ends-when-monument-leaves", 2),
            ("boost-ends-when-abilities-removed", 2),
            ("monument-in-hand-boosts-nothing", 2),
        ] {
            let scenario = scenarios
                .iter()
                .find(|scenario| scenario.id == format!("{family}-{id}"))
                .unwrap();
            assert_eq!(scenario.expected.permanent_power, Some(size), "{id}");
            assert_eq!(scenario.expected.permanent_toughness, Some(size), "{id}");
        }
        for (id, life, stack) in [
            ("colorless-spell-triggers-life-gain", 40, 2),
            ("colorless-spell-gains-two-life", 42, 0),
            ("colorless-creature-spell-gains-life", 42, 0),
            ("green-spell-gains-nothing", 40, 0),
            ("opponents-colorless-spell-gains-nothing", 40, 0),
            ("opponents-monument-gains-me-nothing", 40, 0),
            ("two-colorless-spells-gain-four-life", 44, 0),
            ("two-monuments-gain-four-life", 44, 0),
            ("abilities-removed-gains-nothing", 40, 0),
            ("monument-cast-does-not-trigger-itself", 40, 0),
            ("life-gain-resolves-before-the-spell", 42, 1),
        ] {
            let (state, error) = play(&card, case_of(&scenarios, family, id));
            assert_eq!(error, None, "{id}");
            assert_eq!(state.players[0].life, life, "{id}");
            assert_eq!(state.players[1].life, 40, "{id}");
            assert_eq!(state.stack.len(), stack, "{id}");
        }
    }

    /// Bello animates MV 4+ noncreature artifacts into 4/4 colorless-or-not Elemental Bards
    /// (layer 4 + 7b); Forsaken Monument's +2/+2 applies afterward (layer 7c) to the colorless
    /// ones, Monument itself included, and never to green Bello.
    #[test]
    fn monument_boosts_bello_animated_colorless_artifacts_after_layer_4() {
        let mut state = GameState::new(2);
        let bello = crate::generated::bello_bard_of_the_brambles::definition().clone();
        let mut big_rock = definition_of(
            "Big Rock",
            vec![CardType::Artifact],
            vec![ManaSymbol::Generic(4)],
            0,
            0,
            vec![],
        );
        big_rock.abilities.clear();
        let small_rock = role_definition(&monument(), LdRole::ColorlessArtifact);
        let mut register = |definition: CardDefinition| {
            let id = state
                .register_card(definition, 0, game::Zone::Battlefield)
                .unwrap();
            state.game.object_mut(id).unwrap().summoning_sick = false;
            id
        };
        let bello_id = register(bello);
        let monument_id = register(monument());
        let big_id = register(big_rock);
        let small_id = register(small_rock);
        state.sync_zone_counts().unwrap();
        let power = |state: &GameState, id| {
            let object = state.registered_permanents[&id];
            let characteristics = state
                .characteristics_for(&state.registered_sources(), object)
                .unwrap();
            (characteristics.power, characteristics.toughness)
        };
        // Green Bello (3/3) is not colorless; the MV 5 Monument and MV 4 rock become 4/4
        // creatures and are colorless, so each gets +2/+2; the MV 2 rock stays a noncreature.
        assert_eq!(power(&state, bello_id), (3, 3));
        assert_eq!(power(&state, monument_id), (6, 6));
        assert_eq!(power(&state, big_id), (6, 6));
        assert_eq!(power(&state, small_id), (0, 0));
        // On the opponent's turn nothing is a creature, so nothing is boosted.
        state.end_turn();
        assert_eq!(power(&state, monument_id), (0, 0));
        assert_eq!(power(&state, big_id), (0, 0));
    }

    #[test]
    fn lands_scenarios_verify_and_kill_every_mutation() {
        for (card, minimum_scenarios, minimum_mutations) in
            [(beacon(), 18, 9), (horizon(), 45, 20), (monument(), 35, 14)]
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
        for base in [beacon(), horizon(), monument()] {
            let mut extra = base.clone();
            extra.abilities.push(base.abilities[0].clone());
            cards.push(extra);
            let mut changed = base.clone();
            changed.card_types.push(CardType::Creature);
            cards.push(changed);
        }
        let mut wrong_cost = beacon();
        wrong_cost.abilities[1].cost = Cost::SacrificeSource;
        cards.push(wrong_cost);
        let mut wrong_life = horizon();
        wrong_life.abilities[0].cost = Cost::Composite(vec![Cost::TapSource, Cost::PayLife(2)]);
        cards.push(wrong_life);
        let mut wrong_anthem = monument();
        wrong_anthem.abilities[0].effects = vec![Effect::BoostColorlessCreaturesYouControl {
            power: 1,
            toughness: 1,
        }];
        cards.push(wrong_anthem);
        for card in cards {
            // A card that is not exactly one of the three shapes either fails validation or
            // yields only the definition scenario.
            if card.validate().is_ok() {
                assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
            }
        }
    }
}
