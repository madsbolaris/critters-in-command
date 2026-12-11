use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, AffectedPlayer, CardDefinition, Condition, Cost, Effect, Keyword,
    ManaSymbol,
};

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

    for statement in statements {
        let statement = statement.trim();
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
            } else {
                unmapped_statements.push(statement.to_owned());
            }
            continue;
        }

        if let Some((variable, constructor, arguments)) = parse_added_constructor(statement)? {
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
            let cost = parse_cost(&cost_constructor, &arguments)?;
            mapped_constructors.insert(cost_constructor);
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
    if abilities.is_empty() {
        bail!("recognized XMage mana family produced no abilities");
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
        }),
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![parse_rider(constructor, effect_arguments)?],
    })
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
        .map(|(name, arguments)| parse_cost(&name, &arguments))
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
        other => bail!("unmapped XMage mana cost constructor {other}"),
    }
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
            b';' if parentheses == 0 && braces == 0 => {
                statements.push(source[start..index].trim().to_owned());
                start = index + 1;
            }
            _ => {}
        }
    }
    if in_string || parentheses != 0 || braces != 0 {
        bail!("unterminated Java expression in primary constructor");
    }
    if !source[start..].trim().is_empty() {
        bail!("unterminated Java statement in primary constructor");
    }
    Ok(statements)
}

fn parse_ability_assignment(statement: &str) -> Result<Option<(String, String, String)>> {
    let captures = Regex::new(
        r"^(?:Ability\s+)?([A-Za-z][A-Za-z0-9_]*)\s*=\s*new\s+([A-Za-z][A-Za-z0-9_]*)\s*\(",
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
    fn mana_vault_extracts_fixed_colorless_mana_without_static_or_triggered_claims() {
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
                        )
                    ));
                    this.addAbility(new BeginningOfDrawTriggeredAbility(
                        new DamageControllerEffect(1, "it"), false
                    ));
                    this.addAbility(new SimpleManaAbility(
                        Zone.BATTLEFIELD,
                        Mana.ColorlessMana(3),
                        new TapSourceCost()
                    ));
                }
            }
        "#;
        let result = extract(source, "Mana Vault");
        assert_eq!(
            result.card.abilities[0],
            Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: None,
                cost: Cost::TapSource,
                targets: vec![],
                effects: vec![fixed_mana(ManaSymbol::Colorless, 3)]
            }
        );
        assert_eq!(result.diagnostics.len(), 3);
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
}
