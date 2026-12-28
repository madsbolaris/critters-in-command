use crate::game::{self, LibrarySearchChoice};
use serde::{Deserialize, Serialize};

use crate::{
    engine::{
        ColoredMana, EngineError, Event, GameState, ObjectId, Permanent, PermanentCharacteristics,
    },
    ir::{
        Ability, AbilityKind, CardDefinition, CardType, Cost, Effect, Keyword, ManaSymbol, Subtype,
    },
};

mod activated;
mod alt_cost_modal;
mod cda;
mod conditional_mana;
mod cube_rings;
mod entered;
mod etali_saga;
mod etb_draw;
mod flail_fanatic_vaultborn;
mod hanweir;
mod land_trigger_overload;
mod lands;
mod metalcraft;
mod phase_channel_aura;
mod planeswalker;
mod portal_key_forge;
mod random_spells;
mod ring_carnosaur;
mod spells;
mod stash;
mod statics;
mod tokens;
mod triggered;
mod two_faced;
mod upkeep_draw;
mod uprising;
mod vehicle_historic;
mod xcost;

pub use activated::{ActivatedEffectScenario, CardChoice, ManaFunding, WorldCard, WorldZone};
pub use alt_cost_modal::{AcCard, AcRole, AcScenario, AcStep, AcZone};
pub use cda::{CdaCard, CdaRole, CdaScenario, CdaStep};
pub use conditional_mana::{CmCard, CmRole, CmScenario, CmStep, CmZone};
pub use cube_rings::{CrRole, CrScenario, CrStep};
pub use entered::{BeforeEntryResolution, EntersTriggerScenario, SourceEntry};
pub use etali_saga::{EsCard, EsProbe, EsRole, EsScenario, EsStep, EsZone};
pub use etb_draw::{EtbAttack, EtbDefender, EtbDrawScenario, EtbDrawStep, EtbRef, EtbRole};
pub use flail_fanatic_vaultborn::{
    FfvCard, FfvProbe, FfvRole, FfvScenario, FfvStep, FfvTarget, FfvZone,
};
pub use hanweir::{HwCard, HwRole, HwScenario, HwStep, HwZone};
pub use land_trigger_overload::{LtoRole, LtoScenario, LtoStep};
pub use lands::{LdCard, LdRole, LdScenario, LdStep, LdZone};
pub use metalcraft::{MetalcraftScenario, MetalcraftStep};
pub use phase_channel_aura::{PcaRole, PcaScenario, PcaStep};
pub use planeswalker::{PwCard, PwProbe, PwRole, PwScenario, PwStep, PwZone};
pub use portal_key_forge::{PkfCard, PkfRole, PkfScenario, PkfStep, PkfZone};
pub use random_spells::{RsCard, RsRole, RsScenario, RsStep, RsZone};
pub use ring_carnosaur::{RcCard, RcRole, RcScenario, RcStep, RcZone};
pub use spells::{SpellRole, SpellScenario, SpellStep};
pub use stash::{StashScenario, StashStep};
pub use statics::{EntCard, EntRole, EntScenario, EntStep, EntZone};
pub use tokens::{CostedCard, CostedPick, CostedScenario, CostedStep};
#[cfg(test)]
pub(crate) use triggered::tests::mana_vault as test_mana_vault;
pub use triggered::{BeforeResolution, TriggeredStep, TriggeredStepScenario};
pub use two_faced::{TfCard, TfRole, TfScenario, TfStep, TfZone};
pub use upkeep_draw::{UdCard, UdProbe, UdRole, UdScenario, UdStep, UdZone};
pub use uprising::{UprisingCard, UprisingProbe, UprisingRole, UprisingScenario, UprisingStep};
pub use vehicle_historic::{VhRole, VhScenario, VhStep};
pub use xcost::{XcCard, XcRole, XcScenario, XcStep, XcZone};

#[derive(Clone, Debug)]
pub struct Scenario {
    pub id: String,
    pub semantic_nodes: Vec<String>,
    pub setup: ScenarioSetup,
    pub action: ScenarioAction,
    pub expected: ScenarioSnapshot,
}

#[derive(Clone, Debug)]
pub struct ScenarioSetup {
    pub ability_index: usize,
    pub source_present: bool,
    pub source_tapped: bool,
    pub source_controller: usize,
    pub source_summoning_sick: bool,
    pub qualifying_tokens: usize,
    pub selected: Vec<ObjectId>,
    pub tapped_selected: bool,
    pub selected_are_tokens: bool,
    pub selected_controller: usize,
    pub selected_summoning_sick: bool,
    pub selected_shroud: bool,
    pub selected_hexproof: bool,
    pub pithing_needle: bool,
    pub abilities_removed: bool,
    pub prevent_counters: bool,
    pub replace_draw: bool,
    pub library_cards: usize,
    pub player_count: usize,
    pub controller_life: i32,
    pub eliminated_players: Vec<usize>,
    pub commander_colors: Vec<ColoredMana>,
}

impl ScenarioSetup {
    fn valid(ability_index: usize, count: usize) -> Self {
        Self {
            ability_index,
            source_present: true,
            source_tapped: false,
            source_controller: 0,
            source_summoning_sick: false,
            qualifying_tokens: count,
            selected: (10..10 + count as u32).collect(),
            tapped_selected: false,
            selected_are_tokens: true,
            selected_controller: 0,
            selected_summoning_sick: false,
            selected_shroud: false,
            selected_hexproof: false,
            pithing_needle: false,
            abilities_removed: false,
            prevent_counters: false,
            replace_draw: false,
            library_cards: 10,
            player_count: 4,
            controller_life: 40,
            eliminated_players: vec![],
            commander_colors: vec![ColoredMana::Green],
        }
    }
}

#[derive(Clone, Debug)]
pub enum ScenarioAction {
    UntapStep {
        case: UntapStepScenario,
    },
    CastingCost {
        case: CastingCostScenario,
    },
    LandPlays {
        case: LandPlayScenario,
    },
    SelfEntry {
        case: EntryScenario,
    },
    LibrarySearch {
        case: LibrarySearchScenario,
    },
    ActivateAndResolve {
        mana_choice: Option<ColoredMana>,
        counter: bool,
        remove_source_before_resolution: bool,
        end_turn: bool,
    },
    ActivateOnly {
        mana_choice: Option<ColoredMana>,
    },
    TapSource {
        repeat: bool,
        counter: bool,
        remove_before_resolution: bool,
    },
    CheckActivation,
    ActivateWithHaste {
        mana_choice: Option<ColoredMana>,
    },
    CheckSourceKeyword {
        case: SourceKeywordCase,
    },
    CheckStaticAnimation {
        case: StaticAnimationCase,
    },
    /// A `SimpleActivatedAbility`-family activation in a registered world.
    ActivatedEffect {
        case: ActivatedEffectScenario,
    },
    /// Beginning-of-step triggers and the does-not-untap restriction over real steps.
    TriggeredStep {
        case: TriggeredStepScenario,
    },
    /// An ETB put-from-hand trigger (Ghalta's shape) in a registered world.
    EntersTrigger {
        case: EntersTriggerScenario,
    },
    /// Garruk's Uprising's ferocious ETB draw, controlled creature-enters draw, and
    /// controlled creature keyword grant in a registered world.
    Uprising {
        case: UprisingScenario,
    },
    /// Inventors' Fair's metalcraft upkeep life gain and metalcraft artifact tutor in a
    /// registered world.
    Metalcraft {
        case: MetalcraftScenario,
    },
    /// Bootleggers' Stash's "lands you control have '{T}: Create a Treasure token'" grant
    /// in a registered world.
    Stash {
        case: StashScenario,
    },
    /// Coveted Jewel's unconditional ETB draw and opponent-attack control change, and The
    /// Mightstone and Weakstone's modal ETB and Powerstone mana, in a registered world.
    EtbDraw {
        case: EtbDrawScenario,
    },
    /// Beast Within's, Abrade's, and Chaos Warp's targeted (and modal) removal instants cast
    /// and resolved in a registered world.
    Spell {
        case: SpellScenario,
    },
    /// Aggravated Assault's sorcery-speed untap and extra phases, Boseiju's channel from
    /// hand, and Wild Growth's Aura and enchanted-land mana trigger, in a registered world.
    PhaseChannelAura {
        case: PcaScenario,
    },
    /// Yavimaya, Cradle of Growth's all-lands-are-Forests static ability, Burgeoning's
    /// opponent-plays-a-land trigger, and Vandalblast's targeted and overloaded casts, in a
    /// registered world.
    LandTriggerOverload {
        case: LtoScenario,
    },
    /// Mole Module's crew, menace, and combat-damage mill-and-put trigger, and Displaced
    /// Dinosaurs' historic entry animation, in a registered world.
    VehicleHistoric {
        case: VhScenario,
    },
    /// Cosmic Cube's ward and attack look-and-cast, and Rings of Brighthearth's activation
    /// copy, in a registered world.
    CubeRings {
        case: CrScenario,
    },
    /// Command Beacon's command-zone return, Horizon of Progress's any-type mana, land put and
    /// draw, and Forsaken Monument's colorless-mana trigger, anthem, and colorless-spell life
    /// gain, in a registered world.
    Lands {
        case: LdScenario,
    },
    /// Bonehoard Dracosaur's exile-and-play upkeep trigger, Coercive Portal's upkeep vote, and
    /// The Immortal Sun's extra draw, spell cost reduction, and creature anthem, in a
    /// registered world.
    UpkeepDraw {
        case: UdScenario,
    },
    /// Deflecting Swat's free-with-a-commander casting and new targets, Force of Vigor's
    /// exile-a-green-card casting and up-to-two destruction, and Untimely Malfunction's three
    /// modes (destroy artifact, change the single target, can't block), in a registered world.
    AltCostModal {
        case: AcScenario,
    },
    /// Tibalt's Trickery's counter, random mill, exile-until, free cast, and random bottom
    /// order, and Reckless Handling's artifact tutor, random discard, and damage to each
    /// opponent, in a registered world with every random outcome an explicit choice.
    RandomSpells {
        case: RsScenario,
    },
    /// Belbe's Portal's as-enters creature-type choice and chosen-type put, Moonsilver Key's
    /// mana-artifact-or-basic-land tutor, and Mystic Forge's cast-from-top permission and
    /// exile-top ability, in a registered world with every choice an explicit answer.
    PortalKeyForge {
        case: PkfScenario,
    },
    /// Conqueror's Flail's equip, per-color boost, and cast prohibition; Fanatic of Rhonas's
    /// Ferocious mana and eternalize; Vaultborn Tyrant's this-or-another enters trigger and
    /// not-a-token dies copy, in a registered world with every choice an explicit answer.
    FlailFanaticVaultborn {
        case: FfvScenario,
    },
    /// Two-faced cards: a modal double-faced land played as either face, and Monster
    /// Manual's adventure (cast, mill-and-return, exile, cast from exile) and put-creature
    /// activation, in a registered world with every choice an explicit answer.
    TwoFaced {
        case: TfScenario,
    },
    /// The One Ring's cast-only protection, burden upkeep and draw; Trumpeting Carnosaur's
    /// discover (explicit cast-or-hand and random bottom order answers) and hand damage
    /// ability, in a registered world with every choice an explicit answer.
    RingCarnosaur {
        case: RcScenario,
    },
    /// Hanweir Battlements' meld ability: resolves to nothing without an owned, controlled
    /// Hanweir Garrison; with one it fails closed (the meld is not modeled).
    Hanweir {
        case: HwScenario,
    },
    /// Etali, Primal Conqueror's exile-and-cast trigger and fail-closed transform, and Urza's
    /// Saga's lore counters, chapters, gained abilities, Construct, search, and sacrifice.
    EtaliSaga {
        case: EsScenario,
    },
    /// A supported planeswalker's loyalty (starting loyalty, damage, the 0-loyalty
    /// state-based action), loyalty-ability rules, and its abilities' effects.
    Planeswalker {
        case: PwScenario,
    },
    /// Trading Post's and Hammer of Purphoros's discard, pay-life, and sacrifice costed
    /// activations, token creation, and the controlled-creature haste grant in a registered
    /// world.
    Costed {
        case: CostedScenario,
    },
    /// Farmer Cotton's X-cost cast and X-token ETB trigger (and Food), and March of the
    /// Multitudes' and Chord of Calling's convoke casts, lifelink tokens, and X search, in a
    /// registered world.
    XCost {
        case: XcScenario,
    },
    /// Anointed Procession's and Parallel Lives' token doubling, Impact Tremors' creature-enters
    /// damage, and Panharmonicon's additional entry triggers, in a registered world.
    EntryStatics {
        case: EntScenario,
    },
    /// Burrowguard Mentor's and Regal Bunnicorn's characteristic-defining power/toughness, in
    /// a registered world.
    CdaPowerToughness {
        case: CdaScenario,
    },
    /// Delighted Halfling's and Cavern of Souls' conditional mana, Nykthos's devotion mana,
    /// and Three Tree City's chosen-type mana, in a registered world.
    ConditionalMana {
        case: CmScenario,
    },
    Definition,
}

#[derive(Clone, Debug)]
pub struct LandPlayScenario {
    pub controller: usize,
    pub source_controller: usize,
    pub source_owner: usize,
    pub copies: usize,
    pub abilities_removed: bool,
    pub departed: bool,
    pub plays_used: u32,
    pub own_turn: bool,
    pub main_phase: bool,
    pub stack_empty: bool,
}

