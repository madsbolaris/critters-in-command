//! Exact-shape extraction of Deflecting Swat, Force of Vigor, and Untimely Malfunction at the
//! pinned XMage commit. Every statement of the primary constructor must match, in order, the
//! card's expected statement template token for token (see
//! `xmage_sokenzan_utopia_rex::match_template`); the imports the semantics depend on must be
//! present, the card must declare no class but its own, the class members before the
//! constructor must be exactly the card's pinned static filters (none for Deflecting Swat),
//! and the parsed card must match its exact IR shape, or extraction fails closed.
//!
//! - Deflecting Swat (`ir::is_deflecting_swat_card`): `AlternativeCostSourceAbility(null,
//!   ControlACommanderCondition.instance)` (cast without paying its mana cost while you control
//!   a commander; the hint is cosmetic), then `TargetStackObject()` with
//!   `ChooseNewTargetsTargetEffect()` (you may choose new targets for target spell or
//!   ability).
//! - Force of Vigor (`ir::is_force_of_vigor_card`): `AlternativeCostSourceAbility(new
//!   ExileFromHandCost(new TargetCardInHand(filter)), NotMyTurnCondition.instance, text)` with
//!   `filter` the pinned `FilterOwnedCard` restricted by `ColorPredicate(ObjectColor.GREEN)`,
//!   then `DestroyTargetEffect()` with `TargetPermanent(0, 2,
//!   FilterArtifactOrEnchantmentPermanent, false)`.
//! - Untimely Malfunction (`ir::is_untimely_malfunction_card`): choose one of
//!   `DestroyTargetEffect()` + `TargetArtifactPermanent()`, `ChooseNewTargetsTargetEffect(true,
//!   true)` + `TargetStackObject(filter)` with `filter` the pinned `FilterStackObject`
//!   restricted by `NumberOfTargetsPredicate(1)`, and `CantBlockTargetEffect(Duration.EndOfTurn)`
//!   + `TargetCreaturePermanent(1, 2)`.
//!
//! - Flawless Maneuver (`ir::is_flawless_maneuver_card`): Deflecting Swat's
//!   `AlternativeCostSourceAbility(null, ControlACommanderCondition.instance)`, then
//!   `GainAbilityControlledEffect(IndestructibleAbility.getInstance(), Duration.EndOfTurn,
//!   StaticFilters.FILTER_PERMANENT_CREATURES)` (creatures you control gain indestructible
//!   until end of turn, the affected set fixed on resolution).
//!
//! A source naming none of the four cards' marker pairs is not claimed (`Ok(None)`).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, AbilityMode, AlternativeSpellCost, CardDefinition, Color, Condition,
    Cost, Effect, TargetSpec,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

const SWAT_IMPORTS: &[&str] = &[
    "mage.abilities.condition.common.ControlACommanderCondition",
    "mage.abilities.costs.AlternativeCostSourceAbility",
    "mage.abilities.effects.common.ChooseNewTargetsTargetEffect",
    "mage.abilities.hint.common.ControlACommanderHint",
    "mage.constants.CardType",
    "mage.target.TargetStackObject",
];

const MANEUVER_IMPORTS: &[&str] = &[
    "mage.abilities.condition.common.ControlACommanderCondition",
    "mage.abilities.costs.AlternativeCostSourceAbility",
    "mage.abilities.effects.common.continuous.GainAbilityControlledEffect",
    "mage.abilities.hint.common.ControlACommanderHint",
    "mage.abilities.keyword.IndestructibleAbility",
    "mage.constants.CardType",
    "mage.constants.Duration",
    "mage.filter.StaticFilters",
];

const MANEUVER_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.INSTANT}, "{2}{W}")"#,
    "this.addAbility(new AlternativeCostSourceAbility(null, ControlACommanderCondition.instance).addHint(ControlACommanderHint.instance))",
    "this.getSpellAbility().addEffect(new GainAbilityControlledEffect(IndestructibleAbility.getInstance(), Duration.EndOfTurn, StaticFilters.FILTER_PERMANENT_CREATURES))",
];

const VIGOR_IMPORTS: &[&str] = &[
    "mage.ObjectColor",
    "mage.abilities.condition.common.NotMyTurnCondition",
    "mage.abilities.costs.AlternativeCostSourceAbility",
    "mage.abilities.costs.common.ExileFromHandCost",
    "mage.abilities.effects.common.DestroyTargetEffect",
    "mage.abilities.hint.common.NotMyTurnHint",
    "mage.constants.CardType",
    "mage.filter.FilterPermanent",
    "mage.filter.common.FilterArtifactOrEnchantmentPermanent",
    "mage.filter.common.FilterOwnedCard",
    "mage.filter.predicate.mageobject.ColorPredicate",
    "mage.target.TargetPermanent",
    "mage.target.common.TargetCardInHand",
];

