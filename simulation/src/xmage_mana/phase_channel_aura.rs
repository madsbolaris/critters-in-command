//! Fail-closed extraction of three local-`Ability`-variable shapes that the generic mana family
//! cannot map (each was "addEffect/addAbility called on unknown ability variable ability"):
//!
//! - Aggravated Assault: `Ability <v> = new ActivateAsSorceryActivatedAbility(Zone.BATTLEFIELD,
//!   new UntapAllControllerEffect(StaticFilters.FILTER_CONTROLLED_CREATURES, "Untap all
//!   creatures you control"), new ManaCostsImpl<>("<mana>"))`, then exactly one
//!   `<v>.addEffect(new AddCombatAndMainPhaseEffect())`, then `this.addAbility(<v>)`
//!   (`ir::is_aggravated_assault_ability`);
//! - Boseiju, Who Endures: `Ability <v> = new ChannelAbility("<mana>", new DestroyTargetEffect())`
//!   with exactly one each of its target-controller land search, its cost-reduction
//!   `InfoEffect`, `addTarget(new TargetPermanent(filterDestroy))`, and
//!   `setCostAdjuster(LegendaryCreatureCostAdjuster.instance)`, then
//!   `this.addAbility(<v>.addHint(LegendaryCreatureCostAdjuster.getHint()))`, with the card's
//!   two filters verified token for token (`ir::is_boseiju_channel_ability`);
//! - Wild Growth: `TargetPermanent <t> = new TargetLandPermanent()`, the spell ability's
//!   `addTarget(<t>)` and `addEffect(new AttachEffect(Outcome.AddAbility))`,
//!   `Ability <v> = new EnchantAbility(<t>)`, `this.addAbility(<v>)`, and the
//!   `EnchantedTappedTriggeredManaAbility` adding one colored mana to the enchanted land's
//!   controller (`ir::is_wild_growth_card`).
//!
//! Every statement that names one of these constructors, or a variable this family declared,
//! is routed here; any other shape (another overload, argument, filter, text, modifier,
//! duplicate, missing, or out-of-order statement) fails closed with a precise error. A
//! variable is tracked from its declaration to its single `this.addAbility`, never accepted
//! blanket-wise.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, anyhow, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, Condition, Cost, Effect, ManaSymbol, Trigger, TriggerEvent, TriggerScope,
};

/// Constructors and members whose presence routes a statement to this family.
const ROUTED: [&str; 12] = [
    "ActivateAsSorceryActivatedAbility",
    "UntapAllControllerEffect",
    "AddCombatAndMainPhaseEffect",
    "ChannelAbility",
    "SearchLibraryPutInPlayTargetControllerEffect",
    "LegendaryCreatureCostAdjuster",
    "getSpellAbility",
    "TargetLandPermanent",
    "EnchantAbility",
    "EnchantedTappedTriggeredManaAbility",
    "AddManaToManaPoolTargetControllerEffect",
    "AttachEffect",
];

/// Boseiju, Who Endures' card-local filters at the pinned XMage commit: `filterDestroy` is
/// "artifact, enchantment, or nonbasic land an opponent controls" (`ir::boseiju_channel_target`)
/// and `filterSearch` is "land card with a basic land type"
/// (`ir::land_with_basic_land_type_filter`). The declarations and the single static
/// initializer must equal this text token for token.
const BOSEIJU_FILTERS: &str = r#"private static final FilterPermanent filterDestroy
            = new FilterPermanent("artifact, enchantment, or nonbasic land an opponent controls");
    private static final FilterCard filterSearch = new FilterLandCard("land card with a basic land type");

    static {
        filterDestroy.add(TargetController.OPPONENT.getControllerPredicate());
        filterDestroy.add(Predicates.or(
                CardType.ARTIFACT.getPredicate(),
                CardType.ENCHANTMENT.getPredicate(),
                Predicates.and(
                        Predicates.not(SuperType.BASIC.getPredicate()),
                        CardType.LAND.getPredicate()
                )
        ));
        filterSearch.add(Predicates.or(
                SubType.PLAINS.getPredicate(),
                SubType.ISLAND.getPredicate(),
                SubType.SWAMP.getPredicate(),
                SubType.MOUNTAIN.getPredicate(),
                SubType.FOREST.getPredicate()
        ));
    }"#;