#[derive(Clone, Debug)]
pub struct CastingCostScenario {
    pub caster: usize,
    pub source_controller: usize,
    pub copies: usize,
    pub abilities_removed: bool,
    pub departed: bool,
    pub source_stack: bool,
    pub spell_type: CardType,
    pub generic: u8,
    pub decline: bool,
    pub commander_casts: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct UntapStepScenario {
    pub controller: usize,
    pub active: usize,
    pub copies: usize,
    pub target_controller: usize,
    pub target_type: CardType,
    pub restriction: Option<game::UntapRestriction>,
    pub abilities_removed: bool,
    pub departed: bool,
    pub wrong_step: bool,
    pub stack_pending: bool,
    pub repeat: bool,
    pub changed_types: bool,
    pub target_ready: bool,
    pub source_eliminated: bool,
    pub stun: u32,
}

#[derive(Clone, Debug)]
pub struct EntryScenario {
    pub players: usize,
    pub controller: usize,
    pub owner: usize,
    pub eliminated: Vec<usize>,
    pub hand_types: Vec<CardType>,
    pub foreign_land: bool,
    pub selection: EntryScenarioChoice,
    pub origin: game::Zone,
    pub cast: bool,
    pub stack_only: bool,
    pub counter: bool,
    pub source_departure: bool,
    pub flicker: bool,
    pub second_decline: bool,
    pub forced_tapped: bool,
    pub mana_ability: Option<usize>,
    pub mana_choice: Option<ColoredMana>,
    pub animate: bool,
    pub initial_life: i32,
    pub life_payment_prohibited: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum EntryScenarioChoice {
    FirstLegal,
    Decline,
    FirstCard,
    ForeignCard,
    WrongZone,
}

#[derive(Clone, Debug)]
pub struct LibrarySearchScenario {
    pub library: Vec<CardDefinition>,
    pub choice: SearchScenarioChoice,
    pub controller: usize,
    pub library_owner: usize,
    pub spell_owner: usize,
    pub stack_only: bool,
    pub counter: bool,
    pub source_departure: bool,
    pub change_source_controller: bool,
    pub land_plays_used: u32,
    pub late_library: bool,
    pub foreign_library_present: bool,
    pub protected_fixture: bool,
    pub activation_case: Option<SearchActivationCase>,
}

#[derive(Clone, Copy, Debug)]
pub enum SearchActivationCase {
    Tapped,
    WrongController,
    Absent,
    WrongZone,
    NoLife,
    OneLife,
    LifePaymentProhibited,
    SacrificeProhibited,
    Needle,
    AbilitiesRemoved,
    SourceAbilitiesRemoved,
    SickLand,
    SickCreature,
    HasteCreature,
    UnavailablePlayer,
    Repeat,
}

#[derive(Clone, Debug)]
pub enum SearchScenarioChoice {
    FirstLegal,
    Decline,
    Select(usize),
    Duplicate,
    WrongZone,
    ForeignLibrary,
}

#[derive(Clone, Copy, Debug)]
pub enum SourceKeywordCase {
    OrdinaryBlocker,
    FlyingBlocker,
    ReachBlocker,
    BlockerAbilitiesRemoved,
    AbilitiesRemoved,
    SourceAbsent,
    OtherPermanent,
    OffTurn,
    WithCounters,
    TappedBlocker,
    SickBlocker,
    SameController,
    NoncreatureBlocker,
    GroundAttacker,
    FlyingAttacker,
    ReachAttacker,
}

#[derive(Clone, Copy, Debug)]
pub enum StaticAnimationCase {
    QualifyingArtifact,
    QualifyingEnchantment,
    QualifyingArtifactWithCounters,
    SourceAbilitiesRemoved,
    LowManaValue,
    Equipment,
    Aura,
    OpponentControlled,
    OffTurn,
    SourceAbsent,
    CombatDamage,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScenarioSnapshot {
    pub activation_error: Option<String>,
    pub stack_depth: usize,
    pub tapped_count: usize,
    pub mana: Vec<(ColoredMana, u8)>,
    pub hand_cards: usize,
    pub library_cards: usize,
    pub attempted_empty_draw: bool,
    pub life_totals: Vec<i32>,
    /// Each player's poison counters (shared game state; empty for legacy worlds).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub poison_counters: Vec<u32>,
    pub source_present: bool,
    pub source_counters: Option<u8>,
    pub source_has_trample: Option<bool>,
    pub turn: u32,
    pub events: Vec<Event>,
    pub definition_json: Option<String>,
    pub permanent_card_types: Vec<CardType>,
    pub permanent_subtypes: Vec<Subtype>,
    pub permanent_power: Option<i32>,
    pub permanent_toughness: Option<i32>,
    pub permanent_indestructible: Option<bool>,
    pub permanent_haste: Option<bool>,
    pub permanent_flying: Option<bool>,
    pub permanent_reach: Option<bool>,
    #[serde(default)]
    pub permanent_trample: Option<bool>,
    #[serde(default)]
    pub permanent_first_strike: Option<bool>,
    /// Whether the probed permanent has double strike.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_double_strike: Option<bool>,
    #[serde(default)]
    pub permanent_vigilance: Option<bool>,
    /// The probed permanent's total toxic N (poison counters it gives with combat damage).
    #[serde(default)]
    pub permanent_toxic: Option<u8>,
    /// Whether the probed permanent has hexproof (granted until end of turn).
    #[serde(default)]
    pub permanent_hexproof: Option<bool>,
    /// Colors the probed permanent has protection from (sorted).
    #[serde(default)]
    pub permanent_protection_from: Option<Vec<crate::ir::Color>>,
    pub blocking_legal: Option<bool>,
    pub permanent_combat_damage_draw: Option<u8>,
    #[serde(default)]
    pub search_game_json: Option<String>,
    /// Whether the probed permanent could be declared as an attacker now.
    #[serde(default)]
    pub attack_legal: Option<bool>,
    /// Player 0's restricted (Powerstone) mana.
    #[serde(default)]
    pub restricted_mana: u8,
}

type ScenarioVariation = (&'static str, fn(&mut ScenarioSetup), &'static str);

pub fn generate_scenarios(card: &CardDefinition) -> Vec<Scenario> {
    let mut scenarios = Vec::new();
    scenarios.push(definition_scenario(card));
    // A planeswalker is an exact whole-card shape: only the planeswalker family scenarios
    // apply. A planeswalker part on any other card fails closed (definition only).
    match planeswalker::generate(card) {
        None => return scenarios,
        Some(walker) if !walker.is_empty() => {
            scenarios.extend(walker);
            return scenarios;
        }
        Some(_) => {}
    }
    // Fail closed: an activated-family ability with an unsupported shape leaves the card
    // with only the definition scenario, which the importer rejects.
    let Some(activated) = activated::generate(card) else {
        return scenarios;
    };
    let Some(triggered) = triggered::generate(card) else {
        return scenarios;
    };
    let Some(entered) = entered::generate(card) else {
        return scenarios;
    };
    let Some(uprising) = uprising::generate(card) else {
        return scenarios;
    };
    let Some(metalcraft) = metalcraft::generate(card) else {
        return scenarios;
    };
    let Some(costed) = tokens::generate(card) else {
        return scenarios;
    };
    let Some(stash) = stash::generate(card) else {
        return scenarios;
    };
    let Some(etb_draw) = etb_draw::generate(card) else {
        return scenarios;
    };
    let Some(spells) = spells::generate(card) else {
        return scenarios;
    };
    let Some(phase_channel_aura) = phase_channel_aura::generate(card) else {
        return scenarios;
    };
    let Some(land_trigger_overload) = land_trigger_overload::generate(card) else {
        return scenarios;
    };
    let Some(vehicle_historic) = vehicle_historic::generate(card) else {
        return scenarios;
    };
    let Some(cube_rings) = cube_rings::generate(card) else {
        return scenarios;
    };
    let Some(lands) = lands::generate(card) else {
        return scenarios;
    };
    let Some(upkeep_draw) = upkeep_draw::generate(card) else {
        return scenarios;
    };
    let Some(alt_cost_modal) = alt_cost_modal::generate(card) else {
        return scenarios;
    };
    let Some(random_spells) = random_spells::generate(card) else {
        return scenarios;
    };
    let Some(portal_key_forge) = portal_key_forge::generate(card) else {
        return scenarios;
    };
    let Some(flail_fanatic_vaultborn) = flail_fanatic_vaultborn::generate(card) else {
        return scenarios;
    };
    let Some(two_faced) = two_faced::generate(card) else {
        return scenarios;
    };
    let Some(ring_carnosaur) = ring_carnosaur::generate(card) else {
        return scenarios;
    };
    let Some(hanweir) = hanweir::generate(card) else {
        return scenarios;
    };
    let Some(etali_saga) = etali_saga::generate(card) else {
        return scenarios;
    };
    let Some(xcost) = xcost::generate(card) else {
        return scenarios;
    };
    let Some(statics) = statics::generate(card) else {
        return scenarios;
    };
    let Some(conditional_mana) = conditional_mana::generate(card) else {
        return scenarios;
    };
    let Some(cda) = cda::generate(card) else {
        return scenarios;
    };
    scenarios.extend(activated);
    scenarios.extend(triggered);
    scenarios.extend(entered);
    scenarios.extend(uprising);
    scenarios.extend(metalcraft);
    scenarios.extend(costed);
    scenarios.extend(stash);
    scenarios.extend(etb_draw);
    scenarios.extend(spells);
    scenarios.extend(phase_channel_aura);
    scenarios.extend(land_trigger_overload);
    scenarios.extend(vehicle_historic);
    scenarios.extend(cube_rings);
    scenarios.extend(lands);
    scenarios.extend(upkeep_draw);
    scenarios.extend(alt_cost_modal);
    scenarios.extend(random_spells);
    scenarios.extend(portal_key_forge);
    scenarios.extend(flail_fanatic_vaultborn);
    scenarios.extend(two_faced);
    scenarios.extend(ring_carnosaur);
    scenarios.extend(hanweir);
    scenarios.extend(etali_saga);
    scenarios.extend(xcost);
    scenarios.extend(statics);
    scenarios.extend(conditional_mana);
    scenarios.extend(cda);
    scenarios.extend(generate_entry_scenarios(card));
    scenarios.extend(generate_library_search_scenarios(card));
    scenarios.extend(generate_land_play_scenarios(card));
    scenarios.extend(generate_casting_cost_scenarios(card));
    scenarios.extend(generate_untap_step_scenarios(card));
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        // Mole Module's menace belongs to `vehicle_historic`.
        if vehicle_historic::owns_ability(ability) {
            continue;
        }
        // Cosmic Cube's and Rings of Brighthearth's triggers belong to `cube_rings`.
        if cube_rings::owns_ability(ability) {
            continue;
        }
        // Command Beacon's, Horizon of Progress's, and Forsaken Monument's abilities belong
        // to `lands`.
        if lands::owns_ability(ability) {
            continue;
        }
        // Bonehoard Dracosaur's, Coercive Portal's, and The Immortal Sun's abilities belong
        // to `upkeep_draw`.
        if upkeep_draw::owns_ability(ability) {
            continue;
        }
        // Deflecting Swat's, Force of Vigor's, and Untimely Malfunction's abilities belong to
        // `alt_cost_modal`.
        if alt_cost_modal::owns_ability(ability) {
            continue;
        }
        // Tibalt's Trickery's and Reckless Handling's abilities belong to `random_spells`.
        if random_spells::owns_ability(ability) {
            continue;
        }
        // Belbe's Portal's, Moonsilver Key's, and Mystic Forge's abilities belong to
        // `portal_key_forge`.
        if portal_key_forge::owns_ability(ability) {
            continue;
        }
        // Conqueror's Flail's, Fanatic of Rhonas's, and Vaultborn Tyrant's abilities belong to
        // `flail_fanatic_vaultborn`.
        if flail_fanatic_vaultborn::owns_ability(ability) {
            continue;
        }
        // The One Ring's and Trumpeting Carnosaur's abilities belong to `ring_carnosaur`.
        if ring_carnosaur::owns_ability(ability) {
            continue;
        }
        // Hanweir Battlements' meld ability belongs to `hanweir`.
        if hanweir::owns_ability(ability) {
            continue;
        }
        // Etali's and Urza's Saga's parts belong to `etali_saga`.
        if etali_saga::owns_ability(ability) {
            continue;
        }
        // Farmer Cotton's, March of the Multitudes', and Chord of Calling's abilities belong to
        // `xcost`.
        if xcost::owns_ability(ability) || xcost::owns_card(card) {
            continue;
        }
        // The token doublers', Impact Tremors', and Panharmonicon's abilities belong to
        // `statics`.
        if statics::owns_ability(ability) || statics::owns_card(card) {
            continue;
        }
        // Delighted Halfling's, Cavern of Souls', Nykthos's, and Three Tree City's abilities
        // belong to `conditional_mana`.
        if conditional_mana::owns_ability(ability) || conditional_mana::owns_card(card) {
            continue;
        }
        // Burrowguard Mentor's and Regal Bunnicorn's characteristic-defining power/toughness
        // belongs to `cda` (Burrowguard Mentor's trample keeps its generic keyword scenarios).
        if cda::owns_ability(ability) {
            continue;
        }
        if ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::AdditionalLandPlays { .. }
                    | Effect::ReduceSpellGenericCost { .. }
                    | Effect::UntapDuringUntapStep { .. }
            )
        }) {
            continue;
        }
        if ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::SearchLibraryPut { .. }))
        {
            continue;
        }
        if ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::StaticSourceKeyword { .. }))
        {
            for (suffix, case) in [
                ("ordinary-blocker", SourceKeywordCase::OrdinaryBlocker),
                ("flying-blocker", SourceKeywordCase::FlyingBlocker),
                ("reach-blocker", SourceKeywordCase::ReachBlocker),
                (
                    "blocker-abilities-removed",
                    SourceKeywordCase::BlockerAbilitiesRemoved,
                ),
                ("abilities-removed", SourceKeywordCase::AbilitiesRemoved),
                ("source-absent", SourceKeywordCase::SourceAbsent),
                ("other-permanent", SourceKeywordCase::OtherPermanent),
                ("off-turn", SourceKeywordCase::OffTurn),
                ("with-counters", SourceKeywordCase::WithCounters),
                ("tapped-blocker", SourceKeywordCase::TappedBlocker),
                ("sick-blocker", SourceKeywordCase::SickBlocker),
                ("same-controller", SourceKeywordCase::SameController),
                ("noncreature-blocker", SourceKeywordCase::NoncreatureBlocker),
                ("ground-attacker", SourceKeywordCase::GroundAttacker),
                ("flying-attacker", SourceKeywordCase::FlyingAttacker),
                ("reach-attacker", SourceKeywordCase::ReachAttacker),
            ] {
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-keyword-{suffix}"),
                    ScenarioSetup::valid(ability_index, 0),
                    ScenarioAction::CheckSourceKeyword { case },
                    vec![
                        "effect.source-keyword".into(),
                        "combat.blocking".into(),
                        "duration.source".into(),
                    ],
                ));
            }
        }
        if ability
            .trigger
            .as_ref()
            .is_some_and(|trigger| trigger.event == crate::ir::TriggerEvent::PermanentTapped)
        {
            for (suffix, repeat, counter, remove_before_resolution) in [
                ("non-mana-tap", false, false, false),
                ("already-tapped", true, false, false),
                ("countered-tap-trigger", false, true, false),
                ("tap-trigger-source-left", false, false, true),
            ] {
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-{suffix}"),
                    ScenarioSetup::valid(ability_index, 0),
                    ScenarioAction::TapSource {
                        repeat,
                        counter,
                        remove_before_resolution,
                    },
                    vec!["trigger.permanent-tapped".into(), "ability.stack".into()],
                ));
            }
        }
        if ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::AnimatePermanents { .. }))
        {
            for (suffix, case, nodes) in [
                (
                    "artifact",
                    StaticAnimationCase::QualifyingArtifact,
                    vec![
                        "filter.card-type",
                        "effect.type",
                        "effect.pt",
                        "effect.keyword",
                    ],
                ),
                (
                    "enchantment",
                    StaticAnimationCase::QualifyingEnchantment,
                    vec!["filter.card-type", "effect.type"],
                ),
                (
                    "low-mana-value",
                    StaticAnimationCase::LowManaValue,
                    vec!["filter.mana-value"],
                ),
                (
                    "equipment",
                    StaticAnimationCase::Equipment,
                    vec!["filter.excluded-subtype"],
                ),
                (
                    "aura",
                    StaticAnimationCase::Aura,
                    vec!["filter.excluded-subtype"],
                ),
                (
                    "opponent",
                    StaticAnimationCase::OpponentControlled,
                    vec!["filter.controller"],
                ),
                (
                    "off-turn",
                    StaticAnimationCase::OffTurn,
                    vec!["condition.turn"],
                ),
                (
                    "source-absent",
                    StaticAnimationCase::SourceAbsent,
                    vec!["duration.source"],
                ),
                (
                    "combat-damage",
                    StaticAnimationCase::CombatDamage,
                    vec!["effect.granted-trigger", "effect.draw"],
                ),
                (
                    "with-counters",
                    StaticAnimationCase::QualifyingArtifactWithCounters,
                    vec!["effect.pt", "effect.counter-layer"],
                ),
                (
                    "source-abilities-removed",
                    StaticAnimationCase::SourceAbilitiesRemoved,
                    vec!["duration.source", "effect.ability-removal"],
                ),
            ] {
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-static-{suffix}"),
                    ScenarioSetup::valid(ability_index, 0),
                    ScenarioAction::CheckStaticAnimation { case },
                    nodes.into_iter().map(str::to_owned).collect(),
                ));
            }
        }
    }
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        if ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::SearchLibraryPut { .. }))
            || activated::is_activated_family(ability)
            || tokens::is_costed_family(ability)
            || lands::owns_ability(ability)
            || upkeep_draw::owns_ability(ability)
            || alt_cost_modal::owns_ability(ability)
            || random_spells::owns_ability(ability)
            || portal_key_forge::owns_ability(ability)
            || flail_fanatic_vaultborn::owns_ability(ability)
            || ring_carnosaur::owns_ability(ability)
            || hanweir::owns_ability(ability)
            || etali_saga::owns_ability(ability)
        {
            continue;
        }
        if !matches!(ability.kind, AbilityKind::Mana | AbilityKind::Activated) {
            continue;
        }
        let Some(count) = selected_cost_count(&ability.cost) else {
            continue;
        };
        let mana_choice = default_mana_choice(ability);
        if cost_taps_source(&ability.cost) {
            let mut absent = ScenarioSetup::valid(ability_index, count);
            absent.source_present = false;
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-source-absent"),
                absent,
                ScenarioAction::ActivateOnly { mana_choice },
                vec!["duration.source".into(), "cost.atomic".into()],
            ));
            if card.card_types.contains(&CardType::Creature) {
                let mut sick = ScenarioSetup::valid(ability_index, count);
                sick.source_summoning_sick = true;
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-summoning-sick-with-haste"),
                    sick.clone(),
                    ScenarioAction::ActivateWithHaste { mana_choice },
                    vec!["cost.summoning-sickness".into(), "effect.haste".into()],
                ));
                sick.abilities_removed = true;
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-haste-abilities-removed"),
                    sick,
                    ScenarioAction::ActivateWithHaste { mana_choice },
                    vec!["effect.ability-removal".into(), "cost.atomic".into()],
                ));
            }
            for (suffix, tapped, controller, sick) in [
                ("source-tapped", true, 0, false),
                ("source-opponent-controlled", false, 1, false),
                ("source-summoning-sick", false, 0, true),
            ] {
                let mut setup = ScenarioSetup::valid(ability_index, count);
                setup.source_tapped = tapped;
                setup.source_controller = controller;
                setup.source_summoning_sick = sick;
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-{suffix}"),
                    setup,
                    ScenarioAction::ActivateOnly { mana_choice },
                    vec!["cost.tap-source".into(), "cost.controller".into()],
                ));
            }
        }
        if ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::AddManaAnyColor { .. } | Effect::AddManaCommanderIdentity { .. }
            )
        }) {
            for color in [
                ColoredMana::White,
                ColoredMana::Blue,
                ColoredMana::Black,
                ColoredMana::Red,
                ColoredMana::Green,
            ] {
                let mut setup = ScenarioSetup::valid(ability_index, count);
                setup.commander_colors = vec![color];
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-color-{color:?}"),
                    setup,
                    ScenarioAction::ActivateAndResolve {
                        mana_choice: Some(color),
                        counter: false,
                        remove_source_before_resolution: false,
                        end_turn: false,
                    },
                    vec!["effect.mana-color".into(), "effect.mana-amount".into()],
                ));
            }
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-reject-colorless-choice"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateOnly {
                    mana_choice: Some(ColoredMana::Colorless),
                },
                vec!["effect.mana-color".into(), "cost.atomic".into()],
            ));
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-missing-color-choice"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateOnly { mana_choice: None },
                vec!["effect.mana-color".into(), "cost.atomic".into()],
            ));
        }
        scenarios.push(build_scenario(
            card,
            format!("ability-{ability_index}-valid"),
            ScenarioSetup::valid(ability_index, count),
            ScenarioAction::ActivateAndResolve {
                mana_choice,
                counter: false,
                remove_source_before_resolution: false,
                end_turn: false,
            },
            vec!["ability".into(), "cost.count".into(), "effects".into()],
        ));
        if matches!(ability.cost, crate::ir::Cost::Composite(_)) {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-composite-paid-once"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateAndResolve {
                    mana_choice,
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec!["cost.composite".into(), "cost.atomic".into()],
            ));
        }
        if matches!(
            ability.activation_condition,
            Some(crate::ir::Condition::OpponentPresent)
        ) {
            let mut no_opponent = ScenarioSetup::valid(ability_index, count);
            no_opponent.player_count = 1;
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-opponent-absent"),
                no_opponent,
                ScenarioAction::CheckActivation,
                vec!["condition.opponent-present".into()],
            ));
        }
        if ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::AddManaCommanderIdentity { .. }))
        {
            let mut colorless_commander = ScenarioSetup::valid(ability_index, count);
            colorless_commander.commander_colors.clear();
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-colorless-commander"),
                colorless_commander,
                ScenarioAction::ActivateAndResolve {
                    mana_choice: None,
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec![
                    "effect.commander-identity".into(),
                    "effect.no-available-color".into(),
                ],
            ));
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-invalid-commander-color"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateAndResolve {
                    mana_choice: Some(ColoredMana::Blue),
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec!["effect.commander-identity".into()],
            ));
        }
        if ability.kind == AbilityKind::Mana
            && cost_taps_source(&ability.cost)
            && card.abilities.iter().any(|candidate| {
                candidate.trigger.as_ref().is_some_and(|trigger| {
                    trigger.event == crate::ir::TriggerEvent::PermanentTapped
                })
            })
        {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-tap-trigger-timing"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateOnly { mana_choice },
                vec!["trigger.permanent-tapped".into(), "ability.stack".into()],
            ));
        }
        if ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::ChangeLife {
                    player: crate::ir::AffectedPlayer::EachOpponent,
                    ..
                }
            )
        }) {
            let mut no_opponent = ScenarioSetup::valid(ability_index, count);
            no_opponent.player_count = 1;
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-opponent-rider-no-opponent"),
                no_opponent,
                ScenarioAction::ActivateAndResolve {
                    mana_choice,
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec!["effect.each-opponent".into()],
            ));
            for eliminated_players in [vec![1], vec![1, 2], vec![1, 2, 3]] {
                let mut setup = ScenarioSetup::valid(ability_index, count);
                setup.eliminated_players = eliminated_players;
                scenarios.push(build_scenario(
                    card,
                    format!(
                        "ability-{ability_index}-opponent-rider-{}-eliminated",
                        setup.eliminated_players.len()
                    ),
                    setup,
                    ScenarioAction::ActivateAndResolve {
                        mana_choice,
                        counter: false,
                        remove_source_before_resolution: false,
                        end_turn: false,
                    },
                    vec!["effect.each-opponent".into(), "player.eliminated".into()],
                ));
            }
        }
        if count > 0 {
            let mut setup = ScenarioSetup::valid(ability_index, count - 1);
            setup.selected = (10..10 + (count - 1) as u32).collect();
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-too-few"),
                setup,
                ScenarioAction::CheckActivation,
                vec!["cost.count".into()],
            ));
        }
        let variations: [ScenarioVariation; 6] = [
            (
                "tapped",
                |setup: &mut ScenarioSetup| setup.tapped_selected = true,
                "filter.untapped",
            ),
            (
                "nontoken",
                |setup: &mut ScenarioSetup| setup.selected_are_tokens = false,
                "filter.token",
            ),
            (
                "opponent-controlled",
                |setup: &mut ScenarioSetup| setup.selected_controller = 1,
                "filter.controller",
            ),
            (
                "summoning-sick",
                |setup: &mut ScenarioSetup| setup.selected_summoning_sick = true,
                "cost.tap-selection",
            ),
            (
                "shroud",
                |setup: &mut ScenarioSetup| setup.selected_shroud = true,
                "cost.non-targeting",
            ),
            (
                "hexproof",
                |setup: &mut ScenarioSetup| setup.selected_hexproof = true,
                "cost.non-targeting",
            ),
        ];
        for (suffix, update, node) in variations {
            let mut setup = ScenarioSetup::valid(ability_index, count);
            update(&mut setup);
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-{suffix}"),
                setup,
                ScenarioAction::CheckActivation,
                vec![node.into()],
            ));
        }
        if count > 1 {
            let mut setup = ScenarioSetup::valid(ability_index, count);
            setup.selected[1] = setup.selected[0];
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-duplicate-selection"),
                setup,
                ScenarioAction::CheckActivation,
                vec!["cost.distinct".into()],
            ));
        }
        let mut pithing = ScenarioSetup::valid(ability_index, count);
        pithing.pithing_needle = true;
        scenarios.push(build_scenario(
            card,
            format!("ability-{ability_index}-pithing-needle"),
            pithing,
            ScenarioAction::CheckActivation,
            vec!["ability.kind".into()],
        ));
        let mut removed = ScenarioSetup::valid(ability_index, count);
        removed.abilities_removed = true;
        scenarios.push(build_scenario(
            card,
            format!("ability-{ability_index}-abilities-removed"),
            removed,
            ScenarioAction::CheckActivation,
            vec!["ability.kind".into()],
        ));
        if ability.kind == AbilityKind::Activated {
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-countered"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateAndResolve {
                    mana_choice: None,
                    counter: true,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec!["ability.stack".into(), "cost.atomic".into()],
            ));
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-source-left"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateAndResolve {
                    mana_choice: None,
                    counter: false,
                    remove_source_before_resolution: true,
                    end_turn: false,
                },
                vec!["effect.source-reference".into()],
            ));
        }
        if ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::DrawCards { .. }))
        {
            let mut empty = ScenarioSetup::valid(ability_index, count);
            empty.library_cards = 0;
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-empty-library"),
                empty,
                ScenarioAction::ActivateAndResolve {
                    mana_choice: None,
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec!["effect.draw".into()],
            ));
            let mut replaced = ScenarioSetup::valid(ability_index, count);
            replaced.replace_draw = true;
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-draw-replaced"),
                replaced,
                ScenarioAction::ActivateAndResolve {
                    mana_choice: None,
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec!["effect.draw".into()],
            ));
        }
        if ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::AddCountersToSource { .. } | Effect::GrantKeywordToSource { .. }
            )
        }) {
            let mut prevented = ScenarioSetup::valid(ability_index, count);
            prevented.prevent_counters = true;
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-counters-prevented"),
                prevented,
                ScenarioAction::ActivateAndResolve {
                    mana_choice: None,
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: false,
                },
                vec!["effect.counter".into(), "effect.sequence".into()],
            ));
            scenarios.push(build_scenario(
                card,
                format!("ability-{ability_index}-duration-expires"),
                ScenarioSetup::valid(ability_index, count),
                ScenarioAction::ActivateAndResolve {
                    mana_choice: None,
                    counter: false,
                    remove_source_before_resolution: false,
                    end_turn: true,
                },
                vec!["effect.duration".into()],
            ));
        }
    }
    scenarios
}

