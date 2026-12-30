//! Fail-closed preflight of the engine planner (`planner`): for every distinct card of a
//! deck, whether the planner drives every way the card is used.
//!
//! - **supported**: the planner plays/casts it and answers every choice its abilities need
//!   as they resolve (`effects::resolution_choice`); its static abilities are the verified
//!   engine's.
//! - **held by policy**: the card or one of its activated abilities is deliberately never
//!   used, with a reason (`HELD_BY_POLICY`); legal, and listed in the shortcut audit.
//! - **unsupported**: anything else. The benchmark refuses a deck with any unsupported card.
//!
//! The rules are deliberately narrow: whatever is not recognised here is unsupported.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::ir::{
    Ability, AbilityKind, CardDefinition, CardType, Cost, Effect, ManaSymbol, OtherFace, Subtype,
    TriggerEvent, Zone,
};

use super::effects::{self, ChoiceKind};

/// Cards (or one activated ability of a card, `"<name> #<ability index>"`) the planner never
/// uses on purpose, with the reason. Empty until a deck's policy needs one; each entry must
/// also be in `reports/shortcut-audit.md`.
pub const HELD_BY_POLICY: &[(&str, &str)] = &[
    // Shortcut audit P10 (old runtime #6): interaction with no legal useful target against
    // passive opponents (P1); exact there, revisit with versus profiles.
    ("Abrade", NO_TARGET),
    ("Beast Within", NO_TARGET),
    ("Chaos Warp", NO_TARGET),
    ("Krosan Grip", NO_TARGET),
    ("Deflecting Swat", NO_TARGET),
    ("Force of Vigor", NO_TARGET),
    ("Untimely Malfunction", NO_TARGET),
    ("Heroic Intervention", NO_TARGET),
    ("Vandalblast", NO_TARGET),
    ("Subterranean Tremors", NO_TARGET),
    // Slice 15 (Baylen, P10 extended): removal with only own legal targets against passive
    // opponents, and own-permanent protection with nothing to protect from.
    ("Path to Exile", NO_TARGET),
    ("Swords to Plowshares", NO_TARGET),
    ("Generous Gift", NO_TARGET),
    ("Clever Concealment", NO_TARGET),
    // Eiganjo's channel needs an attacking or blocking creature target: opponents have none.
    ("Eiganjo, Seat of the Empire #1", NO_TARGET),
    // Claim Jumper's enters trigger needs an opponent with more lands: they have none. (In a
    // head-to-head it fires; `Planner::resolve_repeated_search` answers it, audit D9.)
    ("Claim Jumper #1", CANNOT_FIRE),
    ("Burgeoning #0", CANNOT_FIRE),
    // P55: never cast (`NEVER_CAST`): its only ability cannot fire (old runtime holds it too).
    ("Burgeoning", CANNOT_FIRE),
    ("Coveted Jewel #2", CANNOT_FIRE),
    ("Cosmic Cube #0", CANNOT_FIRE),
    ("Tyrranax Rex #2", CANNOT_FIRE),
    // Shortcut audit P11 (old runtime #10): optional activations the policy never uses.
    ("Horizon of Progress #1", UNUSED_ACTIVATION),
    ("Horizon of Progress #2", UNUSED_ACTIVATION),
    ("Command Beacon #1", UNUSED_ACTIVATION),
    ("Belbe's Portal #1", UNUSED_ACTIVATION),
    ("Trumpeting Carnosaur #2", UNUSED_ACTIVATION),
    ("Fanatic of Rhonas #2", UNUSED_ACTIVATION),
    ("Boseiju, Who Endures #1", UNUSED_ACTIVATION),
    ("Sokenzan, Crucible of Defiance #1", UNUSED_ACTIVATION),
    ("Hanweir Battlements #2", UNUSED_ACTIVATION),
    // Slice 15 (Baylen): sacrificing a land to draw is never used (slower, small).
    ("Horizon Canopy #2", UNUSED_ACTIVATION),
    // P40: crew is never used (with Bello the Module is already a creature on the
    // planner's turns; without Bello: slower).
    ("Mole Module #2", UNUSED_ACTIVATION),
    // P42: Etali's {9}{G/P} transform is never used (the old runtime used it before combat
    // when it made the attack lethal: slower).
    ("Etali, Primal Conqueror #2", UNUSED_ACTIVATION),
    // P43: never cast, so its vote trigger never resolves.
    ("Coercive Portal", NEVER_CAST_REASON),
    ("Coercive Portal #0", NEVER_CAST_REASON),
    // P44 (Baylen): Aura Shards' only legal targets are the planner's own artifacts and
    // enchantments (passive opponents have none), so it is never cast (exact use: nothing).
    ("Aura Shards", NO_TARGET),
    ("Aura Shards #0", NO_TARGET),
    // P44: mana abilities with a mana cost (filters, Nykthos, Three Tree City) are never
    // used; the plain {T} abilities are (slower).
    ("Nykthos, Shrine to Nyx #1", COSTED_MANA),
    ("Sungrass Prairie #0", COSTED_MANA),
    ("Three Tree City #2", COSTED_MANA),
    ("Wooded Bastion #1", COSTED_MANA),
    ("Wooded Bastion #2", COSTED_MANA),
    ("Wooded Bastion #3", COSTED_MANA),
    // P44: Crop Rotation (sacrifice a land: search a land onto the battlefield) is never
    // cast (slower).
    ("Crop Rotation", UNUSED_ACTIVATION),
    // Old runtime #16: the Disk is activated only when it destroys more opposing
    // permanents than own ones; passive opponents have none (P1), so never.
    ("Nevinyrral's Disk #1", NO_OPPOSING_PERMANENTS),
    // Old runtime #11 (P39): adventure halves are never cast; the main face is cast as
    // any permanent.
    ("Monster Manual", ADVENTURE_NEVER_CAST),
    ("Pollen-Shield Hare", ADVENTURE_NEVER_CAST),
];

