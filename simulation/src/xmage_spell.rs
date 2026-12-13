//! Exact-shape extraction of targeted removal instants built on `getSpellAbility()`:
//!
//! - Beast Within: `addTarget(new TargetPermanent())`, `addEffect(new DestroyTargetEffect())`,
//!   `addEffect(new CreateTokenControllerTargetEffect(new BeastToken()))`;
//! - Abrade: `addEffect(new DamageTargetEffect(N))` + `addTarget(new
//!   TargetCreaturePermanent())`, then a second mode `Mode mode = new Mode(new
//!   DestroyTargetEffect()); mode.addTarget(new TargetArtifactPermanent());
//!   this.getSpellAbility().addMode(mode);`;
//! - Chaos Warp: `addEffect(new ChaosWarpShuffleIntoLibraryEffect())`, `addTarget(new
//!   TargetPermanent())`, `addEffect(new ChaosWarpRevealEffect())`, with both card-local
//!   effect classes verified token-for-token against the pinned commit.
//!
//! Every statement of the primary constructor must be the `super(...)` call or one of the
//! statements above; every constructor must be argument-exact (`DamageTargetEffect` takes a
//! single integer literal). The parsed ability must then match exactly one of the three IR
//! shapes (`ir::is_removal_spell`) on an instant, or extraction fails closed.

use std::collections::BTreeSet;

use anyhow::{Context, Result, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, AbilityMode, CardDefinition, CardType, Cost, Effect, TargetSpec,
};
use crate::xmage_mana::{
    parse_constructor_expression, parse_target, primary_constructor_body, split_statements,
    strip_comments, verify_local_class, xmage_token,
};

mod chaos_warp;

/// One spell mode under construction: its targets and effects in source order.
#[derive(Default)]
struct PendingMode {
    targets: Vec<TargetSpec>,
    effects: Vec<Effect>,
}