const ASSAULT_DECLARATION: &str = r#"Ability $VAR = new ActivateAsSorceryActivatedAbility(Zone.BATTLEFIELD, new UntapAllControllerEffect(StaticFilters.FILTER_CONTROLLED_CREATURES, "Untap all creatures you control"), new ManaCostsImpl<>($MANA))"#;
const ASSAULT_COMBAT: &str = "$VAR.addEffect(new AddCombatAndMainPhaseEffect())";
const CHANNEL_DECLARATION: &str =
    "Ability $VAR = new ChannelAbility($MANA, new DestroyTargetEffect())";
const CHANNEL_SEARCH: &str = r#"$VAR.addEffect(new SearchLibraryPutInPlayTargetControllerEffect(new TargetCardInLibrary(filterSearch), false, Outcome.PutLandInPlay, "that player"))"#;
const CHANNEL_INFO: &str = r#"$VAR.addEffect(new InfoEffect("This ability costs {1} less to activate for each legendary creature you control"))"#;
const CHANNEL_TARGET: &str = "$VAR.addTarget(new TargetPermanent(filterDestroy))";
const CHANNEL_ADJUSTER: &str = "$VAR.setCostAdjuster(LegendaryCreatureCostAdjuster.instance)";
const CHANNEL_ADDED: &str =
    "this.addAbility($VAR.addHint(LegendaryCreatureCostAdjuster.getHint()))";
const AURA_TARGET: &str = "TargetPermanent $VAR = new TargetLandPermanent()";
const AURA_SPELL_TARGET: &str = "this.getSpellAbility().addTarget($VAR)";
const AURA_SPELL_EFFECT: &str =
    "this.getSpellAbility().addEffect(new AttachEffect(Outcome.AddAbility))";
const AURA_ENCHANT: &str = "Ability $VAR = new EnchantAbility($TARGET)";
const ADDED: &str = "this.addAbility($VAR)";
const AURA_MANA_TRIGGER: &str = r#"this.addAbility(new EnchantedTappedTriggeredManaAbility(new AddManaToManaPoolTargetControllerEffect(new Mana(ColoredManaSymbol.$COLOR), "their").setText($TEXT)))"#;

#[derive(Clone, Debug)]
enum Pending {
    Assault {
        ability: Box<Ability>,
        combat: bool,
    },
    Channel {
        mana: Vec<ManaSymbol>,
        search: bool,
        info: bool,
        target: bool,
        adjuster: bool,
    },
    AuraTarget {
        spell_target: bool,
    },
    Enchant {
        target: String,
    },
}

/// The family's state across one constructor body.
#[derive(Default)]
pub(super) struct PhaseChannelAura {
    pending: BTreeMap<String, Pending>,
    /// Whether the spell ability's `AttachEffect` was added.
    spell_effect: bool,
    /// Whether the enchant-land spell ability and "Enchant land" were already emitted.
    enchant_emitted: bool,
    filters_verified: bool,
}

