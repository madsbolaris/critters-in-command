//! Executed scenarios for the costed-activation family and token creation:
//!
//! - `{mana}, {T}, <additional cost>: <effect>` activated abilities whose additional cost is
//!   discarding a card, paying life, or sacrificing a permanent of one type, and whose single
//!   effect is gaining life, creating a creature token, returning target artifact card from
//!   your graveyard to your hand, or drawing cards (Trading Post's four abilities, Hammer of
//!   Purphoros's Golem);
//! - for cards whose static ability grants haste to creatures you control (Hammer of
//!   Purphoros), the haste interaction: creatures (tokens included) attack and pay `{T}` costs
//!   the turn they come under your control, only while the source grants it.
//!
//! Every scenario runs in a registered world (the card under test is registered first, so it
//! is the snapshot's source) through the engine's real paths: `activate` validates the
//! selection and targets, pays every cost (mana, tap, discard, life, sacrifice), and puts the
//! ability on the stack; resolution creates real token objects, moves real cards, and draws
//! from the real library. The whole shared game (zones, objects, life, mana, events, and every
//! token's definition) is snapshotted, plus the probed permanent's characteristics and attack
//! legality, so every cost component, the token's characteristics, summoning sickness, haste,
//! the target filter, and the effect amounts are all killed by executed behavior.
//!
//! Unsupported shapes fail closed: `generate` returns `None`, and `generate_scenarios` then
//! emits only the definition scenario, which the importer rejects.

use super::activated::{world_card, world_definition};
use super::*;
use crate::ir::{AffectedPlayer, ControllerPredicate, Zone as IrZone};

/// A battlefield, hand, graveyard, or library object a step refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostedPick {
    /// `CostedScenario::world[i]`.
    World(usize),
    /// The `i`-th token created during the script (in creation order).
    Token(usize),
    /// The card under test.
    Source,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostedStep {
    /// Add this mana to player 0's pool.
    Fund(Vec<ColoredMana>),
    /// Player 0 activates the card's ability at `ability`, selecting `selected` for the
    /// additional cost (discard or sacrifice) and `targets` as targets.
    Activate {
        ability: usize,
        selected: Vec<CostedPick>,
        targets: Vec<CostedPick>,
    },
    /// Resolve the whole stack.
    ResolveAll,
    /// Move the object to its owner's graveyard.
    Remove(CostedPick),
    /// Exile the object.
    Exile(CostedPick),
    /// Untap the card under test (as if a new turn's untap step began).
    UntapSource,
    /// The card under test loses all abilities.
    RemoveSourceAbilities,
    /// Set player 0's life total.
    SetLife(i32),
    /// Player 0 can't pay life.
    ProhibitLifePayment,
    /// The object can't be sacrificed.
    ProhibitSacrifice(CostedPick),
    /// Put world card `i` from its owner's hand onto the battlefield (not cast).
    Put(usize),
    /// Player 0 activates world card `i`'s first ability (a mana creature's `{T}: Add {G}`).
    ActivateWorldMana(usize),
    /// End this many turns.
    PassTurns(usize),
}

#[derive(Clone, Debug)]
pub struct CostedCard {
    pub card: WorldCard,
    /// A creature with `{T}: Add {G}`, to show haste lets it pay `{T}` the turn it enters.
    pub mana_creature: bool,
}

#[derive(Clone, Debug)]
pub struct CostedScenario {
    pub players: usize,
    pub active: usize,
    pub source_tapped: bool,
    /// The card under test entered this turn (summoning sick).
    pub source_sick: bool,
    pub world: Vec<CostedCard>,
    pub steps: Vec<CostedStep>,
    /// Whose characteristics and attack legality are recorded after the script.
    pub probe: Option<CostedPick>,
}

/// The parts of an `{mana}, {T}, <extra>: <effect>` ability.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Extra {
    Discard,
    PayLife(u8),
    Sacrifice(CardType),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    GainLife,
    Token(crate::ir::TokenDefinition),
    Return,
    Draw,
}

#[derive(Clone, Debug)]
struct Shape {
    mana: Vec<ManaSymbol>,
    extra: Extra,
    outcome: Outcome,
}

/// Every cost part of an ability (a single cost, or a composite's parts).
fn cost_parts(cost: &Cost) -> Vec<&Cost> {
    match cost {
        Cost::Composite(costs) => costs.iter().collect(),
        cost => vec![cost],
    }
}

/// True if the ability belongs to this family in any shape: an activated ability that creates
/// a token or whose cost discards, pays life, or sacrifices another permanent (library
/// searches, the fetchland family, are excluded).
pub(super) fn is_costed_family(ability: &Ability) -> bool {
    // Halo Fountain's untap-cost abilities are scripted here too (`halo_cases`).
    crate::ir::is_halo_fountain_part(ability)
        // Mystic Forge's pay-life exile belongs to `portal_key_forge`.
        || ability.kind == AbilityKind::Activated
        && !super::portal_key_forge::owns_ability(ability)
        && !ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::SearchLibraryPut { .. }))
        && (ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::CreateToken { .. }))
            || cost_parts(&ability.cost).iter().any(|cost| {
                matches!(
                    cost,
                    Cost::Discard { .. } | Cost::PayLife(_) | Cost::SacrificeTarget { .. }
                )
            }))
}

fn shape(ability: &Ability) -> Option<Shape> {
    if ability.kind != AbilityKind::Activated
        || ability.trigger.is_some()
        || ability.activation_condition.is_some()
    {
        return None;
    }
    let extra = crate::ir::costed_activation_extra(&ability.cost)?;
    let Cost::Composite(costs) = &ability.cost else {
        return None;
    };
    let Cost::Mana(mana) = &costs[0] else {
        return None;
    };
    let extra = match extra {
        Cost::Discard { .. } => Extra::Discard,
        Cost::PayLife(amount) => Extra::PayLife(*amount),
        Cost::SacrificeTarget { filter } => Extra::Sacrifice(filter.card_types[0]),
        _ => return None,
    };
    let outcome = match (ability.effects.as_slice(), ability.targets.as_slice()) {
        (
            [
                Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount,
                },
            ],
            [],
        ) if *amount > 0 => Outcome::GainLife,
        ([Effect::CreateToken { token, amount: 1 }], []) if token.validate().is_ok() => {
            Outcome::Token(token.clone())
        }
        ([Effect::DrawCards { amount }], []) if *amount > 0 => Outcome::Draw,
        ([Effect::ReturnFromGraveyardToHandTarget], [spec])
            if spec.zones == [IrZone::Graveyard]
                && spec.minimum == 1
                && spec.maximum == 1
                && spec.filter.owner == Some(ControllerPredicate::You)
                && spec.filter.controller.is_none()
                && spec.filter.card_types == [CardType::Artifact]
                && spec.filter.subtypes.is_empty()
                && spec.filter.excluded_card_types.is_empty()
                && spec.filter.excluded_subtypes.is_empty()
                && spec.filter.token.is_none()
                && spec.filter.basic.is_none()
                && spec.filter.minimum_mana_value.is_none()
                && spec.filter.maximum_mana_value.is_none() =>
        {
            Outcome::Return
        }
        _ => return None,
    };
    Some(Shape {
        mana: mana.clone(),
        extra,
        outcome,
    })
}

/// Whether the card has "creatures you control have haste" (a static grant).
fn grants_haste(card: &CardDefinition) -> Option<usize> {
    card.abilities.iter().position(|ability| {
        ability.kind == AbilityKind::Static
            && matches!(
                ability.effects.as_slice(),
                [Effect::GrantKeywordToCreatures {
                    keyword: Keyword::Haste,
                    controller: ControllerPredicate::You,
                }]
            )
    })
}

// World layout shared by every case (indexes into `CostedScenario::world`).
const OWN_SACRIFICE: usize = 0;
const OWN_OTHER: usize = 1;
const OPPONENT_SACRIFICE: usize = 2;
const HAND_LAND: usize = 3;
const HAND_CREATURE: usize = 4;
const OPPONENT_HAND: usize = 5;
const GRAVEYARD_ARTIFACT: usize = 6;
const GRAVEYARD_CREATURE: usize = 7;
const OPPONENT_GRAVEYARD_ARTIFACT: usize = 8;
const LIBRARY: [usize; 3] = [9, 10, 11];
const MANA_CREATURE: usize = 12;
const HAND_ATTACKER: usize = 13;
const OWN_SPARE_SACRIFICE: usize = 14;
const OPPONENT_HAND_CREATURE: usize = 15;

