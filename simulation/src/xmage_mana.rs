use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, AffectedPlayer, CardDefinition, CardType, Condition, ControllerPredicate,
    Cost, CounterType, Duration, Effect, EntryReplacement, Keyword, ManaSymbol, ObjectFilter,
    PermanentFilter, SearchLibraryFilter, TargetSpec, Zone,
};
use crate::xmage::parse_mana_symbols;

mod phase_channel_aura;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManaPermanentExtraction {
    pub card: CardDefinition,
    pub diagnostics: Vec<ManaDiagnostic>,
    pub mapped_constructors: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManaDiagnostic {
    UnrepresentedAbility { constructor: String },
}

#[derive(Clone, Debug)]
struct PendingAbility {
    ability: Ability,
}

pub fn validate_basic_land_constructor(
    source: &str,
    mana_constructor: &str,
    frame_method: &str,
) -> Result<()> {
    let body = strip_comments(primary_constructor_body(source)?);
    let superclass = Regex::new(&format!(
        r"^super\s*\(\s*(?:ownerId|null)\s*,\s*(?:setInfo|null)\s*,\s*new\s+{}\s*\(\s*\)\s*\)$",
        regex::escape(mana_constructor)
    ))?;
    let frame = Regex::new(&format!(
        r"^this\.frameColor\.{}\s*\(\s*true\s*\)$",
        regex::escape(frame_method)
    ))?;
    let mut superclass_calls = 0;
    for statement in split_statements(&body)? {
        if superclass.is_match(&statement) {
            superclass_calls += 1;
        } else if !frame.is_match(&statement) {
            bail!("unmapped basic-land constructor statement: {statement}");
        }
    }
    if superclass_calls != 1 {
        bail!("basic land requires exactly one mapped superclass constructor");
    }
    Ok(())
}

pub fn extract_mana_permanent(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<ManaPermanentExtraction>> {
    if !characteristics.abilities.is_empty() {
        bail!("caller-supplied card characteristics must not contain abilities");
    }

    let body = primary_constructor_body(source)?;
    let statements = split_statements(&strip_comments(body))?;
    let mut pending = BTreeMap::<String, PendingAbility>::new();
    let mut abilities = Vec::new();
    let mut diagnostics = Vec::new();
    let mut mapped_constructors = BTreeSet::new();
    let mut recognized_family = false;
    let mut unmapped_statements = Vec::new();
    let superclass = Regex::new(
        r#"^super\s*\(\s*(?:ownerId|null)\s*,\s*(?:setInfo|null)\s*,\s*new\s+CardType\s*\[\s*\]\s*\{\s*CardType\.[A-Z_]+(?:\s*,\s*CardType\.[A-Z_]+)*\s*\}\s*,\s*"[{}A-Z0-9/]*"\s*\)$"#,
    )?;
    let enum_characteristic = Regex::new(
        r"^this\.(?:subtype\.add\(SubType\.[A-Z0-9_]+(?:\s*,\s*SubType\.[A-Z0-9_]+)*|supertype\.add\(SuperType\.[A-Z0-9_]+(?:\s*,\s*SuperType\.[A-Z0-9_]+)*)\)$",
    )?;
    let pt_characteristic =
        Regex::new(r"^this\.(?:power|toughness)\s*=\s*new\s+MageInt\s*\(\s*-?\d+\s*\)$")?;
    let mut superclass_calls = 0;
    let mut pt_fields = BTreeSet::new();
    let singleton = Regex::new(
        r"^this\.addAbility\s*\(\s*([A-Za-z][A-Za-z0-9_]*)\.getInstance\s*\(\s*\)\s*\)$",
    )?;

    // Inventors' Fair's metalcraft family: pending tutor variables awaiting their hinted
    // `addAbility`, and whether any metalcraft statement was seen.
    let mut metalcraft_pending = BTreeSet::<String>::new();
    let mut metalcraft_seen = false;
    // Akroma's Memorial: `CompoundAbility` variables (keyword lists) awaiting their grant.
    let mut compounds = BTreeMap::<String, Vec<Keyword>>::new();
    // The Mightstone and Weakstone: ETB-draw ability variables awaiting their `addAbility`
    // (with whether their single mapped `addMode` was seen), and the meld statements seen.
    let mut etb_pending = BTreeMap::<String, (Ability, bool)>::new();
    let mut meld_seen = [0usize; MELD_STATEMENTS.len()];
    // Aggravated Assault's, Boseiju's, and Wild Growth's local ability variables.
    let mut phase_channel_aura = phase_channel_aura::PhaseChannelAura::default();

    for statement in statements {
        let statement = statement.trim();
        // Routed first: a channel ability variable's cost-reduction `InfoEffect` is not a meld
        // reminder.
        if let Some((routed, mapped)) = phase_channel_aura.route(statement, source)? {
            recognized_family = true;
            mapped_constructors.extend(mapped);
            abilities.extend(routed);
            continue;
        }
        if is_meld_statement(statement) {
            recognized_family = true;
            meld_seen[parse_meld_statement(statement)?] += 1;
            continue;
        }
        if statement.contains(COVETED_JEWEL_TRIGGER_NAME) {
            let (ability, mapped) = parse_coveted_jewel_trigger(statement, source)?;
            recognized_family = true;
            mapped_constructors.extend(mapped);
            abilities.push(ability);
            continue;
        }
        if let Some(variable) = etb_pending
            .keys()
            .find(|variable| {
                Regex::new(&format!(r"\b{}\b", regex::escape(variable)))
                    .is_ok_and(|pattern| pattern.is_match(statement))
            })
            .cloned()
        {
            if parse_added_variable(statement)?.as_deref() == Some(variable.as_str()) {
                let (ability, _) = etb_pending
                    .remove(&variable)
                    .expect("pending ETB variable was found");
                abilities.push(ability);
                continue;
            }
            let (ability, moded) = etb_pending
                .get_mut(&variable)
                .expect("pending ETB variable was found");
            if *moded
                || !Regex::new(&format!(
                    r"^{}\s*\.\s*addMode\s*\(",
                    regex::escape(&variable)
                ))?
                .is_match(statement)
            {
                bail!(
                    "unmapped statement on the {ETB_TRIGGER} variable {variable} (only one addMode and this.addAbility({variable}) are mapped): {statement}"
                );
            }
            *ability = parse_enters_mode(statement, ability)?;
            *moded = true;
            mapped_constructors.extend(
                ["Mode", "BoostTargetEffect", "TargetCreaturePermanent"].map(str::to_owned),
            );
            continue;
        }
        if statement.contains("addMode") {
            bail!("addMode is only mapped on a pending {ETB_TRIGGER} draw variable: {statement}");
        }
        // Every statement naming metalcraft (or the conditional activated ability) is routed
        // to the exact Inventors' Fair shapes first, so any other shape fails closed.
        if statement.contains(METALCRAFT_CONDITION)
            || statement.contains(METALCRAFT_HINT)
            || statement.contains(ACTIVATE_IF_CONDITION)
        {
            recognized_family = true;
            metalcraft_seen = true;
            match parse_metalcraft_statement(statement)? {
                MetalcraftStatement::Trigger(ability, mapped) => {
                    mapped_constructors.extend(mapped);
                    abilities.push(ability);
                }
                MetalcraftStatement::Tutor(variable, ability, mapped) => {
                    if pending.contains_key(&variable) {
                        bail!("duplicate pending ability variable {variable}");
                    }
                    mapped_constructors.extend(mapped);
                    pending.insert(variable.clone(), PendingAbility { ability });
                    metalcraft_pending.insert(variable);
                }
                MetalcraftStatement::AddWithHint(variable) => {
                    if !metalcraft_pending.remove(&variable) {
                        bail!(
                            "{METALCRAFT_HINT} is only mapped on a pending metalcraft tutor, not {variable}"
                        );
                    }
                    let parsed = pending.remove(&variable).with_context(|| {
                        format!("addAbility called with unknown ability variable {variable}")
                    })?;
                    mapped_constructors.insert(METALCRAFT_HINT.to_owned());
                    abilities.push(parsed.ability);
                }
            }
            continue;
        }
        if let Some(variable) = metalcraft_pending.iter().find(|variable| {
            statement.contains(variable.as_str())
                && !Regex::new(&format!(
                    r"^{}\s*\.\s*addCost\s*\(\s*new\s+(?:TapSourceCost|SacrificeSourceCost)\s*\(\s*\)\s*\)$",
                    regex::escape(variable)
                ))
                .is_ok_and(|cost| cost.is_match(statement))
        }) {
            bail!(
                "unmapped statement on the metalcraft tutor {variable} (only addCost(new TapSourceCost()) and addCost(new SacrificeSourceCost()) are mapped): {statement}"
            );
        }
        // Every statement naming the ETB trigger constructor is routed here first, so any
        // shape other than Ghalta's exact one (assignments included) fails closed with a
        // precise error instead of a generic unrepresented-ability diagnostic.
        // The same holds for Garruk's Uprising's ETB-all trigger and controlled keyword grant.
        // Akroma's Memorial's `CompoundAbility <variable> = new CompoundAbility(...)` is held
        // until the controlled grant that names it (every other shape fails closed).
        if statement.contains(COMPOUND_ABILITY) && !statement.contains(CONTROLLED_GRANT) {
            let (variable, keywords, mapped) = parse_compound_keywords(statement)?;
            if compounds.insert(variable.clone(), keywords).is_some() {
                bail!("duplicate {COMPOUND_ABILITY} variable {variable}");
            }
            recognized_family = true;
            mapped_constructors.insert(COMPOUND_ABILITY.to_owned());
            mapped_constructors.extend(mapped);
            continue;
        }
        let routed = if statement.contains(ETB_TRIGGER) {
            match parse_enters_trigger(statement, source)? {
                EntersStatement::Added(ability, mapped) => Some((ability, mapped)),
                EntersStatement::Pending(variable, ability) => {
                    if pending.contains_key(&variable)
                        || etb_pending
                            .insert(variable.clone(), (ability, false))
                            .is_some()
                    {
                        bail!("duplicate pending ability variable {variable}");
                    }
                    recognized_family = true;
                    mapped_constructors
                        .extend([ETB_TRIGGER, "DrawCardSourceControllerEffect"].map(str::to_owned));
                    continue;
                }
            }
        } else if statement.contains(ETB_ALL_TRIGGER) {
            Some(parse_creature_enters_all_trigger(statement, source)?)
        } else if statement.contains(CONTROLLED_GRANT) {
            Some(parse_controlled_grant(statement, &mut compounds)?)
        } else if compounds.keys().any(|variable| {
            Regex::new(&format!(r"\b{}\b", regex::escape(variable)))
                .is_ok_and(|pattern| pattern.is_match(statement))
        }) {
            bail!("unmapped use of a {COMPOUND_ABILITY} variable: {statement}");
        } else {
            None
        };
        if let Some((ability, mapped)) = routed {
            recognized_family = true;
            mapped_constructors.extend(mapped);
            abilities.push(ability);
            continue;
        }
        if let Some((constructor, keyword)) = parse_static_keyword(statement)? {
            recognized_family = true;
            mapped_constructors.insert(constructor);
            abilities.push(Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::StaticSourceKeyword { keyword }],
            });
            continue;
        }
        if let Some(captures) = singleton.captures(statement) {
            diagnostics.push(ManaDiagnostic::UnrepresentedAbility {
                constructor: captures[1].to_owned(),
            });
            continue;
        }
        if superclass.is_match(statement) {
            superclass_calls += 1;
            continue;
        }
        if pt_characteristic.is_match(statement) {
            let field = statement
                .split('=')
                .next()
                .expect("matched PT assignment")
                .trim();
            if !pt_fields.insert(field.to_owned()) {
                bail!("duplicate printed characteristic assignment: {field}");
            }
            continue;
        }
        if statement.is_empty() || enum_characteristic.is_match(statement) {
            continue;
        }

        fn parse_static_keyword(statement: &str) -> Result<Option<(String, Keyword)>> {
            let Some(captures) = Regex::new(
                r"^this\.addAbility\s*\(\s*(FlyingAbility|ReachAbility|HasteAbility|TrampleAbility|IndestructibleAbility)\.getInstance\s*\(\s*\)\s*\)$",
            )?.captures(statement) else {
                // "This creature can't be blocked." (the optional argument is rules text).
                if Regex::new(
                    r#"^this\.addAbility\s*\(\s*new\s+CantBeBlockedSourceAbility\s*\(\s*(?:"[^"]*"\s*)?\)\s*\)$"#,
                )?
                .is_match(statement)
                {
                    return Ok(Some((
                        "CantBeBlockedSourceAbility".to_owned(),
                        Keyword::CantBeBlocked,
                    )));
                }
                return Ok(None);
            };
            let keyword = match &captures[1] {
                "FlyingAbility" => Keyword::Flying,
                "ReachAbility" => Keyword::Reach,
                "HasteAbility" => Keyword::Haste,
                "TrampleAbility" => Keyword::Trample,
                "IndestructibleAbility" => Keyword::Indestructible,
                _ => unreachable!("regex only matches supported singleton keywords"),
            };
            Ok(Some((captures[1].to_owned(), keyword)))
        }

        if let Some((variable, constructor, arguments)) = parse_ability_assignment(statement)? {
            if is_mana_constructor(&constructor) {
                recognized_family = true;
                mapped_constructors.insert(constructor.clone());
                record_mapped_argument_constructors(&arguments, &mut mapped_constructors)?;
                pending.insert(
                    variable,
                    build_mana_ability(&constructor, &arguments)
                        .map_err(|error| anyhow!("failed to parse {constructor}: {error:#}"))?,
                );
            } else if constructor == "SimpleActivatedAbility" {
                let (parsed, extra_mapped) = build_activated_ability(&arguments, source)
                    .map_err(|error| anyhow!("failed to parse {constructor}: {error:#}"))?;
                recognized_family = true;
                mapped_constructors.insert(constructor);
                mapped_constructors.extend(extra_mapped);
                record_mapped_argument_constructors(&arguments, &mut mapped_constructors)?;
                pending.insert(variable, parsed);
            } else if constructor.ends_with("ManaAbility") {
                bail!("unmapped XMage mana ability constructor {constructor}");
            } else {
                unmapped_statements.push(statement.to_owned());
            }
            continue;
        }

        if let Some((ability, mapped)) = parse_step_trigger(statement, source)? {
            recognized_family = true;
            mapped_constructors.extend(mapped);
            abilities.push(ability);
            continue;
        }

        if let Some((variable, constructor, arguments)) = parse_added_constructor(statement)? {
            if constructor == "SimpleStaticAbility"
                && let Some(effect) = parse_does_not_untap_static(&arguments)?
            {
                recognized_family = true;
                mapped_constructors.insert(constructor);
                mapped_constructors
                    .insert("DontUntapInControllersUntapStepSourceEffect".to_owned());
                abilities.push(Ability {
                    kind: AbilityKind::Static,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![effect],
                });
                if variable.is_some() {
                    bail!("internal parser error: direct ability unexpectedly had a variable");
                }
                continue;
            }
            if is_mana_constructor(&constructor) {
                recognized_family = true;
                mapped_constructors.insert(constructor.clone());
                record_mapped_argument_constructors(&arguments, &mut mapped_constructors)?;
                let parsed = build_mana_ability(&constructor, &arguments)
                    .map_err(|error| anyhow!("failed to parse {constructor}: {error:#}"))?;
                abilities.push(parsed.ability);
            } else if constructor == "BecomesTappedSourceTriggeredAbility" {
                recognized_family = true;
                mapped_constructors.insert(constructor);
                mapped_constructors.insert("DamageControllerEffect".to_owned());
                abilities.push(build_tapped_trigger(&arguments)?);
            } else if constructor == "EntersBattlefieldTappedAbility" {
                if !arguments.trim().is_empty() {
                    bail!("unmapped arguments for EntersBattlefieldTappedAbility: {arguments}");
                }
                recognized_family = true;
                mapped_constructors.insert(constructor);
                abilities.push(Ability {
                    kind: AbilityKind::Replacement,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::SelfEntry {
                        replacement: EntryReplacement::AlwaysTapped,
                    }],
                });
            } else if constructor == "EntersBattlefieldWithCountersAbility" {
                let (counter, amount) = parse_entry_counters(&arguments)?;
                recognized_family = true;
                mapped_constructors.insert(constructor);
                abilities.push(Ability {
                    kind: AbilityKind::Replacement,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::SelfEntry {
                        replacement: EntryReplacement::WithCounters { counter, amount },
                    }],
                });
            } else if constructor.ends_with("ManaAbility") {
                bail!("unmapped XMage mana ability constructor {constructor}");
            } else {
                diagnostics.push(ManaDiagnostic::UnrepresentedAbility { constructor });
            }
            if variable.is_some() {
                bail!("internal parser error: direct ability unexpectedly had a variable");
            }
            continue;
        }

        if let Some((variable, cost_constructor, arguments)) =
            parse_member_constructor(statement, "addCost")?
        {
            let ability = pending.get_mut(&variable).with_context(|| {
                format!("addCost called on unknown ability variable {variable}")
            })?;
            recognized_family = true;
            let cost = if cost_constructor == "UntapTargetCost" {
                crate::xmage_halo_fountain::parse_untap_target_cost(
                    &arguments,
                    source,
                    &mut mapped_constructors,
                )?
            } else {
                parse_cost(&cost_constructor, &arguments)?
            };
            if ability.ability.kind == AbilityKind::Mana {
                ensure_mana_ability_cost(&cost_constructor, &cost)?;
            }
            mapped_constructors.insert(cost_constructor);
            record_mapped_argument_constructors(&arguments, &mut mapped_constructors)?;
            ability.ability.cost = append_cost(ability.ability.cost.clone(), cost);
            continue;
        }

        if let Some((variable, effect_constructor, arguments)) =
            parse_member_constructor(statement, "addEffect")?
        {
            let ability = pending.get_mut(&variable).with_context(|| {
                format!("addEffect called on unknown ability variable {variable}")
            })?;
            recognized_family = true;
            mapped_constructors.insert(effect_constructor.clone());
            ability
                .ability
                .effects
                .push(parse_rider(&effect_constructor, &arguments)?);
            continue;
        }

        if let Some((variable, target_constructor, arguments)) =
            parse_member_constructor(statement, "addTarget")?
        {
            let ability = pending.get_mut(&variable).with_context(|| {
                format!("addTarget called on unknown ability variable {variable}")
            })?;
            recognized_family = true;
            let target = parse_target(&target_constructor, &arguments)?;
            mapped_constructors.insert(target_constructor);
            ability.ability.targets.push(target);
            continue;
        }

        if let Some(variable) = parse_added_variable(statement)? {
            let parsed = pending.remove(&variable).with_context(|| {
                format!("addAbility called with unknown ability variable {variable}")
            })?;
            abilities.push(parsed.ability);
            continue;
        }

        unmapped_statements.push(statement.to_owned());
    }

    if !recognized_family {
        return Ok(None);
    }
    phase_channel_aura.finish()?;
    if superclass_calls != 1 {
        bail!("recognized family requires exactly one mapped superclass constructor");
    }
    if !unmapped_statements.is_empty() {
        bail!("unmapped semantic statements in recognized mana family: {unmapped_statements:?}");
    }
    if !pending.is_empty() {
        let unadded = pending.keys().map(String::as_str).collect::<Vec<_>>();
        bail!("mana ability variables were never added to the card: {unadded:?}");
    }
    if !compounds.is_empty() {
        let unused = compounds.keys().map(String::as_str).collect::<Vec<_>>();
        bail!("{COMPOUND_ABILITY} variables were never granted: {unused:?}");
    }
    if !etb_pending.is_empty() {
        let unadded = etb_pending.keys().map(String::as_str).collect::<Vec<_>>();
        bail!("{ETB_TRIGGER} variables were never added to the card: {unadded:?}");
    }
    if meld_seen.iter().any(|count| *count > 0) {
        if meld_seen.iter().any(|count| *count != 1) {
            bail!(
                "meld reminder statements must appear together exactly once each (meldsWithClazz, meldsToClazz, InfoEffect): {meld_seen:?}"
            );
        }
        mapped_constructors.extend(["SimpleStaticAbility", "InfoEffect"].map(str::to_owned));
    }
    if abilities.is_empty() {
        bail!("recognized XMage mana family produced no abilities");
    }
    if metalcraft_seen {
        verify_inventors_fair_shape(characteristics, &abilities)?;
    }

    let mut card = characteristics.clone();
    card.abilities = abilities;
    card.validate().map_err(|error| anyhow!(error))?;
    Ok(Some(ManaPermanentExtraction {
        card,
        diagnostics,
        mapped_constructors,
    }))
}

fn build_mana_ability(constructor: &str, arguments: &str) -> Result<PendingAbility> {
    match constructor {
        "WhiteManaAbility"
        | "BlueManaAbility"
        | "BlackManaAbility"
        | "RedManaAbility"
        | "GreenManaAbility"
        | "ColorlessManaAbility"
        | "CommanderColorIdentityManaAbility"
            if !arguments.trim().is_empty() =>
        {
            bail!("unmapped arguments for {constructor}: {arguments}");
        }
        "AnyColorManaAbility"
            if !arguments.trim().is_empty()
                && !Regex::new(r"^\s*new\s+TapSourceCost\s*\(\s*\)\s*$")?.is_match(arguments) =>
        {
            bail!("unmapped arguments for AnyColorManaAbility: {arguments}");
        }
        _ => {}
    }
    let (effect, default_cost) = match constructor {
        "WhiteManaAbility" => (fixed_mana(ManaSymbol::White, 1), Cost::TapSource),
        "BlueManaAbility" => (fixed_mana(ManaSymbol::Blue, 1), Cost::TapSource),
        "BlackManaAbility" => (fixed_mana(ManaSymbol::Black, 1), Cost::TapSource),
        "RedManaAbility" => (fixed_mana(ManaSymbol::Red, 1), Cost::TapSource),
        "GreenManaAbility" => (fixed_mana(ManaSymbol::Green, 1), Cost::TapSource),
        "ColorlessManaAbility" => (fixed_mana(ManaSymbol::Colorless, 1), Cost::TapSource),
        "AnyColorManaAbility" => (Effect::AddManaAnyColor { amount: 1 }, Cost::TapSource),
        "SimpleManaAbility" => {
            let fixed = Regex::new(
                r"^\s*Zone\.BATTLEFIELD\s*,\s*Mana\.(?:White|Blue|Black|Red|Green|Colorless)Mana\s*\(\s*\d+\s*\)\s*,\s*new\s+[A-Za-z][A-Za-z0-9_]*Cost\s*\([^()]*\)\s*$",
            )?
            .is_match(arguments);
            let any_color = Regex::new(
                r"^\s*Zone\.BATTLEFIELD\s*,\s*new\s+AddManaOfAnyColorEffect\s*\(\s*(\d+)\s*\)\s*,\s*new\s+[A-Za-z][A-Za-z0-9_]*Cost\s*\([^()]*\)\s*$",
            )?
            .captures(arguments);
            if fixed {
                let (mana, amount) = parse_mana_factory(arguments)?;
                let cost = parse_embedded_cost(arguments)?
                    .context("SimpleManaAbility is missing a mapped activation cost")?;
                (fixed_mana(mana, amount), cost)
            } else if let Some(captures) = any_color {
                let amount: u8 = captures[1].parse()?;
                let cost = parse_embedded_cost(arguments)?
                    .context("SimpleManaAbility is missing a mapped activation cost")?;
                (Effect::AddManaAnyColor { amount }, cost)
            } else {
                bail!("unmapped arguments for SimpleManaAbility: {arguments}");
            }
        }
        "CommanderColorIdentityManaAbility" => (
            Effect::AddManaCommanderIdentity { amount: 1 },
            Cost::TapSource,
        ),
        // `ConditionalColorlessManaAbility(amount, PowerstoneToken.makeBuilder())`: the
        // two-argument overload taps the source (`new TapSourceCost()`); the Powerstone builder
        // makes mana that can't be spent to cast nonartifact spells. Other builders, costs, and
        // overloads fail closed.
        "ConditionalColorlessManaAbility" => {
            let Some(captures) =
                Regex::new(r"^\s*(\d+)\s*,\s*PowerstoneToken\s*\.\s*makeBuilder\s*\(\s*\)\s*$")?
                    .captures(arguments)
            else {
                bail!("unmapped arguments for ConditionalColorlessManaAbility: {arguments}");
            };
            let amount: u8 = captures[1].parse()?;
            if amount == 0 {
                bail!("ConditionalColorlessManaAbility must add at least one mana");
            }
            (
                Effect::AddRestrictedMana {
                    mana: ManaSymbol::Colorless,
                    amount,
                    restriction: crate::ir::ManaRestriction::NoNonartifactSpells,
                },
                Cost::TapSource,
            )
        }
        other => bail!("unmapped XMage mana ability constructor {other}"),
    };
    let explicit_cost = parse_embedded_cost(arguments)?;
    Ok(PendingAbility {
        ability: Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: parse_opponent_presence_condition(arguments)?,
            cost: explicit_cost.unwrap_or(default_cost),
            targets: vec![],
            effects: vec![effect],
        },
    })
}

