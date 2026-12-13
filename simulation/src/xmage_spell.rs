//! Exact-shape extraction of instants and sorceries built on `getSpellAbility()`.
//!
//! Targeted removal instants (`ir::is_removal_spell`):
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
//! X sorceries (`ir::is_x_spell`, a printed cost with exactly one leading `{X}`):
//!
//! - Finale of Devastation: `addEffect(new SearchLibraryGraveyardWithLessMVPutIntoPlay(
//!   StaticFilters.FILTER_CARD_CREATURE))`, `addEffect(new FinaleOfDevastationEffect())`;
//! - Subterranean Tremors: `addEffect(new SubterraneanTremorsEffect())`;
//!
//! with both card-local effect classes verified token-for-token against the pinned commit and
//! the imports their semantics depend on required.
//!
//! Every statement of the primary constructor must be the `super(...)` call or one of the
//! statements above; every constructor must be argument-exact (`DamageTargetEffect` takes a
//! single integer literal). The parsed ability must then match exactly one of the removal
//! shapes on an instant or one of the X shapes on a sorcery, or extraction fails closed.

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
mod x_spells;

/// One spell mode under construction: its targets and effects in source order.
#[derive(Default)]
struct PendingMode {
    targets: Vec<TargetSpec>,
    effects: Vec<Effect>,
}

