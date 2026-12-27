//! Executed scenarios for Belbe's Portal, Moonsilver Key, and Mystic Forge, each run in a
//! registered world (real card instances with definitions) through the engine's real paths,
//! with every choice an explicit validated answer:
//!
//! - Belbe's Portal (`ir::is_belbes_portal_card`): as it enters (put or cast), the queued
//!   creature-type answer (`GameState::queue_creature_type_choice`) is required and must be one
//!   of XMage's creature types (constant or description); a new entry chooses again. `{3},
//!   {T}` puts its ability on the stack; `GameState::resolve_top_with_chosen_type_put` declines
//!   or puts one creature card from the controller's hand whose printed subtypes include the
//!   card's latest chosen type (every subtype of a multi-subtype creature counts; a noncreature
//!   card of that type, a card elsewhere, or another type is illegal). Changeling is not
//!   representable in the IR, so printed subtypes are exact.
//! - Moonsilver Key (`ir::is_moonsilver_key_card`): `{1}, {T}, sacrifice` puts the search on
//!   the stack; on resolution at most one basic land card or artifact card with a mana ability
//!   goes to the hand (revealed), then the library is shuffled. A nonbasic non-artifact land,
//!   an artifact without a mana ability, or a creature is illegal; an artifact whose mana
//!   abilities cannot be classified fails closed; fail to find is legal.
//! - Mystic Forge (`ir::is_mystic_forge_card`): while it is on the battlefield with its
//!   abilities, its controller may cast the top card of their library if it is a nonland
//!   artifact or colorless card, paying its cost with sorcery timing; lands on top are never
//!   playable, a card with no mana cost is never castable this way (XMage refuses empty
//!   mana costs), instants/sorceries, {X} costs, and Auras fail closed. `{T}, Pay 1 life` exiles
//!   the top card (none from an empty library), which reveals the next one.
//!
//! Library cards register in world order, so the last `Library` card of a player is on top.
//! The whole shared game, every engine event, the stack depth, the life totals, and the mana
//! pool are snapshotted, so each mutation is killed by executed behavior. Unsupported shapes
//! fail closed: `generate` returns `None`, which leaves only the definition scenario.

use super::*;
use crate::game::LibrarySearchChoice;
use crate::ir::{Subtype, Supertype, TriggerEvent};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PkfZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PkfRole {
    /// The card under test itself (the scenario's possibly mutated definition).
    UnderTest,
    /// Basic Forest: "{T}: Add {G}."
    Forest,
    /// "Ruined Outpost", a nonbasic land: "{T}: Add {C}."
    Outpost,
    /// "Seat of Tests", an artifact land: "{T}: Add {U}."
    ArtifactLand,
    /// "Mana Pebble", {1} artifact: "{T}: Add {C}."
    ManaRock,
    /// "Colorless Trinket", {2} artifact with no abilities.
    Trinket,
    /// "Odd Battery", {2} artifact whose "{T}: Add {C}." is an activated ability that is not a
    /// mana ability as modeled (its mana ability status cannot be classified).
    OddBattery,
    /// "Goblin Raider", {1}{R} creature — Goblin 2/2.
    Goblin,
    /// "Goblin Brawler", {2}{R} creature — Goblin Warrior 3/2.
    GoblinWarrior,
    /// "Elf Scout", {G} creature — Elf 1/1.
    Elf,
    /// "Field Rabbit", {W} creature — Rabbit 1/1 (the built-in `Subtype::Rabbit`).
    Rabbit,
    /// "Goblin Banner", {2} artifact — Goblin (a noncreature card of the type).
    GoblinBanner,
    /// "Grizzly Bears", {1}{G} creature — Bear 2/2 (colored, not an artifact).
    Bears,
    /// "Red Contraption", {1}{R} artifact (colored artifact).
    RedArtifact,
    /// "Hollow Titan", {3} creature — Eldrazi 3/3 (colorless, not an artifact).
    Eldrazi,
    /// "Glass Insight", {1} instant: "Draw a card." (colorless instant).
    ColorlessInstant,
    /// "Expanding Orb", {X} artifact.
    XArtifact,
    /// "Costless Relic", an artifact with no mana cost at all (not {0}).
    CostlessArtifact,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PkfCard {
    pub role: PkfRole,
    pub owner: usize,
    pub zone: PkfZone,
}

/// One scripted action. Indexes are world indexes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PkfStep {
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// Queue the answer to the next as-enters creature-type choice.
    ChooseType(Subtype),
    /// Put world card `index` from its owner's hand onto the battlefield (not cast).
    Put(usize),
    /// Player casts world permanent `index` (from hand or the top of their library), paying
    /// its whole cost from their pool.
    Cast {
        index: usize,
        player: usize,
    },
    /// Player casts world instant `index` (from hand or the top of their library).
    CastInstant {
        index: usize,
        player: usize,
    },
    /// Player plays world land `index`.
    PlayLand {
        index: usize,
        player: usize,
    },
    /// Player activates ability `ability` of world permanent `index`.
    Activate {
        index: usize,
        ability: usize,
        player: usize,
    },
    /// Resolve the top stack object with no choices (a search takes the first legal card).
    Resolve,
    /// Resolve the whole stack with no choices.
    ResolveAll,
    /// Resolve the top Belbe's Portal ability: `None` declines, `Some(index)` puts that card.
    PortalPut(Option<usize>),
    /// Resolve the top search: `None` fails to find, `Some(indexes)` selects those cards.
    Search(Option<Vec<usize>>),
    /// Move world card `index` to exile.
    Exile(usize),
    /// Return world permanent `index` to its owner's hand.
    Bounce(usize),
    RemoveAbilities(usize),
    /// Tap world permanent `index`.
    Tap(usize),
    /// The active player's upkeep (not a main phase).
    Upkeep,
    /// End the turn (the next player becomes active, in their precombat main phase).
    EndTurn,
}