const CANNOT_FIRE: &str =
    "trigger event cannot occur against passive opponents (P1: no lands, attacks or targeting)";
const NO_OPPOSING_PERMANENTS: &str =
    "board wipe only used when it hits more opposing permanents; passive opponents have none (P1)";
const NO_TARGET: &str = "interaction: no legal useful target against passive opponents (P1)";
const ADVENTURE_NEVER_CAST: &str =
    "adventure half never cast; the main face is (old runtime #11, slower)";
const NEVER_CAST_REASON: &str = "never cast, put or free-cast: its vote needs the opponents' votes (old runtime #12 casts it late; slower)";
const COSTED_MANA: &str = "mana ability with a mana cost never used by the mana planner (slower)";
const UNUSED_ACTIVATION: &str = "optional activation never used by the policy (old runtime #10)";

#[derive(Clone, Debug, Default, Serialize)]
pub struct CoverageReport {
    /// Every distinct card name with its status: "supported", "held: <reason>", or
    /// "unsupported: <reasons>".
    pub cards: BTreeMap<String, String>,
    pub unsupported: BTreeMap<String, Vec<String>>,
    pub held: BTreeMap<String, String>,
}

/// Classify every distinct card of `deck` (the commander at `commander_index`).
pub fn coverage(deck: &[CardDefinition], commander_index: usize) -> CoverageReport {
    let mut report = CoverageReport::default();
    for (index, definition) in deck.iter().enumerate() {
        if report.cards.contains_key(&definition.name) {
            continue;
        }
        let mut reasons = card_gaps(definition);
        if index == commander_index && !castable_permanent(definition) {
            reasons.push("commander is not castable by the planner".into());
        }
        let mut held_reasons = Vec::new();
        reasons.retain(|reason| {
            let key = held_key(&definition.name, reason);
            match HELD_BY_POLICY.iter().find(|(name, _)| *name == key) {
                Some((_, why)) => {
                    held_reasons.push((*why).to_owned());
                    false
                }
                None => true,
            }
        });
        let status = if !reasons.is_empty() {
            report
                .unsupported
                .insert(definition.name.clone(), reasons.clone());
            format!("unsupported: {}", reasons.join("; "))
        } else if !held_reasons.is_empty() {
            let why = held_reasons.join("; ");
            report.held.insert(definition.name.clone(), why.clone());
            format!("held: {why}")
        } else {
            "supported".into()
        };
        report.cards.insert(definition.name.clone(), status);
    }
    report
}

