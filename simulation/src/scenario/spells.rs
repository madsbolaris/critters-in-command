//! Executed scenarios for the three targeted removal-instant shapes (`ir::is_removal_spell`):
//!
//! - Beast Within: "Destroy target permanent. Its controller creates a 3/3 green Beast
//!   creature token." (`ir::is_destroy_and_beast_spell`);
//! - Abrade: "Choose one — • Abrade deals 3 damage to target creature. • Destroy target
//!   artifact." (`ir::is_modal_damage_or_destroy_artifact_spell`);
//! - Chaos Warp: "The owner of target permanent shuffles it into their library, then reveals
//!   the top card of their library. If it's a permanent card, they put it onto the
//!   battlefield." (`ir::is_chaos_warp_spell`).
//!
//! Every scenario runs in a registered world (real card instances with definitions, tokens
//! created through the shared game) and casts the card under test from player 0's hand
//! through `GameState::cast_spell_with_choice` (mode and targets chosen on cast, validated
//! for count, filter, hexproof, and protection from the spell's colors), then resolves the
//! stack through the engine's real path (targets rechecked, fizzle when illegal, entry
//! triggers of permanents Chaos Warp puts onto the battlefield). The whole shared game is
//! snapshotted — every zone in order (so the deterministic shuffle and the revealed card are
//! observable), objects with controllers and marked damage, and token definitions — so the
//! destroyed or shuffled permanent, the token's controller and characteristics, the damage,
//! the modes, the targets, and the reveal are all killed by executed behavior.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::activated::{world_card, world_definition};
use super::*;
use crate::engine::ModeChoice;
use crate::ir::{Color, TokenDefinition, Trigger, TriggerEvent, TriggerScope};

/// A world card's extra role beyond its plain characteristics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellRole {
    Plain,
    /// Has protection from this color.
    ProtectionFrom(Color),
    /// Has hexproof (set on the battlefield permanent after setup).
    Hexproof,
    /// A creature token (a 1/1 white Soldier) created under the world card's owner's
    /// control instead of a card; ignores the card's own characteristics.
    Token,
    /// A creature with "When this enters, draw a card."
    EntersDraw,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpellStep {
    /// Player 0 casts spell copy `copy` with this mode and these world targets.
    Cast {
        copy: usize,
        mode: usize,
        targets: Vec<usize>,
    },
    /// Player 0 casts spell copy `copy` with no mode or target choice at all.
    CastWithoutChoice(usize),
    /// Exile world card `i` (a target leaving before resolution).
    Exile(usize),
    /// The given player gains control of world permanent `i`.
    GainControl(usize, usize),
    /// Mark damage on world permanent `i`.
    Damage(usize, u32),
    /// Resolve the whole stack.
    ResolveAll,
}

#[derive(Clone, Debug)]
pub struct SpellScenario {
    pub players: usize,
    /// Copies of the card under test in player 0's hand.
    pub copies: usize,
    pub world: Vec<(WorldCard, SpellRole)>,
    /// Filler cards registered in every player's library before the world's library cards
    /// (so world library cards sit on top), and their single card type.
    pub library: usize,
    pub library_type: CardType,
    pub steps: Vec<SpellStep>,
    /// World permanent whose characteristics are probed at the end.
    pub probe: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    BeastWithin,
    Abrade,
    ChaosWarp,
}

/// True if the ability belongs to this family (in any shape): a spell ability with targets,
/// modes, or a removal-spell effect.
pub(super) fn is_spell_family(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Spell
        && (!ability.targets.is_empty()
            || ability.effects.iter().any(|effect| {
                crate::ir::is_removal_spell_effect(effect) || matches!(effect, Effect::Modal { .. })
            }))
        || ability
            .effects
            .iter()
            .any(crate::ir::is_removal_spell_effect)
}

/// The card's removal shape, `Some(None)` if it has no family ability, or `None` if a family
/// ability has an unsupported shape or the card is not exactly a single-ability instant.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    let family: Vec<_> = card
        .abilities
        .iter()
        .filter(|ability| is_spell_family(ability))
        .collect();
    let [ability] = family.as_slice() else {
        return family.is_empty().then_some(None);
    };
    if card.card_types != [CardType::Instant] || card.abilities.len() != 1 {
        return None;
    }
    Some(Some(if crate::ir::is_destroy_and_beast_spell(ability) {
        Shape::BeastWithin
    } else if crate::ir::is_modal_damage_or_destroy_artifact_spell(ability) {
        Shape::Abrade
    } else if crate::ir::is_chaos_warp_spell(ability) {
        Shape::ChaosWarp
    } else {
        return None;
    }))
}

fn permanent(name: &str, card_types: Vec<CardType>, owner: usize) -> (WorldCard, SpellRole) {
    (
        world_card(name, card_types, owner, WorldZone::Battlefield),
        SpellRole::Plain,
    )
}

