//! Executed scenarios for Conqueror's Flail, Fanatic of Rhonas, and Vaultborn Tyrant, each run
//! in a registered world (real card instances with definitions) through the engine's real
//! paths, with every choice an explicit answer:
//!
//! - Conqueror's Flail (`ir::is_conquerors_flail_card`): equip {2} (sorcery timing, a creature
//!   its activator controls, the stack, fizzling when the target left, nothing when the Flail
//!   left, re-equip moving it); the equipped creature gets +N/+N for the colors among
//!   permanents the Flail's controller controls (colorless adds none, multicolor each color
//!   once, noncreature permanents count, opponents' permanents don't, eternalized tokens are
//!   black); the Equipment falls off when the creature leaves (CR 704.5n); while attached to a
//!   creature, opponents can't cast spells during its controller's turn (two- and three-player),
//!   but can on their own turn, when it is unattached, or once its abilities are removed.
//! - Fanatic of Rhonas (`ir::is_fanatic_of_rhonas_card`): `{T}: Add {G}`; Ferocious `{T}: Add
//!   {G}{G}{G}{G}` only while its controller controls a creature with power 4 or greater
//!   (exactly 4 counts, 3 doesn't, an opponent's doesn't, the Flail's boost counts);
//!   eternalize {2}{G}{G} from its owner's graveyard only, as a sorcery (`GameState::
//!   activate_from_graveyard`), exiling it as a cost, creating a 4/4 black Zombie Snake Druid
//!   token copy with no mana cost under its owner's control (even if the card left exile).
//! - Vaultborn Tyrant (`ir::is_vaultborn_tyrant_card`): trample; whenever it or another
//!   creature with power 4 or greater its controller controls enters, gain 3 life and draw
//!   (power 3 and opponents' creatures don't trigger; two Tyrants both trigger); when it dies,
//!   if it's not a token, its controller creates a token copy that's also an artifact (which
//!   triggers its own enters ability); the token copy dying, exile, bounce, or a Tyrant without
//!   abilities creates nothing.
//!
//! The whole shared game, every engine event, the stack depth, the life totals, the mana pool,
//! and the probed permanent's characteristics are snapshotted, so each mutation is killed by
//! executed behavior. Unsupported shapes fail closed: `generate` returns `None`, which leaves
//! only the definition scenario.

use super::*;
use crate::engine::ModeChoice;
use crate::ir::{Supertype, TokenDefinition, TriggerEvent};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfvZone {
    Battlefield,
    Hand,
    Library,
    Graveyard,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfvRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// The pinned Conqueror's Flail (for cross-card scenarios of the other two).
    Flail,
    /// The pinned Fanatic of Rhonas.
    Fanatic,
    /// The pinned Vaultborn Tyrant.
    Vaultborn,
    /// The pinned Beast Within ("Destroy target permanent. Its controller creates a 3/3 green
    /// Beast creature token.").
    BeastWithin,
    /// Basic Forest: "{T}: Add {G}." (colorless land).
    Forest,
    /// "Grizzly Bears", {1}{G} creature — Bear 2/2 (green).
    Bears,
    /// "Azorius Knight", {W}{U} creature — Knight 2/2 (white and blue).
    Knight,
    /// "Iron Golem", {3} artifact creature — Golem 3/3 (colorless).
    Golem,
    /// "Dark Banner", {B} enchantment (a black noncreature permanent).
    Banner,
    /// "Ogre Bruiser", {3}{R} creature — Ogre 4/3 (power exactly 4).
    Ogre,
    /// "Hill Giant", {3}{R} creature — Giant 3/3 (power 3).
    Giant,
    /// "Glass Insight", {1} instant: "Draw a card." (colorless).
    Insight,
    /// A 1/1 white Rabbit creature token (`TokenDefinition::rabbit`) on its owner's
    /// battlefield (the entry's zone is ignored).
    RabbitToken,
    /// "Plains", a basic land (library filler for draws).
    Plains,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FfvCard {
    pub role: FfvRole,
    pub owner: usize,
    pub zone: FfvZone,
}

/// One scripted action. Indexes are world indexes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FfvStep {
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// Put world card `index` from its owner's hand onto the battlefield (not cast).
    Put(usize),
    /// Player casts world permanent `index` from hand, paying its whole cost from their pool.
    Cast {
        index: usize,
        player: usize,
    },
    /// Player casts world instant `index` (instants are cast for free by the interpreter).
    CastInstant {
        index: usize,
        player: usize,
    },
    /// Player casts world instant `index` targeting `target`.
    CastTargeting {
        index: usize,
        player: usize,
        target: FfvTarget,
    },
    /// Player activates ability `ability` of world permanent `index` with these world targets.
    Activate {
        index: usize,
        ability: usize,
        player: usize,
        targets: Vec<usize>,
    },
    /// Player activates ability `ability` of the last copy token.
    ActivateCopyToken {
        ability: usize,
        player: usize,
    },
    /// Player activates ability `ability` of world card `index` from a graveyard.
    ActivateFromGraveyard {
        index: usize,
        ability: usize,
        player: usize,
    },
    /// Resolve the top stack object with no choices.
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Move world card `index` to exile (not a death).
    Exile(usize),
    /// Return world card `index` to its owner's hand (not a death).
    Bounce(usize),
    /// Put world card `index` into its owner's graveyard from the battlefield (a death, as by
    /// a destroy effect).
    Destroy(usize),
    RemoveAbilities(usize),
    /// Tap world permanent `index`.
    Tap(usize),
    /// The active player's upkeep (not a main phase).
    Upkeep,
    /// End the turn (the next player becomes active, in their precombat main phase).
    EndTurn,
}

/// A spell's target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfvTarget {
    /// World card `index`.
    World(usize),
    /// The token from the last `Event::TokenCopyCreated`.
    CopyToken,
}

/// The permanent whose characteristics are snapshotted after the steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfvProbe {
    None,
    /// World card `index`, if it is on the battlefield.
    World(usize),
    /// The token from the last `Event::TokenCopyCreated`, if it is on the battlefield.
    CopyToken,
}