#[derive(Clone, Debug)]
pub struct PkfScenario {
    pub players: usize,
    pub world: Vec<PkfCard>,
    pub steps: Vec<PkfStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Portal,
    Key,
    Forge,
}

/// True if the ability belongs to this family (in any shape).
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_portal_key_forge_family_part(ability)
}

/// The card's shape, `Some(None)` if it has no family part, or `None` if a family part has an
/// unsupported shape.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    if crate::ir::is_belbes_portal_card(card) {
        return Some(Some(Shape::Portal));
    }
    if crate::ir::is_moonsilver_key_card(card) {
        return Some(Some(Shape::Key));
    }
    if crate::ir::is_mystic_forge_card(card) {
        return Some(Some(Shape::Forge));
    }
    // Cavern of Souls' and Three Tree City's creature-type choice belongs to
    // `conditional_mana`.
    if crate::ir::is_conditional_mana_card(card) {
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
    subtypes: Vec<Subtype>,
    power: i32,
    toughness: i32,
    abilities: Vec<Ability>,
) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types: types,
        subtypes,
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

fn tap_for(kind: AbilityKind, mana: ManaSymbol) -> Ability {
    plain(
        kind,
        Cost::TapSource,
        vec![Effect::AddMana { mana, amount: 1 }],
    )
}

fn named(name: &str) -> Subtype {
    Subtype::Named(name.into())
}

fn role_definition(card: &CardDefinition, role: PkfRole) -> CardDefinition {
    use CardType::{Artifact, Creature, Instant, Land};
    use ManaSymbol::{Generic, Green, Red, White};
    match role {
        PkfRole::UnderTest => card.clone(),
        PkfRole::Forest => {
            let mut forest = definition_of(
                "Forest",
                vec![Land],
                vec![],
                vec![Subtype::Forest],
                0,
                0,
                vec![tap_for(AbilityKind::Mana, Green)],
            );
            forest.supertypes = vec![Supertype::Basic];
            forest
        }
        PkfRole::Outpost => definition_of(
            "Ruined Outpost",
            vec![Land],
            vec![],
            vec![],
            0,
            0,
            vec![tap_for(AbilityKind::Mana, ManaSymbol::Colorless)],
        ),
        PkfRole::ArtifactLand => definition_of(
            "Seat of Tests",
            vec![Artifact, Land],
            vec![],
            vec![],
            0,
            0,
            vec![tap_for(AbilityKind::Mana, ManaSymbol::Blue)],
        ),
        PkfRole::ManaRock => definition_of(
            "Mana Pebble",
            vec![Artifact],
            vec![Generic(1)],
            vec![],
            0,
            0,
            vec![tap_for(AbilityKind::Mana, ManaSymbol::Colorless)],
        ),
        PkfRole::Trinket => definition_of(
            "Colorless Trinket",
            vec![Artifact],
            vec![Generic(2)],
            vec![],
            0,
            0,
            vec![],
        ),
        PkfRole::OddBattery => definition_of(
            "Odd Battery",
            vec![Artifact],
            vec![Generic(2)],
            vec![],
            0,
            0,
            vec![tap_for(AbilityKind::Activated, ManaSymbol::Colorless)],
        ),
        PkfRole::Goblin => definition_of(
            "Goblin Raider",
            vec![Creature],
            vec![Generic(1), Red],
            vec![named("GOBLIN")],
            2,
            2,
            vec![],
        ),
        PkfRole::GoblinWarrior => definition_of(
            "Goblin Brawler",
            vec![Creature],
            vec![Generic(2), Red],
            vec![named("GOBLIN"), Subtype::Warrior],
            3,
            2,
            vec![],
        ),
        PkfRole::Elf => definition_of(
            "Elf Scout",
            vec![Creature],
            vec![Green],
            vec![named("ELF")],
            1,
            1,
            vec![],
        ),
        PkfRole::Rabbit => definition_of(
            "Field Rabbit",
            vec![Creature],
            vec![White],
            vec![Subtype::Rabbit],
            1,
            1,
            vec![],
        ),
        PkfRole::GoblinBanner => definition_of(
            "Goblin Banner",
            vec![Artifact],
            vec![Generic(2)],
            vec![named("GOBLIN")],
            0,
            0,
            vec![],
        ),
        PkfRole::Bears => definition_of(
            "Grizzly Bears",
            vec![Creature],
            vec![Generic(1), Green],
            vec![named("BEAR")],
            2,
            2,
            vec![],
        ),
        PkfRole::RedArtifact => definition_of(
            "Red Contraption",
            vec![Artifact],
            vec![Generic(1), Red],
            vec![],
            0,
            0,
            vec![],
        ),
        PkfRole::Eldrazi => definition_of(
            "Hollow Titan",
            vec![Creature],
            vec![Generic(3)],
            vec![named("ELDRAZI")],
            3,
            3,
            vec![],
        ),
        PkfRole::ColorlessInstant => definition_of(
            "Glass Insight",
            vec![Instant],
            vec![Generic(1)],
            vec![],
            0,
            0,
            vec![plain(
                AbilityKind::Spell,
                Cost::None,
                vec![Effect::DrawCards { amount: 1 }],
            )],
        ),
        PkfRole::XArtifact => definition_of(
            "Expanding Orb",
            vec![Artifact],
            vec![ManaSymbol::X],
            vec![],
            0,
            0,
            vec![],
        ),
        PkfRole::CostlessArtifact => definition_of(
            "Costless Relic",
            vec![Artifact],
            vec![],
            vec![],
            0,
            0,
            vec![],
        ),
    }
}