fn plain(card: WorldCard) -> CostedCard {
    CostedCard {
        card,
        mana_creature: false,
    }
}

/// The world: two permanents of the sacrifice type you control, one of another type, an
/// opponent's permanent of the sacrifice type, two cards in your hand and two in an
/// opponent's (a land and a creature), artifact and creature cards in your graveyard and an
/// artifact card in an opponent's, three library cards, and two creature cards in your hand
/// (one with a `{T}` mana ability).
fn world(sacrifice_type: CardType) -> Vec<CostedCard> {
    use WorldZone::*;
    let other_type = if sacrifice_type == CardType::Land {
        CardType::Enchantment
    } else {
        CardType::Land
    };
    let mut cards = vec![
        plain(world_card(
            "Own fodder",
            vec![sacrifice_type],
            0,
            Battlefield,
        )),
        plain(world_card("Own other", vec![other_type], 0, Battlefield)),
        plain(world_card(
            "Opponent fodder",
            vec![sacrifice_type],
            1,
            Battlefield,
        )),
        plain(world_card("Hand land", vec![CardType::Land], 0, Hand)),
        plain(world_card(
            "Hand creature",
            vec![CardType::Creature],
            0,
            Hand,
        )),
        plain(world_card(
            "Opponent hand card",
            vec![CardType::Land],
            1,
            Hand,
        )),
        plain(world_card(
            "Graveyard artifact",
            vec![CardType::Artifact],
            0,
            Graveyard,
        )),
        plain(world_card(
            "Graveyard creature",
            vec![CardType::Creature],
            0,
            Graveyard,
        )),
        plain(world_card(
            "Opponent graveyard artifact",
            vec![CardType::Artifact],
            1,
            Graveyard,
        )),
    ];
    for index in 0..3 {
        cards.push(plain(world_card(
            &format!("Library {index}"),
            vec![CardType::Enchantment],
            0,
            Library,
        )));
    }
    let mut mana = world_card("Mana creature", vec![CardType::Creature], 0, Hand);
    mana.power = 1;
    mana.toughness = 1;
    cards.push(CostedCard {
        card: mana,
        mana_creature: true,
    });
    cards.push(plain(world_card(
        "Hand attacker",
        vec![CardType::Creature],
        0,
        Hand,
    )));
    cards.push(plain(world_card(
        "Own spare fodder",
        vec![sacrifice_type],
        0,
        Battlefield,
    )));
    cards.push(plain(world_card(
        "Opponent hand creature",
        vec![CardType::Creature],
        1,
        Hand,
    )));
    cards
}

/// The ability's mana cost as pool mana: generic as colorless, colored as itself.
fn exact_mana(mana: &[ManaSymbol]) -> Vec<ColoredMana> {
    let mut pool = Vec::new();
    for symbol in mana {
        match symbol {
            ManaSymbol::Generic(amount) => {
                pool.extend(std::iter::repeat_n(
                    ColoredMana::Colorless,
                    usize::from(*amount),
                ));
            }
            symbol => pool.push(ColoredMana::try_from(*symbol).expect("non-generic symbol")),
        }
    }
    pool
}

/// One mana short: a generic (colorless) mana removed if any, else the last colored one.
fn short_mana(mana: &[ManaSymbol]) -> Vec<ColoredMana> {
    let mut pool = exact_mana(mana);
    if let Some(index) = pool.iter().position(|mana| *mana == ColoredMana::Colorless) {
        pool.remove(index);
    } else {
        pool.pop();
    }
    pool
}