fn creature(name: &str, toughness: i32, owner: usize) -> (WorldCard, SpellRole) {
    let (mut card, role) = permanent(name, vec![CardType::Creature], owner);
    card.power = 2;
    card.toughness = toughness;
    (card, role)
}

fn with_role(entry: (WorldCard, SpellRole), role: SpellRole) -> (WorldCard, SpellRole) {
    (entry.0, role)
}

fn indestructible(entry: (WorldCard, SpellRole)) -> (WorldCard, SpellRole) {
    let (mut card, role) = entry;
    card.indestructible = true;
    (card, role)
}

fn library_card(name: &str, card_types: Vec<CardType>, owner: usize) -> (WorldCard, SpellRole) {
    (
        world_card(name, card_types, owner, WorldZone::Library),
        SpellRole::Plain,
    )
}

fn scenario(world: Vec<(WorldCard, SpellRole)>, steps: Vec<SpellStep>) -> SpellScenario {
    SpellScenario {
        players: 2,
        copies: 1,
        world,
        library: 3,
        library_type: CardType::Land,
        steps,
        probe: None,
    }
}

fn cast(mode: usize, targets: Vec<usize>) -> SpellStep {
    SpellStep::Cast {
        copy: 0,
        mode,
        targets,
    }
}

type Case = (&'static str, SpellScenario, Vec<&'static str>);

/// Cases shared by the two single-target, non-modal shapes (Beast Within, Chaos Warp):
/// target legality on cast and on resolution.
fn single_target_cases() -> Vec<Case> {
    use SpellStep::*;
    let world = || {
        vec![
            creature("Bear", 2, 1),
            with_role(creature("Warded", 2, 1), SpellRole::Hexproof),
            with_role(creature("Own Warded", 2, 0), SpellRole::Hexproof),
            with_role(
                creature("Red Ward", 2, 1),
                SpellRole::ProtectionFrom(Color::Red),
            ),
            with_role(
                creature("Green Ward", 2, 1),
                SpellRole::ProtectionFrom(Color::Green),
            ),
        ]
    };
    vec![
        (
            "uses-stack",
            scenario(world(), vec![cast(0, vec![0])]),
            vec!["spell.stack", "target.permanent"],
        ),
        (
            "target-left-fizzles",
            scenario(world(), vec![cast(0, vec![0]), Exile(0), ResolveAll]),
            vec!["target.recheck", "spell.fizzle"],
        ),
        (
            "opponent-hexproof-illegal",
            scenario(world(), vec![cast(0, vec![1]), ResolveAll]),
            vec!["target.hexproof"],
        ),
        (
            "own-hexproof-legal",
            scenario(world(), vec![cast(0, vec![2]), ResolveAll]),
            vec!["target.hexproof", "target.controller"],
        ),
        (
            "protection-from-red",
            scenario(world(), vec![cast(0, vec![3]), ResolveAll]),
            vec!["target.protection", "spell.color"],
        ),
        (
            "protection-from-green",
            scenario(world(), vec![cast(0, vec![4]), ResolveAll]),
            vec!["target.protection", "spell.color"],
        ),
        (
            "no-target-illegal",
            scenario(world(), vec![cast(0, vec![]), ResolveAll]),
            vec!["target.count"],
        ),
        (
            "two-targets-illegal",
            scenario(world(), vec![cast(0, vec![0, 3]), ResolveAll]),
            vec!["target.count"],
        ),
        (
            "second-mode-illegal",
            scenario(world(), vec![cast(1, vec![0]), ResolveAll]),
            vec!["spell.modes"],
        ),
    ]
}