fn build_tapped_trigger(arguments: &str) -> Result<Ability> {
    if !Regex::new(r#"^\s*new\s+DamageControllerEffect\s*\(\s*\d+\s*(?:,\s*"[^"]*"\s*)?\)\s*$"#)?
        .is_match(arguments)
    {
        bail!("unmapped BecomesTappedSourceTriggeredAbility arguments: {arguments}");
    }
    let calls = constructor_calls(arguments)?;
    let [(constructor, effect_arguments)] = calls.as_slice() else {
        bail!("BecomesTappedSourceTriggeredAbility must contain exactly one effect constructor");
    };
    if constructor != "DamageControllerEffect" {
        bail!("unmapped tapped trigger effect {constructor}");
    }
    Ok(Ability {
        kind: AbilityKind::Triggered,
        trigger: Some(crate::ir::Trigger {
            event: crate::ir::TriggerEvent::PermanentTapped,
            condition: None,
            scope: crate::ir::TriggerScope::Controller,
        }),
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![parse_rider(constructor, effect_arguments)?],
    })
}

/// `new SimpleStaticAbility([Zone.BATTLEFIELD, ]new DontUntapInControllersUntapStepSourceEffect())`.
/// Any other static ability returns `None` and stays an unrepresented-ability diagnostic.
fn parse_does_not_untap_static(arguments: &str) -> Result<Option<Effect>> {
    Ok(Regex::new(
        r"^\s*(?:Zone\.BATTLEFIELD\s*,\s*)?new\s+DontUntapInControllersUntapStepSourceEffect\s*\(\s*\)\s*$",
    )?
    .is_match(arguments)
    .then_some(Effect::DoesNotUntapDuringControllersUntapStep))
}

/// `this.addAbility(new BeginningOfUpkeepTriggeredAbility(effect[, false]))` or
/// `this.addAbility(new BeginningOfDrawTriggeredAbility(effect, false))`, optionally followed
/// by `.withInterveningIf(SourceTappedCondition.TAPPED|UNTAPPED)`.
///
/// Both XMage constructors default to `TargetController.YOU` ("your upkeep"/"your draw
/// step"). The intervening-if condition becomes `Trigger::condition`, which the IR defines as
/// checked both when the step begins and again on resolution (CR 603.4), matching XMage's
/// `checkInterveningIfClause` in `checkTrigger` and `resolve`. Optional triggers, other
/// controllers, other intervening conditions, and unmapped effects fail closed.
///
/// `BeginningOfFirstMainTriggeredAbility` is mapped only in Blinkmoth Urn's exact shape (see
/// `parse_first_main_trigger`).
fn parse_step_trigger(
    statement: &str,
    source: &str,
) -> Result<Option<(Ability, BTreeSet<String>)>> {
    if let Some(parsed) = parse_first_main_trigger(statement, source)? {
        return Ok(Some(parsed));
    }
    let prefix = Regex::new(
        r"^this\.addAbility\s*\(\s*new\s+(BeginningOfUpkeepTriggeredAbility|BeginningOfDrawTriggeredAbility)\s*\(",
    )?;
    let Some(captures) = prefix.captures(statement) else {
        return Ok(None);
    };
    let constructor = captures[1].to_owned();
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {constructor} constructor"))?;
    let arguments = &statement[open + 1..close];
    let rest = statement[close + 1..].trim();
    let condition = if rest == ")" {
        None
    } else {
        let captures = Regex::new(
            r"^\.\s*withInterveningIf\s*\(\s*SourceTappedCondition\s*\.\s*(TAPPED|UNTAPPED)\s*\)\s*\)$",
        )?
        .captures(rest)
        .with_context(|| format!("unmapped {constructor} modifier: {rest}"))?;
        Some(Condition::SourceTapped(&captures[1] == "TAPPED"))
    };
    let event = if constructor == "BeginningOfUpkeepTriggeredAbility" {
        crate::ir::TriggerEvent::Upkeep
    } else {
        crate::ir::TriggerEvent::Draw
    };
    let parts = split_arguments(arguments)?;
    let effect_expression = match (event, parts.as_slice()) {
        (crate::ir::TriggerEvent::Upkeep, [effect]) => effect,
        (_, [effect, optional]) if optional.trim() == "false" => effect,
        _ => bail!("unmapped {constructor} arguments: {arguments}"),
    };
    let mut mapped = BTreeSet::from([constructor.clone()]);
    let effect = parse_step_trigger_effect(effect_expression, &mut mapped)
        .with_context(|| format!("failed to parse {constructor}"))?;
    Ok(Some((
        Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(crate::ir::Trigger {
                event,
                condition,
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![effect],
        },
        mapped,
    )))
}

/// The card-local effect of Blinkmoth Urn at the pinned XMage commit. Its `apply` gives the
/// *active* player `ColorlessMana(n)`, where `n` counts the artifacts that player controls
/// (`FilterArtifactPermanent` + `ControllerIdPredicate(activePlayerId)`; XMage's
/// `getActivePermanents` is every phased-in permanent, and this model has no phasing), and
/// does nothing if the source permanent is gone. The source's class must equal this text
/// token for token (comments and whitespace aside), so any change to the effect fails closed.
const BLINKMOTH_URN_EFFECT: &str = r#"class BlinkmothUrnEffect extends OneShotEffect {

    BlinkmothUrnEffect() {
        super(Outcome.PutManaInPool);
        this.staticText = "that player adds {C} for each artifact they control";
    }

    private BlinkmothUrnEffect(final BlinkmothUrnEffect effect) {
        super(effect);
    }

    @Override
    public BlinkmothUrnEffect copy() {
        return new BlinkmothUrnEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player player = game.getPlayer(game.getActivePlayerId());
        FilterArtifactPermanent filter = new FilterArtifactPermanent("artifacts you control");
        filter.add(new ControllerIdPredicate(game.getActivePlayerId()));
        Permanent sourcePermanent = game.getPermanent(source.getSourceId());
        if (player != null && sourcePermanent != null) {
            player.getManaPool().addMana(Mana.ColorlessMana(
                    game.getBattlefield().getActivePermanents(filter, source.getControllerId(), source, game).
                    size()), game, source, false);
            return true;
        }
        return false;
    }
}"#;

/// `this.addAbility(new BeginningOfFirstMainTriggeredAbility(TargetController.EACH_PLAYER,
/// new BlinkmothUrnEffect(), false).withInterveningIf(SourceTappedCondition.UNTAPPED))`.
///
/// Maps to an each-player first-main trigger with intervening-if "source untapped" (checked
/// when the phase begins and on resolution) and the single effect "the active player adds
/// {C} for each artifact they control". The local effect class must match
/// `BLINKMOTH_URN_EFFECT` exactly. Every other overload, `TargetController`, optional flag,
/// modifier, intervening-if, or effect fails closed — including Blinkmoth's effect under any
/// other scope or condition, since "that player" is only the active player's mana under
/// `EACH_PLAYER`. (The `sourcePermanent != null` guard in the effect is subsumed by the
/// intervening-if, which is false for a departed source.)
fn parse_first_main_trigger(
    statement: &str,
    source: &str,
) -> Result<Option<(Ability, BTreeSet<String>)>> {
    const CONSTRUCTOR: &str = "BeginningOfFirstMainTriggeredAbility";
    let Some(captures) =
        Regex::new(r"^this\.addAbility\s*\(\s*new\s+BeginningOfFirstMainTriggeredAbility\s*\(")?
            .captures(statement)
    else {
        if statement.contains(CONSTRUCTOR) {
            bail!("unmapped {CONSTRUCTOR} statement: {statement}");
        }
        return Ok(None);
    };
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {CONSTRUCTOR} constructor"))?;
    let arguments = &statement[open + 1..close];
    let rest = statement[close + 1..].trim();
    if !Regex::new(
        r"^\.\s*withInterveningIf\s*\(\s*SourceTappedCondition\s*\.\s*UNTAPPED\s*\)\s*\)$",
    )?
    .is_match(rest)
    {
        bail!(
            "unmapped {CONSTRUCTOR} modifier (only withInterveningIf(SourceTappedCondition.UNTAPPED) is mapped): {rest}"
        );
    }
    let [scope, effect, optional] = split_arguments(arguments)?
        .try_into()
        .map_err(|parts: Vec<String>| {
            anyhow!(
                "unmapped {CONSTRUCTOR} overload ({} arguments; only (TargetController.EACH_PLAYER, effect, false) is mapped)",
                parts.len()
            )
        })?;
    if !Regex::new(r"^TargetController\s*\.\s*EACH_PLAYER$")?.is_match(scope.trim()) {
        bail!("unmapped {CONSTRUCTOR} target controller {}", scope.trim());
    }
    if optional.trim() != "false" {
        bail!("unmapped optional {CONSTRUCTOR}: {}", optional.trim());
    }
    if !Regex::new(r"^new\s+BlinkmothUrnEffect\s*\(\s*\)$")?.is_match(effect.trim()) {
        bail!("unmapped {CONSTRUCTOR} effect {}", effect.trim());
    }
    verify_local_class(source, "BlinkmothUrnEffect", BLINKMOTH_URN_EFFECT)?;
    Ok(Some((
        Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::BeginningOfFirstMain,
                condition: Some(Condition::SourceTapped(false)),
                scope: crate::ir::TriggerScope::EachPlayer,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::AddManaForEachControlledPermanent {
                mana: ManaSymbol::Colorless,
                player: AffectedPlayer::ActivePlayer,
                card_types: vec![CardType::Artifact],
            }],
        },
        [
            CONSTRUCTOR,
            "BlinkmothUrnEffect",
            "FilterArtifactPermanent",
            "ControllerIdPredicate",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    )))
}

const ETB_TRIGGER: &str = "EntersBattlefieldTriggeredAbility";

/// The card-local effect of Ghalta, Stampede Tyrant at the pinned XMage commit. Its `apply`
/// has the controller choose any number (`TargetCardInHand(0, Integer.MAX_VALUE, ...)`, so
/// zero is allowed) of creature cards (`StaticFilters.FILTER_CARD_CREATURES`, a plain
/// `FilterCreatureCard`) from their own hand and moves them all to the battlefield with the
/// plain four-argument `moveCards` (untapped, under the controller's control). It needs no
/// source permanent, so it works even if Ghalta left the battlefield. The source's class
/// must equal this text token for token (comments and whitespace aside), so any change to the
/// count, filter, zone, or destination fails closed.
const GHALTA_STAMPEDE_TYRANT_EFFECT: &str = r#"class GhaltaStampedeTyrantEffect extends OneShotEffect {

    GhaltaStampedeTyrantEffect() {
        super(Outcome.PutCreatureInPlay);
        staticText = "put any number of creature cards from your hand onto the battlefield";
    }

    private GhaltaStampedeTyrantEffect(final GhaltaStampedeTyrantEffect effect) {
        super(effect);
    }

    @Override
    public GhaltaStampedeTyrantEffect copy() {
        return new GhaltaStampedeTyrantEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player player = game.getPlayer(source.getControllerId());
        if (player == null) {
            return false;
        }
        TargetCard target = new TargetCardInHand(0, Integer.MAX_VALUE, StaticFilters.FILTER_CARD_CREATURES);
        player.choose(outcome, target, source, game);
        player.moveCards(new CardsImpl(target.getTargets()), Zone.BATTLEFIELD, source, game);
        return true;
    }
}"#;

/// `this.addAbility(new EntersBattlefieldTriggeredAbility(<effect>)<modifiers>)` in exactly
/// two shapes:
///
/// - Ghalta, Stampede Tyrant: `(new GhaltaStampedeTyrantEffect())` with no modifiers. Maps to
///   an unconditional, controller-scoped, non-optional ETB trigger whose single effect is "put
///   any number of creature cards from your hand onto the battlefield":
///   `PutFromHandOntoBattlefield { creature filter, optional: true (the target minimum is 0),
///   tapped: false, maximum: None }`. The one-argument overload is not optional (XMage's
///   `optional` defaults to false); the effect's own zero-minimum choice is what makes putting
///   nothing legal. The local effect class must match `GHALTA_STAMPEDE_TYRANT_EFFECT` exactly.
/// - Garruk's Uprising: `(new DrawCardSourceControllerEffect(1))
///   .withInterveningIf(FerociousCondition.instance).addHint(FerociousHint.instance)`. Maps to
///   a controller ETB trigger with the intervening-if `ControlsCreatureWithPowerAtLeast(4)`
///   (`FerociousCondition` counts creatures with `PowerPredicate(OR_GREATER, 4)` the source's
///   controller controls; XMage checks it in `checkTrigger` and again on `resolve`, CR 603.4)
///   and the single effect `DrawCards { amount: 1 }` for the source's controller. The hint
///   only annotates the client UI and is not represented, but it must be present exactly as
///   pinned (no other hint, no missing hint, no other order).
///
/// Every other statement mentioning the constructor fails closed: variable assignments, other
/// overloads (optional flag, text, trigger-on-copy), other modifiers (other conditions,
/// `setTriggerPhrase`, ...), other draw amounts, and every other effect.
fn parse_enters_trigger(statement: &str, source: &str) -> Result<EntersStatement> {
    if let Some(captures) = Regex::new(
        r"^Ability\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*new\s+EntersBattlefieldTriggeredAbility\s*\(\s*new\s+DrawCardSourceControllerEffect\s*\(\s*(\d+)\s*\)\s*\)$",
    )?
    .captures(statement)
    {
        let amount: u8 = captures[2]
            .parse()
            .with_context(|| format!("unmapped {ETB_TRIGGER} draw amount {}", &captures[2]))?;
        if amount == 0 {
            bail!("unmapped {ETB_TRIGGER} effect drawing zero cards");
        }
        return Ok(EntersStatement::Pending(
            captures[1].to_owned(),
            unconditional_etb_draw(amount),
        ));
    }
    let Some(captures) =
        Regex::new(r"^this\.addAbility\s*\(\s*new\s+EntersBattlefieldTriggeredAbility\s*\(")?
            .captures(statement)
    else {
        bail!("unmapped {ETB_TRIGGER} statement: {statement}");
    };
    parse_added_enters_trigger(
        statement,
        source,
        captures.get(0).expect("capture zero").end(),
    )
    .map(|(ability, mapped)| EntersStatement::Added(ability, mapped))
}

/// What an `EntersBattlefieldTriggeredAbility` statement produced.
enum EntersStatement {
    /// `this.addAbility(new EntersBattlefieldTriggeredAbility(...)...)`.
    Added(Ability, BTreeSet<String>),
    /// `Ability <variable> = new EntersBattlefieldTriggeredAbility(new
    /// DrawCardSourceControllerEffect(N));`, an unconditional ETB draw held until its
    /// `this.addAbility(<variable>)`, optionally with one mapped `addMode` in between (The
    /// Mightstone and Weakstone).
    Pending(String, Ability),
}

/// An unconditional, controller-scoped ETB trigger drawing `amount` cards for its controller
/// (`EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(amount))`).
fn unconditional_etb_draw(amount: u8) -> Ability {
    Ability {
        kind: AbilityKind::Triggered,
        trigger: Some(crate::ir::Trigger {
            event: crate::ir::TriggerEvent::EntersBattlefield,
            condition: None,
            scope: crate::ir::TriggerScope::Controller,
        }),
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::DrawCards { amount }],
    }
}

/// The Mightstone and Weakstone's second ETB mode, exactly
/// `<variable>.addMode(new Mode(new BoostTargetEffect(P, T)).addTarget(new
/// TargetCreaturePermanent()))` (two-argument `BoostTargetEffect` = `Duration.EndOfTurn`;
/// `TargetCreaturePermanent()` = one creature permanent, any controller). The ETB draw becomes
/// mode 1 and the boost mode 2. Returns the variable and the new ability.
fn parse_enters_mode(statement: &str, pending: &Ability) -> Result<Ability> {
    let Some(captures) = Regex::new(
        r"^[A-Za-z][A-Za-z0-9_]*\s*\.\s*addMode\s*\(\s*new\s+Mode\s*\(\s*new\s+BoostTargetEffect\s*\(\s*(-?\d+)\s*,\s*(-?\d+)\s*\)\s*\)\s*\.\s*addTarget\s*\(\s*new\s+TargetCreaturePermanent\s*\(\s*\)\s*\)\s*\)$",
    )?
    .captures(statement)
    else {
        bail!(
            "unmapped addMode statement (only addMode(new Mode(new BoostTargetEffect(P, T)).addTarget(new TargetCreaturePermanent())) on an ETB draw is mapped): {statement}"
        );
    };
    let power: i32 = captures[1].parse()?;
    let toughness: i32 = captures[2].parse()?;
    let [Effect::DrawCards { amount }] = pending.effects.as_slice() else {
        bail!("addMode is only mapped once, on an unconditional ETB draw");
    };
    let mut ability = pending.clone();
    ability.effects = vec![Effect::Modal {
        modes: vec![
            crate::ir::AbilityMode {
                targets: vec![],
                effects: vec![Effect::DrawCards { amount: *amount }],
            },
            crate::ir::AbilityMode {
                targets: vec![crate::ir::creature_permanent_target()],
                effects: vec![Effect::BoostTarget {
                    power,
                    toughness,
                    duration: Duration::EndOfTurn,
                }],
            },
        ],
    }];
    Ok(ability)
}

fn parse_added_enters_trigger(
    statement: &str,
    source: &str,
    open_end: usize,
) -> Result<(Ability, BTreeSet<String>)> {
    let open = open_end - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {ETB_TRIGGER} constructor"))?;
    let arguments = &statement[open + 1..close];
    let rest = statement[close + 1..].trim();
    let [effect] = split_arguments(arguments)?
        .try_into()
        .map_err(|parts: Vec<String>| {
            anyhow!(
                "unmapped {ETB_TRIGGER} overload ({} arguments; only (effect) is mapped)",
                parts.len()
            )
        })?;
    let effect = effect.trim();
    let trigger = |condition| {
        Some(crate::ir::Trigger {
            event: crate::ir::TriggerEvent::EntersBattlefield,
            condition,
            scope: crate::ir::TriggerScope::Controller,
        })
    };
    if let Some(captures) =
        Regex::new(r"^new\s+DrawCardSourceControllerEffect\s*\(\s*(\d+)\s*\)$")?.captures(effect)
    {
        let amount: u8 = captures[1]
            .parse()
            .with_context(|| format!("unmapped {ETB_TRIGGER} draw amount {}", &captures[1]))?;
        if amount == 0 {
            bail!("unmapped {ETB_TRIGGER} effect drawing zero cards");
        }
        // Coveted Jewel: the plain one-argument overload with no modifiers.
        if Regex::new(r"^\)$")?.is_match(rest) {
            return Ok((
                unconditional_etb_draw(amount),
                [ETB_TRIGGER, "DrawCardSourceControllerEffect"]
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            ));
        }
        if amount != 1
            || !Regex::new(
            r"^\.\s*withInterveningIf\s*\(\s*FerociousCondition\s*\.\s*instance\s*\)\s*\.\s*addHint\s*\(\s*FerociousHint\s*\.\s*instance\s*\)\s*\)$",
        )?
        .is_match(rest)
        {
            bail!(
                "unmapped {ETB_TRIGGER} modifier for the draw effect (only no modifiers, or .withInterveningIf(FerociousCondition.instance).addHint(FerociousHint.instance) on a one-card draw, are mapped): {rest}"
            );
        }
        return Ok((
            Ability {
                kind: AbilityKind::Triggered,
                trigger: trigger(Some(Condition::ControlsCreatureWithPowerAtLeast(4))),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::DrawCards { amount: 1 }],
            },
            [
                ETB_TRIGGER,
                "DrawCardSourceControllerEffect",
                "FerociousCondition",
                "FerociousHint",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        ));
    }
    if !Regex::new(r"^\)$")?.is_match(rest) {
        bail!("unmapped {ETB_TRIGGER} modifier (no modifiers are mapped for this effect): {rest}");
    }
    // Head of the Homestead: `new CreateTokenEffect(new RabbitToken(), 2)` — N >= 1 tokens of
    // a mapped, argument-free token class (`xmage_token`), untapped and not attacking (the
    // one- and two-argument overloads only).
    if let Some(captures) = Regex::new(
        r"^new\s+CreateTokenEffect\s*\(\s*new\s+([A-Za-z]+Token)\s*\(\s*\)\s*(?:,\s*(\d+)\s*)?\)$",
    )?
    .captures(effect)
    {
        let amount: u8 = match captures.get(2) {
            Some(amount) => amount.as_str().parse().with_context(|| {
                format!("unmapped {ETB_TRIGGER} token amount {}", amount.as_str())
            })?,
            None => 1,
        };
        if amount == 0 {
            bail!("unmapped {ETB_TRIGGER} effect creating zero tokens");
        }
        let class = &captures[1];
        let token = xmage_token(class)?;
        return Ok((
            Ability {
                kind: AbilityKind::Triggered,
                trigger: trigger(None),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::CreateToken { token, amount }],
            },
            [ETB_TRIGGER, "CreateTokenEffect", class]
                .into_iter()
                .map(str::to_owned)
                .collect(),
        ));
    }
    if !Regex::new(r"^new\s+GhaltaStampedeTyrantEffect\s*\(\s*\)$")?.is_match(effect) {
        bail!("unmapped {ETB_TRIGGER} effect {effect}");
    }
    verify_local_class(
        source,
        "GhaltaStampedeTyrantEffect",
        GHALTA_STAMPEDE_TYRANT_EFFECT,
    )?;
    Ok((
        Ability {
            kind: AbilityKind::Triggered,
            trigger: trigger(None),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::PutFromHandOntoBattlefield {
                // StaticFilters.FILTER_CARD_CREATURES = new FilterCreatureCard("creature
                // cards"): a card-type predicate only. Fixed by the token-exact class check,
                // so it is not added to the general `static_filter` table.
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Creature],
                    subtypes_any: vec![],
                    basic: None,
                },
                optional: true,
                tapped: false,
                maximum: None,
            }],
        },
        [
            ETB_TRIGGER,
            "GhaltaStampedeTyrantEffect",
            "TargetCardInHand",
            "CardsImpl",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    ))
}

/// Coveted Jewel's card-local trigger at the pinned XMage commit, token for token (comments
/// and whitespace aside). `checkEventType` listens for `DECLARE_BLOCKERS_STEP` (after blockers
/// are declared); `checkTrigger` fires once if any attacking creature is controlled by an
/// opponent of the trigger's controller, attacks that controller (a planeswalker defender's
/// id differs), and is unblocked, fixing "that player" to the event's player (the active,
/// attacking player). Its effects, in order: that player draws three
/// (`DrawCardTargetEffect(3)`), gains control of the source
/// (`TargetPlayerGainControlSourceEffect`), and the source untaps (`UntapSourceEffect`).
const COVETED_JEWEL_TRIGGER: &str = r#"class CovetedJewelTriggeredAbility extends TriggeredAbilityImpl {

    public CovetedJewelTriggeredAbility() {
        super(Zone.BATTLEFIELD, new DrawCardTargetEffect(3), false);
        this.addEffect(new TargetPlayerGainControlSourceEffect());
        this.addEffect(new UntapSourceEffect());
    }

    private CovetedJewelTriggeredAbility(final CovetedJewelTriggeredAbility ability) {
        super(ability);
    }

    @Override
    public CovetedJewelTriggeredAbility copy() {
        return new CovetedJewelTriggeredAbility(this);
    }

    @Override
    public boolean checkEventType(GameEvent event, Game game) {
        return event.getType() == GameEvent.EventType.DECLARE_BLOCKERS_STEP; // this won't work correctly if multiple players can attack at the same time (what's currently not possible)
    }

    @Override
    public boolean checkTrigger(GameEvent event, Game game) {
        Player currentController = game.getPlayer(getControllerId());
        if (currentController == null) {
            return false;
        }
        for (UUID attacker : game.getCombat().getAttackers()) {
            Permanent attackingCreature = game.getPermanent(attacker);
            if (attackingCreature != null
                    && currentController.hasOpponent(attackingCreature.getControllerId(), game)
                    && getControllerId().equals(game.getCombat().getDefenderId(attacker)) // does not trigger if planeswalker is attacked
                    && !attackingCreature.isBlocked(game)) {
                this.getEffects().setTargetPointer(new FixedTarget(event.getPlayerId(), game));
                return true;
            }
        }
        return false;
    }

    @Override
    public String getRule() {
        return "Whenever one or more creatures an opponent controls attack you "
                + "and aren't blocked, that player draws three cards "
                + "and gains control of {this}. Untap it.";
    }
}"#;

const COVETED_JEWEL_TRIGGER_NAME: &str = "CovetedJewelTriggeredAbility";

/// `this.addAbility(new CovetedJewelTriggeredAbility())` with the local class exactly
/// `COVETED_JEWEL_TRIGGER`: the `OpponentCreaturesAttackYouUnblocked` trigger whose effects are
/// the active player drawing three, gaining control of the source, and untapping it. Every
/// other statement naming the class fails closed.
fn parse_coveted_jewel_trigger(
    statement: &str,
    source: &str,
) -> Result<(Ability, BTreeSet<String>)> {
    if !Regex::new(r"^this\.addAbility\s*\(\s*new\s+CovetedJewelTriggeredAbility\s*\(\s*\)\s*\)$")?
        .is_match(statement)
    {
        bail!("unmapped {COVETED_JEWEL_TRIGGER_NAME} statement: {statement}");
    }
    verify_local_class(source, COVETED_JEWEL_TRIGGER_NAME, COVETED_JEWEL_TRIGGER)?;
    Ok((
        Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::OpponentCreaturesAttackYouUnblocked,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![
                Effect::PlayerDrawsCards {
                    player: AffectedPlayer::ActivePlayer,
                    amount: 3,
                },
                Effect::GainControlOfSource {
                    player: AffectedPlayer::ActivePlayer,
                },
                Effect::UntapSource,
            ],
        },
        [
            COVETED_JEWEL_TRIGGER_NAME,
            "DrawCardTargetEffect",
            "TargetPlayerGainControlSourceEffect",
            "UntapSourceEffect",
            "FixedTarget",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    ))
}

/// The three meld-reminder statements of The Mightstone and Weakstone at the pinned commit:
/// `this.meldsWithClazz = mage.cards.u.UrzaLordProtector.class`, `this.meldsToClazz =
/// mage.cards.u.UrzaPlaneswalker.class`, and `this.addAbility(new SimpleStaticAbility(Zone.ALL,
/// new InfoEffect("<i>(Melds with Urza, Lord Protector.)</i>")))`. The meld itself is Urza,
/// Lord Protector's activated ability, so this half has no rules ability: the fields name its
/// partner and the static ability is reminder text only. Each must appear exactly once, all
/// together; any other meld partner, result, text, zone, or shape fails closed.
const MELD_STATEMENTS: [&str; 3] = [
    r"^this\.meldsWithClazz\s*=\s*mage\.cards\.u\.UrzaLordProtector\.class$",
    r"^this\.meldsToClazz\s*=\s*mage\.cards\.u\.UrzaPlaneswalker\.class$",
    r#"^this\.addAbility\s*\(\s*new\s+SimpleStaticAbility\s*\(\s*Zone\.ALL\s*,\s*new\s+InfoEffect\s*\(\s*"<i>\(Melds with Urza, Lord Protector\.\)</i>"\s*\)\s*\)\s*\)$"#,
];