/// The `HELD_BY_POLICY` key a gap reason is held under: the card name for the card itself,
/// `"<name> #<index>"` for one ability (reasons start with `"ability <index>"`).
fn held_key(name: &str, reason: &str) -> String {
    match reason
        .strip_prefix("ability ")
        .and_then(|rest| rest.split(':').next())
        .and_then(|index| index.trim().parse::<usize>().ok())
    {
        Some(index) => format!("{name} #{index}"),
        None => name.to_owned(),
    }
}

/// Every reason the planner can't fully use `definition` (empty: supported).
fn card_gaps(definition: &CardDefinition) -> Vec<String> {
    let mut gaps = Vec::new();
    let land = definition.card_types.contains(&CardType::Land);
    if land {
        // A modal double-faced land: the planner plays the face with the better land score
        // (`Planner::play_land`), so the back face must be a land it fully drives too.
        if let Some(OtherFace::ModalBack(back)) = definition.other_face.as_deref() {
            if back.card_types.contains(&CardType::Land) {
                for gap in card_gaps(back) {
                    gaps.push(format!("back face: {gap}"));
                }
            } else {
                gaps.push("modal double-faced card with a nonland back: not driven".into());
            }
        }
    } else if definition
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
    {
        if let Some(gap) = spell_cast_gap(definition) {
            gaps.push(format!("instant/sorcery: {gap}"));
        }
    } else if !castable_permanent(definition) && !super::xtokens::is_x_permanent(definition) {
        gaps.push(format!(
            "permanent spell not castable by the planner ({})",
            permanent_cast_gap(definition)
        ));
    }
    if matches!(
        definition.other_face.as_deref(),
        Some(OtherFace::Adventure(_))
    ) {
        gaps.push("adventure half not cast by the planner".into());
    }
    for (index, ability) in definition.abilities.iter().enumerate() {
        if let Some(gap) = ability_gap(ability) {
            gaps.push(format!("ability {index}: {gap}"));
        }
    }
    gaps
}

fn permanent_cast_gap(definition: &CardDefinition) -> &'static str {
    if definition.mana_cost.contains(&ManaSymbol::X) {
        "{X} cost"
    } else if definition.mana_cost.contains(&ManaSymbol::PhyrexianGreen) {
        "Phyrexian mana"
    } else if definition.subtypes.contains(&Subtype::Aura) {
        "Aura target"
    } else if definition.mana_cost.is_empty() {
        "no mana cost"
    } else {
        "unknown"
    }
}

/// A nonland permanent card the planner casts from hand (or the command zone) with
/// `cast_permanent_paying_mana`: a mana cost without `{X}` or Phyrexian mana, not an Aura
/// (except the two Aura ramp cards, cast on a land by `Planner::cast_with_plan`).
/// Cards the planner never casts, puts or free-casts: Coercive Portal (P43), whose upkeep
/// vote needs the opponents' votes (the old runtime's predictor; not ported; old runtime #12
/// also never tutors, puts or free-casts it, but casts it late when the predictor expects
/// homage: **slower**, small), Aura Shards (P44), whose only targets against passive
/// opponents would be the planner's own permanents, and Burgeoning (P55, the old runtime's
/// `is_held_land_trigger_overload_card`): its only ability triggers when an opponent plays a
/// land, which passive opponents never do, so casting it only spends {G} (and, cast first, a
/// turn-1 Exploration's extra land drop).
pub(super) const NEVER_CAST: &[&str] = &["Coercive Portal", "Aura Shards", "Burgeoning"];