/// Match `statement` against `template` token for token. Template tokens `$NAME` capture one
/// identifier (`$VAR`, `$TARGET`, `$COLOR`) or one string literal (`$MANA`, `$TEXT`).
fn match_template(statement: &str, template: &str) -> Result<Option<BTreeMap<String, String>>> {
    let actual = crate::xmage::java_tokens(statement)?;
    let expected = crate::xmage::java_tokens(template)?;
    if actual.len() != expected.len() {
        return Ok(None);
    }
    let identifier = Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$")?;
    let mut captures = BTreeMap::new();
    for (token, pattern) in actual.iter().zip(&expected) {
        if let Some(name) = pattern.strip_prefix('$') {
            let literal = matches!(name, "MANA" | "TEXT");
            let valid = if literal {
                token.starts_with('"')
            } else {
                identifier.is_match(token)
            };
            if !valid {
                return Ok(None);
            }
            if let Some(previous) = captures.insert(name.to_owned(), token.clone())
                && previous != *token
            {
                return Ok(None);
            }
        } else if token != pattern {
            return Ok(None);
        }
    }
    Ok(Some(captures))
}

fn string_literal(token: &str) -> Result<&str> {
    token
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .filter(|inner| !inner.contains('\\'))
        .ok_or_else(|| anyhow!("unmapped string literal {token}"))
}

fn plain_mana(literal: &str) -> Result<Vec<ManaSymbol>> {
    let raw = string_literal(literal)?;
    let symbols = crate::xmage::parse_mana_symbols(raw)?;
    if symbols.is_empty()
        || symbols
            .iter()
            .any(|symbol| matches!(symbol, ManaSymbol::X | ManaSymbol::Generic(0)))
        || !Regex::new(r"^(?:\{[^}]+\})+$")?.is_match(raw)
    {
        bail!("unmapped mana cost {literal} (only a nonempty mana cost without {{X}} is mapped)");
    }
    Ok(symbols)
}

fn mentions(statement: &str, word: &str) -> Result<bool> {
    Ok(Regex::new(&format!(r"\b{}\b", regex::escape(word)))?.is_match(statement))
}

/// Verify Boseiju's two card-local filters (`BOSEIJU_FILTERS`): the declarations and static
/// initializer appear exactly once, there is no other static initializer, and each filter is
/// referenced only there and in its one mapped use.
fn verify_boseiju_filters(source: &str) -> Result<()> {
    let unmappable = || {
        anyhow!(
            "unmapped ChannelAbility filters (only Boseiju, Who Endures' filterDestroy and filterSearch are mapped)"
        )
    };
    let tokens = crate::xmage::java_tokens(&super::strip_comments(source))?;
    let expected = crate::xmage::java_tokens(BOSEIJU_FILTERS)?;
    let occurrences = tokens
        .windows(expected.len())
        .filter(|window| *window == expected.as_slice())
        .count();
    let static_blocks = tokens
        .windows(2)
        .filter(|window| window[0] == "static" && window[1] == "{")
        .count();
    let references = |name: &str| {
        tokens
            .iter()
            .enumerate()
            .filter(|(index, token)| {
                token.as_str() == name && (*index == 0 || tokens[index - 1] != ".")
            })
            .count()
    };
    // filterDestroy: declaration, two `add`s, the target. filterSearch: declaration, one
    // `add`, the search target.
    if occurrences != 1
        || static_blocks != 1
        || references("filterDestroy") != 4
        || references("filterSearch") != 3
    {
        return Err(unmappable());
    }
    Ok(())
}