fn selected_cost_count(cost: &Cost) -> Option<usize> {
    match cost {
        Cost::TapSource | Cost::PayLife(_) | Cost::SacrificeSource => Some(0),
        Cost::TapPermanents { count, .. } => Some(*count),
        Cost::Composite(costs) => {
            let mut selected = 0;
            for cost in costs {
                selected = selected.max(selected_cost_count(cost)?);
            }
            Some(selected)
        }
        Cost::None
        | Cost::Mana(_)
        | Cost::Discard { .. }
        | Cost::RemoveCounters { .. }
        | Cost::DiscardSource
        | Cost::ManaReducedPerLegendaryCreature(_) => None,
        // TODO(step 3): Cost::SacrificeTarget selection count for scenarios.
        Cost::SacrificeTarget { .. } => None,
        // Crew selections are scripted by the `vehicle_historic` family.
        Cost::CrewPower(_) => None,
        // Untap selections are scripted by the `halo_fountain` family.
        Cost::UntapTappedCreatures { .. } => None,
        // Graveyard activations are scripted by the `flail_fanatic_vaultborn` family.
        Cost::ExileSourceFromGraveyard => None,
        // Loyalty activations are scripted by the `planeswalker` family.
        Cost::Loyalty(_) => None,
    }
}

fn default_mana_choice(ability: &Ability) -> Option<ColoredMana> {
    for effect in &ability.effects {
        match effect {
            Effect::AddManaAnyColor { .. } | Effect::AddManaCommanderIdentity { .. } => {
                return Some(ColoredMana::Green);
            }
            Effect::AddManaChoice { choices, .. } => {
                return choices.first().copied().and_then(colored_mana);
            }
            _ => {}
        }
    }
    None
}

fn colored_mana(symbol: ManaSymbol) -> Option<ColoredMana> {
    match symbol {
        ManaSymbol::White => Some(ColoredMana::White),
        ManaSymbol::Blue => Some(ColoredMana::Blue),
        ManaSymbol::Black => Some(ColoredMana::Black),
        ManaSymbol::Red => Some(ColoredMana::Red),
        ManaSymbol::Green => Some(ColoredMana::Green),
        ManaSymbol::Colorless => Some(ColoredMana::Colorless),
        ManaSymbol::Generic(_)
        | ManaSymbol::X
        | ManaSymbol::PhyrexianGreen
        | ManaSymbol::HybridGreenWhite => None,
    }
}

fn cost_taps_source(cost: &Cost) -> bool {
    matches!(cost, Cost::TapSource)
        || matches!(cost, Cost::Composite(costs) if costs.iter().any(cost_taps_source))
}

fn definition_scenario(card: &CardDefinition) -> Scenario {
    let definition_json = serde_json::to_string(card).unwrap();
    Scenario {
        id: "definition".into(),
        semantic_nodes: vec!["characteristics".into()],
        setup: ScenarioSetup::valid(0, 0),
        action: ScenarioAction::Definition,
        expected: ScenarioSnapshot {
            activation_error: None,
            stack_depth: 0,
            tapped_count: 0,
            mana: vec![],
            hand_cards: 0,
            library_cards: 0,
            attempted_empty_draw: false,
            life_totals: vec![],
            poison_counters: vec![],
            source_present: false,
            source_counters: None,
            source_has_trample: None,
            turn: 0,
            events: vec![],
            definition_json: Some(definition_json),
            permanent_card_types: vec![],
            permanent_subtypes: vec![],
            permanent_power: None,
            permanent_toughness: None,
            permanent_indestructible: None,
            permanent_haste: None,
            permanent_flying: None,
            permanent_reach: None,
            permanent_trample: None,
            permanent_first_strike: None,
            permanent_double_strike: None,
            permanent_vigilance: None,
            permanent_toxic: None,
            permanent_hexproof: None,
            permanent_protection_from: None,
            blocking_legal: None,
            permanent_combat_damage_draw: None,
            search_game_json: None,
            attack_legal: None,
            restricted_mana: 0,
        },
    }
}

fn build_scenario(
    reference: &CardDefinition,
    id: String,
    setup: ScenarioSetup,
    action: ScenarioAction,
    semantic_nodes: Vec<String>,
) -> Scenario {
    let expected = execute(reference, &setup, &action);
    Scenario {
        id,
        semantic_nodes,
        setup,
        action,
        expected,
    }
}

pub fn execute(
    card: &CardDefinition,
    setup: &ScenarioSetup,
    action: &ScenarioAction,
) -> ScenarioSnapshot {
    if let ScenarioAction::UntapStep { case } = action {
        return execute_untap_step(card, case);
    }
    if let ScenarioAction::CastingCost { case } = action {
        return execute_casting_cost(card, case);
    }
    if let ScenarioAction::LandPlays { case } = action {
        return execute_land_plays(card, case);
    }
    if matches!(action, ScenarioAction::Definition) {
        return definition_scenario(card).expected;
    }
    if let ScenarioAction::SelfEntry { case } = action {
        return execute_entry(card, case);
    }
    if let ScenarioAction::LibrarySearch { case } = action {
        return execute_library_search(card, setup, case);
    }
    if let ScenarioAction::CheckStaticAnimation { case } = action {
        return execute_static_animation(card, *case);
    }
    if let ScenarioAction::CheckSourceKeyword { case } = action {
        return execute_source_keyword(card, *case);
    }
    if let ScenarioAction::ActivatedEffect { case } = action {
        return activated::execute(card, case);
    }
    if let ScenarioAction::TriggeredStep { case } = action {
        return triggered::execute(card, case);
    }
    if let ScenarioAction::EntersTrigger { case } = action {
        return entered::execute(card, case);
    }
    if let ScenarioAction::Uprising { case } = action {
        return uprising::execute(card, case);
    }
    if let ScenarioAction::Metalcraft { case } = action {
        return metalcraft::execute(card, case);
    }
    if let ScenarioAction::Costed { case } = action {
        return tokens::execute(card, case);
    }
    if let ScenarioAction::Stash { case } = action {
        return stash::execute(card, case);
    }
    if let ScenarioAction::EtbDraw { case } = action {
        return etb_draw::execute(card, case);
    }
    if let ScenarioAction::XCost { case } = action {
        return xcost::execute(card, case);
    }
    if let ScenarioAction::EntryStatics { case } = action {
        return statics::execute(card, case);
    }
    if let ScenarioAction::CdaPowerToughness { case } = action {
        return cda::execute(card, case);
    }
    if let ScenarioAction::ConditionalMana { case } = action {
        return conditional_mana::execute(card, case);
    }
    if let ScenarioAction::Spell { case } = action {
        return spells::execute(card, case);
    }
    if let ScenarioAction::PhaseChannelAura { case } = action {
        return phase_channel_aura::execute(card, case);
    }
    if let ScenarioAction::LandTriggerOverload { case } = action {
        return land_trigger_overload::execute(card, case);
    }
    if let ScenarioAction::VehicleHistoric { case } = action {
        return vehicle_historic::execute(card, case);
    }
    if let ScenarioAction::CubeRings { case } = action {
        return cube_rings::execute(card, case);
    }
    if let ScenarioAction::Lands { case } = action {
        return lands::execute(card, case);
    }
    if let ScenarioAction::UpkeepDraw { case } = action {
        return upkeep_draw::execute(card, case);
    }
    if let ScenarioAction::AltCostModal { case } = action {
        return alt_cost_modal::execute(card, case);
    }
    if let ScenarioAction::RandomSpells { case } = action {
        return random_spells::execute(card, case);
    }
    if let ScenarioAction::PortalKeyForge { case } = action {
        return portal_key_forge::execute(card, case);
    }
    if let ScenarioAction::FlailFanaticVaultborn { case } = action {
        return flail_fanatic_vaultborn::execute(card, case);
    }
    if let ScenarioAction::TwoFaced { case } = action {
        return two_faced::execute(card, case);
    }
    if let ScenarioAction::RingCarnosaur { case } = action {
        return ring_carnosaur::execute(card, case);
    }
    if let ScenarioAction::Hanweir { case } = action {
        return hanweir::execute(card, case);
    }
    if let ScenarioAction::EtaliSaga { case } = action {
        return etali_saga::execute(card, case);
    }
    if let ScenarioAction::Planeswalker { case } = action {
        return planeswalker::execute(card, case);
    }
    if let ScenarioAction::ActivateWithHaste { mana_choice } = action {
        let mut with_haste = card.clone();
        with_haste
            .abilities
            .push(static_keyword_ability(Keyword::Haste));
        return execute(
            &with_haste,
            setup,
            &ScenarioAction::ActivateOnly {
                mana_choice: *mana_choice,
            },
        );
    }

    let mut state = GameState::new(setup.player_count);
    state.players[0].library_cards = setup.library_cards;
    state.players[0].life = setup.controller_life;
    for player in &setup.eliminated_players {
        state
            .game
            .player_mut(game::PlayerId::new(*player as u32))
            .expect("scenario elimination references a registered player")
            .eliminated = true;
    }
    state.players[0].commander_colors = setup.commander_colors.clone();
    state.modifiers.named_activated_abilities_prohibited = setup.pithing_needle;
    state.modifiers.source_abilities_removed = setup.abilities_removed;
    state.modifiers.prevent_counters = setup.prevent_counters;
    state.modifiers.replace_draw = setup.replace_draw;
    if setup.source_present {
        let mut source = Permanent::token(1, 0, setup.source_controller);
        source.token = false;
        source.card_types = card.card_types.clone();
        source.subtypes = card.subtypes.clone();
        source.power = card.power;
        source.toughness = card.toughness;
        source.tapped = setup.source_tapped;
        source.summoning_sick = setup.source_summoning_sick;
        state.permanents.insert(1, source);
    }
    for offset in 0..setup.qualifying_tokens {
        let id = 10 + offset as u32;
        let mut permanent = Permanent::token(id, 0, setup.selected_controller);
        permanent.token = setup.selected_are_tokens;
        permanent.tapped = setup.tapped_selected;
        permanent.summoning_sick = setup.selected_summoning_sick;
        permanent.shroud = setup.selected_shroud;
        permanent.hexproof = setup.selected_hexproof;
        state.permanents.insert(id, permanent);
    }

    if let ScenarioAction::TapSource {
        repeat,
        counter,
        remove_before_resolution,
    } = action
    {
        state.tap_permanent(card, 1).unwrap();
        if *repeat {
            state.tap_permanent(card, 1).unwrap();
        }
        if *counter && !state.stack.is_empty() {
            state.counter_top().unwrap();
        }
        if *remove_before_resolution {
            state.permanents.remove(&1);
        }
        while !state.stack.is_empty() {
            state.resolve_top(None).unwrap();
        }
    }
    let activation = if matches!(action, ScenarioAction::TapSource { .. }) {
        Ok(())
    } else {
        // TODO(step 5/6): scenario targets; no scenario chooses targets yet.
        state.can_activate(card, setup.ability_index, 0, &setup.selected, &[])
    };
    let mut action_error = activation.clone().err();
    if let ScenarioAction::ActivateAndResolve {
        mana_choice,
        counter,
        remove_source_before_resolution,
        end_turn,
    } = action
        && activation.is_ok()
    {
        match state.activate(
            card,
            setup.ability_index,
            0,
            1,
            &setup.selected,
            // TODO(step 5/6): scenario targets.
            &[],
            *mana_choice,
        ) {
            Ok(()) => {
                if *counter && !state.stack.is_empty() {
                    state.counter_top().unwrap();
                } else if !state.stack.is_empty() {
                    if *remove_source_before_resolution {
                        state.permanents.remove(&1);
                    }
                    state.resolve_top(*mana_choice).unwrap();
                }
                if *end_turn {
                    state.end_turn();
                }
            }
            Err(error) => action_error = Some(error),
        }
    }
    if let ScenarioAction::ActivateOnly { mana_choice } = action
        && activation.is_ok()
        && let Err(error) = state.activate(
            card,
            setup.ability_index,
            0,
            1,
            &setup.selected,
            // TODO(step 5/6): scenario targets.
            &[],
            *mana_choice,
        )
    {
        action_error = Some(error);
    }

    let characteristics = state.permanents.contains_key(&1).then(|| {
        state
            .permanent_characteristics(card, 1, 1)
            .expect("scenario source characteristics")
    });
    snapshot(&state, action_error, characteristics.as_ref())
}