pub(super) fn is_never_cast(definition: &CardDefinition) -> bool {
    NEVER_CAST.contains(&definition.name.as_str())
}

pub(super) fn castable_permanent(definition: &CardDefinition) -> bool {
    if is_never_cast(definition) {
        return false;
    }
    if is_aura_ramp(definition) {
        return true;
    }
    !definition.card_types.iter().any(|kind| {
        matches!(
            kind,
            CardType::Land | CardType::Instant | CardType::Sorcery | CardType::Battle
        )
    }) && !definition.mana_cost.is_empty()
        && !definition.mana_cost.contains(&ManaSymbol::X)
        && !definition.mana_cost.contains(&ManaSymbol::PhyrexianGreen)
        && !definition.subtypes.contains(&Subtype::Aura)
}

/// Wild Growth (enchant land) and Utopia Sprawl (enchant Forest, as-enters colour): Auras
/// the planner casts on one of its lands (`Planner::aura_land_target`, P16).
pub(super) fn is_aura_ramp(definition: &CardDefinition) -> bool {
    crate::ir::is_wild_growth_card(definition) || crate::ir::is_utopia_sprawl_card(definition)
}

/// An instant or sorcery the planner casts from hand in its main phase with
/// `cast_spell_paying_mana` (mode 0, no targets, no X, no convoke).
pub(super) fn castable_spell(definition: &CardDefinition) -> bool {
    definition
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
        && spell_cast_gap(definition).is_none()
}

/// Why the planner can't cast an instant or sorcery (None: castable). Narrow on purpose:
/// exactly one spell ability with no cost of its own, no targets, a plain mana cost, and
/// every effect one whose resolution the planner answers (`effects::resolution_choice`).
fn spell_cast_gap(definition: &CardDefinition) -> Option<String> {
    // Jeska's Will: its exile mode only (P29), cast by `Planner::cast_last_resort`.
    // Tibalt's Trickery: only its own fodder flip (P41), `Planner::cast_trickery_flip`.
    // For the Common Good: X and target chosen by its own policy (`baylen`, P53).
    if crate::ir::is_jeskas_will_card(definition)
        || super::trickery::is_trickery(definition)
        || super::baylen::is_common_good(definition)
    {
        return None;
    }
    if definition.mana_cost.is_empty() {
        return Some("no mana cost (alternative cost not driven)".into());
    }
    // Finale of Devastation's X is chosen by its own policy (`finale`, P20).
    if definition.mana_cost.contains(&ManaSymbol::X)
        && !super::finale::is_finale(definition)
        && !super::xtokens::is_x_token_spell(definition)
        && !super::finale::is_chord(definition)
    {
        return Some("{X} cost: X choice not driven".into());
    }
    if definition.mana_cost.contains(&ManaSymbol::PhyrexianGreen) {
        return Some("Phyrexian mana not driven".into());
    }
    if definition.other_face.is_some() {
        return Some("two-faced spell: face choice not driven".into());
    }
    // Modal spells with an answered untargeted mode (P38).
    if super::modal::answered_modes(definition).is_some() {
        return None;
    }
    let spells: Vec<&Ability> = definition
        .abilities
        .iter()
        .filter(|ability| ability.kind == AbilityKind::Spell)
        .collect();
    let [spell] = spells.as_slice() else {
        return Some(format!("{} spell abilities: not driven", spells.len()));
    };
    if spell.cost != Cost::None {
        return Some(format!("additional cost not driven: {:?}", spell.cost));
    }
    if spell.activation_condition.is_some() {
        return Some("cast condition not driven".into());
    }
    if !spell.targets.is_empty() {
        return Some("target choice not driven".into());
    }
    for effect in &spell.effects {
        match effects::resolution_choice(effect) {
            ChoiceKind::Unsupported => {
                return Some(format!("resolution not driven: {}", short_effect(effect)));
            }
            // Only a tutor then a random discard (`random::shape`, P19).
            ChoiceKind::LibraryOrGraveyard
                if !super::finale::is_finale(definition)
                    && !super::finale::is_chord(definition) =>
            {
                return Some(format!(
                    "library/graveyard search not driven: {}",
                    short_effect(effect)
                ));
            }
            ChoiceKind::RandomDiscard if super::random::shape(definition).is_none() => {
                return Some(format!(
                    "random discard shape not driven: {}",
                    short_effect(effect)
                ));
            }
            _ => {}
        }
    }
    None
}