type Case = (String, CostedScenario, Vec<&'static str>);

fn base(sacrifice_type: CardType, steps: Vec<CostedStep>) -> CostedScenario {
    CostedScenario {
        players: 2,
        active: 0,
        source_tapped: false,
        source_sick: false,
        world: world(sacrifice_type),
        steps,
        probe: None,
    }
}

fn push(cases: &mut Vec<Case>, id: &str, case: CostedScenario, nodes: &[&'static str]) {
    cases.push((id.to_owned(), case, nodes.to_vec()));
}

/// The sacrifice type the world is built around (a creature if the cost sacrifices nothing).
fn sacrifice_type(shape: &Shape) -> CardType {
    match shape.extra {
        Extra::Sacrifice(kind) => kind,
        _ => CardType::Creature,
    }
}

/// The default cost selection and targets for a valid activation.
fn default_picks(shape: &Shape) -> (Vec<CostedPick>, Vec<CostedPick>) {
    let selected = match shape.extra {
        Extra::Discard => vec![CostedPick::World(HAND_LAND)],
        Extra::Sacrifice(_) => vec![CostedPick::World(OWN_SACRIFICE)],
        Extra::PayLife(_) => vec![],
    };
    let targets = match shape.outcome {
        Outcome::Return => vec![CostedPick::World(GRAVEYARD_ARTIFACT)],
        _ => vec![],
    };
    (selected, targets)
}

fn activate(index: usize, selected: Vec<CostedPick>, targets: Vec<CostedPick>) -> CostedStep {
    CostedStep::Activate {
        ability: index,
        selected,
        targets,
    }
}

fn cases(card: &CardDefinition, index: usize, shape: &Shape) -> Vec<Case> {
    use CostedPick::*;
    use CostedStep::*;
    let kind = sacrifice_type(shape);
    let (selected, targets) = default_picks(shape);
    let fund = Fund(exact_mana(&shape.mana));
    let go = || activate(index, selected.clone(), targets.clone());
    // A second activation selects different cost objects (the first ones are gone).
    let second_selected = match shape.extra {
        Extra::Discard => vec![HAND_CREATURE],
        Extra::Sacrifice(_) => vec![OWN_SPARE_SACRIFICE],
        Extra::PayLife(_) => vec![],
    }
    .into_iter()
    .map(World)
    .collect::<Vec<_>>();
    let again = || activate(index, second_selected.clone(), targets.clone());
    let run = |steps: Vec<CostedStep>| base(kind, steps);
    let valid_steps = vec![fund.clone(), go(), ResolveAll];
    let mut cases = Vec::new();
    let effect_node = match shape.outcome {
        Outcome::GainLife => "effect.gain-life",
        Outcome::Token(_) => "effect.create-token",
        Outcome::Return => "effect.return-to-hand",
        Outcome::Draw => "effect.draw",
    };
    let extra_node = match shape.extra {
        Extra::Discard => "cost.discard",
        Extra::PayLife(_) => "cost.pay-life",
        Extra::Sacrifice(_) => "cost.sacrifice",
    };
    let mut valid = run(valid_steps.clone());
    if matches!(shape.outcome, Outcome::Token(_)) {
        valid.probe = Some(Token(0));
    }
    push(
        &mut cases,
        "valid",
        valid.clone(),
        &["cost.mana", "cost.tap", extra_node, effect_node],
    );
    push(
        &mut cases,
        "on-stack",
        run(vec![fund.clone(), go()]),
        &["timing.stack", "cost.paid-on-activation"],
    );
    push(
        &mut cases,
        "short-mana",
        run(vec![Fund(short_mana(&shape.mana)), go(), ResolveAll]),
        &["cost.mana"],
    );
    let mut extra = exact_mana(&shape.mana);
    extra.push(ColoredMana::Colorless);
    push(
        &mut cases,
        "extra-mana",
        run(vec![Fund(extra), go(), ResolveAll]),
        &["cost.mana"],
    );
    if shape
        .mana
        .iter()
        .any(|symbol| !matches!(symbol, ManaSymbol::Generic(_)))
    {
        let wrong = exact_mana(&shape.mana)
            .into_iter()
            .map(|mana| match mana {
                ColoredMana::Colorless => ColoredMana::Colorless,
                ColoredMana::Green => ColoredMana::Red,
                _ => ColoredMana::Green,
            })
            .collect();
        push(
            &mut cases,
            "wrong-color-mana",
            run(vec![Fund(wrong), go(), ResolveAll]),
            &["cost.mana-color"],
        );
    }
    let mut tapped = valid.clone();
    tapped.source_tapped = true;
    push(&mut cases, "source-tapped", tapped, &["cost.tap"]);
    let mut sick = valid.clone();
    sick.source_sick = true;
    push(
        &mut cases,
        "source-entered-this-turn",
        sick,
        &["cost.tap", "source.noncreature"],
    );
    push(
        &mut cases,
        "abilities-removed",
        run(vec![RemoveSourceAbilities, fund.clone(), go(), ResolveAll]),
        &["ability.removed"],
    );
    push(
        &mut cases,
        "source-left",
        run(vec![Exile(Source), fund.clone(), go(), ResolveAll]),
        &["duration.source"],
    );
    let mut opponent_turn = valid.clone();
    opponent_turn.active = 1;
    push(
        &mut cases,
        "opponent-turn",
        opponent_turn,
        &["timing.instant-speed"],
    );
    push(
        &mut cases,
        "twice-same-turn",
        run(vec![
            fund.clone(),
            go(),
            ResolveAll,
            fund.clone(),
            again(),
            ResolveAll,
        ]),
        &["cost.tap"],
    );
    // Additional-cost cases.
    match shape.extra {
        Extra::Discard => {
            for (suffix, picks) in [
                ("discard-creature-card", vec![World(HAND_CREATURE)]),
                ("discard-opponent-card", vec![World(OPPONENT_HAND)]),
                ("discard-battlefield-card", vec![World(OWN_OTHER)]),
                ("discard-graveyard-card", vec![World(GRAVEYARD_CREATURE)]),
                (
                    "discard-two-cards",
                    vec![World(HAND_LAND), World(HAND_CREATURE)],
                ),
                ("discard-nothing", vec![]),
            ] {
                push(
                    &mut cases,
                    suffix,
                    run(vec![
                        fund.clone(),
                        activate(index, picks, targets.clone()),
                        ResolveAll,
                    ]),
                    &["cost.discard", "cost.discard-count"],
                );
            }
            push(
                &mut cases,
                "empty-hand",
                run(vec![
                    Remove(World(HAND_LAND)),
                    Remove(World(HAND_CREATURE)),
                    Remove(World(MANA_CREATURE)),
                    Remove(World(HAND_ATTACKER)),
                    fund.clone(),
                    activate(index, vec![], targets.clone()),
                    ResolveAll,
                ]),
                &["cost.discard"],
            );
        }
        Extra::PayLife(amount) => {
            let amount = i32::from(amount);
            push(
                &mut cases,
                "life-exactly-cost",
                run(vec![SetLife(amount), fund.clone(), go(), ResolveAll]),
                &["cost.pay-life"],
            );
            push(
                &mut cases,
                "life-below-cost",
                run(vec![SetLife(amount - 1), fund.clone(), go(), ResolveAll]),
                &["cost.pay-life"],
            );
            push(
                &mut cases,
                "life-one-above-cost",
                run(vec![SetLife(amount + 1), fund.clone(), go(), ResolveAll]),
                &["cost.pay-life"],
            );
            push(
                &mut cases,
                "life-payment-prohibited",
                run(vec![ProhibitLifePayment, fund.clone(), go(), ResolveAll]),
                &["cost.pay-life"],
            );
            push(
                &mut cases,
                "with-unneeded-selection",
                run(vec![
                    fund.clone(),
                    activate(index, vec![World(OWN_SACRIFICE)], targets.clone()),
                    ResolveAll,
                ]),
                &["cost.selection"],
            );
        }
        Extra::Sacrifice(_) => {
            for (suffix, picks) in [
                ("sacrifice-other-type", vec![World(OWN_OTHER)]),
                (
                    "sacrifice-opponent-permanent",
                    vec![World(OPPONENT_SACRIFICE)],
                ),
                ("sacrifice-graveyard-card", vec![World(GRAVEYARD_CREATURE)]),
                (
                    "sacrifice-two-permanents",
                    vec![World(OWN_SACRIFICE), World(OWN_OTHER)],
                ),
                ("sacrifice-nothing", vec![]),
                ("sacrifice-itself", vec![Source]),
            ] {
                push(
                    &mut cases,
                    suffix,
                    run(vec![
                        fund.clone(),
                        activate(index, picks, targets.clone()),
                        ResolveAll,
                    ]),
                    &["cost.sacrifice", "cost.sacrifice-filter"],
                );
            }
            push(
                &mut cases,
                "sacrifice-prohibited",
                run(vec![
                    ProhibitSacrifice(World(OWN_SACRIFICE)),
                    fund.clone(),
                    go(),
                    ResolveAll,
                ]),
                &["cost.sacrifice"],
            );
            let mut tapped_fodder = run(valid_steps.clone());
            tapped_fodder.world[OWN_SACRIFICE].card.tapped = true;
            push(
                &mut cases,
                "sacrifice-tapped-permanent",
                tapped_fodder,
                &["cost.sacrifice-filter"],
            );
            push(
                &mut cases,
                "no-permanent-to-sacrifice",
                run(vec![
                    Remove(World(OWN_SACRIFICE)),
                    fund.clone(),
                    activate(index, vec![], targets.clone()),
                    ResolveAll,
                ]),
                &["cost.sacrifice"],
            );
            // Sacrifice a token this card created (a creature token for a creature sacrifice).
            for (token_index, other) in card.abilities.iter().enumerate() {
                let Some(Shape {
                    mana,
                    extra: token_extra,
                    outcome: Outcome::Token(token),
                }) = shape_of(other)
                else {
                    continue;
                };
                if !token.card_types.contains(&kind) || token_index == index {
                    continue;
                }
                let (token_selected, _) = default_picks(&Shape {
                    mana: mana.clone(),
                    extra: token_extra,
                    outcome: Outcome::Token(token),
                });
                let mut pool = exact_mana(&mana);
                pool.extend(exact_mana(&shape.mana));
                push(
                    &mut cases,
                    "sacrifice-created-token",
                    run(vec![
                        Fund(pool),
                        activate(token_index, token_selected, vec![]),
                        ResolveAll,
                        UntapSource,
                        activate(index, vec![Token(0)], targets.clone()),
                        ResolveAll,
                    ]),
                    &["cost.sacrifice", "token.ceases-to-exist"],
                );
            }
        }
    }
    // Effect cases.
    match &shape.outcome {
        Outcome::GainLife | Outcome::Draw => {
            let mut late = run(vec![fund.clone(), go(), ResolveAll]);
            late.active = 1;
            push(
                &mut cases,
                "resolves-for-controller-on-opponent-turn",
                late,
                &["effect.player"],
            );
            if shape.outcome == Outcome::Draw {
                push(
                    &mut cases,
                    "empty-library",
                    run(vec![
                        Remove(World(LIBRARY[0])),
                        Remove(World(LIBRARY[1])),
                        Remove(World(LIBRARY[2])),
                        fund.clone(),
                        go(),
                        ResolveAll,
                    ]),
                    &["effect.draw"],
                );
            }
        }
        Outcome::Return => {
            for (suffix, picks) in [
                ("target-creature-card", vec![World(GRAVEYARD_CREATURE)]),
                (
                    "target-opponent-graveyard-artifact",
                    vec![World(OPPONENT_GRAVEYARD_ARTIFACT)],
                ),
                ("target-battlefield-permanent", vec![World(OWN_OTHER)]),
                ("no-target", vec![]),
                (
                    "two-targets",
                    vec![World(GRAVEYARD_ARTIFACT), World(GRAVEYARD_CREATURE)],
                ),
            ] {
                push(
                    &mut cases,
                    suffix,
                    run(vec![
                        fund.clone(),
                        activate(index, selected.clone(), picks),
                        ResolveAll,
                    ]),
                    &["target.filter", "target.count", "target.zone"],
                );
            }
            push(
                &mut cases,
                "target-leaves-before-resolution",
                run(vec![
                    fund.clone(),
                    go(),
                    Exile(World(GRAVEYARD_ARTIFACT)),
                    ResolveAll,
                ]),
                &["target.resolution-recheck"],
            );
            push(
                &mut cases,
                "no-artifact-in-graveyard",
                run(vec![
                    Exile(World(GRAVEYARD_ARTIFACT)),
                    fund.clone(),
                    activate(index, selected.clone(), vec![]),
                    ResolveAll,
                ]),
                &["target.required"],
            );
        }
        Outcome::Token(_) => {
            let probed = |steps: Vec<CostedStep>, probe: CostedPick, active: usize| {
                let mut case = run(steps);
                case.probe = Some(probe);
                case.active = active;
                case
            };
            push(
                &mut cases,
                "token-on-opponent-turn",
                probed(valid_steps.clone(), Token(0), 1),
                &["token.controller", "token.summoning-sick"],
            );
            push(
                &mut cases,
                "two-activations-two-tokens",
                probed(
                    vec![
                        fund.clone(),
                        go(),
                        ResolveAll,
                        UntapSource,
                        fund.clone(),
                        again(),
                        ResolveAll,
                    ],
                    Token(1),
                    0,
                ),
                &["effect.token-count"],
            );
            let mut leaves = valid_steps.clone();
            leaves.push(Remove(Token(0)));
            push(
                &mut cases,
                "token-dies-ceases-to-exist",
                run(leaves),
                &["token.ceases-to-exist"],
            );
            let mut exiled = valid_steps.clone();
            exiled.push(Exile(Token(0)));
            push(
                &mut cases,
                "token-exiled-ceases-to-exist",
                run(exiled),
                &["token.ceases-to-exist"],
            );
            let mut next_turn = valid_steps.clone();
            next_turn.push(PassTurns(2));
            push(
                &mut cases,
                "token-attacks-next-turn",
                probed(next_turn, Token(0), 0),
                &["token.summoning-sick"],
            );
            let mut source_gone = valid_steps.clone();
            source_gone.push(Exile(Source));
            push(
                &mut cases,
                "token-stays-after-source-leaves",
                probed(source_gone, Token(0), 0),
                &["token.independent", "grant.duration"],
            );
            let mut stripped = valid_steps.clone();
            stripped.push(RemoveSourceAbilities);
            push(
                &mut cases,
                "token-after-source-loses-abilities",
                probed(stripped, Token(0), 0),
                &["grant.duration"],
            );
            push(
                &mut cases,
                "token-tapped-cannot-attack",
                probed(
                    vec![fund.clone(), go(), ResolveAll, PassTurns(2)],
                    Token(0),
                    1,
                ),
                &["token.controller"],
            );
        }
    }
    cases
}

fn shape_of(ability: &Ability) -> Option<Shape> {
    is_costed_family(ability).then(|| shape(ability)).flatten()
}

/// Haste cases for a "creatures you control have haste" static: a creature that just came
/// under your control can attack and pay `{T}`, but only while the source grants haste.
fn haste_cases() -> Vec<Case> {
    use CostedPick::*;
    use CostedStep::*;
    let mut cases = Vec::new();
    let probed = |steps: Vec<CostedStep>, probe: CostedPick, active: usize| {
        let mut case = base(CardType::Creature, steps);
        case.probe = Some(probe);
        case.active = active;
        case
    };
    push(
        &mut cases,
        "entering-creature-can-attack",
        probed(vec![Put(HAND_ATTACKER)], World(HAND_ATTACKER), 0),
        &["grant.haste", "combat.attack"],
    );
    push(
        &mut cases,
        "entering-creature-without-source-cannot-attack",
        probed(
            vec![Exile(Source), Put(HAND_ATTACKER)],
            World(HAND_ATTACKER),
            0,
        ),
        &["grant.duration", "combat.attack"],
    );
    push(
        &mut cases,
        "entering-creature-source-abilities-removed",
        probed(
            vec![RemoveSourceAbilities, Put(HAND_ATTACKER)],
            World(HAND_ATTACKER),
            0,
        ),
        &["grant.duration"],
    );
    push(
        &mut cases,
        "entering-opponent-creature-gets-no-haste",
        probed(
            vec![Put(OPPONENT_HAND_CREATURE)],
            World(OPPONENT_HAND_CREATURE),
            1,
        ),
        &["grant.controller", "combat.attack"],
    );
    push(
        &mut cases,
        "entering-mana-creature-taps",
        base(
            CardType::Creature,
            vec![Put(MANA_CREATURE), ActivateWorldMana(MANA_CREATURE)],
        ),
        &["grant.haste", "cost.tap-sickness"],
    );
    push(
        &mut cases,
        "entering-mana-creature-without-source-cannot-tap",
        base(
            CardType::Creature,
            vec![
                Exile(Source),
                Put(MANA_CREATURE),
                ActivateWorldMana(MANA_CREATURE),
            ],
        ),
        &["grant.duration", "cost.tap-sickness"],
    );
    cases
}

// Halo Fountain's world (indexes into `CostedScenario::world`): thirty tapped creatures you
// control (two full selections of fifteen), then the objects an untap selection must refuse.
const HALO_TAPPED_CREATURES: usize = 30;
const HALO_UNTAPPED_CREATURE: usize = 30;
const HALO_OPPONENT_CREATURE: usize = 31;
const HALO_ARTIFACT: usize = 32;
const HALO_LAND: usize = 33;
const HALO_ARTIFACT_CREATURE: usize = 34;
const HALO_HAND_CREATURE: usize = 35;
const HALO_GRAVEYARD_CREATURE: usize = 36;

fn halo_world() -> Vec<CostedCard> {
    use WorldZone::*;
    let tapped = |name: &str, types: Vec<CardType>, owner: usize| {
        let mut card = world_card(name, types, owner, Battlefield);
        card.tapped = true;
        plain(card)
    };
    let mut cards = (0..HALO_TAPPED_CREATURES)
        .map(|index| {
            tapped(
                &format!("Tapped creature {index}"),
                vec![CardType::Creature],
                0,
            )
        })
        .collect::<Vec<_>>();
    cards.push(plain(world_card(
        "Untapped creature",
        vec![CardType::Creature],
        0,
        Battlefield,
    )));
    cards.push(tapped(
        "Opponent tapped creature",
        vec![CardType::Creature],
        1,
    ));
    cards.push(tapped("Tapped artifact", vec![CardType::Artifact], 0));
    cards.push(tapped("Tapped land", vec![CardType::Land], 0));
    cards.push(tapped(
        "Tapped artifact creature",
        vec![CardType::Artifact, CardType::Creature],
        0,
    ));
    cards.push(plain(world_card(
        "Hand creature",
        vec![CardType::Creature],
        0,
        Hand,
    )));
    cards.push(plain(world_card(
        "Graveyard creature",
        vec![CardType::Creature],
        0,
        Graveyard,
    )));
    for index in 0..3 {
        cards.push(plain(world_card(
            &format!("Library {index}"),
            vec![CardType::Enchantment],
            0,
            Library,
        )));
    }
    cards
}

/// Halo Fountain's three abilities, each `{mana}, {T}, untap N tapped creatures you control`:
/// the activation, selection, cost-payment, and resolution cases.
fn halo_cases(index: usize, ability: &Ability) -> Vec<Case> {
    use CostedPick::*;
    use CostedStep::*;
    let Cost::Composite(parts) = &ability.cost else {
        return vec![];
    };
    let [Cost::Mana(mana), _, Cost::UntapTappedCreatures { count }] = parts.as_slice() else {
        return vec![];
    };
    let count = *count;
    let run = |steps: Vec<CostedStep>| CostedScenario {
        players: 2,
        active: 0,
        source_tapped: false,
        source_sick: false,
        world: halo_world(),
        steps,
        probe: None,
    };
    let picks = |indexes: &[usize]| indexes.iter().map(|i| World(*i)).collect::<Vec<_>>();
    let first = |amount: usize| picks(&(0..amount).collect::<Vec<_>>());
    let fund = Fund(exact_mana(mana));
    let go = || activate(index, first(count), vec![]);
    let with = |selected: Vec<CostedPick>| {
        run(vec![
            fund.clone(),
            activate(index, selected, vec![]),
            ResolveAll,
        ])
    };
    let mut valid = run(vec![fund.clone(), go(), ResolveAll]);
    let creates_token = ability
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::CreateToken { .. }));
    if creates_token {
        valid.probe = Some(Token(0));
    }
    let effect_node = match ability.effects.as_slice() {
        [Effect::CreateToken { .. }] => "effect.create-token",
        [Effect::DrawCards { .. }] => "effect.draw",
        _ => "effect.win-game",
    };
    let mut cases: Vec<Case> = Vec::new();
    push(
        &mut cases,
        "valid",
        valid.clone(),
        &["cost.mana", "cost.tap", "cost.untap", effect_node],
    );
    push(
        &mut cases,
        "on-stack",
        run(vec![fund.clone(), go()]),
        &["timing.stack", "cost.paid-on-activation"],
    );
    push(
        &mut cases,
        "short-mana",
        run(vec![Fund(short_mana(mana)), go(), ResolveAll]),
        &["cost.mana"],
    );
    let mut extra = exact_mana(mana);
    extra.push(ColoredMana::Colorless);
    push(
        &mut cases,
        "extra-mana",
        run(vec![Fund(extra), go(), ResolveAll]),
        &["cost.mana"],
    );
    push(
        &mut cases,
        "wrong-color-mana",
        run(vec![
            Fund(vec![ColoredMana::Red; mana.len()]),
            go(),
            ResolveAll,
        ]),
        &["cost.mana-color"],
    );
    let mut tapped = valid.clone();
    tapped.source_tapped = true;
    push(&mut cases, "source-tapped", tapped, &["cost.tap"]);
    let mut sick = valid.clone();
    sick.source_sick = true;
    push(
        &mut cases,
        "source-entered-this-turn",
        sick,
        &["cost.tap", "source.noncreature"],
    );
    push(
        &mut cases,
        "abilities-removed",
        run(vec![RemoveSourceAbilities, fund.clone(), go(), ResolveAll]),
        &["ability.removed"],
    );
    push(
        &mut cases,
        "source-left",
        run(vec![Exile(Source), fund.clone(), go(), ResolveAll]),
        &["duration.source"],
    );
    push(
        &mut cases,
        "source-leaves-ability-still-resolves",
        run(vec![fund.clone(), go(), Exile(Source), ResolveAll]),
        &["duration.source", effect_node],
    );
    let mut opponent_turn = valid.clone();
    opponent_turn.active = 1;
    push(
        &mut cases,
        "opponent-turn",
        opponent_turn,
        &["timing.instant-speed"],
    );
    push(
        &mut cases,
        "twice-same-turn",
        run(vec![
            fund.clone(),
            go(),
            ResolveAll,
            fund.clone(),
            activate(
                index,
                picks(&(count..count * 2).collect::<Vec<_>>()),
                vec![],
            ),
            ResolveAll,
        ]),
        &["cost.tap"],
    );
    push(
        &mut cases,
        "twice-after-untapping-the-source",
        run(vec![
            fund.clone(),
            go(),
            ResolveAll,
            UntapSource,
            fund.clone(),
            activate(
                index,
                picks(&(count..count * 2).collect::<Vec<_>>()),
                vec![],
            ),
            ResolveAll,
        ]),
        &["cost.untap", effect_node],
    );
    // Selection cases.
    push(
        &mut cases,
        "one-fewer-selected",
        with(first(count - 1)),
        &["cost.untap-count"],
    );
    push(
        &mut cases,
        "one-more-selected",
        with(first(count + 1)),
        &["cost.untap-count"],
    );
    push(
        &mut cases,
        "nothing-selected",
        with(vec![]),
        &["cost.untap-count"],
    );
    push(
        &mut cases,
        "untapped-creature-selected",
        with({
            let mut selected = first(count);
            selected[0] = World(HALO_UNTAPPED_CREATURE);
            selected
        }),
        &["cost.untap-filter"],
    );
    for (suffix, pick) in [
        ("opponent-creature-selected", World(HALO_OPPONENT_CREATURE)),
        ("tapped-artifact-selected", World(HALO_ARTIFACT)),
        ("tapped-land-selected", World(HALO_LAND)),
        ("hand-creature-selected", World(HALO_HAND_CREATURE)),
        (
            "graveyard-creature-selected",
            World(HALO_GRAVEYARD_CREATURE),
        ),
        ("source-selected", Source),
    ] {
        push(
            &mut cases,
            suffix,
            with({
                let mut selected = first(count);
                selected[count - 1] = pick;
                selected
            }),
            &["cost.untap-filter"],
        );
    }
    push(
        &mut cases,
        "tapped-artifact-creature-selected",
        with({
            let mut selected = first(count);
            selected[count - 1] = World(HALO_ARTIFACT_CREATURE);
            selected
        }),
        &["cost.untap-filter", "cost.untap"],
    );
    if count > 1 {
        let mut duplicate = first(count);
        duplicate[count - 1] = duplicate[0];
        push(
            &mut cases,
            "same-creature-selected-twice",
            with(duplicate),
            &["cost.untap-distinct"],
        );
    }
    let mut none_tapped = run(vec![fund.clone(), go(), ResolveAll]);
    for card in &mut none_tapped.world[..HALO_TAPPED_CREATURES] {
        card.card.tapped = false;
    }
    push(
        &mut cases,
        "no-tapped-creatures",
        none_tapped,
        &["cost.untap-filter"],
    );
    push(
        &mut cases,
        "creature-left-before-activation",
        run(vec![Remove(World(0)), fund.clone(), go(), ResolveAll]),
        &["cost.untap-filter"],
    );
    // Effect cases.
    let mut three = valid.clone();
    three.players = 3;
    push(
        &mut cases,
        "three-players",
        three,
        &["cost.untap", effect_node, "effect.controller"],
    );
    cases
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    if crate::ir::is_halo_fountain_card(card) {
        let mut scenarios = Vec::new();
        for (ability_index, ability) in card.abilities.iter().enumerate() {
            for (id, case, nodes) in halo_cases(ability_index, ability) {
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-halo-{id}"),
                    ScenarioSetup::valid(ability_index, 0),
                    ScenarioAction::Costed { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                ));
            }
        }
        return Some(scenarios);
    }
    let mut groups = Vec::new();
    for (index, ability) in card.abilities.iter().enumerate() {
        if !is_costed_family(ability) {
            continue;
        }
        let shape = shape(ability)?;
        groups.push((index, "costed", cases(card, index, &shape)));
    }
    if let Some(index) = grants_haste(card) {
        groups.push((index, "haste", haste_cases()));
    }
    let mut scenarios = Vec::new();
    for (ability_index, family, cases) in groups {
        for (id, case, nodes) in cases {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-{family}-{id}"),
                ScenarioSetup::valid(ability_index, 0),
                ScenarioAction::Costed { case },
                nodes.into_iter().map(str::to_owned).collect(),
            ));
        }
    }
    Some(scenarios)
}