fn is_meld_statement(statement: &str) -> bool {
    statement.contains("meldsWithClazz")
        || statement.contains("meldsToClazz")
        || statement.contains("InfoEffect")
}

/// Which `MELD_STATEMENTS` entry `statement` is, or an error.
fn parse_meld_statement(statement: &str) -> Result<usize> {
    for (index, pattern) in MELD_STATEMENTS.iter().enumerate() {
        if Regex::new(pattern)?.is_match(statement) {
            return Ok(index);
        }
    }
    bail!("unmapped meld or InfoEffect statement: {statement}")
}

const ETB_ALL_TRIGGER: &str = "EntersBattlefieldAllTriggeredAbility";

/// Garruk's Uprising's card-local filter at the pinned XMage commit: a
/// `FilterControlledCreaturePermanent` (creature permanents controlled by the ability's
/// controller) restricted by `PowerPredicate(ComparisonType.MORE_THAN, 3)`, i.e. power 4 or
/// greater as `IntComparePredicate` reads the permanent's current power. The source's field
/// declaration and static initializer must equal this text token for token, the source may
/// have no other static initializer, and `filter` may be referenced nowhere else except as
/// the trigger's filter argument, so any other comparison, threshold, filter class, or added
/// predicate fails closed.
const GARRUKS_UPRISING_FILTER: &str = r#"private static final FilterPermanent filter = new FilterControlledCreaturePermanent("a creature you control with power 4 or greater");

    static {
        filter.add(new PowerPredicate(ComparisonType.MORE_THAN, 3));
    }"#;

/// Verify Garruk's Uprising's `filter` field (see `GARRUKS_UPRISING_FILTER`) and return the
/// minimum power it admits.
fn verify_controlled_power_filter(source: &str, variable: &str) -> Result<u8> {
    let unmappable = || {
        anyhow!(
            "unmapped {ETB_ALL_TRIGGER} filter {variable} (only Garruk's Uprising's controlled-creature power-4-or-greater filter is mapped)"
        )
    };
    if variable != "filter" {
        return Err(unmappable());
    }
    let tokens = crate::xmage::java_tokens(&strip_comments(source))?;
    let expected = crate::xmage::java_tokens(GARRUKS_UPRISING_FILTER)?;
    let occurrences = tokens
        .windows(expected.len())
        .filter(|window| *window == expected.as_slice())
        .count();
    let static_blocks = tokens
        .windows(2)
        .filter(|window| window[0] == "static" && window[1] == "{")
        .count();
    // Unqualified references (`mage.filter.FilterPermanent` imports are qualified): the
    // declaration, the static initializer, and the trigger argument.
    let references = tokens
        .iter()
        .enumerate()
        .filter(|(index, token)| {
            token.as_str() == variable && (*index == 0 || tokens[index - 1] != ".")
        })
        .count();
    if occurrences != 1 || static_blocks != 1 || references != 3 {
        return Err(unmappable());
    }
    Ok(4)
}

/// `this.addAbility(new EntersBattlefieldAllTriggeredAbility(Zone.BATTLEFIELD,
/// new DrawCardSourceControllerEffect(1), filter, false))` with Garruk's Uprising's exact
/// `filter` (see `verify_controlled_power_filter`).
///
/// XMage's four-argument constructor uses `SetTargetPointer.NONE`; `checkTrigger` matches the
/// entering permanent (after it entered, so with its current characteristics) against the
/// filter relative to the ability's controller, once per `ENTERS_THE_BATTLEFIELD` event,
/// hence once per entering creature. It has no intervening-if, so the draw happens even if
/// the source or the creature has left by resolution. Maps to
/// `TriggerEvent::ControlledCreatureEnters { minimum_power: 4 }` with the single effect
/// `DrawCards { amount: 1 }`. Every other statement mentioning the constructor fails closed:
/// assignments, other overloads, other zones, optional triggers, other effects or amounts,
/// other filters, and modifiers.
fn parse_creature_enters_all_trigger(
    statement: &str,
    source: &str,
) -> Result<(Ability, BTreeSet<String>)> {
    let Some(captures) =
        Regex::new(r"^this\.addAbility\s*\(\s*new\s+EntersBattlefieldAllTriggeredAbility\s*\(")?
            .captures(statement)
    else {
        bail!("unmapped {ETB_ALL_TRIGGER} statement: {statement}");
    };
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {ETB_ALL_TRIGGER} constructor"))?;
    let rest = statement[close + 1..].trim();
    if rest != ")" {
        bail!("unmapped {ETB_ALL_TRIGGER} modifier (no modifiers are mapped): {rest}");
    }
    let [zone, effect, filter, optional] = split_arguments(&statement[open + 1..close])?
        .try_into()
        .map_err(|parts: Vec<String>| {
            anyhow!(
                "unmapped {ETB_ALL_TRIGGER} overload ({} arguments; only (zone, effect, filter, optional) is mapped)",
                parts.len()
            )
        })?;
    if !Regex::new(r"^Zone\s*\.\s*BATTLEFIELD$")?.is_match(zone.trim()) {
        bail!("unmapped {ETB_ALL_TRIGGER} zone {}", zone.trim());
    }
    if parse_bool(&optional) != Some(false) {
        bail!(
            "unmapped {ETB_ALL_TRIGGER} optional flag {} (only false is mapped)",
            optional.trim()
        );
    }
    if !Regex::new(r"^new\s+DrawCardSourceControllerEffect\s*\(\s*1\s*\)$")?.is_match(effect.trim())
    {
        bail!("unmapped {ETB_ALL_TRIGGER} effect {}", effect.trim());
    }
    let minimum_power = verify_controlled_power_filter(source, filter.trim())?;
    Ok((
        Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::ControlledCreatureEnters { minimum_power },
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::DrawCards { amount: 1 }],
        },
        [
            ETB_ALL_TRIGGER,
            "DrawCardSourceControllerEffect",
            "FilterControlledCreaturePermanent",
            "PowerPredicate",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    ))
}

const CONTROLLED_GRANT: &str = "GainAbilityControlledEffect";

/// `this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(
/// TrampleAbility.getInstance(), Duration.WhileOnBattlefield,
/// StaticFilters.FILTER_PERMANENT_CREATURES)))`: "Creatures you control have trample".
///
/// The three-argument constructor does not exclude the source; a static ability's effect
/// re-evaluates every creature permanent (`FILTER_PERMANENT_CREATURES` = `new
/// FilterCreaturePermanent("creatures")`) controlled by the source's controller continuously
/// (layer 6) while the source is on the battlefield with its abilities. Maps to
/// `GrantKeywordToCreatures { keyword: Trample, controller: You }`. Every other statement
/// mentioning the effect fails closed: other keywords, durations, filters, the
/// `excludeSource` overload, assignments, other enclosing abilities, and modifiers.
///
/// Two further exact shapes are mapped (`parse_controlled_grant`): Akroma's Memorial's
/// `CompoundAbility` variable granted to `new FilterControlledCreaturePermanent("Creatures")`
/// and Bootleggers' Stash's land Treasure ability granted to `StaticFilters.FILTER_LANDS`.
fn parse_controlled_grant(
    statement: &str,
    compounds: &mut BTreeMap<String, Vec<Keyword>>,
) -> Result<(Ability, BTreeSet<String>)> {
    let Some(captures) = Regex::new(
        r"^this\.addAbility\s*\(\s*new\s+SimpleStaticAbility\s*\(\s*new\s+GainAbilityControlledEffect\s*\(",
    )?
    .captures(statement) else {
        bail!("unmapped {CONTROLLED_GRANT} statement: {statement}");
    };
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {CONTROLLED_GRANT} constructor"))?;
    let parts = split_arguments(&statement[open + 1..close])?;
    let [ability, duration, filter] = parts.as_slice() else {
        return parse_controlled_keyword_grant(statement);
    };
    let (ability, duration, filter) = (ability.trim(), duration.trim(), filter.trim());
    let static_ability = |effect: Effect| Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![effect],
    };
    // Akroma's Memorial: a compound keyword list held in a variable.
    if let Some(keywords) = compounds.get(ability) {
        let rest = statement[close + 1..].trim();
        if !Regex::new(r"^\)\s*\)$")?.is_match(rest) {
            bail!("unmapped {CONTROLLED_GRANT} static ability shape or modifier: {rest}");
        }
        if !Regex::new(r"^Duration\s*\.\s*WhileOnBattlefield$")?.is_match(duration) {
            bail!("unmapped {CONTROLLED_GRANT} duration {duration}");
        }
        if !Regex::new(
            r#"^(?:StaticFilters\s*\.\s*FILTER_PERMANENT_CREATURES|new\s+FilterControlledCreaturePermanent\s*\(\s*"Creatures"\s*\))$"#,
        )?
        .is_match(filter)
        {
            bail!("unmapped {CONTROLLED_GRANT} compound filter {filter}");
        }
        let granted = Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: keywords
                .iter()
                .map(|keyword| Effect::GrantKeywordToCreatures {
                    keyword: *keyword,
                    controller: ControllerPredicate::You,
                })
                .collect(),
        };
        compounds.remove(ability);
        let mut mapped: BTreeSet<String> = ["SimpleStaticAbility", CONTROLLED_GRANT]
            .into_iter()
            .map(str::to_owned)
            .collect();
        if filter.contains("FilterControlledCreaturePermanent") {
            mapped.insert("FilterControlledCreaturePermanent".to_owned());
        }
        return Ok((granted, mapped));
    }
    // Bootleggers' Stash: lands you control have "{T}: Create a Treasure token."
    if ability.starts_with("new SimpleActivatedAbility") {
        let rest = statement[close + 1..].trim();
        if !Regex::new(r"^\)\s*\)$")?.is_match(rest) {
            bail!("unmapped {CONTROLLED_GRANT} static ability shape or modifier: {rest}");
        }
        if !Regex::new(
            r"^new\s+SimpleActivatedAbility\s*\(\s*new\s+CreateTokenEffect\s*\(\s*new\s+TreasureToken\s*\(\s*\)\s*\)\s*,\s*new\s+TapSourceCost\s*\(\s*\)\s*\)$",
        )?
        .is_match(ability)
        {
            bail!(
                "unmapped {CONTROLLED_GRANT} granted activated ability {ability} (only {{T}}: Create a Treasure token is mapped)"
            );
        }
        if !Regex::new(r"^Duration\s*\.\s*WhileOnBattlefield$")?.is_match(duration) {
            bail!("unmapped {CONTROLLED_GRANT} duration {duration}");
        }
        if !Regex::new(r"^StaticFilters\s*\.\s*FILTER_LANDS$")?.is_match(filter) {
            bail!("unmapped {CONTROLLED_GRANT} land-grant filter {filter}");
        }
        return Ok((
            static_ability(Effect::GrantAbilityToControlledLands {
                ability: Box::new(crate::ir::land_treasure_ability()),
            }),
            [
                "SimpleStaticAbility",
                CONTROLLED_GRANT,
                "SimpleActivatedAbility",
                "CreateTokenEffect",
                "TreasureToken",
                "TapSourceCost",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        ));
    }
    parse_controlled_keyword_grant(statement)
}

const COMPOUND_ABILITY: &str = "CompoundAbility";

/// `CompoundAbility <variable> = new CompoundAbility(<keyword>, ...)` (Akroma's Memorial):
/// each element is `<Flying|FirstStrike|Vigilance|Trample|Haste>Ability.getInstance()` or
/// `ProtectionAbility.from(ObjectColor.<C1>[, ObjectColor.<C2>])` (one `ProtectionFrom` per
/// color; XMage's two-color protection is protection from each). No rule-text overload, no
/// duplicates, at least two keywords; everything else fails closed.
fn parse_compound_keywords(statement: &str) -> Result<(String, Vec<Keyword>, BTreeSet<String>)> {
    let Some(captures) =
        Regex::new(r"^CompoundAbility\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*new\s+CompoundAbility\s*\(")?
            .captures(statement)
    else {
        bail!("unmapped {COMPOUND_ABILITY} statement: {statement}");
    };
    let variable = captures[1].to_owned();
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {COMPOUND_ABILITY} constructor"))?;
    if !statement[close + 1..].trim().is_empty() {
        bail!(
            "unmapped {COMPOUND_ABILITY} modifier: {}",
            &statement[close + 1..]
        );
    }
    let singleton = Regex::new(
        r"^(FlyingAbility|FirstStrikeAbility|VigilanceAbility|TrampleAbility|HasteAbility)\s*\.\s*getInstance\s*\(\s*\)$",
    )?;
    let protection = Regex::new(
        r"^ProtectionAbility\s*\.\s*from\s*\(\s*ObjectColor\s*\.\s*([A-Z]+)\s*(?:,\s*ObjectColor\s*\.\s*([A-Z]+)\s*)?\)$",
    )?;
    let color = |name: &str| -> Result<crate::ir::Color> {
        use crate::ir::Color;
        Ok(match name {
            "WHITE" => Color::White,
            "BLUE" => Color::Blue,
            "BLACK" => Color::Black,
            "RED" => Color::Red,
            "GREEN" => Color::Green,
            other => bail!("unmapped protection color ObjectColor.{other}"),
        })
    };
    let mut keywords = Vec::new();
    let mut mapped = BTreeSet::new();
    for part in split_arguments(&statement[open + 1..close])? {
        let part = part.trim();
        let parsed = if let Some(captures) = singleton.captures(part) {
            mapped.insert(captures[1].to_owned());
            vec![match &captures[1] {
                "FlyingAbility" => Keyword::Flying,
                "FirstStrikeAbility" => Keyword::FirstStrike,
                "VigilanceAbility" => Keyword::Vigilance,
                "TrampleAbility" => Keyword::Trample,
                "HasteAbility" => Keyword::Haste,
                _ => unreachable!("regex only matches mapped keyword abilities"),
            }]
        } else if let Some(captures) = protection.captures(part) {
            mapped.insert("ProtectionAbility".to_owned());
            let mut colors = vec![Keyword::ProtectionFrom(color(&captures[1])?)];
            if let Some(second) = captures.get(2) {
                colors.push(Keyword::ProtectionFrom(color(second.as_str())?));
            }
            colors
        } else {
            bail!("unmapped {COMPOUND_ABILITY} element {part}");
        };
        for keyword in parsed {
            if keywords.contains(&keyword) {
                bail!("duplicate {COMPOUND_ABILITY} keyword {keyword:?}");
            }
            keywords.push(keyword);
        }
    }
    if keywords.len() < 2 {
        bail!("{COMPOUND_ABILITY} must grant at least two keywords");
    }
    Ok((variable, keywords, mapped))
}

fn parse_controlled_keyword_grant(statement: &str) -> Result<(Ability, BTreeSet<String>)> {
    let Some(captures) = Regex::new(
        r"^this\.addAbility\s*\(\s*new\s+SimpleStaticAbility\s*\(\s*new\s+GainAbilityControlledEffect\s*\(",
    )?
    .captures(statement) else {
        bail!("unmapped {CONTROLLED_GRANT} statement: {statement}");
    };
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {CONTROLLED_GRANT} constructor"))?;
    let rest = statement[close + 1..].trim();
    if !Regex::new(r"^\)\s*\)$")?.is_match(rest) {
        bail!("unmapped {CONTROLLED_GRANT} static ability shape or modifier: {rest}");
    }
    let [ability, duration, filter] = split_arguments(&statement[open + 1..close])?
        .try_into()
        .map_err(|parts: Vec<String>| {
            anyhow!(
                "unmapped {CONTROLLED_GRANT} overload ({} arguments; only (ability, duration, filter) is mapped)",
                parts.len()
            )
        })?;
    let Some(keyword_ability) =
        Regex::new(r"^(TrampleAbility|HasteAbility)\s*\.\s*getInstance\s*\(\s*\)$")?
            .captures(ability.trim())
            .map(|captures| captures[1].to_owned())
    else {
        bail!(
            "unmapped {CONTROLLED_GRANT} ability {} (only TrampleAbility and HasteAbility are mapped)",
            ability.trim()
        );
    };
    let keyword = match keyword_ability.as_str() {
        "TrampleAbility" => Keyword::Trample,
        "HasteAbility" => Keyword::Haste,
        _ => unreachable!("regex only matches mapped keyword abilities"),
    };
    if !Regex::new(r"^Duration\s*\.\s*WhileOnBattlefield$")?.is_match(duration.trim()) {
        bail!("unmapped {CONTROLLED_GRANT} duration {}", duration.trim());
    }
    if !Regex::new(r"^StaticFilters\s*\.\s*FILTER_PERMANENT_CREATURES$")?.is_match(filter.trim()) {
        bail!("unmapped {CONTROLLED_GRANT} filter {}", filter.trim());
    }
    Ok((
        Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::GrantKeywordToCreatures {
                keyword,
                controller: ControllerPredicate::You,
            }],
        },
        [
            "SimpleStaticAbility",
            CONTROLLED_GRANT,
            keyword_ability.as_str(),
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    ))
}

const METALCRAFT_CONDITION: &str = "MetalcraftCondition";
const METALCRAFT_HINT: &str = "MetalcraftHint";
const ACTIVATE_IF_CONDITION: &str = "ActivateIfConditionActivatedAbility";

/// XMage's `MetalcraftCondition.apply`: `containsControlled(filter, source, game, 3)` over
/// `FILTER_CONTROLLED_PERMANENT_ARTIFACT`, i.e. the source's controller controls three or
/// more artifact permanents (current characteristics; the source counts only if it is an
/// artifact).
const METALCRAFT_ARTIFACTS: u8 = 3;

/// One statement of Inventors' Fair's metalcraft family (see `parse_metalcraft_statement`).
enum MetalcraftStatement {
    /// The upkeep life-gain trigger, added directly.
    Trigger(Ability, BTreeSet<String>),
    /// `Ability <variable> = new ActivateIfConditionActivatedAbility(...)`: the tutor, still
    /// pending its `{T}` and sacrifice costs.
    Tutor(String, Ability, BTreeSet<String>),
    /// `this.addAbility(<variable>.addHint(MetalcraftHint.instance))`.
    AddWithHint(String),
}

/// Route every statement naming `MetalcraftCondition`, `MetalcraftHint`, or
/// `ActivateIfConditionActivatedAbility` (Inventors' Fair, pinned):
///
/// - `this.addAbility(new BeginningOfUpkeepTriggeredAbility(new GainLifeEffect(1))
///   .withInterveningIf(MetalcraftCondition.instance))`: XMage's one-argument upkeep trigger
///   is controller-scoped (`TargetController.YOU`) and not optional; `withInterveningIf`
///   checks the condition in `checkInterveningIfClause` when the upkeep begins and again on
///   resolution (CR 603.4). Maps to an upkeep trigger with intervening-if
///   `ControlsArtifactsAtLeast(3)` and the single effect `ChangeLife { Controller, 1 }`.
/// - `Ability ability = new ActivateIfConditionActivatedAbility(new
///   SearchLibraryPutInHandEffect(new TargetCardInLibrary(StaticFilters.FILTER_CARD_ARTIFACT),
///   true), new GenericManaCost(4), MetalcraftCondition.instance)`: the three-argument overload
///   (battlefield zone). `canActivate` checks the condition only when activating (CR 602.5b);
///   the ability resolves even if it no longer holds. The two-argument search effect reveals
///   (`true`), never uses "that card" text, and always shuffles; the target is one artifact
///   card (`FilterArtifactCard`) with minimum 0, so failing to find is legal. Maps to an
///   activated ability with activation condition `ControlsArtifactsAtLeast(3)`, mana cost
///   `{4}`, and the single effect `SearchLibraryPutInHand { artifact, reveal: true }`; the
///   `{T}` and sacrifice costs come from the following `addCost` statements.
/// - `this.addAbility(ability.addHint(MetalcraftHint.instance))`: adds the pending tutor; the
///   hint only annotates the client UI and is not represented, but it must be present.
///
/// Every other shape fails closed: other amounts, costs, conditions, filters, reveal flags,
/// overloads, modifiers, hints, and assignments.
fn parse_metalcraft_statement(statement: &str) -> Result<MetalcraftStatement> {
    let mapped = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };
    if let Some(captures) = Regex::new(
        r"^this\.addAbility\s*\(\s*([A-Za-z][A-Za-z0-9_]*)\s*\.\s*addHint\s*\(\s*MetalcraftHint\s*\.\s*instance\s*\)\s*\)$",
    )?
    .captures(statement)
    {
        return Ok(MetalcraftStatement::AddWithHint(captures[1].to_owned()));
    }
    if let Some(captures) =
        Regex::new(r"^this\.addAbility\s*\(\s*new\s+BeginningOfUpkeepTriggeredAbility\s*\(")?
            .captures(statement)
    {
        let open = captures.get(0).expect("capture zero").end() - 1;
        let close = matching_delimiter(statement, open, b'(', b')')
            .context("unterminated BeginningOfUpkeepTriggeredAbility constructor")?;
        let rest = statement[close + 1..].trim();
        if !Regex::new(
            r"^\.\s*withInterveningIf\s*\(\s*MetalcraftCondition\s*\.\s*instance\s*\)\s*\)$",
        )?
        .is_match(rest)
        {
            bail!(
                "unmapped metalcraft upkeep trigger modifier (only .withInterveningIf(MetalcraftCondition.instance) is mapped): {rest}"
            );
        }
        let arguments = statement[open + 1..close].trim();
        if !Regex::new(r"^new\s+GainLifeEffect\s*\(\s*1\s*\)$")?.is_match(arguments) {
            bail!(
                "unmapped metalcraft upkeep trigger arguments (only new GainLifeEffect(1) is mapped): {arguments}"
            );
        }
        return Ok(MetalcraftStatement::Trigger(
            Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(crate::ir::Trigger {
                    event: crate::ir::TriggerEvent::Upkeep,
                    condition: Some(Condition::ControlsArtifactsAtLeast(METALCRAFT_ARTIFACTS)),
                    scope: crate::ir::TriggerScope::Controller,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::ChangeLife {
                    player: AffectedPlayer::Controller,
                    amount: 1,
                }],
            },
            mapped(&[
                "BeginningOfUpkeepTriggeredAbility",
                "GainLifeEffect",
                METALCRAFT_CONDITION,
            ]),
        ));
    }
    if let Some(captures) = Regex::new(
        r"^Ability\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*new\s+ActivateIfConditionActivatedAbility\s*\(",
    )?
    .captures(statement)
    {
        let variable = captures[1].to_owned();
        let open = captures.get(0).expect("capture zero").end() - 1;
        let close = matching_delimiter(statement, open, b'(', b')')
            .with_context(|| format!("unterminated {ACTIVATE_IF_CONDITION} constructor"))?;
        if !statement[close + 1..].trim().is_empty() {
            bail!(
                "unmapped {ACTIVATE_IF_CONDITION} modifier: {}",
                statement[close + 1..].trim()
            );
        }
        let [effect, cost, condition] = split_arguments(&statement[open + 1..close])?
            .try_into()
            .map_err(|parts: Vec<String>| {
                anyhow!(
                    "unmapped {ACTIVATE_IF_CONDITION} overload ({} arguments; only (effect, cost, condition) is mapped)",
                    parts.len()
                )
            })?;
        if !Regex::new(
            r"^new\s+SearchLibraryPutInHandEffect\s*\(\s*new\s+TargetCardInLibrary\s*\(\s*StaticFilters\s*\.\s*FILTER_CARD_ARTIFACT\s*\)\s*,\s*true\s*\)$",
        )?
        .is_match(effect.trim())
        {
            bail!(
                "unmapped {ACTIVATE_IF_CONDITION} effect (only a revealed artifact search to hand is mapped): {}",
                effect.trim()
            );
        }
        if !Regex::new(r"^new\s+GenericManaCost\s*\(\s*4\s*\)$")?.is_match(cost.trim()) {
            bail!(
                "unmapped {ACTIVATE_IF_CONDITION} cost (only new GenericManaCost(4) is mapped): {}",
                cost.trim()
            );
        }
        if !Regex::new(r"^MetalcraftCondition\s*\.\s*instance$")?.is_match(condition.trim()) {
            bail!(
                "unmapped {ACTIVATE_IF_CONDITION} condition (only MetalcraftCondition.instance is mapped): {}",
                condition.trim()
            );
        }
        return Ok(MetalcraftStatement::Tutor(
            variable,
            Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: Some(Condition::ControlsArtifactsAtLeast(
                    METALCRAFT_ARTIFACTS,
                )),
                cost: Cost::Mana(vec![ManaSymbol::Generic(4)]),
                targets: vec![],
                effects: vec![Effect::SearchLibraryPutInHand {
                    filter: SearchLibraryFilter {
                        card_types: vec![CardType::Artifact],
                        subtypes_any: vec![],
                        basic: None,
                    },
                    reveal: true,
                }],
            },
            mapped(&[
                ACTIVATE_IF_CONDITION,
                "SearchLibraryPutInHandEffect",
                "TargetCardInLibrary",
                "GenericManaCost",
                METALCRAFT_CONDITION,
            ]),
        ));
    }
    bail!("unmapped metalcraft statement: {statement}")
}

