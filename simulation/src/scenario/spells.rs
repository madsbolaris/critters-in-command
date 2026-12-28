//! Executed scenarios for the three targeted removal-instant shapes (`ir::is_removal_spell`)
//! and the two X-sorcery shapes (`ir::is_x_spell`):
//!
//! - Beast Within: "Destroy target permanent. Its controller creates a 3/3 green Beast
//!   creature token." (`ir::is_destroy_and_beast_spell`);
//! - Abrade: "Choose one — • Abrade deals 3 damage to target creature. • Destroy target
//!   artifact." (`ir::is_modal_damage_or_destroy_artifact_spell`);
//! - Chaos Warp: "The owner of target permanent shuffles it into their library, then reveals
//!   the top card of their library. If it's a permanent card, they put it onto the
//!   battlefield." (`ir::is_chaos_warp_spell`);
//! - Finale of Devastation: "Search your library and/or graveyard for a creature card with
//!   mana value X or less and put it onto the battlefield. If you search your library this
//!   way, shuffle. If X is 10 or more, creatures you control get +X/+X and gain haste until
//!   end of turn." (`ir::is_finale_of_devastation_spell`);
//! - Subterranean Tremors: "Subterranean Tremors deals X damage to each creature without
//!   flying. If X is 4 or more, destroy all artifacts. If X is 8 or more, create an 8/8 red
//!   Lizard creature token." (`ir::is_subterranean_tremors_spell`);
//! - Krosan Grip: "Split second. Destroy target artifact or enchantment."
//!   (`ir::is_krosan_grip_card`): while it is on the stack no player can cast spells or
//!   activate non-mana abilities (`GameState::split_second_on_stack`), checked for both
//!   players, for a second copy, a permanent spell, and an activated ability, with a mana
//!   ability still allowed, and lifted once it resolves, fizzles, or is countered;
//! - Heroic Intervention: "Permanents you control gain hexproof and indestructible until end
//!   of turn." (`ir::is_heroic_intervention_spell`), probed for every permanent type, the
//!   opponent's targeting (`SpellStep::TargetAs`), lethal damage (`SpellStep::Sba`), cleanup,
//!   and a permanent controlled only after the spell resolved;
//! - Commune with Dinosaurs: "Look at the top five cards of your library. You may reveal a
//!   Dinosaur or land card from among them and put it into your hand. Put the rest on the
//!   bottom of your library in any order." (`ir::is_commune_with_dinosaurs_spell`), answered
//!   with `GameState::resolve_top_with_look_pick_choice`.
//!
//! X spells are cast with `GameState::cast_spell_with_x` (X announced on cast, stored on the
//! stack object) and Finale's search is answered with
//! `GameState::resolve_top_with_library_or_graveyard_choice`; the X = 0, small-X, and
//! threshold-boundary (X = 3/4, 7/8, 9/10) cases kill every threshold mutation.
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
use crate::engine::{LibraryOrGraveyardChoice, LookPickChoice, ModeChoice};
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
    /// Has flying.
    Flying,
    /// A Treasure artifact token created under the world card's owner's control.
    TreasureToken,
    /// "{T}: Add {G}." (a mana ability, never uses the stack).
    ManaSource,
    /// "{T}: Draw a card." (an activated, non-mana ability).
    DrawEngine,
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
    /// Player 0 casts spell copy `copy` (mode 0, no targets) sacrificing world permanent
    /// `sacrifice` for its additional cost (`GameState::cast_spell_sacrificing`).
    CastSacrificing { copy: usize, sacrifice: usize },
    /// Player 0 casts spell copy `copy` announcing this X, with these world targets.
    CastX {
        copy: usize,
        x: u16,
        targets: Vec<usize>,
    },
    /// Resolve the top object declining its library search (illegal for a mandatory one).
    ResolveDeclineSearch,
    /// Resolve the top object searching but finding no card (legal: "a land card" may be
    /// failed to find even when the library has one).
    ResolveFindNothing,
    /// Resolve the top object answering Finale of Devastation's search: whether the library
    /// is searched and the world card found there or in the graveyard.
    ResolveSearch {
        search_library: bool,
        library: Option<usize>,
        graveyard: Option<usize>,
    },
    /// Resolve the top object answering Commune with Dinosaurs' look-and-pick: the world card
    /// revealed into hand and the order (last is bottommost) the other looked-at world cards
    /// go to the bottom of the library in.
    ResolveLookPick {
        pick: Option<usize>,
        bottom: Vec<usize>,
    },
    /// Player `player` checks whether world permanent `index` is a legal target for one of
    /// their spells (a hexproof or shroud failure ends the script with the error).
    TargetAs { player: usize, index: usize },
    /// Perform state-based actions for creatures (lethal damage, CR 704.5f-g).
    Sba,
    /// Player `player` casts the permanent card world `index` from their hand.
    CastPermanent { index: usize, player: usize },
    /// Player `player` activates the first ability of world permanent `index`.
    Activate { index: usize, player: usize },
    /// Counter the top stack object (it leaves the stack without resolving).
    CounterTop,
    /// End the turn (cleanup ends "until end of turn" effects and removes marked damage).
    EndTurn,
    /// Exile world card `i` (a target leaving before resolution).
    Exile(usize),
    /// The given player gains control of world permanent `i`.
    GainControl(usize, usize),
    /// Mark damage on world permanent `i`.
    Damage(usize, u32),
    /// Resolve the top object answering Path to Exile's search by the exiled creature's
    /// controller: whether they search and the world card they find (`None`: nothing).
    ResolveControllerSearch { search: bool, card: Option<usize> },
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
    FinaleOfDevastation,
    SubterraneanTremors,
    KrosanGrip,
    HeroicIntervention,
    /// "Untap all creatures you control." (`ir::is_vitalize_spell`).
    Vitalize,
    /// "Return all creature cards with mana value 2 or less from your graveyard to the
    /// battlefield." (`ir::is_raise_the_past_spell`).
    RaiseThePast,
    CommuneWithDinosaurs,
    /// "Create N <token>." (Hop to It).
    TokenSpell,
    /// "Create X <token>." with an optional indestructible grant (`ir::is_x_token_spell`).
    XTokenSpell,
    /// Swords to Plowshares or Path to Exile (`ir::is_exile_removal_card`).
    ExileRemoval,
    /// Cabaretti Charm (`ir::is_cabaretti_charm_spell`).
    CabarettiCharm,
    /// Pawpatch Formation (`ir::is_pawpatch_formation_spell`).
    PawpatchFormation,
    /// Crop Rotation (`ir::is_crop_rotation_spell`).
    CropRotation,
}

/// True if the ability belongs to this family (in any shape): a spell ability with targets,
/// modes, or a removal-spell effect.
pub(super) fn is_spell_family(ability: &Ability) -> bool {
    // Farmer Cotton's X-token ETB trigger and Chord of Calling's search belong to `xcost`.
    if super::xcost::owns_ability(ability) {
        return false;
    }
    if crate::ir::is_aura_attach_land_spell(ability)
        || crate::ir::is_aura_attach_forest_spell(ability)
        || crate::ir::is_boseiju_channel_ability(ability)
        || crate::ir::is_vandalblast_spell(ability)
        || crate::ir::is_vandalblast_overload(ability)
        || super::alt_cost_modal::owns_ability(ability)
        || super::random_spells::owns_ability(ability)
        // For the Common Good belongs to `statics` (with the token copy effects).
        || ability.effects.contains(&Effect::CreateXTokenCopiesOfTarget)
        // Clever Concealment belongs to `statics` (with phasing).
        || crate::ir::is_clever_concealment_part(ability)
    {
        return false;
    }
    ability.kind == AbilityKind::Spell
        && (!ability.targets.is_empty()
            || ability.effects.iter().any(|effect| {
                crate::ir::is_removal_spell_effect(effect) || matches!(effect, Effect::Modal { .. })
            }))
        || crate::ir::is_token_spell(ability)
        || crate::ir::is_vitalize_spell(ability)
        || crate::ir::is_crop_rotation_spell(ability)
        || ability.effects.iter().any(|effect| {
            crate::ir::is_removal_spell_effect(effect)
                || crate::ir::is_x_spell_effect(effect)
                || crate::ir::is_utility_spell_effect(effect)
        })
}