fn beast_within_cases() -> Vec<Case> {
    use SpellStep::*;
    let world = || {
        vec![
            creature("Bear", 2, 1),
            permanent("Own Land", vec![CardType::Land], 0),
            permanent("Relic", vec![CardType::Artifact], 1),
            indestructible(creature("Sturdy", 2, 1)),
            with_role(creature("Soldier", 1, 1), SpellRole::Token),
            permanent("Charm", vec![CardType::Enchantment], 1),
        ]
    };
    let three_players = |target_owner_two: (WorldCard, SpellRole)| {
        let mut world = world();
        world.push(target_owner_two);
        let target = world.len() - 1;
        let mut case = scenario(world, vec![cast(0, vec![target]), ResolveAll]);
        case.players = 3;
        case
    };
    let resolve = |targets: Vec<usize>| scenario(world(), vec![cast(0, targets), ResolveAll]);
    vec![
        (
            "destroys-opponent-creature",
            resolve(vec![0]),
            vec!["effect.destroy", "effect.token-controller", "token.beast"],
        ),
        (
            "destroys-own-land",
            resolve(vec![1]),
            vec![
                "target.permanent",
                "effect.destroy",
                "effect.token-controller",
            ],
        ),
        (
            "destroys-artifact",
            resolve(vec![2]),
            vec!["target.permanent", "effect.destroy"],
        ),
        (
            "destroys-enchantment",
            resolve(vec![5]),
            vec!["target.permanent", "effect.destroy"],
        ),
        (
            "indestructible-survives-token-still-created",
            resolve(vec![3]),
            vec!["effect.destroy", "effect.token-controller"],
        ),
        (
            "token-target-ceases-controller-gets-beast",
            resolve(vec![4]),
            vec!["effect.destroy", "effect.token-controller"],
        ),
        (
            "stolen-permanent-token-for-controller",
            scenario(
                world(),
                vec![GainControl(1, 1), cast(0, vec![1]), ResolveAll],
            ),
            vec!["effect.token-controller"],
        ),
        (
            "third-player-gets-beast",
            three_players(permanent("Far Relic", vec![CardType::Artifact], 2)),
            vec!["effect.token-controller"],
        ),
        (
            "two-copies-two-beasts",
            {
                let mut case = scenario(
                    world(),
                    vec![
                        cast(0, vec![0]),
                        Cast {
                            copy: 1,
                            mode: 0,
                            targets: vec![2],
                        },
                        ResolveAll,
                    ],
                );
                case.copies = 2;
                case
            },
            vec!["effect.destroy", "token.beast"],
        ),
    ]
}

fn abrade_cases() -> Vec<Case> {
    use SpellStep::*;
    let world = || {
        vec![
            creature("Three", 3, 1),
            creature("Four", 4, 1),
            indestructible(creature("Sturdy", 2, 1)),
            permanent("Relic", vec![CardType::Artifact], 1),
            permanent("Own Relic", vec![CardType::Artifact], 0),
            {
                let (mut card, role) = creature("Construct", 3, 1);
                card.card_types = vec![CardType::Artifact, CardType::Creature];
                (card, role)
            },
            indestructible(permanent("Sturdy Relic", vec![CardType::Artifact], 1)),
            with_role(
                creature("Red Ward", 3, 1),
                SpellRole::ProtectionFrom(Color::Red),
            ),
            with_role(
                permanent("Red Relic", vec![CardType::Artifact], 1),
                SpellRole::ProtectionFrom(Color::Red),
            ),
            with_role(creature("Warded", 3, 1), SpellRole::Hexproof),
            with_role(creature("Soldier", 1, 1), SpellRole::Token),
            creature("Own Three", 3, 0),
        ]
    };
    let resolve =
        |mode: usize, targets: Vec<usize>| scenario(world(), vec![cast(mode, targets), ResolveAll]);
    let probed = |mut case: SpellScenario, index: usize| {
        case.probe = Some(index);
        case
    };
    vec![
        (
            "damage-kills-three-toughness",
            resolve(0, vec![0]),
            vec!["spell.modes", "effect.damage", "sba.damage"],
        ),
        (
            "damage-four-toughness-survives",
            probed(resolve(0, vec![1]), 1),
            vec!["effect.damage", "effect.damage-amount"],
        ),
        (
            "damage-adds-to-marked-damage",
            scenario(world(), vec![Damage(1, 1), cast(0, vec![1]), ResolveAll]),
            vec!["effect.damage-amount", "sba.damage"],
        ),
        (
            "damage-indestructible-survives",
            probed(resolve(0, vec![2]), 2),
            vec!["effect.damage", "sba.indestructible"],
        ),
        (
            "damage-artifact-creature",
            resolve(0, vec![5]),
            vec!["target.creature", "effect.damage"],
        ),
        (
            "damage-token-ceases",
            resolve(0, vec![10]),
            vec!["effect.damage", "sba.damage"],
        ),
        (
            "damage-own-creature",
            resolve(0, vec![11]),
            vec!["effect.damage", "target.controller"],
        ),
        (
            "damage-noncreature-illegal",
            resolve(0, vec![3]),
            vec!["target.creature"],
        ),
        (
            "destroy-opponent-artifact",
            resolve(1, vec![3]),
            vec!["spell.modes", "effect.destroy", "target.artifact"],
        ),
        (
            "destroy-own-artifact",
            resolve(1, vec![4]),
            vec!["effect.destroy", "target.controller"],
        ),
        (
            "destroy-artifact-creature",
            resolve(1, vec![5]),
            vec!["effect.destroy", "target.artifact"],
        ),
        (
            "destroy-indestructible-artifact-survives",
            resolve(1, vec![6]),
            vec!["effect.destroy"],
        ),
        (
            "destroy-creature-illegal",
            resolve(1, vec![0]),
            vec!["target.artifact"],
        ),
        (
            "damage-protection-from-red-illegal",
            resolve(0, vec![7]),
            vec!["target.protection", "spell.color"],
        ),
        (
            "destroy-protection-from-red-illegal",
            resolve(1, vec![8]),
            vec!["target.protection", "spell.color"],
        ),
        (
            "damage-hexproof-illegal",
            resolve(0, vec![9]),
            vec!["target.hexproof"],
        ),
        (
            "damage-target-left-fizzles",
            scenario(world(), vec![cast(0, vec![0]), Exile(0), ResolveAll]),
            vec!["target.recheck", "spell.fizzle"],
        ),
        (
            "destroy-target-left-fizzles",
            scenario(world(), vec![cast(1, vec![3]), Exile(3), ResolveAll]),
            vec!["target.recheck", "spell.fizzle"],
        ),
        (
            "uses-stack",
            scenario(world(), vec![cast(1, vec![3])]),
            vec!["spell.stack"],
        ),
        (
            "third-mode-illegal",
            resolve(2, vec![3]),
            vec!["spell.modes"],
        ),
        (
            "no-mode-chosen-illegal",
            scenario(world(), vec![CastWithoutChoice(0), ResolveAll]),
            vec!["spell.modes"],
        ),
        (
            "mode-without-target-illegal",
            resolve(1, vec![]),
            vec!["target.count"],
        ),
    ]
}