const MALFUNCTION_IMPORTS: &[&str] = &[
    "mage.abilities.Mode",
    "mage.abilities.effects.common.ChooseNewTargetsTargetEffect",
    "mage.abilities.effects.common.DestroyTargetEffect",
    "mage.abilities.effects.common.combat.CantBlockTargetEffect",
    "mage.constants.CardType",
    "mage.constants.Duration",
    "mage.filter.FilterStackObject",
    "mage.filter.predicate.other.NumberOfTargetsPredicate",
    "mage.target.TargetStackObject",
    "mage.target.common.TargetArtifactPermanent",
    "mage.target.common.TargetCreaturePermanent",
];

const SWAT_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.INSTANT}, "{2}{R}")"#,
    "this.addAbility(new AlternativeCostSourceAbility(null, ControlACommanderCondition.instance).addHint(ControlACommanderHint.instance))",
    "this.getSpellAbility().addTarget(new TargetStackObject())",
    "this.getSpellAbility().addEffect(new ChooseNewTargetsTargetEffect())",
];

const VIGOR_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.INSTANT}, "{2}{G}{G}")"#,
    r#"this.addAbility(new AlternativeCostSourceAbility(new ExileFromHandCost(new TargetCardInHand(filter)), NotMyTurnCondition.instance, "If it's not your turn, you may exile a green card from " + "your hand rather than pay this spell's mana cost.").addHint(NotMyTurnHint.instance))"#,
    "this.getSpellAbility().addEffect(new DestroyTargetEffect())",
    "this.getSpellAbility().addTarget(new TargetPermanent(0, 2, filter2, false))",
];

const MALFUNCTION_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.INSTANT}, "{1}{R}")"#,
    "this.getSpellAbility().addEffect(new DestroyTargetEffect())",
    "this.getSpellAbility().addTarget(new TargetArtifactPermanent())",
    "this.getSpellAbility().addMode(new Mode(new ChooseNewTargetsTargetEffect(true, true)).addTarget(new TargetStackObject(filter)))",
    "this.getSpellAbility().addMode(new Mode(new CantBlockTargetEffect(Duration.EndOfTurn)).addTarget(new TargetCreaturePermanent(1, 2)))",
];

/// Force of Vigor's class members before its constructor: the green-card filter of the
/// alternative cost and the artifact-or-enchantment filter of the targets.
const VIGOR_MEMBERS: &str = r#"
    private static final FilterOwnedCard filter
            = new FilterOwnedCard("a green card from your hand");
    private static final FilterPermanent filter2
            = new FilterArtifactOrEnchantmentPermanent("artifacts and/or enchantments");

    static {
        filter.add(new ColorPredicate(ObjectColor.GREEN));
    }
"#;

/// Untimely Malfunction's class members before its constructor: the single-target
/// stack-object filter of its second mode.
const MALFUNCTION_MEMBERS: &str = r#"
    private static final FilterStackObject filter = new FilterStackObject("spell or ability with a single target");

    static {
        filter.add(new NumberOfTargetsPredicate(1));
    }
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Swat,
    Vigor,
    Malfunction,
    Maneuver,
}

fn spell(targets: Vec<TargetSpec>, effects: Vec<Effect>) -> Ability {
    Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets,
        effects,
    }
}

fn alternative_cost(condition: Condition, cost: AlternativeSpellCost) -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::AlternativeCost { condition, cost }],
    }
}

