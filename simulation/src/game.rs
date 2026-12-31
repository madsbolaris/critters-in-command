use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

use serde::{Deserialize, Serialize};

mod id_map;
pub(crate) use id_map::IdMap;
use id_map::{DenseKey, Inline};

/// Read access to card definitions by instance, for `GameState` methods that need them.
/// Implemented for the plain map the engine keeps and for the shared, copy-on-write maps the
/// goldfish simulation clones on every transaction.
pub trait CardDefinitions {
    fn definition(&self, card: &CardInstanceId) -> Option<&crate::ir::CardDefinition>;
}

impl CardDefinitions for BTreeMap<CardInstanceId, crate::ir::CardDefinition> {
    fn definition(&self, card: &CardInstanceId) -> Option<&crate::ir::CardDefinition> {
        self.get(card)
    }
}

impl CardDefinitions for IdMap<CardInstanceId, crate::ir::CardDefinition> {
    fn definition(&self, card: &CardInstanceId) -> Option<&crate::ir::CardDefinition> {
        self.get(card)
    }
}

impl<T: CardDefinitions> CardDefinitions for std::sync::Arc<T> {
    fn definition(&self, card: &CardInstanceId) -> Option<&crate::ir::CardDefinition> {
        (**self).definition(card)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerId(u32);

impl PlayerId {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CardInstanceId(u64);

impl CardInstanceId {
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl DenseKey for CardInstanceId {
    fn index(self) -> u64 {
        self.0
    }
    fn from_index(index: u64) -> Self {
        Self(index)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ObjectId(u64);

impl ObjectId {
    pub const fn get(self) -> u64 {
        self.0
    }

    pub(crate) const fn new(value: u64) -> Self {
        Self(value)
    }
}

impl DenseKey for ObjectId {
    fn index(self) -> u64 {
        self.0
    }
    fn from_index(index: u64) -> Self {
        Self(index)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Mana {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Zone {
    Library(PlayerId),
    Hand(PlayerId),
    Battlefield,
    Graveyard(PlayerId),
    Exile,
    Stack,
    Command(PlayerId),
    /// Phased-out permanents (CR 702.26): treated as though they do not exist, but not a zone
    /// change. A card here keeps its battlefield object (`ObjectId`), status, counters, and
    /// controller; only `GameState::phase_out` and the untap step's phase-in move cards here
    /// and back.
    PhasedOut,
}

impl Zone {
    fn owner(self) -> Option<PlayerId> {
        match self {
            Self::Library(player)
            | Self::Hand(player)
            | Self::Graveyard(player)
            | Self::Command(player) => Some(player),
            Self::Battlefield | Self::Exile | Self::Stack | Self::PhasedOut => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZonePosition {
    Bottom,
    #[default]
    Top,
    Index(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MoveOptions {
    pub position: ZonePosition,
    pub commander_replacement: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardInstance {
    pub id: CardInstanceId,
    pub name: String,
    pub owner: PlayerId,
    pub commander: bool,
    pub commander_casts: u32,
    pub object_id: ObjectId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectState {
    pub controller: PlayerId,
    pub tapped: bool,
    pub counters: BTreeMap<String, u32>,
    pub marked_damage: u32,
    pub summoning_sick: bool,
    pub abilities_removed: bool,
    pub entered_battlefield_turn: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub untap_restrictions: BTreeSet<UntapRestriction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_types_override: Option<Vec<crate::ir::CardType>>,
    /// Keywords granted to this object "until end of turn" (`GainAbilityTarget`). They end in
    /// the cleanup step (CR 514.2), with the object when it changes zones (CR 400.7), and
    /// when a later effect removes all of the object's abilities.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub granted_keywords: BTreeSet<crate::ir::Keyword>,
    /// Keywords granted to this object "until your next turn", each with the player whose next
    /// turn ends it (For the Common Good). They end as that player's turn begins (CR 611.2b,
    /// `GameState::end_turn`), with the object when it changes zones (CR 400.7), and when a
    /// later effect removes all of the object's abilities; cleanup does not end them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub keywords_until_next_turn_of: BTreeMap<crate::ir::Keyword, PlayerId>,
    /// The summed power/toughness change of "gets +X/+Y until end of turn" effects on this
    /// object (`BoostTarget`, layer 7c). Ends in the cleanup step (CR 514.2) and with the
    /// object when it changes zones (CR 400.7); losing all abilities does not end it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost_until_end_of_turn: Option<(i32, i32)>,
    /// The object this Aura is attached to (CR 303.4). Object ids are never reused, so an
    /// enchanted permanent that changes zones becomes a new object and the Aura is then
    /// attached to nothing (a state-based action puts it into its graveyard, CR 704.5m).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached_to: Option<ObjectId>,
    /// The color this permanent chose as it entered the battlefield (Utopia Sprawl). It
    /// belongs to this object only: a zone change creates a new object that chooses again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_color: Option<crate::ir::Color>,
    /// Crew's "this Vehicle becomes an artifact creature until end of turn"
    /// (`Effect::BecomesArtifactCreatureUntilEndOfTurn`, layer 4). Ends in the cleanup step
    /// (CR 514.2) and with the object when it changes zones (CR 400.7).
    #[serde(default, skip_serializing_if = "is_false")]
    pub crewed: bool,
    /// Enduring Glimmer's "It's an enchantment" (`Effect::ReturnDiedSourceAsEnchantment`, XMage
    /// `EnduringGlimmerTypeEffect`, layer 4): this object is an enchantment only, with only its
    /// enchantment subtypes. Set as it enters and lasts as long as this object (CR 400.7).
    #[serde(default, skip_serializing_if = "is_false")]
    pub returned_as_enchantment: bool,
    /// Displaced Dinosaurs' entry animations on this object (`Effect::HistoricEntersAsCreature`,
    /// applied by `GameState::apply_historic_entry_animations` as the object entered), one per
    /// applying source in battlefield order. They last as long as this object (CR 400.7) and
    /// are timestamped as it entered: later than every permanent already on the battlefield,
    /// earlier than every permanent that enters after it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entry_animations: Vec<EntryAnimation>,
    /// "This creature can't block this turn" (Untimely Malfunction's third mode, XMage
    /// `CantBlockTargetEffect(Duration.EndOfTurn)`). Ends in the cleanup step (CR 514.2) and
    /// with the object when it changes zones (CR 400.7).
    #[serde(default, skip_serializing_if = "is_false")]
    pub cant_block_this_turn: bool,
    /// The turn in which a loyalty ability of this permanent was last activated (CR 606.3:
    /// at most one per permanent per turn). It belongs to this object only: a planeswalker
    /// that changes zones is a new object that may activate again (CR 400.7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loyalty_activated_turn: Option<u64>,
}

/// One "it becomes a <power>/<toughness> <subtype> creature in addition to its other types"
/// entry animation (Displaced Dinosaurs): creature type and subtype (layer 4), base power and
/// toughness (layer 7b).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryAnimation {
    pub power: i32,
    pub toughness: i32,
    pub subtype: crate::ir::Subtype,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UntapRestriction {
    DuringControllerUntapStep,
    DuringAnyUntapStep,
    Never,
}

impl ObjectState {
    fn new(owner: PlayerId, zone: Zone, turn: u64) -> Self {
        let on_battlefield = zone == Zone::Battlefield;
        Self {
            controller: owner,
            tapped: false,
            counters: BTreeMap::new(),
            marked_damage: 0,
            summoning_sick: on_battlefield,
            abilities_removed: false,
            entered_battlefield_turn: on_battlefield.then_some(turn),
            untap_restrictions: BTreeSet::new(),
            card_types_override: None,
            granted_keywords: BTreeSet::new(),
            keywords_until_next_turn_of: BTreeMap::new(),
            boost_until_end_of_turn: None,
            attached_to: None,
            chosen_color: None,
            crewed: false,
            returned_as_enchantment: false,
            entry_animations: Vec::new(),
            cant_block_this_turn: false,
            loyalty_activated_turn: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerState {
    #[serde(default)]
    pub eliminated: bool,
    pub life: i32,
    #[serde(default)]
    pub life_payments_prohibited: bool,
    pub poison: u32,
    pub mana_pool: BTreeMap<Mana, u32>,
    /// Colorless mana that can't be spent to cast nonartifact spells (Powerstone mana,
    /// `Effect::AddRestrictedMana`). It empties with the rest of the pool.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub restricted_colorless: u32,
    pub land_plays_used: u32,
    pub land_plays_allowed: u32,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            eliminated: false,
            life: 40,
            life_payments_prohibited: false,
            poison: 0,
            mana_pool: BTreeMap::new(),
            restricted_colorless: 0,
            land_plays_used: 0,
            land_plays_allowed: 1,
        }
    }
}

impl PlayerState {
    pub fn available_land_plays(&self) -> u32 {
        self.land_plays_allowed.saturating_sub(self.land_plays_used)
    }

    pub fn play_land(&mut self) -> Result<(), GameError> {
        if self.land_plays_used >= self.land_plays_allowed {
            return Err(GameError::NoLandPlaysRemaining);
        }
        self.land_plays_used += 1;
        Ok(())
    }

    pub fn add_mana(&mut self, mana: Mana, amount: u32) -> Result<(), GameError> {
        let current = self.mana_pool.entry(mana).or_default();
        *current = current
            .checked_add(amount)
            .ok_or(GameError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn spend_mana(&mut self, mana: Mana, amount: u32) -> Result<(), GameError> {
        let available = self.mana_pool.get(&mana).copied().unwrap_or_default();
        if available < amount {
            return Err(GameError::InsufficientMana {
                mana,
                available,
                requested: amount,
            });
        }
        if available == amount {
            self.mana_pool.remove(&mana);
        } else {
            self.mana_pool.insert(mana, available - amount);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Beginning,
    PrecombatMain,
    Combat,
    PostcombatMain,
    Ending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    Untap,
    Upkeep,
    Draw,
    Main,
    BeginCombat,
    DeclareAttackers,
    DeclareBlockers,
    CombatDamage,
    EndCombat,
    End,
    Cleanup,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnState {
    pub number: u64,
    pub active_player: PlayerId,
    pub phase: Phase,
    pub step: Step,
    pub combat_number: u32,
    pub additional_combats_remaining: u32,
    /// Pending "additional combat phase followed by an additional main phase" pairs
    /// (`Effect::AdditionalCombatAndMainPhase`). Like XMage's `TurnMod(COMBAT, after
    /// POSTCOMBAT_MAIN)` plus its delayed extra `POSTCOMBAT_MAIN`, each pair is played after
    /// the next postcombat main phase ends (`finish_main`), one pair at a time.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub additional_combat_main_pairs: u32,
}

impl TurnState {
    fn new(active_player: PlayerId) -> Self {
        Self {
            number: 1,
            active_player,
            phase: Phase::Beginning,
            step: Step::Untap,
            combat_number: 0,
            additional_combats_remaining: 0,
            additional_combat_main_pairs: 0,
        }
    }

    /// Record an additional combat phase followed by an additional main phase (see
    /// `additional_combat_main_pairs`).
    pub fn add_combat_and_main(&mut self) -> Result<(), GameError> {
        self.additional_combat_main_pairs = self
            .additional_combat_main_pairs
            .checked_add(1)
            .ok_or(GameError::ArithmeticOverflow)?;
        Ok(())
    }

    /// End the current main phase: a precombat main phase is followed by the regular combat
    /// phase; a postcombat main phase (regular or additional) by the next pending additional
    /// combat phase, whose end leads to its additional (postcombat) main phase through
    /// `finish_combat`, or else by the ending phase. Fails outside a main phase.
    pub fn finish_main(&mut self) -> Result<(), GameError> {
        match (self.phase, self.step) {
            (Phase::PrecombatMain, Step::Main) => self.begin_combat(),
            (Phase::PostcombatMain, Step::Main) => {
                if self.additional_combat_main_pairs > 0 {
                    self.additional_combat_main_pairs -= 1;
                    self.begin_combat();
                } else {
                    self.phase = Phase::Ending;
                    self.step = Step::End;
                }
            }
            _ => {
                return Err(GameError::InvariantViolation(
                    "finish_main requires a main phase".into(),
                ));
            }
        }
        Ok(())
    }

    pub fn add_combat(&mut self) -> Result<(), GameError> {
        self.additional_combats_remaining = self
            .additional_combats_remaining
            .checked_add(1)
            .ok_or(GameError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn begin_combat(&mut self) {
        self.phase = Phase::Combat;
        self.step = Step::BeginCombat;
        self.combat_number += 1;
    }

    pub fn finish_combat(&mut self) {
        self.step = Step::EndCombat;
        if self.additional_combats_remaining > 0 {
            self.additional_combats_remaining -= 1;
            self.begin_combat();
        } else {
            self.phase = Phase::PostcombatMain;
            self.step = Step::Main;
        }
    }
}

/// A named random stream (`DeterministicRng`). Every random outcome is a pure function of
/// `(seed, stream, index)`, where `index` counts the draws from that stream only, so a
/// counterfactual line that consumes one stream more or less often never perturbs another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RngStream {
    /// Shuffles of one player's library (the opening shuffle, mulligans, searches).
    LibraryShuffle(PlayerId),
    /// "Put the rest on the bottom in a random order" (discover, Cosmic Cube).
    BottomOrder,
    /// Any other bounded random choice.
    Choice,
    /// "Discard a card at random" (Gamble, Reckless Handling): keyed picks (`choose_keyed`).
    RandomDiscard,
    /// "Choose 1, 2, or 3 at random" (Tibalt's Trickery).
    RandomNumber,
    /// The shuffled library of a goldfish opponent's pinned decklist (Etali, Primal
    /// Conqueror's exile; drawn once, the first time an Etali needs it).
    OpponentLibrary(PlayerId),
}

impl RngStream {
    const fn id(self) -> u64 {
        match self {
            Self::LibraryShuffle(player) => 0x100 + player.0 as u64,
            Self::BottomOrder => 0x200,
            Self::Choice => 0x300,
            Self::RandomDiscard => 0x400,
            Self::RandomNumber => 0x500,
            Self::OpponentLibrary(player) => 0x600 + player.0 as u64,
        }
    }
}

/// Seeded randomness with stream splitting (`RngStream`): no hidden sequential state, only the
/// seed and a draw counter per stream. Shuffles of card ids are keyed (`shuffle_keyed`): each
/// card gets the key `hash(seed, stream, index, card)` and the cards are sorted by key, a
/// uniform permutation in which two branches that shuffle different card sets at the same
/// stream index still agree on the relative order of every card they share.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeterministicRng {
    seed: u64,
    #[serde(with = "stream_counters")]
    counters: BTreeMap<RngStream, u64>,
    /// Counterfactual resampling (oracle analysis only): library shuffles drawn after the
    /// salt was set use `(seed, salt)` instead of the seed, so the library order past that
    /// point is an independent sample while everything before it is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    salt: Option<u64>,
}

/// JSON object keys must be strings, so the per-stream counters serialize as a list of
/// `(stream, draws)` pairs in stream order.
mod stream_counters {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::RngStream;

    pub fn serialize<S: Serializer>(
        counters: &BTreeMap<RngStream, u64>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let pairs: Vec<(&RngStream, &u64)> = counters.iter().collect();
        pairs.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<BTreeMap<RngStream, u64>, D::Error> {
        let pairs = Vec::<(RngStream, u64)>::deserialize(deserializer)?;
        Ok(pairs.into_iter().collect())
    }
}

/// SplitMix64 finalizer: a bijective avalanche mix of a 64-bit value.
pub const fn mix64(value: u64) -> u64 {
    let mut z = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A one-outcome generator derived from `(seed, stream, index)`.
struct DerivedRng(u64);

impl DerivedRng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix64(self.0)
    }

    fn choose_index(&mut self, upper_exclusive: usize) -> Result<usize, GameError> {
        if upper_exclusive == 0 {
            return Err(GameError::EmptyChoice);
        }
        let bound = u64::try_from(upper_exclusive).map_err(|_| GameError::ChoiceBoundTooLarge)?;
        let rejection_threshold = bound.wrapping_neg() % bound;
        loop {
            let value = self.next_u64();
            if value >= rejection_threshold {
                return Ok((value % bound) as usize);
            }
        }
    }
}

impl DeterministicRng {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            counters: BTreeMap::new(),
            salt: None,
        }
    }

    /// Salt every later library shuffle (see the `salt` field).
    pub fn set_salt(&mut self, salt: u64) {
        self.salt = Some(salt);
    }

    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Draws taken so far from `stream`.
    pub fn draws(&self, stream: RngStream) -> u64 {
        self.counters.get(&stream).copied().unwrap_or(0)
    }

    /// A fingerprint of the generator's position in every stream (changes on any draw).
    pub fn state(&self) -> u64 {
        self.counters
            .iter()
            .fold(mix64(self.seed), |hash, (stream, count)| {
                mix64(hash ^ mix64(stream.id()) ^ count.rotate_left(17))
            })
    }

    fn base(&self, stream: RngStream, index: u64) -> u64 {
        let seed = match (stream, self.salt) {
            (RngStream::LibraryShuffle(_), Some(salt)) => mix64(self.seed ^ mix64(!salt)),
            _ => self.seed,
        };
        mix64(mix64(seed) ^ mix64(stream.id().wrapping_mul(0x632b_e59b_d9b4_e019)) ^ index)
    }

    fn take(&mut self, stream: RngStream) -> DerivedRng {
        let counter = self.counters.entry(stream).or_insert(0);
        let index = *counter;
        *counter += 1;
        DerivedRng(self.base(stream, index))
    }

    pub fn choose_index(&mut self, upper_exclusive: usize) -> Result<usize, GameError> {
        self.take(RngStream::Choice).choose_index(upper_exclusive)
    }

    /// A uniform index below `upper_exclusive` from one draw of `stream`.
    pub fn choose_index_in(
        &mut self,
        stream: RngStream,
        upper_exclusive: usize,
    ) -> Result<usize, GameError> {
        self.take(stream).choose_index(upper_exclusive)
    }

    /// A uniform keyed pick among card ids (one draw from `stream`): the card with the least
    /// key `hash(seed, stream, index, card)`, so the pick depends only on the seed, the
    /// stream index, and the set of cards, never on their order. `None` for no cards (and no
    /// draw is taken).
    pub fn choose_keyed(
        &mut self,
        stream: RngStream,
        cards: &[CardInstanceId],
    ) -> Option<CardInstanceId> {
        if cards.is_empty() {
            return None;
        }
        let mut sorted = cards.to_vec();
        self.shuffle_keyed(stream, &mut sorted);
        sorted.first().copied()
    }

    /// Fisher-Yates over a draw from `stream` (positional: for values without stable ids).
    pub fn shuffle_in<T>(&mut self, stream: RngStream, values: &mut [T]) -> Result<(), GameError> {
        let mut derived = self.take(stream);
        for index in (1..values.len()).rev() {
            let selected = derived.choose_index(index + 1)?;
            values.swap(index, selected);
        }
        Ok(())
    }

    pub fn shuffle<T>(&mut self, values: &mut [T]) -> Result<(), GameError> {
        self.shuffle_in(RngStream::Choice, values)
    }

    /// Keyed shuffle of card ids (see the type docs): one draw from `stream`.
    pub fn shuffle_keyed(&mut self, stream: RngStream, cards: &mut [CardInstanceId]) {
        let counter = self.counters.entry(stream).or_insert(0);
        let index = *counter;
        *counter += 1;
        let base = self.base(stream, index);
        cards.sort_by_cached_key(|card| (mix64(base ^ mix64(card.get())), card.get()));
    }
}

impl Default for DeterministicRng {
    fn default() -> Self {
        Self::new(0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    players: BTreeMap<PlayerId, PlayerState>,
    cards: IdMap<CardInstanceId, CardInstance>,
    objects: IdMap<ObjectId, ObjectState>,
    locations: IdMap<CardInstanceId, Zone, Inline<Zone>>,
    zones: BTreeMap<Zone, Vec<CardInstanceId>>,
    next_card_id: u64,
    next_object_id: u64,
    pub turn: TurnState,
    pub rng: DeterministicRng,
    #[serde(default)]
    pub prohibited_activated_names: BTreeSet<String>,
    #[serde(default)]
    pub prohibited_sacrifices: BTreeSet<CardInstanceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_untap_step: Option<(u64, PlayerId)>,
    /// Card instances that are tokens. A token exists only on the battlefield: when it leaves,
    /// it ceases to exist (CR 111.7, 704.5d) and is removed from the game.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    tokens: BTreeSet<CardInstanceId>,
    /// "You may play them this turn" permissions (Bonehoard Dracosaur, XMage
    /// `PlayFromNotOwnHandZoneTargetEffect(Zone.EXILED, Duration.EndOfTurn)` with fixed
    /// targets): exiled card -> (the one player who may play it, the exiled object). A
    /// permission applies only while that same object is still in exile (a card that leaves
    /// exile is a new object, CR 400.7) and ends in the cleanup step (`finish_turn`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    play_from_exile: BTreeMap<CardInstanceId, (PlayerId, ObjectId)>,
    /// Tokens that left the battlefield (and ceased to exist) since the engine last took
    /// them (`take_departed_tokens`), with the zone each was moved to: whether a token died
    /// (Skullclamp's equipped-creature-dies trigger).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    departed_tokens: Vec<(CardInstanceId, Zone)>,
    /// Cards drawn this turn, in draw order (XMage's `DREW_CARD` watcher, Sylvan Library's
    /// `SylvanLibraryCardsDrawnThisTurnWatcher`): card identity, as XMage's card UUIDs.
    /// Cleared as the turn ends (`finish_turn`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    drawn_this_turn: Vec<CardInstanceId>,
    /// Each phased-out card (`Zone::PhasedOut`) with the battlefield cards that followed it
    /// when it phased out, in order: as it phases in it returns before the first of them still
    /// on the battlefield (else last), keeping its battlefield order like XMage, whose
    /// phased-out permanents stay in the battlefield's ordered map.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    phased_out: BTreeMap<CardInstanceId, Vec<CardInstanceId>>,
    /// Lookup cache for `card_for_object`: never serialized, never compared.
    #[serde(skip)]
    object_cards: ObjectCardIndex,
}

/// Object -> card reverse index, a pure lookup cache for `GameState::card_for_object`. Every
/// hit is verified against `cards` and a miss falls back to the scan, so a stale or empty
/// index (e.g. after deserializing) only costs time. Equality ignores it, so states compare
/// exactly as before. (The Baylen goldfish asked `card_for_object` hundreds of millions of
/// times a game through the engine's `registered_card_for`; seeds 4540/7729 ran for hours.)
#[derive(Clone, Default)]
struct ObjectCardIndex(IdMap<ObjectId, CardInstanceId, Inline<CardInstanceId>>);

impl PartialEq for ObjectCardIndex {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for ObjectCardIndex {}

impl fmt::Debug for ObjectCardIndex {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ObjectCardIndex")
    }
}

/// Set of identifiers used by `GameState::validate_invariants`. Identifiers are allocated
/// sequentially from 1, so dense ones live in a bitset, the first `INLINE_WORDS * 64` of them
/// without allocating (the check runs after every transaction and dominated goldfish runtime
/// with a `BTreeSet`); any identifier too large for the bitset (e.g. from a hand-written
/// serialized state) falls back to a `BTreeSet`.
struct IdSet {
    inline: [u64; Self::INLINE_WORDS],
    spill: Vec<u64>,
    overflow: BTreeSet<u64>,
    len: usize,
}

impl Default for IdSet {
    fn default() -> Self {
        Self {
            inline: [0; Self::INLINE_WORDS],
            spill: Vec::new(),
            overflow: BTreeSet::new(),
            len: 0,
        }
    }
}

impl IdSet {
    const INLINE_WORDS: usize = 32;
    const MAX_DENSE: u64 = 1 << 16;

    /// Returns whether `id` was newly inserted, like `BTreeSet::insert`.
    fn insert(&mut self, id: u64) -> bool {
        let inserted = if id < Self::MAX_DENSE {
            let (word, bit) = ((id / 64) as usize, 1u64 << (id % 64));
            let word = if word < Self::INLINE_WORDS {
                &mut self.inline[word]
            } else {
                let spilled = word - Self::INLINE_WORDS;
                if spilled >= self.spill.len() {
                    self.spill.resize(spilled + 1, 0);
                }
                &mut self.spill[spilled]
            };
            let fresh = *word & bit == 0;
            *word |= bit;
            fresh
        } else {
            self.overflow.insert(id)
        };
        self.len += usize::from(inserted);
        inserted
    }

    fn contains(&self, id: u64) -> bool {
        if id < Self::MAX_DENSE {
            let (word, bit) = ((id / 64) as usize, 1u64 << (id % 64));
            let word = if word < Self::INLINE_WORDS {
                Some(&self.inline[word])
            } else {
                self.spill.get(word - Self::INLINE_WORDS)
            };
            word.is_some_and(|word| word & bit != 0)
        } else {
            self.overflow.contains(&id)
        }
    }

    fn len(&self) -> usize {
        self.len
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibrarySearchChoice {
    FirstLegal,
    Decline,
    Select(Vec<CardInstanceId>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibrarySearchResult {
    pub selected: Vec<CardInstanceId>,
    pub revealed: Vec<CardInstanceId>,
    pub shuffled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryChoice {
    FirstLegal,
    ConserveLife,
    Decline,
    Discard(CardInstanceId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryResult {
    pub object: ObjectId,
    pub entered: bool,
    pub discarded: Option<CardInstanceId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CastingCost {
    pub symbols: Vec<crate::ir::ManaSymbol>,
    pub additional_generic: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CostReductionSource {
    pub card: CardInstanceId,
    pub ability: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CostReductionChoice {
    Maximum,
    Decline,
    Select(BTreeMap<CostReductionSource, u8>),
}

/// Permanent cards can be put onto the battlefield; instants and sorceries cannot (CR 110.4).
pub fn is_permanent_card(definition: &crate::ir::CardDefinition) -> bool {
    use crate::ir::CardType;
    !definition.card_types.is_empty()
        && definition
            .card_types
            .iter()
            .all(|kind| !matches!(kind, CardType::Instant | CardType::Sorcery))
}

impl crate::ir::SearchLibraryFilter {
    pub fn matches(&self, card: &crate::ir::CardDefinition) -> bool {
        (self.card_types.is_empty()
            || self
                .card_types
                .iter()
                .any(|kind| card.card_types.contains(kind)))
            && (self.subtypes_any.is_empty()
                || self
                    .subtypes_any
                    .iter()
                    .any(|subtype| card.subtypes.contains(subtype)))
            && self
                .basic
                .is_none_or(|basic| basic == card.supertypes.contains(&crate::ir::Supertype::Basic))
    }
}

impl GameState {
    pub fn start_untap_step(&mut self) -> Result<(), GameError> {
        if self.player(self.turn.active_player)?.eliminated
            || !self.cards_in(Zone::Stack).is_empty()
        {
            return Err(GameError::InvariantViolation(
                "cannot start an untap step".into(),
            ));
        }
        if self.turn.phase == Phase::Beginning
            && self.turn.step == Step::Untap
            && self.last_untap_step == Some((self.turn.number, self.turn.active_player))
        {
            return Err(GameError::InvariantViolation(
                "untap step is already processed".into(),
            ));
        }
        for player in self.players.values_mut() {
            player.mana_pool.clear();
            player.restricted_colorless = 0;
        }
        self.turn.phase = Phase::Beginning;
        self.turn.step = Step::Untap;
        self.last_untap_step = None;
        Ok(())
    }

    pub fn perform_untap_step(
        &mut self,
        definitions: &impl CardDefinitions,
    ) -> Result<Vec<CardInstanceId>, GameError> {
        use crate::ir::{AbilityKind, ControllerPredicate, Cost, Effect, TurnCondition};
        let active = self.turn.active_player;
        if self.turn.phase != Phase::Beginning
            || self.turn.step != Step::Untap
            || self.player(active)?.eliminated
            || !self.cards_in(Zone::Stack).is_empty()
        {
            return Err(GameError::InvariantViolation(
                "illegal untap-step state".into(),
            ));
        }
        let stamp = (self.turn.number, active);
        if self.last_untap_step == Some(stamp) {
            return Ok(vec![]);
        }
        // CR 502.1: phasing happens first, so permanents that phase in then untap normally.
        self.phase_in_controlled_by(active)?;
        let mut grants = vec![];
        for source in self.cards_in(Zone::Battlefield) {
            let object = self.object(*source)?;
            if object.abilities_removed || self.player(object.controller)?.eliminated {
                continue;
            }
            let definition = definitions.definition(source).ok_or_else(|| {
                GameError::InvariantViolation("untap-step source has no definition".into())
            })?;
            for ability in &definition.abilities {
                for effect in &ability.effects {
                    let Effect::UntapDuringUntapStep {
                        condition,
                        card_types,
                        controller,
                    } = effect
                    else {
                        continue;
                    };
                    if ability.kind != AbilityKind::Static
                        || ability.cost != Cost::None
                        || ability.trigger.is_some()
                        || ability.activation_condition.is_some()
                        || !ability.targets.is_empty()
                        || ability.effects.len() != 1
                    {
                        return Err(GameError::InvariantViolation(
                            "malformed untap-step source".into(),
                        ));
                    }
                    let applies = match condition {
                        TurnCondition::YourTurn => active == object.controller,
                        TurnCondition::OtherPlayersTurn => active != object.controller,
                    };
                    if applies {
                        grants.push((object.controller, *controller, card_types));
                    }
                }
            }
        }
        let mut selected = vec![];
        for card in self.cards_in(Zone::Battlefield) {
            let object = self.object(*card)?;
            if !object.tapped
                || self.player(object.controller)?.eliminated
                || object.untap_restrictions.contains(&UntapRestriction::Never)
                || object
                    .untap_restrictions
                    .contains(&UntapRestriction::DuringAnyUntapStep)
                || (object.controller == active
                    && object
                        .untap_restrictions
                        .contains(&UntapRestriction::DuringControllerUntapStep))
            {
                continue;
            }
            let definition = definitions.definition(card).ok_or_else(|| {
                GameError::InvariantViolation("untap candidate has no definition".into())
            })?;
            // "This doesn't untap during your untap step" (Mana Vault): only the
            // controller's own untap step, only while the permanent has its abilities.
            // Another player's untap step (e.g. an Unwinding Clock grant) still untaps it.
            if object.controller == active && !object.abilities_removed {
                let mut restricted = false;
                for ability in &definition.abilities {
                    if !ability.effects.iter().any(|effect| {
                        matches!(effect, Effect::DoesNotUntapDuringControllersUntapStep)
                    }) {
                        continue;
                    }
                    if ability.kind != AbilityKind::Static
                        || ability.cost != Cost::None
                        || ability.trigger.is_some()
                        || ability.activation_condition.is_some()
                        || !ability.targets.is_empty()
                        || ability.effects.len() != 1
                    {
                        return Err(GameError::InvariantViolation(
                            "malformed does-not-untap source".into(),
                        ));
                    }
                    restricted = true;
                }
                if restricted {
                    continue;
                }
            }
            let types = object
                .card_types_override
                .as_ref()
                .unwrap_or(&definition.card_types);
            let extra = grants
                .iter()
                .any(|(source_controller, predicate, required_types)| {
                    let controlled = match predicate {
                        ControllerPredicate::You => object.controller == *source_controller,
                        ControllerPredicate::Opponent => object.controller != *source_controller,
                        ControllerPredicate::Any => true,
                    };
                    controlled
                        && (required_types.is_empty()
                            || required_types.iter().any(|kind| types.contains(kind)))
                });
            if object.controller == active || extra {
                selected.push(*card);
            }
        }
        let mut untapped = vec![];
        for card in selected {
            if self.untap(card)? {
                untapped.push(card);
            }
        }
        self.last_untap_step = Some(stamp);
        Ok(untapped)
    }

    pub fn untap(&mut self, card: CardInstanceId) -> Result<bool, GameError> {
        self.require_battlefield(card)?;
        if !self.object(card)?.tapped
            || self
                .object(card)?
                .untap_restrictions
                .contains(&UntapRestriction::Never)
        {
            return Ok(false);
        }
        let object = self.object_mut(card)?;
        if let Some(stun) = object.counters.get_mut("stun").filter(|count| **count > 0) {
            *stun -= 1;
            if *stun == 0 {
                object.counters.remove("stun");
            }
            return Ok(false);
        }
        self.set_tapped(card, false)?;
        Ok(true)
    }

    pub fn casting_cost(
        &self,
        card: CardInstanceId,
        caster: PlayerId,
        definitions: &impl CardDefinitions,
        choice: &CostReductionChoice,
    ) -> Result<CastingCost, GameError> {
        self.casting_cost_with_x(card, caster, definitions, choice, None)
    }

    /// `casting_cost` with the announced value of X (CR 601.2b, 601.2f): every `{X}` in the
    /// mana cost becomes `{x}` generic before cost reductions apply, so a generic reduction
    /// can reduce the X part too. `None` leaves `{X}` symbols as they are (X is not chosen).
    pub fn casting_cost_with_x(
        &self,
        card: CardInstanceId,
        caster: PlayerId,
        definitions: &impl CardDefinitions,
        choice: &CostReductionChoice,
        x: Option<u8>,
    ) -> Result<CastingCost, GameError> {
        use crate::ir::{AbilityKind, CardType, Cost, Effect, ManaSymbol};
        self.require_player(caster)?;
        let definition = definitions
            .definition(&card)
            .ok_or_else(|| GameError::InvariantViolation("spell has no definition".into()))?;
        if definition.card_types.contains(&CardType::Land) {
            return Err(GameError::InvariantViolation(
                "land cannot be cast as a spell".into(),
            ));
        }
        let symbols = match x {
            None => definition.mana_cost.clone(),
            Some(x) => definition
                .mana_cost
                .iter()
                .map(|symbol| match symbol {
                    ManaSymbol::X => ManaSymbol::Generic(x),
                    other => *other,
                })
                .collect(),
        };
        let mut result = CastingCost {
            symbols,
            additional_generic: if self.card(card)?.commander
                && self.zone_of(card)? == Zone::Command(caster)
            {
                self.commander_tax(card)?
            } else {
                0
            },
        };
        let mut used_choices = BTreeSet::new();
        for source in self.cards_in(Zone::Battlefield) {
            let object = self.object(*source)?;
            if object.controller != caster || object.abilities_removed {
                continue;
            }
            let source_definition = definitions.definition(source).ok_or_else(|| {
                GameError::InvariantViolation("cost-modifying source has no definition".into())
            })?;
            for (index, ability) in source_definition.abilities.iter().enumerate() {
                for effect in &ability.effects {
                    let Effect::ReduceSpellGenericCost {
                        amount,
                        card_types,
                        optional,
                    } = effect
                    else {
                        continue;
                    };
                    if ability.kind != AbilityKind::Static
                        || ability.cost != Cost::None
                        || ability.trigger.is_some()
                        || ability.activation_condition.is_some()
                        || !ability.targets.is_empty()
                        || ability.effects.len() != 1
                    {
                        return Err(GameError::InvariantViolation(
                            "malformed spell-cost reduction source".into(),
                        ));
                    }
                    if !card_types.is_empty()
                        && !card_types
                            .iter()
                            .any(|kind| definition.card_types.contains(kind))
                    {
                        continue;
                    }
                    let generic = result.symbols.iter().try_fold(
                        u64::from(result.additional_generic),
                        |total, symbol| {
                            if let ManaSymbol::Generic(amount) = symbol {
                                total
                                    .checked_add(u64::from(*amount))
                                    .ok_or(GameError::ArithmeticOverflow)
                            } else {
                                Ok(total)
                            }
                        },
                    )?;
                    let maximum = u32::try_from(u64::from(*amount).min(generic))
                        .map_err(|_| GameError::ArithmeticOverflow)?;
                    let mut reduction = if *optional && maximum > 0 {
                        match choice {
                            CostReductionChoice::Maximum => maximum,
                            CostReductionChoice::Decline => 0,
                            CostReductionChoice::Select(choices) => {
                                let key = CostReductionSource {
                                    card: *source,
                                    ability: index,
                                };
                                let value = choices.get(&key).ok_or_else(|| {
                                    GameError::InvariantViolation(
                                        "missing optional cost-reduction choice".into(),
                                    )
                                })?;
                                if u32::from(*value) > maximum {
                                    return Err(GameError::InvariantViolation("optional cost-reduction choice exceeds remaining generic cost".into()));
                                }
                                used_choices.insert(key);
                                u32::from(*value)
                            }
                        }
                    } else {
                        maximum
                    };
                    for symbol in &mut result.symbols {
                        if let ManaSymbol::Generic(amount) = symbol {
                            let deducted = reduction.min(u32::from(*amount));
                            *amount -= u8::try_from(deducted)
                                .map_err(|_| GameError::ArithmeticOverflow)?;
                            reduction -= deducted;
                        }
                    }
                    result.additional_generic = result.additional_generic.saturating_sub(reduction);
                }
            }
        }
        if let CostReductionChoice::Select(choices) = choice
            && (choices.len() != used_choices.len()
                || choices.keys().any(|key| !used_choices.contains(key)))
        {
            return Err(GameError::InvariantViolation(
                "unused optional cost-reduction choice".into(),
            ));
        }
        Ok(result)
    }

    pub fn land_play_limit(
        &self,
        player: PlayerId,
        definitions: &impl CardDefinitions,
    ) -> Result<u32, GameError> {
        let mut limit = self.player(player)?.land_plays_allowed;
        for source in self.cards_in(Zone::Battlefield) {
            let object = self.object(*source)?;
            if object.controller != player || object.abilities_removed {
                continue;
            }
            let definition = definitions.definition(source).ok_or_else(|| {
                GameError::InvariantViolation("battlefield source has no definition".into())
            })?;
            for ability in &definition.abilities {
                if ability.kind != crate::ir::AbilityKind::Static {
                    continue;
                }
                for effect in &ability.effects {
                    if let crate::ir::Effect::AdditionalLandPlays { amount } = effect {
                        if ability.cost != crate::ir::Cost::None
                            || ability.trigger.is_some()
                            || ability.activation_condition.is_some()
                            || !ability.targets.is_empty()
                            || ability.effects.len() != 1
                        {
                            return Err(GameError::InvariantViolation(
                                "malformed additional land-play source".into(),
                            ));
                        }
                        limit = limit
                            .checked_add(u32::from(*amount))
                            .ok_or(GameError::ArithmeticOverflow)?;
                    }
                }
            }
        }
        Ok(limit)
    }

    // Noncard stack objects live in the caller's interpreter.
    pub fn play_land(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        definitions: &impl CardDefinitions,
        choice: EntryChoice,
        ability_stack_empty: bool,
    ) -> Result<EntryResult, GameError> {
        let definition = definitions
            .definition(&card)
            .ok_or_else(|| GameError::InvariantViolation("played land has no definition".into()))?;
        if self.turn.active_player != controller
            || !matches!(
                self.turn.phase,
                Phase::PrecombatMain | Phase::PostcombatMain
            )
            || self.player(controller)?.eliminated
            || !ability_stack_empty
            || !self.cards_in(Zone::Stack).is_empty()
            || (self.zone_of(card)? != Zone::Hand(controller)
                && !self.may_play_from_exile(card, controller)?)
            || !definition.card_types.contains(&crate::ir::CardType::Land)
        {
            return Err(GameError::InvariantViolation(
                "illegal land play timing, controller, zone, or card type".into(),
            ));
        }
        if self.player(controller)?.land_plays_used
            >= self.land_play_limit(controller, definitions)?
        {
            return Err(GameError::NoLandPlaysRemaining);
        }
        let mut transaction = self.clone();
        let player = transaction.player_mut(controller)?;
        player.land_plays_used = player
            .land_plays_used
            .checked_add(1)
            .ok_or(GameError::ArithmeticOverflow)?;
        let result = transaction.enter_battlefield(card, controller, definitions, choice, false)?;
        *self = transaction;
        Ok(result)
    }

    /// Let `player` play exiled `card` this turn (its current exiled object only).
    pub fn grant_play_from_exile(
        &mut self,
        card: CardInstanceId,
        player: PlayerId,
    ) -> Result<(), GameError> {
        self.require_player(player)?;
        if self.zone_of(card)? != Zone::Exile {
            return Err(GameError::InvariantViolation(
                "only an exiled card can be played from exile".into(),
            ));
        }
        let object = self.card(card)?.object_id;
        self.play_from_exile.insert(card, (player, object));
        Ok(())
    }

    /// Whether `player` may play `card` from exile now: a permission granted this turn to
    /// exactly that player for the card's current object, which is still in exile.
    pub fn may_play_from_exile(
        &self,
        card: CardInstanceId,
        player: PlayerId,
    ) -> Result<bool, GameError> {
        let Some((allowed, object)) = self.play_from_exile.get(&card) else {
            return Ok(false);
        };
        Ok(*allowed == player
            && self.zone_of(card)? == Zone::Exile
            && self.card(card)?.object_id == *object)
    }

    pub fn active_opponents(&self, controller: PlayerId) -> Result<usize, GameError> {
        Ok(self.active_opponent_ids(controller)?.len())
    }

    pub fn active_opponent_ids(&self, controller: PlayerId) -> Result<Vec<PlayerId>, GameError> {
        self.require_player(controller)?;
        Ok(self
            .players
            .iter()
            .filter(|(player, state)| **player != controller && !state.eliminated)
            .map(|(player, _)| *player)
            .collect())
    }

    pub fn entry_condition_matches(
        &self,
        controller: PlayerId,
        condition: &crate::ir::Condition,
    ) -> Result<bool, GameError> {
        use crate::ir::Condition;
        match condition {
            Condition::ActiveOpponentsAtLeast(count) => {
                Ok(self.active_opponents(controller)? >= *count)
            }
            Condition::OpponentPresent => Ok(self.active_opponents(controller)? > 0),
            Condition::YourTurn => Ok(self.turn.active_player == controller),
            Condition::Not(inner) => Ok(!self.entry_condition_matches(controller, inner)?),
            _ => Err(GameError::InvariantViolation(format!(
                "unsupported entry condition: {condition:?}"
            ))),
        }
    }

    /// Resolve gameplay entry replacements before moving any card or paying a discard.
    /// Low-level zone movement remains available for fixture setup and non-entry moves.
    pub fn enter_battlefield(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
        definitions: &impl CardDefinitions,
        choice: EntryChoice,
        tapped: bool,
    ) -> Result<EntryResult, GameError> {
        use crate::ir::{AbilityKind, Effect, EntryFailureDestination, EntryReplacement};
        self.require_player(controller)?;
        let definition = definitions.definition(&card).ok_or_else(|| {
            GameError::InvariantViolation("entering card has no definition".into())
        })?;
        if self.zone_of(card)? == Zone::Battlefield {
            return Err(GameError::SameZone(Zone::Battlefield));
        }
        let conserve_payment = if choice == EntryChoice::ConserveLife {
            let total = definition
                .abilities
                .iter()
                .flat_map(|ability| &ability.effects)
                .try_fold(0_i32, |total, effect| {
                    if let Effect::SelfEntry {
                        replacement: EntryReplacement::TappedUnlessPaysLife { amount },
                    } = effect
                    {
                        total
                            .checked_add(i32::from(*amount))
                            .ok_or(GameError::ArithmeticOverflow)
                    } else {
                        Ok(total)
                    }
                })?;
            !tapped && self.player(controller)?.life > total
        } else {
            false
        };
        let mut entry_tapped = tapped;
        let mut life_payment: i32 = 0;
        let mut discard = None;
        let mut discard_replacement_seen = false;
        let mut destination = Zone::Battlefield;
        let mut entry_counters: Vec<(&'static str, u32)> = Vec::new();
        for ability in &definition.abilities {
            // Ravenous's X counters are put on by the engine as its spell resolves
            // (`GameState::enter_with_x_counters`); entering any other way, X is 0.
            if ability.kind == AbilityKind::Replacement
                && ability.effects == [Effect::EntersWithXPlusOneCounters]
            {
                continue;
            }
            if ability.kind == AbilityKind::Replacement
                && (ability.effects.is_empty()
                    || !ability
                        .effects
                        .iter()
                        .all(|effect| matches!(effect, Effect::SelfEntry { .. })))
            {
                return Err(GameError::InvariantViolation(
                    "unmapped self-entry replacement effect".into(),
                ));
            }
            for effect in &ability.effects {
                let Effect::SelfEntry { replacement } = effect else {
                    continue;
                };
                if ability.kind != AbilityKind::Replacement
                    || ability.cost != crate::ir::Cost::None
                    || ability.trigger.is_some()
                    || ability.activation_condition.is_some()
                    || !ability.targets.is_empty()
                    || ability.effects.len() != 1
                {
                    return Err(GameError::InvariantViolation(
                        "malformed self-entry replacement ability".into(),
                    ));
                }
                match replacement {
                    EntryReplacement::TappedUnlessPaysLife { amount } => {
                        if matches!(choice, EntryChoice::Discard(_)) {
                            return Err(GameError::InvariantViolation(
                                "life-payment entry replacement cannot accept a discard".into(),
                            ));
                        }
                        let player = self.player(controller)?;
                        let payment =
                            life_payment
                                .checked_add(i32::from(*amount))
                                .ok_or_else(|| {
                                    GameError::InvariantViolation(
                                        "entry life payment overflow".into(),
                                    )
                                })?;
                        if (choice == EntryChoice::FirstLegal || conserve_payment)
                            && !player.life_payments_prohibited
                            && player.life >= payment
                        {
                            life_payment = payment;
                        } else {
                            entry_tapped = true;
                        }
                    }
                    EntryReplacement::TappedUnless { condition } => {
                        entry_tapped |= !self.entry_condition_matches(controller, condition)?;
                    }
                    EntryReplacement::OptionalDiscard { filter, otherwise } => {
                        if discard_replacement_seen {
                            return Err(GameError::InvariantViolation(
                                "multiple discard replacements require separate choices".into(),
                            ));
                        }
                        discard_replacement_seen = true;
                        let mut legal = Vec::new();
                        for candidate in self.cards_in(Zone::Hand(controller)) {
                            let candidate_definition =
                                definitions.definition(candidate).ok_or_else(|| {
                                    GameError::InvariantViolation(
                                        "hand card has no definition".into(),
                                    )
                                })?;
                            if filter.matches(candidate_definition) {
                                legal.push(*candidate);
                            }
                        }
                        discard = match choice {
                            EntryChoice::FirstLegal | EntryChoice::ConserveLife => {
                                legal.first().copied()
                            }
                            EntryChoice::Decline => None,
                            EntryChoice::Discard(selected) if legal.contains(&selected) => {
                                Some(selected)
                            }
                            EntryChoice::Discard(_) => {
                                return Err(GameError::InvariantViolation(
                                    "illegal entry discard selection".into(),
                                ));
                            }
                        };
                        if discard.is_none() {
                            destination = Zone::Graveyard(match otherwise {
                                EntryFailureDestination::OwnerGraveyard => self.card(card)?.owner,
                                EntryFailureDestination::ControllerGraveyard => controller,
                            });
                        }
                    }
                    // "This permanent enters tapped" (CR 614.1c): unconditional, no choice.
                    EntryReplacement::AlwaysTapped => entry_tapped = true,
                    // "Enters with N counters" (CR 614.1c, 122.6): the counters are on the
                    // permanent as it enters; nothing triggers and there is no choice.
                    EntryReplacement::WithCounters { counter, amount } => {
                        entry_counters.push((counter.game_counter_name(), u32::from(*amount)));
                    }
                }
            }
        }
        // Validate both moves before payment; failures leave the original state intact.
        let mut transaction = self.clone();
        transaction.player_mut(controller)?.life -= life_payment;
        if let Some(discarded) = discard {
            transaction.move_card(
                discarded,
                Zone::Graveyard(transaction.card(discarded)?.owner),
            )?;
        }
        let object = transaction.move_card_event(
            card,
            destination,
            MoveOptions::default(),
            !matches!(destination, Zone::Battlefield),
        )?;
        let entered = destination == Zone::Battlefield;
        if entered {
            // Displaced Dinosaurs' replacement looks at the permanents already on the
            // battlefield, which excludes the entering card itself.
            let animations = transaction.historic_entry_animations(
                card,
                controller,
                (
                    &definition.card_types,
                    &definition.supertypes,
                    &definition.subtypes,
                ),
                definitions,
            )?;
            let state = transaction.object_mut(card)?;
            state.entry_animations = animations;
            state.controller = controller;
            state.tapped = entry_tapped;
            // The fresh object starts with no counters (CR 400.7); add the entry counters.
            for (name, amount) in entry_counters {
                let current = state.counters.entry(name.to_owned()).or_default();
                *current = current
                    .checked_add(amount)
                    .ok_or(GameError::ArithmeticOverflow)?;
            }
        }
        transaction.validate_invariants()?;
        *self = transaction;
        Ok(EntryResult {
            object,
            entered,
            discarded: discard,
        })
    }

    pub fn new<I>(players: I, seed: u64) -> Result<Self, GameError>
    where
        I: IntoIterator<Item = PlayerId>,
    {
        let mut player_states = BTreeMap::new();
        for player in players {
            if player_states
                .insert(player, PlayerState::default())
                .is_some()
            {
                return Err(GameError::DuplicatePlayer(player));
            }
        }
        let active_player = player_states
            .keys()
            .next()
            .copied()
            .ok_or(GameError::NoPlayers)?;
        Ok(Self {
            players: player_states,
            cards: IdMap::new(),
            objects: IdMap::new(),
            locations: IdMap::new(),
            zones: BTreeMap::new(),
            next_card_id: 1,
            next_object_id: 1,
            turn: TurnState::new(active_player),
            rng: DeterministicRng::new(seed),
            prohibited_activated_names: BTreeSet::new(),
            prohibited_sacrifices: BTreeSet::new(),
            last_untap_step: None,
            tokens: BTreeSet::new(),
            play_from_exile: BTreeMap::new(),
            departed_tokens: Vec::new(),
            drawn_this_turn: Vec::new(),
            phased_out: BTreeMap::new(),
            object_cards: ObjectCardIndex::default(),
        })
    }

    pub fn player(&self, player: PlayerId) -> Result<&PlayerState, GameError> {
        self.players
            .get(&player)
            .ok_or(GameError::UnknownPlayer(player))
    }

    pub fn player_mut(&mut self, player: PlayerId) -> Result<&mut PlayerState, GameError> {
        self.players
            .get_mut(&player)
            .ok_or(GameError::UnknownPlayer(player))
    }

    pub fn card(&self, card: CardInstanceId) -> Result<&CardInstance, GameError> {
        self.cards.get(&card).ok_or(GameError::UnknownCard(card))
    }

    pub fn object(&self, card: CardInstanceId) -> Result<&ObjectState, GameError> {
        let object = self.card(card)?.object_id;
        self.objects.get(&object).ok_or_else(|| {
            GameError::InvariantViolation(format!(
                "card {} references missing object {}",
                card.get(),
                object.get()
            ))
        })
    }

    pub fn object_mut(&mut self, card: CardInstanceId) -> Result<&mut ObjectState, GameError> {
        let object = self.card(card)?.object_id;
        self.objects.get_mut(&object).ok_or_else(|| {
            GameError::InvariantViolation(format!(
                "card {} references missing object {}",
                card.get(),
                object.get()
            ))
        })
    }

    pub fn zone_of(&self, card: CardInstanceId) -> Result<Zone, GameError> {
        self.locations
            .get(&card)
            .copied()
            .ok_or(GameError::UnknownCard(card))
    }

    pub fn cards_in(&self, zone: Zone) -> &[CardInstanceId] {
        self.zones.get(&zone).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn register_card(
        &mut self,
        name: impl Into<String>,
        owner: PlayerId,
        zone: Zone,
        commander: bool,
    ) -> Result<CardInstanceId, GameError> {
        self.require_player(owner)?;
        self.validate_owned_zone(owner, zone)?;
        let card_id = CardInstanceId(self.allocate_card_id()?);
        let object_id = ObjectId(self.allocate_object_id()?);
        let card = CardInstance {
            id: card_id,
            name: name.into(),
            owner,
            commander,
            commander_casts: 0,
            object_id,
        };
        self.cards.insert(card_id, card);
        self.object_cards.0.insert(object_id, card_id);
        self.objects
            .insert(object_id, ObjectState::new(owner, zone, self.turn.number));
        self.locations.insert(card_id, zone);
        self.zones.entry(zone).or_default().push(card_id);
        self.validate_invariants()?;
        Ok(card_id)
    }

    /// The entry animations (`Effect::HistoricEntersAsCreature`, Displaced Dinosaurs) that apply
    /// to `entering` as it enters under `controller`'s control with these printed
    /// characteristics: one per battlefield permanent other than `entering` that `controller`
    /// controls, has its abilities, and has the effect in a static ability, in battlefield
    /// order — if and only if the entering object is historic (`ir::is_historic`). Sources
    /// without a definition contribute nothing.
    pub fn historic_entry_animations(
        &self,
        entering: CardInstanceId,
        controller: PlayerId,
        (card_types, supertypes, subtypes): (
            &[crate::ir::CardType],
            &[crate::ir::Supertype],
            &[crate::ir::Subtype],
        ),
        definitions: &impl CardDefinitions,
    ) -> Result<Vec<EntryAnimation>, GameError> {
        use crate::ir::{AbilityKind, Effect};
        if !crate::ir::is_historic(card_types, supertypes, subtypes) {
            return Ok(Vec::new());
        }
        let mut animations = Vec::new();
        for source in self.cards_in(Zone::Battlefield) {
            if *source == entering {
                continue;
            }
            let Some(definition) = definitions.definition(source) else {
                continue;
            };
            let object = self.object(*source)?;
            if object.controller != controller || object.abilities_removed {
                continue;
            }
            for ability in &definition.abilities {
                if ability.kind != AbilityKind::Static {
                    continue;
                }
                for effect in &ability.effects {
                    if let Effect::HistoricEntersAsCreature {
                        power,
                        toughness,
                        subtype,
                    } = effect
                    {
                        animations.push(EntryAnimation {
                            power: *power,
                            toughness: *toughness,
                            subtype: subtype.clone(),
                        });
                    }
                }
            }
        }
        Ok(animations)
    }

    /// Apply the entry animations to a token that was just created on the battlefield
    /// (`create_token`), from its token definition's characteristics. Tokens enter the
    /// battlefield like cards do (CR 111.1), so Displaced Dinosaurs' replacement applies.
    pub fn apply_token_entry_animations(
        &mut self,
        token: CardInstanceId,
        definition: &crate::ir::CardDefinition,
        definitions: &impl CardDefinitions,
    ) -> Result<(), GameError> {
        if !self.is_token(token) || self.zone_of(token)? != Zone::Battlefield {
            return Err(GameError::InvariantViolation(
                "entry animations apply only to a token on the battlefield".into(),
            ));
        }
        let controller = self.object(token)?.controller;
        let animations = self.historic_entry_animations(
            token,
            controller,
            (
                &definition.card_types,
                &definition.supertypes,
                &definition.subtypes,
            ),
            definitions,
        )?;
        self.object_mut(token)?.entry_animations = animations;
        Ok(())
    }

    /// Create a token named `name` on the battlefield under `controller`'s control. Its owner is
    /// the player under whose control it entered (CR 111.2); it enters untapped and, like
    /// every permanent that just came under a player's control, summoning sick (CR 302.6).
    pub fn create_token(
        &mut self,
        name: impl Into<String>,
        controller: PlayerId,
    ) -> Result<CardInstanceId, GameError> {
        let mut next = self.clone();
        let card = next.register_card(name, controller, Zone::Battlefield, false)?;
        next.tokens.insert(card);
        next.validate_invariants()?;
        *self = next;
        Ok(card)
    }

    /// Whether this card instance is a token.
    pub fn is_token(&self, card: CardInstanceId) -> bool {
        self.tokens.contains(&card)
    }

    /// Take the tokens that left the battlefield since the last call, with the zone each was
    /// moved to before it ceased to exist.
    pub fn take_departed_tokens(&mut self) -> Vec<(CardInstanceId, Zone)> {
        std::mem::take(&mut self.departed_tokens)
    }

    /// Whether this card instance still exists (a token that left the battlefield does not).
    pub fn contains_card(&self, card: CardInstanceId) -> bool {
        self.cards.contains_key(&card)
    }

    pub fn move_card(
        &mut self,
        card: CardInstanceId,
        destination: Zone,
    ) -> Result<ObjectId, GameError> {
        self.move_card_with(card, destination, MoveOptions::default())
    }

    pub fn move_card_with(
        &mut self,
        card: CardInstanceId,
        destination: Zone,
        options: MoveOptions,
    ) -> Result<ObjectId, GameError> {
        self.move_card_event(card, destination, options, false)
    }

    fn move_card_event(
        &mut self,
        card: CardInstanceId,
        mut destination: Zone,
        options: MoveOptions,
        redirected_entry: bool,
    ) -> Result<ObjectId, GameError> {
        let card_data = self.card(card)?.clone();
        if options.commander_replacement {
            if !card_data.commander {
                return Err(GameError::NotCommander(card));
            }
            destination = Zone::Command(card_data.owner);
        }
        self.validate_owned_zone(card_data.owner, destination)?;
        let source = self.zone_of(card)?;
        if source == destination && !redirected_entry {
            return Err(GameError::SameZone(source));
        }
        if let ZonePosition::Index(index) = options.position {
            let destination_len = self.cards_in(destination).len();
            if index > destination_len {
                return Err(GameError::InvalidZoneIndex {
                    zone: destination,
                    index,
                    len: destination_len,
                });
            }
        }

        let source_cards = self
            .zones
            .get_mut(&source)
            .ok_or_else(|| GameError::InvariantViolation("source zone is absent".into()))?;
        let source_index = source_cards
            .iter()
            .position(|candidate| *candidate == card)
            .ok_or_else(|| {
                GameError::InvariantViolation(format!(
                    "card {} is absent from its recorded source zone",
                    card.get()
                ))
            })?;
        source_cards.remove(source_index);

        let destination_cards = self.zones.entry(destination).or_default();
        match options.position {
            ZonePosition::Bottom => destination_cards.insert(0, card),
            ZonePosition::Top => destination_cards.push(card),
            ZonePosition::Index(index) => destination_cards.insert(index, card),
        }

        let old_object = card_data.object_id;
        let new_object = ObjectId(self.allocate_object_id()?);
        self.objects.remove(&old_object);
        self.object_cards.0.remove(&old_object);
        self.object_cards.0.insert(new_object, card);
        self.objects.insert(
            new_object,
            ObjectState::new(card_data.owner, destination, self.turn.number),
        );
        self.cards
            .get_mut(&card)
            .expect("card existence was validated")
            .object_id = new_object;
        self.locations.insert(card, destination);
        // A token that left the battlefield ceases to exist (CR 111.7, 704.5d). It is moved
        // first so the move itself is validated exactly like a card's.
        if source == Zone::Battlefield && self.tokens.remove(&card) {
            if let Some(cards) = self.zones.get_mut(&destination) {
                cards.retain(|candidate| *candidate != card);
            }
            self.locations.remove(&card);
            self.cards.remove(&card);
            self.objects.remove(&new_object);
            self.object_cards.0.remove(&new_object);
            self.departed_tokens.push((card, destination));
        }
        self.validate_invariants()?;
        Ok(new_object)
    }

    /// Move a card that is already in `player`'s library to the bottom of that library (it
    /// stays in the same zone, so this is a reordering, not a zone change). Fails without
    /// changing anything if the card is not in that library.
    pub fn move_within_library_to_bottom(
        &mut self,
        player: PlayerId,
        card: CardInstanceId,
    ) -> Result<(), GameError> {
        self.require_player(player)?;
        let zone = Zone::Library(player);
        let cards = self
            .zones
            .get_mut(&zone)
            .ok_or_else(|| GameError::InvariantViolation("library zone is absent".into()))?;
        let index = cards
            .iter()
            .position(|candidate| *candidate == card)
            .ok_or_else(|| {
                GameError::InvalidEffectChoice(format!(
                    "card {} is not in that library",
                    card.get()
                ))
            })?;
        cards.remove(index);
        cards.insert(0, card);
        self.validate_invariants()
    }

    pub fn draw_card(&mut self, player: PlayerId) -> Result<CardInstanceId, GameError> {
        self.require_player(player)?;
        let card = self
            .cards_in(Zone::Library(player))
            .last()
            .copied()
            .ok_or(GameError::EmptyLibrary(player))?;
        self.move_card(card, Zone::Hand(player))?;
        self.drawn_this_turn.push(card);
        Ok(card)
    }

    /// Cards drawn this turn (any player), in draw order.
    pub fn drawn_this_turn(&self) -> &[CardInstanceId] {
        &self.drawn_this_turn
    }

    pub fn draw_cards(
        &mut self,
        player: PlayerId,
        count: usize,
    ) -> Result<Vec<CardInstanceId>, GameError> {
        self.require_library_count(player, count)?;
        let mut drawn = Vec::with_capacity(count);
        for _ in 0..count {
            drawn.push(self.draw_card(player)?);
        }
        Ok(drawn)
    }

    pub fn mill_cards(
        &mut self,
        player: PlayerId,
        count: usize,
    ) -> Result<Vec<CardInstanceId>, GameError> {
        self.require_library_count(player, count)?;
        let mut milled = Vec::with_capacity(count);
        for _ in 0..count {
            let card = self
                .cards_in(Zone::Library(player))
                .last()
                .copied()
                .ok_or(GameError::EmptyLibrary(player))?;
            self.move_card(card, Zone::Graveyard(player))?;
            milled.push(card);
        }
        Ok(milled)
    }

    /// Mill up to `count` cards (CR 701.13b): as many as the library holds, top first. Milling
    /// from a smaller or empty library is not a draw and never loses the game.
    pub fn mill_up_to(
        &mut self,
        player: PlayerId,
        count: usize,
    ) -> Result<Vec<CardInstanceId>, GameError> {
        let available = self.cards_in(Zone::Library(player)).len();
        self.mill_cards(player, count.min(available))
    }

    pub fn search_library<F>(
        &mut self,
        player: PlayerId,
        destination: Zone,
        shuffle_after: bool,
        predicate: F,
    ) -> Result<CardInstanceId, GameError>
    where
        F: Fn(&CardInstance) -> bool,
    {
        self.require_player(player)?;
        let selected = self
            .cards_in(Zone::Library(player))
            .iter()
            .rev()
            .copied()
            .find(|card| self.cards.get(card).is_some_and(&predicate))
            .ok_or(GameError::NoMatchingCard)?;
        self.move_card(selected, destination)?;
        if shuffle_after {
            self.shuffle_library(player)?;
        }
        Ok(selected)
    }

    pub fn resolve_library_search(
        &mut self,
        controller: PlayerId,
        effect: &crate::ir::Effect,
        definitions: &impl CardDefinitions,
        choice: LibrarySearchChoice,
    ) -> Result<LibrarySearchResult, GameError> {
        self.resolve_library_search_with_entry_choice(
            controller,
            effect,
            definitions,
            choice,
            EntryChoice::FirstLegal,
        )
    }

    pub fn resolve_library_search_with_entry_choice(
        &mut self,
        controller: PlayerId,
        effect: &crate::ir::Effect,
        definitions: &impl CardDefinitions,
        choice: LibrarySearchChoice,
        entry_choice: EntryChoice,
    ) -> Result<LibrarySearchResult, GameError> {
        use crate::ir::{AffectedPlayer, Effect, Zone as DefinitionZone};
        self.require_player(controller)?;
        let Effect::SearchLibraryPut {
            filter,
            minimum,
            maximum,
            optional,
            fail_to_find,
            tapped,
            reveal,
            shuffle,
            library_owner,
            destination,
            destination_controller,
        } = effect
        else {
            return Err(GameError::InvalidLibrarySearch(
                "not a library-search effect".into(),
            ));
        };
        if *maximum == 0
            || minimum > maximum
            || *library_owner != AffectedPlayer::Controller
            || *destination != DefinitionZone::Battlefield
            || *destination_controller != AffectedPlayer::Controller
        {
            return Err(GameError::InvalidLibrarySearch(
                "unsupported search bounds or context".into(),
            ));
        }
        if choice == LibrarySearchChoice::Decline {
            if !optional {
                return Err(GameError::InvalidLibrarySearch(
                    "mandatory search cannot be declined".into(),
                ));
            }
            return Ok(LibrarySearchResult {
                selected: vec![],
                revealed: vec![],
                shuffled: false,
            });
        }
        let library = self.cards_in(Zone::Library(controller));
        let mut legal = Vec::new();
        for card in library {
            let definition = definitions.definition(card).ok_or_else(|| {
                GameError::InvalidLibrarySearch(format!(
                    "missing definition for card {}",
                    card.get()
                ))
            })?;
            if filter.matches(definition) {
                legal.push(*card);
            }
        }
        let required_minimum = (*minimum).min(legal.len());
        // A stable, deterministic choice, independent of names and printed mana abilities.
        let selected = match choice {
            LibrarySearchChoice::FirstLegal => legal.into_iter().take(*maximum).collect(),
            LibrarySearchChoice::Select(selected) => selected,
            LibrarySearchChoice::Decline => unreachable!("decline was handled before searching"),
        };
        if selected.len() > *maximum
            || (!fail_to_find && selected.len() < required_minimum)
            || selected.iter().collect::<BTreeSet<_>>().len() != selected.len()
        {
            return Err(GameError::InvalidLibrarySearch(
                "illegal selection count or duplicate".into(),
            ));
        }
        for card in &selected {
            if !library.contains(card)
                || !filter.matches(definitions.definition(card).ok_or_else(|| {
                    GameError::InvalidLibrarySearch("selected card has no definition".into())
                })?)
            {
                return Err(GameError::InvalidLibrarySearch(
                    "selected card is not eligible in controller library".into(),
                ));
            }
        }
        let mut transaction = self.clone();
        for card in &selected {
            transaction.enter_battlefield(
                *card,
                controller,
                definitions,
                entry_choice.clone(),
                *tapped,
            )?;
        }
        if *shuffle {
            transaction.shuffle_library(controller)?;
        }
        transaction.validate_invariants()?;
        *self = transaction;
        Ok(LibrarySearchResult {
            revealed: if *reveal { selected.clone() } else { vec![] },
            selected,
            shuffled: *shuffle,
        })
    }

    /// Destroy permanents simultaneously (CR 701.8a): every card is checked first, then all
    /// move to their owners' graveyards in one transaction. Callers decide which permanents
    /// are destroyed (filters, indestructible); regeneration is not represented.
    pub fn destroy_permanents(&mut self, cards: &[CardInstanceId]) -> Result<(), GameError> {
        if cards.iter().collect::<BTreeSet<_>>().len() != cards.len() {
            return Err(GameError::InvalidEffectChoice(
                "a permanent cannot be destroyed twice by one event".into(),
            ));
        }
        for card in cards {
            self.require_battlefield(*card)?;
        }
        let mut transaction = self.clone();
        for card in cards {
            let owner = transaction.card(*card)?.owner;
            transaction.move_card(*card, Zone::Graveyard(owner))?;
        }
        transaction.validate_invariants()?;
        *self = transaction;
        Ok(())
    }

    /// Return a card from a graveyard to its owner's hand, keeping its card identity.
    pub fn return_graveyard_card_to_owner_hand(
        &mut self,
        card: CardInstanceId,
    ) -> Result<ObjectId, GameError> {
        let owner = self.card(card)?.owner;
        let actual = self.zone_of(card)?;
        if !matches!(actual, Zone::Graveyard(_)) {
            return Err(GameError::WrongZone {
                card,
                expected: Zone::Graveyard(owner),
                actual,
            });
        }
        self.move_card(card, Zone::Hand(owner))
    }

    /// Give a battlefield object +`power`/+`toughness` until end of turn (summed with earlier
    /// boosts this turn).
    pub fn boost_until_end_of_turn(
        &mut self,
        card: CardInstanceId,
        power: i32,
        toughness: i32,
    ) -> Result<(), GameError> {
        self.require_battlefield(card)?;
        let object = self.object_mut(card)?;
        let (current_power, current_toughness) = object.boost_until_end_of_turn.unwrap_or((0, 0));
        object.boost_until_end_of_turn = Some((
            current_power
                .checked_add(power)
                .ok_or(GameError::ArithmeticOverflow)?,
            current_toughness
                .checked_add(toughness)
                .ok_or(GameError::ArithmeticOverflow)?,
        ));
        Ok(())
    }

    /// `player` gains control of a battlefield object indefinitely. A permanent that changes
    /// controllers has not been under its new controller's control continuously since their
    /// most recent turn began (CR 302.6), so it becomes summoning sick; gaining control of
    /// something you already control changes nothing. Returns whether control changed.
    pub fn gain_control(
        &mut self,
        card: CardInstanceId,
        player: PlayerId,
    ) -> Result<bool, GameError> {
        self.require_battlefield(card)?;
        self.require_player(player)?;
        let object = self.object_mut(card)?;
        if object.controller == player {
            return Ok(false);
        }
        object.controller = player;
        object.summoning_sick = true;
        Ok(true)
    }

    /// Grant a keyword to a battlefield object until `player`'s next turn begins.
    pub fn grant_keyword_until_next_turn_of(
        &mut self,
        card: CardInstanceId,
        keyword: crate::ir::Keyword,
        player: PlayerId,
    ) -> Result<(), GameError> {
        self.require_battlefield(card)?;
        self.object_mut(card)?
            .keywords_until_next_turn_of
            .insert(keyword, player);
        Ok(())
    }

    /// End every "until your next turn" keyword grant tied to `player` (their turn begins).
    pub fn end_keywords_until_next_turn_of(&mut self, player: PlayerId) -> Result<(), GameError> {
        for card in self.cards_in(Zone::Battlefield).to_vec() {
            self.object_mut(card)?
                .keywords_until_next_turn_of
                .retain(|_, until| *until != player);
        }
        Ok(())
    }

    /// Grant a keyword to a battlefield object until end of turn.
    pub fn grant_keyword_until_end_of_turn(
        &mut self,
        card: CardInstanceId,
        keyword: crate::ir::Keyword,
    ) -> Result<(), GameError> {
        self.require_battlefield(card)?;
        self.object_mut(card)?.granted_keywords.insert(keyword);
        Ok(())
    }

    /// Resolve `PutFromHandOntoBattlefield` for `controller`: only permanent cards in their
    /// hand that match the filter are eligible (CR 110.4 keeps other cards in hand). Each
    /// selected card enters through `enter_battlefield`, so entry replacements and the forced
    /// tapped flag apply. Invalid choices fail without changing any zone.
    pub fn put_from_hand_onto_battlefield(
        &mut self,
        controller: PlayerId,
        effect: &crate::ir::Effect,
        definitions: &impl CardDefinitions,
        choice: LibrarySearchChoice,
        entry_choice: EntryChoice,
    ) -> Result<Vec<CardInstanceId>, GameError> {
        self.require_player(controller)?;
        let crate::ir::Effect::PutFromHandOntoBattlefield {
            filter,
            optional,
            tapped,
            maximum,
        } = effect
        else {
            return Err(GameError::InvalidEffectChoice(
                "not a put-from-hand effect".into(),
            ));
        };
        let mut legal = Vec::new();
        for card in self.cards_in(Zone::Hand(controller)) {
            let definition = definitions.definition(card).ok_or_else(|| {
                GameError::InvalidEffectChoice(format!(
                    "missing definition for hand card {}",
                    card.get()
                ))
            })?;
            if filter.matches(definition) && is_permanent_card(definition) {
                legal.push(*card);
            }
        }
        let maximum = match maximum {
            Some(0) => {
                return Err(GameError::InvalidEffectChoice(
                    "put-from-hand maximum must be positive".into(),
                ));
            }
            Some(maximum) => *maximum,
            None => legal.len(),
        };
        // "Put a card" must put one if able and "may put" / "any number" (`optional`) can put
        // none. A non-optional put with no maximum must put every eligible card ("put all").
        let required = if *optional {
            0
        } else {
            maximum.min(legal.len())
        };
        let selected: Vec<CardInstanceId> = match choice {
            LibrarySearchChoice::FirstLegal => legal.iter().copied().take(maximum).collect(),
            LibrarySearchChoice::Decline => Vec::new(),
            LibrarySearchChoice::Select(selected) => selected,
        };
        if selected.len() > maximum
            || selected.len() < required
            || selected.iter().collect::<BTreeSet<_>>().len() != selected.len()
            || selected.iter().any(|card| !legal.contains(card))
        {
            return Err(GameError::InvalidEffectChoice(
                "illegal put-from-hand selection".into(),
            ));
        }
        let mut transaction = self.clone();
        for card in &selected {
            transaction.enter_battlefield(
                *card,
                controller,
                definitions,
                entry_choice.clone(),
                *tapped,
            )?;
        }
        transaction.validate_invariants()?;
        *self = transaction;
        Ok(selected)
    }

    /// Resolve `SearchLibraryPutInHand` for `controller`: search their library for at most one
    /// matching card, reveal it if required, put it into their hand, then shuffle. A search
    /// for a card with a stated quality may fail to find (CR 701.19b); an unqualified search
    /// of a nonempty library must find a card. The library is shuffled either way.
    pub fn search_library_put_in_hand(
        &mut self,
        controller: PlayerId,
        effect: &crate::ir::Effect,
        definitions: &impl CardDefinitions,
        choice: LibrarySearchChoice,
    ) -> Result<LibrarySearchResult, GameError> {
        self.require_player(controller)?;
        let crate::ir::Effect::SearchLibraryPutInHand { filter, reveal } = effect else {
            return Err(GameError::InvalidLibrarySearch(
                "not a search-to-hand effect".into(),
            ));
        };
        let library = self.cards_in(Zone::Library(controller));
        let mut legal = Vec::new();
        for card in library {
            let definition = definitions.definition(card).ok_or_else(|| {
                GameError::InvalidLibrarySearch(format!(
                    "missing definition for card {}",
                    card.get()
                ))
            })?;
            if filter.matches(definition) {
                legal.push(*card);
            }
        }
        let qualified = !filter.card_types.is_empty()
            || !filter.subtypes_any.is_empty()
            || filter.basic.is_some();
        let required = usize::from(!qualified && !legal.is_empty());
        let selected: Vec<CardInstanceId> = match choice {
            LibrarySearchChoice::FirstLegal => legal.first().copied().into_iter().collect(),
            LibrarySearchChoice::Decline => Vec::new(),
            LibrarySearchChoice::Select(selected) => selected,
        };
        if selected.len() > 1
            || selected.len() < required
            || selected.iter().any(|card| !legal.contains(card))
        {
            return Err(GameError::InvalidLibrarySearch(
                "illegal search-to-hand selection".into(),
            ));
        }
        let mut transaction = self.clone();
        for card in &selected {
            transaction.move_card(*card, Zone::Hand(controller))?;
        }
        transaction.shuffle_library(controller)?;
        transaction.validate_invariants()?;
        *self = transaction;
        Ok(LibrarySearchResult {
            revealed: if *reveal { selected.clone() } else { vec![] },
            selected,
            shuffled: true,
        })
    }

    pub fn shuffle_library(&mut self, player: PlayerId) -> Result<(), GameError> {
        self.require_player(player)?;
        let library = self.zones.entry(Zone::Library(player)).or_default();
        self.rng
            .shuffle_keyed(RngStream::LibraryShuffle(player), library);
        Ok(())
    }

    pub fn cast_commander(
        &mut self,
        card: CardInstanceId,
        player: PlayerId,
    ) -> Result<ObjectId, GameError> {
        self.require_player(player)?;
        let card_data = self.card(card)?;
        if !card_data.commander {
            return Err(GameError::NotCommander(card));
        }
        if card_data.owner != player {
            return Err(GameError::NotCardOwner {
                card,
                player,
                owner: card_data.owner,
            });
        }
        let expected_zone = Zone::Command(card_data.owner);
        let actual_zone = self.zone_of(card)?;
        if actual_zone != expected_zone {
            return Err(GameError::WrongZone {
                card,
                expected: expected_zone,
                actual: actual_zone,
            });
        }
        let casts = self
            .cards
            .get(&card)
            .expect("card existence was validated")
            .commander_casts;
        let next_casts = casts.checked_add(1).ok_or(GameError::ArithmeticOverflow)?;
        let object = self.move_card(card, Zone::Stack)?;
        self.cards
            .get_mut(&card)
            .expect("card existence was validated")
            .commander_casts = next_casts;
        self.object_mut(card)?.controller = player;
        Ok(object)
    }

    pub fn commander_tax(&self, card: CardInstanceId) -> Result<u32, GameError> {
        let card_data = self.card(card)?;
        if !card_data.commander {
            return Err(GameError::NotCommander(card));
        }
        card_data
            .commander_casts
            .checked_mul(2)
            .ok_or(GameError::ArithmeticOverflow)
    }

    pub fn set_controller(
        &mut self,
        card: CardInstanceId,
        controller: PlayerId,
    ) -> Result<(), GameError> {
        self.require_player(controller)?;
        self.require_battlefield(card)?;
        self.object_mut(card)?.controller = controller;
        Ok(())
    }

    /// The card whose current object is `object`, if that object still exists.
    pub fn card_for_object(&self, object: ObjectId) -> Option<CardInstanceId> {
        // Object ids are unique across cards (`validate_invariants`), so a verified index hit
        // is the scan's only match.
        if let Some(card) = self.object_cards.0.get(&object).copied()
            && self
                .cards
                .get(&card)
                .is_some_and(|instance| instance.object_id == object)
        {
            return Some(card);
        }
        self.cards
            .iter()
            .find_map(|(id, card)| (card.object_id == object).then_some(id))
    }

    /// Attach the Aura permanent `aura` to the permanent `target` (both on the battlefield).
    pub fn attach(
        &mut self,
        aura: CardInstanceId,
        target: CardInstanceId,
    ) -> Result<(), GameError> {
        self.require_battlefield(aura)?;
        self.require_battlefield(target)?;
        let object = self.card(target)?.object_id;
        self.object_mut(aura)?.attached_to = Some(object);
        Ok(())
    }

    pub fn set_tapped(&mut self, card: CardInstanceId, tapped: bool) -> Result<(), GameError> {
        self.require_battlefield(card)?;
        self.object_mut(card)?.tapped = tapped;
        Ok(())
    }

    pub fn tap(&mut self, card: CardInstanceId) -> Result<bool, GameError> {
        self.require_battlefield(card)?;
        let object = self.object_mut(card)?;
        if object.tapped {
            return Ok(false);
        }
        object.tapped = true;
        Ok(true)
    }

    pub fn set_abilities_removed(
        &mut self,
        card: CardInstanceId,
        removed: bool,
    ) -> Result<(), GameError> {
        self.require_battlefield(card)?;
        let object = self.object_mut(card)?;
        object.abilities_removed = removed;
        if removed {
            // A later "loses all abilities" effect also removes earlier granted keywords.
            object.granted_keywords.clear();
            object.keywords_until_next_turn_of.clear();
        }
        Ok(())
    }

    pub fn add_counter(
        &mut self,
        card: CardInstanceId,
        counter: impl Into<String>,
        amount: u32,
    ) -> Result<(), GameError> {
        self.require_battlefield(card)?;
        let counter = counter.into();
        if counter.is_empty() {
            return Err(GameError::EmptyCounterName);
        }
        let current = self.object_mut(card)?.counters.entry(counter).or_default();
        *current = current
            .checked_add(amount)
            .ok_or(GameError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn mark_damage(&mut self, card: CardInstanceId, amount: u32) -> Result<(), GameError> {
        self.require_battlefield(card)?;
        let object = self.object_mut(card)?;
        object.marked_damage = object
            .marked_damage
            .checked_add(amount)
            .ok_or(GameError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn finish_turn(&mut self) -> Result<(), GameError> {
        self.validate_invariants()?;
        let player_ids: Vec<_> = self.players.keys().copied().collect();
        let active_index = player_ids
            .iter()
            .position(|player| *player == self.turn.active_player)
            .ok_or_else(|| {
                GameError::InvariantViolation("active player is not in the game".into())
            })?;
        let next_player = (1..=player_ids.len())
            .map(|offset| player_ids[(active_index + offset) % player_ids.len()])
            .find(|player| !self.players[player].eliminated)
            .ok_or_else(|| GameError::InvariantViolation("no active player remains".into()))?;
        let next_number = self
            .turn
            .number
            .checked_add(1)
            .ok_or(GameError::ArithmeticOverflow)?;
        self.turn.phase = Phase::Ending;
        self.turn.step = Step::Cleanup;
        // "This turn" play permissions end in cleanup; the cards stay exiled.
        self.play_from_exile.clear();
        self.drawn_this_turn.clear();
        for player in self.players.values_mut() {
            player.mana_pool.clear();
            player.restricted_colorless = 0;
        }
        for card in self.cards_in(Zone::Battlefield).to_vec() {
            let object = self.object_mut(card)?;
            object.marked_damage = 0;
            // "Until end of turn" effects end in cleanup (CR 514.2).
            object.granted_keywords.clear();
            object.boost_until_end_of_turn = None;
            object.crewed = false;
            object.cant_block_this_turn = false;
        }

        self.turn = TurnState {
            number: next_number,
            active_player: next_player,
            phase: Phase::Beginning,
            step: Step::Untap,
            combat_number: 0,
            additional_combats_remaining: 0,
            additional_combat_main_pairs: 0,
        };
        let next = self.player_mut(next_player)?;
        next.land_plays_used = 0;

        for card in self.cards_in(Zone::Battlefield).to_vec() {
            let object = self.object_mut(card)?;
            if object.controller == next_player {
                object.summoning_sick = false;
            }
        }
        self.validate_invariants()
    }

    /// Phase out `cards` (distinct battlefield permanents) at once (CR 702.26b-d): each is then
    /// treated as though it does not exist until it phases in during the untap step of the
    /// player who controlled it as it phased out. Not a zone change: no new object, and its
    /// status, counters, marked damage, and controller are kept. Indirect phasing (CR
    /// 702.26g) is not modeled here: the engine refuses permanents with attachments.
    pub fn phase_out(&mut self, cards: &[CardInstanceId]) -> Result<(), GameError> {
        let mut distinct = cards.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        if distinct.len() != cards.len() {
            return Err(GameError::InvariantViolation(
                "a permanent phases out once".into(),
            ));
        }
        for card in cards {
            self.require_battlefield(*card)?;
        }
        for card in cards {
            let battlefield = self
                .zones
                .get_mut(&Zone::Battlefield)
                .ok_or_else(|| GameError::InvariantViolation("battlefield is absent".into()))?;
            let index = battlefield
                .iter()
                .position(|candidate| candidate == card)
                .ok_or_else(|| {
                    GameError::InvariantViolation("phasing card is not on the battlefield".into())
                })?;
            battlefield.remove(index);
            let successors = battlefield[index..].to_vec();
            self.zones.entry(Zone::PhasedOut).or_default().push(*card);
            self.locations.insert(*card, Zone::PhasedOut);
            self.phased_out.insert(*card, successors);
        }
        self.validate_invariants()
    }

    /// Phase in every phased-out permanent `player` controls (CR 502.1, 702.26a), in the
    /// order they phased out, each back at its battlefield position. Phasing in is not
    /// entering the battlefield, and the permanent has been under its controller's control
    /// continuously, so it is not summoning sick on that player's turn (CR 302.6).
    fn phase_in_controlled_by(
        &mut self,
        player: PlayerId,
    ) -> Result<Vec<CardInstanceId>, GameError> {
        let mut phasing = vec![];
        for card in self.cards_in(Zone::PhasedOut) {
            if self.object(*card)?.controller == player {
                phasing.push(*card);
            }
        }
        for card in &phasing {
            if let Some(cards) = self.zones.get_mut(&Zone::PhasedOut) {
                cards.retain(|candidate| candidate != card);
            }
            let successors = self.phased_out.remove(card).unwrap_or_default();
            let battlefield = self.zones.entry(Zone::Battlefield).or_default();
            let index = battlefield
                .iter()
                .position(|candidate| successors.contains(candidate))
                .unwrap_or(battlefield.len());
            battlefield.insert(index, *card);
            self.locations.insert(*card, Zone::Battlefield);
            self.object_mut(*card)?.summoning_sick = false;
        }
        if !phasing.is_empty() {
            self.validate_invariants()?;
        }
        Ok(phasing)
    }

    pub fn validate_invariants(&self) -> Result<(), GameError> {
        if self.players.is_empty() {
            return Err(GameError::InvariantViolation(
                "a game must contain at least one player".into(),
            ));
        }
        if !self.players.contains_key(&self.turn.active_player) {
            return Err(GameError::InvariantViolation(
                "active player is not in the game".into(),
            ));
        }
        if self.cards.len() != self.locations.len() || self.cards.len() != self.objects.len() {
            return Err(GameError::InvariantViolation(
                "card, location, and object counts differ".into(),
            ));
        }

        let mut seen_cards = IdSet::default();
        for (zone, cards) in &self.zones {
            for card in cards {
                if !seen_cards.insert(card.get()) {
                    return Err(GameError::InvariantViolation(format!(
                        "card {} exists in multiple zone entries",
                        card.get()
                    )));
                }
                if self.locations.get(card) != Some(zone) {
                    return Err(GameError::InvariantViolation(format!(
                        "card {} zone entry disagrees with its location",
                        card.get()
                    )));
                }
            }
        }

        let mut seen_objects = IdSet::default();
        for (card_id, card) in self.cards.iter() {
            if !seen_cards.contains(card_id.get()) {
                return Err(GameError::InvariantViolation(format!(
                    "card {} has no zone entry",
                    card_id.get()
                )));
            }
            if !seen_objects.insert(card.object_id.get()) {
                return Err(GameError::InvariantViolation(format!(
                    "object {} is shared by multiple cards",
                    card.object_id.get()
                )));
            }
            if !self.objects.contains_key(&card.object_id) {
                return Err(GameError::InvariantViolation(format!(
                    "card {} references missing object {}",
                    card_id.get(),
                    card.object_id.get()
                )));
            }
            self.validate_owned_zone(card.owner, self.locations[&card_id])?;
        }
        if seen_objects.len() != self.objects.len() {
            return Err(GameError::InvariantViolation(
                "an object is not referenced by a card".into(),
            ));
        }
        if self.phased_out.len() != self.cards_in(Zone::PhasedOut).len()
            || self
                .cards_in(Zone::PhasedOut)
                .iter()
                .any(|card| !self.phased_out.contains_key(card))
        {
            return Err(GameError::InvariantViolation(
                "phased-out record disagrees with the phased-out cards".into(),
            ));
        }
        for token in &self.tokens {
            // A phased-out token still exists (CR 702.26d: phasing is not a zone change).
            if !matches!(
                self.locations.get(token),
                Some(&Zone::Battlefield | &Zone::PhasedOut)
            ) {
                return Err(GameError::InvariantViolation(format!(
                    "token {} exists outside the battlefield",
                    token.get()
                )));
            }
        }
        Ok(())
    }

    fn allocate_card_id(&mut self) -> Result<u64, GameError> {
        let id = self.next_card_id;
        self.next_card_id = self
            .next_card_id
            .checked_add(1)
            .ok_or(GameError::IdentifierExhausted)?;
        Ok(id)
    }

    fn allocate_object_id(&mut self) -> Result<u64, GameError> {
        let id = self.next_object_id;
        self.next_object_id = self
            .next_object_id
            .checked_add(1)
            .ok_or(GameError::IdentifierExhausted)?;
        Ok(id)
    }

    fn require_player(&self, player: PlayerId) -> Result<(), GameError> {
        if self.players.contains_key(&player) {
            Ok(())
        } else {
            Err(GameError::UnknownPlayer(player))
        }
    }

    fn validate_owned_zone(&self, owner: PlayerId, zone: Zone) -> Result<(), GameError> {
        if let Some(zone_owner) = zone.owner() {
            self.require_player(zone_owner)?;
            if zone_owner != owner {
                return Err(GameError::InvalidOwnedZone { owner, zone });
            }
        }
        Ok(())
    }

    fn require_library_count(&self, player: PlayerId, count: usize) -> Result<(), GameError> {
        self.require_player(player)?;
        let available = self.cards_in(Zone::Library(player)).len();
        if available < count {
            Err(GameError::InsufficientLibrary {
                player,
                available,
                requested: count,
            })
        } else {
            Ok(())
        }
    }

    fn require_battlefield(&self, card: CardInstanceId) -> Result<(), GameError> {
        let actual = self.zone_of(card)?;
        if actual == Zone::Battlefield {
            Ok(())
        } else {
            Err(GameError::WrongZone {
                card,
                expected: Zone::Battlefield,
                actual,
            })
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameError {
    InvalidLibrarySearch(String),
    /// A resolving effect received a choice its rules do not allow.
    InvalidEffectChoice(String),
    NoPlayers,
    DuplicatePlayer(PlayerId),
    UnknownPlayer(PlayerId),
    UnknownCard(CardInstanceId),
    InvalidOwnedZone {
        owner: PlayerId,
        zone: Zone,
    },
    SameZone(Zone),
    InvalidZoneIndex {
        zone: Zone,
        index: usize,
        len: usize,
    },
    WrongZone {
        card: CardInstanceId,
        expected: Zone,
        actual: Zone,
    },
    EmptyLibrary(PlayerId),
    InsufficientLibrary {
        player: PlayerId,
        available: usize,
        requested: usize,
    },
    NoMatchingCard,
    EmptyChoice,
    ChoiceBoundTooLarge,
    NotCommander(CardInstanceId),
    NotCardOwner {
        card: CardInstanceId,
        player: PlayerId,
        owner: PlayerId,
    },
    NoLandPlaysRemaining,
    InsufficientMana {
        mana: Mana,
        available: u32,
        requested: u32,
    },
    EmptyCounterName,
    ArithmeticOverflow,
    IdentifierExhausted,
    InvariantViolation(String),
}

impl fmt::Display for GameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLibrarySearch(reason) => {
                write!(formatter, "invalid library search: {reason}")
            }
            Self::InvalidEffectChoice(reason) => {
                write!(formatter, "invalid effect choice: {reason}")
            }
            Self::NoPlayers => write!(formatter, "a game requires at least one player"),
            Self::DuplicatePlayer(player) => {
                write!(
                    formatter,
                    "player {} was added more than once",
                    player.get()
                )
            }
            Self::UnknownPlayer(player) => write!(formatter, "unknown player {}", player.get()),
            Self::UnknownCard(card) => write!(formatter, "unknown card {}", card.get()),
            Self::InvalidOwnedZone { owner, zone } => write!(
                formatter,
                "zone {zone:?} does not belong to card owner {}",
                owner.get()
            ),
            Self::SameZone(zone) => write!(formatter, "card is already in zone {zone:?}"),
            Self::InvalidZoneIndex { zone, index, len } => write!(
                formatter,
                "index {index} is invalid for zone {zone:?} of length {len}"
            ),
            Self::WrongZone {
                card,
                expected,
                actual,
            } => write!(
                formatter,
                "card {} is in {actual:?}, expected {expected:?}",
                card.get()
            ),
            Self::EmptyLibrary(player) => {
                write!(formatter, "player {} has an empty library", player.get())
            }
            Self::InsufficientLibrary {
                player,
                available,
                requested,
            } => write!(
                formatter,
                "player {} has {available} cards in library but {requested} were requested",
                player.get()
            ),
            Self::NoMatchingCard => write!(formatter, "no matching card was found"),
            Self::EmptyChoice => write!(formatter, "cannot choose from an empty range"),
            Self::ChoiceBoundTooLarge => write!(formatter, "choice bound does not fit in u64"),
            Self::NotCommander(card) => write!(formatter, "card {} is not a commander", card.get()),
            Self::NotCardOwner {
                card,
                player,
                owner,
            } => write!(
                formatter,
                "player {} cannot cast card {} owned by player {} as commander",
                player.get(),
                card.get(),
                owner.get()
            ),
            Self::NoLandPlaysRemaining => write!(formatter, "no land plays remain this turn"),
            Self::InsufficientMana {
                mana,
                available,
                requested,
            } => write!(
                formatter,
                "only {available} {mana:?} mana is available; {requested} was requested"
            ),
            Self::EmptyCounterName => write!(formatter, "counter name cannot be empty"),
            Self::ArithmeticOverflow => write!(formatter, "game-state arithmetic overflowed"),
            Self::IdentifierExhausted => write!(formatter, "game-state identifiers are exhausted"),
            Self::InvariantViolation(message) => {
                write!(formatter, "game-state invariant violation: {message}")
            }
        }
    }
}

impl Error for GameError {}

#[cfg(test)]
mod tests {
    use super::*;

    const ALICE: PlayerId = PlayerId::new(1);
    const BOB: PlayerId = PlayerId::new(2);

    fn game(seed: u64) -> GameState {
        GameState::new([ALICE, BOB], seed).unwrap()
    }

    #[test]
    fn card_for_object_follows_moves_tokens_and_an_unindexed_state() {
        let mut game = game(1);
        let card = game
            .register_card("Indexed", ALICE, Zone::Library(ALICE), false)
            .unwrap();
        let library_object = game.card(card).unwrap().object_id;
        assert_eq!(game.card_for_object(library_object), Some(card));
        let hand_object = game.move_card(card, Zone::Hand(ALICE)).unwrap();
        assert_eq!(game.card_for_object(hand_object), Some(card));
        assert_eq!(game.card_for_object(library_object), None);
        let token = game.create_token("Rabbit", ALICE).unwrap();
        let token_object = game.card(token).unwrap().object_id;
        assert_eq!(game.card_for_object(token_object), Some(token));
        let graveyard_object = game.move_card(token, Zone::Graveyard(ALICE)).unwrap();
        assert_eq!(game.card_for_object(token_object), None);
        assert_eq!(game.card_for_object(graveyard_object), None);
        // The index is a cache: ignored by equality, and a state without it (as after
        // deserializing, where it is skipped) answers the same through the scan.
        let mut restored = game.clone();
        restored.object_cards = ObjectCardIndex::default();
        assert_eq!(restored, game);
        assert_eq!(restored.card_for_object(hand_object), Some(card));
        assert_eq!(restored.card_for_object(library_object), None);
    }

    #[test]
    fn card_instance_occupies_exactly_one_zone_and_gets_new_object_on_move() {
        let mut game = game(1);
        let card = game
            .register_card("Persistent identity", ALICE, Zone::Library(ALICE), false)
            .unwrap();
        let library_object = game.card(card).unwrap().object_id;

        let hand_object = game.move_card(card, Zone::Hand(ALICE)).unwrap();

        assert_eq!(game.zone_of(card), Ok(Zone::Hand(ALICE)));
        assert!(game.cards_in(Zone::Library(ALICE)).is_empty());
        assert_eq!(game.cards_in(Zone::Hand(ALICE)), &[card]);
        assert_ne!(library_object, hand_object);
        assert_eq!(game.card(card).unwrap().id, card);
        assert!(game.validate_invariants().is_ok());
        assert_eq!(
            game.move_card(card, Zone::Hand(ALICE)),
            Err(GameError::SameZone(Zone::Hand(ALICE)))
        );
    }

    #[test]
    fn shuffle_and_bounded_choices_are_deterministic() {
        let mut first = game(42);
        let mut second = game(42);
        for index in 0..12 {
            first
                .register_card(format!("Card {index}"), ALICE, Zone::Library(ALICE), false)
                .unwrap();
            second
                .register_card(format!("Card {index}"), ALICE, Zone::Library(ALICE), false)
                .unwrap();
        }

        first.shuffle_library(ALICE).unwrap();
        second.shuffle_library(ALICE).unwrap();

        assert_eq!(
            first.cards_in(Zone::Library(ALICE)),
            second.cards_in(Zone::Library(ALICE))
        );
        assert_eq!(first.rng.choose_index(17), second.rng.choose_index(17));
        assert_eq!(first.rng.choose_index(0), Err(GameError::EmptyChoice));
    }

    /// Every random outcome is a pure function of (seed, stream, index): drawing from one
    /// stream never changes another stream's outcomes, a replay reproduces every outcome, and
    /// a keyed shuffle of a subset keeps the subset's relative order (branch isolation).
    #[test]
    fn keyed_choice_ignores_card_order_and_other_streams() {
        let cards: Vec<CardInstanceId> = (1..=6).map(CardInstanceId::from_index).collect();
        let mut reversed = cards.clone();
        reversed.reverse();
        let mut first = DeterministicRng::new(11);
        let mut second = DeterministicRng::new(11);
        second.shuffle_keyed(RngStream::BottomOrder, &mut reversed.clone());
        second.choose_index_in(RngStream::RandomNumber, 3).unwrap();
        assert_eq!(
            first.choose_keyed(RngStream::RandomDiscard, &cards),
            second.choose_keyed(RngStream::RandomDiscard, &reversed)
        );
        assert_eq!(first.draws(RngStream::RandomDiscard), 1);
        assert_eq!(first.choose_keyed(RngStream::RandomDiscard, &[]), None);
        assert_eq!(first.draws(RngStream::RandomDiscard), 1);
    }

    #[test]
    fn rng_streams_are_split_and_keyed_shuffles_are_branch_isolated() {
        let cards: Vec<CardInstanceId> = (1..=40).map(CardInstanceId).collect();
        let stream = RngStream::LibraryShuffle(ALICE);

        let mut plain = DeterministicRng::new(7);
        let mut first = cards.clone();
        plain.shuffle_keyed(stream, &mut first);
        let mut second = cards.clone();
        plain.shuffle_keyed(stream, &mut second);
        assert_ne!(first, cards);
        assert_ne!(first, second);

        // Replay: the same seed and the same draws reproduce every outcome.
        let mut replay = DeterministicRng::new(7);
        let mut again = cards.clone();
        replay.shuffle_keyed(stream, &mut again);
        assert_eq!(again, first);
        let mut replay_clone = replay.clone();
        assert_eq!(replay.choose_index(1000), replay_clone.choose_index(1000));

        // Stream isolation: other streams' draws leave the library shuffles unchanged.
        let mut busy = DeterministicRng::new(7);
        let mut bottom = cards[..5].to_vec();
        busy.shuffle_keyed(RngStream::BottomOrder, &mut bottom);
        busy.choose_index(17).unwrap();
        busy.shuffle(&mut [1, 2, 3, 4]).unwrap();
        let mut isolated = cards.clone();
        busy.shuffle_keyed(stream, &mut isolated);
        assert_eq!(isolated, first);
        assert_eq!(busy.draws(stream), 1);
        assert_eq!(busy.draws(RngStream::BottomOrder), 1);
        assert_ne!(busy.state(), replay.state());

        // Branch isolation: shuffling a library missing some cards (another branch found
        // them) keeps every shared card in the same relative order.
        let mut branch = DeterministicRng::new(7);
        let mut subset: Vec<CardInstanceId> = cards
            .iter()
            .copied()
            .filter(|card| card.get() % 3 != 0)
            .collect();
        branch.shuffle_keyed(stream, &mut subset);
        let expected: Vec<CardInstanceId> = first
            .iter()
            .copied()
            .filter(|card| card.get() % 3 != 0)
            .collect();
        assert_eq!(subset, expected);

        // Different seeds give different shuffles; player streams are independent.
        let mut other_seed = cards.clone();
        DeterministicRng::new(8).shuffle_keyed(stream, &mut other_seed);
        assert_ne!(other_seed, first);
        let mut other_player = cards.clone();
        DeterministicRng::new(7).shuffle_keyed(RngStream::LibraryShuffle(BOB), &mut other_player);
        assert_ne!(other_player, first);
    }

    #[test]
    fn draw_and_mill_use_library_top_and_fail_atomically() {
        let mut game = game(7);
        let bottom = game
            .register_card("Bottom", ALICE, Zone::Library(ALICE), false)
            .unwrap();
        let middle = game
            .register_card("Middle", ALICE, Zone::Library(ALICE), false)
            .unwrap();
        let top = game
            .register_card("Top", ALICE, Zone::Library(ALICE), false)
            .unwrap();

        assert_eq!(game.draw_card(ALICE), Ok(top));
        assert_eq!(game.mill_cards(ALICE, 1), Ok(vec![middle]));
        assert_eq!(game.cards_in(Zone::Library(ALICE)), &[bottom]);
        assert_eq!(game.cards_in(Zone::Hand(ALICE)), &[top]);
        assert_eq!(game.cards_in(Zone::Graveyard(ALICE)), &[middle]);

        let before = game.cards_in(Zone::Library(ALICE)).to_vec();
        assert_eq!(
            game.draw_cards(ALICE, 2),
            Err(GameError::InsufficientLibrary {
                player: ALICE,
                available: 1,
                requested: 2,
            })
        );
        assert_eq!(game.cards_in(Zone::Library(ALICE)), before);
    }

    #[test]
    fn commander_replacement_and_cast_count_drive_tax() {
        let mut game = game(9);
        let commander = game
            .register_card("Commander", ALICE, Zone::Command(ALICE), true)
            .unwrap();

        assert_eq!(game.commander_tax(commander), Ok(0));
        game.cast_commander(commander, ALICE).unwrap();
        assert_eq!(game.commander_tax(commander), Ok(2));
        game.move_card(commander, Zone::Battlefield).unwrap();
        game.move_card_with(
            commander,
            Zone::Graveyard(ALICE),
            MoveOptions {
                commander_replacement: true,
                ..MoveOptions::default()
            },
        )
        .unwrap();

        assert_eq!(game.zone_of(commander), Ok(Zone::Command(ALICE)));
        game.cast_commander(commander, ALICE).unwrap();
        assert_eq!(game.commander_tax(commander), Ok(4));
        assert_eq!(game.card(commander).unwrap().commander_casts, 2);
    }

    #[test]
    fn discount_calculation_handles_wide_intermediate_costs_and_rejects_tax_overflow() {
        let mut game = game(10);
        let reducer = game
            .register_card("Foundry Inspector", ALICE, Zone::Battlefield, false)
            .unwrap();
        let commander = game
            .register_card("Artifact Commander", ALICE, Zone::Command(ALICE), true)
            .unwrap();
        let mut definition = crate::generated::foundry_inspector::definition().clone();
        definition.name = "Artifact Commander".into();
        definition.mana_cost = vec![crate::ir::ManaSymbol::Generic(2)];
        definition.abilities.clear();
        let definitions = BTreeMap::from([
            (
                reducer,
                crate::generated::foundry_inspector::definition().clone(),
            ),
            (commander, definition),
        ]);
        game.cards.get_mut(&commander).unwrap().commander_casts = u32::MAX / 2;
        let before = game.clone();
        let cost = game
            .casting_cost(
                commander,
                ALICE,
                &definitions,
                &CostReductionChoice::Maximum,
            )
            .unwrap();
        assert_eq!(cost.symbols, [crate::ir::ManaSymbol::Generic(1)]);
        assert_eq!(cost.additional_generic, u32::MAX - 1);
        assert_eq!(game, before);
        game.cards.get_mut(&commander).unwrap().commander_casts = u32::MAX;
        assert_eq!(
            game.casting_cost(
                commander,
                ALICE,
                &definitions,
                &CostReductionChoice::Maximum
            ),
            Err(GameError::ArithmeticOverflow)
        );
    }

    #[test]
    fn controller_can_change_without_changing_owner() {
        let mut game = game(11);
        let permanent = game
            .register_card("Borrowed permanent", ALICE, Zone::Battlefield, false)
            .unwrap();

        game.set_controller(permanent, BOB).unwrap();

        assert_eq!(game.card(permanent).unwrap().owner, ALICE);
        assert_eq!(game.object(permanent).unwrap().controller, BOB);
        game.move_card(permanent, Zone::Graveyard(ALICE)).unwrap();
        assert_eq!(game.object(permanent).unwrap().controller, ALICE);
        assert_eq!(
            game.move_card(permanent, Zone::Hand(BOB)),
            Err(GameError::InvalidOwnedZone {
                owner: ALICE,
                zone: Zone::Hand(BOB),
            })
        );
    }

    #[test]
    fn additional_combats_are_distinct_combat_phases() {
        let mut game = game(13);
        game.turn.begin_combat();
        game.turn.add_combat().unwrap();
        game.turn.add_combat().unwrap();

        assert_eq!(game.turn.combat_number, 1);
        game.turn.finish_combat();
        assert_eq!(game.turn.phase, Phase::Combat);
        assert_eq!(game.turn.combat_number, 2);
        assert_eq!(game.turn.additional_combats_remaining, 1);
        game.turn.finish_combat();
        assert_eq!(game.turn.combat_number, 3);
        game.turn.finish_combat();
        assert_eq!(game.turn.phase, Phase::PostcombatMain);
        assert_eq!(game.turn.step, Step::Main);
    }

    #[test]
    fn end_turn_cleanup_clears_damage_and_mana_and_starts_next_turn() {
        let mut game = game(15);
        let alice_permanent = game
            .register_card("Alice permanent", ALICE, Zone::Battlefield, false)
            .unwrap();
        let bob_permanent = game
            .register_card("Bob permanent", BOB, Zone::Battlefield, false)
            .unwrap();
        game.add_counter(alice_permanent, "+1/+1", 2).unwrap();
        game.mark_damage(alice_permanent, 3).unwrap();
        game.mark_damage(bob_permanent, 4).unwrap();
        game.player_mut(ALICE)
            .unwrap()
            .add_mana(Mana::Green, 3)
            .unwrap();
        game.player_mut(BOB)
            .unwrap()
            .add_mana(Mana::Blue, 2)
            .unwrap();
        game.player_mut(BOB).unwrap().play_land().unwrap();

        game.finish_turn().unwrap();

        assert_eq!(game.turn.number, 2);
        assert_eq!(game.turn.active_player, BOB);
        assert_eq!(game.turn.phase, Phase::Beginning);
        assert_eq!(game.turn.step, Step::Untap);
        assert!(game.player(ALICE).unwrap().mana_pool.is_empty());
        assert!(game.player(BOB).unwrap().mana_pool.is_empty());
        assert_eq!(game.player(BOB).unwrap().land_plays_used, 0);
        assert_eq!(game.object(alice_permanent).unwrap().marked_damage, 0);
        assert_eq!(game.object(bob_permanent).unwrap().marked_damage, 0);
        assert_eq!(game.object(alice_permanent).unwrap().counters["+1/+1"], 2);
        assert!(game.object(alice_permanent).unwrap().summoning_sick);
        assert!(!game.object(bob_permanent).unwrap().summoning_sick);
    }

    #[test]
    fn battlefield_state_resets_when_an_object_changes_zones() {
        let mut game = game(17);
        let permanent = game
            .register_card("Reset me", ALICE, Zone::Battlefield, false)
            .unwrap();
        game.set_tapped(permanent, true).unwrap();
        game.add_counter(permanent, "charge", 3).unwrap();
        game.mark_damage(permanent, 2).unwrap();
        game.set_controller(permanent, BOB).unwrap();
        let old_object = game.card(permanent).unwrap().object_id;

        game.move_card(permanent, Zone::Exile).unwrap();
        let new_object = game.move_card(permanent, Zone::Battlefield).unwrap();
        let state = game.object(permanent).unwrap();

        assert_ne!(old_object, new_object);
        assert_eq!(state.controller, ALICE);
        assert!(!state.tapped);
        assert!(state.counters.is_empty());
        assert_eq!(state.marked_damage, 0);
        assert!(state.summoning_sick);
    }

    #[test]
    fn search_preserves_identity_and_can_shuffle_remaining_library() {
        let mut first = game(21);
        let mut second = game(21);
        for name in ["Forest", "Sol Ring", "Mountain", "Island"] {
            first
                .register_card(name, ALICE, Zone::Library(ALICE), false)
                .unwrap();
            second
                .register_card(name, ALICE, Zone::Library(ALICE), false)
                .unwrap();
        }

        let found_first = first
            .search_library(ALICE, Zone::Hand(ALICE), true, |card| {
                card.name == "Sol Ring"
            })
            .unwrap();
        let found_second = second
            .search_library(ALICE, Zone::Hand(ALICE), true, |card| {
                card.name == "Sol Ring"
            })
            .unwrap();

        assert_eq!(found_first, found_second);
        assert_eq!(first.card(found_first).unwrap().name, "Sol Ring");
        assert_eq!(
            first.cards_in(Zone::Library(ALICE)),
            second.cards_in(Zone::Library(ALICE))
        );
        assert!(first.validate_invariants().is_ok());
    }
}

#[cfg(test)]
mod library_search_tests {
    use super::*;
    use crate::ir::Effect;

    #[test]
    fn required_search_resolves_partially_or_empty_and_always_shuffles() {
        for available in 0..=2 {
            let player = PlayerId::new(0);
            let mut state = GameState::new([player], 12).unwrap();
            let mut definitions = BTreeMap::new();
            for _ in 0..available {
                let definition = crate::generated::forest::definition().clone();
                let card = state
                    .register_card(&definition.name, player, Zone::Library(player), false)
                    .unwrap();
                definitions.insert(card, definition);
            }
            let mut effect =
                crate::generated::rampant_growth::definition().abilities[0].effects[0].clone();
            if let Effect::SearchLibraryPut {
                minimum,
                maximum,
                fail_to_find,
                ..
            } = &mut effect
            {
                *minimum = 2;
                *maximum = 2;
                *fail_to_find = false;
            }
            let result = state
                .resolve_library_search(
                    player,
                    &effect,
                    &definitions,
                    LibrarySearchChoice::FirstLegal,
                )
                .unwrap();
            assert_eq!(result.selected.len(), available);
            assert!(result.shuffled);
            assert!(result.revealed.is_empty());
            assert_eq!(state.player(player).unwrap().land_plays_used, 0);
            state.validate_invariants().unwrap();
        }
    }

    #[test]
    fn search_keeps_commander_identity_and_requires_complete_library_definitions() {
        let player = PlayerId::new(0);
        let mut state = GameState::new([player], 12).unwrap();
        let definition = crate::generated::forest::definition().clone();
        let card = state
            .register_card(&definition.name, player, Zone::Library(player), true)
            .unwrap();
        let before = state.clone();
        let effect = &crate::generated::rampant_growth::definition().abilities[0].effects[0];
        assert!(
            state
                .resolve_library_search(
                    player,
                    effect,
                    &BTreeMap::new(),
                    LibrarySearchChoice::FirstLegal
                )
                .is_err()
        );
        assert_eq!(state, before);
        let definitions = BTreeMap::from([(card, definition)]);
        let old_object = state.card(card).unwrap().object_id;
        state
            .resolve_library_search(
                player,
                effect,
                &definitions,
                LibrarySearchChoice::FirstLegal,
            )
            .unwrap();
        assert!(state.card(card).unwrap().commander);
        assert_eq!(state.card(card).unwrap().commander_casts, 0);
        assert_ne!(state.card(card).unwrap().object_id, old_object);
        assert_eq!(state.card(card).unwrap().owner, player);
        state
            .move_card_with(
                card,
                Zone::Graveyard(player),
                MoveOptions {
                    commander_replacement: true,
                    ..MoveOptions::default()
                },
            )
            .unwrap();
        assert_eq!(state.zone_of(card).unwrap(), Zone::Command(player));
        state.validate_invariants().unwrap();
    }
}