fn costed_definition(card: &CostedCard) -> CardDefinition {
    let mut definition = world_definition(&card.card);
    if card.mana_creature {
        definition.abilities.push(Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::AddMana {
                mana: ManaSymbol::Green,
                amount: 1,
            }],
        });
    }
    definition
}

/// Upper bound on stack objects resolved per `ResolveAll`, so a mutated card cannot loop.
const MAX_RESOLUTIONS: usize = 32;

/// The tokens created so far, in creation order.
fn created_tokens(state: &GameState) -> Vec<game::CardInstanceId> {
    state
        .events
        .iter()
        .filter_map(|event| match event {
            Event::TokenCreated(card, _) => Some(*card),
            _ => None,
        })
        .collect()
}

/// The registered card a pick refers to, if it (still) exists.
fn pick_card(
    state: &GameState,
    source: game::CardInstanceId,
    world: &[game::CardInstanceId],
    pick: CostedPick,
) -> Option<game::CardInstanceId> {
    let card = match pick {
        CostedPick::World(index) => world[index],
        CostedPick::Source => source,
        CostedPick::Token(index) => *created_tokens(state).get(index)?,
    };
    state.game.contains_card(card).then_some(card)
}

/// The legacy object id a pick refers to now; a token that ceased to exist gets an id no
/// object has, so selecting it fails like selecting any missing object.
fn pick_id(
    state: &GameState,
    source: game::CardInstanceId,
    world: &[game::CardInstanceId],
    pick: CostedPick,
) -> Result<ObjectId, EngineError> {
    match pick_card(state, source, world, pick) {
        Some(card) => state.legacy_object_id(card),
        None => Ok(ObjectId::MAX),
    }
}