fn static_keyword_ability(keyword: Keyword) -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::StaticSourceKeyword { keyword }],
    }
}

fn execute_source_keyword(card: &CardDefinition, case: SourceKeywordCase) -> ScenarioSnapshot {
    let mut state = GameState::new(2);
    let mut source = Permanent::token(1, 0, 0);
    source.card_types = card.card_types.clone();
    source.subtypes = card.subtypes.clone();
    source.power = card.power;
    source.toughness = card.toughness;
    source.summoning_sick = true;
    if matches!(case, SourceKeywordCase::WithCounters) {
        source.plus_one_counters = 2;
    }
    state.permanents.insert(1, source);
    state.permanents.insert(10, Permanent::token(10, 1, 1));
    state.modifiers.source_abilities_removed = matches!(case, SourceKeywordCase::AbilitiesRemoved);
    if matches!(case, SourceKeywordCase::OffTurn) {
        state.active_player = 1;
    }
    let mut other = card.clone();
    other.abilities.clear();
    let keyword = match case {
        SourceKeywordCase::FlyingBlocker | SourceKeywordCase::FlyingAttacker => {
            Some(Keyword::Flying)
        }
        SourceKeywordCase::ReachBlocker | SourceKeywordCase::ReachAttacker => Some(Keyword::Reach),
        SourceKeywordCase::BlockerAbilitiesRemoved => Some(Keyword::Reach),
        _ => None,
    };
    if let Some(keyword) = keyword {
        other.abilities.push(static_keyword_ability(keyword));
    }
    if matches!(case, SourceKeywordCase::BlockerAbilitiesRemoved) {
        state.modifiers.abilities_removed_from.insert(10);
    }
    let blocker = state
        .permanents
        .get_mut(&10)
        .expect("scenario blocker exists");
    match case {
        SourceKeywordCase::TappedBlocker => blocker.tapped = true,
        SourceKeywordCase::SickBlocker => blocker.summoning_sick = true,
        SourceKeywordCase::SameController => blocker.controller = 0,
        SourceKeywordCase::NoncreatureBlocker => blocker.card_types = vec![CardType::Artifact],
        _ => {}
    }
    let reverse = matches!(
        case,
        SourceKeywordCase::GroundAttacker
            | SourceKeywordCase::FlyingAttacker
            | SourceKeywordCase::ReachAttacker
    );
    let (attacker, blocker) = if reverse { (10, 1) } else { (1, 10) };
    if matches!(case, SourceKeywordCase::SourceAbsent) {
        state.permanents.remove(&1);
    }
    let sources = [(1, card), (10, &other)];
    let observed = if matches!(
        case,
        SourceKeywordCase::OtherPermanent | SourceKeywordCase::SourceAbsent
    ) {
        10
    } else {
        1
    };
    let characteristics = state
        .characteristics_for(&sources, observed)
        .expect("keyword scenario characteristics");
    let mut result = snapshot(&state, None, Some(&characteristics));
    match state.can_block(&sources, attacker, blocker) {
        Ok(legal) => result.blocking_legal = Some(legal),
        Err(error) => result.activation_error = Some(format!("{error:?}")),
    }
    result
}

fn execute_static_animation(card: &CardDefinition, case: StaticAnimationCase) -> ScenarioSnapshot {
    let mut state = GameState::new(2);
    if !matches!(case, StaticAnimationCase::SourceAbsent) {
        state.permanents.insert(1, Permanent::token(1, 0, 0));
    }
    let (card_type, mana_value, controller) = match case {
        StaticAnimationCase::QualifyingEnchantment | StaticAnimationCase::Aura => {
            (CardType::Enchantment, 4, 0)
        }
        StaticAnimationCase::LowManaValue => (CardType::Artifact, 3, 0),
        StaticAnimationCase::OpponentControlled => (CardType::Artifact, 4, 1),
        _ => (CardType::Artifact, 4, 0),
    };
    let mut permanent = Permanent::noncreature(10, controller, controller, card_type, mana_value);
    if matches!(case, StaticAnimationCase::QualifyingArtifactWithCounters) {
        permanent.plus_one_counters = 2;
    }
    if matches!(case, StaticAnimationCase::SourceAbilitiesRemoved) {
        state.modifiers.source_abilities_removed = true;
    }
    match case {
        StaticAnimationCase::Equipment => permanent.subtypes.push(Subtype::Equipment),
        StaticAnimationCase::Aura => permanent.subtypes.push(Subtype::Aura),
        _ => {}
    }
    state.permanents.insert(10, permanent);
    if matches!(case, StaticAnimationCase::OffTurn) {
        state.active_player = 1;
    }
    if matches!(case, StaticAnimationCase::CombatDamage) {
        state
            .deal_combat_damage_to_player(card, 1, 10)
            .expect("qualifying static-animation combat trigger resolves");
    }
    let characteristics = state.permanent_characteristics(card, 1, 10).ok();
    snapshot(&state, None, characteristics.as_ref())
}

fn snapshot(
    state: &GameState,
    error: Option<EngineError>,
    characteristics: Option<&PermanentCharacteristics>,
) -> ScenarioSnapshot {
    let source = state.permanents.get(&1);
    ScenarioSnapshot {
        activation_error: error.map(|error| format!("{error:?}")),
        stack_depth: state.stack.len(),
        tapped_count: state
            .permanents
            .values()
            .filter(|permanent| permanent.tapped)
            .count(),
        mana: state.players[0]
            .mana
            .iter()
            .map(|(color, amount)| (*color, *amount))
            .collect(),
        hand_cards: state.players[0].hand_cards,
        library_cards: state.players[0].library_cards,
        attempted_empty_draw: state.players[0].attempted_empty_draw,
        life_totals: state.players.iter().map(|player| player.life).collect(),
        poison_counters: if state.definitions.is_empty() {
            vec![]
        } else {
            (0..state.players.len())
                .filter_map(|index| {
                    state
                        .game
                        .player(crate::game::PlayerId::new(index as u32))
                        .ok()
                        .map(|player| player.poison)
                })
                .collect()
        },
        source_present: source.is_some(),
        source_counters: source.map(|permanent| permanent.plus_one_counters),
        source_has_trample: source.map(|permanent| permanent.trample_until_turn.is_some()),
        turn: state.turn,
        events: state.events.clone(),
        definition_json: None,
        permanent_card_types: characteristics
            .map(|value| value.card_types.clone())
            .unwrap_or_default(),
        permanent_subtypes: characteristics
            .map(|value| value.subtypes.clone())
            .unwrap_or_default(),
        permanent_power: characteristics.map(|value| value.power),
        permanent_toughness: characteristics.map(|value| value.toughness),
        permanent_indestructible: characteristics.map(|value| value.indestructible),
        permanent_haste: characteristics.map(|value| value.haste),
        permanent_flying: characteristics.map(|value| value.flying),
        permanent_reach: characteristics.map(|value| value.reach),
        permanent_trample: characteristics.map(|value| value.trample),
        permanent_first_strike: characteristics.map(|value| value.first_strike),
        permanent_double_strike: characteristics.map(|value| value.double_strike),
        permanent_vigilance: characteristics.map(|value| value.vigilance),
        permanent_toxic: characteristics.map(|value| value.toxic),
        permanent_hexproof: characteristics.map(|value| value.hexproof),
        permanent_protection_from: characteristics.map(|value| value.protection_from.clone()),
        blocking_legal: None,
        permanent_combat_damage_draw: characteristics.map(|value| value.combat_damage_draw),
        search_game_json: (!state.definitions.is_empty()).then(|| search_game_snapshot(state)),
        attack_legal: None,
        restricted_mana: state.players[0].restricted_mana,
    }
}

fn search_game_snapshot(state: &GameState) -> String {
    let cards = state
        .definitions
        .keys()
        .map(|id| {
            (
                *id,
                state.game.card(*id).expect("registered card"),
                state.game.zone_of(*id).expect("registered zone"),
                state.game.object(*id).expect("registered object"),
            )
        })
        .collect::<Vec<_>>();
    let mut zones = vec![
        game::Zone::Battlefield,
        game::Zone::Exile,
        game::Zone::Stack,
    ];
    let mut players = Vec::new();
    for index in 0..state.players.len() {
        let player = game::PlayerId::new(index as u32);
        zones.extend([
            game::Zone::Library(player),
            game::Zone::Hand(player),
            game::Zone::Graveyard(player),
            game::Zone::Command(player),
        ]);
        players.push((
            player,
            state.game.player(player).expect("registered player"),
        ));
    }
    let zones = zones
        .into_iter()
        .map(|zone| (zone, state.game.cards_in(zone)))
        .collect::<Vec<_>>();
    // Tokens have synthetic definitions: record them so a token's name, types, colors, P/T,
    // and keywords are part of the observed game (omitted when there are none, keeping the
    // snapshot shape of token-free scenarios unchanged).
    let tokens = &state.token_definitions;
    if tokens.is_empty() {
        serde_json::to_string(&(cards, zones, players, &state.game.rng, &state.game.turn))
    } else {
        serde_json::to_string(&(
            cards,
            zones,
            players,
            &state.game.rng,
            &state.game.turn,
            tokens,
        ))
    }
    .expect("search snapshot serialization")
}

fn search_card(
    name: &str,
    card_types: Vec<CardType>,
    basic: bool,
    subtypes: Vec<Subtype>,
) -> CardDefinition {
    CardDefinition {
        name: name.into(),
        mana_cost: vec![],
        supertypes: if basic {
            vec![crate::ir::Supertype::Basic]
        } else {
            vec![]
        },
        card_types,
        subtypes,
        power: 0,
        toughness: 0,
        abilities: vec![],
        other_face: None,
    }
}

fn generate_untap_step_scenarios(card: &CardDefinition) -> Vec<Scenario> {
    use game::UntapRestriction;
    if !card
        .abilities
        .iter()
        .flat_map(|ability| &ability.effects)
        .any(|effect| matches!(effect, Effect::UntapDuringUntapStep { .. }))
    {
        return vec![];
    }
    let mut cases = vec![];
    for controller in 0..4 {
        let base = UntapStepScenario {
            controller,
            active: (controller + 1) % 4,
            copies: 1,
            target_controller: controller,
            target_type: CardType::Artifact,
            restriction: None,
            abilities_removed: false,
            departed: false,
            wrong_step: false,
            stack_pending: false,
            repeat: false,
            changed_types: false,
            target_ready: false,
            source_eliminated: false,
            stun: 0,
        };
        for active in 0..4 {
            for copies in 0..=2 {
                for target_type in [
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Land,
                    CardType::Enchantment,
                ] {
                    for restriction in [
                        None,
                        Some(UntapRestriction::DuringControllerUntapStep),
                        Some(UntapRestriction::DuringAnyUntapStep),
                        Some(UntapRestriction::Never),
                    ] {
                        let mut case = base.clone();
                        case.active = active;
                        case.copies = copies;
                        case.target_type = target_type;
                        case.restriction = restriction;
                        cases.push((format!("controller-{controller}-active-{active}-copies-{copies}-{target_type:?}-{restriction:?}"), case));
                    }
                }
            }
        }
        for suffix in [
            "removed",
            "departed",
            "other-target-controller",
            "wrong-step",
            "pending-stack",
            "repeat",
            "changed-types",
            "target-ready",
            "source-eliminated",
        ] {
            let mut case = base.clone();
            match suffix {
                "removed" => case.abilities_removed = true,
                "departed" => case.departed = true,
                "other-target-controller" => case.target_controller = (controller + 2) % 4,
                "wrong-step" => case.wrong_step = true,
                "pending-stack" => case.stack_pending = true,
                "repeat" => case.repeat = true,
                "changed-types" => case.changed_types = true,
                "target-ready" => case.target_ready = true,
                "source-eliminated" => case.source_eliminated = true,
                _ => unreachable!(),
            }
            cases.push((format!("controller-{controller}-{suffix}"), case));
        }
        for copies in 1..=3 {
            for stun in [0, 1, 3] {
                let mut case = base.clone();
                case.copies = copies;
                case.stun = stun;
                cases.push((
                    format!("controller-{controller}-copies-{copies}-stun-{stun}"),
                    case,
                ));
            }
        }
        let mut ready = base.clone();
        ready.target_ready = true;
        ready.stun = 1;
        cases.push((format!("controller-{controller}-ready-stun"), ready));
    }
    cases
        .into_iter()
        .map(|(suffix, case)| {
            build_scenario(
                card,
                format!("untap-step-{suffix}"),
                ScenarioSetup::valid(0, 0),
                ScenarioAction::UntapStep { case },
                vec![
                    "effect.untap-step".into(),
                    "controller.not-owner".into(),
                    "filter.artifact".into(),
                    "timing.other-untap".into(),
                    "restriction.untap".into(),
                    "duration.battlefield".into(),
                    "untap.idempotent".into(),
                ],
            )
        })
        .collect()
}

fn execute_untap_step(card: &CardDefinition, case: &UntapStepScenario) -> ScenarioSnapshot {
    let player = |index| game::PlayerId::new(index as u32);
    let mut state = GameState::new(4);
    state.game.turn.active_player = player(case.active);
    state.game.turn.step = if case.wrong_step {
        game::Step::Upkeep
    } else {
        game::Step::Untap
    };
    for _ in 0..case.copies {
        let source = state
            .register_card(card.clone(), 0, game::Zone::Battlefield)
            .unwrap();
        let object = state.game.object_mut(source).unwrap();
        object.controller = player(case.controller);
        object.tapped = true;
        object.abilities_removed = case.abilities_removed;
        if case.departed {
            state.game.move_card(source, game::Zone::Exile).unwrap();
        }
    }
    let definition = match case.target_type {
        CardType::Artifact => crate::generated::sol_ring::definition(),
        CardType::Creature => crate::generated::birds_of_paradise::definition(),
        CardType::Land => crate::generated::forest::definition(),
        CardType::Enchantment => crate::generated::exploration::definition(),
        _ => unreachable!(),
    }
    .clone();
    let target = state
        .register_card(definition, case.target_controller, game::Zone::Battlefield)
        .unwrap();
    let object = state.game.object_mut(target).unwrap();
    object.tapped = !case.target_ready;
    if let Some(restriction) = case.restriction {
        object.untap_restrictions.insert(restriction);
    }
    if case.changed_types {
        object.card_types_override = Some(vec![CardType::Land]);
    }
    if case.stun > 0 {
        state.game.add_counter(target, "stun", case.stun).unwrap();
    }
    if case.source_eliminated {
        state
            .game
            .player_mut(player(case.controller))
            .unwrap()
            .eliminated = true;
    }
    if case.stack_pending {
        state
            .register_card(
                crate::generated::exploration::definition().clone(),
                case.active,
                game::Zone::Stack,
            )
            .unwrap();
    }
    let mut error = state.perform_untap_step().err();
    if error.is_none() && case.repeat {
        state.game.set_tapped(target, true).unwrap();
        error = state.perform_untap_step().err();
    }
    snapshot(&state, error, None)
}