/// Extract a removal instant or X sorcery, `Ok(None)` if the card is not an instant or
/// sorcery whose primary constructor uses `getSpellAbility()`, or an error for any unmapped
/// statement, constructor, argument, or overall shape.
pub fn extract_spell(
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
                first.effects.extend(parse_spell_effect(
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
            mode.effects.extend(parse_spell_effect(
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
    if crate::ir::is_removal_spell(&ability) {
        if characteristics.card_types != [CardType::Instant] {
            bail!("removal spell shapes are only mapped on instants");
        }
    } else if crate::ir::is_x_spell(&ability) {
        if characteristics.card_types != [CardType::Sorcery] {
            bail!("X-spell shapes are only mapped on sorceries");
        }
    } else {
        bail!(
            "unmapped spell shape: only Beast Within's, Abrade's, Chaos Warp's, Finale of Devastation's, and Subterranean Tremors' are mapped"
        );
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

/// Require every listed `import` (exact fully qualified name) in the card source, so a
/// pinned card-local class's simple names resolve to the classes its semantics assume.
fn require_imports(source: &str, imports: &[&str]) -> Result<()> {
    for import in imports {
        let pattern = Regex::new(&format!(r"(?m)^\s*import\s+{}\s*;", regex::escape(import)))?;
        if !pattern.is_match(source) {
            bail!("missing import {import}");
        }
    }
    Ok(())
}

/// One constructor's effects (Subterranean Tremors' card-local effect is three IR effects).
fn parse_spell_effect(
    constructor: &str,
    arguments: &str,
    source: &str,
    mapped: &mut BTreeSet<String>,
) -> Result<Vec<Effect>> {
    use crate::ir::{Keyword, TokenDefinition};
    let empty = arguments.trim().is_empty();
    Ok(vec![match constructor {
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
        // The shared XMage effect, argument-exact: "Search your library and/or graveyard for
        // a creature card with mana value X or less and put it onto the battlefield. If you
        // search your library this way, shuffle."
        "SearchLibraryGraveyardWithLessMVPutIntoPlay"
            if arguments.trim() == "StaticFilters.FILTER_CARD_CREATURE" =>
        {
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.search.SearchLibraryGraveyardWithLessMVPutIntoPlay",
                    "mage.filter.StaticFilters",
                ],
            )?;
            Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX {
                card_types: vec![CardType::Creature],
            }
        }
        "FinaleOfDevastationEffect" if empty => {
            verify_local_class(
                source,
                x_spells::FINALE_EFFECT_NAME,
                x_spells::FINALE_EFFECT,
            )?;
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.continuous.BoostControlledEffect",
                    "mage.abilities.effects.common.continuous.GainAbilityControlledEffect",
                    "mage.abilities.keyword.HasteAbility",
                    "mage.constants.Duration",
                    "mage.filter.common.FilterCreaturePermanent",
                    "mage.util.CardUtil",
                ],
            )?;
            // The pinned effect's own constructors.
            mapped.extend(
                [
                    "BoostControlledEffect",
                    "GainAbilityControlledEffect",
                    "FilterCreaturePermanent",
                ]
                .map(str::to_owned),
            );
            Effect::IfXAtLeast {
                threshold: 10,
                effects: vec![
                    Effect::BoostControlledCreaturesByXUntilEndOfTurn,
                    Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                        keyword: Keyword::Haste,
                    },
                ],
            }
        }
        "SubterraneanTremorsEffect" if empty => {
            verify_local_class(
                source,
                x_spells::TREMORS_EFFECT_NAME,
                x_spells::TREMORS_EFFECT,
            )?;
            require_imports(
                source,
                &[
                    "mage.abilities.keyword.FlyingAbility",
                    "mage.filter.common.FilterArtifactPermanent",
                    "mage.filter.common.FilterCreaturePermanent",
                    "mage.filter.predicate.Predicates",
                    "mage.filter.predicate.mageobject.AbilityPredicate",
                    "mage.game.permanent.token.SubterraneanTremorsLizardToken",
                    "mage.util.CardUtil",
                ],
            )?;
            mapped.extend(
                [
                    "FilterCreaturePermanent",
                    "FilterArtifactPermanent",
                    "AbilityPredicate",
                    "SubterraneanTremorsLizardToken",
                ]
                .map(str::to_owned),
            );
            return Ok(vec![
                Effect::DamageEachCreatureX {
                    except_keyword: Some(Keyword::Flying),
                },
                Effect::IfXAtLeast {
                    threshold: 4,
                    effects: vec![Effect::DestroyAll {
                        filter: crate::ir::all_artifacts_filter(),
                        no_regen: false,
                    }],
                },
                Effect::IfXAtLeast {
                    threshold: 8,
                    effects: vec![Effect::CreateToken {
                        token: TokenDefinition::subterranean_tremors_lizard(),
                        amount: 1,
                    }],
                },
            ]);
        }
        other => bail!("unmapped spell effect {other}({arguments})"),
    }])
}

#[cfg(test)]
mod tests {
    use crate::ir::{Effect, TokenDefinition};
    use crate::xmage::extract_card;

    const BEAST_WITHIN: &str = include_str!("../references/xmage/cards/beast-within/source.java");
    const ABRADE: &str = include_str!("../references/xmage/cards/abrade/source.java");
    const CHAOS_WARP: &str = include_str!("../references/xmage/cards/chaos-warp/source.java");
    const FINALE: &str =
        include_str!("../references/xmage/cards/finale-of-devastation/source.java");
    const TREMORS: &str =
        include_str!("../references/xmage/cards/subterranean-tremors/source.java");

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

    #[test]
    fn pinned_x_sources_extract_exactly() {
        let finale = extract_card(FINALE, "Finale of Devastation", "FinaleOfDevastation").unwrap();
        assert_eq!(
            &finale.card,
            crate::generated::finale_of_devastation::definition()
        );
        assert!(crate::ir::is_finale_of_devastation_spell(
            &finale.card.abilities[0]
        ));
        assert_eq!(finale.card.mana_cost[0], crate::ir::ManaSymbol::X);
        let tremors = extract_card(TREMORS, "Subterranean Tremors", "SubterraneanTremors").unwrap();
        assert_eq!(
            &tremors.card,
            crate::generated::subterranean_tremors::definition()
        );
        assert!(crate::ir::is_subterranean_tremors_spell(
            &tremors.card.abilities[0]
        ));
        for constructor in [
            "BoostControlledEffect",
            "GainAbilityControlledEffect",
            "SearchLibraryGraveyardWithLessMVPutIntoPlay",
        ] {
            assert!(
                finale.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
        for constructor in [
            "AbilityPredicate",
            "FilterArtifactPermanent",
            "SubterraneanTremorsLizardToken",
        ] {
            assert!(
                tremors.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn x_variants_fail_closed() {
        let finale = |from: &str, to: &str| {
            (
                "Finale of Devastation",
                "FinaleOfDevastation",
                edited(FINALE, from, to),
            )
        };
        let tremors = |from: &str, to: &str| {
            (
                "Subterranean Tremors",
                "SubterraneanTremors",
                edited(TREMORS, from, to),
            )
        };
        let cases = [
            finale(
                "StaticFilters.FILTER_CARD_CREATURE",
                "StaticFilters.FILTER_CARD",
            ),
            finale("\"{X}{G}{G}\"", "\"{X}{X}{G}\""),
            finale("\"{X}{G}{G}\"", "\"{G}{G}\""),
            finale("\"{X}{G}{G}\"", "\"{G}{X}{G}\""),
            finale("CardType.SORCERY", "CardType.INSTANT"),
            finale("xValue >= 10", "xValue >= 9"),
            finale(
                "new BoostControlledEffect(xValue, xValue, Duration.EndOfTurn)",
                "new BoostControlledEffect(xValue, xValue, Duration.WhileOnBattlefield)",
            ),
            finale("HasteAbility.getInstance()", "TrampleAbility.getInstance()"),
            finale(
                "new FilterCreaturePermanent());",
                "new FilterCreaturePermanent(), true);",
            ),
            finale(
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
                "",
            ),
            finale(
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect()); this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
            ),
            finale(
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect()); this.getSpellAbility().setAbilityWord(null);",
            ),
            finale(
                "import mage.abilities.effects.common.continuous.BoostControlledEffect;",
                "import mage.abilities.effects.common.BoostControlledEffect;",
            ),
            tremors("damage >= 4", "damage >= 3"),
            tremors("damage >= 8", "damage >= 7"),
            tremors(
                "Predicates.not(new AbilityPredicate(FlyingAbility.class))",
                "new AbilityPredicate(FlyingAbility.class)",
            ),
            tremors(
                "permanent.destroy(source, game, false)",
                "permanent.destroy(source, game, true)",
            ),
            tremors(
                "permanent.damage(damage, sourceId, source, game, false, true)",
                "permanent.damage(damage, sourceId, source, game, false, false)",
            ),
            tremors("putOntoBattlefield(1,", "putOntoBattlefield(2,"),
            tremors("\"{X}{R}\"", "\"{R}\""),
            tremors("\"{X}{R}\"", "\"{R}{X}\""),
            tremors(
                "new SubterraneanTremorsEffect()",
                "new SubterraneanTremorsEffect(1)",
            ),
            tremors(
                "import mage.filter.common.FilterArtifactPermanent;",
                "import mage.filter.FilterArtifactPermanent;",
            ),
            tremors(
                "import mage.game.permanent.token.SubterraneanTremorsLizardToken;",
                "import mage.game.permanent.token.LizardToken;",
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
