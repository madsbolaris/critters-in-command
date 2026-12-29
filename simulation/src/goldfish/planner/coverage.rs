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
pub const HELD_BY_POLICY: &[(&str, &str)] = &[];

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
        if matches!(
            definition.other_face.as_deref(),
            Some(OtherFace::ModalBack(_))
        ) {
            gaps.push("modal double-faced land: face choice not driven".into());
        }
    } else if definition
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
    {
        gaps.push("instant/sorcery: the planner casts no instants or sorceries yet".into());
    } else if !castable_permanent(definition) {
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
/// `cast_permanent_paying_mana`: a mana cost without `{X}` or Phyrexian mana, not an Aura.
pub(super) fn castable_permanent(definition: &CardDefinition) -> bool {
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

/// A fetch land's ability: activated, sacrifices its source, searches for a land onto the
/// battlefield, no targets (`Planner::activate_fetch`).
pub(super) fn is_fetch_ability(ability: &Ability) -> bool {
    ability.kind == AbilityKind::Activated
        && ability.targets.is_empty()
        && cost_has_sacrifice(&ability.cost)
        && ability.effects.iter().any(|effect| {
            matches!(effect, Effect::SearchLibraryPut { filter, destination: Zone::Battlefield, .. }
                if filter.card_types.contains(&CardType::Land))
        })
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
    )
}

fn ability_gap(ability: &Ability) -> Option<String> {
    match ability.kind {
        AbilityKind::Static => None,
        AbilityKind::Spell => None,
        AbilityKind::Mana => {
            if mana_cost_in(&ability.cost) {
                Some("mana ability with a mana cost (filter): not planned".into())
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
                return Some("targeted trigger: target choice not driven".into());
            }
            resolution_gap(&ability.effects)
        }
        AbilityKind::Activated => {
            if is_fetch_ability(ability) {
                return resolution_gap(&ability.effects);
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
        .filter(|effect| effects::resolution_choice(effect) == ChoiceKind::Unsupported)
        .map(short_effect)
        .collect();
    (!blocked.is_empty()).then(|| format!("resolution not driven: {}", blocked.join(", ")))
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