fn generate_casting_cost_scenarios(card: &CardDefinition) -> Vec<Scenario> {
    if !card
        .abilities
        .iter()
        .flat_map(|ability| &ability.effects)
        .any(|effect| matches!(effect, Effect::ReduceSpellGenericCost { .. }))
    {
        return vec![];
    }
    let mut cases = vec![];
    for caster in 0..4 {
        let base = CastingCostScenario {
            caster,
            source_controller: caster,
            copies: 1,
            abilities_removed: false,
            departed: false,
            source_stack: false,
            spell_type: CardType::Artifact,
            generic: 2,
            decline: false,
            commander_casts: None,
        };
        for copies in 0..=3 {
            for spell_type in [
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
                CardType::Instant,
                CardType::Sorcery,
            ] {
                for generic in [0, 1, 2, 7] {
                    for decline in [false, true] {
                        let mut case = base.clone();
                        case.copies = copies;
                        case.spell_type = spell_type;
                        case.generic = generic;
                        case.decline = decline;
                        cases.push((format!("caster-{caster}-copies-{copies}-{spell_type:?}-generic-{generic}-decline-{decline}"), case));
                    }
                }
            }
        }
        for suffix in [
            "other-controller",
            "abilities-removed",
            "departed",
            "source-stack",
            "commander-tax-two",
            "commander-tax-four",
        ] {
            let mut case = base.clone();
            match suffix {
                "other-controller" => case.source_controller = (caster + 1) % 4,
                "abilities-removed" => case.abilities_removed = true,
                "departed" => case.departed = true,
                "source-stack" => case.source_stack = true,
                "commander-tax-two" => case.commander_casts = Some(1),
                "commander-tax-four" => case.commander_casts = Some(2),
                _ => unreachable!(),
            }
            cases.push((format!("caster-{caster}-{suffix}"), case));
        }
    }
    cases
        .into_iter()
        .map(|(suffix, case)| {
            build_scenario(
                card,
                format!("casting-cost-{suffix}"),
                ScenarioSetup::valid(0, 0),
                ScenarioAction::CastingCost { case },
                vec![
                    "effect.spell-cost-reduction".into(),
                    "controller.not-owner".into(),
                    "filter.spell-type".into(),
                    "cost.generic-only".into(),
                    "cost.optional-choice".into(),
                    "cost.commander-tax".into(),
                    "duration.battlefield".into(),
                ],
            )
        })
        .collect()
}

fn execute_casting_cost(card: &CardDefinition, case: &CastingCostScenario) -> ScenarioSnapshot {
    let player = |index| game::PlayerId::new(index as u32);
    let mut state = GameState::new(4);
    for _ in 0..case.copies {
        let source = state
            .register_card(
                card.clone(),
                0,
                if case.source_stack {
                    game::Zone::Stack
                } else {
                    game::Zone::Battlefield
                },
            )
            .unwrap();
        let object = state.game.object_mut(source).unwrap();
        object.controller = player(case.source_controller);
        object.abilities_removed = case.abilities_removed;
        if case.departed {
            state.game.move_card(source, game::Zone::Exile).unwrap();
        }
    }
    let commander = case.commander_casts.is_some();
    let caster = player(case.caster);
    let mut spell = crate::generated::forest::definition().clone();
    spell.name = "Cost test spell".into();
    spell.card_types = vec![case.spell_type];
    spell.subtypes.clear();
    spell.supertypes.clear();
    spell.abilities.clear();
    spell.mana_cost = vec![
        ManaSymbol::Generic(case.generic),
        ManaSymbol::Green,
        ManaSymbol::Colorless,
    ];
    let target = state
        .register_card_with_commander(
            spell,
            case.caster,
            if commander {
                game::Zone::Command(caster)
            } else {
                game::Zone::Hand(caster)
            },
            commander,
        )
        .unwrap();
    for _ in 0..case.commander_casts.unwrap_or(0) {
        state.game.cast_commander(target, caster).unwrap();
        state
            .game
            .move_card(target, game::Zone::Command(caster))
            .unwrap();
    }
    let choice = if case.decline {
        game::CostReductionChoice::Decline
    } else {
        game::CostReductionChoice::Maximum
    };
    let cost = state
        .game
        .casting_cost(target, caster, &state.definitions, &choice);
    let mut result = match cost {
        Ok(cost) => {
            let mut result = snapshot(&state, None, None);
            result.search_game_json = Some(
                serde_json::to_string(&(
                    search_game_snapshot(&state),
                    cost.symbols,
                    cost.additional_generic,
                ))
                .unwrap(),
            );
            result
        }
        Err(error) => snapshot(&state, Some(EngineError::Game(error)), None),
    };
    result.hand_cards = usize::from(!commander);
    result
}

fn generate_land_play_scenarios(card: &CardDefinition) -> Vec<Scenario> {
    if !card
        .abilities
        .iter()
        .flat_map(|ability| &ability.effects)
        .any(|effect| matches!(effect, Effect::AdditionalLandPlays { .. }))
    {
        return vec![];
    }
    let mut cases = vec![];
    for controller in 0..4 {
        let base = LandPlayScenario {
            controller,
            source_controller: controller,
            source_owner: 0,
            copies: 1,
            abilities_removed: false,
            departed: false,
            plays_used: 0,
            own_turn: true,
            main_phase: true,
            stack_empty: true,
        };
        for copies in 0..=3 {
            for plays_used in 0..=3 {
                let mut case = base.clone();
                case.copies = copies;
                case.plays_used = plays_used;
                cases.push((
                    format!("controller-{controller}-copies-{copies}-used-{plays_used}"),
                    case,
                ));
            }
        }
        for suffix in [
            "other-controller",
            "abilities-removed",
            "departed",
            "opponent-turn",
            "combat",
            "pending-spell",
        ] {
            let mut case = base.clone();
            match suffix {
                "other-controller" => case.source_controller = (controller + 1) % 4,
                "abilities-removed" => case.abilities_removed = true,
                "departed" => case.departed = true,
                "opponent-turn" => case.own_turn = false,
                "combat" => case.main_phase = false,
                "pending-spell" => case.stack_empty = false,
                _ => unreachable!(),
            }
            cases.push((format!("controller-{controller}-{suffix}"), case));
        }
    }
    cases
        .into_iter()
        .map(|(suffix, case)| {
            build_scenario(
                card,
                format!("additional-land-{suffix}"),
                ScenarioSetup::valid(0, 0),
                ScenarioAction::LandPlays { case },
                vec![
                    "effect.additional-land-plays".into(),
                    "controller.not-owner".into(),
                    "duration.battlefield".into(),
                    "land-play.count".into(),
                    "land-play.timing".into(),
                ],
            )
        })
        .collect()
}

fn execute_land_plays(card: &CardDefinition, case: &LandPlayScenario) -> ScenarioSnapshot {
    let player = |index| game::PlayerId::new(index as u32);
    let mut state = GameState::new(4);
    state.game.turn.active_player = player(if case.own_turn {
        case.controller
    } else {
        (case.controller + 1) % 4
    });
    state.game.turn.phase = if case.main_phase {
        game::Phase::PrecombatMain
    } else {
        game::Phase::Combat
    };
    state.game.turn.step = if case.main_phase {
        game::Step::Main
    } else {
        game::Step::BeginCombat
    };
    state
        .game
        .player_mut(player(case.controller))
        .unwrap()
        .land_plays_used = case.plays_used;
    for _ in 0..case.copies {
        let source = state
            .register_card(card.clone(), case.source_owner, game::Zone::Battlefield)
            .unwrap();
        let object = state.game.object_mut(source).unwrap();
        object.controller = player(case.source_controller);
        object.abilities_removed = case.abilities_removed;
        if case.departed {
            state.game.move_card(source, game::Zone::Exile).unwrap();
        }
    }
    if !case.stack_empty {
        state
            .game
            .register_card(
                "Pending spell",
                player(case.controller),
                game::Zone::Stack,
                false,
            )
            .unwrap();
    }
    let mut lands = vec![];
    for _ in 0..3 {
        lands.push(
            state
                .register_card(
                    crate::generated::forest::definition().clone(),
                    case.controller,
                    game::Zone::Hand(player(case.controller)),
                )
                .unwrap(),
        );
    }
    let mut error = None;
    for land in lands {
        if let Err(failure) = state.play_land(land, case.controller, game::EntryChoice::FirstLegal)
        {
            error = Some(failure);
            break;
        }
    }
    let mut result = snapshot(&state, error, None);
    result.hand_cards = state
        .game
        .cards_in(game::Zone::Hand(player(case.controller)))
        .len();
    result
}

fn generate_entry_scenarios(card: &CardDefinition) -> Vec<Scenario> {
    if !card.abilities.iter().any(|ability| {
        ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::SelfEntry { .. }))
    }) {
        return vec![];
    }
    let optional_discard = card.abilities.iter().any(|ability| {
        ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::SelfEntry {
                    replacement: crate::ir::EntryReplacement::OptionalDiscard { .. }
                }
            )
        })
    });
    let base = EntryScenario {
        players: 4,
        controller: 0,
        owner: 0,
        eliminated: vec![],
        hand_types: vec![CardType::Land, CardType::Land],
        foreign_land: true,
        selection: EntryScenarioChoice::FirstLegal,
        origin: game::Zone::Hand(game::PlayerId::new(0)),
        cast: optional_discard,
        stack_only: false,
        counter: false,
        source_departure: false,
        flicker: false,
        second_decline: false,
        forced_tapped: false,
        mana_ability: None,
        mana_choice: None,
        animate: false,
        initial_life: 40,
        life_payment_prohibited: false,
    };
    let mut cases = vec![("ordinary-entry".to_owned(), base.clone())];
    if card.abilities.iter().any(|ability| {
        ability.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::SelfEntry {
                    replacement: crate::ir::EntryReplacement::TappedUnlessPaysLife { .. }
                }
            )
        })
    }) {
        for controller in 0..4 {
            for life in [-1, 0, 1, 2, 3, 40] {
                for prohibited in [false, true] {
                    for decline in [false, true] {
                        let mut case = base.clone();
                        case.controller = controller;
                        case.initial_life = life;
                        case.life_payment_prohibited = prohibited;
                        case.origin = game::Zone::Exile;
                        case.selection = if decline {
                            EntryScenarioChoice::Decline
                        } else {
                            EntryScenarioChoice::FirstLegal
                        };
                        cases.push((
                            format!("life-{life}-controller-{controller}-prohibited-{prohibited}-decline-{decline}"),
                            case,
                        ));
                    }
                }
            }
        }
        let mut case = base.clone();
        case.initial_life = 3;
        case.flicker = true;
        cases.push(("flicker-cannot-pay-again".into(), case));
    }
    for opponents in 0..=3 {
        let mut case = base.clone();
        case.players = opponents + 1;
        case.foreign_land = opponents > 0;
        cases.push((format!("{opponents}-active-opponents"), case));
    }
    for (suffix, eliminated) in [
        ("one-eliminated", vec![3]),
        ("two-eliminated", vec![2, 3]),
        ("all-eliminated", vec![1, 2, 3]),
    ] {
        let mut case = base.clone();
        case.eliminated = eliminated;
        cases.push((suffix.into(), case));
    }
    for (suffix, controller, owner) in [("other-controller", 2, 2), ("borrowed-source", 2, 0)] {
        let mut case = base.clone();
        case.controller = controller;
        case.owner = owner;
        case.origin = game::Zone::Exile;
        case.cast = false;
        cases.push((suffix.into(), case.clone()));
        case.selection = EntryScenarioChoice::Decline;
        cases.push((format!("{suffix}-decline"), case.clone()));
        case.selection = EntryScenarioChoice::FirstLegal;
        case.eliminated = vec![0, 1];
        cases.push((format!("{suffix}-elimination"), case));
    }
    for (suffix, zone) in [
        ("from-exile", game::Zone::Exile),
        (
            "from-graveyard",
            game::Zone::Graveyard(game::PlayerId::new(0)),
        ),
        ("from-library", game::Zone::Library(game::PlayerId::new(0))),
        ("from-command", game::Zone::Command(game::PlayerId::new(0))),
    ] {
        let mut case = base.clone();
        case.origin = zone;
        case.cast = false;
        cases.push((suffix.into(), case));
    }
    if optional_discard {
        for (suffix, selection, hand_types) in [
            (
                "graveyard-entry-declined",
                EntryScenarioChoice::Decline,
                vec![CardType::Land],
            ),
            (
                "graveyard-entry-unpayable",
                EntryScenarioChoice::FirstLegal,
                vec![],
            ),
        ] {
            let mut case = base.clone();
            case.origin = game::Zone::Graveyard(game::PlayerId::new(0));
            case.cast = false;
            case.selection = selection;
            case.hand_types = hand_types;
            cases.push((suffix.into(), case));
        }
    }
    for (suffix, decline) in [("flicker-paid-again", false), ("flicker-declined", true)] {
        let mut case = base.clone();
        case.flicker = true;
        case.second_decline = decline;
        cases.push((suffix.into(), case));
    }
    let mut flicker = base.clone();
    flicker.flicker = true;
    flicker.hand_types = vec![CardType::Land];
    cases.push(("flicker-without-second-payment".into(), flicker));
    let mut tapped = base.clone();
    tapped.forced_tapped = true;
    tapped.cast = false;
    cases.push(("other-effect-forces-tapped".into(), tapped));
    if optional_discard {
        for (suffix, hand, selection) in [
            (
                "decline-with-land",
                vec![CardType::Land],
                EntryScenarioChoice::Decline,
            ),
            ("empty-hand", vec![], EntryScenarioChoice::FirstLegal),
            (
                "nonland-unpayable",
                vec![CardType::Creature],
                EntryScenarioChoice::FirstLegal,
            ),
            (
                "nonland-explicit-rejected",
                vec![CardType::Creature],
                EntryScenarioChoice::FirstCard,
            ),
            (
                "foreign-land-rejected",
                vec![CardType::Land],
                EntryScenarioChoice::ForeignCard,
            ),
            (
                "wrong-zone-rejected",
                vec![CardType::Land],
                EntryScenarioChoice::WrongZone,
            ),
            (
                "legal-selection",
                vec![CardType::Land],
                EntryScenarioChoice::FirstCard,
            ),
            (
                "first-legal-skips-nonland",
                vec![CardType::Creature, CardType::Land],
                EntryScenarioChoice::FirstLegal,
            ),
        ] {
            let mut case = base.clone();
            case.hand_types = hand;
            case.selection = selection;
            cases.push((suffix.into(), case));
        }
        for suffix in [
            "cast-on-stack-no-discard",
            "countered-no-discard",
            "departed-spell-no-entry",
        ] {
            let mut case = base.clone();
            case.stack_only = suffix == "cast-on-stack-no-discard";
            case.counter = suffix == "countered-no-discard";
            case.source_departure = suffix == "departed-spell-no-entry";
            cases.push((suffix.into(), case));
        }
    }
    for (ability_index, ability) in card
        .abilities
        .iter()
        .enumerate()
        .filter(|(_, ability)| ability.kind == AbilityKind::Mana)
    {
        let choices = if ability
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::AddManaAnyColor { .. }))
        {
            vec![
                Some(ColoredMana::White),
                Some(ColoredMana::Blue),
                Some(ColoredMana::Black),
                Some(ColoredMana::Red),
                Some(ColoredMana::Green),
                Some(ColoredMana::Colorless),
            ]
        } else {
            vec![None]
        };
        for choice in choices {
            let mut case = base.clone();
            case.mana_ability = Some(ability_index);
            case.mana_choice = choice;
            cases.push((format!("immediate-mana-{ability_index}-{choice:?}"), case));
        }
        for suffix in ["entry-tapped-cannot-pay", "animated-sick-cannot-tap"] {
            let mut case = base.clone();
            case.mana_ability = Some(ability_index);
            case.mana_choice = default_mana_choice(ability);
            case.cast = false;
            case.forced_tapped = suffix == "entry-tapped-cannot-pay";
            case.animate = suffix == "animated-sick-cannot-tap";
            cases.push((format!("{suffix}-{ability_index}"), case));
        }
    }
    cases
        .into_iter()
        .map(|(suffix, case)| {
            build_scenario(
                card,
                format!("self-entry-{suffix}"),
                ScenarioSetup::valid(0, 0),
                ScenarioAction::SelfEntry { case },
                vec![
                    "replacement.self-entry".into(),
                    "replacement.condition".into(),
                    "replacement.discard".into(),
                    "replacement.owner".into(),
                    "zone.fresh-object".into(),
                    "ability.stack".into(),
                    "ability.mana".into(),
                ],
            )
        })
        .collect()
}