fn card(role: PkfRole, owner: usize, zone: PkfZone) -> PkfCard {
    PkfCard { role, owner, zone }
}

type Case = (&'static str, PkfScenario, Vec<&'static str>);

fn scenario(world: Vec<PkfCard>, steps: Vec<PkfStep>) -> PkfScenario {
    PkfScenario {
        players: 2,
        world,
        steps,
    }
}

fn mana(color: ColoredMana, amount: u8) -> PkfStep {
    PkfStep::AddMana {
        player: 0,
        color,
        amount,
    }
}

fn activate(index: usize, ability: usize) -> PkfStep {
    PkfStep::Activate {
        index,
        ability,
        player: 0,
    }
}

fn cast(index: usize) -> PkfStep {
    PkfStep::Cast { index, player: 0 }
}

fn steps(parts: &[&[PkfStep]]) -> Vec<PkfStep> {
    parts.iter().flat_map(|part| part.iter().cloned()).collect()
}

fn portal_cases() -> Vec<Case> {
    use PkfRole::*;
    use PkfStep::*;
    use PkfZone::*;
    let portal = || card(UnderTest, 0, Hand);
    let hand = |role| card(role, 0, Hand);
    let goblin_type = || ChooseType(named("GOBLIN"));
    // Portal (world 0) enters choosing Goblin; then {3}, {T}.
    let enter = || vec![goblin_type(), Put(0)];
    let activation = || vec![mana(ColoredMana::Colorless, 3), activate(0, 1)];
    let world = |cards: Vec<PkfCard>| {
        let mut world = vec![portal()];
        world.extend(cards);
        world
    };
    vec![
        (
            "enters-choosing-a-type",
            scenario(world(vec![hand(Goblin)]), enter()),
            vec!["choice.creature-type", "zone.battlefield"],
        ),
        (
            "enters-without-a-choice-fails-closed",
            scenario(world(vec![hand(Goblin)]), vec![Put(0)]),
            vec!["choice.creature-type", "fail-closed.choice"],
        ),
        (
            "land-type-choice-rejected",
            scenario(world(vec![]), vec![ChooseType(Subtype::Forest), Put(0)]),
            vec!["choice.creature-type", "choice.validated"],
        ),
        (
            "unknown-type-choice-rejected",
            scenario(world(vec![]), vec![ChooseType(named("NOT_A_TYPE")), Put(0)]),
            vec!["choice.creature-type", "choice.validated"],
        ),
        (
            "cast-portal-chooses-as-it-enters",
            scenario(
                world(vec![hand(Goblin)]),
                vec![
                    goblin_type(),
                    mana(ColoredMana::Colorless, 5),
                    cast(0),
                    ResolveAll,
                ],
            ),
            vec!["choice.creature-type", "cost.paid"],
        ),
        (
            "cast-portal-without-a-choice-fails-closed",
            scenario(
                world(vec![]),
                vec![mana(ColoredMana::Colorless, 5), cast(0), ResolveAll],
            ),
            vec!["choice.creature-type", "fail-closed.choice"],
        ),
        (
            "activation-uses-the-stack",
            scenario(world(vec![hand(Goblin)]), steps(&[&enter(), &activation()])),
            vec!["stack", "cost.tap", "cost.mana"],
        ),
        (
            "puts-a-creature-of-the-chosen-type",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &activation(), &[PortalPut(Some(1))]]),
            ),
            vec!["effect.put-onto-battlefield", "filter.chosen-type"],
        ),
        (
            "description-name-choice-matches",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[
                    &[ChooseType(named("Goblin")), Put(0)],
                    &activation(),
                    &[PortalPut(Some(1))],
                ]),
            ),
            vec!["choice.creature-type", "filter.chosen-type"],
        ),
        (
            "built-in-subtype-matches",
            scenario(
                world(vec![hand(Rabbit)]),
                steps(&[
                    &[ChooseType(Subtype::Rabbit), Put(0)],
                    &activation(),
                    &[PortalPut(Some(1))],
                ]),
            ),
            vec!["filter.chosen-type"],
        ),
        (
            "may-decline",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &activation(), &[PortalPut(None)]]),
            ),
            vec!["choice.may"],
        ),
        (
            "other-type-rejected",
            scenario(
                world(vec![hand(Goblin), hand(Elf)]),
                steps(&[&enter(), &activation(), &[PortalPut(Some(2))]]),
            ),
            vec!["filter.chosen-type"],
        ),
        (
            "multi-subtype-creature-matches-its-second-type",
            scenario(
                world(vec![hand(GoblinWarrior)]),
                steps(&[
                    &[ChooseType(Subtype::Warrior), Put(0)],
                    &activation(),
                    &[PortalPut(Some(1))],
                ]),
            ),
            vec!["filter.chosen-type", "filter.multi-subtype"],
        ),
        (
            "multi-subtype-creature-matches-its-first-type",
            scenario(
                world(vec![hand(GoblinWarrior)]),
                steps(&[&enter(), &activation(), &[PortalPut(Some(1))]]),
            ),
            vec!["filter.chosen-type", "filter.multi-subtype"],
        ),
        (
            "noncreature-of-the-type-rejected",
            scenario(
                world(vec![hand(GoblinBanner)]),
                steps(&[&enter(), &activation(), &[PortalPut(Some(1))]]),
            ),
            vec!["filter.creature"],
        ),
        (
            "library-card-rejected",
            scenario(
                world(vec![card(Goblin, 0, Library)]),
                steps(&[&enter(), &activation(), &[PortalPut(Some(1))]]),
            ),
            vec!["zone.hand"],
        ),
        (
            "opponents-hand-card-rejected",
            scenario(
                world(vec![card(Goblin, 1, Hand)]),
                steps(&[&enter(), &activation(), &[PortalPut(Some(1))]]),
            ),
            vec!["zone.hand", "filter.controller"],
        ),
        (
            "resolving-without-an-answer-fails-closed",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &activation(), &[Resolve]]),
            ),
            vec!["choice.may", "fail-closed.choice"],
        ),
        (
            "two-mana-cannot-activate",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &[mana(ColoredMana::Colorless, 2), activate(0, 1)]]),
            ),
            vec!["cost.mana"],
        ),
        (
            "tapped-portal-cannot-activate",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &[Tap(0)], &activation()]),
            ),
            vec!["cost.tap"],
        ),
        (
            "abilities-removed-cannot-activate",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &[RemoveAbilities(0)], &activation()]),
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "portal-gone-still-puts-with-its-choice",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &activation(), &[Exile(0), PortalPut(Some(1))]]),
            ),
            vec!["filter.chosen-type", "duration.last-known"],
        ),
        (
            "reentered-portal-chooses-again",
            scenario(
                world(vec![hand(Goblin), hand(Elf)]),
                steps(&[
                    &enter(),
                    &[Bounce(0), ChooseType(named("ELF")), Put(0)],
                    &activation(),
                    &[PortalPut(Some(1))],
                ]),
            ),
            vec!["choice.creature-type", "choice.per-object"],
        ),
        (
            "reentered-portal-puts-its-new-type",
            scenario(
                world(vec![hand(Goblin), hand(Elf)]),
                steps(&[
                    &enter(),
                    &[Bounce(0), ChooseType(named("ELF")), Put(0)],
                    &activation(),
                    &[PortalPut(Some(2))],
                ]),
            ),
            vec!["choice.creature-type", "choice.per-object"],
        ),
        (
            "two-portals-choose-independently",
            scenario(
                vec![portal(), portal(), hand(Goblin), hand(Elf)],
                vec![
                    goblin_type(),
                    Put(0),
                    ChooseType(named("ELF")),
                    Put(1),
                    mana(ColoredMana::Colorless, 3),
                    activate(1, 1),
                    PortalPut(Some(3)),
                ],
            ),
            vec!["choice.per-object", "filter.chosen-type"],
        ),
        (
            "put-creature-was-not-cast",
            scenario(
                world(vec![hand(Goblin)]),
                steps(&[&enter(), &activation(), &[PortalPut(Some(1))]]),
            ),
            vec!["effect.put-onto-battlefield", "rule.not-cast"],
        ),
    ]
}