/// The card's removal shape, `Some(None)` if it has no family ability, or `None` if a family
/// ability has an unsupported shape or the card is not exactly a single-ability instant.
fn shape(card: &CardDefinition) -> Option<Option<Shape>> {
    // Convoke spells (March of the Multitudes) belong to `xcost` as whole cards.
    if super::xcost::owns_card(card) {
        return Some(None);
    }
    let family: Vec<_> = card
        .abilities
        .iter()
        .filter(|ability| is_spell_family(ability))
        .collect();
    let [ability] = family.as_slice() else {
        return family.is_empty().then_some(None);
    };
    if crate::ir::is_krosan_grip_card(card) {
        return Some(Some(Shape::KrosanGrip));
    }
    if crate::ir::is_exile_removal_card(card) {
        return Some(Some(Shape::ExileRemoval));
    }
    if card.abilities.len() != 1 {
        return None;
    }
    if crate::ir::is_utility_spell(ability) {
        let expected = if crate::ir::is_instant_utility_spell(ability) {
            CardType::Instant
        } else {
            CardType::Sorcery
        };
        if card.card_types != [expected] {
            return None;
        }
        return Some(Some(if crate::ir::is_heroic_intervention_spell(ability) {
            Shape::HeroicIntervention
        } else if crate::ir::is_vitalize_spell(ability) {
            Shape::Vitalize
        } else if crate::ir::is_raise_the_past_spell(ability) {
            Shape::RaiseThePast
        } else {
            Shape::CommuneWithDinosaurs
        }));
    }
    let x_token = crate::ir::is_x_token_spell(ability);
    if x_token || crate::ir::is_token_spell(ability) {
        let x_symbols = card
            .mana_cost
            .iter()
            .filter(|symbol| **symbol == ManaSymbol::X)
            .count();
        if !matches!(
            card.card_types.as_slice(),
            [CardType::Instant] | [CardType::Sorcery]
        ) || x_symbols != usize::from(x_token)
        {
            return None;
        }
        return Some(Some(if x_token {
            Shape::XTokenSpell
        } else {
            Shape::TokenSpell
        }));
    }
    if crate::ir::is_x_spell(ability) {
        if card.card_types != [CardType::Sorcery]
            || card
                .mana_cost
                .iter()
                .filter(|symbol| **symbol == ManaSymbol::X)
                .count()
                != 1
        {
            return None;
        }
        return Some(Some(
            if crate::ir::is_finale_of_devastation_spell(ability) {
                Shape::FinaleOfDevastation
            } else {
                Shape::SubterraneanTremors
            },
        ));
    }
    if card.card_types != [CardType::Instant] {
        return None;
    }
    Some(Some(if crate::ir::is_destroy_and_beast_spell(ability) {
        Shape::BeastWithin
    } else if crate::ir::is_modal_damage_or_destroy_artifact_spell(ability) {
        Shape::Abrade
    } else if crate::ir::is_chaos_warp_spell(ability) {
        Shape::ChaosWarp
    } else if crate::ir::is_cabaretti_charm_spell(ability) {
        Shape::CabarettiCharm
    } else if crate::ir::is_pawpatch_formation_spell(ability) {
        Shape::PawpatchFormation
    } else if crate::ir::is_crop_rotation_spell(ability) {
        Shape::CropRotation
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

fn cast_x(x: u16) -> SpellStep {
    SpellStep::CastX {
        copy: 0,
        x,
        targets: vec![],
    }
}

fn search(library: Option<usize>, graveyard: Option<usize>) -> SpellStep {
    SpellStep::ResolveSearch {
        search_library: true,
        library,
        graveyard,
    }
}

fn with_mana_value(entry: (WorldCard, SpellRole), mana_value: u8) -> (WorldCard, SpellRole) {
    let (mut card, role) = entry;
    card.mana_value = mana_value;
    (card, role)
}

fn probed(mut case: SpellScenario, index: usize) -> SpellScenario {
    case.probe = Some(index);
    case
}

/// X announcement legality shared by both X spells.
fn x_announcement_cases() -> Vec<Case> {
    use SpellStep::*;
    let world = || vec![creature("Bear", 2, 1)];
    vec![
        (
            "uses-stack",
            scenario(world(), vec![cast_x(3)]),
            vec!["spell.stack", "spell.x"],
        ),
        (
            "no-x-announced-illegal",
            scenario(world(), vec![cast(0, vec![]), ResolveAll]),
            vec!["spell.x"],
        ),
        (
            "cast-without-choice-illegal",
            scenario(world(), vec![CastWithoutChoice(0), ResolveAll]),
            vec!["spell.x"],
        ),
        (
            "target-illegal",
            scenario(
                world(),
                vec![
                    CastX {
                        copy: 0,
                        x: 3,
                        targets: vec![0],
                    },
                    ResolveAll,
                ],
            ),
            vec!["target.count"],
        ),
    ]
}

fn finale_cases() -> Vec<Case> {
    use SpellStep::*;
    let library = |name: &str, mana_value: u8| {
        with_mana_value(library_card(name, vec![CardType::Creature], 0), mana_value)
    };
    let graveyard = |name: &str, mana_value: u8, owner: usize| {
        with_mana_value(
            (
                world_card(name, vec![CardType::Creature], owner, WorldZone::Graveyard),
                SpellRole::Plain,
            ),
            mana_value,
        )
    };
    let world = || {
        vec![
            creature("Own Bear", 2, 0), // 0
            creature("Opp Bear", 2, 1), // 1
            library("Lib One", 1),      // 2
            library("Lib Three", 3),    // 3
            with_mana_value(library_card("Lib Relic", vec![CardType::Artifact], 0), 1), // 4
            graveyard("Grave Two", 2, 0), // 5
            graveyard("Grave Four", 4, 0), // 6
            graveyard("Opp Grave", 1, 1), // 7
            library("Lib Zero", 0),     // 8
            with_role(library("Lib Scout", 2), SpellRole::EntersDraw), // 9
            library("Lib Ten", 10),     // 10
            permanent("Own Relic", vec![CardType::Artifact], 0), // 11
            with_role(creature("Soldier", 1, 0), SpellRole::Token), // 12
            with_mana_value(
                (
                    world_card(
                        "Grave Relic",
                        vec![CardType::Artifact],
                        0,
                        WorldZone::Graveyard,
                    ),
                    SpellRole::Plain,
                ),
                1,
            ), // 13
        ]
    };
    let run = |x: u16, answer: SpellStep| scenario(world(), vec![cast_x(x), answer, ResolveAll]);
    vec![
        (
            "x0-fetches-zero-mana-value",
            probed(run(0, search(Some(8), None)), 8),
            vec!["spell.x", "effect.search-library", "filter.mana-value-x"],
        ),
        (
            "x0-one-drop-illegal",
            run(0, search(Some(2), None)),
            vec!["filter.mana-value-x"],
        ),
        (
            "x3-fetches-three-drop-unpumped",
            probed(run(3, search(Some(3), None)), 3),
            vec![
                "effect.search-library",
                "filter.mana-value-x",
                "effect.x-threshold",
            ],
        ),
        (
            "x2-three-drop-illegal",
            run(2, search(Some(3), None)),
            vec!["filter.mana-value-x"],
        ),
        (
            "noncreature-library-card-illegal",
            run(3, search(Some(4), None)),
            vec!["filter.creature-card"],
        ),
        (
            "noncreature-graveyard-card-illegal",
            run(3, search(None, Some(13))),
            vec!["filter.creature-card"],
        ),
        (
            "graveyard-after-failed-library-search",
            probed(run(2, search(None, Some(5))), 5),
            vec!["effect.search-graveyard", "effect.shuffle"],
        ),
        (
            "graveyard-without-library-search",
            run(
                2,
                ResolveSearch {
                    search_library: false,
                    library: None,
                    graveyard: Some(5),
                },
            ),
            vec!["effect.search-graveyard"],
        ),
        (
            "graveyard-four-drop-illegal",
            run(2, search(None, Some(6))),
            vec!["filter.mana-value-x"],
        ),
        (
            "opponent-graveyard-illegal",
            run(2, search(None, Some(7))),
            vec!["effect.search-graveyard"],
        ),
        (
            "library-card-without-search-illegal",
            run(
                2,
                ResolveSearch {
                    search_library: false,
                    library: Some(2),
                    graveyard: None,
                },
            ),
            vec!["effect.search-library"],
        ),
        (
            "both-zones-illegal",
            run(2, search(Some(2), Some(5))),
            vec!["effect.search-graveyard"],
        ),
        (
            "find-nothing-still-shuffles",
            run(5, search(None, None)),
            vec!["effect.shuffle"],
        ),
        (
            "decline-both-searches",
            run(
                5,
                ResolveSearch {
                    search_library: false,
                    library: None,
                    graveyard: None,
                },
            ),
            vec!["effect.search-library"],
        ),
        (
            "fetched-creature-enters-and-triggers",
            run(2, search(Some(9), None)),
            vec!["effect.put-permanent", "trigger.enters"],
        ),
        (
            "x9-no-pump-no-haste",
            probed(run(9, search(Some(3), None)), 0),
            vec!["effect.x-threshold"],
        ),
        (
            "x9-ten-drop-illegal",
            run(9, search(Some(10), None)),
            vec!["filter.mana-value-x"],
        ),
        (
            "x10-fetched-creature-pumped-with-haste",
            probed(run(10, search(Some(3), None)), 3),
            vec![
                "effect.x-threshold",
                "effect.boost-x",
                "effect.haste",
                "effect.order",
            ],
        ),
        (
            "x10-ten-drop-own-creature-pumped",
            probed(run(10, search(Some(10), None)), 0),
            vec!["filter.mana-value-x", "effect.boost-x", "effect.haste"],
        ),
        (
            "x10-opponent-creature-unaffected",
            probed(run(10, search(None, None)), 1),
            vec!["effect.controller"],
        ),
        (
            "x10-token-pumped",
            probed(run(10, search(None, None)), 12),
            vec!["effect.boost-x", "effect.haste"],
        ),
        (
            "x12-pumps-by-x",
            probed(run(12, search(None, None)), 0),
            vec!["effect.boost-x"],
        ),
        (
            "x10-pump-ends-at-cleanup",
            probed(
                scenario(
                    world(),
                    vec![cast_x(10), search(None, None), ResolveAll, EndTurn],
                ),
                0,
            ),
            vec!["effect.duration"],
        ),
        (
            "missing-search-choice-illegal",
            scenario(world(), vec![cast_x(3), ResolveAll]),
            vec!["effect.search-library"],
        ),
    ]
}

fn tremors_cases() -> Vec<Case> {
    use SpellStep::*;
    let world = || {
        vec![
            creature("Bear", 2, 1),                                                 // 0
            creature("Own Bear", 2, 0),                                             // 1
            with_role(creature("Drake", 2, 1), SpellRole::Flying),                  // 2
            creature("Giant", 3, 1),                                                // 3
            permanent("Relic", vec![CardType::Artifact], 1),                        // 4
            permanent("Own Relic", vec![CardType::Artifact], 0),                    // 5
            indestructible(permanent("Sturdy Relic", vec![CardType::Artifact], 1)), // 6
            {
                let (mut card, role) = creature("Construct", 3, 1);
                card.card_types = vec![CardType::Artifact, CardType::Creature];
                (card, role)
            }, // 7
            with_role(
                creature("Red Ward", 2, 1),
                SpellRole::ProtectionFrom(Color::Red),
            ), // 8
            indestructible(creature("Sturdy", 2, 1)),                               // 9
            with_role(creature("Soldier", 1, 0), SpellRole::Token),                 // 10
            permanent("Charm", vec![CardType::Enchantment], 1),                     // 11
            with_role(creature("Big Drake", 9, 1), SpellRole::Flying),              // 12
        ]
    };
    let resolve = |x: u16| scenario(world(), vec![cast_x(x), ResolveAll]);
    vec![
        (
            "x0-deals-no-damage",
            resolve(0),
            vec!["spell.x", "effect.damage-x"],
        ),
        (
            "x1-kills-token-only",
            probed(resolve(1), 0),
            vec!["effect.damage-x", "sba.damage"],
        ),
        (
            "x2-kills-nonflyers-flyer-survives",
            probed(resolve(2), 2),
            vec![
                "effect.damage-x",
                "filter.without-flying",
                "damage.protection",
                "sba.indestructible",
            ],
        ),
        (
            "x3-artifacts-survive",
            resolve(3),
            vec!["effect.x-threshold", "sba.damage"],
        ),
        (
            "x4-destroys-all-artifacts",
            resolve(4),
            vec![
                "effect.x-threshold",
                "effect.destroy-all",
                "filter.artifact",
            ],
        ),
        ("x7-no-lizard", resolve(7), vec!["effect.x-threshold"]),
        (
            "x8-lizard-created-undamaged",
            resolve(8),
            vec!["effect.x-threshold", "token.lizard", "effect.order"],
        ),
        (
            "x9-big-flyer-untouched",
            probed(resolve(9), 12),
            vec!["filter.without-flying"],
        ),
        (
            "damage-adds-to-marked-damage",
            scenario(world(), vec![Damage(3, 1), cast_x(2), ResolveAll]),
            vec!["effect.damage-x", "sba.damage"],
        ),
        (
            "x4-indestructible-artifact-creature-survives",
            {
                let mut world = world();
                let (mut card, role) = indestructible(creature("Sturdy Construct", 2, 1));
                card.card_types = vec![CardType::Artifact, CardType::Creature];
                world.push((card, role));
                let target = world.len() - 1;
                probed(scenario(world, vec![cast_x(4), ResolveAll]), target)
            },
            vec!["effect.destroy-all", "sba.indestructible"],
        ),
        (
            "x8-lizard-for-caster-with-three-players",
            {
                let mut world = world();
                world.push(creature("Far Bear", 2, 2));
                let mut case = scenario(world, vec![cast_x(8), ResolveAll]);
                case.players = 3;
                case
            },
            vec!["token.lizard", "effect.controller"],
        ),
        (
            "third-player-creature-damaged",
            {
                let mut world = world();
                world.push(creature("Far Bear", 2, 2));
                let mut case = scenario(world, vec![cast_x(2), ResolveAll]);
                case.players = 3;
                case
            },
            vec!["effect.damage-x"],
        ),
    ]
}

/// Cases shared by the token spells: the caster gets the tokens (not the opponent or a third
/// player), the spell uses the stack, a countered spell makes none, and a spell with no
/// modes or targets rejects both.
fn token_spell_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        creature("Bear", 2, 1),                                 // 0
        creature("Own Bear", 2, 0),                             // 1
        with_role(creature("Soldier", 1, 0), SpellRole::Token), // 2
    ]
}

fn token_spell_shared_cases(cast_step: fn() -> SpellStep) -> Vec<Case> {
    use SpellStep::*;
    let three_players = || {
        let mut case = scenario(
            {
                let mut world = token_spell_world();
                world.push(creature("Far Bear", 2, 2));
                world
            },
            vec![cast_step(), ResolveAll],
        );
        case.players = 3;
        case
    };
    vec![
        (
            "token-spell-uses-stack",
            scenario(token_spell_world(), vec![cast_step()]),
            vec!["spell.stack"],
        ),
        (
            "tokens-for-the-caster",
            scenario(token_spell_world(), vec![cast_step(), ResolveAll]),
            vec!["effect.token", "effect.controller"],
        ),
        (
            "tokens-for-the-caster-with-three-players",
            three_players(),
            vec!["effect.token", "effect.controller"],
        ),
        (
            "countered-creates-nothing",
            scenario(token_spell_world(), vec![cast_step(), CounterTop]),
            vec!["spell.counter"],
        ),
        (
            "tokens-persist-through-end-of-turn",
            scenario(token_spell_world(), vec![cast_step(), ResolveAll, EndTurn]),
            vec!["effect.token"],
        ),
    ]
}

fn token_spell_cases() -> Vec<Case> {
    use SpellStep::*;
    let mut cases = token_spell_shared_cases(|| cast(0, vec![]));
    cases.extend([
        (
            "target-illegal",
            scenario(token_spell_world(), vec![cast(0, vec![0]), ResolveAll]),
            vec!["target.count"],
        ),
        (
            "second-mode-illegal",
            scenario(token_spell_world(), vec![cast(1, vec![]), ResolveAll]),
            vec!["spell.modes"],
        ),
        (
            "cast-with-an-x-illegal",
            scenario(token_spell_world(), vec![cast_x(2), ResolveAll]),
            vec!["spell.x"],
        ),
    ]);
    cases
}

fn x_token_spell_cases(card: &CardDefinition) -> Vec<Case> {
    use SpellStep::*;
    let mut cases = vec![
        (
            "x0-creates-no-tokens",
            scenario(token_spell_world(), vec![cast_x(0), ResolveAll]),
            vec!["spell.x", "effect.token-x"],
        ),
        (
            "x1-creates-one-token",
            scenario(token_spell_world(), vec![cast_x(1), ResolveAll]),
            vec!["spell.x", "effect.token-x"],
        ),
        (
            "x2-creates-two-tokens",
            scenario(token_spell_world(), vec![cast_x(2), ResolveAll]),
            vec!["spell.x", "effect.token-x"],
        ),
        (
            "x5-creates-five-tokens",
            scenario(token_spell_world(), vec![cast_x(5), ResolveAll]),
            vec!["spell.x", "effect.token-x"],
        ),
        (
            "x300-creates-three-hundred-tokens",
            scenario(token_spell_world(), vec![cast_x(300), ResolveAll]),
            vec!["spell.x", "effect.token-x"],
        ),
    ];
    cases.extend(token_spell_shared_cases(|| cast_x(3)));
    if card.abilities[0].effects.len() == 2 {
        // Creatures you control gain indestructible until end of turn (fixed on resolution,
        // tokens just created included).
        let grant = |probe: usize| {
            probed(
                scenario(token_spell_world(), vec![cast_x(2), ResolveAll]),
                probe,
            )
        };
        cases.extend([
            (
                "own-creature-gains-indestructible",
                grant(1),
                vec!["effect.indestructible", "filter.controlled-creature"],
            ),
            (
                "own-token-gains-indestructible",
                grant(2),
                vec!["effect.indestructible", "filter.controlled-creature"],
            ),
            (
                "opponent-creature-unaffected",
                grant(0),
                vec!["effect.controller"],
            ),
            (
                "own-noncreature-unaffected",
                {
                    let mut world = token_spell_world();
                    world.push(permanent("Own Relic", vec![CardType::Artifact], 0));
                    probed(scenario(world, vec![cast_x(2), ResolveAll]), 3)
                },
                vec!["filter.controlled-creature"],
            ),
            (
                "x0-still-grants-indestructible",
                probed(
                    scenario(token_spell_world(), vec![cast_x(0), ResolveAll]),
                    1,
                ),
                vec!["effect.indestructible", "effect.order"],
            ),
            (
                "lethal-damage-survives",
                probed(
                    scenario(
                        token_spell_world(),
                        vec![Damage(1, 2), cast_x(1), ResolveAll, Sba],
                    ),
                    1,
                ),
                vec!["effect.indestructible", "sba.damage"],
            ),
            (
                "grant-ends-at-cleanup",
                probed(
                    scenario(token_spell_world(), vec![cast_x(1), ResolveAll, EndTurn]),
                    1,
                ),
                vec!["effect.duration"],
            ),
            (
                "creature-controlled-later-unaffected",
                probed(
                    scenario(
                        token_spell_world(),
                        vec![cast_x(1), ResolveAll, GainControl(0, 0)],
                    ),
                    0,
                ),
                vec!["effect.fixed-set"],
            ),
        ]);
    }
    cases
}

fn with_subtype(entry: (WorldCard, SpellRole), subtype: &str) -> (WorldCard, SpellRole) {
    let (mut card, role) = entry;
    card.subtypes.push(Subtype::Named(subtype.into()));
    (card, role)
}

fn in_hand(name: &str, owner: usize) -> (WorldCard, SpellRole) {
    let mut card = world_card(name, vec![CardType::Creature], owner, WorldZone::Hand);
    card.mana_value = 0;
    (card, SpellRole::Plain)
}

fn target_as(player: usize, index: usize) -> SpellStep {
    SpellStep::TargetAs { player, index }
}

/// Cast-legality cases shared by the two non-X, targetless spells (Heroic Intervention,
/// Commune with Dinosaurs): nothing is announced, chosen, or targeted on cast.
fn targetless_cast_cases(world: fn() -> Vec<(WorldCard, SpellRole)>) -> Vec<Case> {
    use SpellStep::*;
    vec![
        (
            "uses-stack",
            scenario(world(), vec![cast(0, vec![])]),
            vec!["spell.stack"],
        ),
        (
            "target-illegal",
            scenario(world(), vec![cast(0, vec![0]), ResolveAll]),
            vec!["target.count"],
        ),
        (
            "second-mode-illegal",
            scenario(world(), vec![cast(1, vec![]), ResolveAll]),
            vec!["spell.modes"],
        ),
        (
            "x-announced-illegal",
            scenario(
                world(),
                vec![
                    CastX {
                        copy: 0,
                        x: 1,
                        targets: vec![],
                    },
                    ResolveAll,
                ],
            ),
            vec!["spell.x"],
        ),
        (
            "cast-without-choice",
            scenario(world(), vec![CastWithoutChoice(0), ResolveAll]),
            vec!["spell.stack"],
        ),
    ]
}

fn heroic_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        creature("Own Bear", 2, 0),                             // 0
        permanent("Own Land", vec![CardType::Land], 0),         // 1
        permanent("Own Relic", vec![CardType::Artifact], 0),    // 2
        creature("Opp Bear", 2, 1),                             // 3
        with_role(creature("Soldier", 1, 0), SpellRole::Token), // 4
    ]
}