/// Inventors' Fair's complete card at the pinned commit: a legendary land with no mana cost
/// whose abilities are exactly, in order, the metalcraft upkeep life gain, `{T}: Add {C}`,
/// and the metalcraft tutor costing `{4}, {T}, sacrifice this`. Any other combination (a
/// missing or extra ability, another card type or supertype) fails closed.
fn verify_inventors_fair_shape(
    characteristics: &CardDefinition,
    abilities: &[Ability],
) -> Result<()> {
    if characteristics.card_types != [CardType::Land]
        || characteristics.supertypes != [crate::ir::Supertype::Legendary]
        || !characteristics.subtypes.is_empty()
        || !characteristics.mana_cost.is_empty()
    {
        bail!(
            "metalcraft abilities are only mapped on a legendary land with no mana cost (Inventors' Fair)"
        );
    }
    let expected = [
        Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::Upkeep,
                condition: Some(Condition::ControlsArtifactsAtLeast(METALCRAFT_ARTIFACTS)),
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::ChangeLife {
                player: AffectedPlayer::Controller,
                amount: 1,
            }],
        },
        Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![fixed_mana(ManaSymbol::Colorless, 1)],
        },
        Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: Some(Condition::ControlsArtifactsAtLeast(METALCRAFT_ARTIFACTS)),
            cost: Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(4)]),
                Cost::TapSource,
                Cost::SacrificeSource,
            ]),
            targets: vec![],
            effects: vec![Effect::SearchLibraryPutInHand {
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Artifact],
                    subtypes_any: vec![],
                    basic: None,
                },
                reveal: true,
            }],
        },
    ];
    if abilities != expected {
        bail!(
            "metalcraft abilities are only mapped as Inventors' Fair's exact ability list (upkeep life gain, {{T}}: Add {{C}}, {{4}}, {{T}}, sacrifice: artifact tutor)"
        );
    }
    Ok(())
}

/// Require exactly one top-level declaration of the card-local class `name` whose tokens
/// equal `expected`'s.
pub(crate) fn verify_local_class(source: &str, name: &str, expected: &str) -> Result<()> {
    let source = strip_comments(source);
    let source = source.as_str();
    let declaration = Regex::new(&format!(
        r"(?m)^\s*(?:final\s+)?class\s+{}\b[^{{]*\{{",
        regex::escape(name)
    ))?;
    let found = declaration.find_iter(source).collect::<Vec<_>>();
    let [found] = found.as_slice() else {
        bail!(
            "expected exactly one local class {name}, found {}",
            found.len()
        );
    };
    let close = matching_delimiter(source, found.end() - 1, b'{', b'}')
        .with_context(|| format!("unterminated local class {name}"))?;
    let actual = &source[found.start()..=close];
    if crate::xmage::java_tokens(actual)? != crate::xmage::java_tokens(expected)? {
        bail!("unmapped semantics in local class {name}");
    }
    Ok(())
}

/// The single effect of a beginning-of-step trigger: `DamageControllerEffect(n[, "it"])`,
/// `UntapSourceEffect()`, or an optional `DoIfCostPaid(new UntapSourceEffect(),
/// new GenericManaCost(n), "prompt")` with an optional `withChooseHint(new
/// ConditionHint(SourceTappedCondition.*))`. The choose hint only annotates XMage's yes/no
/// dialog; it is not a trigger or resolution condition, so it is mapped but not represented.
fn parse_step_trigger_effect(expression: &str, mapped: &mut BTreeSet<String>) -> Result<Effect> {
    let expression = expression.trim();
    let captures = Regex::new(r"^new\s+([A-Za-z][A-Za-z0-9_]*)\s*\(")?
        .captures(expression)
        .with_context(|| format!("unmapped trigger effect expression {expression}"))?;
    let constructor = captures[1].to_owned();
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(expression, open, b'(', b')')
        .with_context(|| format!("unterminated {constructor} constructor"))?;
    let arguments = &expression[open + 1..close];
    let suffix = expression[close + 1..].trim();
    let effect = match constructor.as_str() {
        "DamageControllerEffect" if suffix.is_empty() => parse_rider(&constructor, arguments)?,
        "UntapSourceEffect" if suffix.is_empty() && arguments.trim().is_empty() => {
            Effect::UntapSource
        }
        "DoIfCostPaid" => {
            if !suffix.is_empty()
                && !Regex::new(
                    r"^\.\s*withChooseHint\s*\(\s*new\s+ConditionHint\s*\(\s*SourceTappedCondition\s*\.\s*(?:TAPPED|UNTAPPED)\s*\)\s*\)$",
                )?
                .is_match(suffix)
            {
                bail!("unmapped DoIfCostPaid modifier: {suffix}");
            }
            if !suffix.is_empty() {
                mapped.insert("ConditionHint".to_owned());
            }
            // The three-argument overload is the optional ("you may pay") form; the
            // non-optional and on-not-paid overloads are not mapped.
            let [inner, cost, prompt] =
                split_arguments(arguments)?
                    .try_into()
                    .map_err(|parts: Vec<String>| {
                        anyhow!("unmapped DoIfCostPaid arguments ({} parts)", parts.len())
                    })?;
            if !Regex::new(r"^new\s+UntapSourceEffect\s*\(\s*\)$")?.is_match(inner.trim()) {
                bail!("unmapped DoIfCostPaid inner effect: {inner}");
            }
            if !Regex::new(r#"^"(?:\\.|[^"\\])*"$"#)?.is_match(prompt.trim()) {
                bail!("unmapped DoIfCostPaid prompt: {prompt}");
            }
            let amount = Regex::new(r"^new\s+GenericManaCost\s*\(\s*(\d+)\s*\)$")?
                .captures(cost.trim())
                .with_context(|| format!("unmapped DoIfCostPaid cost: {cost}"))?[1]
                .parse::<u8>()?;
            mapped.extend(["UntapSourceEffect".to_owned(), "GenericManaCost".to_owned()]);
            Effect::DoIfCostPaid {
                cost: Cost::Mana(vec![ManaSymbol::Generic(amount)]),
                effect: Box::new(Effect::UntapSource),
            }
        }
        _ => bail!("unmapped beginning-of-step trigger effect {constructor}: {expression}"),
    };
    mapped.insert(constructor);
    Ok(effect)
}

/// The single-argument `EntersBattlefieldWithCountersAbility(CounterType.<TYPE>.createInstance(n))`
/// (XMage wraps an `AddCountersSourceEffect` in an `EntersBattlefieldAbility`, a replacement
/// applied as the permanent enters). Only counter kinds the engine stores and the scenario
/// generator exercises are mapped (WISH); every other kind, the `(counter, noun)` overload,
/// and non-literal amounts fail closed.
fn parse_entry_counters(arguments: &str) -> Result<(CounterType, u8)> {
    let captures = Regex::new(
        r"^\s*CounterType\s*\.\s*([A-Z_0-9]+)\s*\.\s*createInstance\s*\(\s*(\d*)\s*\)\s*$",
    )?
    .captures(arguments)
    .with_context(|| {
        format!("unmapped EntersBattlefieldWithCountersAbility arguments: {arguments}")
    })?;
    let counter = match &captures[1] {
        "WISH" => CounterType::Wish,
        other => bail!(
            "unmapped EntersBattlefieldWithCountersAbility counter type CounterType.{other} (only WISH is mapped)"
        ),
    };
    // `createInstance()` is `createInstance(1)` in XMage.
    let amount = match &captures[2] {
        "" => 1,
        amount => amount
            .parse::<u8>()
            .with_context(|| format!("unmapped entry counter amount {amount}"))?,
    };
    if amount == 0 {
        bail!("unmapped EntersBattlefieldWithCountersAbility with zero counters");
    }
    Ok((counter, amount))
}

fn record_mapped_argument_constructors(
    arguments: &str,
    mapped: &mut BTreeSet<String>,
) -> Result<()> {
    for (constructor, _) in constructor_calls(arguments)? {
        if matches!(
            constructor.as_str(),
            "TapSourceCost"
                | "SacrificeSourceCost"
                | "PayLifeCost"
                | "OpponentPresentCondition"
                | "AddManaOfAnyColorEffect"
                | "GenericManaCost"
                | "SacrificeTargetCost"
                | "DiscardTargetCost"
                | "RemoveCountersSourceCost"
                | "DrawCardSourceControllerEffect"
                | "GainLifeEffect"
                | "UntapTargetEffect"
                | "DestroyAllEffect"
                | "PutCardFromHandOntoBattlefieldEffect"
                | "SearchLibraryPutInHandEffect"
                | "GainAbilityTargetEffect"
                | "ReturnFromGraveyardToHandTargetEffect"
                | "DamageTargetEffect"
                | "CreateTokenEffect"
                | "TargetCardInLibrary"
                | "TargetCardInHand"
        ) {
            mapped.insert(constructor);
        }
    }
    Ok(())
}

fn fixed_mana(mana: ManaSymbol, amount: u8) -> Effect {
    Effect::AddMana { mana, amount }
}

fn parse_mana_factory(arguments: &str) -> Result<(ManaSymbol, u8)> {
    let captures =
        Regex::new(r"Mana\.(White|Blue|Black|Red|Green|Colorless)Mana\s*\(\s*(\d+)\s*\)")?
            .captures(arguments)
            .context("missing fixed Mana factory")?;
    let mana = match &captures[1] {
        "White" => ManaSymbol::White,
        "Blue" => ManaSymbol::Blue,
        "Black" => ManaSymbol::Black,
        "Red" => ManaSymbol::Red,
        "Green" => ManaSymbol::Green,
        "Colorless" => ManaSymbol::Colorless,
        other => bail!("unmapped Mana factory color {other}"),
    };
    Ok((mana, captures[2].parse()?))
}