/// Extract Deflecting Swat, Force of Vigor, or Untimely Malfunction; `Ok(None)` if the source
/// names none of their marker pairs, an error for any deviation from the exact shapes.
pub fn extract_alt_cost_modal(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let stripped = strip_comments(source);
    let has = |marker: &str| stripped.contains(marker);
    let markers = [
        (
            has("ControlACommanderCondition") && has("ChooseNewTargetsTargetEffect"),
            Shape::Swat,
        ),
        (
            has("NotMyTurnCondition") && has("ExileFromHandCost"),
            Shape::Vigor,
        ),
        (
            has("NumberOfTargetsPredicate") && has("ChooseNewTargetsTargetEffect"),
            Shape::Malfunction,
        ),
        (
            has("ControlACommanderCondition") && has("GainAbilityControlledEffect"),
            Shape::Maneuver,
        ),
    ];
    let claimed: Vec<Shape> = markers
        .iter()
        .filter(|(present, _)| *present)
        .map(|(_, shape)| *shape)
        .collect();
    let shape = match claimed.as_slice() {
        [] => return Ok(None),
        [shape] => *shape,
        _ => bail!(
            "unmapped combination of Deflecting Swat's, Force of Vigor's, and Untimely Malfunction's statements"
        ),
    };
    let body = strip_comments(primary_constructor_body(source)?);
    let templates = match shape {
        Shape::Swat => SWAT_STATEMENTS,
        Shape::Vigor => VIGOR_STATEMENTS,
        Shape::Malfunction => MALFUNCTION_STATEMENTS,
        Shape::Maneuver => MANEUVER_STATEMENTS,
    };
    let statements = split_statements(&body)?;
    if statements.len() != templates.len() {
        bail!(
            "unmapped {shape:?} constructor: expected exactly {} statements in order, found {}",
            templates.len(),
            statements.len()
        );
    }
    let mut captures = BTreeMap::<String, String>::new();
    for (statement, template) in statements.iter().zip(templates) {
        let Some(found) = match_template(statement.trim(), template)? else {
            bail!(
                "unmapped {shape:?} statement (expected `{template}`): {}",
                statement.trim()
            );
        };
        captures.extend(found);
    }
    if !captures.is_empty() {
        bail!("unmapped {shape:?} statement captures: {captures:?}");
    }

    let class = card_class(source)?;
    let imports = match shape {
        Shape::Swat => SWAT_IMPORTS,
        Shape::Vigor => VIGOR_IMPORTS,
        Shape::Malfunction => MALFUNCTION_IMPORTS,
        Shape::Maneuver => MANEUVER_IMPORTS,
    };
    for import in imports {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let declared = java_tokens(&stripped)?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != 1 {
        bail!("unmapped class declarations: expected 1, found {declared}");
    }
    let members = java_tokens(&members_before_constructor(source, &class)?)?;
    let expected_members = java_tokens(match shape {
        Shape::Swat | Shape::Maneuver => "",
        Shape::Vigor => VIGOR_MEMBERS,
        Shape::Malfunction => MALFUNCTION_MEMBERS,
    })?;
    if members != expected_members {
        bail!("unmapped {shape:?} class members before its constructor");
    }

    let mut card = characteristics.clone();
    let mapped: &[&str] = match shape {
        Shape::Swat => {
            card.abilities = vec![
                alternative_cost(
                    Condition::CommanderControlled,
                    AlternativeSpellCost::WithoutPayingManaCost,
                ),
                spell(
                    vec![crate::ir::stack_object_target()],
                    vec![Effect::ChooseNewTargetsForTargetStackObject],
                ),
            ];
            if !crate::ir::is_deflecting_swat_card(&card) {
                bail!("unmapped Deflecting Swat card shape");
            }
            &[
                "AlternativeCostSourceAbility",
                "ChooseNewTargetsTargetEffect",
                "TargetStackObject",
            ]
        }
        Shape::Maneuver => {
            card.abilities = vec![
                alternative_cost(
                    Condition::CommanderControlled,
                    AlternativeSpellCost::WithoutPayingManaCost,
                ),
                spell(
                    vec![],
                    vec![Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                        keyword: crate::ir::Keyword::Indestructible,
                    }],
                ),
            ];
            if !crate::ir::is_flawless_maneuver_card(&card) {
                bail!("unmapped Flawless Maneuver card shape");
            }
            &[
                "AlternativeCostSourceAbility",
                "GainAbilityControlledEffect",
            ]
        }
        Shape::Vigor => {
            card.abilities = vec![
                alternative_cost(
                    Condition::Not(Box::new(Condition::YourTurn)),
                    AlternativeSpellCost::ExileCardFromHand {
                        color: Color::Green,
                    },
                ),
                spell(
                    vec![crate::ir::up_to_two_artifacts_or_enchantments_target()],
                    vec![Effect::DestroyTarget],
                ),
            ];
            if !crate::ir::is_force_of_vigor_card(&card) {
                bail!("unmapped Force of Vigor card shape");
            }
            &[
                "AlternativeCostSourceAbility",
                "ExileFromHandCost",
                "TargetCardInHand",
                "FilterOwnedCard",
                "ColorPredicate",
                "DestroyTargetEffect",
                "TargetPermanent",
                "FilterArtifactOrEnchantmentPermanent",
            ]
        }
        Shape::Malfunction => {
            card.abilities = vec![spell(
                vec![],
                vec![Effect::Modal {
                    modes: vec![
                        AbilityMode {
                            targets: vec![crate::ir::artifact_permanent_target()],
                            effects: vec![Effect::DestroyTarget],
                        },
                        AbilityMode {
                            targets: vec![crate::ir::stack_object_target()],
                            effects: vec![Effect::ChangeTargetOfTargetSingleTargetStackObject],
                        },
                        AbilityMode {
                            targets: vec![crate::ir::one_or_two_creatures_target()],
                            effects: vec![Effect::CantBlockTargetThisTurn],
                        },
                    ],
                }],
            )];
            if !crate::ir::is_untimely_malfunction_card(&card) {
                bail!("unmapped Untimely Malfunction card shape");
            }
            &[
                "DestroyTargetEffect",
                "TargetArtifactPermanent",
                "Mode",
                "ChooseNewTargetsTargetEffect",
                "TargetStackObject",
                "FilterStackObject",
                "NumberOfTargetsPredicate",
                "CantBlockTargetEffect",
                "TargetCreaturePermanent",
            ]
        }
    };
    Ok(Some((
        card,
        mapped.iter().map(|name| (*name).to_owned()).collect(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWAT: &str = include_str!("../references/xmage/cards/deflecting-swat/source.java");
    const VIGOR: &str = include_str!("../references/xmage/cards/force-of-vigor/source.java");
    const MALFUNCTION: &str =
        include_str!("../references/xmage/cards/untimely-malfunction/source.java");

    fn swat(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Deflecting Swat", "DeflectingSwat")
    }

    fn vigor(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Force of Vigor", "ForceOfVigor")
    }

    fn malfunction(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Untimely Malfunction", "UntimelyMalfunction")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let swat = swat(SWAT).unwrap();
        assert!(crate::ir::is_deflecting_swat_card(&swat.card));
        assert_eq!(swat.card, *crate::generated::deflecting_swat::definition());
        let vigor = vigor(VIGOR).unwrap();
        assert!(crate::ir::is_force_of_vigor_card(&vigor.card));
        assert_eq!(vigor.card, *crate::generated::force_of_vigor::definition());
        let malfunction = malfunction(MALFUNCTION).unwrap();
        assert!(crate::ir::is_untimely_malfunction_card(&malfunction.card));
        assert_eq!(
            malfunction.card,
            *crate::generated::untimely_malfunction::definition()
        );
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = SWAT.replace(
            "        // You may chose new targets for target spell or ability.\n",
            "        // NumberOfTargetsPredicate NotMyTurnCondition ExileFromHandCost (comment only)\n",
        );
        assert_eq!(
            swat(&commented).unwrap().card,
            *crate::generated::deflecting_swat::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_alt_cost_modal(grip, &characteristics)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<(&str, String)> = vec![
            // Deflecting Swat: condition, alternative cost, target, effect, cost, extra parts.
            (
                "swat",
                edited(
                    SWAT,
                    "new AlternativeCostSourceAbility(null, ControlACommanderCondition.instance)",
                    "new AlternativeCostSourceAbility(new ManaCostsImpl<>(\"{R}\"), ControlACommanderCondition.instance)",
                ),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "ControlACommanderCondition.instance)\n",
                    "ControlACommanderCondition.instance, \"text\")\n",
                ),
            ),
            (
                "swat",
                edited(SWAT, "new TargetStackObject()", "new TargetSpell()"),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "new TargetStackObject()",
                    "new TargetStackObject(0, 2)",
                ),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "new ChooseNewTargetsTargetEffect()",
                    "new ChooseNewTargetsTargetEffect(true, true)",
                ),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "new CardType[]{CardType.INSTANT}, \"{2}{R}\"",
                    "new CardType[]{CardType.INSTANT}, \"{1}{R}\"",
                ),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "new CardType[]{CardType.INSTANT}",
                    "new CardType[]{CardType.SORCERY}",
                ),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "this.getSpellAbility().addEffect(new ChooseNewTargetsTargetEffect());",
                    "this.getSpellAbility().addEffect(new ChooseNewTargetsTargetEffect());\n        this.getSpellAbility().addEffect(new DrawCardSourceControllerEffect(1));",
                ),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "public final class DeflectingSwat extends CardImpl {",
                    "public final class DeflectingSwat extends CardImpl {\n    private int extra = 0;",
                ),
            ),
            (
                "swat",
                edited(
                    SWAT,
                    "import mage.target.TargetStackObject;",
                    "import mage.target.common.TargetStackObject;",
                ),
            ),
            // Force of Vigor: condition, exiled color, cost kind, targets, effect, filters.
            (
                "vigor",
                edited(
                    VIGOR,
                    "NotMyTurnCondition.instance,",
                    "MyTurnCondition.instance,",
                ),
            ),
            (
                "vigor",
                edited(VIGOR, "ObjectColor.GREEN", "ObjectColor.RED"),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "new ExileFromHandCost(new TargetCardInHand(filter))",
                    "new ExileFromHandCost(new TargetCardInHand(2, filter))",
                ),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "new FilterOwnedCard(\"a green card from your hand\")",
                    "new FilterCard(\"a green card from your hand\")",
                ),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "new TargetPermanent(0, 2, filter2, false)",
                    "new TargetPermanent(1, 2, filter2, false)",
                ),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "new TargetPermanent(0, 2, filter2, false)",
                    "new TargetPermanent(0, 3, filter2, false)",
                ),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "new TargetPermanent(0, 2, filter2, false)",
                    "new TargetPermanent(0, 2, filter2, true)",
                ),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "new FilterArtifactOrEnchantmentPermanent(\"artifacts and/or enchantments\")",
                    "new FilterArtifactPermanent(\"artifacts and/or enchantments\")",
                ),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "new DestroyTargetEffect()",
                    "new ExileTargetEffect()",
                ),
            ),
            ("vigor", edited(VIGOR, "\"{2}{G}{G}\"", "\"{3}{G}{G}\"")),
            (
                "vigor",
                edited(
                    VIGOR,
                    "filter.add(new ColorPredicate(ObjectColor.GREEN));",
                    "filter.add(new ColorPredicate(ObjectColor.GREEN));\n        filter.add(CardType.CREATURE.getPredicate());",
                ),
            ),
            (
                "vigor",
                edited(
                    VIGOR,
                    "import mage.abilities.condition.common.NotMyTurnCondition;",
                    "",
                ),
            ),
            // Untimely Malfunction: each mode's effect and target, the single-target filter,
            // the duration, the mode order.
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new TargetArtifactPermanent()",
                    "new TargetEnchantmentPermanent()",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new ChooseNewTargetsTargetEffect(true, true)",
                    "new ChooseNewTargetsTargetEffect()",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new NumberOfTargetsPredicate(1)",
                    "new NumberOfTargetsPredicate(2)",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new TargetStackObject(filter)",
                    "new TargetStackObject()",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new CantBlockTargetEffect(Duration.EndOfTurn)",
                    "new CantBlockTargetEffect(Duration.EndOfCombat)",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new TargetCreaturePermanent(1, 2)",
                    "new TargetCreaturePermanent(1, 3)",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new TargetCreaturePermanent(1, 2)",
                    "new TargetCreaturePermanent()",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "new CantBlockTargetEffect(Duration.EndOfTurn)",
                    "new CantAttackTargetEffect(Duration.EndOfTurn)",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "        this.getSpellAbility().addEffect(new DestroyTargetEffect());\n        this.getSpellAbility().addTarget(new TargetArtifactPermanent());\n",
                    "        this.getSpellAbility().addTarget(new TargetArtifactPermanent());\n        this.getSpellAbility().addEffect(new DestroyTargetEffect());\n",
                ),
            ),
            ("malfunction", edited(MALFUNCTION, "\"{1}{R}\"", "\"{R}\"")),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "import mage.filter.predicate.other.NumberOfTargetsPredicate;",
                    "",
                ),
            ),
            (
                "malfunction",
                edited(
                    MALFUNCTION,
                    "filter.add(new NumberOfTargetsPredicate(1));",
                    "filter.add(new NumberOfTargetsPredicate(1));\n        filter.add(TargetController.OPPONENT.getControllerPredicate());",
                ),
            ),
        ];
        for (index, (card, source)) in cases.into_iter().enumerate() {
            let result = match card {
                "swat" => swat(&source),
                "vigor" => vigor(&source),
                _ => malfunction(&source),
            };
            assert!(result.is_err(), "case {index}: {card} accepted:\n{source}");
        }
    }
}