/// The mode the planner chooses for a modal self-entry trigger (shortcut audit P14): the
/// first mode with no targets whose effects all resolve without an answer (The Mightstone
/// and Weakstone draws two, as in the old runtime #17).
pub(super) fn modal_entry_mode(modes: &[crate::ir::AbilityMode]) -> Option<usize> {
    modes.iter().position(|mode| {
        mode.targets.is_empty()
            && mode
                .effects
                .iter()
                .all(|effect| effects::resolution_choice(effect) == ChoiceKind::None)
    })
}

/// Spells the planner casts only as a last resort (`Planner::cast_last_resort`, old runtime
/// `cast_last_resort_spell`): Commune with Dinosaurs' look-and-pick. They are never cast by
/// `cast_next` nor counted as castable by the tutors (as in the old `is_castable_card`).
/// Spells cast only by their own policy step, never by `cast_next` (P15, P19).
pub(super) fn is_deferred_spell(definition: &CardDefinition) -> bool {
    is_last_resort_spell(definition)
        || super::random::is_random_tutor(definition)
        || super::finale::is_finale(definition)
        || super::xtokens::is_x_token_spell(definition)
        || super::finale::is_chord(definition)
        || super::trickery::is_trickery(definition)
        || super::baylen::is_common_good(definition)
}

pub(super) fn is_last_resort_spell(definition: &CardDefinition) -> bool {
    crate::ir::is_jeskas_will_card(definition)
        || castable_spell(definition)
            && definition.abilities.iter().any(|ability| {
                ability.kind == AbilityKind::Spell
                    && ability.effects.iter().any(|effect| {
                        matches!(effect, Effect::LookAtTopCardsPickToHandRestToBottom { .. })
                    })
            })
}

/// A fetch land's ability: activated, sacrifices its source, searches for a land onto the
/// battlefield, no targets (`Planner::activate_fetch`).
pub(super) fn is_fetch_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.targets.is_empty()
        && cost_has_sacrifice(&ability.cost)
        && ability.effects.iter().any(is_land_search)
}

/// A library search that puts a land onto the battlefield: the filter names the land card
/// type, or only land subtypes (fetch lands: "Mountain or Plains card"). Land types appear
/// only on lands (CR 205.3i), so such a filter finds only land cards.
pub(super) fn is_land_search(effect: &Effect) -> bool {
    matches!(effect, Effect::SearchLibraryPut { filter, destination: Zone::Battlefield, .. }
        if filter.card_types.contains(&CardType::Land)
            || (filter.card_types.is_empty()
                && !filter.subtypes_any.is_empty()
                && filter.subtypes_any.iter().all(is_land_subtype)))
}

/// Basic land types and the nonbasic land types (CR 205.3i).
fn is_land_subtype(subtype: &Subtype) -> bool {
    match subtype {
        Subtype::Forest | Subtype::Mountain => true,
        Subtype::Named(name) => matches!(
            name.as_str(),
            "Plains"
                | "Island"
                | "Swamp"
                | "Cave"
                | "Desert"
                | "Gate"
                | "Lair"
                | "Locus"
                | "Mine"
                | "Power-Plant"
                | "Sphere"
                | "Tower"
                | "Town"
                | "Urza's"
        ),
        _ => false,
    }
}

fn cost_has_sacrifice(cost: &Cost) -> bool {
    match cost {
        Cost::SacrificeSource => true,
        Cost::Composite(costs) => costs.iter().any(cost_has_sacrifice),
        _ => false,
    }
}

