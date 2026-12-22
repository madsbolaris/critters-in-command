//! Executed scenarios for the supported planeswalkers (`ir::is_planeswalker_card`), each run in
//! a registered world (real card instances with definitions) through the engine's real paths:
//!
//! - loyalty: a planeswalker enters with its starting loyalty counters (CR 306.5b), cast or
//!   put; damage dealt to it removes that many loyalty counters (CR 120.3c), and one with no
//!   loyalty counters is put into its owner's graveyard (CR 704.5i), including right after a
//!   loyalty cost removed its last counter (its ability still resolves);
//! - loyalty abilities (CR 606): only its controller may activate them, only at sorcery speed,
//!   only one per permanent per turn (a new turn allows another), never while The Immortal Sun
//!   forbids them; a +N cost puts N counters and a -N cost removes N and can't be paid with
//!   fewer;
//! - attackable: an opponent's unblocked creature attacking it deals its combat damage to it.
//!
//! Sarkhan Unbroken (`ir::is_sarkhan_unbroken_card`): +1 draws a card and adds one mana of the
//! chosen color; -2 creates a 4/4 red flying Dragon token; -8 searches for any number of
//! Dragon cards (none is legal), puts them onto the battlefield, and shuffles.
//!
//! Library cards register in world order, so the last `Library` card of a player is on top.
//! The whole shared game (counters included), every engine event, the stack, and mana pools
//! are snapshotted (plus a probed permanent's characteristics), so each mutation is killed by
//! executed behavior. Unsupported shapes fail closed: `generate` returns `None`, which leaves
//! only the definition scenario.

use super::*;
use crate::engine::{AttackTarget, DeclaredAttack};
use crate::ir::{CounterType, TriggerEvent};

/// Which zone a world card starts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PwZone {
    Battlefield,
    Hand,
    Library,
}

/// A world card's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PwRole {
    /// The planeswalker under test (the scenario's possibly mutated definition).
    UnderTest,
    /// {1}{G} creature 2/2 (no Dragon subtype).
    Bear,
    /// {4}{R}{R} Dragon creature 5/5.
    Dragon,
    /// {2}{R} creature 3/3 (an attacker).
    Ogre,
    /// The Immortal Sun (its pinned generated definition).
    ImmortalSun,
}

/// One world card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PwCard {
    pub role: PwRole,
    pub owner: usize,
    pub zone: PwZone,
}

/// One scripted action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PwStep {
    AddMana {
        player: usize,
        color: ColoredMana,
        amount: u8,
    },
    /// Player casts world permanent `index` from hand, paying its whole cost.
    Cast { index: usize, player: usize },
    /// Put world card `index` onto the battlefield under its owner's control (not cast).
    Put(usize),
    /// Resolve the top stack object, with an optional mana color choice.
    Resolve(Option<ColoredMana>),
    /// Resolve the top stack object, a library search selecting world cards `select`.
    Search { select: Vec<usize> },
    /// Resolve the top stack object, a library search, declining to search.
    DeclineSearch,
    /// `player` activates ability `ability` of world permanent `index`.
    Activate {
        index: usize,
        ability: usize,
        player: usize,
    },
    /// Put `amount` loyalty counters on world permanent `index` (setup).
    Loyalty { index: usize, amount: u32 },
    /// World creature `attacker` attacks world planeswalker `walker` unblocked and deals its
    /// combat damage.
    AttackWalker { attacker: usize, walker: usize },
    /// The active player's precombat main phase begins (triggers).
    Main,
    /// The active player's beginning of combat (not a main phase).
    Combat,
    /// End the turn (the next player becomes active, in their precombat main phase).
    EndTurn,
}

/// The permanent whose characteristics are snapshotted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PwProbe {
    World(usize),
    /// The most recently created token.
    Token,
}

#[derive(Clone, Debug)]
pub struct PwScenario {
    pub players: usize,
    pub world: Vec<PwCard>,
    pub steps: Vec<PwStep>,
    pub probe: Option<PwProbe>,
}