fn chaos_warp_cases() -> Vec<Case> {
    use SpellStep::*;
    let world = || {
        vec![
            creature("Bear", 2, 1),
            permanent("Own Land", vec![CardType::Land], 0),
            indestructible(creature("Sturdy", 2, 1)),
            with_role(creature("Soldier", 1, 1), SpellRole::Token),
            permanent("Relic", vec![CardType::Artifact], 0),
        ]
    };
    let resolve = |targets: Vec<usize>| scenario(world(), vec![cast(0, targets), ResolveAll]);
    let nonpermanent_library = |mut case: SpellScenario| {
        case.library_type = CardType::Instant;
        case
    };
    vec![
        (
            "opponent-creature-shuffled-land-revealed-enters",
            resolve(vec![0]),
            vec!["effect.shuffle", "effect.reveal", "effect.put-permanent"],
        ),
        (
            "nonpermanent-revealed-stays-on-top",
            nonpermanent_library(resolve(vec![0])),
            vec!["effect.shuffle", "effect.reveal", "filter.permanent-card"],
        ),
        (
            "own-land-shuffled-into-own-library",
            resolve(vec![1]),
            vec!["target.permanent", "effect.owner"],
        ),
        (
            "stolen-permanent-goes-to-owner",
            scenario(
                world(),
                vec![GainControl(4, 1), cast(0, vec![4]), ResolveAll],
            ),
            vec!["effect.owner", "effect.reveal"],
        ),
        (
            "indestructible-still-shuffled",
            resolve(vec![2]),
            vec!["effect.shuffle"],
        ),
        (
            "token-ceases-owner-still-reveals",
            resolve(vec![3]),
            vec!["effect.shuffle", "effect.reveal", "effect.owner"],
        ),
        (
            "only-card-in-library-returns",
            {
                let mut case = resolve(vec![0]);
                case.library = 0;
                case
            },
            vec!["effect.shuffle", "effect.reveal", "effect.put-permanent"],
        ),
        (
            "token-into-empty-library-reveals-nothing",
            {
                let mut case = resolve(vec![3]);
                case.library = 0;
                case
            },
            vec!["effect.reveal", "effect.owner"],
        ),
        (
            "revealed-creature-enters-and-triggers",
            {
                // The token target ceases to exist, so the owner's library is exactly the two
                // Scouts: whichever the shuffle puts on top enters and draws the other.
                let mut world = world();
                for name in ["Scout", "Scout B"] {
                    world.push(with_role(
                        library_card(name, vec![CardType::Creature], 1),
                        SpellRole::EntersDraw,
                    ));
                }
                let mut case = scenario(world, vec![cast(0, vec![3]), ResolveAll]);
                case.library = 0;
                case
            },
            vec!["effect.put-permanent", "trigger.enters"],
        ),
        (
            "third-player-owner-reveals",
            {
                let mut world = world();
                world.push(permanent("Far Relic", vec![CardType::Artifact], 2));
                let mut case = scenario(world, vec![cast(0, vec![5]), ResolveAll]);
                case.players = 3;
                case
            },
            vec!["effect.owner", "effect.reveal"],
        ),
    ]
}