/// Build the world and run the script. `Err` is a setup failure; `Ok` carries the first
/// engine error from the scripted actions and the probed characteristics and attack legality.
/// Engine error from the script plus probed characteristics and attack legality.
type RunOutcome = (
    Option<EngineError>,
    Option<(PermanentCharacteristics, bool)>,
);

fn run(
    state: &mut GameState,
    card: &CardDefinition,
    case: &CostedScenario,
) -> Result<RunOutcome, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    let source = state.register_card(card.clone(), 0, game::Zone::Battlefield)?;
    {
        let object = state.game.object_mut(source).map_err(EngineError::Game)?;
        object.summoning_sick = case.source_sick;
        object.tapped = case.source_tapped;
    }
    let mut world = Vec::with_capacity(case.world.len());
    for entry in &case.world {
        let zone = match entry.card.zone {
            WorldZone::Battlefield => game::Zone::Battlefield,
            WorldZone::Hand => game::Zone::Hand(player(entry.card.owner)),
            WorldZone::Graveyard => game::Zone::Graveyard(player(entry.card.owner)),
            WorldZone::Library => game::Zone::Library(player(entry.card.owner)),
        };
        let id = state.register_card(costed_definition(entry), entry.card.owner, zone)?;
        if entry.card.zone == WorldZone::Battlefield {
            let object = state.game.object_mut(id).map_err(EngineError::Game)?;
            object.tapped = entry.card.tapped;
            object.summoning_sick = false;
        }
        world.push(id);
    }
    state.active_player = case.active;
    state.game.turn.active_player = player(case.active);
    state.sync_zone_counts()?;
    for step in &case.steps {
        let error = match step {
            CostedStep::Fund(mana) => {
                for mana in mana {
                    *state.players[0].mana.entry(*mana).or_default() += 1;
                    let shared = match mana {
                        ColoredMana::White => game::Mana::White,
                        ColoredMana::Blue => game::Mana::Blue,
                        ColoredMana::Black => game::Mana::Black,
                        ColoredMana::Red => game::Mana::Red,
                        ColoredMana::Green => game::Mana::Green,
                        ColoredMana::Colorless => game::Mana::Colorless,
                    };
                    state
                        .game
                        .player_mut(player(0))
                        .map_err(EngineError::Game)?
                        .add_mana(shared, 1)
                        .map_err(EngineError::Game)?;
                }
                None
            }
            CostedStep::Activate {
                ability,
                selected,
                targets,
            } => {
                let source_id = state.legacy_object_id(source)?;
                let selected = selected
                    .iter()
                    .map(|pick| pick_id(state, source, &world, *pick))
                    .collect::<Result<Vec<_>, _>>()?;
                let targets = targets
                    .iter()
                    .map(|pick| pick_id(state, source, &world, *pick))
                    .collect::<Result<Vec<_>, _>>()?;
                state
                    .activate(card, *ability, 0, source_id, &selected, &targets, None)
                    .err()
            }
            CostedStep::ResolveAll => {
                let mut error = None;
                let mut resolved = 0;
                while !state.stack.is_empty() {
                    if resolved == MAX_RESOLUTIONS {
                        return Err(EngineError::Game(game::GameError::InvariantViolation(
                            "costed scenario exceeded its resolution bound".into(),
                        )));
                    }
                    resolved += 1;
                    if let Err(failure) =
                        state.resolve_top_with_search_choice(None, LibrarySearchChoice::FirstLegal)
                    {
                        error = Some(failure);
                        break;
                    }
                }
                error
            }
            CostedStep::Remove(pick) | CostedStep::Exile(pick) => {
                if let Some(target) = pick_card(state, source, &world, *pick) {
                    let destination = if matches!(step, CostedStep::Exile(_)) {
                        game::Zone::Exile
                    } else {
                        game::Zone::Graveyard(
                            state.game.card(target).map_err(EngineError::Game)?.owner,
                        )
                    };
                    state
                        .game
                        .move_card(target, destination)
                        .map_err(EngineError::Game)?;
                    state.sync_zone_counts()?;
                }
                None
            }
            CostedStep::UntapSource => {
                if state.game.zone_of(source).map_err(EngineError::Game)? == game::Zone::Battlefield
                {
                    state
                        .game
                        .object_mut(source)
                        .map_err(EngineError::Game)?
                        .tapped = false;
                    state.sync_zone_counts()?;
                }
                None
            }
            CostedStep::RemoveSourceAbilities => {
                state
                    .game
                    .object_mut(source)
                    .map_err(EngineError::Game)?
                    .abilities_removed = true;
                state.sync_zone_counts()?;
                None
            }
            CostedStep::SetLife(life) => {
                state.players[0].life = *life;
                state
                    .game
                    .player_mut(player(0))
                    .map_err(EngineError::Game)?
                    .life = *life;
                None
            }
            CostedStep::ProhibitLifePayment => {
                state
                    .game
                    .player_mut(player(0))
                    .map_err(EngineError::Game)?
                    .life_payments_prohibited = true;
                None
            }
            CostedStep::ProhibitSacrifice(pick) => {
                if let Some(target) = pick_card(state, source, &world, *pick) {
                    state.game.prohibited_sacrifices.insert(target);
                }
                None
            }
            CostedStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].card.owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            CostedStep::ActivateWorldMana(index) => {
                let id = state.legacy_object_id(world[*index])?;
                let definition = costed_definition(&case.world[*index]);
                state.activate(&definition, 0, 0, id, &[], &[], None).err()
            }
            CostedStep::PassTurns(turns) => {
                for _ in 0..*turns {
                    state.end_turn();
                }
                state.sync_zone_counts()?;
                None
            }
        };
        if error.is_some() {
            return Ok((error, None));
        }
    }
    let probed = match case.probe {
        None => None,
        Some(pick) => match pick_card(state, source, &world, pick) {
            Some(card)
                if state.game.zone_of(card).map_err(EngineError::Game)?
                    == game::Zone::Battlefield =>
            {
                let id = state.legacy_object_id(card)?;
                Some((
                    state.characteristics_for(&state.registered_sources(), id)?,
                    state.can_attack(id)?,
                ))
            }
            _ => None,
        },
    };
    Ok((None, probed))
}