fn mapped(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

impl PhaseChannelAura {
    /// Route one constructor statement. `Ok(None)`: not this family's statement. Otherwise the
    /// statement was consumed, with any completed abilities and the constructors it mapped.
    pub(super) fn route(
        &mut self,
        statement: &str,
        source: &str,
    ) -> Result<Option<(Vec<Ability>, BTreeSet<String>)>> {
        let pending_variable = self
            .pending
            .keys()
            .find(|variable| mentions(statement, variable).unwrap_or(false))
            .cloned();
        let routed = ROUTED
            .iter()
            .any(|name| mentions(statement, name).unwrap_or(false));
        if pending_variable.is_none() && !routed {
            return Ok(None);
        }
        if let Some(variable) = &pending_variable {
            return self.member(statement, variable, source).map(Some);
        }
        self.declaration(statement, source).map(Some)
    }

    fn declaration(
        &mut self,
        statement: &str,
        source: &str,
    ) -> Result<(Vec<Ability>, BTreeSet<String>)> {
        if let Some(captures) = match_template(statement, ASSAULT_DECLARATION)? {
            let variable = captures["VAR"].clone();
            let mana = plain_mana(&captures["MANA"])?;
            self.declare(
                variable,
                Pending::Assault {
                    ability: Box::new(Ability {
                        kind: AbilityKind::Activated,
                        trigger: None,
                        activation_condition: Some(Condition::SorcerySpeed),
                        cost: Cost::Mana(mana),
                        targets: vec![],
                        effects: vec![Effect::UntapAllControlledCreatures],
                    }),
                    combat: false,
                },
            )?;
            return Ok((
                vec![],
                mapped(&[
                    "ActivateAsSorceryActivatedAbility",
                    "UntapAllControllerEffect",
                    "ManaCostsImpl",
                ]),
            ));
        }
        if let Some(captures) = match_template(statement, CHANNEL_DECLARATION)? {
            let variable = captures["VAR"].clone();
            let mana = plain_mana(&captures["MANA"])?;
            self.declare(
                variable,
                Pending::Channel {
                    mana,
                    search: false,
                    info: false,
                    target: false,
                    adjuster: false,
                },
            )?;
            if !self.filters_verified {
                verify_boseiju_filters(source)?;
                self.filters_verified = true;
            }
            return Ok((
                vec![],
                mapped(&[
                    "ChannelAbility",
                    "DestroyTargetEffect",
                    "FilterPermanent",
                    "FilterLandCard",
                ]),
            ));
        }
        if let Some(captures) = match_template(statement, AURA_TARGET)? {
            if self
                .pending
                .values()
                .any(|pending| matches!(pending, Pending::AuraTarget { .. }))
                || self.enchant_emitted
            {
                bail!("only one TargetLandPermanent aura target is mapped: {statement}");
            }
            self.declare(
                captures["VAR"].clone(),
                Pending::AuraTarget {
                    spell_target: false,
                },
            )?;
            return Ok((vec![], mapped(&["TargetLandPermanent"])));
        }
        if match_template(statement, AURA_SPELL_EFFECT)?.is_some() {
            if self.spell_effect || self.enchant_emitted {
                bail!("duplicate or late enchant spell AttachEffect: {statement}");
            }
            self.spell_effect = true;
            return Ok((vec![], mapped(&["AttachEffect"])));
        }
        if let Some(captures) = match_template(statement, AURA_MANA_TRIGGER)? {
            let mana = match captures["COLOR"].as_str() {
                "W" => ManaSymbol::White,
                "U" => ManaSymbol::Blue,
                "B" => ManaSymbol::Black,
                "R" => ManaSymbol::Red,
                "G" => ManaSymbol::Green,
                other => bail!("unmapped ColoredManaSymbol {other}"),
            };
            let symbol = &captures["COLOR"];
            if string_literal(&captures["TEXT"])?
                != format!("its controller adds an additional {{{symbol}}}")
            {
                bail!(
                    "unmapped EnchantedTappedTriggeredManaAbility text {} (only \"its controller adds an additional {{{symbol}}}\" is mapped)",
                    captures["TEXT"]
                );
            }
            return Ok((
                vec![Ability {
                    kind: AbilityKind::Triggered,
                    trigger: Some(Trigger {
                        event: TriggerEvent::EnchantedPermanentTappedForMana,
                        condition: None,
                        scope: TriggerScope::Controller,
                    }),
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::AddManaToEnchantedPermanentController {
                        mana,
                        amount: 1,
                    }],
                }],
                mapped(&[
                    "EnchantedTappedTriggeredManaAbility",
                    "AddManaToManaPoolTargetControllerEffect",
                    "Mana",
                ]),
            ));
        }
        bail!("unmapped activate-as-sorcery, channel, or aura statement: {statement}")
    }

    fn declare(&mut self, variable: String, pending: Pending) -> Result<()> {
        if self.pending.insert(variable.clone(), pending).is_some() {
            bail!("duplicate pending ability variable {variable}");
        }
        Ok(())
    }

    fn member(
        &mut self,
        statement: &str,
        variable: &str,
        _source: &str,
    ) -> Result<(Vec<Ability>, BTreeSet<String>)> {
        let mut pending = self
            .pending
            .remove(variable)
            .expect("routed variable is pending");
        let result = self.member_of(statement, variable, &mut pending);
        // A completed variable (`Ok` with abilities, or the aura target turned into its
        // Enchant variable) is not reinserted.
        match &result {
            Ok((abilities, _)) if !abilities.is_empty() => {}
            Ok(_)
                if matches!(pending, Pending::AuraTarget { .. })
                    && self.pending.values().any(
                        |other| matches!(other, Pending::Enchant { target } if target == variable),
                    ) => {}
            _ => {
                self.pending.insert(variable.to_owned(), pending);
            }
        }
        result
    }

    fn member_of(
        &mut self,
        statement: &str,
        variable: &str,
        pending: &mut Pending,
    ) -> Result<(Vec<Ability>, BTreeSet<String>)> {
        let unmapped = |kind: &str, allowed: &str| {
            anyhow!(
                "unmapped statement on the {kind} variable {variable} (only {allowed} are mapped): {statement}"
            )
        };
        let is = |template: &str| -> Result<bool> {
            Ok(match_template(statement, template)?
                .is_some_and(|captures| captures.get("VAR").map(String::as_str) == Some(variable)))
        };
        match pending {
            Pending::Assault { ability, combat } => {
                if is(ASSAULT_COMBAT)? && !*combat {
                    *combat = true;
                    return Ok((vec![], mapped(&["AddCombatAndMainPhaseEffect"])));
                }
                if is(ADDED)? && *combat {
                    let mut ability = (**ability).clone();
                    ability.effects.push(Effect::AdditionalCombatAndMainPhase);
                    return Ok((vec![ability], BTreeSet::new()));
                }
                Err(unmapped(
                    "ActivateAsSorceryActivatedAbility",
                    "one addEffect(new AddCombatAndMainPhaseEffect()) then this.addAbility",
                ))
            }
            Pending::Channel {
                mana,
                search,
                info,
                target,
                adjuster,
            } => {
                for (template, flag, names) in [
                    (
                        CHANNEL_SEARCH,
                        &mut *search,
                        &[
                            "SearchLibraryPutInPlayTargetControllerEffect",
                            "TargetCardInLibrary",
                        ][..],
                    ),
                    (CHANNEL_INFO, &mut *info, &["InfoEffect"][..]),
                    (CHANNEL_TARGET, &mut *target, &["TargetPermanent"][..]),
                    (CHANNEL_ADJUSTER, &mut *adjuster, &[][..]),
                ] {
                    if is(template)? {
                        if *flag {
                            bail!(
                                "duplicate statement on the ChannelAbility variable {variable}: {statement}"
                            );
                        }
                        *flag = true;
                        return Ok((vec![], mapped(names)));
                    }
                }
                if is(CHANNEL_ADDED)? {
                    if !(*search && *info && *target && *adjuster) {
                        bail!(
                            "ChannelAbility variable {variable} added before its search effect, cost-reduction InfoEffect, filterDestroy target, and LegendaryCreatureCostAdjuster"
                        );
                    }
                    return Ok((
                        vec![Ability {
                            kind: AbilityKind::Activated,
                            trigger: None,
                            activation_condition: None,
                            cost: Cost::Composite(vec![
                                Cost::ManaReducedPerLegendaryCreature(mana.clone()),
                                Cost::DiscardSource,
                            ]),
                            targets: vec![crate::ir::boseiju_channel_target()],
                            effects: vec![
                                Effect::DestroyTarget,
                                Effect::TargetControllerMaySearchLandWithBasicLandTypeOntoBattlefield,
                            ],
                        }],
                        BTreeSet::new(),
                    ));
                }
                Err(unmapped(
                    "ChannelAbility",
                    "Boseiju's search addEffect, cost-reduction InfoEffect, addTarget(filterDestroy), setCostAdjuster, and this.addAbility(.addHint)",
                ))
            }
            Pending::AuraTarget { spell_target } => {
                if is(AURA_SPELL_TARGET)? && !*spell_target {
                    *spell_target = true;
                    return Ok((vec![], BTreeSet::new()));
                }
                if let Some(captures) = match_template(statement, AURA_ENCHANT)?
                    && captures["TARGET"] == variable
                {
                    if !*spell_target {
                        bail!(
                            "EnchantAbility declared before the spell ability targets {variable}"
                        );
                    }
                    self.declare(
                        captures["VAR"].clone(),
                        Pending::Enchant {
                            target: variable.to_owned(),
                        },
                    )?;
                    return Ok((vec![], mapped(&["EnchantAbility"])));
                }
                Err(unmapped(
                    "TargetLandPermanent",
                    "this.getSpellAbility().addTarget and one Ability <v> = new EnchantAbility",
                ))
            }
            Pending::Enchant { target } => {
                if is(ADDED)? {
                    if !self.spell_effect {
                        bail!(
                            "EnchantAbility {variable} added before the spell ability's AttachEffect"
                        );
                    }
                    self.enchant_emitted = true;
                    return Ok((
                        vec![
                            Ability {
                                kind: AbilityKind::Spell,
                                trigger: None,
                                activation_condition: None,
                                cost: Cost::None,
                                targets: vec![crate::ir::land_permanent_target()],
                                effects: vec![Effect::AttachToTarget],
                            },
                            Ability {
                                kind: AbilityKind::Static,
                                trigger: None,
                                activation_condition: None,
                                cost: Cost::None,
                                targets: vec![],
                                effects: vec![Effect::EnchantLand],
                            },
                        ],
                        BTreeSet::new(),
                    ));
                }
                Err(unmapped(
                    &format!("EnchantAbility({target})"),
                    "this.addAbility",
                ))
            }
        }
    }

    /// Fail if a declared variable was never added, or an aura's spell parts were left
    /// without their Enchant ability.
    pub(super) fn finish(&self) -> Result<()> {
        if !self.pending.is_empty() {
            let unadded = self.pending.keys().map(String::as_str).collect::<Vec<_>>();
            bail!(
                "activate-as-sorcery, channel, or aura variables were never added to the card: {unadded:?}"
            );
        }
        if self.spell_effect && !self.enchant_emitted {
            bail!("enchant spell AttachEffect without an added EnchantAbility");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_capture_identifiers_and_literals_only() {
        let captures = match_template(
            r#"Ability a = new ChannelAbility("{1}{G}", new DestroyTargetEffect())"#,
            CHANNEL_DECLARATION,
        )
        .unwrap()
        .unwrap();
        assert_eq!(captures["VAR"], "a");
        assert_eq!(captures["MANA"], "\"{1}{G}\"");
        assert!(
            match_template(
                r#"Ability a = new ChannelAbility(cost, new DestroyTargetEffect())"#,
                CHANNEL_DECLARATION
            )
            .unwrap()
            .is_none()
        );
        assert!(
            match_template("this.addAbility(\"x\")", ADDED)
                .unwrap()
                .is_none()
        );
        assert!(plain_mana("\"{X}{R}\"").is_err());
        assert!(plain_mana("\"\"").is_err());
        assert!(plain_mana("\"{0}\"").is_err());
        assert_eq!(
            plain_mana("\"{3}{R}{R}\"").unwrap(),
            vec![ManaSymbol::Generic(3), ManaSymbol::Red, ManaSymbol::Red]
        );
    }

    const ASSAULT: &str =
        include_str!("../../references/xmage/cards/aggravated-assault/source.java");
    const BOSEIJU: &str =
        include_str!("../../references/xmage/cards/boseiju-who-endures/source.java");
    const GROWTH: &str = include_str!("../../references/xmage/cards/wild-growth/source.java");

    fn extract(name: &str, class: &str, source: &str) -> Result<crate::ir::CardDefinition, String> {
        crate::xmage::extract_card(source, name, class)
            .map(|extracted| extracted.card)
            .map_err(|error| format!("{error:#}"))
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "{from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        assert_eq!(
            &extract("Aggravated Assault", "AggravatedAssault", ASSAULT).unwrap(),
            crate::generated::aggravated_assault::definition()
        );
        assert_eq!(
            &extract("Boseiju, Who Endures", "BoseijuWhoEndures", BOSEIJU).unwrap(),
            crate::generated::boseiju_who_endures::definition()
        );
        assert_eq!(
            &extract("Wild Growth", "WildGrowth", GROWTH).unwrap(),
            crate::generated::wild_growth::definition()
        );
    }

    #[test]
    fn renamed_local_variables_are_tracked() {
        let rename = |source: &str, to: &str| {
            source
                .replace("Ability ability", &format!("Ability {to}"))
                .replace("ability.", &format!("{to}."))
                .replace("(ability", &format!("({to}"))
        };
        let assault = rename(ASSAULT, "extraCombat");
        assert_eq!(
            &extract("Aggravated Assault", "AggravatedAssault", &assault).unwrap(),
            crate::generated::aggravated_assault::definition()
        );
        let boseiju = rename(BOSEIJU, "channel");
        assert_eq!(
            &extract("Boseiju, Who Endures", "BoseijuWhoEndures", &boseiju).unwrap(),
            crate::generated::boseiju_who_endures::definition()
        );
        let growth = GROWTH
            .replace("auraTarget", "landTarget")
            .replace("Ability ability", "Ability enchant")
            .replace("addAbility(ability)", "addAbility(enchant)");
        assert_eq!(
            &extract("Wild Growth", "WildGrowth", &growth).unwrap(),
            crate::generated::wild_growth::definition()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let assault = |from: &str, to: &str| {
            (
                "Aggravated Assault",
                "AggravatedAssault",
                edited(ASSAULT, from, to),
            )
        };
        let boseiju = |from: &str, to: &str| {
            (
                "Boseiju, Who Endures",
                "BoseijuWhoEndures",
                edited(BOSEIJU, from, to),
            )
        };
        let growth = |from: &str, to: &str| ("Wild Growth", "WildGrowth", edited(GROWTH, from, to));
        let cases = [
            // Aggravated Assault: the effect added to an unknown variable, the ability added
            // twice or never, a second effect, timing, zone, filter, and mana changes.
            assault("ability.addEffect", "other.addEffect"),
            assault("this.addAbility(ability)", "this.addAbility(other)"),
            assault(
                "this.addAbility(ability);",
                "this.addAbility(ability);\n        this.addAbility(ability);",
            ),
            assault("this.addAbility(ability);", ""),
            assault(
                "ability.addEffect(new AddCombatAndMainPhaseEffect());",
                "ability.addEffect(new AddCombatAndMainPhaseEffect());\n        ability.addEffect(new AddCombatAndMainPhaseEffect());",
            ),
            assault("ability.addEffect(new AddCombatAndMainPhaseEffect());", ""),
            assault(
                "new ActivateAsSorceryActivatedAbility(",
                "new SimpleActivatedAbility(",
            ),
            assault("Zone.BATTLEFIELD", "Zone.GRAVEYARD"),
            assault(
                "StaticFilters.FILTER_CONTROLLED_CREATURES",
                "StaticFilters.FILTER_CONTROLLED_PERMANENT",
            ),
            assault("\"{3}{R}{R}\"", "\"{X}{R}{R}\""),
            assault(
                "new AddCombatAndMainPhaseEffect()",
                "new AddCombatAndMainPhaseEffect(2)",
            ),
            // Boseiju: channel cost, effects, target filter, adjuster, search arguments, and
            // the card-local filters.
            boseiju(
                "new ChannelAbility(\"{1}{G}\"",
                "new ChannelAbility(\"{X}{G}\"",
            ),
            boseiju("new DestroyTargetEffect()", "new ExileTargetEffect()"),
            boseiju("ability.addTarget", "other.addTarget"),
            boseiju("ability.setCostAdjuster", "other.setCostAdjuster"),
            boseiju(
                "ability.setCostAdjuster(LegendaryCreatureCostAdjuster.instance);",
                "",
            ),
            boseiju(
                "LegendaryCreatureCostAdjuster.instance",
                "AffinityForArtifactsCostAdjuster.instance",
            ),
            boseiju(
                "new TargetPermanent(filterDestroy)",
                "new TargetPermanent(filterSearch)",
            ),
            boseiju("TargetController.OPPONENT", "TargetController.YOU"),
            boseiju("CardType.ENCHANTMENT.getPredicate(),", ""),
            boseiju(
                "Predicates.not(SuperType.BASIC.getPredicate())",
                "SuperType.BASIC.getPredicate()",
            ),
            boseiju(
                "SubType.FOREST.getPredicate()",
                "SubType.DESERT.getPredicate()",
            ),
            boseiju("new FilterLandCard(", "new FilterCard("),
            boseiju(
                "Outcome.PutLandInPlay, \"that player\"",
                "Outcome.PutLandInPlay, \"you\"",
            ),
            boseiju(
                "new TargetCardInLibrary(filterSearch), false",
                "new TargetCardInLibrary(filterSearch), true",
            ),
            boseiju(
                "This ability costs {1} less to activate for each legendary creature you control\"",
                "This ability costs {2} less\"",
            ),
            boseiju(
                "this.addAbility(ability.addHint(LegendaryCreatureCostAdjuster.getHint()));",
                "",
            ),
            // Wild Growth: target kind, the enchant ability's target variable, attachment,
            // trigger text and mana.
            growth("new TargetLandPermanent()", "new TargetCreaturePermanent()"),
            growth(
                "new EnchantAbility(auraTarget)",
                "new EnchantAbility(otherTarget)",
            ),
            growth("this.getSpellAbility().addTarget(auraTarget);", ""),
            growth(
                "new AttachEffect(Outcome.AddAbility)",
                "new AttachEffect(Outcome.Detriment)",
            ),
            growth("this.addAbility(ability);", ""),
            growth("this.addAbility(ability);", "this.addAbility(other);"),
            growth(
                "new Mana(ColoredManaSymbol.G)",
                "new Mana(ColoredManaSymbol.G, 2)",
            ),
            growth(
                "\"its controller adds an additional {G}\"",
                "\"its controller adds {G}\"",
            ),
            growth("\"their\"", "\"your\""),
            growth(
                "new EnchantedTappedTriggeredManaAbility(",
                "new EnchantedTappedTriggeredManaAbility(Zone.ALL, ",
            ),
        ];
        // A land with only the channel ability extracts (each ability is exact), but it is not
        // Boseiju's card shape: scenario generation leaves only the definition scenario (the
        // importer rejects it) and the goldfish preflight rejects it.
        let channel_only = extract(
            "Boseiju, Who Endures",
            "BoseijuWhoEndures",
            &edited(BOSEIJU, "this.addAbility(new GreenManaAbility());", ""),
        )
        .unwrap();
        assert_eq!(crate::scenario::generate_scenarios(&channel_only).len(), 1);
        for (index, (name, class, source)) in cases.into_iter().enumerate() {
            assert!(
                extract(name, class, &source).is_err(),
                "case {index}: {name} accepted:\n{source}"
            );
        }
    }
}