/// Scenarios for the family, `Some(vec![])` if the card has none of its abilities, or `None`
/// if it has an unsupported shape (fail closed).
pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    let Some(shape) = shape(card)? else {
        return Some(vec![]);
    };
    let (name, mut cases) = match shape {
        Shape::BeastWithin => ("beast-within", beast_within_cases()),
        Shape::Abrade => ("abrade", abrade_cases()),
        Shape::ChaosWarp => ("chaos-warp", chaos_warp_cases()),
    };
    if shape != Shape::Abrade {
        cases.extend(single_target_cases());
    }
    Some(
        cases
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("ability-0-{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::Spell { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                )
            })
            .collect(),
    )
}

fn soldier() -> TokenDefinition {
    TokenDefinition {
        name: "Soldier Token".into(),
        card_types: vec![CardType::Creature],
        subtypes: vec![Subtype::Named("Soldier".into())],
        colors: vec![Color::White],
        power: 1,
        toughness: 1,
        keywords: vec![],
        abilities: vec![],
    }
}

fn spell_definition(card: &WorldCard, role: SpellRole) -> CardDefinition {
    let mut definition = world_definition(card);
    match role {
        SpellRole::Plain | SpellRole::Hexproof | SpellRole::Token => {}
        SpellRole::ProtectionFrom(color) => definition
            .abilities
            .push(static_keyword_ability(Keyword::ProtectionFrom(color))),
        SpellRole::EntersDraw => definition.abilities.push(Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::EntersBattlefield,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::DrawCards { amount: 1 }],
        }),
    }
    definition
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 32;