fn heroic_cases() -> Vec<Case> {
    use SpellStep::*;
    let resolved = |probe: usize| {
        probed(
            scenario(heroic_world(), vec![cast(0, vec![]), ResolveAll]),
            probe,
        )
    };
    let mut cases = vec![
        (
            "own-creature-gains-both",
            resolved(0),
            vec![
                "effect.hexproof",
                "effect.indestructible",
                "filter.controlled-permanent",
            ],
        ),
        (
            "own-land-gains-both",
            resolved(1),
            vec!["filter.controlled-permanent", "filter.any-permanent-type"],
        ),
        (
            "own-artifact-gains-both",
            resolved(2),
            vec!["filter.any-permanent-type"],
        ),
        (
            "own-token-gains-both",
            resolved(4),
            vec!["filter.any-permanent-type"],
        ),
        (
            "opponent-permanent-unaffected",
            resolved(3),
            vec!["effect.controller"],
        ),
        (
            "opponent-cannot-target-after",
            scenario(
                heroic_world(),
                vec![cast(0, vec![]), ResolveAll, target_as(1, 0)],
            ),
            vec!["target.hexproof"],
        ),
        (
            "opponent-can-target-while-on-stack",
            scenario(heroic_world(), vec![cast(0, vec![]), target_as(1, 0)]),
            vec!["target.hexproof", "spell.stack"],
        ),
        (
            "opponent-can-target-own-opponent-permanent-after",
            scenario(
                heroic_world(),
                vec![cast(0, vec![]), ResolveAll, target_as(1, 3)],
            ),
            vec!["effect.controller"],
        ),
        (
            "controller-can-still-target-own",
            scenario(
                heroic_world(),
                vec![cast(0, vec![]), ResolveAll, target_as(0, 0)],
            ),
            vec!["target.hexproof", "target.controller"],
        ),
        (
            "lethal-damage-survives",
            probed(
                scenario(
                    heroic_world(),
                    vec![Damage(0, 2), cast(0, vec![]), ResolveAll, Sba],
                ),
                0,
            ),
            vec!["effect.indestructible", "sba.damage"],
        ),
        (
            "lethal-damage-without-the-spell-dies",
            probed(scenario(heroic_world(), vec![Damage(0, 2), Sba]), 0),
            vec!["sba.damage"],
        ),
        (
            "grant-ends-at-cleanup",
            probed(
                scenario(heroic_world(), vec![cast(0, vec![]), ResolveAll, EndTurn]),
                0,
            ),
            vec!["effect.duration"],
        ),
        (
            "targetable-again-after-cleanup",
            scenario(
                heroic_world(),
                vec![cast(0, vec![]), ResolveAll, EndTurn, target_as(1, 0)],
            ),
            vec!["effect.duration", "target.hexproof"],
        ),
        (
            "permanent-controlled-later-unaffected",
            probed(
                scenario(
                    heroic_world(),
                    vec![cast(0, vec![]), ResolveAll, GainControl(3, 0)],
                ),
                3,
            ),
            vec!["effect.fixed-set"],
        ),
    ];
    cases.extend(targetless_cast_cases(heroic_world));
    cases
}

fn tapped(entry: (WorldCard, SpellRole)) -> (WorldCard, SpellRole) {
    let (mut card, role) = entry;
    card.tapped = true;
    (card, role)
}

fn vitalize_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        tapped(creature("Own Bear", 2, 0)),                          // 0
        tapped(permanent("Own Land", vec![CardType::Land], 0)),      // 1
        tapped(permanent("Own Relic", vec![CardType::Artifact], 0)), // 2
        tapped(creature("Opp Bear", 2, 1)),                          // 3
        tapped(with_role(creature("Soldier", 1, 0), SpellRole::Token)), // 4
        creature("Untapped Bear", 2, 0),                             // 5
        tapped(permanent(
            "Own Construct",
            vec![CardType::Artifact, CardType::Creature],
            0,
        )), // 6
    ]
}

/// Vitalize's cases: on resolution every creature its controller controls untaps (tokens and
/// artifact creatures included); lands, noncreature artifacts, and the opponent's creatures
/// stay tapped; a creature controlled only from resolution on is untapped, one given away
/// before resolution is not; an already untapped creature stays untapped.
fn vitalize_cases() -> Vec<Case> {
    use SpellStep::*;
    let resolved = || scenario(vitalize_world(), vec![cast(0, vec![]), ResolveAll]);
    let mut cases = vec![
        (
            "own-creatures-untap",
            resolved(),
            vec!["effect.untap", "filter.controlled-creature"],
        ),
        (
            "lands-and-artifacts-stay-tapped",
            probed(resolved(), 1),
            vec!["filter.creature"],
        ),
        (
            "token-and-artifact-creature-untap",
            probed(resolved(), 6),
            vec!["filter.creature", "effect.untap"],
        ),
        (
            "opponent-creature-stays-tapped",
            probed(resolved(), 3),
            vec!["effect.controller"],
        ),
        (
            "stolen-before-resolution-untaps",
            scenario(
                vitalize_world(),
                vec![cast(0, vec![]), GainControl(3, 0), ResolveAll],
            ),
            vec!["effect.controller", "effect.on-resolution"],
        ),
        (
            "given-away-before-resolution-stays-tapped",
            scenario(
                vitalize_world(),
                vec![cast(0, vec![]), GainControl(0, 1), ResolveAll],
            ),
            vec!["effect.controller", "effect.on-resolution"],
        ),
        (
            "on-stack-nothing-untaps-yet",
            scenario(vitalize_world(), vec![cast(0, vec![])]),
            vec!["spell.stack"],
        ),
        (
            "countered-untaps-nothing",
            scenario(vitalize_world(), vec![cast(0, vec![]), CounterTop]),
            vec!["spell.stack"],
        ),
    ];
    cases.extend(targetless_cast_cases(vitalize_world));
    cases
}

fn charm_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        creature("Own Bear", 2, 0),                               // 0
        creature("Own Cub", 2, 0),                                // 1
        with_role(creature("Soldier", 1, 0), SpellRole::Token),   // 2
        creature("Three", 3, 1),                                  // 3
        creature("Four", 4, 1),                                   // 4
        permanent("Relic", vec![CardType::Artifact], 1),          // 5
        with_role(creature("Warded", 3, 1), SpellRole::Hexproof), // 6
        with_role(
            creature("Green Ward", 3, 1),
            SpellRole::ProtectionFrom(Color::Green),
        ), // 7
        permanent("Own Land", vec![CardType::Land], 0),           // 8
        creature("Opp Bear", 2, 1),                               // 9
        permanent("Walker", vec![CardType::Planeswalker], 1),     // 10
    ]
}

/// Cabaretti Charm's cases: the damage mode deals damage equal to the creatures its controller
/// controls on resolution (tokens included; opponents' creatures, lands, and creatures given
/// away before resolution excluded) to a creature target; the overrun mode gives exactly the
/// controller's creatures +1/+1 and trample until end of turn; the token mode creates two
/// green and white Citizens; targets are checked for type, hexproof, and protection from the
/// spell's colors; illegal modes and missing targets fail.
fn charm_cases() -> Vec<Case> {
    use SpellStep::*;
    let resolve = |mode: usize, targets: Vec<usize>| {
        scenario(charm_world(), vec![cast(mode, targets), ResolveAll])
    };
    vec![
        (
            "damage-equals-your-creatures-kills-three",
            resolve(0, vec![3]),
            vec![
                "spell.modes",
                "effect.damage",
                "effect.damage-count",
                "sba.damage",
            ],
        ),
        (
            "damage-four-toughness-survives",
            probed(resolve(0, vec![4]), 4),
            vec!["effect.damage-count"],
        ),
        (
            "damage-counted-on-resolution",
            scenario(
                charm_world(),
                vec![cast(0, vec![3]), GainControl(0, 1), ResolveAll],
            ),
            vec!["effect.damage-count", "effect.on-resolution"],
        ),
        (
            "damage-counts-gained-creature",
            scenario(
                charm_world(),
                vec![cast(0, vec![4]), GainControl(9, 0), ResolveAll],
            ),
            vec!["effect.damage-count", "effect.on-resolution"],
        ),
        (
            "damage-own-creature",
            resolve(0, vec![1]),
            vec!["target.any-controller"],
        ),
        (
            "damage-planeswalker-legal",
            scenario(charm_world(), vec![cast(0, vec![10])]),
            vec!["target.filter"],
        ),
        (
            "damage-artifact-illegal",
            resolve(0, vec![5]),
            vec!["target.filter"],
        ),
        (
            "damage-land-illegal",
            resolve(0, vec![8]),
            vec!["target.filter"],
        ),
        (
            "damage-hexproof-illegal",
            resolve(0, vec![6]),
            vec!["target.hexproof"],
        ),
        (
            "damage-protection-from-green-illegal",
            resolve(0, vec![7]),
            vec!["target.protection"],
        ),
        (
            "damage-needs-target",
            resolve(0, vec![]),
            vec!["target.count"],
        ),
        (
            "damage-target-gone-fizzles",
            scenario(charm_world(), vec![cast(0, vec![3]), Exile(3), ResolveAll]),
            vec!["target.recheck"],
        ),
        (
            "overrun-boosts-your-creature",
            probed(resolve(1, vec![]), 0),
            vec!["effect.boost", "effect.trample"],
        ),
        (
            "overrun-boosts-your-token",
            probed(resolve(1, vec![]), 2),
            vec!["effect.boost", "filter.controlled-creature"],
        ),
        (
            "overrun-opponents-creature-unchanged",
            probed(resolve(1, vec![]), 9),
            vec!["effect.controller"],
        ),
        (
            "overrun-ends-at-end-of-turn",
            probed(
                scenario(charm_world(), vec![cast(1, vec![]), ResolveAll, EndTurn]),
                0,
            ),
            vec!["effect.duration"],
        ),
        (
            "overrun-takes-no-target",
            resolve(1, vec![3]),
            vec!["target.count"],
        ),
        (
            "tokens-two-citizens",
            resolve(2, vec![]),
            vec!["effect.tokens"],
        ),
        (
            "tokens-take-no-target",
            resolve(2, vec![3]),
            vec!["target.count"],
        ),
        ("no-fourth-mode", resolve(3, vec![]), vec!["spell.modes"]),
        (
            "on-stack-nothing-happens-yet",
            scenario(charm_world(), vec![cast(0, vec![3])]),
            vec!["spell.stack"],
        ),
    ]
}

fn pawpatch_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        with_role(creature("Bird", 2, 1), SpellRole::Flying), // 0
        creature("Bear", 2, 1),                               // 1
        permanent("Charm", vec![CardType::Enchantment], 1),   // 2
        permanent("Relic", vec![CardType::Artifact], 1),      // 3
        with_role(creature("Own Bird", 2, 0), SpellRole::Flying), // 4
        with_role(
            permanent("Flying Relic", vec![CardType::Artifact], 1),
            SpellRole::Flying,
        ), // 5
        permanent("Own Charm", vec![CardType::Enchantment], 0), // 6
        {
            let (mut card, role) = creature("Animated Charm", 2, 1);
            card.card_types = vec![CardType::Enchantment, CardType::Creature];
            (card, role)
        }, // 7
        with_role(creature("Warded", 2, 1), SpellRole::Hexproof), // 8
    ]
}