fn key_cases() -> Vec<Case> {
    use PkfRole::*;
    use PkfStep::*;
    use PkfZone::*;
    let key = || card(UnderTest, 0, Battlefield);
    let lib = |role| card(role, 0, Library);
    let activation = || vec![mana(ColoredMana::Colorless, 1), activate(0, 0)];
    let search = |index: usize| {
        let mut steps = activation();
        steps.push(Search(Some(vec![index])));
        steps
    };
    let world = |cards: Vec<PkfCard>| {
        let mut world = vec![key()];
        world.extend(cards);
        world
    };
    vec![
        (
            "activation-uses-the-stack-and-sacrifices",
            scenario(world(vec![lib(Forest)]), activation()),
            vec!["stack", "cost.sacrifice", "cost.tap", "cost.mana"],
        ),
        (
            "finds-a-basic-land",
            scenario(world(vec![lib(Forest), lib(Trinket)]), search(1)),
            vec!["filter.basic-land", "effect.reveal", "effect.shuffle"],
        ),
        (
            "nonbasic-land-rejected",
            scenario(world(vec![lib(Outpost), lib(Forest)]), search(1)),
            vec!["filter.basic-land"],
        ),
        (
            "finds-an-artifact-with-a-mana-ability",
            scenario(world(vec![lib(ManaRock), lib(Trinket)]), search(1)),
            vec!["filter.mana-artifact", "effect.reveal"],
        ),
        (
            "artifact-without-a-mana-ability-rejected",
            scenario(world(vec![lib(Trinket), lib(ManaRock)]), search(1)),
            vec!["filter.mana-artifact"],
        ),
        (
            "finds-an-artifact-land",
            scenario(world(vec![lib(ArtifactLand)]), search(1)),
            vec!["filter.mana-artifact"],
        ),
        (
            "creature-rejected",
            scenario(world(vec![lib(Goblin), lib(Forest)]), search(1)),
            vec!["filter.mana-artifact", "filter.basic-land"],
        ),
        (
            "undetermined-mana-ability-fails-closed",
            scenario(world(vec![lib(OddBattery), lib(Forest)]), search(1)),
            vec!["fail-closed.mana-ability"],
        ),
        (
            "first-legal-with-undetermined-card-fails-closed",
            scenario(
                world(vec![lib(OddBattery), lib(Forest)]),
                steps(&[&activation(), &[Resolve]]),
            ),
            vec!["fail-closed.mana-ability"],
        ),
        (
            "first-legal-finds-the-basic-land",
            scenario(
                world(vec![lib(Trinket), lib(Forest)]),
                steps(&[&activation(), &[Resolve]]),
            ),
            vec!["filter.basic-land"],
        ),
        (
            "fail-to-find-still-shuffles",
            scenario(
                world(vec![lib(Forest), lib(ManaRock)]),
                steps(&[&activation(), &[Search(None)]]),
            ),
            vec!["effect.fail-to-find", "effect.shuffle"],
        ),
        (
            "empty-library-finds-nothing",
            scenario(world(vec![]), steps(&[&activation(), &[Resolve]])),
            vec!["effect.fail-to-find"],
        ),
        (
            "two-cards-rejected",
            scenario(
                world(vec![lib(Forest), lib(Forest)]),
                steps(&[&activation(), &[Search(Some(vec![1, 2]))]]),
            ),
            vec!["quantity.one"],
        ),
        (
            "opponents-library-card-rejected",
            scenario(
                world(vec![lib(Trinket), card(Forest, 1, Library)]),
                search(2),
            ),
            vec!["zone.your-library"],
        ),
        (
            "hand-card-rejected",
            scenario(world(vec![card(Forest, 0, Hand)]), search(1)),
            vec!["zone.your-library"],
        ),
        (
            "no-mana-cannot-activate",
            scenario(world(vec![lib(Forest)]), vec![activate(0, 0)]),
            vec!["cost.mana"],
        ),
        (
            "tapped-key-cannot-activate",
            scenario(world(vec![lib(Forest)]), steps(&[&[Tap(0)], &activation()])),
            vec!["cost.tap"],
        ),
        (
            "key-gone-still-searches",
            scenario(
                world(vec![lib(Forest)]),
                steps(&[&activation(), &[Search(Some(vec![1]))]]),
            ),
            vec!["cost.sacrifice", "filter.basic-land"],
        ),
    ]
}