/// True if the ability belongs to this family.
pub(super) fn owns_ability(ability: &Ability) -> bool {
    crate::ir::is_planeswalker_family_part(ability)
}

fn creature(
    name: &str,
    cost: Vec<ManaSymbol>,
    power: i32,
    subtype: Option<&str>,
) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: cost,
        supertypes: vec![],
        card_types: vec![CardType::Creature],
        subtypes: subtype
            .map(|subtype| vec![Subtype::Named(subtype.into())])
            .unwrap_or_default(),
        power,
        toughness: power,
        abilities: vec![],
        other_face: None,
    }
}

fn role_definition(card: &CardDefinition, role: PwRole) -> CardDefinition {
    use ManaSymbol::{Generic, Green, Red};
    match role {
        PwRole::UnderTest => card.clone(),
        PwRole::Bear => creature("Green Bear", vec![Generic(1), Green], 2, None),
        PwRole::Dragon => creature("Red Wyrm", vec![Generic(4), Red, Red], 5, Some("DRAGON")),
        PwRole::Ogre => creature("Red Ogre", vec![Generic(2), Red], 3, None),
        PwRole::ImmortalSun => crate::generated::the_immortal_sun::definition().clone(),
    }
}

type Case = (&'static str, PwScenario, Vec<&'static str>);

const PLUS_ONE: usize = 1;
const MINUS_TWO: usize = 2;
const MINUS_EIGHT: usize = 3;

fn card(role: PwRole, owner: usize, zone: PwZone) -> PwCard {
    PwCard { role, owner, zone }
}

fn scenario(world: Vec<PwCard>, steps: Vec<PwStep>) -> PwScenario {
    PwScenario {
        players: 2,
        world,
        steps,
        probe: None,
    }
}

fn activate(ability: usize) -> PwStep {
    PwStep::Activate {
        index: 0,
        ability,
        player: 0,
    }
}