/// Pawpatch Formation's cases: mode 1 destroys exactly a creature with flying (any
/// controller; a flier that is not a creature, or a creature without flying, is illegal);
/// mode 2 destroys exactly an enchantment (an enchantment creature too); mode 3 draws a card
/// and creates a Food token; modes, target counts, and hexproof are checked on cast.
fn pawpatch_cases() -> Vec<Case> {
    use SpellStep::*;
    let resolve = |mode: usize, targets: Vec<usize>| {
        scenario(pawpatch_world(), vec![cast(mode, targets), ResolveAll])
    };
    vec![
        (
            "destroys-flier",
            resolve(0, vec![0]),
            vec!["spell.modes", "effect.destroy", "target.flying"],
        ),
        (
            "own-flier-legal",
            resolve(0, vec![4]),
            vec!["target.any-controller"],
        ),
        (
            "nonflier-creature-illegal",
            resolve(0, vec![1]),
            vec!["target.flying"],
        ),
        (
            "flying-noncreature-illegal",
            resolve(0, vec![5]),
            vec!["target.creature"],
        ),
        (
            "flier-mode-enchantment-illegal",
            resolve(0, vec![2]),
            vec!["target.filter"],
        ),
        (
            "flier-needs-target",
            resolve(0, vec![]),
            vec!["target.count"],
        ),
        (
            "destroys-enchantment",
            resolve(1, vec![2]),
            vec!["effect.destroy", "target.enchantment"],
        ),
        (
            "destroys-own-enchantment",
            resolve(1, vec![6]),
            vec!["target.any-controller"],
        ),
        (
            "destroys-enchantment-creature",
            resolve(1, vec![7]),
            vec!["target.enchantment"],
        ),
        (
            "enchantment-mode-artifact-illegal",
            resolve(1, vec![3]),
            vec!["target.filter"],
        ),
        (
            "enchantment-mode-creature-illegal",
            resolve(1, vec![1]),
            vec!["target.filter"],
        ),
        (
            "hexproof-illegal",
            resolve(0, vec![8]),
            vec!["target.hexproof"],
        ),
        (
            "draws-and-makes-food",
            resolve(2, vec![]),
            vec!["effect.draw", "effect.food"],
        ),
        (
            "food-mode-takes-no-target",
            resolve(2, vec![2]),
            vec!["target.count"],
        ),
        ("no-fourth-mode", resolve(3, vec![]), vec!["spell.modes"]),
        (
            "target-gone-fizzles",
            scenario(
                pawpatch_world(),
                vec![cast(0, vec![0]), Exile(0), ResolveAll],
            ),
            vec!["target.recheck"],
        ),
        (
            "on-stack-nothing-happens-yet",
            scenario(pawpatch_world(), vec![cast(2, vec![])]),
            vec!["spell.stack"],
        ),
    ]
}

fn crop_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        permanent("Own Land", vec![CardType::Land], 0), // 0
        permanent("Opp Land", vec![CardType::Land], 1), // 1
        creature("Own Bear", 2, 0),                     // 2
        permanent("Own Relic", vec![CardType::Artifact], 0), // 3
        {
            let (mut card, role) = permanent("Own Dryad Arbor", vec![CardType::Land], 0);
            card.card_types = vec![CardType::Land, CardType::Creature];
            card.toughness = 1;
            (card, role)
        }, // 4
        library_card("Library Forest", vec![CardType::Land], 0), // 5
        library_card("Library Plains", vec![CardType::Land], 0), // 6
    ]
}

/// Crop Rotation's cases: casting it requires sacrificing exactly one land its caster
/// controls (a land creature too; another player's land, a creature, an artifact, or no
/// choice at all are illegal); the land goes to the graveyard as the spell is cast; on
/// resolution a land card from the library enters untapped under the caster's control and
/// the library is shuffled; with no land card in the library nothing enters.
fn crop_rotation_cases() -> Vec<Case> {
    use SpellStep::*;
    let sac = |sacrifice: usize| CastSacrificing { copy: 0, sacrifice };
    // Library filler is nonland so the only land card in the library is "Library Forest".
    let scenario = |world, steps| {
        let mut case = scenario(world, steps);
        case.library_type = CardType::Creature;
        case
    };
    let resolved = |sacrifice: usize| scenario(crop_world(), vec![sac(sacrifice), ResolveAll]);
    vec![
        (
            "sacrifice-land-fetches-land",
            resolved(0),
            vec![
                "cost.sacrifice",
                "effect.search",
                "effect.untapped",
                "effect.shuffle",
            ],
        ),
        (
            "sacrificed-as-cast",
            scenario(crop_world(), vec![sac(0)]),
            vec!["cost.sacrifice", "spell.stack"],
        ),
        ("land-creature-legal", resolved(4), vec!["cost.filter"]),
        (
            "opponents-land-illegal",
            resolved(1),
            vec!["cost.controller"],
        ),
        ("creature-illegal", resolved(2), vec!["cost.filter"]),
        ("artifact-illegal", resolved(3), vec!["cost.filter"]),
        (
            "cast-without-sacrifice-illegal",
            scenario(crop_world(), vec![cast(0, vec![]), ResolveAll]),
            vec!["cost.required"],
        ),
        (
            "cast-plain-illegal",
            scenario(crop_world(), vec![CastWithoutChoice(0), ResolveAll]),
            vec!["cost.required"],
        ),
        (
            "no-land-in-library",
            scenario(
                crop_world()
                    .into_iter()
                    .filter(|(card, _)| !card.name.starts_with("Library"))
                    .collect(),
                vec![sac(0), ResolveAll],
            ),
            vec!["effect.fail-to-find"],
        ),
        (
            "declining-search-illegal",
            scenario(crop_world(), vec![sac(0), ResolveDeclineSearch]),
            vec!["effect.search"],
        ),
        (
            "may-fail-to-find",
            scenario(crop_world(), vec![sac(0), ResolveFindNothing]),
            vec!["effect.fail-to-find", "effect.shuffle"],
        ),
        (
            "countered-land-still-sacrificed",
            scenario(crop_world(), vec![sac(0), CounterTop]),
            vec!["cost.sacrifice"],
        ),
        (
            "fetched-land-probed",
            probed(resolved(0), 5),
            vec!["effect.untapped", "effect.controller"],
        ),
    ]
}

fn grave(
    name: &str,
    card_types: Vec<CardType>,
    mana_value: u8,
    owner: usize,
) -> (WorldCard, SpellRole) {
    with_mana_value(
        (
            world_card(name, card_types, owner, WorldZone::Graveyard),
            SpellRole::Plain,
        ),
        mana_value,
    )
}

/// Raise the Past's world: 0 Grave Zero, 1 Grave One, 2 Grave Two (creature cards in A's
/// graveyard, mana value 0-2), 3 Grave Three (mana value 3), 4 Grave Relic (a mana value 1
/// artifact), 5 Grave Construct (a mana value 2 artifact creature), 6 Opp Grave (B's mana
/// value 1 creature card), 7 Grave Land (a land), 8 Grave Scout (mana value 2, "When this
/// enters, draw a card."), 9 Own Bear (A's battlefield), 10 Hand Two (a mana value 2 creature
/// card in A's hand).
fn raise_world() -> Vec<(WorldCard, SpellRole)> {
    let creature_card = vec![CardType::Creature];
    vec![
        grave("Grave Zero", creature_card.clone(), 0, 0),
        grave("Grave One", creature_card.clone(), 1, 0),
        grave("Grave Two", creature_card.clone(), 2, 0),
        grave("Grave Three", creature_card.clone(), 3, 0),
        grave("Grave Relic", vec![CardType::Artifact], 1, 0),
        grave(
            "Grave Construct",
            vec![CardType::Artifact, CardType::Creature],
            2,
            0,
        ),
        grave("Opp Grave", creature_card.clone(), 1, 1),
        grave("Grave Land", vec![CardType::Land], 0, 0),
        with_role(
            grave("Grave Scout", creature_card.clone(), 2, 0),
            SpellRole::EntersDraw,
        ),
        creature("Own Bear", 2, 0),
        {
            let (mut card, role) = in_hand("Hand Two", 0);
            card.mana_value = 2;
            (card, role)
        },
    ]
}

/// Raise the Past's cases: on resolution every creature card with mana value 2 or less in its
/// controller's graveyard (an artifact creature included) enters untapped under their
/// control; mana value 3, noncreature cards, the opponent's graveyard, and cards elsewhere stay
/// put; an enters trigger of a returned card triggers after the spell resolves; a card put
/// into the graveyard while it is on the stack is returned, one exiled first is not.
fn raise_cases() -> Vec<Case> {
    use SpellStep::*;
    let resolved = || scenario(raise_world(), vec![cast(0, vec![]), ResolveAll]);
    let mut cases = vec![
        (
            "returns-small-creatures",
            probed(resolved(), 2),
            vec!["effect.return-all", "filter.mana-value"],
        ),
        (
            "mana-value-zero-returns",
            probed(resolved(), 0),
            vec!["filter.mana-value"],
        ),
        (
            "mana-value-three-stays",
            probed(resolved(), 3),
            vec!["filter.mana-value"],
        ),
        (
            "artifact-stays-artifact-creature-returns",
            probed(resolved(), 5),
            vec!["filter.creature"],
        ),
        (
            "opponent-graveyard-untouched",
            probed(resolved(), 6),
            vec!["effect.controller"],
        ),
        (
            "returned-scout-draws",
            scenario(raise_world(), vec![cast(0, vec![]), ResolveAll]),
            vec!["effect.return-all", "trigger.enters"],
        ),
        (
            "exiled-in-response-stays",
            scenario(raise_world(), vec![cast(0, vec![]), Exile(1), ResolveAll]),
            vec!["effect.on-resolution"],
        ),
        (
            "countered-returns-nothing",
            scenario(raise_world(), vec![cast(0, vec![]), CounterTop]),
            vec!["spell.stack"],
        ),
        (
            "returned-creature-untapped",
            probed(resolved(), 1),
            vec!["effect.untapped"],
        ),
    ];
    cases.extend(targetless_cast_cases(raise_world));
    cases
}

fn grip_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        permanent("Relic", vec![CardType::Artifact], 1), // 0
        permanent("Own Charm", vec![CardType::Enchantment], 0), // 1
        creature("Bear", 2, 1),                          // 2
        permanent("Land", vec![CardType::Land], 1),      // 3
        {
            let (mut card, role) = creature("Construct", 3, 1);
            card.card_types = vec![CardType::Artifact, CardType::Creature];
            (card, role)
        }, // 4
        {
            let (mut card, role) = creature("Aura Bear", 3, 1);
            card.card_types = vec![CardType::Enchantment, CardType::Creature];
            (card, role)
        }, // 5
        with_role(
            permanent("Warded Relic", vec![CardType::Artifact], 1),
            SpellRole::Hexproof,
        ), // 6
        with_role(
            permanent("Green Ward Relic", vec![CardType::Artifact], 1),
            SpellRole::ProtectionFrom(Color::Green),
        ), // 7
        indestructible(permanent("Sturdy Relic", vec![CardType::Artifact], 1)), // 8
        with_role(
            permanent("Mana Rock", vec![CardType::Artifact], 1),
            SpellRole::ManaSource,
        ), // 9
        with_role(
            permanent("Draw Engine", vec![CardType::Artifact], 1),
            SpellRole::DrawEngine,
        ), // 10
        in_hand("Opp Hand Bear", 1),                     // 11
        in_hand("Own Hand Bear", 0),                     // 12
        with_role(
            permanent("Own Mana Rock", vec![CardType::Artifact], 0),
            SpellRole::ManaSource,
        ), // 13
        with_role(
            permanent("Own Draw Engine", vec![CardType::Artifact], 0),
            SpellRole::DrawEngine,
        ), // 14
        with_role(creature("Treasure Token", 1, 1), SpellRole::TreasureToken), // 15
    ]
}