fn forge_cases() -> Vec<Case> {
    use PkfRole::*;
    use PkfStep::*;
    use PkfZone::*;
    let forge = || card(UnderTest, 0, Battlefield);
    let lib = |role| card(role, 0, Library);
    // World 0 is the Forge; the last library card is on top.
    let world = |cards: Vec<PkfCard>| {
        let mut world = vec![forge()];
        world.extend(cards);
        world
    };
    let exile = || vec![activate(0, 2), Resolve];
    vec![
        (
            "casts-a-colored-artifact-from-the-top",
            scenario(
                world(vec![lib(Forest), lib(RedArtifact)]),
                vec![mana(ColoredMana::Red, 2), cast(2), ResolveAll],
            ),
            vec!["permission.cast-from-top", "filter.artifact", "cost.paid"],
        ),
        (
            "casts-a-colorless-creature-from-the-top",
            scenario(
                world(vec![lib(Forest), lib(Eldrazi)]),
                vec![mana(ColoredMana::Colorless, 3), cast(2), ResolveAll],
            ),
            vec!["permission.cast-from-top", "filter.colorless"],
        ),
        (
            "colored-nonartifact-rejected",
            scenario(
                world(vec![lib(Forest), lib(Bears)]),
                vec![mana(ColoredMana::Green, 2), cast(2)],
            ),
            vec!["filter.colorless", "filter.artifact"],
        ),
        (
            "land-on-top-not-playable",
            scenario(
                world(vec![lib(Bears), lib(Forest)]),
                vec![PlayLand {
                    index: 2,
                    player: 0,
                }],
            ),
            vec!["filter.nonland"],
        ),
        (
            "artifact-land-on-top-not-castable",
            scenario(world(vec![lib(Bears), lib(ArtifactLand)]), vec![cast(2)]),
            vec!["filter.nonland"],
        ),
        (
            "only-the-top-card",
            scenario(
                world(vec![lib(Trinket), lib(Forest)]),
                vec![mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["permission.top-only"],
        ),
        (
            "cast-from-the-top-still-costs-mana",
            scenario(
                world(vec![lib(Trinket)]),
                vec![mana(ColoredMana::Colorless, 1), cast(1)],
            ),
            vec!["cost.paid"],
        ),
        (
            "casting-reveals-the-next-castable-card",
            scenario(
                world(vec![lib(Trinket), lib(ManaRock)]),
                vec![
                    mana(ColoredMana::Colorless, 3),
                    cast(2),
                    ResolveAll,
                    cast(1),
                    ResolveAll,
                ],
            ),
            vec!["permission.cast-from-top", "permission.top-only"],
        ),
        (
            "upkeep-is-not-sorcery-timing",
            scenario(
                world(vec![lib(Trinket)]),
                vec![Upkeep, mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["timing.sorcery"],
        ),
        (
            "nonempty-stack-is-not-sorcery-timing",
            scenario(
                world(vec![lib(Forest), lib(Trinket)]),
                vec![
                    // The Forge's exile ability waits on the stack.
                    activate(0, 2),
                    mana(ColoredMana::Colorless, 2),
                    cast(2),
                ],
            ),
            vec!["timing.sorcery"],
        ),
        (
            "opponents-turn-is-not-sorcery-timing",
            scenario(
                world(vec![lib(Trinket)]),
                vec![EndTurn, mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["timing.sorcery"],
        ),
        (
            "forge-gone-ends-the-permission",
            scenario(
                world(vec![lib(Trinket)]),
                vec![Exile(0), mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["duration.source"],
        ),
        (
            "abilities-removed-ends-the-permission",
            scenario(
                world(vec![lib(Trinket)]),
                vec![RemoveAbilities(0), mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["effect.ability-removal"],
        ),
        (
            "forge-in-hand-grants-nothing",
            scenario(
                vec![card(UnderTest, 0, Hand), lib(Trinket)],
                vec![mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["zone.battlefield"],
        ),
        (
            "opponents-forge-grants-nothing",
            scenario(
                vec![card(UnderTest, 1, Battlefield), lib(Trinket)],
                vec![mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["filter.controller"],
        ),
        (
            "opponents-library-not-castable",
            scenario(
                world(vec![card(Trinket, 1, Library)]),
                vec![
                    PkfStep::AddMana {
                        player: 0,
                        color: ColoredMana::Colorless,
                        amount: 2,
                    },
                    cast(1),
                ],
            ),
            vec!["zone.your-library"],
        ),
        (
            "colorless-instant-fails-closed",
            scenario(
                world(vec![lib(ColorlessInstant)]),
                vec![
                    mana(ColoredMana::Colorless, 1),
                    CastInstant {
                        index: 1,
                        player: 0,
                    },
                ],
            ),
            vec!["fail-closed.instant"],
        ),
        (
            "x-cost-fails-closed",
            scenario(
                world(vec![lib(XArtifact)]),
                vec![mana(ColoredMana::Colorless, 2), cast(1)],
            ),
            vec!["fail-closed.x-cost"],
        ),
        (
            // XMage's `PlayFromTopOfLibraryEffect` refuses spells with no mana cost.
            "no-mana-cost-not-castable",
            scenario(world(vec![lib(CostlessArtifact)]), vec![cast(1)]),
            vec!["filter.mana-cost"],
        ),
        (
            "exile-ability-uses-the-stack",
            scenario(world(vec![lib(Forest), lib(Bears)]), vec![activate(0, 2)]),
            vec!["stack", "cost.tap", "cost.life"],
        ),
        (
            "exiles-the-top-card",
            scenario(world(vec![lib(Forest), lib(Bears)]), exile()),
            vec!["effect.exile-top", "quantity.one", "cost.life"],
        ),
        (
            "exile-reveals-a-castable-card",
            scenario(
                world(vec![lib(RedArtifact), lib(Bears)]),
                steps(&[&exile(), &[mana(ColoredMana::Red, 2), cast(1), ResolveAll]]),
            ),
            vec!["effect.exile-top", "permission.cast-from-top"],
        ),
        (
            "exile-from-an-empty-library-does-nothing",
            scenario(world(vec![]), exile()),
            vec!["effect.exile-top", "quantity.library-size"],
        ),
        (
            "tapped-forge-cannot-exile",
            scenario(world(vec![lib(Bears)]), vec![Tap(0), activate(0, 2)]),
            vec!["cost.tap"],
        ),
        (
            "tapped-forge-still-grants-the-permission",
            scenario(
                world(vec![lib(Trinket)]),
                vec![Tap(0), mana(ColoredMana::Colorless, 2), cast(1), ResolveAll],
            ),
            vec!["permission.cast-from-top", "condition.none"],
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
        Shape::Portal => ("belbes-portal", portal_cases()),
        Shape::Key => ("moonsilver-key", key_cases()),
        Shape::Forge => ("mystic-forge", forge_cases()),
    };
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::PortalKeyForge { case },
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

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &PkfScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            PkfZone::Battlefield => game::Zone::Battlefield,
            PkfZone::Hand => game::Zone::Hand(player(entry.owner)),
            PkfZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card(definition, entry.owner, zone)?;
        if entry.zone == PkfZone::Battlefield {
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
            PkfStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            PkfStep::ChooseType(subtype) => {
                state.queue_creature_type_choice(subtype.clone());
                None
            }
            PkfStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            PkfStep::Cast { index, player } => state
                .cast_permanent_paying_mana(world[*index], *player)
                .err(),
            PkfStep::CastInstant { index, player } => {
                state.cast_spell(world[*index], *player).err()
            }
            PkfStep::PlayLand { index, player } => state
                .play_land(world[*index], *player, game::EntryChoice::FirstLegal)
                .err(),
            PkfStep::Activate {
                index,
                ability,
                player,
            } => {
                let definition = state.effective_definition(world[*index])?;
                let id = state.legacy_object_id(world[*index])?;
                state
                    .activate(&definition, *ability, *player, id, &[], &[], None)
                    .err()
            }
            PkfStep::Resolve => state.resolve_top(None).err(),
            PkfStep::ResolveAll => {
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
            PkfStep::PortalPut(choice) => state
                .resolve_top_with_chosen_type_put(choice.map(|index| world[index]))
                .err(),
            PkfStep::Search(choice) => {
                let choice = match choice {
                    None => LibrarySearchChoice::Decline,
                    Some(indexes) => LibrarySearchChoice::Select(
                        indexes.iter().map(|index| world[*index]).collect(),
                    ),
                };
                state.resolve_top_with_search_choice(None, choice).err()
            }
            PkfStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            PkfStep::Bounce(index) => {
                let owner = player(case.world[*index].owner);
                state
                    .game
                    .move_card(world[*index], game::Zone::Hand(owner))
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            PkfStep::RemoveAbilities(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            PkfStep::Tap(index) => {
                state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?
                    .tapped = true;
                state.sync_zone_counts()?;
                None
            }
            PkfStep::Upkeep => {
                set_step(state, game::Phase::Beginning, game::Step::Upkeep)?;
                state.begin_step(TriggerEvent::Upkeep).err()
            }
            PkfStep::EndTurn => {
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

pub(super) fn execute(card: &CardDefinition, case: &PkfScenario) -> ScenarioSnapshot {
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

    fn portal() -> CardDefinition {
        crate::generated::belbes_portal::definition().clone()
    }

    fn key() -> CardDefinition {
        crate::generated::moonsilver_key::definition().clone()
    }

    fn forge() -> CardDefinition {
        crate::generated::mystic_forge::definition().clone()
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

    fn play(card: &CardDefinition, family: &str, id: &str) -> Played {
        let scenarios = generate_scenarios(card);
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("{family}-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::PortalKeyForge { case } = &scenario.action else {
            panic!("{id} is not a portal/key/forge scenario");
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

    fn gp(index: u32) -> game::PlayerId {
        game::PlayerId::new(index)
    }

    #[test]
    fn portal_chooses_a_validated_type_and_puts_a_matching_creature() {
        let card = portal();
        let family = "belbes-portal";
        let played = play(&card, family, "enters-choosing-a-type");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(0), game::Zone::Battlefield);
        assert_eq!(
            played.state.chosen_creature_types.get(&played.world[0]),
            Some(&"GOBLIN".to_owned())
        );
        for (id, error) in [
            (
                "enters-without-a-choice-fails-closed",
                EngineError::MissingCreatureTypeChoice,
            ),
            (
                "land-type-choice-rejected",
                EngineError::InvalidCreatureTypeChoice,
            ),
            (
                "unknown-type-choice-rejected",
                EngineError::InvalidCreatureTypeChoice,
            ),
        ] {
            let played = play(&card, family, id);
            assert_eq!(played.error, Some(error), "{id}");
            assert_eq!(played.zone(0), game::Zone::Hand(gp(0)), "{id}");
        }
        let played = play(&card, family, "cast-portal-chooses-as-it-enters");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(0), game::Zone::Battlefield);
        let played = play(&card, family, "cast-portal-without-a-choice-fails-closed");
        assert_eq!(played.error, Some(EngineError::MissingCreatureTypeChoice));
        let played = play(&card, family, "activation-uses-the-stack");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        assert!(played.state.game.object(played.world[0]).unwrap().tapped);
        for (id, put) in [
            ("puts-a-creature-of-the-chosen-type", 1),
            ("description-name-choice-matches", 1),
            ("built-in-subtype-matches", 1),
            ("multi-subtype-creature-matches-its-second-type", 1),
            ("multi-subtype-creature-matches-its-first-type", 1),
            ("portal-gone-still-puts-with-its-choice", 1),
            ("reentered-portal-puts-its-new-type", 2),
            ("two-portals-choose-independently", 3),
        ] {
            let played = play(&card, family, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.zone(put), game::Zone::Battlefield, "{id}");
            assert!(played.state.stack.is_empty(), "{id}");
        }
        let played = play(&card, family, "may-decline");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(1), game::Zone::Hand(gp(0)));
        assert!(
            played
                .state
                .events
                .contains(&Event::ChosenTypePutDeclined(0))
        );
        for (id, index) in [
            ("other-type-rejected", 2),
            ("noncreature-of-the-type-rejected", 1),
            ("reentered-portal-chooses-again", 1),
        ] {
            let played = play(&card, family, id);
            assert_eq!(played.error, Some(EngineError::IllegalSelection), "{id}");
            assert_eq!(played.zone(index), game::Zone::Hand(gp(0)), "{id}");
        }
        let played = play(&card, family, "library-card-rejected");
        assert_eq!(played.error, Some(EngineError::IllegalSelection));
        assert_eq!(played.zone(1), game::Zone::Library(gp(0)));
        let played = play(&card, family, "opponents-hand-card-rejected");
        assert_eq!(played.error, Some(EngineError::IllegalSelection));
        assert_eq!(played.zone(1), game::Zone::Hand(gp(1)));
        let played = play(&card, family, "resolving-without-an-answer-fails-closed");
        assert_eq!(played.error, Some(EngineError::MissingChosenTypePutChoice));
        assert_eq!(played.state.stack.len(), 1);
        for id in [
            "two-mana-cannot-activate",
            "tapped-portal-cannot-activate",
            "abilities-removed-cannot-activate",
        ] {
            let played = play(&card, family, id);
            assert!(played.error.is_some(), "{id}");
            assert!(played.state.stack.is_empty(), "{id}");
        }
        let played = play(&card, family, "put-creature-was-not-cast");
        assert!(!played.state.events.iter().any(
            |event| matches!(event, Event::SpellPutOnStack(card, _) if *card == played.world[1])
        ));
    }

    #[test]
    fn key_finds_exactly_a_basic_land_or_a_mana_artifact() {
        let card = key();
        let family = "moonsilver-key";
        let played = play(&card, family, "activation-uses-the-stack-and-sacrifices");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        assert_eq!(played.zone(0), game::Zone::Graveyard(gp(0)));
        for (id, found) in [
            ("finds-a-basic-land", 1),
            ("finds-an-artifact-with-a-mana-ability", 1),
            ("finds-an-artifact-land", 1),
            ("first-legal-finds-the-basic-land", 2),
            ("key-gone-still-searches", 1),
        ] {
            let played = play(&card, family, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.zone(found), game::Zone::Hand(gp(0)), "{id}");
            assert!(
                played.state.events.iter().any(|event| matches!(
                    event,
                    Event::LibrarySearchResolved { revealed, shuffled: true, .. }
                        if *revealed == vec![played.world[found]]
                )),
                "{id}"
            );
        }
        for (id, error) in [
            ("nonbasic-land-rejected", EngineError::IllegalSelection),
            (
                "artifact-without-a-mana-ability-rejected",
                EngineError::IllegalSelection,
            ),
            ("creature-rejected", EngineError::IllegalSelection),
            ("two-cards-rejected", EngineError::IllegalSelection),
            (
                "undetermined-mana-ability-fails-closed",
                EngineError::UndeterminedManaAbility,
            ),
            (
                "first-legal-with-undetermined-card-fails-closed",
                EngineError::UndeterminedManaAbility,
            ),
            (
                "opponents-library-card-rejected",
                EngineError::IllegalSelection,
            ),
            ("hand-card-rejected", EngineError::IllegalSelection),
        ] {
            let played = play(&card, family, id);
            assert_eq!(played.error, Some(error), "{id}");
            assert_eq!(played.state.stack.len(), 1, "{id}");
            // Nothing reached the hand (the hand-card case starts with its Forest there).
            let hand = usize::from(id == "hand-card-rejected");
            assert_eq!(played.state.players[0].hand_cards, hand, "{id}");
        }
        for id in ["fail-to-find-still-shuffles", "empty-library-finds-nothing"] {
            let played = play(&card, family, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.state.players[0].hand_cards, 0, "{id}");
            assert!(played.state.stack.is_empty(), "{id}");
        }
        for id in ["no-mana-cannot-activate", "tapped-key-cannot-activate"] {
            let played = play(&card, family, id);
            assert!(played.error.is_some(), "{id}");
            assert_eq!(played.zone(0), game::Zone::Battlefield, "{id}");
        }
    }

    #[test]
    fn forge_casts_artifact_and_colorless_spells_from_the_top() {
        let card = forge();
        let family = "mystic-forge";
        for (id, cast) in [
            ("casts-a-colored-artifact-from-the-top", 2),
            ("casts-a-colorless-creature-from-the-top", 2),
            ("casting-reveals-the-next-castable-card", 1),
            ("exile-reveals-a-castable-card", 1),
            ("tapped-forge-still-grants-the-permission", 1),
        ] {
            let played = play(&card, family, id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.zone(cast), game::Zone::Battlefield, "{id}");
            assert!(
                played
                    .state
                    .events
                    .contains(&Event::CastFromLibraryTop(played.world[cast], 0)),
                "{id}"
            );
        }
        for (id, error, index) in [
            (
                "colored-nonartifact-rejected",
                EngineError::IllegalSelection,
                2,
            ),
            ("only-the-top-card", EngineError::IllegalSelection, 1),
            (
                "cast-from-the-top-still-costs-mana",
                EngineError::CannotPayMana,
                1,
            ),
            (
                "upkeep-is-not-sorcery-timing",
                EngineError::SorceryTimingRequired,
                1,
            ),
            (
                "nonempty-stack-is-not-sorcery-timing",
                EngineError::SorceryTimingRequired,
                2,
            ),
            (
                "opponents-turn-is-not-sorcery-timing",
                EngineError::SorceryTimingRequired,
                1,
            ),
            (
                "forge-gone-ends-the-permission",
                EngineError::IllegalSelection,
                1,
            ),
            (
                "abilities-removed-ends-the-permission",
                EngineError::IllegalSelection,
                1,
            ),
            (
                "forge-in-hand-grants-nothing",
                EngineError::IllegalSelection,
                1,
            ),
            (
                "opponents-forge-grants-nothing",
                EngineError::IllegalSelection,
                1,
            ),
            (
                "opponents-library-not-castable",
                EngineError::IllegalSelection,
                1,
            ),
            (
                "colorless-instant-fails-closed",
                EngineError::UnsupportedPlayFromLibraryTop,
                1,
            ),
            ("x-cost-fails-closed", EngineError::UnsupportedCost, 1),
            (
                "no-mana-cost-not-castable",
                EngineError::IllegalSelection,
                1,
            ),
            (
                "artifact-land-on-top-not-castable",
                EngineError::NotSpell,
                2,
            ),
        ] {
            let played = play(&card, family, id);
            assert_eq!(played.error, Some(error), "{id}");
            let owner = played.state.game.card(played.world[index]).unwrap().owner;
            assert_eq!(played.zone(index), game::Zone::Library(owner), "{id}");
        }
        let played = play(&card, family, "land-on-top-not-playable");
        assert!(matches!(played.error, Some(EngineError::Game(_))));
        assert_eq!(played.zone(2), game::Zone::Library(gp(0)));
        let played = play(&card, family, "exile-ability-uses-the-stack");
        assert_eq!(played.error, None);
        assert_eq!(played.state.stack.len(), 1);
        assert_eq!(played.state.players[0].life, 39);
        let played = play(&card, family, "exiles-the-top-card");
        assert_eq!(played.error, None);
        assert_eq!(played.zone(2), game::Zone::Exile);
        assert_eq!(played.zone(1), game::Zone::Library(gp(0)));
        assert_eq!(played.state.players[0].life, 39);
        let played = play(&card, family, "exile-from-an-empty-library-does-nothing");
        assert_eq!(played.error, None);
        assert!(played.state.game.cards_in(game::Zone::Exile).is_empty());
        let played = play(&card, family, "tapped-forge-cannot-exile");
        assert!(played.error.is_some());
        assert_eq!(played.state.players[0].life, 40);
    }

    #[test]
    fn portal_key_forge_scenarios_verify_and_kill_every_mutation() {
        for (card, minimum_scenarios, minimum_mutations) in
            [(portal(), 26, 6), (key(), 18, 6), (forge(), 25, 6)]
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
        for base in [portal(), key(), forge()] {
            let mut extra = base.clone();
            extra.abilities.push(base.abilities[0].clone());
            cards.push(extra);
            let mut changed = base.clone();
            changed.card_types.push(CardType::Creature);
            cards.push(changed);
            let mut legendary = base.clone();
            legendary.supertypes.push(Supertype::Legendary);
            cards.push(legendary);
        }
        for card in cards {
            // Not exactly one of the three shapes: validation fails, or only the definition
            // scenario is generated.
            if card.validate().is_ok() {
                assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
            } else {
                assert!(shape(&card).is_none(), "{:?}", card.abilities);
            }
        }
    }
}