pub(super) fn execute(card: &CardDefinition, case: &CostedScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    match run(&mut state, card, case) {
        Ok((error, probed)) => {
            let mut result = snapshot(&state, error, probed.as_ref().map(|(value, _)| value));
            result.attack_legal = probed.map(|(_, legal)| legal);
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

    fn trading_post() -> CardDefinition {
        crate::generated::trading_post::definition().clone()
    }

    fn hammer() -> CardDefinition {
        crate::generated::hammer_of_purphoros::definition().clone()
    }

    fn expected<'a>(scenarios: &'a [Scenario], id: &str) -> &'a ScenarioSnapshot {
        &scenarios
            .iter()
            .find(|scenario| scenario.id == id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .expected
    }

    fn error(scenarios: &[Scenario], id: &str) -> Option<String> {
        expected(scenarios, id).activation_error.clone()
    }

    fn tokens(snapshot: &ScenarioSnapshot) -> usize {
        snapshot
            .events
            .iter()
            .filter(|event| matches!(event, Event::TokenCreated(_, 0)))
            .count()
    }

    fn assert_kills_every_mutation(card: &CardDefinition, required: &[&str]) {
        let scenarios = generate_scenarios(card);
        let costed = scenarios
            .iter()
            .filter(|scenario| matches!(scenario.action, ScenarioAction::Costed { .. }))
            .count();
        assert!(costed >= 30, "{costed}");
        let failures = verify_scenarios(card, &scenarios);
        assert!(failures.is_empty(), "{failures:?}");
        let mutations = mana_permanent_mutations(card);
        for description in required {
            assert!(
                mutations
                    .iter()
                    .any(|mutation| mutation.description == *description),
                "missing mutation {description}"
            );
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
        assert!(survivors.is_empty(), "{survivors:?}");
    }

    #[test]
    fn trading_post_modes_pay_every_cost_and_resolve() {
        let scenarios = generate_scenarios(&trading_post());
        // {1}, {T}, Discard a card: You gain 4 life.
        let valid = expected(&scenarios, "ability-0-costed-valid");
        assert_eq!(valid.activation_error, None);
        assert_eq!(valid.life_totals, [44, 40]);
        assert_eq!(valid.hand_cards, 3);
        assert!(valid.mana.iter().all(|(_, amount)| *amount == 0));
        let on_stack = expected(&scenarios, "ability-0-costed-on-stack");
        assert_eq!((on_stack.stack_depth, on_stack.hand_cards), (1, 3));
        assert_eq!(on_stack.life_totals, [40, 40]);
        for id in [
            "ability-0-costed-discard-opponent-card",
            "ability-0-costed-discard-battlefield-card",
            "ability-0-costed-discard-graveyard-card",
        ] {
            assert_eq!(error(&scenarios, id).as_deref(), Some("IllegalSelection"));
        }
        for id in [
            "ability-0-costed-discard-two-cards",
            "ability-0-costed-discard-nothing",
            "ability-0-costed-empty-hand",
        ] {
            assert_eq!(
                error(&scenarios, id).as_deref(),
                Some("WrongSelectionCount")
            );
        }
        assert_eq!(
            error(&scenarios, "ability-0-costed-short-mana").as_deref(),
            Some("CannotPayMana")
        );
        assert_eq!(
            error(&scenarios, "ability-0-costed-source-tapped").as_deref(),
            Some("IllegalSelection")
        );
        assert_eq!(
            expected(&scenarios, "ability-0-costed-twice-same-turn").life_totals,
            [44, 40]
        );
        // {1}, {T}, Pay 1 life: Create a 0/1 white Goat creature token.
        let goat = expected(&scenarios, "ability-1-costed-valid");
        assert_eq!(goat.life_totals, [39, 40]);
        assert_eq!(tokens(goat), 1);
        assert_eq!(
            (goat.permanent_power, goat.permanent_toughness),
            (Some(0), Some(1))
        );
        assert_eq!(goat.permanent_card_types, [CardType::Creature]);
        assert_eq!(goat.permanent_subtypes, [Subtype::Named("Goat".into())]);
        assert_eq!(goat.permanent_haste, Some(false));
        assert_eq!(goat.attack_legal, Some(false));
        assert!(goat.search_game_json.as_ref().unwrap().contains("White"));
        assert_eq!(
            expected(&scenarios, "ability-1-costed-token-attacks-next-turn").attack_legal,
            Some(true)
        );
        let two = expected(&scenarios, "ability-1-costed-two-activations-two-tokens");
        assert_eq!((two.life_totals[0], tokens(two)), (38, 2));
        assert_eq!(
            expected(&scenarios, "ability-1-costed-life-exactly-cost").life_totals,
            [0, 40]
        );
        for id in [
            "ability-1-costed-life-below-cost",
            "ability-1-costed-life-payment-prohibited",
        ] {
            assert_eq!(error(&scenarios, id).as_deref(), Some("CannotPayLife"));
        }
        for id in [
            "ability-1-costed-token-dies-ceases-to-exist",
            "ability-1-costed-token-exiled-ceases-to-exist",
        ] {
            let json = expected(&scenarios, id).search_game_json.clone().unwrap();
            assert!(!json.contains("Goat Token"), "{id}: {json}");
        }
        // {1}, {T}, Sacrifice a creature: Return target artifact card from your graveyard.
        let returned = expected(&scenarios, "ability-2-costed-valid");
        assert_eq!(
            (returned.activation_error.clone(), returned.hand_cards),
            (None, 5)
        );
        for id in [
            "ability-2-costed-sacrifice-other-type",
            "ability-2-costed-sacrifice-opponent-permanent",
            "ability-2-costed-sacrifice-itself",
            "ability-2-costed-sacrifice-prohibited",
            "ability-2-costed-target-creature-card",
            "ability-2-costed-target-opponent-graveyard-artifact",
            "ability-2-costed-target-battlefield-permanent",
        ] {
            assert_eq!(
                error(&scenarios, id).as_deref(),
                Some("IllegalSelection"),
                "{id}"
            );
        }
        for id in [
            "ability-2-costed-no-target",
            "ability-2-costed-two-targets",
            "ability-2-costed-no-artifact-in-graveyard",
        ] {
            assert_eq!(
                error(&scenarios, id).as_deref(),
                Some("WrongSelectionCount"),
                "{id}"
            );
        }
        let fizzled = expected(
            &scenarios,
            "ability-2-costed-target-leaves-before-resolution",
        );
        assert_eq!(
            (fizzled.activation_error.clone(), fizzled.hand_cards),
            (None, 4)
        );
        // The Goat this card made is a legal creature to sacrifice.
        let sacrificed = expected(&scenarios, "ability-2-costed-sacrifice-created-token");
        assert_eq!(sacrificed.activation_error, None);
        assert_eq!(sacrificed.hand_cards, 5);
        // {1}, {T}, Sacrifice an artifact: Draw a card (Trading Post may sacrifice itself).
        let drawn = expected(&scenarios, "ability-3-costed-valid");
        assert_eq!((drawn.hand_cards, drawn.library_cards), (5, 2));
        let itself = expected(&scenarios, "ability-3-costed-sacrifice-itself");
        assert_eq!(itself.activation_error, None);
        assert!(!itself.source_present || itself.hand_cards == 5);
        assert!(expected(&scenarios, "ability-3-costed-empty-library").attempted_empty_draw);
    }

    #[test]
    fn hammer_golem_and_haste_grant() {
        let scenarios = generate_scenarios(&hammer());
        let golem = expected(&scenarios, "ability-1-costed-valid");
        assert_eq!(golem.activation_error, None);
        assert_eq!(tokens(golem), 1);
        assert_eq!(
            (golem.permanent_power, golem.permanent_toughness),
            (Some(3), Some(3))
        );
        assert_eq!(
            golem.permanent_card_types,
            [
                CardType::Enchantment,
                CardType::Artifact,
                CardType::Creature
            ]
        );
        assert_eq!(golem.permanent_subtypes, [Subtype::Named("Golem".into())]);
        // Summoning sick, but Hammer gives it haste: it can attack this turn.
        assert_eq!(
            (golem.permanent_haste, golem.attack_legal),
            (Some(true), Some(true))
        );
        for id in [
            "ability-1-costed-token-stays-after-source-leaves",
            "ability-1-costed-token-after-source-loses-abilities",
        ] {
            let snapshot = expected(&scenarios, id);
            assert_eq!(
                (snapshot.permanent_haste, snapshot.attack_legal),
                (Some(false), Some(false)),
                "{id}"
            );
        }
        assert_eq!(
            error(&scenarios, "ability-1-costed-wrong-color-mana").as_deref(),
            Some("CannotPayMana")
        );
        assert_eq!(
            error(&scenarios, "ability-1-costed-sacrifice-other-type").as_deref(),
            Some("IllegalSelection")
        );
        let two = expected(&scenarios, "ability-1-costed-two-activations-two-tokens");
        assert_eq!((two.activation_error.clone(), tokens(two)), (None, 2));
        assert_eq!(
            expected(&scenarios, "ability-0-haste-entering-creature-can-attack").attack_legal,
            Some(true)
        );
        for id in [
            "ability-0-haste-entering-creature-without-source-cannot-attack",
            "ability-0-haste-entering-creature-source-abilities-removed",
            "ability-0-haste-entering-opponent-creature-gets-no-haste",
        ] {
            assert_eq!(expected(&scenarios, id).attack_legal, Some(false), "{id}");
        }
        let taps = expected(&scenarios, "ability-0-haste-entering-mana-creature-taps");
        assert_eq!(taps.activation_error, None);
        assert_eq!(taps.mana, [(ColoredMana::Green, 1)]);
        assert!(
            error(
                &scenarios,
                "ability-0-haste-entering-mana-creature-without-source-cannot-tap"
            )
            .is_some()
        );
    }

    #[test]
    fn trading_post_scenarios_verify_and_kill_every_mutation() {
        assert_kills_every_mutation(
            &trading_post(),
            &[
                "discard two cards",
                "discard only a creature card",
                "pay one more life",
                "sacrifice a permanent of another type",
                "sacrifice only an untapped permanent",
                "sacrifice only a token",
                "gain one more life",
                "opponents gain the life",
                "draw one more card",
                "create two tokens",
                "token has more power",
                "token has more toughness",
                "token has another subtype",
                "token gains the artifact type",
                "token changes color",
                "token becomes colorless",
                "token gains haste",
                "remove target owner restriction",
                "restrict target to opponents' cards",
                "remove composite cost component",
                "costed activation costs one more generic mana",
                "costed activation costs one less generic mana",
            ],
        );
    }

    #[test]
    fn hammer_scenarios_verify_and_kill_every_mutation() {
        assert_kills_every_mutation(
            &hammer(),
            &[
                "change granted keyword",
                "costed activation colored mana becomes generic",
                "costed activation colored mana changes color",
                "sacrifice a permanent of another type",
                "token has less power",
                "token has less toughness",
                "token loses a card type",
                "colorless token is red",
                "token gains flying",
                "token has another name",
                "remove composite cost component",
            ],
        );
    }

    #[test]
    fn unsupported_costed_shapes_fail_closed_to_the_definition_only() {
        let base = trading_post();
        let mutate = |card: &CardDefinition, index: usize, change: &dyn Fn(&mut Ability)| {
            let mut card = card.clone();
            change(&mut card.abilities[index]);
            card
        };
        let parts = |ability: &mut Ability| -> Vec<Cost> {
            match &ability.cost {
                Cost::Composite(costs) => costs.clone(),
                _ => unreachable!(),
            }
        };
        for card in [
            // No tap cost.
            mutate(&base, 0, &|ability| {
                let mut costs = parts(ability);
                costs.remove(1);
                ability.cost = Cost::Composite(costs);
            }),
            // Discard two cards.
            mutate(&base, 0, &|ability| {
                let mut costs = parts(ability);
                costs[2] = Cost::Discard {
                    count: 2,
                    filter: crate::ir::any_card_filter(),
                };
                ability.cost = Cost::Composite(costs);
            }),
            // Two effects.
            mutate(&base, 1, &|ability| {
                ability.effects.push(Effect::DrawCards { amount: 1 })
            }),
            // Opponents lose life.
            mutate(&base, 0, &|ability| {
                ability.effects = vec![Effect::ChangeLife {
                    player: AffectedPlayer::EachOpponent,
                    amount: 4,
                }]
            }),
            // Return any card type.
            mutate(&base, 2, &|ability| {
                ability.targets[0].filter.card_types.clear()
            }),
            // Return from a battlefield zone too.
            mutate(&base, 2, &|ability| {
                ability.targets[0].zones.push(IrZone::Battlefield)
            }),
            // An activation condition.
            mutate(&base, 3, &|ability| {
                ability.activation_condition =
                    Some(crate::ir::Condition::ControlsArtifactsAtLeast(3))
            }),
            // Sacrifice only an untapped artifact.
            mutate(&base, 3, &|ability| {
                let mut costs = parts(ability);
                if let Cost::SacrificeTarget { filter } = &mut costs[2] {
                    filter.untapped = true;
                }
                ability.cost = Cost::Composite(costs);
            }),
        ] {
            assert!(generate(&card).is_none(), "{:?}", card.abilities);
            assert_eq!(generate_scenarios(&card).len(), 1);
        }
        // An invalid token (no creature type) fails closed as well.
        let invalid = mutate(&hammer(), 1, &|ability| {
            if let Effect::CreateToken { token, .. } = &mut ability.effects[0] {
                token.card_types = vec![CardType::Artifact];
            }
        });
        assert!(generate(&invalid).is_none());
    }

    fn halo_fountain() -> CardDefinition {
        crate::generated::halo_fountain::definition().clone()
    }

    #[test]
    fn halo_fountain_pays_the_untap_cost_and_resolves_each_ability() {
        let card = halo_fountain();
        let scenarios = generate_scenarios(&card);
        // {W}, {T}, untap a tapped creature: a Citizen token.
        let token = expected(&scenarios, "ability-0-halo-valid");
        assert_eq!(token.activation_error, None);
        assert_eq!(tokens(token), 1);
        assert_eq!(token.permanent_power, Some(1));
        assert_eq!(token.permanent_toughness, Some(1));
        let sick = expected(&scenarios, "ability-0-halo-source-entered-this-turn");
        assert_eq!(sick.activation_error, None);
        // The untap really untapped the selected creature and nothing else.
        let json = token.search_game_json.as_deref().unwrap();
        assert!(json.contains("\"tapped\":false"), "{json}");
        // {W}{W}, {T}, untap two: draw a card.
        let draw = expected(&scenarios, "ability-1-halo-valid");
        assert_eq!(draw.activation_error, None);
        // The world already has one card in hand.
        assert_eq!(draw.hand_cards, 2);
        // {W}x5, {T}, untap fifteen: you win; the opponent lost.
        let win = expected(&scenarios, "ability-2-halo-valid");
        assert_eq!(win.activation_error, None);
        assert!(
            win.events
                .iter()
                .any(|event| matches!(event, Event::PlayerLostGame(1)))
        );
        assert!(
            win.events
                .iter()
                .any(|event| matches!(event, Event::PlayerWonGame(0)))
        );
        let stacked = expected(&scenarios, "ability-2-halo-on-stack");
        assert_eq!(stacked.stack_depth, 1);
        assert!(
            !stacked
                .events
                .iter()
                .any(|event| matches!(event, Event::PlayerWonGame(_)))
        );
        let three = expected(&scenarios, "ability-2-halo-three-players");
        assert_eq!(
            three
                .events
                .iter()
                .filter(|event| matches!(event, Event::PlayerLostGame(_)))
                .count(),
            2
        );
        for ability in 0..3 {
            for id in [
                "one-fewer-selected",
                "one-more-selected",
                "nothing-selected",
                "untapped-creature-selected",
                "opponent-creature-selected",
                "tapped-artifact-selected",
                "tapped-land-selected",
                "hand-creature-selected",
                "graveyard-creature-selected",
                "source-selected",
                "no-tapped-creatures",
                "short-mana",
                "source-tapped",
                "abilities-removed",
                "source-left",
            ] {
                assert!(
                    error(&scenarios, &format!("ability-{ability}-halo-{id}")).is_some(),
                    "ability {ability} {id}"
                );
            }
            // A tapped artifact creature is a creature you control.
            assert_eq!(
                error(
                    &scenarios,
                    &format!("ability-{ability}-halo-tapped-artifact-creature-selected")
                ),
                None
            );
            assert_eq!(
                error(&scenarios, &format!("ability-{ability}-halo-opponent-turn")),
                None
            );
        }
        for id in [
            "ability-1-halo-same-creature-selected-twice",
            "ability-2-halo-same-creature-selected-twice",
        ] {
            assert!(error(&scenarios, id).is_some(), "{id}");
        }
    }

    #[test]
    fn halo_fountain_kills_every_mutation() {
        let card = halo_fountain();
        let scenarios = generate_scenarios(&card);
        assert!(verify_scenarios(&card, &scenarios).is_empty());
        let mutations = crate::mutation::halo_fountain_mutations(&card);
        assert!(mutations.len() > 30, "{}", mutations.len());
        let survivors = mutations
            .iter()
            .filter(|mutation| verify_scenarios(&mutation.card, &scenarios[1..]).is_empty())
            .map(|mutation| mutation.description)
            .collect::<Vec<_>>();
        assert!(survivors.is_empty(), "{survivors:?}");
    }
}