fn execute_entry(card: &CardDefinition, case: &EntryScenario) -> ScenarioSnapshot {
    let player = |index: usize| game::PlayerId::new(index as u32);
    let mut state = GameState::new(case.players);
    state.players[case.controller].life = case.initial_life;
    state.game.player_mut(player(case.controller)).unwrap().life = case.initial_life;
    state
        .game
        .player_mut(player(case.controller))
        .unwrap()
        .life_payments_prohibited = case.life_payment_prohibited;
    for eliminated in &case.eliminated {
        state
            .game
            .player_mut(player(*eliminated))
            .unwrap()
            .eliminated = true;
    }
    let mut hand = Vec::new();
    for kind in &case.hand_types {
        hand.push(
            state
                .register_card(
                    search_card("Payment card", vec![*kind], false, vec![]),
                    case.controller,
                    game::Zone::Hand(player(case.controller)),
                )
                .unwrap(),
        );
    }
    let foreign = case.foreign_land.then(|| {
        state
            .register_card(
                search_card("Foreign land", vec![CardType::Land], false, vec![]),
                if case.controller == 1 { 0 } else { 1 },
                game::Zone::Hand(player(if case.controller == 1 { 0 } else { 1 })),
            )
            .unwrap()
    });
    let wrong_zone = state
        .register_card(
            search_card("Battlefield land", vec![CardType::Land], false, vec![]),
            case.controller,
            game::Zone::Battlefield,
        )
        .unwrap();
    let source = state
        .register_card_with_commander(
            card.clone(),
            case.owner,
            case.origin,
            matches!(case.origin, game::Zone::Command(_)),
        )
        .unwrap();
    if matches!(case.origin, game::Zone::Command(_)) {
        for _ in 0..3 {
            state
                .game
                .cast_commander(source, player(case.owner))
                .unwrap();
            state.game.move_card(source, case.origin).unwrap();
        }
    }
    let choice = match case.selection {
        EntryScenarioChoice::FirstLegal => game::EntryChoice::FirstLegal,
        EntryScenarioChoice::Decline => game::EntryChoice::Decline,
        EntryScenarioChoice::FirstCard => game::EntryChoice::Discard(hand[0]),
        EntryScenarioChoice::ForeignCard => game::EntryChoice::Discard(foreign.unwrap()),
        EntryScenarioChoice::WrongZone => game::EntryChoice::Discard(wrong_zone),
    };
    let mut error = None;
    if case.cast {
        if let Err(failure) = state.cast_permanent(source, case.controller) {
            error = Some(failure);
        } else if case.counter {
            error = state.counter_top().err();
        } else if !case.stack_only {
            if case.source_departure {
                state.game.move_card(source, game::Zone::Exile).unwrap();
            }
            error = state.resolve_top_with_entry_choice(choice).err();
        }
    } else {
        error = state
            .enter_battlefield(source, case.controller, choice, case.forced_tapped)
            .err();
    }
    if case.flicker && state.game.zone_of(source) == Ok(game::Zone::Battlefield) && error.is_none()
    {
        let old = state.game.object_mut(source).unwrap();
        old.tapped = true;
        old.counters.insert("+1/+1".into(), 4);
        old.marked_damage = 3;
        old.abilities_removed = true;
        state.game.move_card(source, game::Zone::Exile).unwrap();
        // Re-evaluate opponents at the second entry, not when the card was cast.
        for index in 1..case.players {
            state.game.player_mut(player(index)).unwrap().eliminated = true;
        }
        error = state
            .enter_battlefield(
                source,
                case.controller,
                if case.second_decline {
                    game::EntryChoice::Decline
                } else {
                    game::EntryChoice::FirstLegal
                },
                false,
            )
            .err();
    }
    if let Some(ability_index) = case.mana_ability
        && state.game.zone_of(source) == Ok(game::Zone::Battlefield)
        && error.is_none()
    {
        let legacy = state.registered_permanents[&source];
        if case.animate {
            state
                .permanents
                .get_mut(&legacy)
                .unwrap()
                .card_types
                .push(CardType::Creature);
        }
        error = state
            .activate(
                card,
                ability_index,
                case.controller,
                legacy,
                &[],
                // TODO(step 5/6): scenario targets.
                &[],
                case.mana_choice,
            )
            .err();
    }
    let mut result = snapshot(&state, error, None);
    result.source_present = state.game.zone_of(source) == Ok(game::Zone::Battlefield);
    if result.source_present {
        let legacy = state.registered_permanents[&source];
        let source = &state.permanents[&legacy];
        result.source_counters = Some(source.plus_one_counters);
        result.permanent_card_types = source.card_types.clone();
    }
    result.mana = state.players[case.controller]
        .mana
        .iter()
        .map(|(color, amount)| (*color, *amount))
        .collect();
    result.hand_cards = state
        .game
        .cards_in(game::Zone::Hand(player(case.controller)))
        .len();
    result
}

fn generate_library_search_scenarios(card: &CardDefinition) -> Vec<Scenario> {
    let mut scenarios = Vec::new();
    for (ability_index, ability) in card.abilities.iter().enumerate() {
        for (effect_index, effect) in ability.effects.iter().enumerate() {
            let Effect::SearchLibraryPut {
                filter,
                minimum,
                maximum,
                library_owner,
                ..
            } = effect
            else {
                continue;
            };
            // Crop Rotation's search needs its additional sacrifice cost: `spells` owns it.
            if crate::ir::is_crop_rotation_spell(ability) {
                continue;
            }
            // Claim Jumper's conditional, repeated ETB search: `entered` owns it.
            if crate::ir::is_claim_jumper_trigger(ability) {
                continue;
            }
            let legal = search_card(
                "Eligible library card",
                if filter.card_types.is_empty() {
                    vec![CardType::Land]
                } else {
                    filter.card_types.clone()
                },
                filter.basic.unwrap_or(false),
                filter
                    .subtypes_any
                    .first()
                    .cloned()
                    .map(|subtype| vec![subtype])
                    .unwrap_or_default(),
            );
            let base = LibrarySearchScenario {
                library: vec![legal.clone(); maximum.saturating_add(3)],
                choice: SearchScenarioChoice::FirstLegal,
                controller: 0,
                library_owner: 0,
                spell_owner: 0,
                stack_only: false,
                counter: false,
                source_departure: false,
                change_source_controller: false,
                land_plays_used: 0,
                late_library: false,
                foreign_library_present: true,
                protected_fixture: false,
                activation_case: None,
            };
            let mut add = |suffix: &str, case: LibrarySearchScenario| {
                scenarios.push(build_scenario(
                    card,
                    format!("ability-{ability_index}-search-{effect_index}-{suffix}"),
                    ScenarioSetup::valid(ability_index, 0),
                    ScenarioAction::LibrarySearch { case },
                    vec![
                        "effect.search-library".into(),
                        "filter.card-type".into(),
                        "filter.land-subtype".into(),
                        "filter.basic".into(),
                        "selection.search-policy".into(),
                        "effect.destination".into(),
                        "effect.shuffle".into(),
                        "effect.reveal".into(),
                        "ability.stack".into(),
                        "effect.non-targeting".into(),
                        "cost.atomic".into(),
                        "cost.pay-life".into(),
                        "cost.sacrifice-source".into(),
                        "cost.tap-source".into(),
                    ],
                ));
            };
            add("first-legal-maximum", base.clone());
            if ability.kind == AbilityKind::Activated {
                for (suffix, replacement) in [
                    (
                        "fetched-card-enters-tapped-replacement",
                        crate::ir::EntryReplacement::TappedUnless {
                            condition: crate::ir::Condition::ActiveOpponentsAtLeast(2),
                        },
                    ),
                    (
                        "fetched-card-discard-entry-replacement",
                        crate::ir::EntryReplacement::OptionalDiscard {
                            filter: crate::ir::SearchLibraryFilter {
                                card_types: vec![CardType::Land],
                                subtypes_any: vec![],
                                basic: None,
                            },
                            otherwise: crate::ir::EntryFailureDestination::OwnerGraveyard,
                        },
                    ),
                    (
                        "fetched-card-failed-entry-replacement",
                        crate::ir::EntryReplacement::OptionalDiscard {
                            filter: crate::ir::SearchLibraryFilter {
                                card_types: vec![CardType::Artifact],
                                subtypes_any: vec![],
                                basic: None,
                            },
                            otherwise: crate::ir::EntryFailureDestination::OwnerGraveyard,
                        },
                    ),
                ] {
                    let mut case = base.clone();
                    for definition in &mut case.library {
                        definition.abilities.push(Ability {
                            kind: AbilityKind::Replacement,
                            trigger: None,
                            activation_condition: None,
                            cost: Cost::None,
                            targets: vec![],
                            effects: vec![Effect::SelfEntry {
                                replacement: replacement.clone(),
                            }],
                        });
                    }
                    add(suffix, case);
                }
            }
            if ability.kind == AbilityKind::Activated {
                for (suffix, activation_case) in [
                    ("already-tapped-atomic", SearchActivationCase::Tapped),
                    (
                        "wrong-controller-atomic",
                        SearchActivationCase::WrongController,
                    ),
                    ("source-absent-atomic", SearchActivationCase::Absent),
                    ("source-wrong-zone-atomic", SearchActivationCase::WrongZone),
                    ("zero-life-atomic", SearchActivationCase::NoLife),
                    ("one-life-to-zero", SearchActivationCase::OneLife),
                    (
                        "life-payment-prohibited-atomic",
                        SearchActivationCase::LifePaymentProhibited,
                    ),
                    (
                        "sacrifice-prohibited-atomic",
                        SearchActivationCase::SacrificeProhibited,
                    ),
                    ("needle-prohibits", SearchActivationCase::Needle),
                    (
                        "abilities-removed-atomic",
                        SearchActivationCase::AbilitiesRemoved,
                    ),
                    (
                        "source-abilities-removed-atomic",
                        SearchActivationCase::SourceAbilitiesRemoved,
                    ),
                    ("summoning-sick-land", SearchActivationCase::SickLand),
                    (
                        "summoning-sick-creature-atomic",
                        SearchActivationCase::SickCreature,
                    ),
                    (
                        "summoning-sick-creature-haste",
                        SearchActivationCase::HasteCreature,
                    ),
                    (
                        "unavailable-player-atomic",
                        SearchActivationCase::UnavailablePlayer,
                    ),
                    (
                        "cannot-activate-sacrificed-source-twice",
                        SearchActivationCase::Repeat,
                    ),
                ] {
                    let mut case = base.clone();
                    case.activation_case = Some(activation_case);
                    add(suffix, case);
                }
            }
            for (suffix, choice) in [
                ("optional-decline", SearchScenarioChoice::Decline),
                ("fail-to-find-zero", SearchScenarioChoice::Select(0)),
                ("explicit-maximum", SearchScenarioChoice::Select(*maximum)),
                ("explicit-minimum", SearchScenarioChoice::Select(*minimum)),
                (
                    "too-many",
                    SearchScenarioChoice::Select(maximum.saturating_add(1)),
                ),
                ("duplicate-selection", SearchScenarioChoice::Duplicate),
                ("wrong-zone", SearchScenarioChoice::WrongZone),
                (
                    "foreign-library-selection",
                    SearchScenarioChoice::ForeignLibrary,
                ),
            ] {
                let mut case = base.clone();
                case.choice = choice;
                add(suffix, case);
            }
            if *minimum > 0 {
                let mut case = base.clone();
                case.choice = SearchScenarioChoice::Select(minimum - 1);
                add("below-minimum", case);
            }
            for (suffix, library) in [
                ("empty-library", vec![]),
                (
                    "no-match",
                    vec![
                        search_card("False match", vec![CardType::Creature], false, vec![],);
                        maximum.saturating_add(3)
                    ],
                ),
                ("one-match", vec![legal.clone()]),
                (
                    "illegal-selected-card",
                    vec![search_card(
                        "False match",
                        vec![CardType::Creature],
                        false,
                        vec![],
                    )],
                ),
            ] {
                let mut case = base.clone();
                case.library = library;
                if suffix == "illegal-selected-card" {
                    case.choice = SearchScenarioChoice::Select(1);
                }
                add(suffix, case);
            }
            for (label, subtype) in [
                ("forest", Subtype::Forest),
                ("mountain", Subtype::Mountain),
                ("plains", Subtype::Named("Plains".into())),
                ("island", Subtype::Named("Island".into())),
                ("swamp", Subtype::Named("Swamp".into())),
            ] {
                for basic in [true, false] {
                    let mut case = base.clone();
                    case.library = vec![
                        search_card(
                            &format!("Fixture {label}"),
                            vec![CardType::Land],
                            basic,
                            vec![subtype.clone()],
                        );
                        maximum.saturating_add(3)
                    ];
                    add(
                        &format!("{}-{label}", if basic { "basic" } else { "nonbasic" }),
                        case,
                    );
                }
                for basic in [true, false] {
                    let mut case = base.clone();
                    case.library = vec![
                        search_card(
                            &format!("Not a {label} land"),
                            vec![CardType::Creature],
                            basic,
                            vec![subtype.clone()],
                        );
                        maximum.saturating_add(3)
                    ];
                    add(
                        &if basic {
                            format!("nonland-{label}")
                        } else {
                            format!("nonland-{label}-nonbasic")
                        },
                        case,
                    );
                }
            }
            for (suffix, definition) in [
                (
                    "multitype-forest-mountain",
                    search_card(
                        "Dual land",
                        vec![CardType::Land],
                        false,
                        vec![Subtype::Forest, Subtype::Mountain],
                    ),
                ),
                (
                    "multitype-plains-island-swamp",
                    search_card(
                        "Triple land",
                        vec![CardType::Land],
                        false,
                        vec![
                            Subtype::Named("Plains".into()),
                            Subtype::Named("Island".into()),
                            Subtype::Named("Swamp".into()),
                        ],
                    ),
                ),
                (
                    "artifact-land",
                    search_card(
                        "Artifact land",
                        vec![CardType::Artifact, CardType::Land],
                        false,
                        legal.subtypes.clone(),
                    ),
                ),
                (
                    "basic-without-subtype",
                    search_card("Basic Wastes", vec![CardType::Land], true, vec![]),
                ),
                (
                    "name-is-not-subtype",
                    search_card(
                        "Forest Mountain Plains Island Swamp",
                        vec![CardType::Land],
                        false,
                        vec![],
                    ),
                ),
                (
                    "substring-is-not-subtype",
                    search_card(
                        "False subtype",
                        vec![CardType::Land],
                        false,
                        vec![Subtype::Named("Forestkeeper".into())],
                    ),
                ),
            ] {
                let mut case = base.clone();
                case.library = vec![definition; maximum.saturating_add(3)];
                add(suffix, case);
            }
            for suffix in [
                "spell-on-stack",
                "countered",
                "source-departure",
                "source-controller-changed",
                "opponent-spell-controller",
                "borrowed-spell-owner",
                "land-play-exhausted",
                "opponents-library-untouched",
                "controller-library-empty",
                "resolution-time-selection",
                "non-targeting",
            ] {
                let mut case = base.clone();
                match suffix {
                    "spell-on-stack" => case.stack_only = true,
                    "countered" => case.counter = true,
                    "source-departure" => case.source_departure = true,
                    "source-controller-changed" => case.change_source_controller = true,
                    "opponent-spell-controller" => {
                        case.controller = 1;
                        case.library_owner =
                            if matches!(library_owner, crate::ir::AffectedPlayer::ActivePlayer) {
                                0
                            } else {
                                1
                            };
                        case.spell_owner = 1;
                    }
                    "borrowed-spell-owner" => case.spell_owner = 1,
                    "land-play-exhausted" => case.land_plays_used = 1,
                    "controller-library-empty" => {
                        case.library_owner = 1;
                        case.foreign_library_present = false;
                    }
                    "resolution-time-selection" => case.late_library = true,
                    "non-targeting" => case.protected_fixture = true,
                    _ => {}
                }
                let suffix = if ability.kind == AbilityKind::Activated {
                    suffix.replace("spell", "ability")
                } else {
                    suffix.to_string()
                };
                add(&suffix, case);
            }
        }
    }
    scenarios
}