fn grip_cases() -> Vec<Case> {
    use SpellStep::*;
    let resolve = |target: usize| scenario(grip_world(), vec![cast(0, vec![target]), ResolveAll]);
    let two_copies = |steps: Vec<SpellStep>| {
        let mut case = scenario(grip_world(), steps);
        case.copies = 2;
        case
    };
    let second = |target: usize| Cast {
        copy: 1,
        mode: 0,
        targets: vec![target],
    };
    vec![
        (
            "uses-stack",
            scenario(grip_world(), vec![cast(0, vec![0])]),
            vec!["spell.stack", "target.artifact-or-enchantment"],
        ),
        (
            "destroys-opponent-artifact",
            resolve(0),
            vec!["effect.destroy", "filter.artifact"],
        ),
        (
            "destroys-own-enchantment",
            resolve(1),
            vec!["effect.destroy", "filter.enchantment", "target.controller"],
        ),
        (
            "destroys-artifact-creature",
            resolve(4),
            vec!["effect.destroy", "filter.artifact"],
        ),
        (
            "destroys-enchantment-creature",
            resolve(5),
            vec!["effect.destroy", "filter.enchantment"],
        ),
        (
            "indestructible-survives",
            resolve(8),
            vec!["sba.indestructible"],
        ),
        (
            "destroys-artifact-token",
            resolve(15),
            vec!["effect.destroy", "filter.artifact", "filter.token"],
        ),
        (
            "creature-illegal",
            resolve(2),
            vec!["target.artifact-or-enchantment"],
        ),
        (
            "land-illegal",
            resolve(3),
            vec!["target.artifact-or-enchantment"],
        ),
        ("hexproof-illegal", resolve(6), vec!["target.hexproof"]),
        (
            "protection-from-green-illegal",
            resolve(7),
            vec!["target.protection", "spell.color"],
        ),
        (
            "no-target-illegal",
            scenario(grip_world(), vec![cast(0, vec![]), ResolveAll]),
            vec!["target.count"],
        ),
        (
            "two-targets-illegal",
            scenario(grip_world(), vec![cast(0, vec![0, 1]), ResolveAll]),
            vec!["target.count"],
        ),
        (
            "second-mode-illegal",
            scenario(grip_world(), vec![cast(1, vec![0]), ResolveAll]),
            vec!["spell.modes"],
        ),
        (
            "target-left-fizzles",
            scenario(grip_world(), vec![cast(0, vec![0]), Exile(0), ResolveAll]),
            vec!["target.recheck", "spell.fizzle"],
        ),
        (
            "second-copy-cast-illegal",
            two_copies(vec![cast(0, vec![0]), second(1)]),
            vec!["split-second.cast"],
        ),
        (
            "second-copy-after-resolution-legal",
            two_copies(vec![cast(0, vec![0]), ResolveAll, second(1), ResolveAll]),
            vec!["split-second.ends"],
        ),
        (
            "opponent-permanent-spell-illegal",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    CastPermanent {
                        index: 11,
                        player: 1,
                    },
                ],
            ),
            vec!["split-second.cast", "split-second.all-players"],
        ),
        (
            "own-permanent-spell-illegal",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    CastPermanent {
                        index: 12,
                        player: 0,
                    },
                ],
            ),
            vec!["split-second.cast", "split-second.all-players"],
        ),
        (
            "permanent-spell-after-resolution-legal",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    ResolveAll,
                    CastPermanent {
                        index: 11,
                        player: 1,
                    },
                ],
            ),
            vec!["split-second.ends"],
        ),
        (
            "opponent-activation-illegal",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    Activate {
                        index: 10,
                        player: 1,
                    },
                ],
            ),
            vec!["split-second.activate", "split-second.all-players"],
        ),
        (
            "own-activation-illegal",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    Activate {
                        index: 14,
                        player: 0,
                    },
                ],
            ),
            vec!["split-second.activate", "split-second.all-players"],
        ),
        (
            "activation-after-resolution-legal",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    ResolveAll,
                    Activate {
                        index: 10,
                        player: 1,
                    },
                ],
            ),
            vec!["split-second.ends"],
        ),
        (
            "mana-ability-allowed",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    Activate {
                        index: 9,
                        player: 1,
                    },
                    Activate {
                        index: 13,
                        player: 0,
                    },
                ],
            ),
            vec!["split-second.mana-abilities"],
        ),
        (
            "countered-ends-split-second",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    CounterTop,
                    CastPermanent {
                        index: 11,
                        player: 1,
                    },
                ],
            ),
            vec!["split-second.ends"],
        ),
        (
            "fizzled-ends-split-second",
            scenario(
                grip_world(),
                vec![
                    cast(0, vec![0]),
                    Exile(0),
                    ResolveAll,
                    CastPermanent {
                        index: 11,
                        player: 1,
                    },
                ],
            ),
            vec!["split-second.ends", "spell.fizzle"],
        ),
        (
            "x-announced-illegal",
            scenario(
                grip_world(),
                vec![
                    CastX {
                        copy: 0,
                        x: 1,
                        targets: vec![0],
                    },
                    ResolveAll,
                ],
            ),
            vec!["spell.x"],
        ),
    ]
}

/// Commune with Dinosaurs' main world: player 0's library, top first, is Top Bear (6),
/// Raptor (5), Fourth Land (4), Relic (3), Fifth Dino (2), Sixth Land (1), Sixth Dino (0)
/// (the numbers are world indexes), above the shared filler cards; player 1's top card is
/// Opp Dino (7).
fn commune_world() -> Vec<(WorldCard, SpellRole)> {
    let dinosaur =
        |name: &str| with_subtype(library_card(name, vec![CardType::Creature], 0), "Dinosaur");
    vec![
        dinosaur("Sixth Dino"),                                // 0
        library_card("Sixth Land", vec![CardType::Land], 0),   // 1
        dinosaur("Fifth Dino"),                                // 2
        library_card("Relic", vec![CardType::Artifact], 0),    // 3
        library_card("Fourth Land", vec![CardType::Land], 0),  // 4
        dinosaur("Raptor"),                                    // 5
        library_card("Top Bear", vec![CardType::Creature], 0), // 6
        with_subtype(
            library_card("Opp Dino", vec![CardType::Creature], 1),
            "Dinosaur",
        ), // 7
    ]
}

/// A library whose top five cards (6..=2) have no Dinosaur or land card: Bear One (6), Relic
/// (5), Cantrip (4), Bear Two (3), Bear Three (2), then Sixth Land (1) and Deep Land (0).
fn commune_dry_world() -> Vec<(WorldCard, SpellRole)> {
    vec![
        library_card("Deep Land", vec![CardType::Land], 0), // 0
        library_card("Sixth Land", vec![CardType::Land], 0), // 1
        library_card("Bear Three", vec![CardType::Creature], 0), // 2
        library_card("Bear Two", vec![CardType::Creature], 0), // 3
        library_card("Cantrip", vec![CardType::Instant], 0), // 4
        library_card("Relic", vec![CardType::Artifact], 0), // 5
        library_card("Bear One", vec![CardType::Creature], 0), // 6
    ]
}

fn look_pick(pick: Option<usize>, bottom: Vec<usize>) -> SpellStep {
    SpellStep::ResolveLookPick { pick, bottom }
}

fn commune_cases() -> Vec<Case> {
    use SpellStep::*;
    let run = |world: Vec<(WorldCard, SpellRole)>, answer: SpellStep| {
        scenario(world, vec![cast(0, vec![]), answer, ResolveAll])
    };
    let main =
        |pick: Option<usize>, bottom: Vec<usize>| run(commune_world(), look_pick(pick, bottom));
    let dry =
        |pick: Option<usize>, bottom: Vec<usize>| run(commune_dry_world(), look_pick(pick, bottom));
    let short = |answer: SpellStep| {
        let mut case = run(
            vec![
                library_card("Short Land", vec![CardType::Land], 0), // 0
                library_card("Short Bear", vec![CardType::Creature], 0), // 1
                library_card("Short Bear Two", vec![CardType::Creature], 0), // 2
            ],
            answer,
        );
        case.library = 0;
        case
    };
    let mut cases = vec![
        (
            "pick-dinosaur",
            main(Some(5), vec![6, 4, 3, 2]),
            vec![
                "effect.look-top",
                "filter.dinosaur",
                "effect.reveal-to-hand",
                "effect.bottom-any-order",
            ],
        ),
        (
            "pick-land",
            main(Some(4), vec![6, 5, 3, 2]),
            vec!["filter.land", "effect.reveal-to-hand"],
        ),
        (
            "pick-fifth-card",
            main(Some(2), vec![6, 5, 4, 3]),
            vec!["effect.look-top", "filter.dinosaur"],
        ),
        (
            "decline-everything-to-bottom",
            main(None, vec![2, 3, 4, 5, 6]),
            vec!["effect.optional", "effect.bottom-any-order"],
        ),
        (
            "bottom-order-is-chosen",
            main(None, vec![6, 5, 4, 3, 2]),
            vec!["effect.bottom-any-order", "effect.order"],
        ),
        (
            "pick-nondinosaur-creature-illegal",
            main(Some(6), vec![5, 4, 3, 2]),
            vec!["filter.dinosaur"],
        ),
        (
            "pick-artifact-illegal",
            main(Some(3), vec![6, 5, 4, 2]),
            vec!["filter.dinosaur", "filter.land"],
        ),
        (
            "pick-sixth-card-land-illegal",
            main(Some(1), vec![6, 5, 4, 3, 2]),
            vec!["effect.look-top"],
        ),
        (
            "pick-seventh-card-dinosaur-illegal",
            main(Some(0), vec![6, 5, 4, 3, 2]),
            vec!["effect.look-top"],
        ),
        (
            "pick-opponents-library-card-illegal",
            main(Some(7), vec![6, 5, 4, 3, 2]),
            vec!["effect.controller"],
        ),
        (
            "bottom-missing-a-card-illegal",
            main(Some(5), vec![6, 4, 3]),
            vec!["effect.bottom-any-order"],
        ),
        (
            "bottom-duplicate-illegal",
            main(Some(5), vec![6, 4, 3, 3]),
            vec!["effect.bottom-any-order"],
        ),
        (
            "bottom-unlooked-card-illegal",
            main(Some(5), vec![6, 4, 3, 1]),
            vec!["effect.bottom-any-order", "effect.look-top"],
        ),
        (
            "bottom-includes-picked-card-illegal",
            main(Some(5), vec![6, 5, 4, 3, 2]),
            vec!["effect.bottom-any-order"],
        ),
        (
            "decline-leaving-matching-card-out-illegal",
            main(None, vec![6, 4, 3, 2]),
            vec!["effect.optional"],
        ),
        (
            "missing-choice-illegal",
            scenario(commune_world(), vec![cast(0, vec![]), ResolveAll]),
            vec!["effect.optional"],
        ),
        (
            "nothing-matches-decline-bottoms-all",
            dry(None, vec![6, 5, 4, 3, 2]),
            vec!["effect.optional", "filter.dinosaur", "filter.land"],
        ),
        (
            "nothing-matches-pick-illegal",
            dry(Some(6), vec![5, 4, 3, 2]),
            vec!["filter.dinosaur", "filter.land"],
        ),
        (
            "nothing-matches-sixth-land-unreachable",
            dry(Some(1), vec![6, 5, 4, 3, 2]),
            vec!["effect.look-top"],
        ),
        (
            "short-library-looks-at-all",
            short(look_pick(Some(0), vec![2, 1])),
            vec!["effect.look-top", "effect.short-library"],
        ),
        (
            "short-library-bottom-all-three",
            short(look_pick(None, vec![1, 0, 2])),
            vec!["effect.short-library", "effect.bottom-any-order"],
        ),
        (
            "empty-library-resolves-with-nothing",
            {
                let mut case = run(vec![], look_pick(None, vec![]));
                case.library = 0;
                case
            },
            vec!["effect.short-library"],
        ),
    ];
    cases.extend(targetless_cast_cases(commune_world));
    cases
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
        Shape::FinaleOfDevastation => ("finale-of-devastation", finale_cases()),
        Shape::SubterraneanTremors => ("subterranean-tremors", tremors_cases()),
        Shape::KrosanGrip => ("krosan-grip", grip_cases()),
        Shape::HeroicIntervention => ("heroic-intervention", heroic_cases()),
        Shape::Vitalize => ("vitalize", vitalize_cases()),
        Shape::RaiseThePast => ("raise-the-past", raise_cases()),
        Shape::CommuneWithDinosaurs => ("commune-with-dinosaurs", commune_cases()),
        Shape::TokenSpell => ("token-spell", token_spell_cases()),
        Shape::XTokenSpell => ("x-token-spell", x_token_spell_cases(card)),
        Shape::ExileRemoval => ("exile-removal", exile_removal_cases()),
        Shape::CabarettiCharm => ("cabaretti-charm", charm_cases()),
        Shape::PawpatchFormation => ("pawpatch-formation", pawpatch_cases()),
        Shape::CropRotation => ("crop-rotation", crop_rotation_cases()),
    };
    if matches!(shape, Shape::BeastWithin | Shape::ChaosWarp) {
        cases.extend(single_target_cases());
    }
    if matches!(
        shape,
        Shape::FinaleOfDevastation | Shape::SubterraneanTremors | Shape::XTokenSpell
    ) {
        cases.extend(x_announcement_cases());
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
        SpellRole::Plain | SpellRole::Hexproof | SpellRole::Token | SpellRole::TreasureToken => {}
        SpellRole::ManaSource => definition.abilities.push(Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            }],
        }),
        SpellRole::DrawEngine => definition.abilities.push(Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::DrawCards { amount: 1 }],
        }),
        SpellRole::Flying => definition
            .abilities
            .push(static_keyword_ability(Keyword::Flying)),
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