/// Extract a removal instant, `Ok(None)` if the card is not an instant or sorcery whose
/// primary constructor uses `getSpellAbility()`, or an error for any unmapped statement,
/// constructor, argument, or overall shape.
pub fn extract_removal_spell(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    if !characteristics
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
    {
        return Ok(None);
    }
    let body = strip_comments(primary_constructor_body(source)?);
    if !body.contains("getSpellAbility") {
        return Ok(None);
    }
    let superclass = Regex::new(
        r#"^super\s*\(\s*ownerId\s*,\s*setInfo\s*,\s*new\s+CardType\s*\[\s*\]\s*\{\s*CardType\.[A-Z_]+(?:\s*,\s*CardType\.[A-Z_]+)*\s*\}\s*,\s*"[{}A-Z0-9/]*"\s*\)$"#,
    )?;
    let spell_call = Regex::new(
        r"(?s)^(?:this\s*\.\s*)?getSpellAbility\s*\(\s*\)\s*\.\s*(addTarget|addEffect)\s*\((.*)\)$",
    )?;
    let mode_declaration =
        Regex::new(r"(?s)^Mode\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*(new\s+Mode\s*\(.*\))$")?;
    let mode_target = Regex::new(r"(?s)^([A-Za-z][A-Za-z0-9_]*)\s*\.\s*addTarget\s*\((.*)\)$")?;
    let add_mode = Regex::new(
        r"^(?:this\s*\.\s*)?getSpellAbility\s*\(\s*\)\s*\.\s*addMode\s*\(\s*([A-Za-z][A-Za-z0-9_]*)\s*\)$",
    )?;

    let mut mapped = BTreeSet::new();
    let mut modes = vec![PendingMode::default()];
    // The single declared, not yet added `Mode` variable.
    let mut pending_mode: Option<(String, PendingMode)> = None;
    let mut superclass_calls = 0;
    for statement in split_statements(&body)? {
        let statement = statement.trim();
        if superclass.is_match(statement) {
            superclass_calls += 1;
            continue;
        }
        if let Some(captures) = spell_call.captures(statement) {
            let (constructor, arguments) = parse_constructor_expression(&captures[2])?;
            let first = &mut modes[0];
            if &captures[1] == "addTarget" {
                first
                    .targets
                    .push(parse_spell_target(&constructor, &arguments)?);
            } else {
                first.effects.push(parse_spell_effect(
                    &constructor,
                    &arguments,
                    source,
                    &mut mapped,
                )?);
            }
            mapped.insert(constructor);
            continue;
        }
        if let Some(captures) = mode_declaration.captures(statement) {
            if pending_mode.is_some() || modes.len() > 1 {
                bail!("only one additional spell mode is mapped: {statement}");
            }
            let (constructor, arguments) = parse_constructor_expression(&captures[2])?;
            if constructor != "Mode" {
                bail!("unmapped mode declaration: {statement}");
            }
            let (effect, effect_arguments) = parse_constructor_expression(&arguments)?;
            let mut mode = PendingMode::default();
            mode.effects.push(parse_spell_effect(
                &effect,
                &effect_arguments,
                source,
                &mut mapped,
            )?);
            mapped.extend([constructor, effect]);
            pending_mode = Some((captures[1].to_owned(), mode));
            continue;
        }
        if let Some(captures) = add_mode.captures(statement) {
            let Some((variable, mode)) = pending_mode.take() else {
                bail!("addMode of an undeclared mode: {statement}");
            };
            if captures[1] != variable {
                bail!("addMode of an unknown mode variable: {statement}");
            }
            modes.push(mode);
            continue;
        }
        if let Some(captures) = mode_target.captures(statement) {
            let Some((variable, mode)) = pending_mode.as_mut() else {
                bail!("addTarget on an unknown variable: {statement}");
            };
            if captures[1] != *variable || !mode.targets.is_empty() {
                bail!("only one target on the declared mode is mapped: {statement}");
            }
            let (constructor, arguments) = parse_constructor_expression(&captures[2])?;
            mode.targets
                .push(parse_spell_target(&constructor, &arguments)?);
            mapped.insert(constructor);
            continue;
        }
        bail!("unmapped spell statement: {statement}");
    }
    if superclass_calls != 1 {
        bail!("expected exactly one superclass constructor call");
    }
    if pending_mode.is_some() {
        bail!("declared spell mode was never added");
    }
    let (targets, effects) = if modes.len() == 1 {
        let mode = modes.pop().expect("one mode");
        (mode.targets, mode.effects)
    } else {
        (
            vec![],
            vec![Effect::Modal {
                modes: modes
                    .into_iter()
                    .map(|mode| AbilityMode {
                        targets: mode.targets,
                        effects: mode.effects,
                    })
                    .collect(),
            }],
        )
    };
    let ability = Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets,
        effects,
    };
    if !crate::ir::is_removal_spell(&ability) {
        bail!("unmapped spell shape: only Beast Within's, Abrade's, and Chaos Warp's are mapped");
    }
    if characteristics.card_types != [CardType::Instant] {
        bail!("removal spell shapes are only mapped on instants");
    }
    let mut card = characteristics.clone();
    card.abilities = vec![ability];
    Ok(Some((card, mapped)))
}

/// `TargetPermanent()` (any one permanent), or the empty-argument creature/artifact targets.
fn parse_spell_target(constructor: &str, arguments: &str) -> Result<TargetSpec> {
    match constructor {
        "TargetPermanent" if arguments.trim().is_empty() => Ok(crate::ir::any_permanent_target()),
        "TargetCreaturePermanent" | "TargetArtifactPermanent" if arguments.trim().is_empty() => {
            parse_target(constructor, arguments)
        }
        other => bail!("unmapped spell target {other}({arguments})"),
    }
}

fn parse_spell_effect(
    constructor: &str,
    arguments: &str,
    source: &str,
    mapped: &mut BTreeSet<String>,
) -> Result<Effect> {
    let empty = arguments.trim().is_empty();
    Ok(match constructor {
        "DestroyTargetEffect" if empty => Effect::DestroyTarget,
        "DamageTargetEffect" => {
            let amount = Regex::new(r"^\s*(\d+)\s*$")?
                .captures(arguments)
                .with_context(|| format!("unmapped DamageTargetEffect arguments: {arguments}"))?[1]
                .parse::<u16>()
                .context("DamageTargetEffect amount")?;
            Effect::DealDamageToTarget { amount }
        }
        "CreateTokenControllerTargetEffect" => {
            let (token_class, token_arguments) = parse_constructor_expression(arguments)?;
            if !token_arguments.trim().is_empty() {
                bail!("unmapped token constructor arguments: {token_arguments}");
            }
            let token = xmage_token(&token_class)?;
            mapped.insert(token_class);
            Effect::CreateTokenForTargetController { token, amount: 1 }
        }
        "ChaosWarpShuffleIntoLibraryEffect" if empty => {
            verify_local_class(
                source,
                chaos_warp::SHUFFLE_EFFECT_NAME,
                chaos_warp::SHUFFLE_EFFECT,
            )?;
            Effect::ShuffleTargetIntoOwnersLibrary
        }
        "ChaosWarpRevealEffect" if empty => {
            verify_local_class(
                source,
                chaos_warp::REVEAL_EFFECT_NAME,
                chaos_warp::REVEAL_EFFECT,
            )?;
            // The pinned reveal effect's own constructors.
            mapped.extend(["CardsImpl", "FilterPermanentCard"].map(str::to_owned));
            Effect::OwnerRevealsTopPermanentOntoBattlefield
        }
        other => bail!("unmapped spell effect {other}({arguments})"),
    })
}