fn sarkhan_cases() -> Vec<Case> {
    use ColoredMana::{Blue, Colorless, Green, Red};
    use PwRole::*;
    use PwStep::*;
    use PwZone::{Battlefield, Hand, Library};
    let walker = || card(UnderTest, 0, Battlefield);
    // Sarkhan (world 0) on the battlefield, player 0's library [Bear (bottom), Bear (top)].
    let with_library = || vec![walker(), card(Bear, 0, Library), card(Bear, 0, Library)];
    // Sarkhan (world 0) with 8 loyalty; library [Dragon 1, Bear 2, Dragon 3 (top)].
    let dragons = || {
        vec![
            walker(),
            card(Dragon, 0, Library),
            card(Bear, 0, Library),
            card(Dragon, 0, Library),
        ]
    };
    let eight = || {
        vec![Loyalty {
            index: 0,
            amount: 4,
        }]
    };
    let then = |mut first: Vec<PwStep>, extra: Vec<PwStep>| {
        first.extend(extra);
        first
    };
    let token = |mut case: PwScenario| {
        case.probe = Some(PwProbe::Token);
        case
    };
    vec![
        (
            "cast-enters-with-loyalty",
            scenario(
                vec![card(UnderTest, 0, Hand)],
                vec![
                    AddMana {
                        player: 0,
                        color: Green,
                        amount: 1,
                    },
                    AddMana {
                        player: 0,
                        color: Blue,
                        amount: 1,
                    },
                    AddMana {
                        player: 0,
                        color: Red,
                        amount: 1,
                    },
                    AddMana {
                        player: 0,
                        color: Colorless,
                        amount: 2,
                    },
                    Cast {
                        index: 0,
                        player: 0,
                    },
                    Resolve(None),
                ],
            ),
            vec!["cast.mana-cost", "loyalty.starting"],
        ),
        (
            "put-enters-with-loyalty",
            scenario(vec![card(UnderTest, 0, Hand)], vec![Put(0)]),
            vec!["loyalty.starting"],
        ),
        (
            "plus-one-draws-and-adds-mana",
            scenario(
                with_library(),
                vec![Put(0), activate(PLUS_ONE), Resolve(Some(Red))],
            ),
            vec!["loyalty.plus", "plus-one.draw", "plus-one.mana"],
        ),
        (
            "plus-one-other-color",
            scenario(
                with_library(),
                vec![Put(0), activate(PLUS_ONE), Resolve(Some(Blue))],
            ),
            vec!["plus-one.mana"],
        ),
        (
            "plus-one-on-stack",
            scenario(with_library(), vec![Put(0), activate(PLUS_ONE)]),
            vec!["loyalty.plus", "loyalty.cost-paid-on-activation"],
        ),
        (
            "minus-two-dragon",
            token(scenario(
                with_library(),
                vec![Put(0), activate(MINUS_TWO), Resolve(None)],
            )),
            vec!["loyalty.minus", "minus-two.dragon-token"],
        ),
        (
            "once-per-turn",
            scenario(
                with_library(),
                vec![
                    Put(0),
                    activate(PLUS_ONE),
                    Resolve(Some(Red)),
                    activate(MINUS_TWO),
                ],
            ),
            vec!["loyalty.once-per-turn"],
        ),
        (
            "once-per-turn-same-ability",
            scenario(
                with_library(),
                vec![
                    Put(0),
                    activate(MINUS_TWO),
                    Resolve(None),
                    activate(MINUS_TWO),
                ],
            ),
            vec!["loyalty.once-per-turn"],
        ),
        (
            "again-next-turn",
            token(scenario(
                with_library(),
                vec![
                    Put(0),
                    activate(PLUS_ONE),
                    Resolve(Some(Green)),
                    EndTurn,
                    EndTurn,
                    Main,
                    activate(MINUS_TWO),
                    Resolve(None),
                ],
            )),
            vec!["loyalty.once-per-turn"],
        ),
        (
            "not-on-opponents-turn",
            scenario(with_library(), vec![Put(0), EndTurn, activate(PLUS_ONE)]),
            vec!["loyalty.sorcery-speed"],
        ),
        (
            "not-outside-main-phase",
            scenario(with_library(), vec![Put(0), Combat, activate(PLUS_ONE)]),
            vec!["loyalty.sorcery-speed"],
        ),
        (
            "not-with-nonempty-stack",
            scenario(
                with_library(),
                vec![
                    Put(0),
                    activate(PLUS_ONE),
                    Activate {
                        index: 0,
                        ability: PLUS_ONE,
                        player: 0,
                    },
                ],
            ),
            vec!["loyalty.sorcery-speed"],
        ),
        (
            "opponent-cannot-activate",
            scenario(
                with_library(),
                vec![
                    Put(0),
                    Activate {
                        index: 0,
                        ability: PLUS_ONE,
                        player: 1,
                    },
                ],
            ),
            vec!["loyalty.controller-only"],
        ),
        (
            "not-from-hand",
            scenario(vec![card(UnderTest, 0, Hand)], vec![activate(PLUS_ONE)]),
            vec!["loyalty.battlefield-only"],
        ),
        (
            "immortal-sun-forbids",
            scenario(
                vec![walker(), card(ImmortalSun, 1, Battlefield)],
                vec![Put(0), activate(MINUS_TWO)],
            ),
            vec!["loyalty.immortal-sun"],
        ),
        (
            "minus-eight-needs-eight",
            scenario(dragons(), vec![Put(0), activate(MINUS_EIGHT)]),
            vec!["loyalty.minus-needs-counters", "minus-eight.cost"],
        ),
        (
            "minus-eight-with-seven",
            scenario(
                dragons(),
                vec![
                    Put(0),
                    Loyalty {
                        index: 0,
                        amount: 3,
                    },
                    activate(MINUS_EIGHT),
                ],
            ),
            vec!["loyalty.minus-needs-counters", "minus-eight.cost"],
        ),
        (
            "minus-eight-finds-every-dragon",
            scenario(
                dragons(),
                then(
                    then(vec![Put(0)], eight()),
                    vec![activate(MINUS_EIGHT), Search { select: vec![1, 3] }],
                ),
            ),
            vec![
                "minus-eight.cost",
                "loyalty.zero-dies",
                "minus-eight.search-any-number",
                "minus-eight.battlefield",
                "minus-eight.shuffle",
            ],
        ),
        (
            "minus-eight-finds-one",
            scenario(
                dragons(),
                then(
                    then(vec![Put(0)], eight()),
                    vec![activate(MINUS_EIGHT), Search { select: vec![3] }],
                ),
            ),
            vec!["minus-eight.search-any-number"],
        ),
        (
            "minus-eight-finds-none",
            scenario(
                dragons(),
                then(
                    then(vec![Put(0)], eight()),
                    vec![activate(MINUS_EIGHT), Search { select: vec![] }],
                ),
            ),
            vec!["minus-eight.search-any-number", "minus-eight.shuffle"],
        ),
        (
            "minus-eight-cannot-decline",
            scenario(
                dragons(),
                then(
                    then(vec![Put(0)], eight()),
                    vec![activate(MINUS_EIGHT), DeclineSearch],
                ),
            ),
            vec!["minus-eight.search-any-number"],
        ),
        (
            "minus-eight-not-a-bear",
            scenario(
                dragons(),
                then(
                    then(vec![Put(0)], eight()),
                    vec![activate(MINUS_EIGHT), Search { select: vec![2] }],
                ),
            ),
            vec!["minus-eight.dragon-filter"],
        ),
        (
            "minus-eight-from-nine-survives",
            scenario(
                dragons(),
                then(
                    then(vec![Put(0)], eight()),
                    vec![
                        Loyalty {
                            index: 0,
                            amount: 1,
                        },
                        activate(MINUS_EIGHT),
                        Search { select: vec![3] },
                    ],
                ),
            ),
            vec!["minus-eight.cost"],
        ),
        (
            "minus-two-to-zero-dies-but-resolves",
            token(scenario(
                with_library(),
                vec![
                    Put(0),
                    activate(MINUS_TWO),
                    Resolve(None),
                    EndTurn,
                    EndTurn,
                    Main,
                    activate(MINUS_TWO),
                    Resolve(None),
                ],
            )),
            vec!["loyalty.zero-dies", "minus-two.dragon-token"],
        ),
        (
            "attacked-loses-loyalty",
            scenario(
                vec![walker(), card(Ogre, 1, Battlefield)],
                vec![
                    Put(0),
                    EndTurn,
                    AttackWalker {
                        attacker: 1,
                        walker: 0,
                    },
                ],
            ),
            vec!["planeswalker.attackable", "loyalty.damage"],
        ),
        (
            "attacked-to-zero-dies",
            scenario(
                vec![
                    walker(),
                    card(Ogre, 1, Battlefield),
                    card(Ogre, 1, Battlefield),
                ],
                vec![
                    Put(0),
                    EndTurn,
                    AttackWalker {
                        attacker: 1,
                        walker: 0,
                    },
                    AttackWalker {
                        attacker: 2,
                        walker: 0,
                    },
                ],
            ),
            vec!["loyalty.damage", "loyalty.zero-dies"],
        ),
        (
            "own-creature-cannot-attack-it",
            scenario(
                vec![walker(), card(Ogre, 0, Battlefield)],
                vec![
                    Put(0),
                    AttackWalker {
                        attacker: 1,
                        walker: 0,
                    },
                ],
            ),
            vec!["planeswalker.attackable"],
        ),
    ]
}