/// Events whose triggers the planner's turn structure and the engine's actions put on the
/// stack: beginning of upkeep, draw step and first main phase (`begin_step`), and events the
/// engine raises itself during the actions the planner takes (entering, dying, land plays,
/// casts, taps, attacks, combat damage). Anything else (beginning of combat, end step, ...)
/// would never trigger in a planner game and fails closed.
fn trigger_driven(event: &TriggerEvent) -> bool {
    matches!(
        event,
        TriggerEvent::EntersBattlefield
            | TriggerEvent::Upkeep
            | TriggerEvent::Draw
            | TriggerEvent::BeginningOfFirstMain
            | TriggerEvent::LandPlayed
            | TriggerEvent::SpellCast
            | TriggerEvent::Attacks
            | TriggerEvent::DealsCombatDamageToPlayer
            | TriggerEvent::Dies
            | TriggerEvent::PermanentTappedForMana
            | TriggerEvent::EnchantedPermanentTappedForMana
            // Raised by `engine::queue_entry_triggers`, the same pass as EntersBattlefield,
            // for every entry the engine performs (casts, searches, tokens).
            | TriggerEvent::ControlledCreatureEnters { .. }
            | TriggerEvent::ThisOrAnotherControlledCreatureEnters { .. }
            | TriggerEvent::CreatureEntersUnderYourControl
            | TriggerEvent::NontokenCreatureEntersUnderYourControl
            | TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn
            | TriggerEvent::ThisOrAnotherControlledRabbitEnters
            | TriggerEvent::OneOrMoreOtherControlledRabbitsBatsBirdsMiceEnter
            // Raised by `attackers_declared` (the planner's attack declaration).
            | TriggerEvent::YouAttack
            // Raised by `activate` for an ability whose cost taps its source.
            | TriggerEvent::PermanentTapped
            // Raised by the engine's mana activation and cast paths.
            | TriggerEvent::YouTapPermanentForColorlessMana
            | TriggerEvent::YouCastColorlessSpell
            // Raised by `begin_step(BeginningOfFirstMain)` with the lore counter (P34).
            | TriggerEvent::SagaChapter { .. }
            // Raised by `activate` for a non-mana ability (Rings of Brighthearth, P37).
            | TriggerEvent::YouActivateNonManaAbility
            // Raised by the engine's dies pass for an equipped creature (Skullclamp, P50).
            | TriggerEvent::EquippedCreatureDies
            // Raised by `GainClassLevel` as it resolves (Caretaker's Talent, P51).
            | TriggerEvent::SourceBecomesClassLevel(_)
    )
}