#[cfg(test)]
mod tests {
    use crate::ir::{Effect, TokenDefinition};
    use crate::xmage::extract_card;

    const BEAST_WITHIN: &str = include_str!("../references/xmage/cards/beast-within/source.java");
    const ABRADE: &str = include_str!("../references/xmage/cards/abrade/source.java");
    const CHAOS_WARP: &str = include_str!("../references/xmage/cards/chaos-warp/source.java");

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "{from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let beast = extract_card(BEAST_WITHIN, "Beast Within", "BeastWithin").unwrap();
        assert_eq!(&beast.card, crate::generated::beast_within::definition());
        assert!(crate::ir::is_destroy_and_beast_spell(
            &beast.card.abilities[0]
        ));
        assert!(matches!(
            &beast.card.abilities[0].effects[1],
            Effect::CreateTokenForTargetController { token, amount: 1 } if *token == TokenDefinition::beast()
        ));
        let abrade = extract_card(ABRADE, "Abrade", "Abrade").unwrap();
        assert_eq!(&abrade.card, crate::generated::abrade::definition());
        assert!(crate::ir::is_modal_damage_or_destroy_artifact_spell(
            &abrade.card.abilities[0]
        ));
        let warp = extract_card(CHAOS_WARP, "Chaos Warp", "ChaosWarp").unwrap();
        assert_eq!(&warp.card, crate::generated::chaos_warp::definition());
        assert!(crate::ir::is_chaos_warp_spell(&warp.card.abilities[0]));
        for constructor in ["CardsImpl", "FilterPermanentCard", "TargetPermanent"] {
            assert!(
                warp.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn variants_fail_closed() {
        let cases = [
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "new TargetPermanent()",
                    "new TargetCreaturePermanent()",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "new DestroyTargetEffect()",
                    "new DestroyTargetEffect(true)",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "new BeastToken())",
                    "new BeastToken(), 2, false)",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(BEAST_WITHIN, "new BeastToken()", "new WolfToken()"),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(BEAST_WITHIN, "CardType.INSTANT", "CardType.SORCERY"),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "this.getSpellAbility().addEffect(new DestroyTargetEffect());",
                    "",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "this.getSpellAbility().addEffect(new DestroyTargetEffect());",
                    "this.getSpellAbility().addEffect(new DestroyTargetEffect()); this.getSpellAbility().addEffect(new DestroyTargetEffect());",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "this.getSpellAbility().addTarget(new TargetPermanent());",
                    "this.getSpellAbility().addTarget(new TargetPermanent()); this.getSpellAbility().setAbilityWord(null);",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "new DamageTargetEffect(3)",
                    "new DamageTargetEffect(3, false)",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "new TargetArtifactPermanent()",
                    "new TargetCreaturePermanent()",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(ABRADE, "this.getSpellAbility().addMode(mode);", ""),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "this.getSpellAbility().addMode(mode);",
                    "this.getSpellAbility().addMode(mode); this.getSpellAbility().addMode(mode);",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "mode.addTarget(new TargetArtifactPermanent());",
                    "mode.addTarget(new TargetArtifactPermanent()); mode.addTarget(new TargetArtifactPermanent());",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "new Mode(new DestroyTargetEffect())",
                    "new Mode(new DamageTargetEffect(3))",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "Zone.BATTLEFIELD, true, true",
                    "Zone.BATTLEFIELD, false, true",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "new FilterPermanentCard().match",
                    "new FilterCreatureCard().match",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "this.getSpellAbility().addEffect(new ChaosWarpRevealEffect());",
                    "",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "new TargetPermanent()",
                    "new TargetNonlandPermanent()",
                ),
            ),
        ];
        for (name, class, source) in cases {
            assert!(
                extract_card(&source, name, class).is_err(),
                "{name} variant extracted: {source}"
            );
        }
    }
}