pub(super) fn generate(card: &CardDefinition) -> Option<Vec<Scenario>> {
    if !crate::ir::is_planeswalker_card(card) {
        if card.abilities.iter().any(owns_ability)
            || card.card_types.contains(&CardType::Planeswalker)
        {
            return None;
        }
        return Some(vec![]);
    }
    let name = "sarkhan-unbroken";
    Some(
        sarkhan_cases()
            .into_iter()
            .map(|(id, case, nodes)| {
                build_scenario(
                    card,
                    format!("{name}-{id}"),
                    ScenarioSetup::valid(0, 0),
                    ScenarioAction::Planeswalker { case },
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
    player: usize,
) -> Result<(), EngineError> {
    let definition = state
        .definitions
        .get(&card)
        .ok_or(EngineError::MissingDefinition)?
        .clone();
    if state.game.zone_of(card).map_err(EngineError::Game)? != game::Zone::Battlefield {
        return Err(EngineError::UnknownPermanent);
    }
    let source = state.legacy_object_id(card)?;
    state.activate(&definition, ability_index, player, source, &[], &[], None)
}

fn attack_walker(
    state: &mut GameState,
    attacker: game::CardInstanceId,
    walker: game::CardInstanceId,
) -> Result<(), EngineError> {
    let attacker = state.legacy_object_id(attacker)?;
    let walker = state.legacy_object_id(walker)?;
    set_step(state, game::Phase::Combat, game::Step::DeclareAttackers)?;
    state.attackers_declared(&[attacker])?;
    state.blockers_declared(&[DeclaredAttack {
        attacker,
        defender: AttackTarget::Planeswalker(walker),
        blocked: false,
    }])?;
    state.deal_unblocked_combat_damage_to_planeswalker(attacker, walker)
}

fn run(
    state: &mut GameState,
    under_test: &CardDefinition,
    case: &PwScenario,
    world: &mut Vec<game::CardInstanceId>,
) -> Result<Option<EngineError>, EngineError> {
    let player = |index: usize| game::PlayerId::new(index as u32);
    for entry in &case.world {
        let zone = match entry.zone {
            PwZone::Battlefield if entry.role == PwRole::UnderTest => {
                // The planeswalker is put onto the battlefield by a `Put` step, so its
                // loyalty comes from its own entry replacement.
                game::Zone::Hand(player(entry.owner))
            }
            PwZone::Battlefield => game::Zone::Battlefield,
            PwZone::Hand => game::Zone::Hand(player(entry.owner)),
            PwZone::Library => game::Zone::Library(player(entry.owner)),
        };
        let definition = role_definition(under_test, entry.role);
        let id = state.register_card_with_commander(definition, entry.owner, zone, false)?;
        if zone == game::Zone::Battlefield {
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
            PwStep::AddMana {
                player,
                color,
                amount,
            } => add_mana(state, *player, *color, *amount).err(),
            PwStep::Cast { index, player } => state
                .cast_permanent_paying_mana(world[*index], *player)
                .err(),
            PwStep::Put(index) => state
                .enter_battlefield(
                    world[*index],
                    case.world[*index].owner,
                    game::EntryChoice::FirstLegal,
                    false,
                )
                .err(),
            PwStep::Resolve(color) => state.resolve_top(*color).err(),
            PwStep::Search { select } => state
                .resolve_top_with_search_choice(
                    None,
                    game::LibrarySearchChoice::Select(
                        select.iter().map(|index| world[*index]).collect(),
                    ),
                )
                .err(),
            PwStep::DeclineSearch => state
                .resolve_top_with_search_choice(None, game::LibrarySearchChoice::Decline)
                .err(),
            PwStep::Activate {
                index,
                ability,
                player,
            } => activate_world(state, world[*index], *ability, *player).err(),
            PwStep::Loyalty { index, amount } => {
                let object = state
                    .game
                    .object_mut(world[*index])
                    .map_err(EngineError::Game)?;
                *object
                    .counters
                    .entry(CounterType::Loyalty.game_counter_name().to_owned())
                    .or_default() += *amount;
                state.sync_zone_counts()?;
                None
            }
            PwStep::AttackWalker { attacker, walker } => {
                attack_walker(state, world[*attacker], world[*walker]).err()
            }
            PwStep::Main => {
                set_step(state, game::Phase::PrecombatMain, game::Step::Main)?;
                state.begin_step(TriggerEvent::BeginningOfFirstMain).err()
            }
            PwStep::Combat => {
                set_step(state, game::Phase::Combat, game::Step::BeginCombat)?;
                None
            }
            PwStep::EndTurn => {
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

fn probed(
    state: &GameState,
    world: &[game::CardInstanceId],
    probe: Option<PwProbe>,
) -> Option<crate::engine::PermanentCharacteristics> {
    let card = match probe? {
        PwProbe::World(index) => world.get(index).copied()?,
        PwProbe::Token => state.token_definitions.keys().copied().max()?,
    };
    let id = state.registered_permanents.get(&card).copied()?;
    state
        .characteristics_for(&state.registered_sources(), id)
        .ok()
}

pub(super) fn execute(card: &CardDefinition, case: &PwScenario) -> ScenarioSnapshot {
    let mut state = GameState::new(case.players);
    let mut world = Vec::new();
    match run(&mut state, card, case, &mut world) {
        Ok(error) => {
            let characteristics = probed(&state, &world, case.probe);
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

    fn sarkhan() -> CardDefinition {
        crate::generated::sarkhan_unbroken::definition().clone()
    }

    struct Played {
        state: GameState,
        error: Option<EngineError>,
        world: Vec<game::CardInstanceId>,
        probe: Option<crate::engine::PermanentCharacteristics>,
    }

    impl Played {
        fn zone(&self, index: usize) -> game::Zone {
            self.state.game.zone_of(self.world[index]).unwrap()
        }

        fn loyalty(&self, index: usize) -> u32 {
            self.state
                .counters_on(self.world[index], CounterType::Loyalty)
                .unwrap()
        }

        fn hand(&self, player: u32) -> usize {
            self.state
                .game
                .cards_in(game::Zone::Hand(game::PlayerId::new(player)))
                .len()
        }
    }

    fn play(id: &str) -> Played {
        let card = sarkhan();
        let scenarios = generate_scenarios(&card);
        let scenario = scenarios
            .iter()
            .find(|scenario| scenario.id == format!("sarkhan-unbroken-{id}"))
            .unwrap_or_else(|| panic!("missing {id}"));
        let ScenarioAction::Planeswalker { case } = &scenario.action else {
            panic!("{id} is not a planeswalker scenario");
        };
        let mut state = GameState::new(case.players);
        let mut world = Vec::new();
        let error = run(&mut state, &card, case, &mut world).expect("setup");
        let probe = probed(&state, &world, case.probe);
        Played {
            state,
            error,
            world,
            probe,
        }
    }

    #[test]
    fn enters_with_four_loyalty_cast_or_put() {
        for id in ["cast-enters-with-loyalty", "put-enters-with-loyalty"] {
            let played = play(id);
            assert_eq!(played.error, None, "{id}");
            assert_eq!(played.zone(0), game::Zone::Battlefield, "{id}");
            assert_eq!(played.loyalty(0), 4, "{id}");
        }
    }

    #[test]
    fn plus_one_pays_on_activation_then_draws_and_adds_mana() {
        let on_stack = play("plus-one-on-stack");
        assert_eq!(on_stack.error, None);
        assert_eq!(on_stack.loyalty(0), 5);
        assert_eq!(on_stack.hand(0), 0);
        assert_eq!(on_stack.state.stack.len(), 1);
        let played = play("plus-one-draws-and-adds-mana");
        assert_eq!(played.error, None);
        assert_eq!(played.loyalty(0), 5);
        assert_eq!(played.hand(0), 1);
        assert_eq!(
            played.state.players[0].mana.get(&ColoredMana::Red),
            Some(&1)
        );
    }

    #[test]
    fn minus_two_makes_a_flying_red_dragon() {
        let played = play("minus-two-dragon");
        assert_eq!(played.error, None);
        assert_eq!(played.loyalty(0), 2);
        let token = played.probe.expect("dragon token");
        assert_eq!((token.power, token.toughness), (4, 4));
        assert!(token.flying);
        assert_eq!(token.card_types, [CardType::Creature]);
    }

    #[test]
    fn one_loyalty_ability_per_turn_at_sorcery_speed() {
        for id in ["once-per-turn", "once-per-turn-same-ability"] {
            assert_eq!(
                play(id).error,
                Some(EngineError::LoyaltyAbilityAlreadyActivated),
                "{id}"
            );
        }
        let again = play("again-next-turn");
        assert_eq!(again.error, None);
        assert_eq!(again.loyalty(0), 3);
        assert!(again.probe.is_some());
        for id in [
            "not-on-opponents-turn",
            "not-outside-main-phase",
            "not-with-nonempty-stack",
        ] {
            assert_eq!(
                play(id).error,
                Some(EngineError::SorceryTimingRequired),
                "{id}"
            );
        }
        assert!(play("opponent-cannot-activate").error.is_some());
        assert!(play("not-from-hand").error.is_some());
        assert_eq!(
            play("immortal-sun-forbids").error,
            Some(EngineError::ActivatedAbilityProhibited)
        );
    }

    #[test]
    fn minus_eight_needs_eight_and_finds_any_number_of_dragons() {
        for id in ["minus-eight-needs-eight", "minus-eight-with-seven"] {
            assert_eq!(play(id).error, Some(EngineError::CannotPayLoyalty), "{id}");
        }
        let every = play("minus-eight-finds-every-dragon");
        assert_eq!(every.error, None);
        assert!(matches!(every.zone(0), game::Zone::Graveyard(_)));
        assert_eq!(every.zone(1), game::Zone::Battlefield);
        assert_eq!(every.zone(3), game::Zone::Battlefield);
        assert!(matches!(every.zone(2), game::Zone::Library(_)));
        let none = play("minus-eight-finds-none");
        assert_eq!(none.error, None);
        assert!(play("minus-eight-not-a-bear").error.is_some());
        let survives = play("minus-eight-from-nine-survives");
        assert_eq!(survives.error, None);
        assert_eq!(survives.zone(0), game::Zone::Battlefield);
        assert_eq!(survives.loyalty(0), 1);
    }

    #[test]
    fn zero_loyalty_dies_but_its_ability_resolves() {
        let played = play("minus-two-to-zero-dies-but-resolves");
        assert_eq!(played.error, None);
        assert!(matches!(played.zone(0), game::Zone::Graveyard(_)));
        assert_eq!(played.state.token_definitions.len(), 2);
    }

    #[test]
    fn attacking_creatures_remove_loyalty_and_kill_it() {
        let hit = play("attacked-loses-loyalty");
        assert_eq!(hit.error, None);
        assert_eq!(hit.loyalty(0), 1);
        let dead = play("attacked-to-zero-dies");
        assert_eq!(dead.error, None);
        assert!(matches!(dead.zone(0), game::Zone::Graveyard(_)));
        assert!(play("own-creature-cannot-attack-it").error.is_some());
    }

    #[test]
    fn every_sarkhan_mutation_is_killed() {
        let card = sarkhan();
        let scenarios = generate_scenarios(&card);
        assert!(scenarios.len() > 20);
        let mutations = mana_permanent_mutations(&card);
        assert!(mutations.len() >= 15, "{}", mutations.len());
        let surviving: Vec<_> = mutations
            .iter()
            .filter(|mutation| {
                let suite = if mutation.requires_behavioral_kill {
                    &scenarios[1..]
                } else {
                    &scenarios
                };
                verify_scenarios(&mutation.card, suite).is_empty()
            })
            .map(|mutation| mutation.description)
            .collect();
        assert!(surviving.is_empty(), "surviving: {surviving:?}");
    }

    #[test]
    fn other_planeswalker_shapes_fail_closed() {
        let mut card = sarkhan();
        card.abilities[1].cost = Cost::Loyalty(2);
        assert_eq!(generate_scenarios(&card).len(), 1);
    }
}