fn resolve_all(state: &mut GameState) -> Result<Option<EngineError>, EngineError> {
    for _ in 0..MAX_RESOLUTIONS {
        if state.stack.is_empty() {
            return Ok(None);
        }
        if let Err(error) =
            state.resolve_top_with_search_choice(None, LibrarySearchChoice::FirstLegal)
        {
            return Ok(Some(error));
        }
    }
    Err(EngineError::Game(game::GameError::InvariantViolation(
        "spell scenario exceeded its resolution bound".into(),
    )))
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions and the probed characteristics.
fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &SpellScenario,
) -> Result<(Option<EngineError>, Option<PermanentCharacteristics>), EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for owner in 0..case.players {
        for index in 0..case.library {
            let filler = world_card(
                &format!("Library {owner}-{index}"),
                vec![case.library_type],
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
    let mut copies = Vec::new();
    for _ in 0..case.copies {
        copies.push(state.register_card(card.clone(), 0, game::Zone::Hand(player(0)))?);
    }
    let mut world = Vec::with_capacity(case.world.len());
    let mut hexproof = Vec::new();
    for (entry, role) in &case.world {
        let id = if *role == SpellRole::Token {
            let token = soldier();
            let id = state
                .game
                .create_token(token.name.clone(), player(entry.owner))
                .map_err(EngineError::Game)?;
            state.definitions.insert(id, token.card_definition());
            state.token_definitions.insert(id, token);
            id
        } else {
            let zone = match entry.zone {
                WorldZone::Battlefield => game::Zone::Battlefield,
                WorldZone::Hand => game::Zone::Hand(player(entry.owner)),
                WorldZone::Graveyard => game::Zone::Graveyard(player(entry.owner)),
                WorldZone::Library => game::Zone::Library(player(entry.owner)),
            };
            state.register_card(spell_definition(entry, *role), entry.owner, zone)?
        };
        if entry.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.summoning_sick = false;
            object.tapped = entry.tapped;
        }
        if *role == SpellRole::Hexproof {
            hexproof.push(id);
        }
        world.push(id);
    }
    state.sync_zone_counts()?;
    for id in hexproof {
        let legacy = state.legacy_object_id(id)?;
        state
            .permanents
            .get_mut(&legacy)
            .ok_or(EngineError::UnknownPermanent)?
            .hexproof = true;
    }
    for step in &case.steps {
        let error = match step {
            SpellStep::Cast {
                copy,
                mode,
                targets,
            } => {
                let targets = targets
                    .iter()
                    .map(|index| state.legacy_object_id(world[*index]))
                    .collect::<Result<Vec<_>, _>>()?;
                state
                    .cast_spell_with_choice(
                        copies[*copy],
                        0,
                        ModeChoice {
                            mode: *mode,
                            targets,
                        },
                    )
                    .err()
            }
            SpellStep::CastWithoutChoice(copy) => state.cast_spell(copies[*copy], 0).err(),
            SpellStep::Exile(index) => {
                state
                    .game
                    .move_card(world[*index], game::Zone::Exile)
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            SpellStep::GainControl(index, controller) => {
                state
                    .game
                    .gain_control(world[*index], player(*controller))
                    .map_err(EngineError::Game)?;
                state.sync_zone_counts()?;
                None
            }
            SpellStep::Damage(index, amount) => {
                state
                    .game
                    .mark_damage(world[*index], *amount)
                    .map_err(EngineError::Game)?;
                None
            }
            SpellStep::ResolveAll => resolve_all(state)?,
        };
        if error.is_some() {
            return Ok((error, None));
        }
    }
    let probed = match case.probe {
        Some(index)
            if state.game.contains_card(world[index])
                && state.game.zone_of(world[index]) == Ok(game::Zone::Battlefield) =>
        {
            let id = state.legacy_object_id(world[index])?;
            Some(state.characteristics_for(&state.registered_sources(), id)?)
        }
        _ => None,
    };
    Ok((None, probed))
}

pub(super) fn execute(card: &CardDefinition, case: &SpellScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    match run(&mut state, card, case) {
        Ok((error, probed)) => snapshot(&state, error, probed.as_ref()),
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

    fn beast_within() -> CardDefinition {
        crate::generated::beast_within::definition().clone()
    }

    fn abrade() -> CardDefinition {
        crate::generated::abrade::definition().clone()
    }

    fn chaos_warp() -> CardDefinition {
        crate::generated::chaos_warp::definition().clone()
    }

    fn case_of<'a>(scenarios: &'a [Scenario], suffix: &str) -> &'a SpellScenario {
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id.ends_with(suffix))
            .unwrap_or_else(|| panic!("missing {suffix}"));
        let ScenarioAction::Spell { case } = &scenario.action else {
            panic!("{suffix} is not a spell scenario");
        };
        case
    }

    fn play(
        card: &CardDefinition,
        scenarios: &[Scenario],
        suffix: &str,
    ) -> (
        GameState,
        Option<EngineError>,
        Option<PermanentCharacteristics>,
    ) {
        let case = case_of(scenarios, suffix);
        let mut state = GameState::new(case.players);
        let (error, probed) = run(&mut state, card, case).expect("setup succeeds");
        (state, error, probed)
    }

    /// Battlefield permanents named `name` and their controllers.
    fn on_battlefield(state: &GameState, name: &str) -> Vec<usize> {
        state
            .game
            .cards_in(game::Zone::Battlefield)
            .iter()
            .filter(|card| state.definitions[*card].name == name)
            .map(|card| state.game.object(*card).unwrap().controller.get() as usize)
            .collect()
    }

    fn zone_of_named(state: &GameState, name: &str) -> Option<game::Zone> {
        state
            .definitions
            .iter()
            .find(|(_, definition)| definition.name == name)
            .map(|(card, _)| state.game.zone_of(*card).unwrap())
    }

    #[test]
    fn family_recognizes_the_three_shapes() {
        assert_eq!(shape(&beast_within()), Some(Some(Shape::BeastWithin)));
        assert_eq!(shape(&abrade()), Some(Some(Shape::Abrade)));
        assert_eq!(shape(&chaos_warp()), Some(Some(Shape::ChaosWarp)));
        let jewel = crate::generated::coveted_jewel::definition();
        assert_eq!(shape(jewel), Some(None));
    }

    #[test]
    fn beast_within_destroys_and_gives_the_controller_a_beast() {
        let card = beast_within();
        let scenarios = generate_scenarios(&card);
        for (id, gone, beast_controller) in [
            ("destroys-opponent-creature", Some("Bear"), 1),
            ("destroys-own-land", Some("Own Land"), 0),
            ("destroys-artifact", Some("Relic"), 1),
            ("destroys-enchantment", Some("Charm"), 1),
            ("indestructible-survives-token-still-created", None, 1),
            ("token-target-ceases-controller-gets-beast", None, 1),
            ("stolen-permanent-token-for-controller", Some("Own Land"), 1),
            ("third-player-gets-beast", Some("Far Relic"), 2),
            ("own-hexproof-legal", Some("Own Warded"), 0),
            ("protection-from-red", Some("Red Ward"), 1),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert_eq!(
                on_battlefield(&state, "Beast Token"),
                vec![beast_controller],
                "{id}"
            );
            if let Some(name) = gone {
                let owner = state
                    .definitions
                    .iter()
                    .find(|(_, definition)| definition.name == name)
                    .map(|(card, _)| state.game.card(*card).unwrap().owner)
                    .unwrap();
                assert_eq!(
                    zone_of_named(&state, name),
                    Some(game::Zone::Graveyard(owner)),
                    "{id}"
                );
            }
            assert_eq!(
                zone_of_named(&state, "Beast Within"),
                Some(game::Zone::Graveyard(game::PlayerId::new(0))),
                "{id}"
            );
        }
        let token = state_token(&card, &scenarios);
        assert_eq!(token, crate::ir::TokenDefinition::beast());
        let (state, error, _) = play(
            &card,
            &scenarios,
            "indestructible-survives-token-still-created",
        );
        assert_eq!(error, None);
        assert_eq!(on_battlefield(&state, "Sturdy"), vec![1]);
        let (state, _, _) = play(
            &card,
            &scenarios,
            "token-target-ceases-controller-gets-beast",
        );
        assert!(on_battlefield(&state, "Soldier Token").is_empty());
        let (state, _, _) = play(&card, &scenarios, "two-copies-two-beasts");
        assert_eq!(on_battlefield(&state, "Beast Token"), vec![1, 1]);
        let (state, error, _) = play(&card, &scenarios, "target-left-fizzles");
        assert_eq!(error, None);
        assert!(state.events.contains(&Event::AbilityFizzled));
        assert!(on_battlefield(&state, "Beast Token").is_empty());
        let (state, _, _) = play(&card, &scenarios, "uses-stack");
        assert_eq!(state.stack.len(), 1);
        assert_eq!(on_battlefield(&state, "Bear"), vec![1]);
        for (id, expected) in [
            ("opponent-hexproof-illegal", EngineError::IllegalSelection),
            ("protection-from-green", EngineError::IllegalSelection),
            ("no-target-illegal", EngineError::MissingTarget),
            ("two-targets-illegal", EngineError::WrongSelectionCount),
            ("second-mode-illegal", EngineError::IllegalSelection),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
            assert!(state.stack.is_empty(), "{id}");
            assert_eq!(
                state.players[0].hand_cards, 1,
                "{id}: failed casts change nothing"
            );
        }
    }

    fn state_token(card: &CardDefinition, scenarios: &[Scenario]) -> crate::ir::TokenDefinition {
        let (state, _, _) = play(card, scenarios, "destroys-opponent-creature");
        state
            .token_definitions
            .values()
            .find(|token| token.name == "Beast Token")
            .cloned()
            .expect("a Beast token")
    }

    #[test]
    fn abrade_modes_damage_a_creature_or_destroy_an_artifact() {
        let card = abrade();
        let scenarios = generate_scenarios(&card);
        for (id, name, survives) in [
            ("damage-kills-three-toughness", "Three", false),
            ("damage-four-toughness-survives", "Four", true),
            ("damage-adds-to-marked-damage", "Four", false),
            ("damage-indestructible-survives", "Sturdy", true),
            ("damage-artifact-creature", "Construct", false),
            ("damage-own-creature", "Own Three", false),
            ("destroy-opponent-artifact", "Relic", false),
            ("destroy-own-artifact", "Own Relic", false),
            ("destroy-artifact-creature", "Construct", false),
            (
                "destroy-indestructible-artifact-survives",
                "Sturdy Relic",
                true,
            ),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert_eq!(!on_battlefield(&state, name).is_empty(), survives, "{id}");
        }
        let (state, _, _) = play(&card, &scenarios, "damage-four-toughness-survives");
        let four = state
            .definitions
            .iter()
            .find(|(_, definition)| definition.name == "Four")
            .map(|(card, _)| *card)
            .unwrap();
        assert_eq!(state.game.object(four).unwrap().marked_damage, 3);
        let (state, _, _) = play(&card, &scenarios, "damage-token-ceases");
        assert!(on_battlefield(&state, "Soldier Token").is_empty());
        for id in ["damage-target-left-fizzles", "destroy-target-left-fizzles"] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert!(state.events.contains(&Event::AbilityFizzled), "{id}");
        }
        for (id, expected) in [
            ("damage-noncreature-illegal", EngineError::IllegalSelection),
            ("destroy-creature-illegal", EngineError::IllegalSelection),
            (
                "damage-protection-from-red-illegal",
                EngineError::IllegalSelection,
            ),
            (
                "destroy-protection-from-red-illegal",
                EngineError::IllegalSelection,
            ),
            ("damage-hexproof-illegal", EngineError::IllegalSelection),
            ("third-mode-illegal", EngineError::IllegalSelection),
            ("no-mode-chosen-illegal", EngineError::MissingModeChoice),
            ("mode-without-target-illegal", EngineError::MissingTarget),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
            assert_eq!(state.players[0].hand_cards, 1, "{id}");
        }
        let (state, _, _) = play(&card, &scenarios, "uses-stack");
        assert_eq!(state.stack.len(), 1);
        assert_eq!(on_battlefield(&state, "Relic"), vec![1]);
    }

    #[test]
    fn chaos_warp_shuffles_into_the_owners_library_and_reveals() {
        let card = chaos_warp();
        let scenarios = generate_scenarios(&card);
        let library = |state: &GameState, player: u32| {
            state
                .game
                .cards_in(game::Zone::Library(game::PlayerId::new(player)))
                .to_vec()
        };
        let (state, error, _) = play(
            &card,
            &scenarios,
            "opponent-creature-shuffled-land-revealed-enters",
        );
        assert_eq!(error, None);
        // Bear joined B's library (3 lands + Bear), then one land came off the top.
        assert_eq!(library(&state, 1).len(), 3);
        assert_eq!(
            zone_of_named(&state, "Bear"),
            Some(game::Zone::Library(game::PlayerId::new(1)))
        );
        let revealed = state.events.iter().find_map(|event| match event {
            Event::TopCardRevealed(1, card) => Some(*card),
            _ => None,
        });
        let revealed = revealed.expect("B reveals");
        assert_eq!(state.game.zone_of(revealed), Ok(game::Zone::Battlefield));
        assert_eq!(state.game.object(revealed).unwrap().controller.get(), 1);
        let (state, error, _) = play(&card, &scenarios, "nonpermanent-revealed-stays-on-top");
        assert_eq!(error, None);
        assert_eq!(library(&state, 1).len(), 4);
        let Some(Event::TopCardRevealed(1, top)) = state
            .events
            .iter()
            .find(|event| matches!(event, Event::TopCardRevealed(..)))
        else {
            panic!("B reveals");
        };
        assert_eq!(library(&state, 1).last(), Some(top));
        for (id, owner) in [
            ("own-land-shuffled-into-own-library", 0),
            ("stolen-permanent-goes-to-owner", 0),
            ("indestructible-still-shuffled", 1),
            ("third-player-owner-reveals", 2),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert!(
                state.events.iter().any(|event| matches!(
                    event,
                    Event::ShuffledIntoLibrary(_, player) if *player == owner
                )),
                "{id}"
            );
            assert!(
                state.events.iter().any(|event| matches!(
                    event,
                    Event::TopCardRevealed(player, _) if *player == owner
                )),
                "{id}"
            );
        }
        let (state, _, _) = play(&card, &scenarios, "only-card-in-library-returns");
        assert_eq!(on_battlefield(&state, "Bear"), vec![1]);
        assert!(library(&state, 1).is_empty());
        let (state, error, _) = play(
            &card,
            &scenarios,
            "token-into-empty-library-reveals-nothing",
        );
        assert_eq!(error, None);
        assert!(on_battlefield(&state, "Soldier Token").is_empty());
        assert!(
            !state
                .events
                .iter()
                .any(|event| matches!(event, Event::TopCardRevealed(..)))
        );
        let (state, error, _) = play(&card, &scenarios, "revealed-creature-enters-and-triggers");
        assert_eq!(error, None);
        assert!(state.events.contains(&Event::CardDrawn(1)));
        assert_eq!(state.players[1].hand_cards, 1);
        let (state, error, _) = play(&card, &scenarios, "target-left-fizzles");
        assert_eq!(error, None);
        assert!(state.events.contains(&Event::AbilityFizzled));
        assert!(
            !state
                .events
                .iter()
                .any(|event| matches!(event, Event::ShuffledIntoLibrary(..)))
        );
        for (id, expected) in [
            ("opponent-hexproof-illegal", EngineError::IllegalSelection),
            ("protection-from-red", EngineError::IllegalSelection),
        ] {
            let (_, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
        }
        let (_, error, _) = play(&card, &scenarios, "protection-from-green");
        assert_eq!(error, None);
    }

    #[test]
    fn scenarios_verify_and_kill_every_mutation() {
        for card in [beast_within(), abrade(), chaos_warp()] {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 15, "{}: {}", card.name, scenarios.len());
            let failures = verify_scenarios(&card, &scenarios);
            assert!(failures.is_empty(), "{}: {failures:?}", card.name);
            let mutations = mana_permanent_mutations(&card);
            assert!(mutations.len() >= 8, "{}: {}", card.name, mutations.len());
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
        let edit = |base: CardDefinition, change: &dyn Fn(&mut CardDefinition)| {
            let mut card = base;
            change(&mut card);
            card
        };
        let cards = [
            edit(beast_within(), &|card| {
                card.card_types = vec![CardType::Sorcery]
            }),
            edit(beast_within(), &|card| {
                card.abilities[0].effects.swap(0, 1);
            }),
            edit(beast_within(), &|card| {
                card.abilities[0].targets[0].filter.card_types = vec![CardType::Creature];
            }),
            edit(abrade(), &|card| {
                let Effect::Modal { modes } = &mut card.abilities[0].effects[0] else {
                    unreachable!()
                };
                modes.swap(0, 1);
            }),
            edit(chaos_warp(), &|card| {
                card.abilities[0].effects.pop();
            }),
            edit(chaos_warp(), &|card| {
                let ability = card.abilities[0].clone();
                card.abilities.push(ability);
            }),
        ];
        for card in cards {
            assert_eq!(generate_scenarios(&card).len(), 1, "{:?}", card.abilities);
        }
    }
}