fn execute_library_search(
    card: &CardDefinition,
    setup: &ScenarioSetup,
    case: &LibrarySearchScenario,
) -> ScenarioSnapshot {
    let mut state = GameState::new(2);
    let player = |index: usize| game::PlayerId::new(index as u32);
    let mut library_ids = Vec::new();
    for definition in case.library.iter().filter(|_| !case.late_library) {
        library_ids.push(
            state
                .register_card(
                    definition.clone(),
                    case.library_owner,
                    game::Zone::Library(player(case.library_owner)),
                )
                .expect("valid library fixture"),
        );
    }
    let witness = search_card(
        "Other player's eligible card",
        vec![CardType::Land],
        true,
        vec![Subtype::Forest],
    );
    let foreign_definition = case
        .library
        .first()
        .cloned()
        .unwrap_or_else(|| witness.clone());
    let foreign = state
        .register_card(
            foreign_definition,
            1 - case.library_owner,
            if case.foreign_library_present {
                game::Zone::Library(player(1 - case.library_owner))
            } else {
                game::Zone::Hand(player(1 - case.library_owner))
            },
        )
        .expect("valid foreign fixture");
    let hand = state
        .register_card(
            witness.clone(),
            case.controller,
            game::Zone::Hand(player(case.controller)),
        )
        .expect("valid hand fixture");
    state
        .game
        .player_mut(player(case.controller))
        .unwrap()
        .land_plays_used = case.land_plays_used;
    let mut activation_card = card.clone();
    if matches!(
        case.activation_case,
        Some(SearchActivationCase::HasteCreature)
    ) {
        activation_card.abilities.push(Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Haste,
            }],
        });
    }
    let spell = state
        .register_card(
            activation_card.clone(),
            case.spell_owner,
            game::Zone::Hand(player(case.spell_owner)),
        )
        .expect("valid spell fixture");
    if case.protected_fixture {
        let mut protected = Permanent::token(1, case.controller, case.controller);
        protected.shroud = true;
        protected.hexproof = true;
        state.permanents.insert(1, protected);
        if card
            .card_types
            .iter()
            .any(|kind| matches!(kind, CardType::Sorcery | CardType::Instant))
        {
            state.modifiers.named_activated_abilities_prohibited = true;
        }
    }
    let is_spell = card
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Sorcery | CardType::Instant));
    let mut source_id = 1;
    if !is_spell {
        state
            .enter_battlefield(spell, case.controller, game::EntryChoice::FirstLegal, false)
            .expect("valid activated source");
        source_id = state.registered_permanents[&spell];
        let source = state.permanents.get_mut(&source_id).unwrap();
        source.shroud = case.protected_fixture;
        source.hexproof = case.protected_fixture;
        match case.activation_case {
            Some(SearchActivationCase::Tapped) => {
                source.tapped = true;
                state.game.object_mut(spell).unwrap().tapped = true;
            }
            Some(SearchActivationCase::WrongController) => {
                source.controller = 1 - case.controller;
                state.game.object_mut(spell).unwrap().controller = player(1 - case.controller);
            }
            Some(
                SearchActivationCase::SickLand
                | SearchActivationCase::SickCreature
                | SearchActivationCase::HasteCreature,
            ) => {
                source.summoning_sick = true;
                if !matches!(case.activation_case, Some(SearchActivationCase::SickLand)) {
                    source.card_types.push(CardType::Creature);
                }
            }
            _ => {}
        }
        match case.activation_case {
            Some(SearchActivationCase::Absent) => {
                state.permanents.remove(&source_id);
                state
                    .game
                    .move_card(spell, game::Zone::Graveyard(player(case.spell_owner)))
                    .unwrap();
            }
            Some(SearchActivationCase::WrongZone) => {
                state
                    .game
                    .move_card(spell, game::Zone::Hand(player(case.spell_owner)))
                    .unwrap();
            }
            Some(SearchActivationCase::NoLife | SearchActivationCase::OneLife) => {
                let life = i32::from(matches!(
                    case.activation_case,
                    Some(SearchActivationCase::OneLife)
                ));
                state.players[case.controller].life = life;
                state.game.player_mut(player(case.controller)).unwrap().life = life;
            }
            Some(SearchActivationCase::Needle) => {
                state.modifiers.named_activated_abilities_prohibited = true
            }
            Some(SearchActivationCase::LifePaymentProhibited) => {
                state
                    .game
                    .player_mut(player(case.controller))
                    .unwrap()
                    .life_payments_prohibited = true;
            }
            Some(SearchActivationCase::SacrificeProhibited) => {
                state.game.prohibited_sacrifices.insert(spell);
            }
            Some(SearchActivationCase::AbilitiesRemoved) => {
                state.modifiers.source_abilities_removed = true
            }
            Some(SearchActivationCase::SourceAbilitiesRemoved) => {
                state.modifiers.abilities_removed_from.insert(source_id);
            }
            Some(SearchActivationCase::UnavailablePlayer) => {
                state
                    .game
                    .player_mut(player(case.controller))
                    .unwrap()
                    .eliminated = true;
            }
            _ => {}
        }
    }
    let mut error = if card
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Sorcery | CardType::Instant))
    {
        state.cast_spell(spell, case.controller).err()
    } else {
        state
            .activate(
                &activation_card,
                setup.ability_index,
                case.controller,
                source_id,
                &[],
                // TODO(step 5/6): scenario targets.
                &[],
                None,
            )
            .err()
    };
    if error.is_none() && matches!(case.activation_case, Some(SearchActivationCase::Repeat)) {
        error = state
            .activate(
                &activation_card,
                setup.ability_index,
                case.controller,
                source_id,
                &[],
                // TODO(step 5/6): scenario targets.
                &[],
                None,
            )
            .err();
    }
    if error.is_none() && !case.stack_only {
        if case.late_library {
            for definition in &case.library {
                library_ids.push(
                    state
                        .register_card(
                            definition.clone(),
                            case.library_owner,
                            game::Zone::Library(player(case.library_owner)),
                        )
                        .expect("valid resolution-time fixture"),
                );
            }
        }
        if case.source_departure {
            state.permanents.remove(&source_id);
            state.game.move_card(spell, game::Zone::Exile).unwrap();
        }
        if case.change_source_controller {
            if !is_spell && state.game.zone_of(spell) != Ok(game::Zone::Battlefield) {
                state
                    .enter_battlefield(
                        spell,
                        1 - case.controller,
                        game::EntryChoice::FirstLegal,
                        false,
                    )
                    .unwrap();
            }
            if let Some(source) = state.permanents.get_mut(&source_id) {
                source.controller = 1 - case.controller;
            }
            if state.game.zone_of(spell) == Ok(game::Zone::Stack) {
                state.game.object_mut(spell).unwrap().controller = player(1 - case.controller);
            }
        }
        if case.counter {
            error = state.counter_top().err();
        } else {
            let choice = match case.choice {
                SearchScenarioChoice::FirstLegal => LibrarySearchChoice::FirstLegal,
                SearchScenarioChoice::Decline => LibrarySearchChoice::Decline,
                SearchScenarioChoice::Select(count) => {
                    LibrarySearchChoice::Select(library_ids.iter().copied().take(count).collect())
                }
                SearchScenarioChoice::Duplicate => LibrarySearchChoice::Select(
                    library_ids
                        .first()
                        .map(|id| vec![*id, *id])
                        .unwrap_or_default(),
                ),
                SearchScenarioChoice::WrongZone => LibrarySearchChoice::Select(vec![hand]),
                SearchScenarioChoice::ForeignLibrary => LibrarySearchChoice::Select(vec![foreign]),
            };
            error = state.resolve_top_with_search_choice(None, choice).err();
        }
    }
    let mut result = snapshot(&state, error, None);
    result.source_present = state.game.zone_of(spell) == Ok(game::Zone::Battlefield);
    result
}

#[cfg(test)]
pub(crate) fn test_search_effect() -> Effect {
    Effect::SearchLibraryPut {
        filter: crate::ir::SearchLibraryFilter {
            card_types: vec![CardType::Land],
            subtypes_any: vec![Subtype::Forest],
            basic: None,
        },
        minimum: 1,
        maximum: 1,
        optional: false,
        fail_to_find: true,
        tapped: true,
        reveal: true,
        shuffle: true,
        library_owner: crate::ir::AffectedPlayer::Controller,
        destination: crate::ir::Zone::Battlefield,
        destination_controller: crate::ir::AffectedPlayer::Controller,
    }
}

#[cfg(test)]
pub(crate) fn test_search_spell(effect: Effect) -> CardDefinition {
    let mut card = search_card(
        "Search fixture spell",
        vec![CardType::Sorcery],
        false,
        vec![],
    );
    card.abilities.push(Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost: crate::ir::Cost::None,
        targets: vec![],
        effects: vec![effect],
    });
    card
}