#[derive(Clone, Debug)]
pub struct FfvScenario {
    pub players: usize,
    pub world: Vec<FfvCard>,
    pub steps: Vec<FfvStep>,
    pub probe: FfvProbe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Flail,
    Fanatic,
    Vaultborn,
    Skullclamp,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_flail_fanatic_vaultborn_family_part(ability)
        || crate::ir::is_skullclamp_part(ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_conquerors_flail_card(card) {
        return Some(Some(Shape::Flail));
    }
    if crate::ir::is_fanatic_of_rhonas_card(card) {
        return Some(Some(Shape::Fanatic));
    }
    if crate::ir::is_vaultborn_tyrant_card(card) {
        return Some(Some(Shape::Vaultborn));
    }
    if crate::ir::is_skullclamp_card(card) {
        return Some(Some(Shape::Skullclamp));
    }
    // Enduring Vitality's dies trigger is covered by the statics family's
    // `enduring-vitality-*` cases.
    if crate::ir::is_enduring_vitality_card(card) {
        return Some(None);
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
    subtype: Option<&str>,
    power: i32,
    toughness: i32,
    abilities: Vec<Ability>,
) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types: types,
        subtypes: subtype
            .map(|name| vec![Subtype::Named(name.into())])
            .unwrap_or_default(),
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

fn role_definition(card: &CardDefinition, role: FfvRole) -> CardDefinition {
    use CardType::{Artifact, Creature, Enchantment, Instant, Land};
    use ManaSymbol::{Black, Blue, Generic, Green, Red, White};
    match role {
        FfvRole::UnderTest => card.clone(),
        FfvRole::Flail => crate::generated::conquerors_flail::definition().clone(),
        FfvRole::Fanatic => crate::generated::fanatic_of_rhonas::definition().clone(),
        FfvRole::Vaultborn => crate::generated::vaultborn_tyrant::definition().clone(),
        FfvRole::BeastWithin => crate::generated::beast_within::definition().clone(),
        FfvRole::Forest => {
            let mut forest = definition_of(
                "Forest",
                vec![Land],
                vec![],
                None,
                0,
                0,
                vec![plain(
                    AbilityKind::Mana,
                    Cost::TapSource,
                    vec![Effect::AddMana {
                        mana: Green,
                        amount: 1,
                    }],
                )],
            );
            forest.subtypes = vec![Subtype::Forest];
            forest.supertypes = vec![Supertype::Basic];
            forest
        }
        FfvRole::Bears => definition_of(
            "Grizzly Bears",
            vec![Creature],
            vec![Generic(1), Green],
            Some("BEAR"),
            2,
            2,
            vec![],
        ),
        FfvRole::Knight => definition_of(
            "Azorius Knight",
            vec![Creature],
            vec![White, Blue],
            Some("KNIGHT"),
            2,
            2,
            vec![],
        ),
        FfvRole::Golem => definition_of(
            "Iron Golem",
            vec![Artifact, Creature],
            vec![Generic(3)],
            Some("GOLEM"),
            3,
            3,
            vec![],
        ),
        FfvRole::Banner => definition_of(
            "Dark Banner",
            vec![Enchantment],
            vec![Black],
            None,
            0,
            0,
            vec![],
        ),
        FfvRole::Ogre => definition_of(
            "Ogre Bruiser",
            vec![Creature],
            vec![Generic(3), Red],
            Some("OGRE"),
            4,
            3,
            vec![],
        ),
        FfvRole::Giant => definition_of(
            "Hill Giant",
            vec![Creature],
            vec![Generic(3), Red],
            Some("GIANT"),
            3,
            3,
            vec![],
        ),
        FfvRole::RabbitToken => TokenDefinition::rabbit().card_definition(),
        FfvRole::Plains => {
            let mut plains = definition_of("Plains", vec![Land], vec![], None, 0, 0, vec![]);
            plains.subtypes = vec![Subtype::Named("PLAINS".into())];
            plains.supertypes = vec![Supertype::Basic];
            plains
        }
        FfvRole::Insight => definition_of(
            "Glass Insight",
            vec![Instant],
            vec![Generic(1)],
            None,
            0,
            0,
            vec![plain(
                AbilityKind::Spell,
                Cost::None,
                vec![Effect::DrawCards { amount: 1 }],
            )],
        ),
    }
}

fn card(role: FfvRole, owner: usize, zone: FfvZone) -> FfvCard {
    FfvCard { role, owner, zone }
}

fn bf(role: FfvRole) -> FfvCard {
    card(role, 0, FfvZone::Battlefield)
}

fn hand(role: FfvRole) -> FfvCard {
    card(role, 0, FfvZone::Hand)
}

fn lib(role: FfvRole) -> FfvCard {
    card(role, 0, FfvZone::Library)
}

fn theirs(role: FfvRole, zone: FfvZone) -> FfvCard {
    card(role, 1, zone)
}

type Case = (&'static str, FfvScenario, Vec<&'static str>);

fn scenario(world: Vec<FfvCard>, steps: Vec<FfvStep>, probe: FfvProbe) -> FfvScenario {
    FfvScenario {
        players: 2,
        world,
        steps,
        probe,
    }
}

fn mana(color: ColoredMana, amount: u8) -> FfvStep {
    FfvStep::AddMana {
        player: 0,
        color,
        amount,
    }
}

fn activate(index: usize, ability: usize, targets: Vec<usize>) -> FfvStep {
    FfvStep::Activate {
        index,
        ability,
        player: 0,
        targets,
    }
}

fn steps(parts: &[&[FfvStep]]) -> Vec<FfvStep> {
    parts.iter().flat_map(|part| part.iter().cloned()).collect()
}

fn flail_cases() -> Vec<Case> {
    use FfvProbe::World;
    use FfvRole::*;
    use FfvStep::*;
    use FfvZone::*;
    let flail = || bf(UnderTest);
    // Flail (world 0) equips world `target`: {2}, then resolve.
    let equip = |target: usize| {
        vec![
            mana(ColoredMana::Colorless, 2),
            activate(0, 2, vec![target]),
            Resolve,
        ]
    };
    let world = |cards: Vec<FfvCard>| {
        let mut world = vec![flail()];
        world.extend(cards);
        world
    };
    let opponent_insight = || theirs(Insight, Hand);
    let opponent_casts = |index: usize| CastInstant { index, player: 1 };
    vec![
        (
            "equip-attaches-and-boosts-by-colors",
            scenario(world(vec![bf(Bears)]), equip(1), World(1)),
            vec!["effect.attach", "effect.boost-equipped", "quantity.colors"],
        ),
        (
            "equip-uses-the-stack",
            scenario(
                world(vec![bf(Bears)]),
                vec![mana(ColoredMana::Colorless, 2), activate(0, 2, vec![1])],
                World(1),
            ),
            vec!["stack", "cost.mana", "target.creature-you-control"],
        ),
        (
            "two-colors-from-a-multicolored-permanent",
            scenario(world(vec![bf(Bears), bf(Knight)]), equip(1), World(1)),
            vec!["quantity.colors", "color.multicolor"],
        ),
        (
            "multicolored-permanents-count-each-color-once",
            scenario(world(vec![bf(Knight), bf(Knight)]), equip(1), World(1)),
            vec!["quantity.colors", "color.union"],
        ),
        (
            "colorless-permanents-add-nothing",
            scenario(world(vec![bf(Golem), bf(Forest)]), equip(1), World(1)),
            vec!["quantity.colors", "color.colorless"],
        ),
        (
            "noncreature-permanents-count",
            scenario(world(vec![bf(Golem), bf(Banner)]), equip(1), World(1)),
            vec!["quantity.colors", "filter.all-permanents"],
        ),
        (
            "opponents-permanents-do-not-count",
            scenario(
                world(vec![bf(Golem), theirs(Bears, Battlefield)]),
                equip(1),
                World(1),
            ),
            vec!["quantity.colors", "filter.controller"],
        ),
        (
            "boost-updates-as-colors-arrive",
            scenario(
                world(vec![bf(Bears), hand(Knight)]),
                steps(&[&equip(1), &[Put(2)]]),
                World(1),
            ),
            vec!["quantity.colors", "duration.continuous"],
        ),
        (
            "unequipped-creature-is-not-boosted",
            scenario(world(vec![bf(Bears), bf(Knight)]), vec![], World(1)),
            vec!["effect.boost-equipped", "condition.attached"],
        ),
        (
            "equip-not-during-upkeep",
            scenario(
                world(vec![bf(Bears)]),
                vec![
                    Upkeep,
                    mana(ColoredMana::Colorless, 2),
                    activate(0, 2, vec![1]),
                ],
                World(1),
            ),
            vec!["timing.sorcery"],
        ),
        (
            "equip-not-with-a-nonempty-stack",
            scenario(
                world(vec![bf(Bears), bf(Golem)]),
                vec![
                    mana(ColoredMana::Colorless, 4),
                    activate(0, 2, vec![1]),
                    activate(0, 2, vec![2]),
                ],
                World(1),
            ),
            vec!["timing.sorcery"],
        ),
        (
            "equip-not-on-an-opponents-turn",
            scenario(
                world(vec![bf(Bears)]),
                vec![
                    EndTurn,
                    mana(ColoredMana::Colorless, 2),
                    activate(0, 2, vec![1]),
                ],
                World(1),
            ),
            vec!["timing.sorcery"],
        ),
        (
            "equip-cannot-target-an-opponents-creature",
            scenario(
                world(vec![theirs(Bears, Battlefield)]),
                vec![mana(ColoredMana::Colorless, 2), activate(0, 2, vec![1])],
                World(1),
            ),
            vec!["target.creature-you-control"],
        ),
        (
            "equip-cannot-target-a-noncreature",
            scenario(
                world(vec![bf(Banner)]),
                vec![mana(ColoredMana::Colorless, 2), activate(0, 2, vec![1])],
                FfvProbe::None,
            ),
            vec!["target.creature-you-control"],
        ),
        (
            "equip-needs-two-mana",
            scenario(
                world(vec![bf(Bears)]),
                vec![mana(ColoredMana::Colorless, 1), activate(0, 2, vec![1])],
                World(1),
            ),
            vec!["cost.mana"],
        ),
        (
            "re-equip-moves-the-flail",
            scenario(
                world(vec![bf(Bears), bf(Golem)]),
                steps(&[&equip(1), &equip(2)]),
                World(1),
            ),
            vec!["effect.attach", "rule.one-attachment"],
        ),
        (
            "re-equip-boosts-the-new-creature",
            scenario(
                world(vec![bf(Bears), bf(Golem)]),
                steps(&[&equip(1), &equip(2)]),
                World(2),
            ),
            vec!["effect.attach", "rule.one-attachment"],
        ),
        (
            "equip-fizzles-if-the-creature-left",
            scenario(
                world(vec![bf(Bears)]),
                vec![
                    mana(ColoredMana::Colorless, 2),
                    activate(0, 2, vec![1]),
                    Bounce(1),
                    Resolve,
                ],
                FfvProbe::None,
            ),
            vec!["target.illegal-on-resolution"],
        ),
        (
            "equip-does-nothing-if-the-flail-left",
            scenario(
                world(vec![bf(Bears)]),
                vec![
                    mana(ColoredMana::Colorless, 2),
                    activate(0, 2, vec![1]),
                    Bounce(0),
                    Resolve,
                ],
                World(1),
            ),
            vec!["source.left-battlefield"],
        ),
        (
            "creature-dying-unattaches-the-flail",
            scenario(
                world(vec![bf(Bears), hand(BeastWithin), opponent_insight()]),
                steps(&[
                    &equip(1),
                    &[
                        CastTargeting {
                            index: 2,
                            player: 0,
                            target: FfvTarget::World(1),
                        },
                        ResolveAll,
                        opponent_casts(3),
                    ],
                ]),
                FfvProbe::None,
            ),
            vec!["rule.unattach", "condition.attached-to-creature"],
        ),
        (
            "opponent-cannot-cast-during-your-turn",
            scenario(
                world(vec![bf(Bears), opponent_insight()]),
                steps(&[&equip(1), &[opponent_casts(2)]]),
                World(1),
            ),
            vec!["rule.cast-prohibition", "condition.your-turn"],
        ),
        (
            "opponent-cannot-cast-a-targeted-instant",
            scenario(
                world(vec![bf(Bears), theirs(BeastWithin, Hand)]),
                steps(&[
                    &equip(1),
                    &[CastTargeting {
                        index: 2,
                        player: 1,
                        target: FfvTarget::World(1),
                    }],
                ]),
                World(1),
            ),
            vec!["rule.cast-prohibition"],
        ),
        (
            "every-opponent-is-prohibited",
            FfvScenario {
                players: 3,
                world: world(vec![bf(Bears), card(Insight, 2, Hand)]),
                steps: steps(&[
                    &equip(1),
                    &[CastInstant {
                        index: 2,
                        player: 2,
                    }],
                ]),
                probe: World(1),
            },
            vec!["rule.cast-prohibition", "players.multiplayer"],
        ),
        (
            "unattached-flail-prohibits-nothing",
            scenario(
                world(vec![bf(Bears), opponent_insight()]),
                vec![opponent_casts(2)],
                World(1),
            ),
            vec!["rule.cast-prohibition", "condition.attached-to-creature"],
        ),
        (
            "opponent-can-cast-on-their-own-turn",
            scenario(
                world(vec![bf(Bears), opponent_insight()]),
                steps(&[&equip(1), &[EndTurn, opponent_casts(2)]]),
                World(1),
            ),
            vec!["rule.cast-prohibition", "condition.your-turn"],
        ),
        (
            "you-can-still-cast",
            scenario(
                world(vec![bf(Bears), hand(Insight)]),
                steps(&[
                    &equip(1),
                    &[CastInstant {
                        index: 2,
                        player: 0,
                    }],
                ]),
                World(1),
            ),
            vec!["rule.cast-prohibition", "filter.opponents"],
        ),
        (
            "abilities-removed-ends-boost-and-prohibition",
            scenario(
                world(vec![bf(Bears), opponent_insight()]),
                steps(&[&equip(1), &[RemoveAbilities(0), opponent_casts(2)]]),
                World(1),
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "bounced-flail-returns-unattached",
            scenario(
                world(vec![bf(Bears), opponent_insight()]),
                steps(&[&equip(1), &[Bounce(0), Put(0), opponent_casts(2)]]),
                World(1),
            ),
            vec!["rule.new-object", "condition.attached-to-creature"],
        ),
        (
            "eternalized-token-adds-black",
            scenario(
                world(vec![bf(Golem), card(Fanatic, 0, Graveyard)]),
                steps(&[
                    &equip(1),
                    &[
                        mana(ColoredMana::Colorless, 2),
                        mana(ColoredMana::Green, 2),
                        FfvStep::ActivateFromGraveyard {
                            index: 2,
                            ability: 2,
                            player: 0,
                        },
                        ResolveAll,
                    ],
                ]),
                World(1),
            ),
            vec!["quantity.colors", "color.token-override"],
        ),
    ]
}

/// Skullclamp: "Equipped creature gets +1/-1. Whenever equipped creature dies, draw two cards.
/// Equip {1}". World 0 is Skullclamp (A's battlefield); A's library holds three Plains at the
/// end of every world.
fn skullclamp_cases() -> Vec<Case> {
    use FfvProbe::World;
    use FfvRole::*;
    use FfvStep::*;
    use FfvZone::*;
    let equip = |target: usize| {
        vec![
            mana(ColoredMana::Colorless, 1),
            activate(0, 2, vec![target]),
            Resolve,
        ]
    };
    let world = |cards: Vec<FfvCard>| {
        let mut world = vec![bf(UnderTest)];
        world.extend(cards);
        world.extend([lib(Plains), lib(Plains), lib(Plains)]);
        world
    };
    vec![
        (
            "equip-gives-plus-one-minus-one",
            scenario(world(vec![bf(Bears)]), equip(1), World(1)),
            vec!["effect.attach", "effect.boost-equipped", "cost.mana"],
        ),
        (
            "equip-boost-on-a-three-three",
            scenario(world(vec![bf(Golem)]), equip(1), World(1)),
            vec!["effect.boost-equipped"],
        ),
        (
            "equip-uses-the-stack",
            scenario(
                world(vec![bf(Bears)]),
                vec![mana(ColoredMana::Colorless, 1), activate(0, 2, vec![1])],
                World(1),
            ),
            vec!["stack", "target.creature-you-control"],
        ),
        (
            "equip-needs-one-mana",
            scenario(
                world(vec![bf(Bears)]),
                vec![activate(0, 2, vec![1])],
                World(1),
            ),
            vec!["cost.mana"],
        ),
        (
            "unequipped-creature-is-not-boosted",
            scenario(world(vec![bf(Bears)]), vec![], World(1)),
            vec!["effect.boost-equipped", "condition.attached"],
        ),
        (
            "equipped-one-toughness-token-dies-and-draws-two",
            scenario(world(vec![bf(RabbitToken)]), equip(1), World(1)),
            vec![
                "trigger.equipped-dies",
                "effect.draw",
                "token",
                "sba.toughness",
            ],
        ),
        (
            "token-death-trigger-resolves-drawing-two",
            scenario(
                world(vec![bf(RabbitToken)]),
                steps(&[&equip(1), &[ResolveAll]]),
                World(1),
            ),
            vec!["trigger.equipped-dies", "effect.draw", "token"],
        ),
        (
            "equipped-creature-destroyed-draws-two",
            scenario(
                world(vec![bf(Bears)]),
                steps(&[&equip(1), &[Destroy(1), ResolveAll]]),
                World(0),
            ),
            vec!["trigger.equipped-dies", "effect.draw", "unattach"],
        ),
        (
            "equipped-dies-trigger-uses-the-stack",
            scenario(
                world(vec![bf(Bears)]),
                steps(&[&equip(1), &[Destroy(1)]]),
                World(0),
            ),
            vec!["trigger.equipped-dies", "stack"],
        ),
        (
            "unequipped-creature-dying-draws-nothing",
            scenario(
                world(vec![bf(Bears), bf(Golem)]),
                steps(&[&equip(2), &[Destroy(1), ResolveAll]]),
                World(2),
            ),
            vec!["trigger.equipped-dies", "condition.attached"],
        ),
        (
            "exiled-equipped-creature-draws-nothing",
            scenario(
                world(vec![bf(Bears)]),
                steps(&[&equip(1), &[Exile(1), ResolveAll]]),
                World(0),
            ),
            vec!["trigger.equipped-dies", "zone.graveyard"],
        ),
        (
            "bounced-equipped-creature-draws-nothing",
            scenario(
                world(vec![bf(Bears)]),
                steps(&[&equip(1), &[Bounce(1), ResolveAll]]),
                World(0),
            ),
            vec!["trigger.equipped-dies", "zone.graveyard"],
        ),
        (
            "moved-equipment-ignores-the-first-creature",
            scenario(
                world(vec![bf(Bears), bf(Golem)]),
                steps(&[&equip(1), &equip(2), &[Destroy(1), ResolveAll]]),
                World(2),
            ),
            vec!["effect.attach", "trigger.equipped-dies"],
        ),
        (
            "re-equip-after-death",
            scenario(
                world(vec![bf(Bears), bf(Golem)]),
                steps(&[&equip(1), &[Destroy(1), ResolveAll], &equip(2)]),
                World(2),
            ),
            vec!["unattach", "effect.attach", "effect.boost-equipped"],
        ),
        (
            "without-abilities-no-boost-and-no-draw",
            scenario(
                world(vec![bf(Bears)]),
                steps(&[&equip(1), &[RemoveAbilities(0), Destroy(1), ResolveAll]]),
                World(0),
            ),
            vec!["trigger.equipped-dies", "abilities.removed"],
        ),
        (
            "without-abilities-equipped-is-not-boosted",
            scenario(
                world(vec![bf(Bears)]),
                steps(&[&equip(1), &[RemoveAbilities(0)]]),
                World(1),
            ),
            vec!["effect.boost-equipped", "abilities.removed"],
        ),
        (
            "equip-cannot-target-an-opponents-creature",
            scenario(
                world(vec![theirs(Bears, Battlefield)]),
                vec![mana(ColoredMana::Colorless, 1), activate(0, 2, vec![1])],
                World(1),
            ),
            vec!["target.creature-you-control"],
        ),
        (
            "equip-not-during-upkeep",
            scenario(
                world(vec![bf(Bears)]),
                vec![
                    Upkeep,
                    mana(ColoredMana::Colorless, 1),
                    activate(0, 2, vec![1]),
                ],
                World(1),
            ),
            vec!["timing.sorcery"],
        ),
        (
            "equipment-destroyed-first-then-creature-draws-nothing",
            scenario(
                world(vec![bf(Bears)]),
                steps(&[&equip(1), &[Destroy(0), Destroy(1), ResolveAll]]),
                World(1),
            ),
            vec!["trigger.equipped-dies", "source.left"],
        ),
    ]
}

fn fanatic_cases() -> Vec<Case> {
    use FfvProbe::{CopyToken, World};
    use FfvRole::*;
    use FfvStep::*;
    use FfvZone::*;
    let fanatic = || bf(UnderTest);
    let world = |cards: Vec<FfvCard>| {
        let mut world = vec![fanatic()];
        world.extend(cards);
        world
    };
    let in_graveyard = |cards: Vec<FfvCard>| {
        let mut world = vec![card(UnderTest, 0, Graveyard)];
        world.extend(cards);
        world
    };
    let eternalize_mana = || vec![mana(ColoredMana::Colorless, 2), mana(ColoredMana::Green, 2)];
    let eternalize = || ActivateFromGraveyard {
        index: 0,
        ability: 2,
        player: 0,
    };
    vec![
        (
            "taps-for-green",
            scenario(world(vec![]), vec![activate(0, 0, vec![])], World(0)),
            vec!["effect.add-mana", "cost.tap"],
        ),
        (
            "ferocious-needs-a-power-four-creature",
            scenario(world(vec![]), vec![activate(0, 1, vec![])], World(0)),
            vec!["condition.ferocious", "fail-closed.condition"],
        ),
        (
            "ferocious-with-power-exactly-four",
            scenario(
                world(vec![bf(Ogre)]),
                vec![activate(0, 1, vec![])],
                World(0),
            ),
            vec!["condition.ferocious", "quantity.four"],
        ),
        (
            "ferocious-not-with-power-three",
            scenario(
                world(vec![bf(Giant)]),
                vec![activate(0, 1, vec![])],
                World(0),
            ),
            vec!["condition.ferocious", "boundary.power"],
        ),
        (
            "ferocious-ignores-opponents-creatures",
            scenario(
                world(vec![theirs(Ogre, Battlefield)]),
                vec![activate(0, 1, vec![])],
                World(0),
            ),
            vec!["condition.ferocious", "filter.controller"],
        ),
        (
            "ferocious-with-the-flail-boost",
            scenario(
                world(vec![bf(Flail), bf(Knight)]),
                vec![
                    mana(ColoredMana::Colorless, 2),
                    activate(1, 2, vec![0]),
                    Resolve,
                    activate(0, 1, vec![]),
                ],
                World(0),
            ),
            vec!["condition.ferocious", "characteristics.current-power"],
        ),
        (
            "tapped-fanatic-cannot-tap-again",
            scenario(
                world(vec![bf(Ogre)]),
                vec![activate(0, 0, vec![]), activate(0, 1, vec![])],
                World(0),
            ),
            vec!["cost.tap"],
        ),
        (
            "summoning-sick-fanatic-cannot-tap",
            scenario(
                vec![hand(UnderTest), bf(Ogre)],
                vec![Put(0), activate(0, 0, vec![])],
                World(0),
            ),
            vec!["rule.summoning-sickness"],
        ),
        (
            "eternalize-uses-the-stack-and-exiles",
            scenario(
                in_graveyard(vec![]),
                steps(&[&eternalize_mana(), &[eternalize()]]),
                FfvProbe::None,
            ),
            vec!["stack", "cost.exile-from-graveyard", "cost.mana"],
        ),
        (
            "eternalize-creates-a-4-4-black-zombie-copy",
            scenario(
                in_graveyard(vec![]),
                steps(&[&eternalize_mana(), &[eternalize(), ResolveAll]]),
                CopyToken,
            ),
            vec![
                "effect.token-copy",
                "copy.power-toughness",
                "copy.zombie",
                "copy.no-mana-cost",
            ],
        ),
        (
            "eternalize-needs-the-full-cost",
            scenario(
                in_graveyard(vec![]),
                vec![
                    mana(ColoredMana::Colorless, 1),
                    mana(ColoredMana::Green, 2),
                    eternalize(),
                ],
                FfvProbe::None,
            ),
            vec!["cost.mana"],
        ),
        (
            "eternalize-needs-green",
            scenario(
                in_graveyard(vec![]),
                vec![mana(ColoredMana::Colorless, 4), eternalize()],
                FfvProbe::None,
            ),
            vec!["cost.mana", "color.green"],
        ),
        (
            "eternalize-needs-two-green",
            scenario(
                in_graveyard(vec![]),
                vec![
                    mana(ColoredMana::Colorless, 3),
                    mana(ColoredMana::Green, 1),
                    eternalize(),
                ],
                FfvProbe::None,
            ),
            vec!["cost.mana", "color.green"],
        ),
        (
            "eternalize-not-during-upkeep",
            scenario(
                in_graveyard(vec![]),
                steps(&[&[Upkeep], &eternalize_mana(), &[eternalize()]]),
                FfvProbe::None,
            ),
            vec!["timing.sorcery"],
        ),
        (
            "eternalize-not-on-an-opponents-turn",
            scenario(
                in_graveyard(vec![]),
                steps(&[&[EndTurn], &eternalize_mana(), &[eternalize()]]),
                FfvProbe::None,
            ),
            vec!["timing.sorcery"],
        ),
        (
            "eternalize-not-with-a-nonempty-stack",
            scenario(
                in_graveyard(vec![hand(Insight)]),
                steps(&[
                    &[CastInstant {
                        index: 1,
                        player: 0,
                    }],
                    &eternalize_mana(),
                    &[eternalize()],
                ]),
                FfvProbe::None,
            ),
            vec!["timing.sorcery"],
        ),
        (
            "eternalize-not-from-the-battlefield",
            scenario(
                world(vec![]),
                steps(&[&eternalize_mana(), &[activate(0, 2, vec![])]]),
                World(0),
            ),
            vec!["zone.graveyard"],
        ),
        (
            "eternalize-not-from-the-hand",
            scenario(
                vec![hand(UnderTest)],
                steps(&[&eternalize_mana(), &[eternalize()]]),
                FfvProbe::None,
            ),
            vec!["zone.graveyard"],
        ),
        (
            "eternalize-only-from-your-own-graveyard",
            scenario(
                vec![theirs(UnderTest, Graveyard)],
                steps(&[&eternalize_mana(), &[eternalize()]]),
                FfvProbe::None,
            ),
            vec!["zone.graveyard", "filter.owner"],
        ),
        (
            "eternalize-only-once",
            scenario(
                in_graveyard(vec![]),
                steps(&[
                    &eternalize_mana(),
                    &[eternalize(), ResolveAll],
                    &eternalize_mana(),
                    &[eternalize()],
                ]),
                CopyToken,
            ),
            vec!["cost.exile-from-graveyard"],
        ),
        (
            "card-leaving-exile-still-eternalizes",
            scenario(
                in_graveyard(vec![]),
                steps(&[&eternalize_mana(), &[eternalize(), Bounce(0), ResolveAll]]),
                CopyToken,
            ),
            vec!["effect.token-copy", "duration.last-known"],
        ),
        (
            "opponent-eternalizes-under-their-control",
            FfvScenario {
                players: 2,
                world: vec![theirs(UnderTest, Graveyard)],
                steps: vec![
                    EndTurn,
                    FfvStep::AddMana {
                        player: 1,
                        color: ColoredMana::Colorless,
                        amount: 2,
                    },
                    FfvStep::AddMana {
                        player: 1,
                        color: ColoredMana::Green,
                        amount: 2,
                    },
                    ActivateFromGraveyard {
                        index: 0,
                        ability: 2,
                        player: 1,
                    },
                    ResolveAll,
                ],
                probe: CopyToken,
            },
            vec!["effect.token-copy", "controller.owner"],
        ),
        (
            "eternalized-token-is-ferocious-by-itself",
            scenario(
                in_graveyard(vec![]),
                steps(&[
                    &eternalize_mana(),
                    &[
                        eternalize(),
                        ResolveAll,
                        EndTurn,
                        EndTurn,
                        ActivateCopyToken {
                            ability: 1,
                            player: 0,
                        },
                    ],
                ]),
                CopyToken,
            ),
            vec!["condition.ferocious", "copy.power-toughness"],
        ),
        (
            "eternalized-token-is-summoning-sick",
            scenario(
                in_graveyard(vec![]),
                steps(&[
                    &eternalize_mana(),
                    &[
                        eternalize(),
                        ResolveAll,
                        ActivateCopyToken {
                            ability: 0,
                            player: 0,
                        },
                    ],
                ]),
                CopyToken,
            ),
            vec!["rule.summoning-sickness", "effect.token-copy"],
        ),
        (
            "eternalized-token-triggers-vaultborn",
            scenario(
                in_graveyard(vec![bf(Vaultborn), lib(Forest)]),
                steps(&[&eternalize_mana(), &[eternalize(), ResolveAll]]),
                CopyToken,
            ),
            vec!["copy.power-toughness", "trigger.enters"],
        ),
        (
            "fanatic-entering-does-not-trigger-vaultborn",
            scenario(
                vec![hand(UnderTest), bf(Vaultborn), lib(Forest)],
                vec![Put(0)],
                World(0),
            ),
            vec!["boundary.power"],
        ),
    ]
}

fn vaultborn_cases() -> Vec<Case> {
    use FfvProbe::{CopyToken, World};
    use FfvRole::*;
    use FfvStep::*;
    use FfvZone::*;
    let library = || vec![lib(Forest), lib(Forest), lib(Forest)];
    let world = |first: FfvCard, cards: Vec<FfvCard>| {
        let mut world = vec![first];
        world.extend(cards);
        world.extend(library());
        world
    };
    let on_battlefield = |cards: Vec<FfvCard>| world(bf(UnderTest), cards);
    // World 1 is Beast Within in player 0's hand, cast on world `target`.
    let destroy = |target: usize| CastTargeting {
        index: 1,
        player: 0,
        target: FfvTarget::World(target),
    };
    vec![
        (
            "cast-triggers-itself",
            scenario(
                world(hand(UnderTest), vec![]),
                vec![
                    mana(ColoredMana::Colorless, 5),
                    mana(ColoredMana::Green, 2),
                    FfvStep::Cast {
                        index: 0,
                        player: 0,
                    },
                    ResolveAll,
                ],
                World(0),
            ),
            vec!["trigger.enters-this", "effect.gain-life", "effect.draw"],
        ),
        (
            "entering-puts-its-trigger-on-the-stack",
            scenario(world(hand(UnderTest), vec![]), vec![Put(0)], World(0)),
            vec!["trigger.enters-this", "stack"],
        ),
        (
            "put-onto-the-battlefield-triggers-itself",
            scenario(
                world(hand(UnderTest), vec![]),
                vec![Put(0), ResolveAll],
                World(0),
            ),
            vec!["trigger.enters-this", "effect.gain-life", "effect.draw"],
        ),
        (
            "another-power-four-creature-triggers",
            scenario(
                on_battlefield(vec![hand(Ogre)]),
                vec![Put(1), ResolveAll],
                World(0),
            ),
            vec!["trigger.enters-another", "boundary.power"],
        ),
        (
            "power-three-does-not-trigger",
            scenario(
                on_battlefield(vec![hand(Giant)]),
                vec![Put(1), ResolveAll],
                World(0),
            ),
            vec!["trigger.enters-another", "boundary.power"],
        ),
        (
            "opponents-creature-does-not-trigger",
            scenario(
                on_battlefield(vec![theirs(Ogre, Hand)]),
                vec![Put(1), ResolveAll],
                World(0),
            ),
            vec!["trigger.enters-another", "filter.controller"],
        ),
        (
            "two-tyrants-both-trigger",
            scenario(
                on_battlefield(vec![hand(UnderTest)]),
                vec![Put(1), ResolveAll],
                World(0),
            ),
            vec!["trigger.enters-this", "trigger.enters-another"],
        ),
        (
            "abilities-removed-tyrant-does-not-trigger",
            scenario(
                on_battlefield(vec![hand(Ogre)]),
                vec![RemoveAbilities(0), Put(1), ResolveAll],
                World(0),
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "has-trample",
            scenario(on_battlefield(vec![]), vec![], World(0)),
            vec!["keyword.trample"],
        ),
        (
            "draw-from-an-empty-library-still-gains-life",
            scenario(vec![hand(UnderTest)], vec![Put(0), ResolveAll], World(0)),
            vec!["effect.gain-life", "effect.draw", "quantity.library-size"],
        ),
        (
            "dies-trigger-uses-the-stack",
            scenario(
                on_battlefield(vec![hand(BeastWithin)]),
                vec![destroy(0), Resolve],
                FfvProbe::None,
            ),
            vec!["trigger.dies", "stack"],
        ),
        (
            "dies-creates-an-artifact-token-copy",
            scenario(
                on_battlefield(vec![hand(BeastWithin)]),
                vec![destroy(0), ResolveAll],
                CopyToken,
            ),
            vec![
                "trigger.dies",
                "effect.token-copy",
                "copy.artifact",
                "trigger.enters-this",
            ],
        ),
        (
            "token-copy-dying-creates-nothing",
            scenario(
                on_battlefield(vec![hand(BeastWithin), hand(BeastWithin)]),
                vec![
                    destroy(0),
                    ResolveAll,
                    FfvStep::CastTargeting {
                        index: 2,
                        player: 0,
                        target: FfvTarget::CopyToken,
                    },
                    ResolveAll,
                ],
                CopyToken,
            ),
            vec!["condition.not-token"],
        ),
        (
            "exiled-tyrant-creates-nothing",
            scenario(on_battlefield(vec![]), vec![Exile(0)], FfvProbe::None),
            vec!["trigger.dies", "zone.graveyard"],
        ),
        (
            "bounced-tyrant-creates-nothing",
            scenario(on_battlefield(vec![]), vec![Bounce(0)], FfvProbe::None),
            vec!["trigger.dies", "zone.graveyard"],
        ),
        (
            "abilities-removed-tyrant-creates-nothing",
            scenario(
                on_battlefield(vec![hand(BeastWithin)]),
                vec![RemoveAbilities(0), destroy(0), ResolveAll],
                FfvProbe::None,
            ),
            vec!["effect.ability-removal", "trigger.dies"],
        ),
        (
            "copy-triggers-another-tyrant",
            scenario(
                on_battlefield(vec![hand(BeastWithin), bf(UnderTest)]),
                vec![destroy(0), ResolveAll],
                World(2),
            ),
            vec!["trigger.enters-another", "effect.token-copy"],
        ),
        (
            "opponents-tyrant-copy-is-theirs",
            scenario(
                world(theirs(UnderTest, Battlefield), vec![hand(BeastWithin)]),
                vec![destroy(0), ResolveAll],
                CopyToken,
            ),
            vec!["controller.trigger", "effect.token-copy"],
        ),
        (
            "equipped-tyrant-copy-is-not-equipped",
            scenario(
                on_battlefield(vec![hand(BeastWithin), bf(Flail)]),
                vec![
                    mana(ColoredMana::Colorless, 2),
                    activate(2, 2, vec![0]),
                    Resolve,
                    destroy(0),
                    ResolveAll,
                ],
                CopyToken,
            ),
            vec!["copy.no-attachments", "rule.unattach"],
        ),
        (
            "tyrant-with-the-flail-is-boosted",
            scenario(
                on_battlefield(vec![bf(Flail)]),
                vec![
                    mana(ColoredMana::Colorless, 2),
                    activate(1, 2, vec![0]),
                    Resolve,
                ],
                World(0),
            ),
            vec!["effect.boost-equipped"],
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
        Shape::Flail => ("conquerors-flail", flail_cases()),
        Shape::Fanatic => ("fanatic-of-rhonas", fanatic_cases()),
        Shape::Vaultborn => ("vaultborn-tyrant", vaultborn_cases()),
        Shape::Skullclamp => ("skullclamp", skullclamp_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::FlailFanaticVaultborn { case },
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

fn set_step(
    state: &mut GameState,
    phase: game::Phase,
    step: game::Step,
) -> Result<(), EngineError> {
    state.game.turn.phase = phase;
    state.game.turn.step = step;
    state.sync_zone_counts()
}

fn targets_of(
    state: &GameState,
    world: &[game::CardInstanceId],
    targets: &[usize],
) -> Result<Vec<u32>, EngineError> {
    targets
        .iter()
        .map(|index| state.legacy_object_id(world[*index]))
        .collect()
}

fn move_card(
    state: &mut GameState,
    card: game::CardInstanceId,
    zone: game::Zone,
) -> Result<(), EngineError> {
    state
        .game
        .move_card(card, zone)
        .map_err(EngineError::Game)?;
    state.sync_zone_counts()
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &FfvScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            FfvZone::Battlefield => game::Zone::Battlefield,
            FfvZone::Hand => game::Zone::Hand(player(entry.owner)),
            FfvZone::Library => game::Zone::Library(player(entry.owner)),
            FfvZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = if entry.role == FfvRole::RabbitToken {
            let token = TokenDefinition::rabbit();
            let id = state
                .game
                .create_token(token.name.clone(), player(entry.owner))
                .map_err(EngineError::Game)?;
            state.definitions.insert(id, definition);
            state.token_definitions.insert(id, token);
            state.sync_zone_counts()?;
            id
        } else {
            state.register_card(definition, entry.owner, zone)?
        };
        if entry.zone == FfvZone::Battlefield {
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
            FfvStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            FfvStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            FfvStep::Cast { index, player } => state
                .cast_permanent_paying_mana(world[*index], *player)
                .err(),
            FfvStep::CastInstant { index, player } => {
                state.cast_spell(world[*index], *player).err()
            }
            FfvStep::CastTargeting {
                index,
                player,
                target,
            } => {
                let target = match target {
                    FfvTarget::World(index) => world[*index],
                    FfvTarget::CopyToken => last_copy_token(state).ok_or(EngineError::Game(
                        game::GameError::InvariantViolation("no copy token".into()),
                    ))?,
                };
                let targets = vec![state.legacy_object_id(target)?];
                state
                    .cast_spell_with_choice(world[*index], *player, ModeChoice { mode: 0, targets })
                    .err()
            }
            FfvStep::Activate {
                index,
                ability,
                player,
                targets,
            } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                let targets = targets_of(state, world, targets)?;
                state
                    .activate(&definition, *ability, *player, id, &[], &targets, None)
                    .err()
            }
            FfvStep::ActivateCopyToken { ability, player } => {
                let token = last_copy_token(state).ok_or(EngineError::Game(
                    game::GameError::InvariantViolation("no copy token".into()),
                ))?;
                let definition = state.effective_definition(token)?;
                let id = state.legacy_object_id(token)?;
                state
                    .activate(&definition, *ability, *player, id, &[], &[], None)
                    .err()
            }
            FfvStep::ActivateFromGraveyard {
                index,
                ability,
                player,
            } => state
                .activate_from_graveyard(world[*index], *ability, *player)
                .err(),
            FfvStep::Resolve => state.resolve_top(None).err(),
            FfvStep::ResolveAll => {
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
            FfvStep::Exile(index) => {
                move_card(state, world[*index], game::Zone::Exile)?;
                None
            }
            FfvStep::Destroy(index) => {
                let owner = player(case.world[*index].owner);
                move_card(state, world[*index], game::Zone::Graveyard(owner))?;
                state.queue_pending_dies_triggers().err()
            }
            FfvStep::Bounce(index) => {
                let owner = player(case.world[*index].owner);
                move_card(state, world[*index], game::Zone::Hand(owner))?;
                None
            }
            FfvStep::RemoveAbilities(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            FfvStep::Tap(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .tapped = true;
                state.sync_zone_counts()?;
                None
            }
            FfvStep::Upkeep => {
                set_step(state, game::Phase::Beginning, game::Step::Upkeep)?;
                state.begin_step(TriggerEvent::Upkeep).err()
            }
            FfvStep::EndTurn => {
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

/// The token from the last `Event::TokenCopyCreated`.
fn last_copy_token(state: &GameState) -> Option<game::CardInstanceId> {
    state.events.iter().rev().find_map(|event| match event {
        Event::TokenCopyCreated(token, _) => Some(*token),
        _ => None,
    })
}

/// The probed permanent's characteristics, if it is on the battlefield.
fn probe(
    state: &GameState,
    case: &FfvScenario,
    world: &[game::CardInstanceId],
) -> Option<PermanentCharacteristics> {
    let card = match case.probe {
        FfvProbe::None => return None,
        FfvProbe::World(index) => *world.get(index)?,
        FfvProbe::CopyToken => last_copy_token(state)?,
    };
    if state.game.zone_of(card).ok()? != game::Zone::Battlefield {
        return None;
    }
    let id = state.legacy_object_id(card).ok()?;
    state
        .characteristics_for(&state.registered_sources(), id)
        .ok()
}

pub(super) fn execute(card: &CardDefinition, case: &FfvScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            let characteristics = probe(&state, case, &world);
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

    fn flail() -> CardDefinition {
        crate::generated::conquerors_flail::definition().clone()
    }

    fn fanatic() -> CardDefinition {
        crate::generated::fanatic_of_rhonas::definition().clone()
    }

    fn vaultborn() -> CardDefinition {
        crate::generated::vaultborn_tyrant::definition().clone()
    }

    fn skullclamp() -> CardDefinition {
        crate::generated::skullclamp::definition().clone()
    }

    fn expected(card: &CardDefinition, id: &str) -> crate::scenario::ScenarioSnapshot {
        generate_scenarios(card)
            .into_iter()
            .find(|scenario| scenario.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .expected
    }

    #[test]
    fn scenarios_pass_and_every_mutation_is_killed() {
        for (card, minimum_scenarios, minimum_mutations) in [
            (flail(), 29, 10),
            (fanatic(), 25, 12),
            (vaultborn(), 20, 12),
            (skullclamp(), 19, 14),
        ] {
            let scenarios = generate_scenarios(&card);
            let family = scenarios
                .iter()
                .filter(|scenario| {
                    matches!(
                        scenario.action,
                        ScenarioAction::FlailFanaticVaultborn { .. }
                    )
                })
                .count();
            assert!(family >= minimum_scenarios, "{} {family}", card.name);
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
    fn key_semantics_match_xmage() {
        // Flail: +1/+1 per color among your permanents; opponents can't cast on your turn.
        let boosted = expected(
            &flail(),
            "conquerors-flail-two-colors-from-a-multicolored-permanent",
        );
        assert_eq!(boosted.permanent_power, Some(5));
        let prohibited = expected(
            &flail(),
            "conquerors-flail-opponent-cannot-cast-during-your-turn",
        );
        assert_eq!(
            prohibited.activation_error.as_deref(),
            Some("SpellCastProhibited")
        );
        let own_turn = expected(
            &flail(),
            "conquerors-flail-opponent-can-cast-on-their-own-turn",
        );
        assert_eq!(own_turn.activation_error, None);
        // Fanatic: Ferocious adds four, eternalize makes a 4/4 Zombie copy.
        let ferocious = expected(
            &fanatic(),
            "fanatic-of-rhonas-ferocious-with-power-exactly-four",
        );
        assert_eq!(ferocious.mana, vec![(ColoredMana::Green, 4)]);
        let eternalized = expected(
            &fanatic(),
            "fanatic-of-rhonas-eternalize-creates-a-4-4-black-zombie-copy",
        );
        assert_eq!(
            (eternalized.permanent_power, eternalized.permanent_toughness),
            (Some(4), Some(4))
        );
        assert_eq!(
            eternalized.permanent_subtypes.last(),
            Some(&Subtype::Named("ZOMBIE".into()))
        );
        // Vaultborn: self-trigger gains 3 and draws; the dies copy is an artifact creature.
        let entered = expected(&vaultborn(), "vaultborn-tyrant-cast-triggers-itself");
        assert_eq!((entered.life_totals[0], entered.hand_cards), (43, 1));
        let copy = expected(
            &vaultborn(),
            "vaultborn-tyrant-dies-creates-an-artifact-token-copy",
        );
        assert_eq!(
            copy.permanent_card_types,
            vec![CardType::Artifact, CardType::Creature]
        );
        let token = expected(
            &vaultborn(),
            "vaultborn-tyrant-token-copy-dying-creates-nothing",
        );
        assert_eq!(token.permanent_power, None);
        let exiled = expected(
            &vaultborn(),
            "vaultborn-tyrant-exiled-tyrant-creates-nothing",
        );
        assert_eq!(exiled.permanent_power, None);
    }

    #[test]
    fn skullclamp_key_semantics_match_xmage() {
        let card = skullclamp();
        let pt = |id: &str| {
            let snapshot = expected(&card, &format!("skullclamp-{id}"));
            (snapshot.permanent_power, snapshot.permanent_toughness)
        };
        let hand = |id: &str| expected(&card, &format!("skullclamp-{id}")).hand_cards;
        // +1/-1 on the equipped creature only while attached and with abilities.
        assert_eq!(pt("equip-gives-plus-one-minus-one"), (Some(3), Some(1)));
        assert_eq!(pt("equip-boost-on-a-three-three"), (Some(4), Some(2)));
        assert_eq!(pt("unequipped-creature-is-not-boosted"), (Some(2), Some(2)));
        assert_eq!(
            pt("without-abilities-equipped-is-not-boosted"),
            (Some(2), Some(2))
        );
        assert_eq!(pt("re-equip-after-death"), (Some(4), Some(2)));
        assert_eq!(
            pt("moved-equipment-ignores-the-first-creature"),
            (Some(4), Some(2))
        );
        assert_eq!(pt("equip-uses-the-stack"), (Some(2), Some(2)));
        assert_eq!(pt("equip-needs-one-mana"), (Some(2), Some(2)));
        // An equipped 1-toughness token dies to the SBA; its trigger draws two.
        let token = expected(
            &card,
            "skullclamp-equipped-one-toughness-token-dies-and-draws-two",
        );
        assert_eq!((token.permanent_power, token.stack_depth), (None, 1));
        assert_eq!(hand("token-death-trigger-resolves-drawing-two"), 2);
        assert_eq!(hand("equipped-creature-destroyed-draws-two"), 2);
        assert_eq!(
            expected(&card, "skullclamp-equipped-dies-trigger-uses-the-stack").stack_depth,
            1
        );
        // No draw: another creature dies, the equipped one leaves without dying, the
        // Equipment lost its abilities, the Equipment moved, or it left first.
        for id in [
            "unequipped-creature-dying-draws-nothing",
            "exiled-equipped-creature-draws-nothing",
            "bounced-equipped-creature-draws-nothing",
            "moved-equipment-ignores-the-first-creature",
            "without-abilities-no-boost-and-no-draw",
            "equipment-destroyed-first-then-creature-draws-nothing",
        ] {
            let snapshot = expected(&card, &format!("skullclamp-{id}"));
            assert_eq!(snapshot.stack_depth, 0, "{id}");
            let drawn = snapshot.hand_cards;
            let bounced = usize::from(id.starts_with("bounced"));
            assert_eq!(drawn, bounced, "{id}");
        }
        assert!(
            expected(
                &card,
                "skullclamp-equip-cannot-target-an-opponents-creature"
            )
            .activation_error
            .is_some()
        );
        assert!(
            expected(&card, "skullclamp-equip-not-during-upkeep")
                .activation_error
                .is_some()
        );
    }

    #[test]
    fn unsupported_shapes_fail_closed_to_the_definition_only() {
        let mut cards = Vec::new();
        for base in [flail(), fanatic(), vaultborn(), skullclamp()] {
            let mut extra = base.clone();
            extra.abilities.push(base.abilities[2].clone());
            cards.push(extra);
            let mut changed = base.clone();
            changed.card_types.push(CardType::Enchantment);
            cards.push(changed);
            let mut legendary = base.clone();
            legendary.supertypes.push(Supertype::Legendary);
            cards.push(legendary);
            let mut reordered = base.clone();
            reordered.abilities.swap(0, 2);
            cards.push(reordered);
        }
        for card in cards {
            // Not exactly one of the three shapes: validation fails, or no family scenario
            // is generated.
            if card.validate().is_ok() {
                assert!(
                    generate_scenarios(&card).iter().all(|scenario| !matches!(
                        scenario.action,
                        ScenarioAction::FlailFanaticVaultborn { .. }
                    )),
                    "{:?}",
                    card.abilities
                );
            } else {
                assert!(shape(&card).is_none(), "{:?}", card.abilities);
            }
        }
    }
}