fn parse_embedded_cost(arguments: &str) -> Result<Option<Cost>> {
    let constructors = constructor_calls(arguments)?;
    let costs = constructors
        .into_iter()
        .filter(|(name, _)| name.ends_with("Cost"))
        .map(|(name, arguments)| {
            let cost = parse_cost(&name, &arguments)?;
            ensure_mana_ability_cost(&name, &cost)?;
            Ok(cost)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(match costs.as_slice() {
        [] => None,
        [cost] => Some(cost.clone()),
        _ => Some(Cost::Composite(costs)),
    })
}

fn parse_cost(constructor: &str, arguments: &str) -> Result<Cost> {
    match constructor {
        "TapSourceCost" if arguments.trim().is_empty() => Ok(Cost::TapSource),
        "SacrificeSourceCost" if arguments.trim().is_empty() => Ok(Cost::SacrificeSource),
        "PayLifeCost" => Ok(Cost::PayLife(parse_u8(arguments, "PayLifeCost")?)),
        "GenericManaCost" => Ok(Cost::Mana(vec![ManaSymbol::Generic(parse_u8(
            arguments,
            "GenericManaCost",
        )?)])),
        "ManaCostsImpl" => {
            let raw = Regex::new(r#"^\s*"((?:\{[^{}"]+\})+)"\s*$"#)?
                .captures(arguments)
                .with_context(|| format!("unmapped ManaCostsImpl arguments: {arguments}"))?;
            Ok(Cost::Mana(parse_mana_symbols(&raw[1]).with_context(
                || format!("unmapped ManaCostsImpl mana string {}", &raw[1]),
            )?))
        }
        "SacrificeTargetCost" => {
            let name = static_filter_name(arguments).with_context(|| {
                format!("unmapped SacrificeTargetCost filter (only StaticFilters are mapped): {arguments}")
            })?;
            // XMage wraps the filter in a TargetSacrifice, which adds a "you control" predicate,
            // so every mapped sacrifice filter is a controlled-permanent filter.
            Ok(Cost::SacrificeTarget {
                filter: static_filter(name)?.permanent_filter(name)?,
            })
        }
        "DiscardTargetCost" => {
            if !Regex::new(r"^\s*new\s+TargetCardInHand\s*\(\s*\)\s*$")?.is_match(arguments) {
                bail!("unmapped DiscardTargetCost arguments: {arguments}");
            }
            Ok(Cost::Discard {
                count: 1,
                filter: card_filter(vec![], None),
            })
        }
        "RemoveCountersSourceCost" => {
            if !Regex::new(r"^\s*CounterType\.WISH\.createInstance\s*\(\s*\)\s*$")?
                .is_match(arguments)
            {
                bail!("unmapped RemoveCountersSourceCost arguments: {arguments}");
            }
            Ok(Cost::RemoveCounters {
                counter: CounterType::Wish,
                amount: 1,
            })
        }
        "DiscardSourceCost" => bail!(
            "unmapped XMage cost DiscardSourceCost: the IR discard cost cannot express discarding this card"
        ),
        other => bail!("unmapped XMage mana cost constructor {other}"),
    }
}

/// Mana abilities keep their pre-existing cost vocabulary; the activated-ability costs are not
/// accepted on mana abilities until the engine pays them.
fn ensure_mana_ability_cost(constructor: &str, cost: &Cost) -> Result<()> {
    if !matches!(
        cost,
        Cost::TapSource | Cost::SacrificeSource | Cost::PayLife(_)
    ) {
        bail!("unmapped XMage mana cost constructor {constructor} on a mana ability");
    }
    Ok(())
}

/// Builds a `SimpleActivatedAbility(effect, cost)` pending ability. Returns the ability plus any
/// mapped constructors that `record_mapped_argument_constructors` cannot see (generic
/// `ManaCostsImpl<>` and static filter definitions outside the constructor).
fn build_activated_ability(
    arguments: &str,
    source: &str,
) -> Result<(PendingAbility, BTreeSet<String>)> {
    let parts = split_arguments(arguments)?;
    let (effect_expression, cost_expression) = match parts.as_slice() {
        [effect, cost] => (effect, cost),
        [zone, _, _] if zone.starts_with("Zone.") => {
            bail!(
                "unsupported activation zone {zone} (only the default battlefield zone is mapped)"
            );
        }
        _ => bail!("unmapped SimpleActivatedAbility arguments: {arguments}"),
    };
    let mut extra_mapped = BTreeSet::new();
    let (effect_constructor, effect_arguments) = parse_constructor_expression(effect_expression)?;
    let effect = parse_activated_effect(
        &effect_constructor,
        &effect_arguments,
        source,
        &mut extra_mapped,
    )?;
    let (cost_constructor, cost_arguments) = parse_constructor_expression(cost_expression)?;
    let cost = parse_cost(&cost_constructor, &cost_arguments)?;
    extra_mapped.insert(effect_constructor);
    extra_mapped.insert(cost_constructor);
    Ok((
        PendingAbility {
            ability: Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: None,
                cost,
                targets: vec![],
                effects: vec![effect],
            },
        },
        extra_mapped,
    ))
}

fn parse_activated_effect(
    constructor: &str,
    arguments: &str,
    source: &str,
    extra_mapped: &mut BTreeSet<String>,
) -> Result<Effect> {
    let parts = split_arguments(arguments)?;
    let unmapped = || anyhow!("unmapped {constructor} arguments: {arguments}");
    match constructor {
        "DrawCardSourceControllerEffect" => Ok(Effect::DrawCards {
            amount: parse_u8(arguments, constructor)?,
        }),
        "WinGameSourceControllerEffect" if parts.is_empty() => {
            crate::xmage_spell::require_imports(
                source,
                &["mage.abilities.effects.common.WinGameSourceControllerEffect"],
            )?;
            Ok(Effect::WinGame)
        }
        "GainLifeEffect" => Ok(Effect::ChangeLife {
            player: AffectedPlayer::Controller,
            amount: i16::from(parse_u8(arguments, constructor)?),
        }),
        "UntapTargetEffect" if parts.is_empty() => Ok(Effect::UntapTarget),
        "ReturnFromGraveyardToHandTargetEffect" if parts.is_empty() => {
            Ok(Effect::ReturnFromGraveyardToHandTarget)
        }
        "DestroyAllEffect" => {
            let (filter, no_regen) = match parts.as_slice() {
                [filter] => (filter, false),
                [filter, no_regen] => (filter, parse_bool(no_regen).ok_or_else(unmapped)?),
                _ => return Err(unmapped()),
            };
            if let Some(name) = static_filter_name(filter) {
                bail!("unmapped DestroyAllEffect filter StaticFilters.{name}");
            }
            let (filter, filter_constructor) = local_card_type_permanent_filter(source, filter)?;
            extra_mapped.insert(filter_constructor);
            Ok(Effect::DestroyAll { filter, no_regen })
        }
        "PutCardFromHandOntoBattlefieldEffect" => {
            let (filter, use_target_controller, tapped) = match parts.as_slice() {
                [filter] => (filter, None, None),
                [filter, use_target_controller] => (filter, Some(use_target_controller), None),
                [filter, use_target_controller, tapped] => {
                    (filter, Some(use_target_controller), Some(tapped))
                }
                _ => return Err(unmapped()),
            };
            if let Some(value) = use_target_controller
                && parse_bool(value) != Some(false)
            {
                bail!("unmapped {constructor} useTargetController {value} (only false is mapped)");
            }
            let tapped = match tapped {
                Some(tapped) => parse_bool(tapped).ok_or_else(unmapped)?,
                None => false,
            };
            Ok(Effect::PutFromHandOntoBattlefield {
                filter: card_filter_argument(filter, constructor)?,
                // XMage's effect always asks `chooseUse` before moving the card, so the put is
                // optional for every constructor overload.
                optional: true,
                tapped,
                // The activated effect puts exactly one card; the any-number
                // form only appears in bespoke triggered effects (Ghalta).
                maximum: Some(1),
            })
        }
        "SearchLibraryPutInHandEffect" => {
            let (target, reveal) = match parts.as_slice() {
                [target, reveal] | [target, reveal, _] => {
                    (target, parse_bool(reveal).ok_or_else(unmapped)?)
                }
                _ => return Err(unmapped()),
            };
            if let [_, _, text_that_card] = parts.as_slice()
                && parse_bool(text_that_card).is_none()
            {
                return Err(unmapped());
            }
            let (target_constructor, target_arguments) = parse_constructor_expression(target)?;
            if target_constructor != "TargetCardInLibrary" {
                bail!("unmapped {constructor} target {target_constructor}");
            }
            Ok(Effect::SearchLibraryPutInHand {
                filter: library_target_filter(&target_arguments)?,
                reveal,
            })
        }
        "GainAbilityTargetEffect" => {
            let [ability, duration] = parts.as_slice() else {
                return Err(unmapped());
            };
            if duration != "Duration.EndOfTurn" {
                bail!("unmapped {constructor} duration {duration}");
            }
            let keyword = Regex::new(r"^([A-Za-z]+Ability)\.getInstance\s*\(\s*\)$")?
                .captures(ability)
                .and_then(|captures| match &captures[1] {
                    "FlyingAbility" => Some(Keyword::Flying),
                    "ReachAbility" => Some(Keyword::Reach),
                    "HasteAbility" => Some(Keyword::Haste),
                    "TrampleAbility" => Some(Keyword::Trample),
                    "IndestructibleAbility" => Some(Keyword::Indestructible),
                    _ => None,
                })
                .with_context(|| format!("unmapped {constructor} ability {ability}"))?;
            Ok(Effect::GainAbilityTarget {
                keyword,
                duration: Duration::EndOfTurn,
            })
        }
        "CreateTokenEffect" => {
            // Only the one-argument overload (create one token, untapped, not attacking).
            let [token] = parts.as_slice() else {
                bail!(
                    "unmapped {constructor} overload ({} arguments; only (token) is mapped)",
                    parts.len()
                );
            };
            let (class, token_arguments) = parse_constructor_expression(token)?;
            if !token_arguments.trim().is_empty() {
                bail!("unmapped {class} constructor arguments: {token_arguments}");
            }
            let token = xmage_token(&class)?;
            extra_mapped.insert(class);
            Ok(Effect::CreateToken { token, amount: 1 })
        }
        "DamageTargetEffect" => {
            // The optional second argument is the display name of the damage source.
            let amount = match parts.as_slice() {
                [amount] => amount,
                [amount, name] if Regex::new(r#"^"[^"]*"$"#)?.is_match(name) => amount,
                _ => return Err(unmapped()),
            };
            Ok(Effect::DealDamageToTarget {
                amount: parse_u16(amount, constructor)?,
            })
        }
        other => bail!("unmapped XMage activated effect constructor {other}"),
    }
}

/// An XMage token class's characteristics, verified against the pinned sources in
/// `Mage/src/main/java/mage/game/permanent/token/` (XMage commit
/// `crate::xmage::PINNED_XMAGE_COMMIT`); every other token class fails closed.
///
/// - `GoatToken`: `super("Goat Token", "0/1 white Goat creature token")`, `CardType.CREATURE`,
///   `color.setWhite(true)`, `SubType.GOAT`, power 0, toughness 1.
/// - `HammerOfPurphorosGolemToken`: `super("Golem Token", "3/3 colorless Golem enchantment
///   artifact creature token")`, `CardType.ENCHANTMENT`, `CardType.ARTIFACT`,
///   `CardType.CREATURE` (in that order), `SubType.GOLEM`, no color, power 3, toughness 3.
///
/// Neither has abilities.
pub(crate) fn xmage_token(class: &str) -> Result<crate::ir::TokenDefinition> {
    use crate::ir::{Color, TokenDefinition};
    Ok(match class {
        "GoatToken" => TokenDefinition {
            name: "Goat Token".into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![crate::ir::Subtype::Named("Goat".into())],
            colors: vec![Color::White],
            power: 0,
            toughness: 1,
            keywords: vec![],
            abilities: vec![],
        },
        "HammerOfPurphorosGolemToken" => TokenDefinition {
            name: "Golem Token".into(),
            card_types: vec![
                CardType::Enchantment,
                CardType::Artifact,
                CardType::Creature,
            ],
            subtypes: vec![crate::ir::Subtype::Named("Golem".into())],
            colors: vec![],
            power: 3,
            toughness: 3,
            keywords: vec![],
            abilities: vec![],
        },
        "BeastToken" => TokenDefinition::beast(),
        "ElephantToken" => TokenDefinition::elephant(),
        "RabbitToken" => TokenDefinition::rabbit(),
        "WarriorToken" => TokenDefinition::warrior(),
        "ForestDryadToken" => TokenDefinition::forest_dryad(),
        "CitizenGreenWhiteToken" => TokenDefinition::citizen_green_white(),
        "HalflingToken" => TokenDefinition::halfling(),
        "FoodToken" => TokenDefinition::food(),
        "ShapeshifterColorlessToken" => TokenDefinition::shapeshifter_changeling(),
        "SoldierLifelinkToken" => TokenDefinition::soldier_lifelink(),
        other => bail!("unmapped XMage token class {other}"),
    })
}

pub(crate) fn parse_target(constructor: &str, arguments: &str) -> Result<TargetSpec> {
    let empty = arguments.trim().is_empty();
    let single = |zone: Zone, filter: ObjectFilter| TargetSpec {
        zones: vec![zone],
        filter,
        minimum: 1,
        maximum: 1,
    };
    match constructor {
        "TargetCreaturePermanent" if empty => Ok(single(
            Zone::Battlefield,
            card_filter(vec![CardType::Creature], None),
        )),
        "TargetArtifactPermanent" if empty => Ok(single(
            Zone::Battlefield,
            card_filter(vec![CardType::Artifact], None),
        )),
        "TargetCreatureOrPlaneswalker" if empty => Ok(single(
            Zone::Battlefield,
            card_filter(vec![CardType::Creature, CardType::Planeswalker], None),
        )),
        "TargetCardInHand" if empty => Ok(single(Zone::Hand, card_filter(vec![], None))),
        "TargetCardInLibrary" => {
            let filter = library_target_filter(arguments)?;
            if !filter.subtypes_any.is_empty() || filter.basic.is_some() {
                bail!("unmapped TargetCardInLibrary filter: {arguments}");
            }
            Ok(single(Zone::Library, card_filter(filter.card_types, None)))
        }
        "TargetCardInGraveyard" => {
            let name = static_filter_name(arguments).with_context(|| {
                format!("unmapped TargetCardInGraveyard filter (only StaticFilters are mapped): {arguments}")
            })?;
            Ok(single(
                Zone::Graveyard,
                static_filter(name)?.graveyard_filter(name)?,
            ))
        }
        other => bail!("unmapped XMage target constructor {other}({arguments})"),
    }
}

/// A `StaticFilters.FILTER_*` definition, verified against the pinned
/// `Mage/src/main/java/mage/filter/StaticFilters.java`.
enum StaticFilter {
    /// A plain `Filter*Card` with only a card-type predicate.
    Card(Vec<CardType>),
    /// A card filter whose name restricts it to your graveyard.
    CardInYourGraveyard(Vec<CardType>),
    /// A `Filter*Permanent` with only a card-type predicate (controller is supplied by context).
    Permanent(Vec<CardType>),
}

fn static_filter(name: &str) -> Result<StaticFilter> {
    Ok(match name {
        // FilterCreatureCard("a creature card")
        "FILTER_CARD_CREATURE_A" => StaticFilter::Card(vec![CardType::Creature]),
        // FilterLandCard("a land card")
        "FILTER_CARD_LAND_A" => StaticFilter::Card(vec![CardType::Land]),
        // FilterArtifactCard("artifact card from your graveyard")
        "FILTER_CARD_ARTIFACT_FROM_YOUR_GRAVEYARD" => {
            StaticFilter::CardInYourGraveyard(vec![CardType::Artifact])
        }
        // FilterCreaturePermanent()
        "FILTER_PERMANENT_CREATURE" => StaticFilter::Permanent(vec![CardType::Creature]),
        // FilterControlledArtifactPermanent("an artifact")
        "FILTER_CONTROLLED_PERMANENT_ARTIFACT_AN" => {
            StaticFilter::Permanent(vec![CardType::Artifact])
        }
        // FilterLandPermanent()
        "FILTER_LAND" => StaticFilter::Permanent(vec![CardType::Land]),
        other => bail!("unmapped XMage static filter StaticFilters.{other}"),
    })
}

impl StaticFilter {
    fn search_filter(self, name: &str) -> Result<SearchLibraryFilter> {
        match self {
            StaticFilter::Card(card_types) => Ok(SearchLibraryFilter {
                card_types,
                subtypes_any: vec![],
                basic: None,
            }),
            _ => bail!("StaticFilters.{name} is not a library or hand card filter"),
        }
    }

    fn graveyard_filter(self, name: &str) -> Result<ObjectFilter> {
        match self {
            StaticFilter::CardInYourGraveyard(card_types) => {
                Ok(card_filter(card_types, Some(ControllerPredicate::You)))
            }
            _ => bail!("StaticFilters.{name} is not a graveyard card filter"),
        }
    }

    /// Only valid where XMage itself restricts the filter to permanents you control
    /// (e.g. `TargetSacrifice`).
    fn permanent_filter(self, name: &str) -> Result<PermanentFilter> {
        match self {
            StaticFilter::Permanent(card_types) => Ok(PermanentFilter {
                controller: ControllerPredicate::You,
                token: false,
                untapped: false,
                card_types,
                excluded_subtypes: vec![],
                minimum_mana_value: None,
            }),
            _ => bail!("StaticFilters.{name} is not a permanent filter"),
        }
    }
}

fn static_filter_name(expression: &str) -> Option<&str> {
    let expression = expression.trim();
    let name = expression.strip_prefix("StaticFilters.")?;
    (!name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'))
    .then_some(name)
}

fn card_filter_argument(expression: &str, constructor: &str) -> Result<SearchLibraryFilter> {
    let name = static_filter_name(expression).with_context(|| {
        format!(
            "unmapped {constructor} filter {} (locally defined filters are not mapped; only StaticFilters are)",
            expression.trim()
        )
    })?;
    static_filter(name)?.search_filter(name)
}

/// `TargetCardInLibrary()` (any card) or `TargetCardInLibrary(StaticFilters.FILTER_*)`.
fn library_target_filter(arguments: &str) -> Result<SearchLibraryFilter> {
    if arguments.trim().is_empty() {
        return Ok(SearchLibraryFilter {
            card_types: vec![],
            subtypes_any: vec![],
            basic: None,
        });
    }
    match split_arguments(arguments)?.as_slice() {
        [filter] => card_filter_argument(filter, "TargetCardInLibrary"),
        _ => bail!("unmapped TargetCardInLibrary arguments: {arguments}"),
    }
}

/// Maps a `private static final FilterPermanent <name> = new FilterPermanent("...")` whose only
/// modification is a single static `<name>.add(Predicates.or(CardType.X.getPredicate(), ...))`.
fn local_card_type_permanent_filter(
    source: &str,
    variable: &str,
) -> Result<(PermanentFilter, String)> {
    let variable = variable.trim();
    let unmappable = || {
        anyhow!(
            "unmapped locally defined filter {variable} (only a FilterPermanent restricted by Predicates.or of card types is mapped)"
        )
    };
    if !Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$")?.is_match(variable) {
        return Err(unmappable());
    }
    let source = strip_comments(source);
    let escaped = regex::escape(variable);
    let declaration = Regex::new(&format!(
        r#"private\s+static\s+final\s+FilterPermanent\s+{escaped}\s*=\s*new\s+FilterPermanent\s*\(\s*"[^"]*"\s*\)\s*;"#
    ))?;
    if declaration.find_iter(&source).count() != 1 {
        return Err(unmappable());
    }
    // Count member accesses on the variable itself, ignoring qualified names such as the
    // `mage.filter.FilterPermanent` import.
    let member_uses = Regex::new(&format!(r"\b{escaped}\s*\."))?
        .find_iter(&source)
        .filter(|found| !source[..found.start()].trim_end().ends_with('.'))
        .count();
    let predicate = Regex::new(&format!(
        r"\b{escaped}\s*\.\s*add\s*\(\s*Predicates\.or\s*\(((?:\s*CardType\.[A-Z]+\.getPredicate\s*\(\s*\)\s*,?)+)\s*\)\s*\)\s*;"
    ))?;
    let matches = predicate.captures_iter(&source).collect::<Vec<_>>();
    let [captures] = matches.as_slice() else {
        return Err(unmappable());
    };
    if member_uses != 1 || captures[1].trim_end().ends_with(',') {
        return Err(unmappable());
    }
    let card_types = Regex::new(r"CardType\.([A-Z]+)\.getPredicate")?
        .captures_iter(&captures[1])
        .map(|card_type| {
            Ok(match &card_type[1] {
                "ARTIFACT" => CardType::Artifact,
                "CREATURE" => CardType::Creature,
                "ENCHANTMENT" => CardType::Enchantment,
                "LAND" => CardType::Land,
                "PLANESWALKER" => CardType::Planeswalker,
                "BATTLE" => CardType::Battle,
                other => bail!("unmapped permanent card type {other} in filter {variable}"),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((
        PermanentFilter {
            controller: ControllerPredicate::Any,
            token: false,
            untapped: false,
            card_types,
            excluded_subtypes: vec![],
            minimum_mana_value: None,
        },
        "FilterPermanent".to_owned(),
    ))
}

fn card_filter(card_types: Vec<CardType>, owner: Option<ControllerPredicate>) -> ObjectFilter {
    ObjectFilter {
        controller: None,
        owner,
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
    }
}

fn parse_bool(expression: &str) -> Option<bool> {
    match expression.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Parses an argument that must be exactly one `new Ctor(...)` (or `new Ctor<>(...)`) expression.
pub(crate) fn parse_constructor_expression(expression: &str) -> Result<(String, String)> {
    let expression = expression.trim();
    let captures =
        Regex::new(r"^new\s+([A-Za-z][A-Za-z0-9_]*)\s*(?:<\s*>)?\s*\(")?.captures(expression);
    let Some(captures) = captures else {
        bail!("unmapped argument expression {expression}");
    };
    let open = captures.get(0).expect("capture zero").end() - 1;
    let close = matching_delimiter(expression, open, b'(', b')')
        .with_context(|| format!("unterminated {} constructor", &captures[1]))?;
    if !expression[close + 1..].trim().is_empty() {
        bail!("unmapped expression after {} constructor", &captures[1]);
    }
    Ok((
        captures[1].to_owned(),
        expression[open + 1..close].to_owned(),
    ))
}

fn parse_rider(constructor: &str, arguments: &str) -> Result<Effect> {
    match constructor {
        "DamageControllerEffect" => {
            let captures = Regex::new(r#"^\s*(\d+)\s*(?:,\s*"it"\s*)?$"#)?
                .captures(arguments)
                .with_context(|| format!("unmapped {constructor} arguments: {arguments}"))?;
            Ok(Effect::DealDamage {
                player: AffectedPlayer::Controller,
                amount: parse_u16(&captures[1], constructor)?,
            })
        }
        "LoseLifeSourceControllerEffect" | "LoseLifeControllerEffect" => Ok(Effect::ChangeLife {
            player: AffectedPlayer::Controller,
            amount: -i16::from(parse_u8(arguments, constructor)?),
        }),
        "GainLifeAllEffect" => {
            let captures = Regex::new(r"^\s*(\d+)\s*,\s*TargetController\.OPPONENT\s*$")?
                .captures(arguments)
                .with_context(|| format!("unmapped {constructor} arguments: {arguments}"))?;
            Ok(Effect::ChangeLife {
                player: AffectedPlayer::EachOpponent,
                amount: i16::from(parse_u8(&captures[1], constructor)?),
            })
        }
        other => bail!("unmapped XMage mana rider constructor {other}"),
    }
}

fn append_cost(existing: Cost, added: Cost) -> Cost {
    match existing {
        Cost::Composite(mut costs) => {
            costs.push(added);
            Cost::Composite(costs)
        }
        cost => Cost::Composite(vec![cost, added]),
    }
}

fn parse_opponent_presence_condition(arguments: &str) -> Result<Option<Condition>> {
    if !arguments.contains("OpponentPresentCondition") {
        return Ok(None);
    }
    let known = Regex::new(r"new\s+OpponentPresentCondition\s*\(\s*\)")?;
    if !known.is_match(arguments) {
        bail!("malformed OpponentPresentCondition");
    }
    Ok(Some(Condition::OpponentPresent))
}

fn is_mana_constructor(constructor: &str) -> bool {
    matches!(
        constructor,
        "WhiteManaAbility"
            | "BlueManaAbility"
            | "BlackManaAbility"
            | "RedManaAbility"
            | "GreenManaAbility"
            | "ColorlessManaAbility"
            | "AnyColorManaAbility"
            | "SimpleManaAbility"
            | "CommanderColorIdentityManaAbility"
            | "ConditionalColorlessManaAbility"
    )
}

pub(crate) fn primary_constructor_body(source: &str) -> Result<&str> {
    let class = Regex::new(r"public\s+(?:final\s+)?class\s+([A-Za-z][A-Za-z0-9_]*)")?
        .captures(source)
        .context("missing XMage card class")?[1]
        .to_owned();
    let signature = Regex::new(&format!(
        r"public\s+{}\s*\([^)]*\)\s*\{{",
        regex::escape(&class)
    ))?
    .find(source)
    .context("missing primary XMage card constructor")?;
    let open = signature.end() - 1;
    let close = matching_delimiter(source, open, b'{', b'}')
        .context("unterminated primary XMage card constructor")?;
    Ok(&source[open + 1..close])
}

pub(crate) fn strip_comments(source: &str) -> String {
    let without_blocks = Regex::new(r"(?s)/\*.*?\*/")
        .expect("valid block-comment regex")
        .replace_all(source, "");
    Regex::new(r"(?m)//.*$")
        .expect("valid line-comment regex")
        .replace_all(&without_blocks, "")
        .into_owned()
}

pub(crate) fn split_statements(source: &str) -> Result<Vec<String>> {
    let mut statements = split_top_level(source, b';')?;
    let trailing = statements.pop().unwrap_or_default();
    if !trailing.is_empty() {
        bail!("unterminated Java statement in primary constructor");
    }
    Ok(statements)
}

/// Splits a constructor argument list on its top-level commas.
pub(crate) fn split_arguments(arguments: &str) -> Result<Vec<String>> {
    if arguments.trim().is_empty() {
        return Ok(vec![]);
    }
    let parts = split_top_level(arguments, b',')?;
    if parts.iter().any(String::is_empty) {
        bail!("empty argument in constructor argument list: {arguments}");
    }
    Ok(parts)
}

/// Splits `source` on `separator` outside strings, parentheses, and braces. The final segment
/// (possibly empty) is always included.
fn split_top_level(source: &str, separator: u8) -> Result<Vec<String>> {
    let mut statements = Vec::new();
    let mut start = 0;
    let mut parentheses = 0usize;
    let mut braces = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (index, byte) in source.bytes().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'(' => parentheses += 1,
            b')' => {
                parentheses = parentheses
                    .checked_sub(1)
                    .context("unbalanced ')' in constructor")?;
            }
            b'{' => braces += 1,
            b'}' => {
                braces = braces
                    .checked_sub(1)
                    .context("unbalanced '}' in constructor")?;
            }
            byte if byte == separator && parentheses == 0 && braces == 0 => {
                statements.push(source[start..index].trim().to_owned());
                start = index + 1;
            }
            _ => {}
        }
    }
    if in_string || parentheses != 0 || braces != 0 {
        bail!("unterminated Java expression in primary constructor");
    }
    statements.push(source[start..].trim().to_owned());
    Ok(statements)
}

fn parse_ability_assignment(statement: &str) -> Result<Option<(String, String, String)>> {
    let captures = Regex::new(
        r"^(?:(?:Ability|SimpleActivatedAbility)\s+)?([A-Za-z][A-Za-z0-9_]*)\s*=\s*new\s+([A-Za-z][A-Za-z0-9_]*)\s*\(",
    )?
    .captures(statement);
    let Some(captures) = captures else {
        return Ok(None);
    };
    let whole = captures.get(0).expect("capture zero");
    let open = whole.end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .context("unterminated ability constructor")?;
    if !statement[close + 1..].trim().is_empty() {
        bail!("unmapped expression after ability constructor");
    }
    Ok(Some((
        captures[1].to_owned(),
        captures[2].to_owned(),
        statement[open + 1..close].to_owned(),
    )))
}

fn parse_added_constructor(statement: &str) -> Result<Option<(Option<String>, String, String)>> {
    let prefix = Regex::new(r"^this\.addAbility\s*\(\s*new\s+([A-Za-z][A-Za-z0-9_]*)\s*\(")?;
    let Some(captures) = prefix.captures(statement) else {
        return Ok(None);
    };
    let whole = captures.get(0).expect("capture zero");
    let open = whole.end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .context("unterminated direct ability constructor")?;
    if statement[close + 1..].trim() != ")" {
        bail!("malformed this.addAbility constructor expression");
    }
    Ok(Some((
        None,
        captures[1].to_owned(),
        statement[open + 1..close].to_owned(),
    )))
}

fn parse_member_constructor(
    statement: &str,
    method: &str,
) -> Result<Option<(String, String, String)>> {
    let prefix = Regex::new(&format!(
        r"^([A-Za-z][A-Za-z0-9_]*)\.{}\s*\(\s*new\s+([A-Za-z][A-Za-z0-9_]*)\s*\(",
        regex::escape(method)
    ))?;
    let Some(captures) = prefix.captures(statement) else {
        return Ok(None);
    };
    let whole = captures.get(0).expect("capture zero");
    let open = whole.end() - 1;
    let close = matching_delimiter(statement, open, b'(', b')')
        .with_context(|| format!("unterminated {method} constructor"))?;
    if statement[close + 1..].trim() != ")" {
        bail!("malformed {method} constructor expression");
    }
    Ok(Some((
        captures[1].to_owned(),
        captures[2].to_owned(),
        statement[open + 1..close].to_owned(),
    )))
}

fn parse_added_variable(statement: &str) -> Result<Option<String>> {
    Ok(
        Regex::new(r"^this\.addAbility\s*\(\s*([A-Za-z][A-Za-z0-9_]*)\s*\)$")?
            .captures(statement)
            .map(|captures| captures[1].to_owned()),
    )
}

fn constructor_calls(source: &str) -> Result<Vec<(String, String)>> {
    let constructor = Regex::new(r"\bnew\s+([A-Za-z][A-Za-z0-9_]*)\s*\(")?;
    let mut calls = Vec::new();
    for captures in constructor.captures_iter(source) {
        let whole = captures.get(0).expect("capture zero");
        let open = whole.end() - 1;
        let close = matching_delimiter(source, open, b'(', b')')
            .with_context(|| format!("unterminated {} constructor", &captures[1]))?;
        calls.push((captures[1].to_owned(), source[open + 1..close].to_owned()));
    }
    Ok(calls)
}

fn matching_delimiter(source: &str, open_index: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, byte) in source.as_bytes()[open_index..].iter().copied().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        if byte == b'"' {
            in_string = true;
        } else if byte == open {
            depth += 1;
        } else if byte == close {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(open_index + offset);
            }
        }
    }
    None
}

fn parse_u8(arguments: &str, constructor: &str) -> Result<u8> {
    first_integer(arguments, constructor)?
        .parse()
        .map_err(Into::into)
}

fn parse_u16(arguments: &str, constructor: &str) -> Result<u16> {
    first_integer(arguments, constructor)?
        .parse()
        .map_err(Into::into)
}

fn first_integer<'a>(arguments: &'a str, constructor: &str) -> Result<&'a str> {
    Ok(Regex::new(r"^\s*(\d+)\s*$")?
        .captures(arguments)
        .with_context(|| format!("{constructor} is missing a literal amount"))?
        .get(1)
        .expect("first integer capture")
        .as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{CardType, Subtype, Supertype};

    fn characteristics(name: &str) -> CardDefinition {
        CardDefinition {
            name: name.to_owned(),
            mana_cost: vec![ManaSymbol::Generic(7), ManaSymbol::Blue],
            supertypes: vec![Supertype::Legendary],
            card_types: vec![CardType::Artifact],
            subtypes: vec![Subtype::Named("CALLER_VALUE".to_owned())],
            power: 11,
            toughness: 12,
            abilities: vec![],
            other_face: None,
        }
    }

    #[test]
    fn unknown_mana_zones_and_constructor_arguments_are_rejected() {
        let source = include_str!("../references/xmage/cards/sol-ring/source.java");
        for changed in [
            source.replace("Zone.BATTLEFIELD", "Zone.HAND"),
            source.replace("new TapSourceCost()", "new TapSourceCost(), true"),
            source.replace("Mana.ColorlessMana(2)", "Mana.ColorlessMana(2, true)"),
        ] {
            let error = extract_mana_permanent(&changed, &characteristics("Sol Ring")).unwrap_err();
            assert!(error.to_string().contains("SimpleManaAbility"), "{error}");
        }
        for (constructor, arguments) in [("PayLifeCost", "1, true"), ("PayLifeCost", "1 + 1")] {
            assert!(parse_cost(constructor, arguments).is_err());
        }
        for (constructor, arguments) in [
            ("DamageControllerEffect", "1, false"),
            ("DamageControllerEffect", "1, \"it\", true"),
            ("LoseLifeControllerEffect", "1, false"),
            ("GainLifeAllEffect", "1, TargetController.OPPONENT, false"),
            ("GainLifeAllEffect", "1, TargetController.YOU"),
        ] {
            assert!(parse_rider(constructor, arguments).is_err());
        }
    }

    fn extract(source: &str, name: &str) -> ManaPermanentExtraction {
        extract_mana_permanent(source, &characteristics(name))
            .unwrap()
            .unwrap()
    }

    #[test]
    fn birds_of_paradise_preserves_characteristics_and_extracts_flying() {
        let source = r#"
            public final class BirdsOfParadise extends CardImpl {
                public BirdsOfParadise(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{G}");
                    this.subtype.add(SubType.BIRD);
                    this.power = new MageInt(0);
                    this.toughness = new MageInt(1);
                    this.addAbility(FlyingAbility.getInstance());
                    this.addAbility(new AnyColorManaAbility());
                }
            }
        "#;
        let supplied = characteristics("Birds of Paradise");
        let result = extract_mana_permanent(source, &supplied).unwrap().unwrap();
        assert_eq!(result.card.name, supplied.name);
        assert_eq!(result.card.mana_cost, supplied.mana_cost);
        assert_eq!(result.card.supertypes, supplied.supertypes);
        assert_eq!(result.card.card_types, supplied.card_types);
        assert_eq!(result.card.subtypes, supplied.subtypes);
        assert_eq!(result.card.power, supplied.power);
        assert_eq!(result.card.toughness, supplied.toughness);
        assert_eq!(
            result.card.abilities[0].effects,
            vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Flying
            }]
        );
        assert_eq!(
            result.card.abilities[1].effects,
            vec![Effect::AddManaAnyColor { amount: 1 }]
        );
        assert!(result.diagnostics.is_empty());
        assert!(result.mapped_constructors.contains("FlyingAbility"));
    }

    #[test]
    fn singleton_source_keywords_require_exact_known_shapes() {
        let source = include_str!("../references/xmage/cards/birds-of-paradise/source.java");
        for (constructor, keyword) in [
            ("FlyingAbility", Keyword::Flying),
            ("ReachAbility", Keyword::Reach),
            ("HasteAbility", Keyword::Haste),
            ("TrampleAbility", Keyword::Trample),
            ("IndestructibleAbility", Keyword::Indestructible),
        ] {
            let changed = source.replace("FlyingAbility", constructor);
            let result = extract(&changed, "Keyword Creature");
            assert!(result.diagnostics.is_empty());
            assert_eq!(result.card.abilities[0].kind, AbilityKind::Static);
            assert_eq!(result.card.abilities[0].cost, Cost::None);
            assert_eq!(
                result.card.abilities[0].effects,
                vec![Effect::StaticSourceKeyword { keyword }]
            );
        }
        for expression in [
            "new FlyingAbility()",
            "new FlyingAbility(true)",
            "FlyingAbility.getInstance(true)",
            "FlyingAbility.getInstance(), true",
            "FlyingAbility.getInstance().copy()",
            "FlyingAbility.getInstance(Zone.BATTLEFIELD)",
            "ReachAbility.getInstance(false)",
            "HasteAbility.getInstance(), false",
            "new TrampleAbility()",
            "TrampleAbility.getInstance(true)",
            "IndestructibleAbility.getInstance(true)",
            "FirstStrikeAbility.getInstance()",
            "DefenderAbility.getInstance()",
            "AnyColorManaAbility.getInstance()",
            "GreenManaAbility.getInstance()",
        ] {
            let changed = source.replace("FlyingAbility.getInstance()", expression);
            let result = extract_mana_permanent(&changed, &characteristics("Unsupported Creature"));
            assert!(
                result.is_err() || !result.unwrap().unwrap().diagnostics.is_empty(),
                "{expression}"
            );
        }
        for statement in [
            "this.subtype.clear();",
            "this.supertype.add(SuperType.LEGENDARY, true);",
            "this.power = new MageInt(0).copy();",
            "this.toughness.add(1);",
            "this.power = new MageInt(2);",
            "super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, \"{G}\");",
            "this.addAbility(FlyingAbility.getInstance(), true);",
            "this.addAbility(new AnyColorManaAbility()); this.setCanTransform(true);",
        ] {
            let changed = source.replace(
                "this.addAbility(new AnyColorManaAbility());",
                &format!("this.addAbility(new AnyColorManaAbility()); {statement}"),
            );
            assert!(
                extract_mana_permanent(&changed, &characteristics("Unsupported Creature")).is_err(),
                "{statement}"
            );
        }
        let malformed_super = source.replace(
            r#"super(ownerId,setInfo,new CardType[]{CardType.CREATURE},"{G}")"#,
            r#"super(ownerId,setInfo,new CardType[]{CardType.CREATURE},"{G}",true)"#,
        );
        assert!(
            extract_mana_permanent(&malformed_super, &characteristics("Unsupported Creature"))
                .is_err()
        );
    }

    #[test]
    fn trample_and_indestructible_extract_as_separate_static_keywords() {
        let source = r#"
            public final class ArmoredBehemoth extends CardImpl {
                public ArmoredBehemoth(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{4}{R}{R}");
                    this.subtype.add(SubType.DINOSAUR);
                    this.power = new MageInt(7);
                    this.toughness = new MageInt(6);
                    this.addAbility(TrampleAbility.getInstance());
                    this.addAbility(IndestructibleAbility.getInstance());
                    this.addAbility(new RedManaAbility());
                }
            }
        "#;
        let result = extract(source, "Armored Behemoth");
        assert_eq!(result.card.abilities.len(), 3);
        assert_eq!(
            result.card.abilities[0].effects,
            vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Trample
            }]
        );
        assert_eq!(
            result.card.abilities[1].effects,
            vec![Effect::StaticSourceKeyword {
                keyword: Keyword::Indestructible
            }]
        );
        assert!(result.diagnostics.is_empty());
        assert!(result.mapped_constructors.contains("TrampleAbility"));
        assert!(result.mapped_constructors.contains("IndestructibleAbility"));
    }

    #[test]
    fn city_of_brass_extracts_separate_tapped_trigger() {
        let source = r#"
            public final class CityOfBrass extends CardImpl {
                public CityOfBrass(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new BecomesTappedSourceTriggeredAbility(
                        new DamageControllerEffect(1, "it")
                    ));
                    this.addAbility(new AnyColorManaAbility());
                }
            }
        "#;
        let result = extract(source, "City of Brass");
        assert_eq!(result.card.abilities.len(), 2);
        assert_eq!(
            result.card.abilities[1].effects,
            vec![Effect::AddManaAnyColor { amount: 1 }]
        );
        assert!(matches!(
            result.card.abilities[0].trigger,
            Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::PermanentTapped,
                scope: crate::ir::TriggerScope::Controller,
                ..
            })
        ));
        assert_eq!(
            result.card.abilities[0].effects,
            vec![Effect::DealDamage {
                player: AffectedPlayer::Controller,
                amount: 1
            }]
        );
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn karplusan_forest_extracts_fixed_mana_and_damage_riders() {
        let source = r#"
            public final class KarplusanForest extends CardImpl {
                public KarplusanForest(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new ColorlessManaAbility());
                    Ability redManaAbility = new RedManaAbility();
                    redManaAbility.addEffect(new DamageControllerEffect(1));
                    this.addAbility(redManaAbility);
                    Ability greenManaAbility = new GreenManaAbility();
                    greenManaAbility.addEffect(new DamageControllerEffect(1));
                    this.addAbility(greenManaAbility);
                }
            }
        "#;
        let result = extract(source, "Karplusan Forest");
        assert_eq!(result.card.abilities.len(), 3);
        assert_eq!(
            result.card.abilities[0].effects,
            vec![fixed_mana(ManaSymbol::Colorless, 1)]
        );
        for (ability, mana) in result.card.abilities[1..]
            .iter()
            .zip([ManaSymbol::Red, ManaSymbol::Green])
        {
            assert_eq!(
                ability.effects,
                vec![
                    fixed_mana(mana, 1),
                    Effect::DealDamage {
                        player: AffectedPlayer::Controller,
                        amount: 1
                    }
                ]
            );
        }
    }

    #[test]
    fn multi_arg_subtype_add_is_a_mapped_statement() {
        let source = r#"
            public final class Badlands extends CardImpl {
                public Badlands(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId,setInfo,new CardType[]{CardType.LAND},"");
                    this.subtype.add(SubType.SWAMP, SubType.MOUNTAIN);
                    this.addAbility(new BlackManaAbility());
                    this.addAbility(new RedManaAbility());
                }
            }
        "#;
        let result = extract(source, "Badlands");
        assert_eq!(result.card.abilities.len(), 2);
        assert!(result.diagnostics.is_empty());
        assert!(result.mapped_constructors.contains("BlackManaAbility"));
        assert!(result.mapped_constructors.contains("RedManaAbility"));
    }

    #[test]
    fn mana_confluence_extracts_tap_and_life_composite_cost() {
        let source = r#"
            public final class ManaConfluence extends CardImpl {
                public ManaConfluence(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    Ability ability = new AnyColorManaAbility();
                    ability.addCost(new PayLifeCost(1));
                    this.addAbility(ability);
                }
            }
        "#;
        let result = extract(source, "Mana Confluence");
        assert_eq!(
            result.card.abilities[0].cost,
            Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)])
        );
    }

    #[test]
    fn grove_of_the_burnwillows_extracts_each_opponent_life_gain() {
        let source = r#"
            public final class GroveOfTheBurnwillows extends CardImpl {
                public GroveOfTheBurnwillows(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new ColorlessManaAbility());
                    Ability ability = new RedManaAbility();
                    ability.addEffect(new GainLifeAllEffect(1, TargetController.OPPONENT));
                    this.addAbility(ability);
                    ability = new GreenManaAbility();
                    ability.addEffect(new GainLifeAllEffect(1, TargetController.OPPONENT));
                    this.addAbility(ability);
                }
            }
        "#;
        let result = extract(source, "Grove of the Burnwillows");
        assert_eq!(result.card.abilities.len(), 3);
        for ability in &result.card.abilities[1..] {
            assert_eq!(
                ability.effects[1],
                Effect::ChangeLife {
                    player: AffectedPlayer::EachOpponent,
                    amount: 1
                }
            );
        }
    }

    #[test]
    fn lotus_petal_extracts_tap_and_sacrifice_composite_cost() {
        let source = r#"
            public final class LotusPetal extends CardImpl {
                public LotusPetal(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{0}");
                    Ability ability = new AnyColorManaAbility();
                    ability.addCost(new SacrificeSourceCost());
                    this.addAbility(ability);
                }
            }
        "#;
        let result = extract(source, "Lotus Petal");
        assert_eq!(
            result.card.abilities[0].cost,
            Cost::Composite(vec![Cost::TapSource, Cost::SacrificeSource])
        );
    }

    #[test]
    fn mana_vault_extracts_every_ability_in_source_order() {
        use crate::ir::{Trigger, TriggerEvent};
        let source = r#"
            public final class ManaVault extends CardImpl {
                public ManaVault(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{1}");
                    this.addAbility(new SimpleStaticAbility(
                        new DontUntapInControllersUntapStepSourceEffect()
                    ));
                    this.addAbility(new BeginningOfUpkeepTriggeredAbility(
                        new DoIfCostPaid(
                            new UntapSourceEffect(),
                            new GenericManaCost(4),
                            "Pay {4} to untap {this}?"
                        ).withChooseHint(new ConditionHint(SourceTappedCondition.UNTAPPED))
                    ));
                    this.addAbility(new BeginningOfDrawTriggeredAbility(
                        new DamageControllerEffect(1, "it"), false
                    ).withInterveningIf(SourceTappedCondition.TAPPED));
                    this.addAbility(new SimpleManaAbility(
                        Zone.BATTLEFIELD,
                        Mana.ColorlessMana(3),
                        new TapSourceCost()
                    ));
                }
            }
        "#;
        let result = extract(source, "Mana Vault");
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        let triggered = |event, condition, effect| Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event,
                condition,
                scope: crate::ir::TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![effect],
        };
        assert_eq!(
            result.card.abilities,
            vec![
                Ability {
                    kind: AbilityKind::Static,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::DoesNotUntapDuringControllersUntapStep],
                },
                // The choose hint is not a trigger condition: the upkeep trigger always fires.
                triggered(
                    TriggerEvent::Upkeep,
                    None,
                    Effect::DoIfCostPaid {
                        cost: Cost::Mana(vec![ManaSymbol::Generic(4)]),
                        effect: Box::new(Effect::UntapSource),
                    },
                ),
                triggered(
                    TriggerEvent::Draw,
                    Some(Condition::SourceTapped(true)),
                    Effect::DealDamage {
                        player: AffectedPlayer::Controller,
                        amount: 1,
                    },
                ),
                Ability {
                    kind: AbilityKind::Mana,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::TapSource,
                    targets: vec![],
                    effects: vec![fixed_mana(ManaSymbol::Colorless, 3)]
                },
            ]
        );
        for constructor in [
            "SimpleStaticAbility",
            "DontUntapInControllersUntapStepSourceEffect",
            "BeginningOfUpkeepTriggeredAbility",
            "DoIfCostPaid",
            "UntapSourceEffect",
            "GenericManaCost",
            "ConditionHint",
            "BeginningOfDrawTriggeredAbility",
            "DamageControllerEffect",
            "SimpleManaAbility",
            "TapSourceCost",
        ] {
            assert!(
                result.mapped_constructors.contains(constructor),
                "{constructor} not mapped"
            );
        }

        // An untapped intervening-if and an unconditional draw trigger are represented
        // exactly as written, never defaulted.
        let untapped = source.replace(
            "withInterveningIf(SourceTappedCondition.TAPPED)",
            "withInterveningIf(SourceTappedCondition.UNTAPPED)",
        );
        assert_eq!(
            extract(&untapped, "Mana Vault").card.abilities[2]
                .trigger
                .as_ref()
                .unwrap()
                .condition,
            Some(Condition::SourceTapped(false))
        );

        // Every unmapped variant fails closed.
        for (from, to) in [
            (
                "withInterveningIf(SourceTappedCondition.TAPPED)",
                "withInterveningIf(MyTurnCondition.instance)",
            ),
            (
                "withInterveningIf(SourceTappedCondition.TAPPED)",
                "withInterveningIf(SourceTappedCondition.TAPPED).setTriggerPhrase(\"x\")",
            ),
            (
                "new DamageControllerEffect(1, \"it\")",
                "new DamageControllerEffect(xValue)",
            ),
            (
                "new DamageControllerEffect(1, \"it\")",
                "new DamageControllerEffect(1, false)",
            ),
            (
                "new DamageControllerEffect(1, \"it\"), false",
                "new DamageControllerEffect(1, \"it\"), true",
            ),
            (
                "new DamageControllerEffect(1, \"it\")",
                "new LoseLifeSourceControllerEffect(1)",
            ),
            ("new GenericManaCost(4)", "new ManaCostsImpl<>(\"{4}\")"),
            ("new GenericManaCost(4)", "new PayLifeCost(4)"),
            ("new UntapSourceEffect(),\n", "new TapSourceEffect(),\n"),
            (
                "\"Pay {4} to untap {this}?\"",
                "\"Pay {4} to untap {this}?\", false",
            ),
            (
                "new ConditionHint(SourceTappedCondition.UNTAPPED)",
                "new ConditionHint(MyTurnCondition.instance)",
            ),
            (
                "new DontUntapInControllersUntapStepSourceEffect()",
                "new DontUntapInControllersNextUntapStepSourceEffect()",
            ),
            (
                "BeginningOfUpkeepTriggeredAbility(\n",
                "BeginningOfUpkeepTriggeredAbility(TargetController.ANY,\n",
            ),
        ] {
            let changed = source.replace(from, to);
            assert_ne!(changed, source, "{from} must occur in the fixture");
            match extract_mana_permanent(&changed, &characteristics("Mana Vault")) {
                Err(_) => {}
                Ok(Some(result)) => assert!(
                    !result.diagnostics.is_empty(),
                    "{to} extracted as {:?}",
                    result.card
                ),
                Ok(None) => panic!("{to} left the recognized family"),
            }
        }
    }

    #[test]
    fn command_tower_retains_dynamic_commander_identity_semantics() {
        let source = r#"
            public final class CommandTower extends CardImpl {
                public CommandTower(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new CommanderColorIdentityManaAbility());
                }
            }
        "#;
        let result = extract(source, "Command Tower");
        assert_eq!(
            result.card.abilities[0].effects,
            vec![Effect::AddManaCommanderIdentity { amount: 1 }]
        );
    }

    #[test]
    fn nonexistent_any_color_constructor_overload_is_rejected() {
        let source = r#"
            public final class TestLand extends CardImpl {
                public TestLand(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new AnyColorManaAbility(
                        new TapSourceCost(),
                        new OpponentPresentCondition()
                    ));
                }
            }
        "#;
        let error = extract_mana_permanent(source, &characteristics("Test Land"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unmapped arguments"), "{error}");
    }

    #[test]
    fn source_outside_family_returns_none() {
        let source = r#"
            public final class Vanilla extends CardImpl {
                public Vanilla(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{1}{G}");
                    this.power = new MageInt(2);
                    this.toughness = new MageInt(2);
                }
            }
        "#;
        assert_eq!(
            extract_mana_permanent(source, &characteristics("Vanilla")).unwrap(),
            None
        );
    }

    #[test]
    fn simple_mana_ability_accepts_any_color_effect() {
        let source = r#"
            public final class CovetedJewel extends CardImpl {
                public CovetedJewel(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{6}");
                    this.addAbility(new SimpleManaAbility(
                            Zone.BATTLEFIELD,
                            new AddManaOfAnyColorEffect(3),
                            new TapSourceCost()
                    ));
                }
            }
        "#;
        let result = extract(source, "Coveted Jewel");
        assert_eq!(
            result.card.abilities[0].effects,
            vec![Effect::AddManaAnyColor { amount: 3 }]
        );
        assert_eq!(result.card.abilities[0].cost, Cost::TapSource);
        assert!(result.diagnostics.is_empty());
        assert!(
            result
                .mapped_constructors
                .contains("AddManaOfAnyColorEffect")
        );
        // The any-color form still requires the battlefield zone, a literal
        // amount, and exactly one mapped activation cost.
        for changed in [
            source.replace("Zone.BATTLEFIELD", "Zone.HAND"),
            source.replace("AddManaOfAnyColorEffect(3)", "AddManaOfAnyColorEffect()"),
            source.replace(
                "AddManaOfAnyColorEffect(3)",
                "AddManaOfAnyColorEffect(3, true)",
            ),
            source.replace(
                "AddManaOfAnyColorEffect(3)",
                "AddManaOfAnyColorEffect(\"3\")",
            ),
            source.replace(
                "new TapSourceCost()",
                "new TapSourceCost(), new SacrificeSourceCost()",
            ),
            source.replace(
                "AddManaOfAnyColorEffect(3)",
                "AddManaOfAnyColorEffect(3), new DamageControllerEffect(1)",
            ),
        ] {
            let error = extract_mana_permanent(&changed, &characteristics("Coveted Jewel"))
                .unwrap_err()
                .to_string();
            assert!(error.contains("SimpleManaAbility"), "{error}");
        }
    }

    #[test]
    fn malformed_known_constructor_is_rejected() {
        let source = r#"
            public final class BrokenRock extends CardImpl {
                public BrokenRock(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{2}");
                    this.addAbility(new SimpleManaAbility(
                        Zone.BATTLEFIELD,
                        Mana.ColorlessMana(),
                        new TapSourceCost()
                    ));
                }
            }
        "#;
        let error = extract_mana_permanent(source, &characteristics("Broken Rock"))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("unmapped arguments for SimpleManaAbility"),
            "{error}"
        );
    }

    #[test]
    fn unknown_mana_constructor_and_rider_are_rejected() {
        let unknown_constructor = r#"
            public final class UnknownLand extends CardImpl {
                public UnknownLand(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new RainbowManaAbility());
                }
            }
        "#;
        let error = extract_mana_permanent(unknown_constructor, &characteristics("Unknown Land"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unmapped XMage mana ability"), "{error}");

        let unknown_rider = r#"
            public final class UnknownRiderLand extends CardImpl {
                public UnknownRiderLand(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    Ability ability = new RedManaAbility();
                    ability.addEffect(new DrawCardSourceControllerEffect(1));
                    this.addAbility(ability);
                }
            }
        "#;
        let error = extract_mana_permanent(unknown_rider, &characteristics("Unknown Rider Land"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unmapped XMage mana rider"), "{error}");
    }

    fn extraction_error(source: &str) -> String {
        format!(
            "{:#}",
            extract_mana_permanent(source, &characteristics("Activated Card")).unwrap_err()
        )
    }

    fn permanent_target(card_types: Vec<CardType>) -> TargetSpec {
        TargetSpec {
            zones: vec![Zone::Battlefield],
            filter: card_filter(card_types, None),
            minimum: 1,
            maximum: 1,
        }
    }

    const VOLTAIC_KEY: &str = r#"
        public final class VoltaicKey extends CardImpl {
            public VoltaicKey(UUID ownerId, CardSetInfo setInfo) {
                super(ownerId,setInfo,new CardType[]{CardType.ARTIFACT},"{1}");
                Ability ability = new SimpleActivatedAbility(new UntapTargetEffect(), new TapSourceCost());
                ability.addCost(new GenericManaCost(1));
                ability.addTarget(new TargetArtifactPermanent());
                this.addAbility(ability);
            }
        }
    "#;

    #[test]
    fn voltaic_key_extracts_targeted_untap_activated_ability() {
        let result = extract(VOLTAIC_KEY, "Voltaic Key");
        assert_eq!(
            result.card.abilities,
            vec![Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: None,
                cost: Cost::Composite(vec![
                    Cost::TapSource,
                    Cost::Mana(vec![ManaSymbol::Generic(1)])
                ]),
                targets: vec![permanent_target(vec![CardType::Artifact])],
                effects: vec![Effect::UntapTarget],
            }]
        );
        assert!(result.diagnostics.is_empty());
        for constructor in [
            "SimpleActivatedAbility",
            "UntapTargetEffect",
            "TapSourceCost",
            "GenericManaCost",
            "TargetArtifactPermanent",
        ] {
            assert!(
                result.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
        // Targets on unknown variables, unmapped targets, and malformed shapes fail closed.
        for (from, to, expected) in [
            (
                "ability.addTarget(",
                "other.addTarget(",
                "addTarget called on unknown ability variable other",
            ),
            (
                "new TargetArtifactPermanent()",
                "new TargetPermanent()",
                "TargetPermanent",
            ),
            (
                "new TargetArtifactPermanent()",
                "new TargetArtifactPermanent(2)",
                "TargetArtifactPermanent",
            ),
            (
                "new UntapTargetEffect()",
                "new UntapTargetEffect(true)",
                "UntapTargetEffect",
            ),
            (
                "new TapSourceCost())",
                "new TapSourceCost(), true)",
                "unmapped SimpleActivatedAbility arguments",
            ),
            (
                "new UntapTargetEffect()",
                "new UntapTargetEffect().setText(\"x\")",
                "UntapTargetEffect",
            ),
        ] {
            let error = extraction_error(&VOLTAIC_KEY.replace(from, to));
            assert!(error.contains(expected), "{to}: {error}");
        }
        // The validator still requires exactly one target for a targeted effect.
        let untargeted =
            VOLTAIC_KEY.replace("ability.addTarget(new TargetArtifactPermanent());", "");
        assert!(extraction_error(&untargeted).contains("targeted activated effects"));
    }

    #[test]
    fn quicksilver_amulet_extracts_typed_variable_and_hand_put() {
        let source = r#"
            public final class QuicksilverAmulet extends CardImpl {
                public QuicksilverAmulet(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{4}");
                    SimpleActivatedAbility ability = new SimpleActivatedAbility(
                            new PutCardFromHandOntoBattlefieldEffect(StaticFilters.FILTER_CARD_CREATURE_A),
                            new ManaCostsImpl<>("{4}"));
                    ability.addCost(new TapSourceCost());
                    this.addAbility(ability);
                }
            }
        "#;
        let result = extract(source, "Quicksilver Amulet");
        assert_eq!(result.card.abilities.len(), 1);
        let ability = &result.card.abilities[0];
        assert_eq!(ability.kind, AbilityKind::Activated);
        assert_eq!(
            ability.cost,
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(4)]),
                Cost::TapSource
            ])
        );
        assert!(ability.targets.is_empty());
        assert_eq!(
            ability.effects,
            vec![Effect::PutFromHandOntoBattlefield {
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Creature],
                    subtypes_any: vec![],
                    basic: None,
                },
                optional: true,
                tapped: false,
                maximum: Some(1),
            }]
        );
        assert!(result.mapped_constructors.contains("ManaCostsImpl"));
        assert!(
            result
                .mapped_constructors
                .contains("PutCardFromHandOntoBattlefieldEffect")
        );

        // Horizon of Progress's land overload carries the tapped flag.
        let tapped = source.replace(
            "StaticFilters.FILTER_CARD_CREATURE_A)",
            "StaticFilters.FILTER_CARD_LAND_A, false, true)",
        );
        assert_eq!(
            extract(&tapped, "Land Amulet").card.abilities[0].effects,
            vec![Effect::PutFromHandOntoBattlefield {
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Land],
                    subtypes_any: vec![],
                    basic: None,
                },
                optional: true,
                tapped: true,
                maximum: Some(1),
            }]
        );
        for (to, expected) in [
            (
                "StaticFilters.FILTER_CARD_CREATURE_A, true)",
                "useTargetController",
            ),
            (
                "StaticFilters.FILTER_CARD_ARTIFACT_FROM_YOUR_GRAVEYARD)",
                "not a library or hand card filter",
            ),
            (
                "StaticFilters.FILTER_CARD_CREATURES)",
                "StaticFilters.FILTER_CARD_CREATURES",
            ),
        ] {
            let error =
                extraction_error(&source.replace("StaticFilters.FILTER_CARD_CREATURE_A)", to));
            assert!(error.contains(expected), "{to}: {error}");
        }
        for mana in ["{X}", "{R/G}", "4"] {
            let error = extraction_error(&source.replace("\"{4}\"", &format!("\"{mana}\"")));
            assert!(error.contains("ManaCostsImpl"), "{mana}: {error}");
        }
    }

    const TRADING_POST: &str = r#"
        public final class TradingPost extends CardImpl {
            public TradingPost(UUID ownerId, CardSetInfo setInfo) {
                super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{4}");
                Ability ability1 = new SimpleActivatedAbility(new GainLifeEffect(4), new GenericManaCost(1));
                ability1.addCost(new TapSourceCost());
                ability1.addCost(new DiscardTargetCost(new TargetCardInHand()));
                this.addAbility(ability1);
                Ability ability2 = new SimpleActivatedAbility(new CreateTokenEffect(new GoatToken()), new GenericManaCost(1));
                ability2.addCost(new TapSourceCost());
                ability2.addCost(new PayLifeCost(1));
                this.addAbility(ability2);
                Ability ability3 = new SimpleActivatedAbility(new ReturnFromGraveyardToHandTargetEffect(), new GenericManaCost(1));
                ability3.addTarget(new TargetCardInGraveyard(StaticFilters.FILTER_CARD_ARTIFACT_FROM_YOUR_GRAVEYARD));
                ability3.addCost(new TapSourceCost());
                ability3.addCost(new SacrificeTargetCost(StaticFilters.FILTER_PERMANENT_CREATURE));
                this.addAbility(ability3);
                Ability ability4 = new SimpleActivatedAbility(new DrawCardSourceControllerEffect(1), new GenericManaCost(1));
                ability4.addCost(new TapSourceCost());
                ability4.addCost(new SacrificeTargetCost(StaticFilters.FILTER_CONTROLLED_PERMANENT_ARTIFACT_AN));
                this.addAbility(ability4);
            }
        }
    "#;

    const TRADING_POST_SOURCE: &str =
        include_str!("../references/xmage/cards/trading-post/source.java");
    const HAMMER_SOURCE: &str =
        include_str!("../references/xmage/cards/hammer-of-purphoros/source.java");

    fn extract_full(source: &str, name: &str, class: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, name, class)
    }

    fn goat() -> crate::ir::TokenDefinition {
        crate::ir::TokenDefinition {
            name: "Goat Token".into(),
            card_types: vec![CardType::Creature],
            subtypes: vec![crate::ir::Subtype::Named("Goat".into())],
            colors: vec![crate::ir::Color::White],
            power: 0,
            toughness: 1,
            keywords: vec![],
            abilities: vec![],
        }
    }

    #[test]
    fn trading_post_extracts_all_four_abilities_exactly() {
        let result = extract(TRADING_POST, "Trading Post");
        let controlled = |card_type| PermanentFilter {
            controller: ControllerPredicate::You,
            token: false,
            untapped: false,
            card_types: vec![card_type],
            excluded_subtypes: vec![],
            minimum_mana_value: None,
        };
        let costed = |extra: Cost| {
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::TapSource,
                extra,
            ])
        };
        let activated = |cost: Cost, targets: Vec<TargetSpec>, effect: Effect| Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost,
            targets,
            effects: vec![effect],
        };
        assert_eq!(
            result.card.abilities,
            vec![
                activated(
                    costed(Cost::Discard {
                        count: 1,
                        filter: card_filter(vec![], None),
                    }),
                    vec![],
                    Effect::ChangeLife {
                        player: AffectedPlayer::Controller,
                        amount: 4,
                    },
                ),
                activated(
                    costed(Cost::PayLife(1)),
                    vec![],
                    Effect::CreateToken {
                        token: goat(),
                        amount: 1,
                    },
                ),
                activated(
                    costed(Cost::SacrificeTarget {
                        filter: controlled(CardType::Creature),
                    }),
                    vec![TargetSpec {
                        zones: vec![Zone::Graveyard],
                        filter: card_filter(
                            vec![CardType::Artifact],
                            Some(ControllerPredicate::You)
                        ),
                        minimum: 1,
                        maximum: 1,
                    }],
                    Effect::ReturnFromGraveyardToHandTarget,
                ),
                activated(
                    costed(Cost::SacrificeTarget {
                        filter: controlled(CardType::Artifact),
                    }),
                    vec![],
                    Effect::DrawCards { amount: 1 },
                ),
            ]
        );
        for constructor in [
            "DiscardTargetCost",
            "TargetCardInHand",
            "TargetCardInGraveyard",
            "SacrificeTargetCost",
            "PayLifeCost",
            "GainLifeEffect",
            "CreateTokenEffect",
            "GoatToken",
            "ReturnFromGraveyardToHandTargetEffect",
            "DrawCardSourceControllerEffect",
        ] {
            assert!(
                result.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
        // The pinned bundle source extracts to the generated definition.
        let full = extract_full(TRADING_POST_SOURCE, "Trading Post", "TradingPost").unwrap();
        assert_eq!(&full.card, crate::generated::trading_post::definition());
    }

    #[test]
    fn other_trading_post_shapes_fail_closed() {
        let token = "new CreateTokenEffect(new GoatToken())";
        assert!(TRADING_POST.contains(token));
        let with = |from: &str, to: &str| {
            assert!(TRADING_POST.contains(from), "{from}");
            TRADING_POST.replace(from, to)
        };
        for (source, expected) in [
            // Wrong or unmapped token, token arguments, amount overloads.
            (
                with(token, "new CreateTokenEffect(new SoldierToken())"),
                "unmapped XMage token class SoldierToken",
            ),
            (
                with(token, "new CreateTokenEffect(new GoatToken(2))"),
                "unmapped GoatToken constructor arguments",
            ),
            (
                with(token, "new CreateTokenEffect(new GoatToken(), 2)"),
                "CreateTokenEffect",
            ),
            (
                with(token, "new CreateTokenEffect(new GoatToken(), 1, true)"),
                "CreateTokenEffect",
            ),
            (
                with(token, "new CreateTokenEffect(token)"),
                "unmapped argument expression token",
            ),
            // Wrong costs: the token ability without its tap or life cost is not the shape.
            (with("ability2.addCost(new TapSourceCost());\n", ""), ""),
            (with("ability2.addCost(new PayLifeCost(1));\n", ""), ""),
            (
                with(
                    "new DiscardTargetCost(new TargetCardInHand())",
                    "new DiscardTargetCost(new TargetCardInHand(2, StaticFilters.FILTER_CARD))",
                ),
                "TargetCardInHand",
            ),
            (
                with(
                    "StaticFilters.FILTER_CONTROLLED_PERMANENT_ARTIFACT_AN",
                    "StaticFilters.FILTER_CONTROLLED_UNTAPPED_ARTIFACT",
                ),
                "FILTER_CONTROLLED_UNTAPPED_ARTIFACT",
            ),
        ] {
            let error = extraction_error(&source);
            assert!(error.contains(expected), "{expected}: {error}");
        }
        // An extra (unmapped) ability fails the full extraction.
        let extra = TRADING_POST_SOURCE.replace(
            "this.addAbility(ability4);",
            "this.addAbility(ability4);\n        this.addAbility(new SimpleStaticAbility(new BoostControlledEffect(1, 1, Duration.WhileOnBattlefield)));",
        );
        assert_ne!(extra, TRADING_POST_SOURCE);
        let error = format!(
            "{:#}",
            extract_full(&extra, "Trading Post", "TradingPost").unwrap_err()
        );
        assert!(error.contains("SimpleStaticAbility"), "{error}");
    }

    #[test]
    fn hammer_of_purphoros_extracts_haste_grant_and_golem() {
        let extraction =
            extract_full(HAMMER_SOURCE, "Hammer of Purphoros", "HammerOfPurphoros").unwrap();
        let card = &extraction.card;
        assert_eq!(card, crate::generated::hammer_of_purphoros::definition());
        assert_eq!(card.card_types, [CardType::Enchantment, CardType::Artifact]);
        assert_eq!(card.supertypes, [crate::ir::Supertype::Legendary]);
        assert_eq!(
            card.mana_cost,
            [ManaSymbol::Generic(1), ManaSymbol::Red, ManaSymbol::Red]
        );
        assert_eq!(card.abilities.len(), 2);
        assert_eq!(card.abilities[0].kind, AbilityKind::Static);
        assert_eq!(
            card.abilities[0].effects,
            [Effect::GrantKeywordToCreatures {
                keyword: Keyword::Haste,
                controller: ControllerPredicate::You,
            }]
        );
        assert_eq!(
            card.abilities[1].cost,
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::Red]),
                Cost::TapSource,
                Cost::SacrificeTarget {
                    filter: PermanentFilter {
                        controller: ControllerPredicate::You,
                        token: false,
                        untapped: false,
                        card_types: vec![CardType::Land],
                        excluded_subtypes: vec![],
                        minimum_mana_value: None,
                    },
                },
            ])
        );
        assert_eq!(
            card.abilities[1].effects,
            [Effect::CreateToken {
                token: crate::ir::TokenDefinition {
                    name: "Golem Token".into(),
                    card_types: vec![
                        CardType::Enchantment,
                        CardType::Artifact,
                        CardType::Creature
                    ],
                    subtypes: vec![crate::ir::Subtype::Named("Golem".into())],
                    colors: vec![],
                    power: 3,
                    toughness: 3,
                    keywords: vec![],
                    abilities: vec![],
                },
                amount: 1,
            }]
        );
        for constructor in [
            "GainAbilityControlledEffect",
            "HasteAbility",
            "CreateTokenEffect",
            "HammerOfPurphorosGolemToken",
            "SacrificeTargetCost",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_hammer_shapes_fail_closed() {
        let grant = "new GainAbilityControlledEffect(HasteAbility.getInstance(), Duration.WhileOnBattlefield, StaticFilters.FILTER_PERMANENT_CREATURES)";
        let source = HAMMER_SOURCE;
        assert!(source.contains(grant));
        let with = |from: &str, to: &str| {
            assert!(source.contains(from), "{from}");
            source.replace(from, to)
        };
        let error = |source: &str| {
            format!(
                "{:#}",
                extract_full(source, "Hammer of Purphoros", "HammerOfPurphoros").unwrap_err()
            )
        };
        for (mutated, expected) in [
            // Static: wrong keyword, duration, filter, excludeSource overload.
            (
                with(grant, &grant.replace("HasteAbility", "VigilanceAbility")),
                "GainAbilityControlledEffect",
            ),
            (
                with(grant, &grant.replace("WhileOnBattlefield", "EndOfTurn")),
                "GainAbilityControlledEffect",
            ),
            (
                with(
                    grant,
                    &grant.replace(
                        "FILTER_PERMANENT_CREATURES",
                        "FILTER_PERMANENT_CREATURE_TOKENS",
                    ),
                ),
                "GainAbilityControlledEffect",
            ),
            (
                with(
                    grant,
                    &grant.replace(
                        "FILTER_PERMANENT_CREATURES)",
                        "FILTER_PERMANENT_CREATURES, true)",
                    ),
                ),
                "GainAbilityControlledEffect",
            ),
            // Token: wrong token class, token arguments, amount.
            (
                with("new HammerOfPurphorosGolemToken()", "new GolemToken()"),
                "unmapped XMage token class GolemToken",
            ),
            (
                with(
                    "new CreateTokenEffect(new HammerOfPurphorosGolemToken())",
                    "new CreateTokenEffect(new HammerOfPurphorosGolemToken(), 2)",
                ),
                "CreateTokenEffect",
            ),
            // Costs: wrong sacrifice filter, mana cost syntax.
            (
                with("StaticFilters.FILTER_LAND)", "StaticFilters.FILTER_LANDS)"),
                "FILTER_LANDS",
            ),
            (with("\"{2}{R}\"", "\"{X}{R}\""), "ManaCostsImpl"),
        ] {
            let message = error(&mutated);
            assert!(message.contains(expected), "{expected}: {message}");
        }
        // Without the tap cost the token ability is not the costed shape.
        assert!(
            extract_full(
                &with("ability.addCost(new TapSourceCost());", ""),
                "Hammer of Purphoros",
                "HammerOfPurphoros"
            )
            .is_err()
        );
    }

    #[test]
    fn hand_zone_activation_is_rejected_by_name() {
        let source = r#"
            public final class TrumpetingCarnosaur extends CardImpl {
                public TrumpetingCarnosaur(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{4}{R}{R}");
                    this.power = new MageInt(7);
                    this.toughness = new MageInt(6);
                    this.addAbility(TrampleAbility.getInstance());
                    Ability ability = new SimpleActivatedAbility(
                            Zone.HAND, new DamageTargetEffect(3, "It"),
                            new ManaCostsImpl<>("{2}{R}")
                    );
                    ability.addCost(new DiscardSourceCost());
                    ability.addTarget(new TargetCreatureOrPlaneswalker());
                    this.addAbility(ability);
                }
            }
        "#;
        let error = extraction_error(source);
        assert!(error.contains("Zone.HAND"), "{error}");

        // The battlefield form of the same ability still rejects the discard-this-card cost.
        let battlefield = source.replace("Zone.HAND, ", "");
        let error = extraction_error(&battlefield);
        assert!(error.contains("DiscardSourceCost"), "{error}");

        // With a mapped cost, the damage effect and creature-or-planeswalker target extract.
        let mapped = battlefield.replace("new DiscardSourceCost()", "new TapSourceCost()");
        let ability = &extract(&mapped, "Carnosaur Variant").card.abilities[1];
        assert_eq!(
            ability.effects,
            vec![Effect::DealDamageToTarget { amount: 3 }]
        );
        assert_eq!(
            ability.targets,
            vec![permanent_target(vec![
                CardType::Creature,
                CardType::Planeswalker
            ])]
        );
        assert_eq!(
            ability.cost,
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::Red]),
                Cost::TapSource
            ])
        );
    }

    #[test]
    fn discard_source_cost_is_rejected_by_name() {
        let changed = VOLTAIC_KEY.replace("new GenericManaCost(1)", "new DiscardSourceCost()");
        let error = extraction_error(&changed);
        assert!(error.contains("DiscardSourceCost"), "{error}");
    }

    #[test]
    fn locally_defined_custom_filters_are_rejected_by_name() {
        let moonsilver = r#"
            public final class MoonsilverKey extends CardImpl {
                private static final FilterCard filter
                        = new FilterCard("an artifact card with a mana ability or a basic land card");
                static {
                    filter.add(MoonsilverKeyPredicate.instance);
                }
                public MoonsilverKey(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{2}");
                    Ability ability = new SimpleActivatedAbility(new SearchLibraryPutInHandEffect(
                            new TargetCardInLibrary(filter), true
                    ), new GenericManaCost(1));
                    ability.addCost(new TapSourceCost());
                    ability.addCost(new SacrificeSourceCost());
                    this.addAbility(ability);
                }
            }
        "#;
        let error = extraction_error(moonsilver);
        assert!(error.contains("filter filter"), "{error}");
        assert!(error.contains("locally defined"), "{error}");

        // A Ring of Three Wishes-style any-card search with a wish-counter cost extracts.
        let any_card = moonsilver
            .replace(
                "new TargetCardInLibrary(filter), true",
                "new TargetCardInLibrary(), false, true",
            )
            .replace(
                "new SacrificeSourceCost()",
                "new RemoveCountersSourceCost(CounterType.WISH.createInstance())",
            );
        let ability = &extract(&any_card, "Wish Key").card.abilities[0];
        assert_eq!(
            ability.effects,
            vec![Effect::SearchLibraryPutInHand {
                filter: SearchLibraryFilter {
                    card_types: vec![],
                    subtypes_any: vec![],
                    basic: None,
                },
                reveal: false,
            }]
        );
        assert_eq!(
            ability.cost,
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1)]),
                Cost::TapSource,
                Cost::RemoveCounters {
                    counter: CounterType::Wish,
                    amount: 1
                },
            ])
        );
        let other_counter = any_card.replace("CounterType.WISH", "CounterType.CHARGE");
        assert!(extraction_error(&other_counter).contains("RemoveCountersSourceCost"));
    }

    #[test]
    fn ring_of_three_wishes_extracts_entry_counters_before_activated_search() {
        let source = r#"
            public final class RingOfThreeWishes extends CardImpl {
                public RingOfThreeWishes(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{5}");
                    this.addAbility(new EntersBattlefieldWithCountersAbility(CounterType.WISH.createInstance(3)));
                    Ability ability = new SimpleActivatedAbility(new SearchLibraryPutInHandEffect(new TargetCardInLibrary(), false, true), new ManaCostsImpl<>("{5}"));
                    ability.addCost(new TapSourceCost());
                    ability.addCost(new RemoveCountersSourceCost(CounterType.WISH.createInstance()));
                    this.addAbility(ability);
                }
            }
        "#;
        let result = extract(source, "Ring of Three Wishes");
        assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
        // Source order: the entry replacement, then the activated search.
        assert_eq!(
            result.card.abilities[0],
            Ability {
                kind: AbilityKind::Replacement,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::SelfEntry {
                    replacement: EntryReplacement::WithCounters {
                        counter: CounterType::Wish,
                        amount: 3,
                    },
                }],
            }
        );
        let activated = &result.card.abilities[1];
        assert_eq!(activated.kind, AbilityKind::Activated);
        assert_eq!(
            activated.cost,
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(5)]),
                Cost::TapSource,
                Cost::RemoveCounters {
                    counter: CounterType::Wish,
                    amount: 1
                },
            ])
        );
        // `textThatCard` (the third argument) only changes rules text; reveal is false and
        // XMage always shuffles after this search.
        assert_eq!(
            activated.effects,
            vec![Effect::SearchLibraryPutInHand {
                filter: SearchLibraryFilter {
                    card_types: vec![],
                    subtypes_any: vec![],
                    basic: None,
                },
                reveal: false,
            }]
        );
        assert_eq!(result.card.abilities.len(), 2);
        for constructor in [
            "EntersBattlefieldWithCountersAbility",
            "SimpleActivatedAbility",
            "SearchLibraryPutInHandEffect",
            "TargetCardInLibrary",
            "ManaCostsImpl",
            "TapSourceCost",
            "RemoveCountersSourceCost",
        ] {
            assert!(
                result.mapped_constructors.contains(constructor),
                "{constructor}: {:?}",
                result.mapped_constructors
            );
        }

        // `createInstance()` is one counter.
        let one = extract(
            &source.replace("WISH.createInstance(3)", "WISH.createInstance()"),
            "Ring of One Wish",
        );
        assert_eq!(
            one.card.abilities[0].effects,
            vec![Effect::SelfEntry {
                replacement: EntryReplacement::WithCounters {
                    counter: CounterType::Wish,
                    amount: 1,
                },
            }]
        );
        // Unmapped counter kinds, zero counters, the noun overload, and computed amounts
        // fail closed.
        for (from, to, message) in [
            (
                "WISH.createInstance(3)",
                "CHARGE.createInstance(3)",
                "CounterType.CHARGE",
            ),
            (
                "WISH.createInstance(3)",
                "P1P1.createInstance(3)",
                "CounterType.P1P1",
            ),
            (
                "WISH.createInstance(3)",
                "WISH.createInstance(0)",
                "zero counters",
            ),
            (
                "WISH.createInstance(3))",
                "WISH.createInstance(3), \"them\")",
                "EntersBattlefieldWithCountersAbility arguments",
            ),
            (
                "WISH.createInstance(3)",
                "WISH.createInstance(xValue)",
                "EntersBattlefieldWithCountersAbility arguments",
            ),
        ] {
            let error = extraction_error(&source.replace(from, to));
            assert!(error.contains(message), "{to}: {error}");
        }
    }

    #[test]
    fn nevinyrrals_disk_extracts_tapped_entry_and_destroy_all() {
        let source = r#"
            package mage.cards.n;
            import mage.filter.FilterPermanent;
            import mage.filter.predicate.Predicates;
            public final class NevinyrralsDisk extends CardImpl {
                private static final FilterPermanent filter = new FilterPermanent("artifacts, creatures, and enchantments");
                static {
                    filter.add(Predicates.or(
                            CardType.ARTIFACT.getPredicate(),
                            CardType.CREATURE.getPredicate(),
                            CardType.ENCHANTMENT.getPredicate()));
                }
                public NevinyrralsDisk(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId,setInfo,new CardType[]{CardType.ARTIFACT},"{4}");
                    this.addAbility(new EntersBattlefieldTappedAbility());
                    Ability ability = new SimpleActivatedAbility(new DestroyAllEffect(filter, false), new ManaCostsImpl<>("{1}"));
                    ability.addCost(new TapSourceCost());
                    this.addAbility(ability);
                }
            }
        "#;
        let result = extract(source, "Nevinyrral's Disk");
        assert_eq!(
            result.card.abilities,
            vec![
                Ability {
                    kind: AbilityKind::Replacement,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::SelfEntry {
                        replacement: EntryReplacement::AlwaysTapped
                    }],
                },
                Ability {
                    kind: AbilityKind::Activated,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(1)]),
                        Cost::TapSource
                    ]),
                    targets: vec![],
                    effects: vec![Effect::DestroyAll {
                        filter: PermanentFilter {
                            controller: ControllerPredicate::Any,
                            token: false,
                            untapped: false,
                            card_types: vec![
                                CardType::Artifact,
                                CardType::Creature,
                                CardType::Enchantment
                            ],
                            excluded_subtypes: vec![],
                            minimum_mana_value: None,
                        },
                        no_regen: false,
                    }],
                },
            ]
        );
        assert!(result.diagnostics.is_empty());
        for constructor in [
            "EntersBattlefieldTappedAbility",
            "DestroyAllEffect",
            "FilterPermanent",
            "ManaCostsImpl",
        ] {
            assert!(
                result.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
        // Any extra filter predicate or a non-card-type predicate makes the filter unmappable.
        for (from, to) in [
            (
                "CardType.ENCHANTMENT.getPredicate()));",
                "CardType.ENCHANTMENT.getPredicate())); filter.add(TokenPredicate.FALSE);",
            ),
            (
                "CardType.ENCHANTMENT.getPredicate()",
                "ColorlessPredicate.instance",
            ),
            ("new FilterPermanent(", "new FilterCard("),
        ] {
            let error = extraction_error(&source.replace(from, to));
            assert!(
                error.contains("locally defined filter filter"),
                "{to}: {error}"
            );
        }
        let error = extraction_error(&source.replace(
            "new EntersBattlefieldTappedAbility()",
            "new EntersBattlefieldTappedAbility(true)",
        ));
        assert!(error.contains("EntersBattlefieldTappedAbility"), "{error}");
    }

    #[test]
    fn simple_activated_ability_with_unmapped_effect_fails_by_name() {
        let source = r#"
            public final class CommandBeacon extends CardImpl {
                public CommandBeacon(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    this.addAbility(new ColorlessManaAbility());
                    Ability ability = new SimpleActivatedAbility(new CommandBeaconEffect(), new TapSourceCost());
                    ability.addCost(new SacrificeSourceCost());
                    this.addAbility(ability);
                }
            }
        "#;
        let error = extraction_error(source);
        assert!(error.contains("CommandBeaconEffect"), "{error}");
    }

    #[test]
    fn mana_abilities_keep_their_cost_vocabulary() {
        let source = r#"
            public final class TestLand extends CardImpl {
                public TestLand(UUID ownerId, CardSetInfo setInfo) {
                    super(ownerId, setInfo, new CardType[]{CardType.LAND}, "");
                    Ability ability = new RedManaAbility();
                    ability.addCost(new GenericManaCost(1));
                    this.addAbility(ability);
                }
            }
        "#;
        let error = extraction_error(source);
        assert!(error.contains("on a mana ability"), "{error}");
        let unmapped_mana = source.replace(
            "new RedManaAbility()",
            "new AnyColorLandsProduceManaAbility(TargetController.YOU, false)",
        );
        let error = extraction_error(&unmapped_mana);
        assert!(
            error.contains(
                "unmapped XMage mana ability constructor AnyColorLandsProduceManaAbility"
            ),
            "{error}"
        );
    }

    #[test]
    fn activated_effect_shapes_reject_unmapped_arguments() {
        for (constructor, arguments) in [
            ("DrawCardSourceControllerEffect", "1, true"),
            ("GainLifeEffect", "x"),
            ("ReturnFromGraveyardToHandTargetEffect", "true"),
            ("DestroyAllEffect", "filter, maybe"),
            ("DamageTargetEffect", "3, sourceName"),
            (
                "GainAbilityTargetEffect",
                "HasteAbility.getInstance(), Duration.WhileOnBattlefield",
            ),
            (
                "GainAbilityTargetEffect",
                "FirstStrikeAbility.getInstance(), Duration.EndOfTurn",
            ),
            ("SearchLibraryPutInHandEffect", "new TargetCardInLibrary()"),
            (
                "SearchLibraryPutInHandEffect",
                "new TargetCardInHand(), true",
            ),
        ] {
            let error = parse_activated_effect(constructor, arguments, "", &mut BTreeSet::new())
                .unwrap_err()
                .to_string();
            assert!(
                error.contains(constructor) || error.contains("TargetCardInHand"),
                "{constructor}({arguments}): {error}"
            );
        }
        assert_eq!(
            parse_activated_effect(
                "GainAbilityTargetEffect",
                "HasteAbility.getInstance(), Duration.EndOfTurn",
                "",
                &mut BTreeSet::new()
            )
            .unwrap(),
            Effect::GainAbilityTarget {
                keyword: Keyword::Haste,
                duration: Duration::EndOfTurn
            }
        );
    }

    const GHALTA_SOURCE: &str =
        include_str!("../references/xmage/cards/ghalta-stampede-tyrant/source.java");
    const GHALTA_STATEMENT: &str =
        "this.addAbility(new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect()));";

    fn extract_ghalta(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Ghalta, Stampede Tyrant", "GhaltaStampedeTyrant")
    }

    #[test]
    fn ghalta_extracts_trample_and_any_number_etb_put_from_hand() {
        let extraction = extract_ghalta(GHALTA_SOURCE).unwrap();
        assert_eq!(
            &extraction.card,
            crate::generated::ghalta_stampede_tyrant::definition()
        );
        let card = &extraction.card;
        assert_eq!(card.power, 12);
        assert_eq!(card.toughness, 12);
        assert_eq!(card.supertypes, [Supertype::Legendary]);
        assert_eq!(
            card.abilities[0].effects,
            [Effect::StaticSourceKeyword {
                keyword: Keyword::Trample
            }]
        );
        let etb = &card.abilities[1];
        assert_eq!(etb.kind, AbilityKind::Triggered);
        assert_eq!(
            etb.trigger,
            Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::EntersBattlefield,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            })
        );
        assert_eq!(etb.cost, Cost::None);
        assert!(etb.targets.is_empty() && etb.activation_condition.is_none());
        assert_eq!(
            etb.effects,
            [Effect::PutFromHandOntoBattlefield {
                filter: SearchLibraryFilter {
                    card_types: vec![CardType::Creature],
                    subtypes_any: vec![],
                    basic: None,
                },
                optional: true,
                tapped: false,
                maximum: None,
            }]
        );
        for constructor in [
            "EntersBattlefieldTriggeredAbility",
            "GhaltaStampedeTyrantEffect",
            "TargetCardInHand",
            "CardsImpl",
            "TrampleAbility",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_etb_trigger_statements_fail_closed() {
        assert!(GHALTA_SOURCE.contains(GHALTA_STATEMENT));
        let statement = |replacement: &str| GHALTA_SOURCE.replace(GHALTA_STATEMENT, replacement);
        for (changed, expected) in [
            // Optional-flag overloads, true or false, and other overloads.
            (
                statement(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect(), true));",
                ),
                "overload",
            ),
            (
                statement(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect(), false));",
                ),
                "overload",
            ),
            (
                statement(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect(), false, true));",
                ),
                "overload",
            ),
            // Intervening-if and other modifiers.
            (
                statement(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect()).withInterveningIf(SourceTappedCondition.UNTAPPED));",
                ),
                "modifier",
            ),
            (
                statement(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect()).setTriggerPhrase(\"When\"));",
                ),
                "modifier",
            ),
            // Other effects.
            (
                statement(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(0)));",
                ),
                "effect",
            ),
            (
                statement(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect(1)));",
                ),
                "effect",
            ),
            // Variable assignment form.
            (
                statement(
                    "Ability ability = new EntersBattlefieldTriggeredAbility(new GhaltaStampedeTyrantEffect()); this.addAbility(ability);",
                ),
                "statement",
            ),
        ] {
            let error = extract_ghalta(&changed).unwrap_err().to_string();
            assert!(
                error.contains("EntersBattlefieldTriggeredAbility") && error.contains(expected),
                "{expected}: {error}"
            );
        }
    }

    #[test]
    fn mutated_ghalta_local_effect_fails_closed() {
        let mutated = [
            // Wrong filter.
            (
                "StaticFilters.FILTER_CARD_CREATURES",
                "StaticFilters.FILTER_CARD_ARTIFACTS",
            ),
            (
                "StaticFilters.FILTER_CARD_CREATURES",
                "StaticFilters.FILTER_CARD_CREATURE_A",
            ),
            // A nonzero minimum, or a bounded maximum.
            (
                "TargetCardInHand(0, Integer.MAX_VALUE",
                "TargetCardInHand(1, Integer.MAX_VALUE",
            ),
            (
                "TargetCardInHand(0, Integer.MAX_VALUE",
                "TargetCardInHand(0, 1",
            ),
            // Tapped destination, another zone, another player.
            (
                "Zone.BATTLEFIELD, source, game);",
                "Zone.BATTLEFIELD, source, game, true, false, false, null);",
            ),
            ("Zone.BATTLEFIELD", "Zone.GRAVEYARD"),
            (
                "game.getPlayer(source.getControllerId())",
                "game.getPlayer(game.getActivePlayerId())",
            ),
            // A different choice outcome or static text.
            ("super(Outcome.PutCreatureInPlay)", "super(Outcome.Benefit)"),
            ("any number of creature cards", "a creature card"),
        ];
        for (from, to) in mutated {
            assert!(GHALTA_SOURCE.contains(from), "{from}");
            let error = extract_ghalta(&GHALTA_SOURCE.replace(from, to))
                .unwrap_err()
                .to_string();
            assert!(
                error.contains("unmapped semantics in local class GhaltaStampedeTyrantEffect"),
                "{to}: {error}"
            );
        }
        // Missing or duplicated local class.
        let renamed = GHALTA_SOURCE.replace(
            "class GhaltaStampedeTyrantEffect extends",
            "class OtherEffect extends",
        );
        let duplicated = format!(
            "{GHALTA_SOURCE}\n{}",
            &GHALTA_SOURCE[GHALTA_SOURCE
                .find("class GhaltaStampedeTyrantEffect")
                .unwrap()..]
        );
        for changed in [renamed, duplicated] {
            let error = extract_ghalta(&changed).unwrap_err().to_string();
            assert!(
                error.contains("local class GhaltaStampedeTyrantEffect"),
                "{error}"
            );
        }
    }

    const FAIR_SOURCE: &str = include_str!("../references/xmage/cards/inventors-fair/source.java");

    fn extract_fair(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Inventors' Fair", "InventorsFair")
    }

    #[test]
    fn inventors_fair_extracts_metalcraft_trigger_mana_and_tutor() {
        let extraction = extract_fair(FAIR_SOURCE).unwrap();
        assert_eq!(
            &extraction.card,
            crate::generated::inventors_fair::definition()
        );
        let card = &extraction.card;
        assert_eq!(card.card_types, [CardType::Land]);
        assert_eq!(card.supertypes, [crate::ir::Supertype::Legendary]);
        assert_eq!(
            card.abilities[0].trigger.as_ref().unwrap().condition,
            Some(Condition::ControlsArtifactsAtLeast(3))
        );
        assert_eq!(
            card.abilities[2].activation_condition,
            Some(Condition::ControlsArtifactsAtLeast(3))
        );
        for constructor in [
            "BeginningOfUpkeepTriggeredAbility",
            "GainLifeEffect",
            "MetalcraftCondition",
            "MetalcraftHint",
            "ColorlessManaAbility",
            "ActivateIfConditionActivatedAbility",
            "SearchLibraryPutInHandEffect",
            "TargetCardInLibrary",
            "GenericManaCost",
            "TapSourceCost",
            "SacrificeSourceCost",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_inventors_fair_shapes_fail_closed() {
        let with = |from: &str, to: &str| {
            assert!(FAIR_SOURCE.contains(from), "{from}");
            FAIR_SOURCE.replace(from, to)
        };
        let cases = [
            // Trigger: other effect amount, other condition, missing intervening-if.
            with("new GainLifeEffect(1)", "new GainLifeEffect(2)"),
            with(
                ".withInterveningIf(MetalcraftCondition.instance));",
                ".withInterveningIf(FerociousCondition.instance));",
            ),
            with(
                "this.addAbility(new BeginningOfUpkeepTriggeredAbility(new GainLifeEffect(1))\n                .withInterveningIf(MetalcraftCondition.instance));",
                "this.addAbility(new BeginningOfUpkeepTriggeredAbility(new GainLifeEffect(1)));",
            ),
            // Tutor: other filter, no reveal, other cost, missing or extra cost, no hint.
            with(
                "StaticFilters.FILTER_CARD_ARTIFACT",
                "StaticFilters.FILTER_CARD_CREATURE",
            ),
            with(
                "StaticFilters.FILTER_CARD_ARTIFACT), true",
                "StaticFilters.FILTER_CARD_ARTIFACT), false",
            ),
            with("new GenericManaCost(4)", "new ManaCostsImpl<>(\"{G}\")"),
            with("        ability.addCost(new SacrificeSourceCost());\n", ""),
            with(
                "        ability.addCost(new TapSourceCost());\n",
                "        ability.addCost(new TapSourceCost());\n        ability.addCost(new TapSourceCost());\n",
            ),
            with(
                "this.addAbility(ability.addHint(MetalcraftHint.instance));",
                "this.addAbility(ability);",
            ),
            with(
                "), new GenericManaCost(4), MetalcraftCondition.instance);",
                "), new GenericManaCost(4), FerociousCondition.instance);",
            ),
            // Not a legendary land.
            with("        this.supertype.add(SuperType.LEGENDARY);\n", ""),
        ];
        for (index, source) in cases.iter().enumerate() {
            assert_ne!(
                source, FAIR_SOURCE,
                "case {index} did not change the source"
            );
            assert!(
                extract_fair(source).is_err(),
                "case {index} must fail closed: {:?}",
                extract_fair(source).map(|extraction| extraction.card)
            );
        }
    }

    const GARRUK_SOURCE: &str =
        include_str!("../references/xmage/cards/garruks-uprising/source.java");
    const GARRUK_ETB: &str = "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(1))
                .withInterveningIf(FerociousCondition.instance)
                .addHint(FerociousHint.instance));";
    const GARRUK_GRANT: &str =
        "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(
                TrampleAbility.getInstance(), Duration.WhileOnBattlefield,
                StaticFilters.FILTER_PERMANENT_CREATURES
        )));";
    const GARRUK_ETB_ALL: &str = "this.addAbility(new EntersBattlefieldAllTriggeredAbility(
                Zone.BATTLEFIELD, new DrawCardSourceControllerEffect(1), filter, false
        ));";

    fn extract_garruk(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Garruk's Uprising", "GarruksUprising")
    }

    #[test]
    fn garruks_uprising_extracts_all_three_abilities() {
        let extraction = extract_garruk(GARRUK_SOURCE).unwrap();
        assert_eq!(
            &extraction.card,
            crate::generated::garruks_uprising::definition()
        );
        let card = &extraction.card;
        assert_eq!(card.card_types, [CardType::Enchantment]);
        assert_eq!(
            card.abilities[0].trigger,
            Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::EntersBattlefield,
                condition: Some(Condition::ControlsCreatureWithPowerAtLeast(4)),
                scope: crate::ir::TriggerScope::Controller,
            })
        );
        assert_eq!(card.abilities[0].effects, [Effect::DrawCards { amount: 1 }]);
        assert_eq!(card.abilities[1].kind, AbilityKind::Static);
        assert_eq!(
            card.abilities[1].effects,
            [Effect::GrantKeywordToCreatures {
                keyword: Keyword::Trample,
                controller: ControllerPredicate::You,
            }]
        );
        assert_eq!(
            card.abilities[2].trigger,
            Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::ControlledCreatureEnters { minimum_power: 4 },
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            })
        );
        assert_eq!(card.abilities[2].effects, [Effect::DrawCards { amount: 1 }]);
        for ability in &card.abilities {
            assert_eq!(ability.cost, Cost::None);
            assert!(ability.targets.is_empty() && ability.activation_condition.is_none());
        }
        for constructor in [
            "EntersBattlefieldTriggeredAbility",
            "EntersBattlefieldAllTriggeredAbility",
            "DrawCardSourceControllerEffect",
            "FerociousCondition",
            "FerociousHint",
            "SimpleStaticAbility",
            "GainAbilityControlledEffect",
            "TrampleAbility",
            "FilterControlledCreaturePermanent",
            "PowerPredicate",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_garruk_shapes_fail_closed() {
        for statement in [GARRUK_ETB, GARRUK_GRANT, GARRUK_ETB_ALL] {
            assert!(GARRUK_SOURCE.contains(statement), "{statement}");
        }
        let with = |from: &str, to: &str| GARRUK_SOURCE.replace(from, to);
        let etb = |to: &str| with(GARRUK_ETB, to);
        let grant = |to: &str| with(GARRUK_GRANT, to);
        let all = |to: &str| with(GARRUK_ETB_ALL, to);
        let cases = [
            // Ferocious ETB: hint missing, extra, reordered; other conditions and amounts.
            (
                etb(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(1)).withInterveningIf(FerociousCondition.instance));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                etb(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(1)).withInterveningIf(FerociousCondition.instance).addHint(FerociousHint.instance).addHint(FerociousHint.instance));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                etb(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(1)).addHint(FerociousHint.instance).withInterveningIf(FerociousCondition.instance));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                etb(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(1)).withInterveningIf(MetalcraftCondition.instance).addHint(FerociousHint.instance));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                etb(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(2)).withInterveningIf(FerociousCondition.instance).addHint(FerociousHint.instance));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                etb(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(1), true).withInterveningIf(FerociousCondition.instance).addHint(FerociousHint.instance));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                etb(
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(1)).setTriggerPhrase(\"When\"));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            // Keyword grant: keyword, duration, filter, excludeSource overload, enclosing ability.
            (
                grant(
                    "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(FlyingAbility.getInstance(), Duration.WhileOnBattlefield, StaticFilters.FILTER_PERMANENT_CREATURES)));",
                ),
                "GainAbilityControlledEffect",
            ),
            (
                grant(
                    "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(TrampleAbility.getInstance(), Duration.EndOfTurn, StaticFilters.FILTER_PERMANENT_CREATURES)));",
                ),
                "GainAbilityControlledEffect",
            ),
            (
                grant(
                    "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(TrampleAbility.getInstance(), Duration.WhileOnBattlefield, StaticFilters.FILTER_PERMANENT_CREATURE_TOKENS)));",
                ),
                "GainAbilityControlledEffect",
            ),
            (
                grant(
                    "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(TrampleAbility.getInstance(), Duration.WhileOnBattlefield, StaticFilters.FILTER_PERMANENT_CREATURES, true)));",
                ),
                "GainAbilityControlledEffect",
            ),
            (
                grant(
                    "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(TrampleAbility.getInstance(), Duration.WhileOnBattlefield)));",
                ),
                "GainAbilityControlledEffect",
            ),
            (
                grant(
                    "this.addAbility(new SimpleStaticAbility(Zone.BATTLEFIELD, new GainAbilityControlledEffect(TrampleAbility.getInstance(), Duration.WhileOnBattlefield, StaticFilters.FILTER_PERMANENT_CREATURES)));",
                ),
                "GainAbilityControlledEffect",
            ),
            (
                grant(
                    "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(TrampleAbility.getInstance(), Duration.WhileOnBattlefield, StaticFilters.FILTER_PERMANENT_CREATURES)).setRuleAtTheTop(true));",
                ),
                "GainAbilityControlledEffect",
            ),
            // ETB-all: zone, optional, effect, amount, filter, overloads, modifiers.
            (
                all(
                    "this.addAbility(new EntersBattlefieldAllTriggeredAbility(Zone.GRAVEYARD, new DrawCardSourceControllerEffect(1), filter, false));",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            (
                all(
                    "this.addAbility(new EntersBattlefieldAllTriggeredAbility(Zone.BATTLEFIELD, new DrawCardSourceControllerEffect(1), filter, true));",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            (
                all(
                    "this.addAbility(new EntersBattlefieldAllTriggeredAbility(Zone.BATTLEFIELD, new DrawCardSourceControllerEffect(2), filter, false));",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            (
                all(
                    "this.addAbility(new EntersBattlefieldAllTriggeredAbility(Zone.BATTLEFIELD, new GainLifeEffect(1), filter, false));",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            (
                all(
                    "this.addAbility(new EntersBattlefieldAllTriggeredAbility(Zone.BATTLEFIELD, new DrawCardSourceControllerEffect(1), StaticFilters.FILTER_PERMANENT_CREATURE, false));",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            (
                all(
                    "this.addAbility(new EntersBattlefieldAllTriggeredAbility(new DrawCardSourceControllerEffect(1), filter));",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            (
                all(
                    "this.addAbility(new EntersBattlefieldAllTriggeredAbility(Zone.BATTLEFIELD, new DrawCardSourceControllerEffect(1), filter, false).withInterveningIf(FerociousCondition.instance));",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            (
                all(
                    "Ability ability = new EntersBattlefieldAllTriggeredAbility(Zone.BATTLEFIELD, new DrawCardSourceControllerEffect(1), filter, false); this.addAbility(ability);",
                ),
                "EntersBattlefieldAllTriggeredAbility",
            ),
            // Filter field: comparison and threshold variants, filter class, extra predicate.
            (
                with(
                    "new PowerPredicate(ComparisonType.MORE_THAN, 3)",
                    "new PowerPredicate(ComparisonType.OR_GREATER, 4)",
                ),
                "filter",
            ),
            (
                with(
                    "new PowerPredicate(ComparisonType.MORE_THAN, 3)",
                    "new PowerPredicate(ComparisonType.MORE_THAN, 2)",
                ),
                "filter",
            ),
            (
                with(
                    "new PowerPredicate(ComparisonType.MORE_THAN, 3)",
                    "new PowerPredicate(ComparisonType.FEWER_THAN, 3)",
                ),
                "filter",
            ),
            (
                with(
                    "new FilterControlledCreaturePermanent(",
                    "new FilterCreaturePermanent(",
                ),
                "filter",
            ),
            (
                with(
                    "filter.add(new PowerPredicate(ComparisonType.MORE_THAN, 3));",
                    "filter.add(new PowerPredicate(ComparisonType.MORE_THAN, 3));\n        filter.add(TokenPredicate.FALSE);",
                ),
                "filter",
            ),
        ];
        for (changed, expected) in cases {
            let error = extract_garruk(&changed).unwrap_err().to_string();
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    const AKROMA_SOURCE: &str =
        include_str!("../references/xmage/cards/akromas-memorial/source.java");
    const STASH_SOURCE: &str =
        include_str!("../references/xmage/cards/bootleggers-stash/source.java");

    #[test]
    fn akromas_memorial_extracts_one_keyword_set_grant() {
        let extraction =
            crate::xmage::extract_card(AKROMA_SOURCE, "Akroma's Memorial", "AkromasMemorial")
                .unwrap();
        assert_eq!(
            &extraction.card,
            crate::generated::akromas_memorial::definition()
        );
        let [ability] = extraction.card.abilities.as_slice() else {
            panic!("one ability");
        };
        assert_eq!(ability.kind, AbilityKind::Static);
        let keywords: Vec<Keyword> = ability
            .effects
            .iter()
            .map(|effect| match effect {
                Effect::GrantKeywordToCreatures {
                    keyword,
                    controller: ControllerPredicate::You,
                } => *keyword,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            keywords,
            [
                Keyword::Flying,
                Keyword::FirstStrike,
                Keyword::Vigilance,
                Keyword::Trample,
                Keyword::Haste,
                Keyword::ProtectionFrom(crate::ir::Color::Black),
                Keyword::ProtectionFrom(crate::ir::Color::Red),
            ]
        );
        for constructor in [
            "CompoundAbility",
            "SimpleStaticAbility",
            "GainAbilityControlledEffect",
            "FilterControlledCreaturePermanent",
            "FlyingAbility",
            "FirstStrikeAbility",
            "VigilanceAbility",
            "TrampleAbility",
            "HasteAbility",
            "ProtectionAbility",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_akroma_shapes_fail_closed() {
        let with = |from: &str, to: &str| {
            assert!(AKROMA_SOURCE.contains(from), "{from}");
            AKROMA_SOURCE.replace(from, to)
        };
        let cases = [
            (
                with(
                    "VigilanceAbility.getInstance()",
                    "ReachAbility.getInstance()",
                ),
                "element",
            ),
            (with("ObjectColor.RED", "ObjectColor.COLORLESS"), "color"),
            (
                with("ProtectionAbility.from(", "ProtectionAbility.fromAll("),
                "element",
            ),
            (
                with("HasteAbility.getInstance()", "FlyingAbility.getInstance()"),
                "duplicate",
            ),
            (
                with("Duration.WhileOnBattlefield", "Duration.EndOfTurn"),
                "duration",
            ),
            (
                with(
                    "new FilterControlledCreaturePermanent(\"Creatures\")",
                    "StaticFilters.FILTER_PERMANENT_CREATURE_TOKENS",
                ),
                "filter",
            ),
            (
                with(
                    "Duration.WhileOnBattlefield, new FilterControlledCreaturePermanent(\"Creatures\"))",
                    "Duration.WhileOnBattlefield, new FilterControlledCreaturePermanent(\"Creatures\"), true)",
                ),
                "overload",
            ),
            (
                with(
                    "GainAbilityControlledEffect(compoundAbilities,",
                    "GainAbilityControlledEffect(otherAbilities,",
                ),
                "unmapped GainAbilityControlledEffect ability otherAbilities",
            ),
            (
                with(
                    "CompoundAbility compoundAbilities = new CompoundAbility(",
                    "CompoundAbility compoundAbilities = new CompoundAbility(\"rules\", ",
                ),
                "element",
            ),
            (
                with(
                    "this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(compoundAbilities,",
                    "compoundAbilities.add(HasteAbility.getInstance());\n        this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(compoundAbilities,",
                ),
                "CompoundAbility variable",
            ),
        ];
        for (changed, expected) in cases {
            let error =
                crate::xmage::extract_card(&changed, "Akroma's Memorial", "AkromasMemorial")
                    .unwrap_err()
                    .to_string();
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    #[test]
    fn bootleggers_stash_extracts_the_land_treasure_grant() {
        let extraction =
            crate::xmage::extract_card(STASH_SOURCE, "Bootleggers' Stash", "BootleggersStash")
                .unwrap();
        assert_eq!(
            &extraction.card,
            crate::generated::bootleggers_stash::definition()
        );
        assert_eq!(
            extraction.card.abilities[0].effects,
            [Effect::GrantAbilityToControlledLands {
                ability: Box::new(crate::ir::land_treasure_ability()),
            }]
        );
        for constructor in [
            "SimpleStaticAbility",
            "GainAbilityControlledEffect",
            "SimpleActivatedAbility",
            "CreateTokenEffect",
            "TreasureToken",
            "TapSourceCost",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_bootleggers_shapes_fail_closed() {
        let with = |from: &str, to: &str| {
            assert!(STASH_SOURCE.contains(from), "{from}");
            STASH_SOURCE.replace(from, to)
        };
        let cases = [
            (
                with("new TreasureToken()", "new GoatToken()"),
                "granted activated ability",
            ),
            (
                with("new TapSourceCost()", "new GenericManaCost(1)"),
                "granted activated ability",
            ),
            (
                with(
                    "new CreateTokenEffect(new TreasureToken())",
                    "new CreateTokenEffect(new TreasureToken(), 2)",
                ),
                "granted activated ability",
            ),
            (
                with(
                    "StaticFilters.FILTER_LANDS",
                    "StaticFilters.FILTER_PERMANENT_ARTIFACTS",
                ),
                "filter",
            ),
            (
                with(
                    "StaticFilters.FILTER_LANDS",
                    "StaticFilters.FILTER_LANDS_NONBASIC",
                ),
                "filter",
            ),
            (
                with("Duration.WhileOnBattlefield", "Duration.EndOfTurn"),
                "duration",
            ),
            (
                with(
                    "StaticFilters.FILTER_LANDS\n",
                    "StaticFilters.FILTER_LANDS, true\n",
                ),
                "overload",
            ),
        ];
        for (changed, expected) in cases {
            let error =
                crate::xmage::extract_card(&changed, "Bootleggers' Stash", "BootleggersStash")
                    .unwrap_err()
                    .to_string();
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    const JEWEL_SOURCE: &str = include_str!("../references/xmage/cards/coveted-jewel/source.java");
    const JEWEL_ETB: &str = "this.addAbility(new EntersBattlefieldTriggeredAbility(
                new DrawCardSourceControllerEffect(3)
        ));";
    const JEWEL_TRIGGER: &str = "this.addAbility(new CovetedJewelTriggeredAbility());";
    const STONE_SOURCE: &str =
        include_str!("../references/xmage/cards/the-mightstone-and-weakstone/source.java");
    const STONE_ETB: &str = "Ability ability = new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(2));";
    const STONE_MODE: &str = "ability.addMode(new Mode(new BoostTargetEffect(-5, -5)).addTarget(new TargetCreaturePermanent()));";
    const STONE_ADD: &str = "this.addAbility(ability);";
    const STONE_MANA: &str =
        "this.addAbility(new ConditionalColorlessManaAbility(2, PowerstoneToken.makeBuilder()));";
    const STONE_MELDS_WITH: &str = "this.meldsWithClazz = mage.cards.u.UrzaLordProtector.class;";
    const STONE_MELDS_TO: &str = "this.meldsToClazz = mage.cards.u.UrzaPlaneswalker.class;";
    const STONE_INFO: &str = "this.addAbility(new SimpleStaticAbility(
                Zone.ALL, new InfoEffect(\"<i>(Melds with Urza, Lord Protector.)</i>\")
        ));";

    fn extract_jewel(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Coveted Jewel", "CovetedJewel")
    }

    fn extract_stone(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(
            source,
            "The Mightstone and Weakstone",
            "TheMightstoneAndWeakstone",
        )
    }

    #[test]
    fn coveted_jewel_extracts_etb_draw_mana_and_attack_steal() {
        let extraction = extract_jewel(JEWEL_SOURCE).unwrap();
        assert_eq!(
            &extraction.card,
            crate::generated::coveted_jewel::definition()
        );
        let card = &extraction.card;
        assert_eq!(card.abilities[0].effects, [Effect::DrawCards { amount: 3 }]);
        assert_eq!(
            card.abilities[0].trigger,
            Some(crate::ir::Trigger {
                event: crate::ir::TriggerEvent::EntersBattlefield,
                condition: None,
                scope: crate::ir::TriggerScope::Controller,
            })
        );
        assert_eq!(
            card.abilities[1].effects,
            [Effect::AddManaAnyColor { amount: 3 }]
        );
        assert_eq!(card.abilities[1].cost, Cost::TapSource);
        assert!(crate::ir::is_attack_steal_trigger(&card.abilities[2]));
        assert_eq!(
            card.abilities[2].effects[0],
            Effect::PlayerDrawsCards {
                player: AffectedPlayer::ActivePlayer,
                amount: 3
            }
        );
        for constructor in [
            "EntersBattlefieldTriggeredAbility",
            "DrawCardSourceControllerEffect",
            "SimpleManaAbility",
            "AddManaOfAnyColorEffect",
            "TapSourceCost",
            "CovetedJewelTriggeredAbility",
            "DrawCardTargetEffect",
            "TargetPlayerGainControlSourceEffect",
            "UntapSourceEffect",
            "FixedTarget",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_coveted_jewel_shapes_fail_closed() {
        for statement in [JEWEL_ETB, JEWEL_TRIGGER] {
            assert!(JEWEL_SOURCE.contains(statement), "{statement}");
        }
        let with = |from: &str, to: &str| JEWEL_SOURCE.replace(from, to);
        let cases = [
            // ETB draw: zero cards, optional overload, modifiers, other effects.
            (
                with(
                    JEWEL_ETB,
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(0)));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                with(
                    JEWEL_ETB,
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(3), true));",
                ),
                "overload",
            ),
            (
                with(
                    JEWEL_ETB,
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(3)).withInterveningIf(MetalcraftCondition.instance));",
                ),
                "",
            ),
            (
                with(
                    JEWEL_ETB,
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardTargetEffect(3)));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                with(
                    JEWEL_ETB,
                    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(3, true)));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            // The trigger: other constructor arguments, other statement shapes.
            (
                with(
                    JEWEL_TRIGGER,
                    "this.addAbility(new CovetedJewelTriggeredAbility(true));",
                ),
                "CovetedJewelTriggeredAbility",
            ),
            (
                with(
                    JEWEL_TRIGGER,
                    "Ability ability = new CovetedJewelTriggeredAbility(); this.addAbility(ability);",
                ),
                "CovetedJewelTriggeredAbility",
            ),
            // The local class: draw amount, event, defender check, blocked check, effects.
            (
                with(
                    "new DrawCardTargetEffect(3), false",
                    "new DrawCardTargetEffect(2), false",
                ),
                "local class",
            ),
            (
                with(
                    "GameEvent.EventType.DECLARE_BLOCKERS_STEP",
                    "GameEvent.EventType.DECLARED_BLOCKERS",
                ),
                "local class",
            ),
            (
                with(
                    "&& getControllerId().equals(game.getCombat().getDefenderId(attacker)) // does not trigger if planeswalker is attacked",
                    "",
                ),
                "local class",
            ),
            (
                with("&& !attackingCreature.isBlocked(game)", ""),
                "local class",
            ),
            (
                with("        this.addEffect(new UntapSourceEffect());\n", ""),
                "local class",
            ),
            (
                with(
                    "new FixedTarget(event.getPlayerId(), game)",
                    "new FixedTarget(getControllerId(), game)",
                ),
                "local class",
            ),
            // Mana ability: other amount shapes still go through the mapped mana parser.
            (
                with(
                    "new AddManaOfAnyColorEffect(3),",
                    "new AddManaInAnyCombinationEffect(3),",
                ),
                "SimpleManaAbility",
            ),
        ];
        for (changed, expected) in cases {
            assert_ne!(changed, JEWEL_SOURCE, "{expected}");
            let error = extract_jewel(&changed).unwrap_err().to_string();
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    #[test]
    fn mightstone_extracts_modal_etb_and_powerstone_mana_and_ignores_meld_reminder() {
        let extraction = extract_stone(STONE_SOURCE).unwrap();
        assert_eq!(
            &extraction.card,
            crate::generated::the_mightstone_and_weakstone::definition()
        );
        let card = &extraction.card;
        assert_eq!(card.supertypes, [crate::ir::Supertype::Legendary]);
        assert_eq!(card.abilities.len(), 2);
        assert!(crate::ir::is_modal_draw_or_boost_trigger(
            &card.abilities[0]
        ));
        assert!(crate::ir::is_restricted_mana_ability(&card.abilities[1]));
        assert_eq!(
            card.abilities[1].effects,
            [Effect::AddRestrictedMana {
                mana: ManaSymbol::Colorless,
                amount: 2,
                restriction: crate::ir::ManaRestriction::NoNonartifactSpells,
            }]
        );
        for constructor in [
            "EntersBattlefieldTriggeredAbility",
            "DrawCardSourceControllerEffect",
            "Mode",
            "BoostTargetEffect",
            "TargetCreaturePermanent",
            "ConditionalColorlessManaAbility",
            "SimpleStaticAbility",
            "InfoEffect",
        ] {
            assert!(
                extraction.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn other_mightstone_shapes_fail_closed() {
        for statement in [
            STONE_ETB,
            STONE_MODE,
            STONE_ADD,
            STONE_MANA,
            STONE_MELDS_WITH,
            STONE_MELDS_TO,
            STONE_INFO,
        ] {
            assert!(STONE_SOURCE.contains(statement), "{statement}");
        }
        let with = |from: &str, to: &str| STONE_SOURCE.replace(from, to);
        let cases = [
            // The ETB variable: zero draw, optional overload, other effects, never added.
            (
                with(
                    STONE_ETB,
                    "Ability ability = new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(0));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                with(
                    STONE_ETB,
                    "Ability ability = new EntersBattlefieldTriggeredAbility(new DrawCardSourceControllerEffect(2), true);",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (
                with(
                    STONE_ETB,
                    "Ability ability = new EntersBattlefieldTriggeredAbility(new GainLifeEffect(2));",
                ),
                "EntersBattlefieldTriggeredAbility",
            ),
            (with(STONE_ADD, ""), "never added"),
            // The mode: other boost overloads, targets, effects, extra modes, other members.
            (
                with(
                    STONE_MODE,
                    "ability.addMode(new Mode(new BoostTargetEffect(-5, -5, Duration.WhileOnBattlefield)).addTarget(new TargetCreaturePermanent()));",
                ),
                "addMode",
            ),
            (
                with(
                    STONE_MODE,
                    "ability.addMode(new Mode(new BoostTargetEffect(-5, -5)).addTarget(new TargetArtifactPermanent()));",
                ),
                "addMode",
            ),
            (
                with(
                    STONE_MODE,
                    "ability.addMode(new Mode(new BoostTargetEffect(-5, -5)));",
                ),
                "addMode",
            ),
            (
                with(
                    STONE_MODE,
                    "ability.addMode(new Mode(new DestroyTargetEffect()).addTarget(new TargetCreaturePermanent()));",
                ),
                "addMode",
            ),
            (
                with(STONE_MODE, &format!("{STONE_MODE} {STONE_MODE}")),
                "addMode",
            ),
            (
                with(
                    STONE_MODE,
                    "ability.addTarget(new TargetCreaturePermanent());",
                ),
                "EntersBattlefieldTriggeredAbility variable",
            ),
            (
                with(STONE_MODE, "ability.getModes().setMinModes(2);"),
                "EntersBattlefieldTriggeredAbility variable",
            ),
            (
                with(
                    STONE_MODE,
                    "other.addMode(new Mode(new BoostTargetEffect(-5, -5)).addTarget(new TargetCreaturePermanent()));",
                ),
                "addMode",
            ),
            // Powerstone mana: amount, builder, cost overload.
            (
                with(
                    STONE_MANA,
                    "this.addAbility(new ConditionalColorlessManaAbility(0, PowerstoneToken.makeBuilder()));",
                ),
                "ConditionalColorlessManaAbility",
            ),
            (
                with(
                    STONE_MANA,
                    "this.addAbility(new ConditionalColorlessManaAbility(2, new InstantOrSorcerySpellManaBuilder()));",
                ),
                "ConditionalColorlessManaAbility",
            ),
            (
                with(
                    STONE_MANA,
                    "this.addAbility(new ConditionalColorlessManaAbility(new TapSourceCost(), 2, PowerstoneToken.makeBuilder()));",
                ),
                "ConditionalColorlessManaAbility",
            ),
            // Meld reminder: other partner, result, text, zone; missing or duplicated parts.
            (
                with(
                    STONE_MELDS_WITH,
                    "this.meldsWithClazz = mage.cards.u.UrzaChiefArtificer.class;",
                ),
                "meld",
            ),
            (
                with(
                    STONE_MELDS_TO,
                    "this.meldsToClazz = mage.cards.u.UrzaLordProtector.class;",
                ),
                "meld",
            ),
            (
                with(
                    "<i>(Melds with Urza, Lord Protector.)</i>",
                    "<i>(Melds with Urza.)</i>",
                ),
                "meld",
            ),
            (
                with(
                    "Zone.ALL, new InfoEffect",
                    "Zone.BATTLEFIELD, new InfoEffect",
                ),
                "meld",
            ),
            (with(STONE_INFO, ""), "meld"),
            (with(STONE_MELDS_TO, ""), "meld"),
            (
                with(
                    STONE_MELDS_WITH,
                    &format!("{STONE_MELDS_WITH} {STONE_MELDS_WITH}"),
                ),
                "meld",
            ),
        ];
        for (changed, expected) in cases {
            assert_ne!(changed, STONE_SOURCE, "{expected}");
            let error = extract_stone(&changed).unwrap_err().to_string();
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    #[test]
    fn unconditional_etb_draw_ability_variable_without_mode_is_a_plain_draw() {
        let changed = STONE_SOURCE.replace(STONE_MODE, "");
        let extraction = extract_stone(&changed).unwrap();
        assert_eq!(
            extraction.card.abilities[0].effects,
            [Effect::DrawCards { amount: 2 }]
        );
    }
}