#[cfg(test)]
pub(crate) fn test_fetchlands() -> Vec<CardDefinition> {
    let named = |name: &str| Subtype::Named(name.into());
    [
        ("Arid Mesa", vec![Subtype::Mountain, named("Plains")]),
        ("Bloodstained Mire", vec![named("Swamp"), Subtype::Mountain]),
        ("Misty Rainforest", vec![Subtype::Forest, named("Island")]),
        ("Prismatic Vista", vec![]),
        ("Scalding Tarn", vec![named("Island"), Subtype::Mountain]),
        ("Verdant Catacombs", vec![named("Swamp"), Subtype::Forest]),
        ("Windswept Heath", vec![Subtype::Forest, named("Plains")]),
        ("Wooded Foothills", vec![Subtype::Mountain, Subtype::Forest]),
    ]
    .into_iter()
    .map(|(name, subtypes)| {
        let mut effect = test_search_effect();
        let Effect::SearchLibraryPut {
            filter,
            tapped,
            reveal,
            ..
        } = &mut effect
        else {
            unreachable!()
        };
        filter.card_types = if subtypes.is_empty() {
            vec![CardType::Land]
        } else {
            vec![]
        };
        filter.basic = subtypes.is_empty().then_some(true);
        filter.subtypes_any = subtypes;
        *tapped = false;
        *reveal = false;
        let mut card = search_card(name, vec![CardType::Land], false, vec![]);
        card.abilities.push(Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::Composite(vec![
                Cost::TapSource,
                Cost::PayLife(1),
                Cost::SacrificeSource,
            ]),
            targets: vec![],
            effects: vec![effect],
        });
        card
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xmage::extract_card;

    #[test]
    fn fetchland_generated_scenarios_execute_costs_stack_and_exact_eligibility() {
        for card in test_fetchlands() {
            let scenarios = generate_scenarios(&card);
            assert!(
                crate::verifier::verify_scenarios(&card, &scenarios).is_empty(),
                "{}",
                card.name
            );
            let case = |suffix: &str| {
                &scenarios
                    .iter()
                    .find(|scenario| scenario.id.ends_with(suffix))
                    .unwrap_or_else(|| panic!("{} missing {suffix}", card.name))
                    .expected
            };
            for suffix in [
                "first-legal-maximum",
                "summoning-sick-land",
                "summoning-sick-creature-haste",
                "borrowed-ability-owner",
                "source-controller-changed",
                "source-departure",
                "non-targeting",
                "resolution-time-selection",
            ] {
                let result = case(suffix);
                assert!(
                    result.activation_error.is_none(),
                    "{} {suffix}: {:?}",
                    card.name,
                    result.activation_error
                );
                assert!(result.events.iter().any(|event| matches!(event, Event::LibrarySearchResolved { selected, revealed, shuffled: true } if selected.len() == 1 && revealed.is_empty())), "{} {suffix}", card.name);
            }
            for suffix in [
                "already-tapped-atomic",
                "wrong-controller-atomic",
                "source-absent-atomic",
                "source-wrong-zone-atomic",
                "zero-life-atomic",
                "life-payment-prohibited-atomic",
                "sacrifice-prohibited-atomic",
                "needle-prohibits",
                "abilities-removed-atomic",
                "source-abilities-removed-atomic",
                "summoning-sick-creature-atomic",
                "unavailable-player-atomic",
            ] {
                let result = case(suffix);
                assert!(result.activation_error.is_some(), "{} {suffix}", card.name);
                assert!(result.events.is_empty(), "{} {suffix}", card.name);
                assert_eq!(result.stack_depth, 0, "{} {suffix}", card.name);
            }
            assert_eq!(case("one-life-to-zero").life_totals[0], 0, "{}", card.name);
            assert_eq!(
                case("fetched-card-enters-tapped-replacement").tapped_count,
                1,
                "{}",
                card.name
            );
            assert_eq!(
                case("fetched-card-discard-entry-replacement").hand_cards,
                0,
                "{}",
                card.name
            );
            assert_eq!(
                case("fetched-card-failed-entry-replacement").tapped_count,
                0,
                "{}",
                card.name
            );
            let stacked = case("ability-on-stack");
            assert_eq!(stacked.stack_depth, 1);
            assert_eq!(stacked.life_totals[0], 39);
            assert!(!stacked.source_present);
            assert!(
                !stacked
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::LibrarySearchResolved { .. }))
            );
            let countered = case("countered");
            assert_eq!(countered.life_totals[0], 39);
            assert!(countered.events.contains(&Event::AbilityCountered));
            assert!(
                !countered
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::LibrarySearchResolved { .. }))
            );
            if card.name != "Prismatic Vista" {
                let Effect::SearchLibraryPut { filter, .. } = &card.abilities[0].effects[0] else {
                    unreachable!()
                };
                let labels = |subtype: &Subtype| match subtype {
                    Subtype::Forest => "forest",
                    Subtype::Mountain => "mountain",
                    Subtype::Named(name) => match name.as_str() {
                        "Plains" => "plains",
                        "Island" => "island",
                        "Swamp" => "swamp",
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                for subtype in &filter.subtypes_any {
                    assert!(case(&format!("nonland-{}-nonbasic", labels(subtype))).events.iter().any(|event| matches!(event, Event::LibrarySearchResolved { selected, .. } if selected.len() == 1)), "{}", card.name);
                }
            }
        }
    }

    #[test]
    fn library_search_scenarios_cover_named_positive_and_negative_eligibility() {
        let card = test_search_spell(test_search_effect());
        let scenarios = generate_scenarios(&card);
        assert_eq!(scenarios.len(), 52);
        let selected = |suffix: &str| {
            let scenario = scenarios
                .iter()
                .find(|scenario| scenario.id.ends_with(suffix))
                .unwrap();
            scenario
                .expected
                .events
                .iter()
                .find_map(|event| match event {
                    Event::LibrarySearchResolved { selected, .. } => Some(selected.len()),
                    _ => None,
                })
        };
        for suffix in [
            "basic-forest",
            "nonbasic-forest",
            "multitype-forest-mountain",
            "artifact-land",
            "one-match",
            "opponent-spell-controller",
            "borrowed-spell-owner",
            "source-departure",
            "source-controller-changed",
            "land-play-exhausted",
            "resolution-time-selection",
            "non-targeting",
        ] {
            assert_eq!(selected(suffix), Some(1), "{suffix}");
        }
        for suffix in [
            "basic-mountain",
            "nonbasic-mountain",
            "basic-plains",
            "nonbasic-plains",
            "basic-island",
            "nonbasic-island",
            "basic-swamp",
            "nonbasic-swamp",
            "nonland-forest",
            "nonland-mountain",
            "nonland-plains",
            "nonland-island",
            "nonland-swamp",
            "name-is-not-subtype",
            "substring-is-not-subtype",
            "basic-without-subtype",
            "multitype-plains-island-swamp",
            "empty-library",
            "no-match",
            "fail-to-find-zero",
            "controller-library-empty",
        ] {
            assert_eq!(selected(suffix), Some(0), "{suffix}");
        }
        for suffix in [
            "too-many",
            "duplicate-selection",
            "wrong-zone",
            "foreign-library-selection",
            "illegal-selected-card",
            "optional-decline",
        ] {
            let snapshot = &scenarios
                .iter()
                .find(|scenario| scenario.id.ends_with(suffix))
                .unwrap()
                .expected;
            assert!(snapshot.activation_error.is_some(), "{suffix}");
            assert_eq!(snapshot.stack_depth, 1, "{suffix}");
        }
        assert_eq!(selected("countered"), None);
        let stack = &scenarios
            .iter()
            .find(|scenario| scenario.id.ends_with("spell-on-stack"))
            .unwrap()
            .expected;
        assert_eq!(stack.stack_depth, 1);
        assert!(stack.activation_error.is_none());
        assert_eq!(selected("spell-on-stack"), None);
    }

    #[test]
    fn basic_land_search_checks_supertype_not_name_or_subtype() {
        let mut effect = test_search_effect();
        let Effect::SearchLibraryPut { filter, .. } = &mut effect else {
            unreachable!()
        };
        filter.subtypes_any.clear();
        filter.basic = Some(true);
        let card = test_search_spell(effect);
        let scenarios = generate_scenarios(&card);
        for label in ["forest", "mountain", "plains", "island", "swamp"] {
            for (prefix, expected) in [("basic", 1), ("nonbasic", 0), ("nonland", 0)] {
                let suffix = format!("{prefix}-{label}");
                let snapshot = &scenarios
                    .iter()
                    .find(|scenario| scenario.id.ends_with(&suffix))
                    .unwrap()
                    .expected;
                assert!(
                    snapshot.events.iter().any(|event| matches!(event,
                        Event::LibrarySearchResolved { selected, .. } if selected.len() == expected
                    )),
                    "{suffix}"
                );
            }
        }
        let wastes = &scenarios
            .iter()
            .find(|scenario| scenario.id.ends_with("basic-without-subtype"))
            .unwrap()
            .expected;
        assert!(wastes.events.iter().any(|event| matches!(event,
            Event::LibrarySearchResolved { selected, .. } if selected.len() == 1
        )));
    }

    #[test]
    fn multiple_land_subtypes_are_alternatives_not_conjunctive_requirements() {
        let mut effect = test_search_effect();
        let Effect::SearchLibraryPut { filter, .. } = &mut effect else {
            unreachable!()
        };
        filter.subtypes_any = vec![Subtype::Forest, Subtype::Mountain];
        let scenarios = generate_scenarios(&test_search_spell(effect));
        for suffix in [
            "basic-forest",
            "nonbasic-forest",
            "basic-mountain",
            "nonbasic-mountain",
            "multitype-forest-mountain",
        ] {
            let result = &scenarios
                .iter()
                .find(|scenario| scenario.id.ends_with(suffix))
                .unwrap()
                .expected;
            assert!(
                result.events.iter().any(|event| matches!(event,
                    Event::LibrarySearchResolved { selected, .. } if selected.len() == 1
                )),
                "{suffix}"
            );
        }
        for suffix in [
            "basic-plains",
            "basic-island",
            "basic-swamp",
            "nonland-mountain",
        ] {
            let result = &scenarios
                .iter()
                .find(|scenario| scenario.id.ends_with(suffix))
                .unwrap()
                .expected;
            assert!(
                result.events.iter().any(|event| matches!(event,
                    Event::LibrarySearchResolved { selected, .. } if selected.is_empty()
                )),
                "{suffix}"
            );
        }
    }

    #[test]
    fn failed_find_still_shuffles_and_never_reveals_an_unselected_card() {
        let scenarios = generate_scenarios(&test_search_spell(test_search_effect()));
        for suffix in ["empty-library", "no-match", "fail-to-find-zero"] {
            let result = &scenarios
                .iter()
                .find(|scenario| scenario.id.ends_with(suffix))
                .unwrap()
                .expected;
            assert!(
                result.events.iter().any(|event| matches!(event,
                    Event::LibrarySearchResolved { selected, revealed, shuffled }
                        if selected.is_empty() && revealed.is_empty() && *shuffled
                )),
                "{suffix}"
            );
        }
        let mut effect = test_search_effect();
        let Effect::SearchLibraryPut {
            reveal,
            shuffle,
            tapped,
            ..
        } = &mut effect
        else {
            unreachable!()
        };
        *reveal = false;
        *shuffle = false;
        *tapped = false;
        let scenarios = generate_scenarios(&test_search_spell(effect));
        let result = &scenarios
            .iter()
            .find(|scenario| scenario.id.ends_with("first-legal-maximum"))
            .unwrap()
            .expected;
        assert_eq!(result.tapped_count, 0);
        assert!(result.events.iter().any(|event| matches!(event,
            Event::LibrarySearchResolved { selected, revealed, shuffled }
                if selected.len() == 1 && revealed.is_empty() && !*shuffled
        )));
    }

    #[test]
    fn optional_and_strict_search_have_observable_distinct_policies() {
        let mut effect = test_search_effect();
        let Effect::SearchLibraryPut {
            optional,
            fail_to_find,
            ..
        } = &mut effect
        else {
            unreachable!()
        };
        *optional = true;
        *fail_to_find = false;
        let scenarios = generate_scenarios(&test_search_spell(effect));
        let result = |suffix: &str| {
            &scenarios
                .iter()
                .find(|scenario| scenario.id.ends_with(suffix))
                .unwrap()
                .expected
        };
        assert!(result("optional-decline").activation_error.is_none());
        assert!(result("fail-to-find-zero").activation_error.is_some());
        assert!(result("empty-library").activation_error.is_none());
        assert!(result("empty-library").events.iter().any(|event| matches!(event,
            Event::LibrarySearchResolved { selected, shuffled: true, .. } if selected.is_empty()
        )));
        assert!(result("explicit-maximum").activation_error.is_none());
    }

    #[test]
    fn cant_be_blocked_creatures_are_unblockable_and_kill_every_mutation() {
        for card in [
            crate::generated::slither_blade::definition(),
            crate::generated::triton_shorestalker::definition(),
            crate::generated::mist_cloaked_herald::definition(),
        ] {
            card.validate().unwrap();
            let scenarios = generate_scenarios(card);
            let expected = |id: &str| {
                &scenarios
                    .iter()
                    .find(|scenario| scenario.id == id)
                    .unwrap_or_else(|| panic!("{}: missing {id}", card.name))
                    .expected
            };
            // As the attacker (source 1) it can't be blocked by anything, even a flier or a
            // reach creature; without its abilities it can be. As a blocker (reversed) it
            // blocks normally.
            for (suffix, legal) in [
                ("ordinary-blocker", false),
                ("flying-blocker", false),
                ("reach-blocker", false),
                ("blocker-abilities-removed", false),
                ("abilities-removed", true),
                ("ground-attacker", true),
                ("flying-attacker", false),
                ("reach-attacker", true),
            ] {
                assert_eq!(
                    expected(&format!("ability-0-keyword-{suffix}")).blocking_legal,
                    Some(legal),
                    "{}: {suffix}",
                    card.name
                );
            }
            assert!(crate::verifier::verify_scenarios(card, &scenarios).is_empty());
            let survivors: Vec<_> = crate::mutation::mana_permanent_mutations(card)
                .into_iter()
                .filter(|mutation| {
                    crate::verifier::verify_scenarios(&mutation.card, &scenarios).is_empty()
                })
                .map(|mutation| mutation.description)
                .collect();
            assert!(survivors.is_empty(), "{}: {survivors:?}", card.name);
        }
    }

    #[test]
    fn birds_scenarios_have_observable_positive_and_negative_results() {
        let card = crate::generated::birds_of_paradise::definition();
        let scenarios = generate_scenarios(card);
        let expected = |id: &str| {
            &scenarios
                .iter()
                .find(|scenario| scenario.id == id)
                .unwrap_or_else(|| panic!("missing Bird scenario {id}"))
                .expected
        };
        for (suffix, legal) in [
            ("ordinary-blocker", false),
            ("flying-blocker", true),
            ("reach-blocker", true),
            ("blocker-abilities-removed", false),
            ("abilities-removed", true),
            ("tapped-blocker", false),
            ("sick-blocker", false),
            ("same-controller", false),
            ("noncreature-blocker", false),
            ("ground-attacker", true),
            ("flying-attacker", true),
            ("reach-attacker", true),
        ] {
            assert_eq!(
                expected(&format!("ability-0-keyword-{suffix}")).blocking_legal,
                Some(legal),
                "{suffix}"
            );
        }
        assert_eq!(
            expected("ability-0-keyword-source-absent")
                .activation_error
                .as_deref(),
            Some("UnknownPermanent")
        );
        assert_eq!(
            expected("ability-0-keyword-source-absent").permanent_flying,
            Some(false)
        );
        assert_eq!(
            expected("ability-0-keyword-other-permanent").permanent_flying,
            Some(false)
        );
        assert_eq!(
            expected("ability-0-keyword-off-turn").permanent_flying,
            Some(true)
        );
        assert_eq!(
            expected("ability-0-keyword-with-counters").permanent_power,
            Some(2)
        );
        assert_eq!(
            expected("ability-0-keyword-with-counters").permanent_toughness,
            Some(3)
        );
        for color in [
            ColoredMana::White,
            ColoredMana::Blue,
            ColoredMana::Black,
            ColoredMana::Red,
            ColoredMana::Green,
        ] {
            let snapshot = expected(&format!("ability-1-color-{color:?}"));
            assert_eq!(snapshot.mana, vec![(color, 1)]);
            assert_eq!(snapshot.stack_depth, 0);
            assert_eq!(snapshot.tapped_count, 1);
            assert_eq!(snapshot.permanent_flying, Some(true));
        }
        let sick = expected("ability-1-source-summoning-sick");
        assert_eq!(sick.activation_error.as_deref(), Some("IllegalSelection"));
        assert_eq!(sick.tapped_count, 0);
        assert!(sick.mana.is_empty());
        let haste = expected("ability-1-summoning-sick-with-haste");
        assert!(haste.activation_error.is_none());
        assert_eq!(haste.mana, vec![(ColoredMana::Green, 1)]);
        assert_eq!(haste.tapped_count, 1);
        assert_eq!(haste.permanent_haste, Some(true));
        let removed = expected("ability-1-haste-abilities-removed");
        assert_eq!(
            removed.activation_error.as_deref(),
            Some("AbilitiesRemoved")
        );
        assert_eq!(removed.permanent_flying, Some(false));
        assert_eq!(removed.permanent_haste, Some(false));
        assert_eq!(removed.tapped_count, 0);
        assert!(removed.mana.is_empty());
        let colorless = expected("ability-1-reject-colorless-choice");
        assert_eq!(
            colorless.activation_error.as_deref(),
            Some("InvalidManaChoice")
        );
        assert!(colorless.mana.is_empty());
        assert_eq!(colorless.tapped_count, 0);
    }

    #[test]
    fn generator_covers_every_baylen_ability_and_filter() {
        let card = extract_card(
            include_str!("../references/xmage/cards/baylen-the-haymaker/source.java"),
            "Baylen, the Haymaker",
            "BaylenTheHaymaker",
        )
        .unwrap()
        .card;
        let scenarios = generate_scenarios(&card);
        assert!(scenarios.len() >= 35, "only {} scenarios", scenarios.len());
        for ability_index in 0..3 {
            assert!(
                scenarios
                    .iter()
                    .any(|scenario| scenario.id == format!("ability-{ability_index}-valid"))
            );
        }
        for node in [
            "filter.untapped",
            "filter.token",
            "filter.controller",
            "cost.non-targeting",
            "effect.duration",
            "effect.sequence",
        ] {
            assert!(
                scenarios
                    .iter()
                    .any(|scenario| scenario.semantic_nodes.iter().any(|item| item == node)),
                "missing scenario coverage for {node}"
            );
        }
    }

    fn family_card(
        cost: Cost,
        targets: Vec<crate::ir::TargetSpec>,
        effect: Effect,
    ) -> CardDefinition {
        CardDefinition {
            name: "Activated Family Test".into(),
            mana_cost: vec![ManaSymbol::Generic(2)],
            supertypes: vec![],
            card_types: vec![CardType::Artifact],
            subtypes: vec![],
            power: 0,
            toughness: 0,
            abilities: vec![Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: None,
                cost,
                targets,
                effects: vec![effect],
            }],
            other_face: None,
        }
    }

    fn family_target(zone: crate::ir::Zone, card_types: Vec<CardType>) -> crate::ir::TargetSpec {
        crate::ir::TargetSpec {
            zones: vec![zone],
            filter: crate::ir::ObjectFilter {
                controller: None,
                owner: None,
                card_types,
                subtypes: vec![],
                excluded_card_types: vec![],
                excluded_subtypes: vec![],
                token: None,
                basic: None,
                minimum_mana_value: None,
                maximum_mana_value: None,
                land_alternative_nonbasic: false,
                keyword: None,
                combat: None,
            },
            minimum: 1,
            maximum: 1,
        }
    }

    fn family_cards() -> Vec<CardDefinition> {
        use crate::ir::{Duration, SearchLibraryFilter, Zone};
        let cost = || {
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(2)]),
                Cost::TapSource,
            ])
        };
        let filter = |card_types| SearchLibraryFilter {
            card_types,
            subtypes_any: vec![],
            basic: None,
        };
        vec![
            family_card(
                cost(),
                vec![family_target(
                    Zone::Battlefield,
                    vec![CardType::Artifact, CardType::Creature],
                )],
                Effect::UntapTarget,
            ),
            family_card(
                Cost::TapSource,
                vec![family_target(Zone::Battlefield, vec![CardType::Creature])],
                Effect::GainAbilityTarget {
                    keyword: Keyword::Flying,
                    duration: Duration::EndOfTurn,
                },
            ),
            family_card(
                cost(),
                vec![family_target(
                    Zone::Battlefield,
                    vec![CardType::Creature, CardType::Planeswalker],
                )],
                Effect::DealDamageToTarget { amount: 2 },
            ),
            family_card(
                cost(),
                vec![family_target(Zone::Graveyard, vec![CardType::Creature])],
                Effect::ReturnFromGraveyardToHandTarget,
            ),
            family_card(
                Cost::Mana(vec![ManaSymbol::Generic(1), ManaSymbol::Green]),
                vec![],
                Effect::SearchLibraryPutInHand {
                    filter: filter(vec![CardType::Creature]),
                    reveal: true,
                },
            ),
            family_card(
                cost(),
                vec![],
                Effect::PutFromHandOntoBattlefield {
                    filter: filter(vec![CardType::Artifact]),
                    optional: false,
                    tapped: true,
                    maximum: Some(1),
                },
            ),
        ]
    }

    #[test]
    fn activated_family_scenarios_are_observable_and_kill_every_family_mutation() {
        let mut cards = family_cards();
        cards.extend(crate::mutation::mana_tests::pinned_activated_cards());
        for card in cards {
            card.validate().unwrap();
            let scenarios = generate_scenarios(&card);
            let activated = scenarios
                .iter()
                .filter(|scenario| {
                    matches!(scenario.action, ScenarioAction::ActivatedEffect { .. })
                })
                .collect::<Vec<_>>();
            assert!(activated.len() >= 12, "{}", card.name);
            for scenario in &activated {
                // Every scenario observes an outcome: a rejection, or executed events, with
                // the registered world snapshotted in full.
                assert!(
                    scenario.expected.activation_error.is_some()
                        || !scenario.expected.events.is_empty(),
                    "{}: {}",
                    card.name,
                    scenario.id
                );
                assert!(
                    scenario.expected.search_game_json.is_some(),
                    "{}",
                    scenario.id
                );
                assert!(scenario.expected.definition_json.is_none());
            }
            let positive = activated
                .iter()
                .filter(|scenario| {
                    scenario.expected.events.iter().any(|event| {
                        matches!(
                            event,
                            Event::PermanentUntapped(_)
                                | Event::KeywordGranted(..)
                                | Event::DamageDealt(..)
                                | Event::CardReturnedToHand(_)
                                | Event::PermanentDestroyed(_)
                                | Event::LibrarySearchResolved { .. }
                        ) || matches!(event, Event::CardsPutOntoBattlefield(cards) if !cards.is_empty())
                    })
                })
                .count();
            let negative = activated
                .iter()
                .filter(|scenario| scenario.expected.activation_error.is_some())
                .count();
            assert!(
                positive >= 3 && negative >= 5,
                "{}: +{positive} -{negative}",
                card.name
            );
            let survivors = crate::mutation::activated_effect_mutations(&card)
                .into_iter()
                .filter(|mutation| mutation.requires_behavioral_kill)
                .filter(|mutation| {
                    crate::verifier::verify_scenarios(&mutation.card, &scenarios[1..]).is_empty()
                })
                .map(|mutation| mutation.description)
                .collect::<Vec<_>>();
            assert!(survivors.is_empty(), "{}: {survivors:?}", card.name);
        }
    }

    #[test]
    fn unsupported_activated_family_shapes_fail_closed_to_the_definition_only() {
        use crate::ir::{Trigger, TriggerEvent, Zone};
        let mut life_cost = family_cards().remove(0);
        life_cost.abilities[0].cost = Cost::Composite(vec![Cost::PayLife(1), Cost::TapSource]);
        let mut two_targets = family_cards().remove(0);
        two_targets.abilities[0].targets[0].maximum = 2;
        let mut triggered = family_cards().remove(5);
        triggered.abilities[0].kind = AbilityKind::Triggered;
        triggered.abilities[0].cost = Cost::None;
        triggered.abilities[0].trigger = Some(Trigger {
            event: TriggerEvent::EntersBattlefield,
            condition: None,
            scope: crate::ir::TriggerScope::Controller,
        });
        let noncreature_damage = family_card(
            Cost::TapSource,
            vec![family_target(
                Zone::Battlefield,
                vec![CardType::Planeswalker],
            )],
            Effect::DealDamageToTarget { amount: 1 },
        );
        for card in [life_cost, two_targets, triggered, noncreature_damage] {
            let scenarios = generate_scenarios(&card);
            assert_eq!(scenarios.len(), 1, "{:?}", card.abilities[0]);
            assert!(scenarios[0].expected.definition_json.is_some());
        }
    }

    #[test]
    fn pinned_activated_cards_have_exact_executed_outcomes() {
        let cards = crate::mutation::mana_tests::pinned_activated_cards();
        let find = |card: &CardDefinition, id: &str| {
            generate_scenarios(card)
                .into_iter()
                .find(|scenario| scenario.id == id)
                .unwrap_or_else(|| panic!("{} lacks {id}", card.name))
                .expected
        };
        let key = &cards[0];
        // {1},{T}: the cost is paid, only the captured artifact untaps.
        let valid = find(key, "ability-0-activated-valid");
        assert_eq!(
            valid.events,
            vec![
                Event::PermanentTapped(100_001),
                Event::AbilityPutOnStack(0),
                Event::PermanentUntapped(100_002),
            ]
        );
        assert!(valid.mana.is_empty());
        assert_eq!(
            find(key, "ability-0-activated-wrong-type-target").activation_error,
            Some("IllegalSelection".into())
        );
        assert_eq!(
            find(key, "ability-0-activated-target-left-before-resolution")
                .events
                .last(),
            Some(&Event::AbilityFizzled)
        );
        assert_eq!(
            find(key, "ability-0-activated-extra-mana-remains").mana,
            vec![(ColoredMana::Colorless, 1)]
        );

        let amulet = &cards[1];
        let put = find(amulet, "ability-0-activated-first-legal");
        assert!(matches!(
            put.events.last(),
            Some(Event::CardsPutOntoBattlefield(cards)) if cards.len() == 1
        ));
        assert_eq!(
            find(amulet, "ability-0-activated-one-mana-short").activation_error,
            Some("CannotPayMana".into())
        );
        assert_eq!(
            find(amulet, "ability-0-activated-decline").events.last(),
            Some(&Event::CardsPutOntoBattlefield(vec![]))
        );

        let disk = &cards[2];
        let destroyed = |snapshot: &ScenarioSnapshot| {
            snapshot
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::PermanentDestroyed(id) => Some(*id),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        // The Disk itself, both creatures, artifacts (tapped, zero-value, Equipment,
        // artifact creature), and enchantments die; lands, the planeswalker, and the
        // indestructible creature survive.
        assert_eq!(
            destroyed(&find(disk, "ability-1-activated-valid")),
            vec![
                100_001, 100_002, 100_003, 100_004, 100_005, 100_006, 100_007, 100_012, 100_013,
                100_014
            ]
        );
        assert_eq!(
            destroyed(&find(
                disk,
                "ability-1-activated-source-left-before-resolution"
            ))
            .len(),
            9
        );
        let entry = find(disk, "self-entry-ordinary-entry");
        assert_eq!(entry.activation_error, None);
        assert!(entry.source_present);
        assert_eq!(entry.tapped_count, 1);
    }
}