/// Swords to Plowshares' and Path to Exile's cases. The same scripts run for both cards; each
/// resolution answers Path's search (Swords never asks, so `ResolveControllerSearch` reaches
/// a plain resolution, and Path's `ResolveAll` stops with `MissingSearchChoice`). World: 0
/// Bear (2/2, player 1), 1 Own Bear (2/2, player 0), 2 Wall (0/4, player 1), 3 Relic (an
/// artifact, player 1), 4 Forest (basic, player 1's library), 5 Grove (a nonbasic Forest,
/// player 1's library), 6 Own Forest (basic, player 0's library), 7 Hexproof Bear, 8 a
/// protection-from-white Bear, 9 a token Soldier (1/1, player 1).
fn exile_removal_cases() -> Vec<Case> {
    use SpellStep::*;
    let world = || {
        let mut wall = creature("Wall", 4, 1);
        wall.0.power = 0;
        let mut forest = library_card("Forest", vec![CardType::Land], 1);
        forest.0.basic = true;
        forest.0.subtypes = vec![Subtype::Forest];
        let mut grove = library_card("Grove", vec![CardType::Land], 1);
        grove.0.subtypes = vec![Subtype::Forest];
        let mut own_forest = library_card("Own Forest", vec![CardType::Land], 0);
        own_forest.0.basic = true;
        own_forest.0.subtypes = vec![Subtype::Forest];
        vec![
            creature("Bear", 2, 1),
            creature("Own Bear", 2, 0),
            wall,
            permanent("Relic", vec![CardType::Artifact], 1),
            forest,
            grove,
            own_forest,
            with_role(creature("Warded", 2, 1), SpellRole::Hexproof),
            with_role(
                creature("White Ward", 2, 1),
                SpellRole::ProtectionFrom(Color::White),
            ),
            with_role(creature("Soldier", 1, 1), SpellRole::Token),
        ]
    };
    let search = |card: Option<usize>| ResolveControllerSearch { search: true, card };
    let decline = ResolveControllerSearch {
        search: false,
        card: None,
    };
    vec![
        (
            "exiles-opponent-creature",
            scenario(world(), vec![cast(0, vec![0]), search(Some(4))]),
            vec![
                "effect.exile",
                "effect.life",
                "effect.search",
                "player.controller",
            ],
        ),
        (
            "exiles-own-creature",
            scenario(world(), vec![cast(0, vec![1]), search(Some(6))]),
            vec![
                "effect.exile",
                "effect.life",
                "effect.search",
                "player.controller",
            ],
        ),
        (
            "declines-search",
            scenario(world(), vec![cast(0, vec![0]), decline.clone()]),
            vec!["effect.search", "search.optional"],
        ),
        (
            "finds-nothing",
            scenario(world(), vec![cast(0, vec![0]), search(None)]),
            vec!["effect.search"],
        ),
        (
            "nonbasic-not-findable",
            scenario(world(), vec![cast(0, vec![0]), search(Some(5))]),
            vec!["search.basic"],
        ),
        (
            "other-library-not-findable",
            scenario(world(), vec![cast(0, vec![0]), search(Some(6))]),
            vec!["search.library-owner"],
        ),
        (
            "zero-power",
            scenario(world(), vec![cast(0, vec![2]), decline.clone()]),
            vec!["effect.life"],
        ),
        (
            "token-exiled",
            scenario(world(), vec![cast(0, vec![9]), decline.clone()]),
            vec!["effect.exile", "effect.life"],
        ),
        (
            "unresolved-search-fails",
            scenario(world(), vec![cast(0, vec![0]), ResolveAll]),
            vec!["effect.search"],
        ),
        (
            "target-left-fizzles",
            scenario(world(), vec![cast(0, vec![0]), Exile(0), search(Some(4))]),
            vec!["target.recheck", "spell.fizzle"],
        ),
        (
            "noncreature-illegal",
            scenario(world(), vec![cast(0, vec![3])]),
            vec!["target.creature"],
        ),
        (
            "no-target-illegal",
            scenario(world(), vec![cast(0, vec![])]),
            vec!["target.count"],
        ),
        (
            "two-targets-illegal",
            scenario(world(), vec![cast(0, vec![0, 1])]),
            vec!["target.count"],
        ),
        (
            "opponent-hexproof-illegal",
            scenario(world(), vec![cast(0, vec![7])]),
            vec!["target.hexproof"],
        ),
        (
            "protection-from-white",
            scenario(world(), vec![cast(0, vec![8])]),
            vec!["target.protection", "spell.color"],
        ),
        (
            "second-mode-illegal",
            scenario(world(), vec![cast(1, vec![0])]),
            vec!["spell.modes"],
        ),
    ]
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
        let id = if matches!(role, SpellRole::Token | SpellRole::TreasureToken) {
            let token = if *role == SpellRole::Token {
                soldier()
            } else {
                TokenDefinition::treasure()
            };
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
            SpellStep::CastSacrificing { copy, sacrifice } => {
                let sacrifice = state.legacy_object_id(world[*sacrifice])?;
                state
                    .cast_spell_sacrificing(
                        copies[*copy],
                        0,
                        ModeChoice {
                            mode: 0,
                            targets: vec![],
                        },
                        sacrifice,
                    )
                    .err()
            }
            SpellStep::CastX { copy, x, targets } => {
                let targets = targets
                    .iter()
                    .map(|index| state.legacy_object_id(world[*index]))
                    .collect::<Result<Vec<_>, _>>()?;
                state
                    .cast_spell_with_x(copies[*copy], 0, ModeChoice { mode: 0, targets }, Some(*x))
                    .err()
            }
            SpellStep::ResolveSearch {
                search_library,
                library,
                graveyard,
            } => state
                .resolve_top_with_library_or_graveyard_choice(LibraryOrGraveyardChoice {
                    search_library: *search_library,
                    library_card: library.map(|index| world[index]),
                    graveyard_card: graveyard.map(|index| world[index]),
                })
                .err(),
            SpellStep::ResolveLookPick { pick, bottom } => state
                .resolve_top_with_look_pick_choice(LookPickChoice {
                    pick: pick.map(|index| world[index]),
                    bottom_order: bottom.iter().map(|index| world[*index]).collect(),
                })
                .err(),
            SpellStep::TargetAs { player, index } => {
                let id = state.legacy_object_id(world[*index])?;
                state
                    .validate_targets(&[crate::ir::any_permanent_target()], *player, &[id])
                    .err()
            }
            SpellStep::Sba => state.creature_state_based_actions().err(),
            SpellStep::CastPermanent { index, player } => {
                state.cast_permanent(world[*index], *player).err()
            }
            SpellStep::Activate { index, player } => {
                let (entry, role) = &case.world[*index];
                let definition = spell_definition(entry, *role);
                let id = state.legacy_object_id(world[*index])?;
                state
                    .activate(&definition, 0, *player, id, &[], &[], None)
                    .err()
            }
            SpellStep::CounterTop => state.counter_top().err(),
            SpellStep::EndTurn => {
                state.end_turn();
                None
            }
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
            SpellStep::ResolveControllerSearch { search, card } => state
                .resolve_top_with_target_controller_search(
                    crate::engine::TargetControllerSearchChoice {
                        search: *search,
                        card: card.map(|index| world[index]),
                    },
                )
                .err(),
            SpellStep::ResolveDeclineSearch => state
                .resolve_top_with_search_choice(None, LibrarySearchChoice::Decline)
                .err(),
            SpellStep::ResolveFindNothing => state
                .resolve_top_with_search_choice(None, LibrarySearchChoice::Select(vec![]))
                .err(),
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

    fn finale() -> CardDefinition {
        crate::generated::finale_of_devastation::definition().clone()
    }

    fn tremors() -> CardDefinition {
        crate::generated::subterranean_tremors::definition().clone()
    }

    fn heroic() -> CardDefinition {
        crate::generated::heroic_intervention::definition().clone()
    }

    fn grip() -> CardDefinition {
        crate::generated::krosan_grip::definition().clone()
    }

    fn commune() -> CardDefinition {
        crate::generated::commune_with_dinosaurs::definition().clone()
    }

    #[test]
    fn crop_rotation_sacrifices_a_land_and_fetches_one() {
        let card = crate::generated::crop_rotation::definition().clone();
        assert!(crate::ir::is_crop_rotation_card(&card));
        assert_eq!(card.validate(), Ok(()));
        let scenarios = generate_scenarios(&card);
        let (state, error, probed) = play(&card, &scenarios, "fetched-land-probed");
        assert_eq!(error, None);
        assert!(on_battlefield(&state, "Own Land").is_empty());
        assert_eq!(on_battlefield(&state, "Library Forest"), vec![0]);
        assert!(on_battlefield(&state, "Library Plains").is_empty());
        assert!(probed.is_some());
        let (state, error, _) = play(&card, &scenarios, "may-fail-to-find");
        assert_eq!(error, None);
        assert!(on_battlefield(&state, "Own Land").is_empty());
        assert!(on_battlefield(&state, "Library Forest").is_empty());
        let (_, error, _) = play(&card, &scenarios, "declining-search-illegal");
        assert!(error.is_some());
        let (state, error, _) = play(&card, &scenarios, "sacrificed-as-cast");
        assert_eq!(error, None);
        assert!(on_battlefield(&state, "Own Land").is_empty());
        assert_eq!(state.stack.len(), 1);
        let (state, error, _) = play(&card, &scenarios, "land-creature-legal");
        assert_eq!(error, None);
        assert!(on_battlefield(&state, "Own Dryad Arbor").is_empty());
        for illegal in [
            "opponents-land-illegal",
            "creature-illegal",
            "artifact-illegal",
            "cast-without-sacrifice-illegal",
            "cast-plain-illegal",
        ] {
            let (state, error, _) = play(&card, &scenarios, illegal);
            assert!(error.is_some(), "{illegal}");
            assert!(state.stack.is_empty(), "{illegal}");
        }
        let (state, error, _) = play(&card, &scenarios, "countered-land-still-sacrificed");
        assert_eq!(error, None);
        assert!(on_battlefield(&state, "Own Land").is_empty());
        for mutation in mana_permanent_mutations(&card) {
            let suite = if mutation.requires_behavioral_kill {
                &scenarios[1..]
            } else {
                &scenarios[..]
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "{} survived",
                mutation.description
            );
        }
    }

    fn pawpatch() -> CardDefinition {
        crate::generated::pawpatch_formation::definition().clone()
    }

    #[test]
    fn pawpatch_formation_modes_resolve_as_printed() {
        let card = pawpatch();
        assert!(crate::ir::is_pawpatch_formation_card(&card));
        let scenarios = generate_scenarios(&card);
        for (id, gone) in [
            ("destroys-flier", "Bird"),
            ("own-flier-legal", "Own Bird"),
            ("destroys-enchantment", "Charm"),
            ("destroys-own-enchantment", "Own Charm"),
            ("destroys-enchantment-creature", "Animated Charm"),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert!(on_battlefield(&state, gone).is_empty(), "{id}");
        }
        for illegal in [
            "nonflier-creature-illegal",
            "flying-noncreature-illegal",
            "flier-mode-enchantment-illegal",
            "flier-needs-target",
            "enchantment-mode-artifact-illegal",
            "enchantment-mode-creature-illegal",
            "hexproof-illegal",
            "food-mode-takes-no-target",
            "no-fourth-mode",
        ] {
            assert!(play(&card, &scenarios, illegal).1.is_some(), "{illegal}");
        }
        let (state, error, _) = play(&card, &scenarios, "draws-and-makes-food");
        assert_eq!(error, None);
        assert_eq!(on_battlefield(&state, "Food Token"), vec![0]);
        for mutation in mana_permanent_mutations(&card) {
            let suite = if mutation.requires_behavioral_kill {
                &scenarios[1..]
            } else {
                &scenarios[..]
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "{} survived",
                mutation.description
            );
        }
    }

    fn charm() -> CardDefinition {
        crate::generated::cabaretti_charm::definition().clone()
    }

    #[test]
    fn cabaretti_charm_modes_resolve_as_printed() {
        let card = charm();
        assert!(crate::ir::is_cabaretti_charm_card(&card));
        let scenarios = generate_scenarios(&card);
        // Three creatures (two cards and a token) deal 3: Three dies, Four survives.
        let (state, error, _) = play(
            &card,
            &scenarios,
            "damage-equals-your-creatures-kills-three",
        );
        assert_eq!(error, None);
        assert!(on_battlefield(&state, "Three").is_empty());
        let (_, error, probed) = play(&card, &scenarios, "damage-four-toughness-survives");
        assert_eq!(error, None);
        assert_eq!(probed.map(|value| value.toughness), Some(4));
        // Giving away a creature before resolution leaves 2 damage: Three survives.
        let (state, error, _) = play(&card, &scenarios, "damage-counted-on-resolution");
        assert_eq!(error, None);
        assert_eq!(on_battlefield(&state, "Three"), vec![1]);
        for illegal in [
            "damage-artifact-illegal",
            "damage-land-illegal",
            "damage-hexproof-illegal",
            "damage-protection-from-green-illegal",
            "damage-needs-target",
            "overrun-takes-no-target",
            "tokens-take-no-target",
            "no-fourth-mode",
        ] {
            assert!(play(&card, &scenarios, illegal).1.is_some(), "{illegal}");
        }
        let (_, error, probed) = play(&card, &scenarios, "overrun-boosts-your-creature");
        assert_eq!(error, None);
        let probed = probed.expect("probed");
        assert_eq!(
            (probed.power, probed.toughness, probed.trample),
            (3, 3, true)
        );
        let (_, _, probed) = play(&card, &scenarios, "overrun-boosts-your-token");
        let probed = probed.expect("probed");
        assert_eq!(
            (probed.power, probed.toughness, probed.trample),
            (2, 2, true)
        );
        let (_, _, probed) = play(&card, &scenarios, "overrun-opponents-creature-unchanged");
        let probed = probed.expect("probed");
        assert_eq!(
            (probed.power, probed.toughness, probed.trample),
            (2, 2, false)
        );
        let (_, _, probed) = play(&card, &scenarios, "overrun-ends-at-end-of-turn");
        let probed = probed.expect("probed");
        assert_eq!(
            (probed.power, probed.toughness, probed.trample),
            (2, 2, false)
        );
        let (state, error, _) = play(&card, &scenarios, "tokens-two-citizens");
        assert_eq!(error, None);
        assert_eq!(on_battlefield(&state, "Citizen Token"), vec![0, 0]);
        for mutation in mana_permanent_mutations(&card) {
            let suite = if mutation.requires_behavioral_kill {
                &scenarios[1..]
            } else {
                &scenarios[..]
            };
            assert!(
                !verify_scenarios(&mutation.card, suite).is_empty(),
                "{} survived",
                mutation.description
            );
        }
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
    fn swords_and_path_exile_a_creature_with_their_riders() {
        let swords = crate::generated::swords_to_plowshares::definition().clone();
        let path = crate::generated::path_to_exile::definition().clone();
        for card in [&swords, &path] {
            card.validate().unwrap();
            assert_eq!(shape(card), Some(Some(Shape::ExileRemoval)));
        }
        let p = game::PlayerId::new;
        let tapped = |state: &GameState, name: &str| {
            let (card, _) = state
                .definitions
                .iter()
                .find(|(_, definition)| definition.name == name)
                .unwrap();
            state.game.object(*card).unwrap().tapped
        };
        // Swords: exile, the controller gains life equal to power; never searches.
        let scenarios = generate_scenarios(&swords);
        for (id, gone, gainer, gain) in [
            ("exiles-opponent-creature", "Bear", 1, 2),
            ("exiles-own-creature", "Own Bear", 0, 2),
            ("zero-power", "Wall", 1, 0),
        ] {
            let (state, error, _) = play(&swords, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert_eq!(zone_of_named(&state, gone), Some(game::Zone::Exile), "{id}");
            assert_eq!(state.players[gainer].life, 40 + gain, "{id}");
            assert_eq!(state.players[1 - gainer].life, 40, "{id}");
            assert!(on_battlefield(&state, "Forest").is_empty(), "{id}");
            assert_eq!(
                zone_of_named(&state, "Swords to Plowshares"),
                Some(game::Zone::Graveyard(p(0))),
                "{id}"
            );
        }
        let (state, error, _) = play(&swords, &scenarios, "token-exiled");
        assert_eq!(error, None);
        assert_eq!(state.players[1].life, 41);
        assert!(on_battlefield(&state, "Soldier").is_empty());
        // Path: exile, the controller may fetch a basic land tapped; no life.
        let scenarios = generate_scenarios(&path);
        let (state, error, _) = play(&path, &scenarios, "exiles-opponent-creature");
        assert_eq!(error, None);
        assert_eq!(zone_of_named(&state, "Bear"), Some(game::Zone::Exile));
        assert_eq!(on_battlefield(&state, "Forest"), vec![1]);
        assert!(tapped(&state, "Forest"));
        assert_eq!((state.players[0].life, state.players[1].life), (40, 40));
        let (state, error, _) = play(&path, &scenarios, "exiles-own-creature");
        assert_eq!(error, None);
        assert_eq!(on_battlefield(&state, "Own Forest"), vec![0]);
        assert!(tapped(&state, "Own Forest"));
        for id in [
            "declines-search",
            "finds-nothing",
            "zero-power",
            "token-exiled",
        ] {
            let (state, error, _) = play(&path, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert!(on_battlefield(&state, "Forest").is_empty(), "{id}");
        }
        for id in ["nonbasic-not-findable", "other-library-not-findable"] {
            let (_, error, _) = play(&path, &scenarios, id);
            assert_eq!(error, Some(EngineError::IllegalSelection), "{id}");
        }
        let (_, error, _) = play(&path, &scenarios, "unresolved-search-fails");
        assert_eq!(error, Some(EngineError::MissingSearchChoice));
        // Shared: target legality on cast and on resolution.
        for (card, scenarios) in [(&swords, generate_scenarios(&swords)), (&path, scenarios)] {
            let (state, error, _) = play(card, &scenarios, "target-left-fizzles");
            assert_eq!(error, None);
            assert!(on_battlefield(&state, "Forest").is_empty());
            assert_eq!(state.players[1].life, 40);
            for id in [
                "noncreature-illegal",
                "no-target-illegal",
                "two-targets-illegal",
                "opponent-hexproof-illegal",
                "protection-from-white",
                "second-mode-illegal",
            ] {
                assert!(play(card, &scenarios, id).1.is_some(), "{id}");
            }
        }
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

    /// Names of player `player`'s library cards, top first.
    fn library_names(state: &GameState, player: u32) -> Vec<String> {
        state
            .game
            .cards_in(game::Zone::Library(game::PlayerId::new(player)))
            .iter()
            .rev()
            .map(|card| state.definitions[card].name.clone())
            .collect()
    }

    fn hand_names(state: &GameState, player: u32) -> Vec<String> {
        state
            .game
            .cards_in(game::Zone::Hand(game::PlayerId::new(player)))
            .iter()
            .map(|card| state.definitions[card].name.clone())
            .collect()
    }

    #[test]
    fn family_recognizes_the_utility_shapes() {
        assert_eq!(shape(&heroic()), Some(Some(Shape::HeroicIntervention)));
        assert_eq!(shape(&grip()), Some(Some(Shape::KrosanGrip)));
        assert_eq!(shape(&commune()), Some(Some(Shape::CommuneWithDinosaurs)));
        let mut sorcery = heroic();
        sorcery.card_types = vec![CardType::Sorcery];
        assert_eq!(shape(&sorcery), None);
        let mut instant = commune();
        instant.card_types = vec![CardType::Instant];
        assert_eq!(shape(&instant), None);
        let mut no_split_second = grip();
        no_split_second.abilities.remove(0);
        assert_eq!(shape(&no_split_second), None);
        assert_eq!(generate_scenarios(&no_split_second).len(), 1);
        let mut extra = grip();
        let spell = extra.abilities[1].clone();
        extra.abilities.push(spell);
        assert_eq!(generate_scenarios(&extra).len(), 1);
    }

    #[test]
    fn heroic_intervention_grants_hexproof_and_indestructible_to_controlled_permanents() {
        let card = heroic();
        let scenarios = generate_scenarios(&card);
        for (id, name) in [
            ("own-creature-gains-both", "Own Bear"),
            ("own-land-gains-both", "Own Land"),
            ("own-artifact-gains-both", "Own Relic"),
            ("own-token-gains-both", "Soldier Token"),
        ] {
            let (state, error, probed) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            let probed = probed.expect(name);
            assert!(probed.hexproof && probed.indestructible, "{id}");
            assert_eq!(
                zone_of_named(&state, "Heroic Intervention"),
                Some(game::Zone::Graveyard(game::PlayerId::new(0))),
                "{id}"
            );
            assert!(
                state
                    .events
                    .iter()
                    .filter(|event| matches!(event, Event::KeywordGranted(..)))
                    .count()
                    >= 6,
                "{id}: every controlled permanent got both keywords"
            );
        }
        let (_, _, probed) = play(&card, &scenarios, "opponent-permanent-unaffected");
        let probed = probed.expect("Opp Bear");
        assert!(!probed.hexproof && !probed.indestructible);
        let (_, _, probed) = play(&card, &scenarios, "permanent-controlled-later-unaffected");
        let probed = probed.expect("stolen bear");
        assert!(!probed.hexproof && !probed.indestructible);
        let (_, _, probed) = play(&card, &scenarios, "grant-ends-at-cleanup");
        let probed = probed.expect("Own Bear");
        assert!(!probed.hexproof && !probed.indestructible);
        // Opponent targeting: hexproof only after resolution, only against opponents, only
        // until cleanup.
        for (id, expected) in [
            (
                "opponent-cannot-target-after",
                Some(EngineError::IllegalSelection),
            ),
            ("opponent-can-target-while-on-stack", None),
            ("opponent-can-target-own-opponent-permanent-after", None),
            ("controller-can-still-target-own", None),
            ("targetable-again-after-cleanup", None),
        ] {
            let (_, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, expected, "{id}");
        }
        // Lethal damage is survived only with the spell.
        let (state, error, probed) = play(&card, &scenarios, "lethal-damage-survives");
        assert_eq!(error, None);
        assert!(probed.is_some());
        assert_eq!(on_battlefield(&state, "Own Bear"), vec![0]);
        assert_eq!(damage_on(&state, "Own Bear"), Some(2));
        let (state, _, probed) = play(&card, &scenarios, "lethal-damage-without-the-spell-dies");
        assert!(probed.is_none());
        assert!(on_battlefield(&state, "Own Bear").is_empty());
        let (state, _, _) = play(&card, &scenarios, "uses-stack");
        assert_eq!(state.stack.len(), 1);
        assert!(!state.split_second_on_stack());
        for (id, expected) in [
            ("target-illegal", EngineError::WrongSelectionCount),
            ("second-mode-illegal", EngineError::IllegalSelection),
            ("x-announced-illegal", EngineError::UnexpectedXChoice),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
            assert!(state.stack.is_empty(), "{id}");
            assert_eq!(state.players[0].hand_cards, 1, "{id}");
        }
        let (state, error, _) = play(&card, &scenarios, "cast-without-choice");
        assert_eq!(error, None);
        assert!(state.stack.is_empty());
    }

    #[test]
    fn krosan_grip_destroys_artifacts_and_enchantments_with_split_second() {
        let card = grip();
        let scenarios = generate_scenarios(&card);
        for (id, gone) in [
            ("destroys-opponent-artifact", "Relic"),
            ("destroys-own-enchantment", "Own Charm"),
            ("destroys-artifact-creature", "Construct"),
            ("destroys-enchantment-creature", "Aura Bear"),
            ("destroys-artifact-token", "Treasure Token"),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert!(on_battlefield(&state, gone).is_empty(), "{id}");
            assert_eq!(
                zone_of_named(&state, "Krosan Grip"),
                Some(game::Zone::Graveyard(game::PlayerId::new(0))),
                "{id}"
            );
        }
        let (state, error, _) = play(&card, &scenarios, "indestructible-survives");
        assert_eq!(error, None);
        assert_eq!(on_battlefield(&state, "Sturdy Relic"), vec![1]);
        let (state, error, _) = play(&card, &scenarios, "target-left-fizzles");
        assert_eq!(error, None);
        assert!(state.events.contains(&Event::AbilityFizzled));
        for (id, expected) in [
            ("creature-illegal", EngineError::IllegalSelection),
            ("land-illegal", EngineError::IllegalSelection),
            ("hexproof-illegal", EngineError::IllegalSelection),
            (
                "protection-from-green-illegal",
                EngineError::IllegalSelection,
            ),
            ("no-target-illegal", EngineError::MissingTarget),
            ("two-targets-illegal", EngineError::WrongSelectionCount),
            ("second-mode-illegal", EngineError::IllegalSelection),
            ("x-announced-illegal", EngineError::UnexpectedXChoice),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
            assert!(state.stack.is_empty(), "{id}");
            assert!(!state.split_second_on_stack(), "{id}");
            assert_eq!(state.players[0].hand_cards, 2, "{id}: nothing was cast");
        }
        // Split second: while the spell is on the stack nobody can cast spells or activate
        // abilities that aren't mana abilities; the restriction ends with the spell.
        let (state, _, _) = play(&card, &scenarios, "uses-stack");
        assert!(state.split_second_on_stack());
        for id in [
            "second-copy-cast-illegal",
            "opponent-permanent-spell-illegal",
            "own-permanent-spell-illegal",
            "opponent-activation-illegal",
            "own-activation-illegal",
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(EngineError::SplitSecond), "{id}");
            assert_eq!(
                state.stack.len(),
                1,
                "{id}: only Krosan Grip is on the stack"
            );
            assert!(state.split_second_on_stack(), "{id}");
        }
        for (id, stack) in [
            ("second-copy-after-resolution-legal", 0),
            ("permanent-spell-after-resolution-legal", 1),
            ("activation-after-resolution-legal", 1),
            ("countered-ends-split-second", 1),
            ("fizzled-ends-split-second", 1),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert_eq!(state.stack.len(), stack, "{id}");
            assert!(!state.split_second_on_stack(), "{id}");
        }
        let (state, _, _) = play(&card, &scenarios, "second-copy-after-resolution-legal");
        assert!(on_battlefield(&state, "Relic").is_empty());
        assert!(on_battlefield(&state, "Own Charm").is_empty());
        let (state, error, _) = play(&card, &scenarios, "mana-ability-allowed");
        assert_eq!(error, None);
        assert_eq!(state.stack.len(), 1);
        assert_eq!(
            state
                .events
                .iter()
                .filter(|event| matches!(event, Event::ManaAdded(..)))
                .count(),
            2
        );
    }

    #[test]
    fn commune_looks_at_five_picks_a_dinosaur_or_land_and_bottoms_the_rest() {
        let card = commune();
        let scenarios = generate_scenarios(&card);
        let tops = |state: &GameState| library_names(state, 0);
        // Pick a Dinosaur: it leaves the library for the hand, the other four go to the
        // bottom with the last chosen bottommost, below the two unlooked cards.
        let (state, error, _) = play(&card, &scenarios, "pick-dinosaur");
        assert_eq!(error, None);
        assert_eq!(hand_names(&state, 0), vec!["Raptor"]);
        assert_eq!(
            tops(&state),
            [
                "Sixth Land",
                "Sixth Dino",
                "Library 0-2",
                "Library 0-1",
                "Library 0-0",
                "Top Bear",
                "Fourth Land",
                "Relic",
                "Fifth Dino",
            ]
        );
        assert_eq!(
            zone_of_named(&state, "Commune with Dinosaurs"),
            Some(game::Zone::Graveyard(game::PlayerId::new(0)))
        );
        let (state, _, _) = play(&card, &scenarios, "pick-land");
        assert_eq!(hand_names(&state, 0), vec!["Fourth Land"]);
        let (state, _, _) = play(&card, &scenarios, "pick-fifth-card");
        assert_eq!(hand_names(&state, 0), vec!["Fifth Dino"]);
        let (state, error, _) = play(&card, &scenarios, "decline-everything-to-bottom");
        assert_eq!(error, None);
        assert!(hand_names(&state, 0).is_empty());
        let declined = tops(&state);
        assert_eq!(declined[..2], ["Sixth Land", "Sixth Dino"]);
        assert_eq!(
            declined[5..],
            ["Fifth Dino", "Relic", "Fourth Land", "Raptor", "Top Bear"]
        );
        let (state, _, _) = play(&card, &scenarios, "bottom-order-is-chosen");
        assert_eq!(
            tops(&state)[5..],
            ["Top Bear", "Raptor", "Fourth Land", "Relic", "Fifth Dino"]
        );
        // Illegal answers change nothing: the spell stays on the stack.
        for id in [
            "pick-nondinosaur-creature-illegal",
            "pick-artifact-illegal",
            "pick-sixth-card-land-illegal",
            "pick-seventh-card-dinosaur-illegal",
            "pick-opponents-library-card-illegal",
            "bottom-missing-a-card-illegal",
            "bottom-duplicate-illegal",
            "bottom-unlooked-card-illegal",
            "bottom-includes-picked-card-illegal",
            "decline-leaving-matching-card-out-illegal",
            "nothing-matches-pick-illegal",
            "nothing-matches-sixth-land-unreachable",
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(EngineError::IllegalSelection), "{id}");
            assert_eq!(state.stack.len(), 1, "{id}");
            assert!(hand_names(&state, 0).is_empty(), "{id}");
            assert!(
                !state
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::TopCardsLookedAt(..))),
                "{id}"
            );
        }
        let (state, error, _) = play(&card, &scenarios, "missing-choice-illegal");
        assert_eq!(error, Some(EngineError::MissingLookChoice));
        assert_eq!(state.stack.len(), 1);
        let (state, error, _) = play(&card, &scenarios, "nothing-matches-decline-bottoms-all");
        assert_eq!(error, None);
        assert!(hand_names(&state, 0).is_empty());
        assert_eq!(tops(&state)[..2], ["Sixth Land", "Deep Land"]);
        // Fewer than five cards: look at all of them.
        let (state, error, _) = play(&card, &scenarios, "short-library-looks-at-all");
        assert_eq!(error, None);
        assert_eq!(hand_names(&state, 0), vec!["Short Land"]);
        assert_eq!(tops(&state), ["Short Bear Two", "Short Bear"]);
        let (state, _, _) = play(&card, &scenarios, "short-library-bottom-all-three");
        assert_eq!(tops(&state), ["Short Bear", "Short Land", "Short Bear Two"]);
        let (state, error, _) = play(&card, &scenarios, "empty-library-resolves-with-nothing");
        assert_eq!(error, None);
        assert!(tops(&state).is_empty());
        // The opponent's library is never touched.
        let (state, _, _) = play(&card, &scenarios, "pick-dinosaur");
        assert_eq!(library_names(&state, 1)[0], "Opp Dino");
        let (state, _, _) = play(&card, &scenarios, "uses-stack");
        assert_eq!(state.stack.len(), 1);
        for (id, expected) in [
            ("target-illegal", EngineError::WrongSelectionCount),
            ("second-mode-illegal", EngineError::IllegalSelection),
            ("x-announced-illegal", EngineError::UnexpectedXChoice),
        ] {
            let (_, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
        }
    }

    #[test]
    fn scenarios_verify_and_kill_every_mutation() {
        for card in [
            beast_within(),
            abrade(),
            chaos_warp(),
            finale(),
            tremors(),
            heroic(),
            grip(),
            commune(),
            crate::generated::swords_to_plowshares::definition().clone(),
            crate::generated::path_to_exile::definition().clone(),
        ] {
            let scenarios = generate_scenarios(&card);
            assert!(scenarios.len() > 15, "{}: {}", card.name, scenarios.len());
            let failures = verify_scenarios(&card, &scenarios);
            assert!(failures.is_empty(), "{}: {failures:?}", card.name);
            let mutations = mana_permanent_mutations(&card);
            assert!(mutations.len() >= 8, "{}: {}", card.name, mutations.len());
            if crate::ir::is_x_spell(&card.abilities[0]) {
                assert!(mutations.len() >= 12, "{}: {}", card.name, mutations.len());
            }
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

    fn damage_on(state: &GameState, name: &str) -> Option<u32> {
        state
            .definitions
            .iter()
            .find(|(card, definition)| {
                definition.name == name && state.game.zone_of(**card) == Ok(game::Zone::Battlefield)
            })
            .map(|(card, _)| state.game.object(*card).unwrap().marked_damage)
    }

    #[test]
    fn family_recognizes_the_x_shapes() {
        assert_eq!(shape(&finale()), Some(Some(Shape::FinaleOfDevastation)));
        assert_eq!(shape(&tremors()), Some(Some(Shape::SubterraneanTremors)));
        let mut instant = finale();
        instant.card_types = vec![CardType::Instant];
        assert_eq!(shape(&instant), None);
        let mut no_x = tremors();
        no_x.mana_cost.retain(|symbol| *symbol != ManaSymbol::X);
        assert_eq!(shape(&no_x), None);
        let mut two_x = tremors();
        two_x.mana_cost.insert(0, ManaSymbol::X);
        assert_eq!(shape(&two_x), None);
        assert_eq!(generate_scenarios(&two_x).len(), 1);
    }

    #[test]
    fn finale_searches_by_x_and_pumps_at_ten() {
        let card = finale();
        let scenarios = generate_scenarios(&card);
        let zero = game::PlayerId::new(0);
        for (id, fetched) in [
            ("x0-fetches-zero-mana-value", "Lib Zero"),
            ("x3-fetches-three-drop-unpumped", "Lib Three"),
            ("graveyard-after-failed-library-search", "Grave Two"),
            ("graveyard-without-library-search", "Grave Two"),
            ("x10-ten-drop-own-creature-pumped", "Lib Ten"),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            assert_eq!(on_battlefield(&state, fetched), vec![0], "{id}");
            assert_eq!(
                zone_of_named(&state, "Finale of Devastation"),
                Some(game::Zone::Graveyard(zero)),
                "{id}"
            );
            assert!(state.events.contains(&Event::CardsPutOntoBattlefield(vec![
                state
                    .definitions
                    .iter()
                    .find(|(_, definition)| definition.name == fetched)
                    .map(|(card, _)| *card)
                    .unwrap()
            ])));
        }
        let shuffled =
            |state: &GameState| state.events.contains(&Event::LibrarySearchedAndShuffled(0));
        let (state, _, _) = play(&card, &scenarios, "graveyard-after-failed-library-search");
        assert!(shuffled(&state));
        let (state, _, _) = play(&card, &scenarios, "graveyard-without-library-search");
        assert!(!shuffled(&state));
        let (state, error, _) = play(&card, &scenarios, "find-nothing-still-shuffles");
        assert_eq!(error, None);
        assert!(shuffled(&state));
        let (state, error, _) = play(&card, &scenarios, "decline-both-searches");
        assert_eq!(error, None);
        assert!(!shuffled(&state));
        let (_, _, probed) = play(&card, &scenarios, "x3-fetches-three-drop-unpumped");
        let probed = probed.expect("fetched creature");
        assert_eq!(
            (probed.power, probed.toughness, probed.haste),
            (2, 2, false)
        );
        let (_, _, probed) = play(&card, &scenarios, "x9-no-pump-no-haste");
        let probed = probed.expect("own creature");
        assert_eq!((probed.power, probed.haste), (2, false));
        for (id, power) in [
            ("x10-fetched-creature-pumped-with-haste", 12),
            ("x10-ten-drop-own-creature-pumped", 12),
            ("x12-pumps-by-x", 14),
        ] {
            let (_, error, probed) = play(&card, &scenarios, id);
            assert_eq!(error, None, "{id}");
            let probed = probed.expect("probed creature");
            assert_eq!(
                (probed.power, probed.toughness, probed.haste),
                (power, power, true),
                "{id}"
            );
        }
        let (_, _, probed) = play(&card, &scenarios, "x10-token-pumped");
        let probed = probed.expect("Soldier token");
        assert_eq!(
            (probed.power, probed.toughness, probed.haste),
            (11, 11, true)
        );
        let (_, _, probed) = play(&card, &scenarios, "x10-opponent-creature-unaffected");
        let probed = probed.expect("opponent creature");
        assert_eq!((probed.power, probed.haste), (2, false));
        let (_, _, probed) = play(&card, &scenarios, "x10-pump-ends-at-cleanup");
        let probed = probed.expect("own creature");
        assert_eq!((probed.power, probed.haste), (2, false));
        let (state, error, _) = play(&card, &scenarios, "fetched-creature-enters-and-triggers");
        assert_eq!(error, None);
        assert!(state.events.contains(&Event::CardDrawn(0)));
        for (id, expected) in [
            ("x0-one-drop-illegal", EngineError::IllegalSelection),
            ("x2-three-drop-illegal", EngineError::IllegalSelection),
            (
                "noncreature-library-card-illegal",
                EngineError::IllegalSelection,
            ),
            (
                "noncreature-graveyard-card-illegal",
                EngineError::IllegalSelection,
            ),
            ("graveyard-four-drop-illegal", EngineError::IllegalSelection),
            ("opponent-graveyard-illegal", EngineError::IllegalSelection),
            (
                "library-card-without-search-illegal",
                EngineError::IllegalSelection,
            ),
            ("both-zones-illegal", EngineError::IllegalSelection),
            ("x9-ten-drop-illegal", EngineError::IllegalSelection),
            (
                "missing-search-choice-illegal",
                EngineError::MissingSearchChoice,
            ),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
            assert_eq!(
                state.stack.len(),
                1,
                "{id}: failed resolution changes nothing"
            );
        }
        let (state, _, _) = play(&card, &scenarios, "uses-stack");
        assert_eq!(state.stack.len(), 1);
        assert_eq!(state.stack[0].x_value, Some(3));
        for (id, expected) in [
            ("no-x-announced-illegal", EngineError::MissingXChoice),
            ("cast-without-choice-illegal", EngineError::MissingXChoice),
            ("target-illegal", EngineError::WrongSelectionCount),
        ] {
            let (state, error, _) = play(&card, &scenarios, id);
            assert_eq!(error, Some(expected), "{id}");
            assert!(state.stack.is_empty(), "{id}");
            assert_eq!(state.players[0].hand_cards, 1, "{id}");
        }
    }

    #[test]
    fn tremors_damages_nonflyers_and_scales_with_x() {
        let card = tremors();
        let scenarios = generate_scenarios(&card);
        let (state, error, _) = play(&card, &scenarios, "x0-deals-no-damage");
        assert_eq!(error, None);
        assert!(
            !state
                .events
                .iter()
                .any(|event| matches!(event, Event::DamageDealt(..)))
        );
        assert_eq!(on_battlefield(&state, "Soldier Token"), vec![0]);
        let (state, _, _) = play(&card, &scenarios, "x1-kills-token-only");
        assert!(on_battlefield(&state, "Soldier Token").is_empty());
        assert_eq!(damage_on(&state, "Bear"), Some(1));
        let (state, error, probed) = play(&card, &scenarios, "x2-kills-nonflyers-flyer-survives");
        assert_eq!(error, None);
        assert!(probed.expect("Drake").flying);
        for gone in ["Bear", "Own Bear"] {
            assert!(on_battlefield(&state, gone).is_empty(), "{gone}");
        }
        assert_eq!(damage_on(&state, "Drake"), Some(0));
        assert_eq!(damage_on(&state, "Red Ward"), Some(0));
        assert_eq!(damage_on(&state, "Giant"), Some(2));
        assert_eq!(damage_on(&state, "Sturdy"), Some(2));
        assert_eq!(damage_on(&state, "Construct"), Some(2));
        let (state, _, _) = play(&card, &scenarios, "x3-artifacts-survive");
        assert!(on_battlefield(&state, "Giant").is_empty());
        assert!(on_battlefield(&state, "Construct").is_empty());
        assert_eq!(on_battlefield(&state, "Relic"), vec![1]);
        assert_eq!(on_battlefield(&state, "Own Relic"), vec![0]);
        let (state, _, _) = play(&card, &scenarios, "x4-destroys-all-artifacts");
        for gone in ["Relic", "Own Relic", "Construct"] {
            assert!(on_battlefield(&state, gone).is_empty(), "{gone}");
        }
        assert_eq!(on_battlefield(&state, "Sturdy Relic"), vec![1]);
        assert_eq!(on_battlefield(&state, "Charm"), vec![1]);
        assert!(on_battlefield(&state, "Lizard Token").is_empty());
        let (state, _, _) = play(&card, &scenarios, "x7-no-lizard");
        assert!(on_battlefield(&state, "Lizard Token").is_empty());
        let (state, error, _) = play(&card, &scenarios, "x8-lizard-created-undamaged");
        assert_eq!(error, None);
        assert_eq!(on_battlefield(&state, "Lizard Token"), vec![0]);
        assert_eq!(damage_on(&state, "Lizard Token"), Some(0));
        let lizard = state
            .token_definitions
            .values()
            .find(|token| token.name == "Lizard Token")
            .cloned()
            .unwrap();
        assert_eq!(
            lizard,
            crate::ir::TokenDefinition::subterranean_tremors_lizard()
        );
        let (state, _, _) = play(&card, &scenarios, "x9-big-flyer-untouched");
        assert_eq!(damage_on(&state, "Big Drake"), Some(0));
        let (state, _, _) = play(&card, &scenarios, "damage-adds-to-marked-damage");
        assert!(on_battlefield(&state, "Giant").is_empty());
        let (state, error, probed) = play(
            &card,
            &scenarios,
            "x4-indestructible-artifact-creature-survives",
        );
        assert_eq!(error, None);
        assert!(probed.expect("survives").indestructible);
        assert_eq!(damage_on(&state, "Sturdy Construct"), Some(4));
        let (state, _, _) = play(&card, &scenarios, "x8-lizard-for-caster-with-three-players");
        assert_eq!(on_battlefield(&state, "Lizard Token"), vec![0]);
        assert!(on_battlefield(&state, "Far Bear").is_empty());
        let (state, _, _) = play(&card, &scenarios, "third-player-creature-damaged");
        assert!(on_battlefield(&state, "Far Bear").is_empty());
        assert_eq!(
            zone_of_named(&state, "Subterranean Tremors"),
            Some(game::Zone::Graveyard(game::PlayerId::new(0)))
        );
    }
}