fn ability_gap(ability: &Ability) -> Option<String> {
    match ability.kind {
        AbilityKind::Static => None,
        AbilityKind::Spell => None,
        AbilityKind::Mana => {
            if mana_cost_in(&ability.cost) {
                Some("mana ability with a mana cost (filter): not planned".into())
            } else if tap_permanents_in(&ability.cost)
                && super::tokens::tap_tokens_cost(ability).is_none()
            {
                Some("mana ability tapping other permanents: not planned".into())
            } else {
                None
            }
        }
        AbilityKind::Replacement => {
            for effect in &ability.effects {
                match effect {
                    Effect::SelfEntry { replacement } => {
                        if !effects::entry_replacement_supported(replacement) {
                            return Some(format!(
                                "entry replacement not answered: {replacement:?}"
                            ));
                        }
                    }
                    Effect::EntersWithXPlusOneCounters => {}
                    other => return Some(format!("replacement effect not reviewed: {other:?}")),
                }
            }
            None
        }
        AbilityKind::Triggered => {
            let event = ability.trigger.as_ref().map(|trigger| &trigger.event)?;
            if !trigger_driven(event) {
                return Some(format!("trigger event not driven: {event:?}"));
            }
            if !ability.targets.is_empty() {
                // Answered by the planner's standing target ranking (P48).
                if super::baylen::ranked_trigger(ability) {
                    return resolution_gap(&ability.effects);
                }
                return Some("targeted trigger: target choice not driven".into());
            }
            if let [Effect::Modal { modes }] = ability.effects.as_slice() {
                // Modal self-entry triggers: the planner queues the mode before the cast
                // (`modal_entry_mode`, shortcut audit P14). Other modal triggers fail closed.
                // Warren Warleader: the mode is queued at the declaration (P49).
                if super::baylen::attack_modal_trigger(ability) {
                    return None;
                }
                if *event != TriggerEvent::EntersBattlefield {
                    return Some(format!(
                        "modal trigger on {event:?}: mode choice not driven"
                    ));
                }
                if modal_entry_mode(modes).is_none() {
                    return Some("modal trigger: no untargeted answered mode".into());
                }
                return None;
            }
            resolution_gap(&ability.effects)
        }
        AbilityKind::Activated => {
            if is_fetch_ability(ability) {
                return resolution_gap(&ability.effects);
            }
            if super::tokens::tap_tokens_kind(ability).is_some()
                || super::ring::is_ring_draw(ability)
                || super::forge::is_forge_exile(ability)
                || super::assault::is_assault(ability)
                || super::haste::is_haste_grant(ability)
                || super::saga::is_mana_token_maker(ability)
                || super::equip::is_equip(ability)
                || super::baylen::is_level_up(ability)
                || super::baylen::untap_count(ability).is_some()
            {
                return resolution_gap(&ability.effects);
            }
            if let Some(policy) = super::activations::policy_kind(ability) {
                // A put-from-hand resolves with the policy's pick (`activate_policy_ability`).
                let effects: Vec<Effect> = ability
                    .effects
                    .iter()
                    .filter(|effect| {
                        !(policy == super::activations::Policy::PutFromHand
                            && matches!(effect, Effect::PutFromHandOntoBattlefield { .. }))
                    })
                    .cloned()
                    .collect();
                return resolution_gap(&effects);
            }
            Some(format!(
                "activated ability not used by the planner: {}",
                short_effects(&ability.effects)
            ))
        }
    }
}

fn resolution_gap(effects: &[Effect]) -> Option<String> {
    let blocked: Vec<String> = effects
        .iter()
        .filter(|effect| {
            matches!(
                effects::resolution_choice(effect),
                ChoiceKind::Unsupported
                    | ChoiceKind::RandomDiscard
                    | ChoiceKind::LibraryOrGraveyard
            )
        })
        .map(short_effect)
        .collect();
    (!blocked.is_empty()).then(|| format!("resolution not driven: {}", blocked.join(", ")))
}

fn tap_permanents_in(cost: &Cost) -> bool {
    match cost {
        Cost::TapPermanents { .. } => true,
        Cost::Composite(costs) => costs.iter().any(tap_permanents_in),
        _ => false,
    }
}

fn mana_cost_in(cost: &Cost) -> bool {
    match cost {
        Cost::Mana(_) => true,
        Cost::Composite(costs) => costs.iter().any(mana_cost_in),
        _ => false,
    }
}

/// An effect's variant name (the IR's Debug form up to the first field).
fn short_effect(effect: &Effect) -> String {
    let text = format!("{effect:?}");
    text.split([' ', '(', '{'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn short_effects(effects: &[Effect]) -> String {
    effects
        .iter()
        .map(short_effect)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Markdown table of a coverage report (`planner-coverage`).
pub fn render_markdown(deck_name: &str, report: &CoverageReport) -> String {
    let mut out = format!(
        "### {deck_name}: {} distinct cards, {} supported, {} held by policy, {} unsupported\n\n",
        report.cards.len(),
        report.cards.len() - report.unsupported.len() - report.held.len(),
        report.held.len(),
        report.unsupported.len()
    );
    out.push_str("| Card | Planner status |\n|---|---|\n");
    for (name, status) in &report.cards {
        out.push_str(&format!("| {name} | {} |\n", status.replace('|', "\\|")));
    }
    out
}
