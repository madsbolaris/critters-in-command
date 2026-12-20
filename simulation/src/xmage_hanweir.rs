//! Exact-shape extraction of Hanweir Battlements at the pinned XMage commit. Every statement of
//! the primary constructor must match, in order, its expected statement template token for
//! token (see `xmage_sokenzan_utopia_rex::match_template`); the imports the semantics depend
//! on must be present, the card must declare exactly its own class, it must have no members
//! before the constructor, and the parsed card must match `ir::is_hanweir_battlements_card`,
//! or extraction fails closed.
//!
//! - `meldsWithClazz = HanweirGarrison.class`, `meldsToClazz =
//!   HanweirTheWrithingTownship.class` (meld pairing metadata, carried by the meld effect's
//!   names);
//! - `ColorlessManaAbility` (`{T}: Add {C}`);
//! - `SimpleActivatedAbility(new GainAbilityTargetEffect(HasteAbility.getInstance(),
//!   Duration.EndOfTurn), new ManaCostsImpl<>("{R}"))` with `addCost(new TapSourceCost())` and
//!   `addTarget(new TargetCreaturePermanent())`;
//! - `SimpleActivatedAbility(new MeldEffect("Hanweir Garrison", "Hanweir, the Writhing
//!   Township").setText(...), new ManaCostsImpl<>("{3}{R}{R}"))` with `addCost(new
//!   TapSourceCost())` (the `setText` is cosmetic rules text, matched verbatim).
//!
//! Claimed by the class name `HanweirBattlements`, so any deviation fails closed; every other
//! source is not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Cost, Duration, Effect, Keyword, ManaSymbol,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

const IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.common.MeldEffect",
    "mage.abilities.effects.common.continuous.GainAbilityTargetEffect",
    "mage.abilities.keyword.HasteAbility",
    "mage.abilities.mana.ColorlessManaAbility",
    "mage.constants.CardType",
    "mage.constants.Duration",
    "mage.target.common.TargetCreaturePermanent",
];

const STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.LAND}, "")"#,
    "this.meldsWithClazz = mage.cards.h.HanweirGarrison.class",
    "this.meldsToClazz = mage.cards.h.HanweirTheWrithingTownship.class",
    "this.addAbility(new ColorlessManaAbility())",
    r#"Ability ability = new SimpleActivatedAbility(new GainAbilityTargetEffect(HasteAbility.getInstance(), Duration.EndOfTurn), new ManaCostsImpl<>("{R}"))"#,
    "ability.addCost(new TapSourceCost())",
    "ability.addTarget(new TargetCreaturePermanent())",
    "this.addAbility(ability)",
    r#"ability = new SimpleActivatedAbility(new MeldEffect("Hanweir Garrison", "Hanweir, the Writhing Township").setText("if you both own and control {this} and a creature named Hanweir Garrison, " + "exile them, then meld them into Hanweir, the Writhing Township"), new ManaCostsImpl<>("{3}{R}{R}"))"#,
    "ability.addCost(new TapSourceCost())",
    "this.addAbility(ability)",
];

fn abilities() -> Vec<Ability> {
    vec![
        Ability {
            kind: AbilityKind::Mana,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![Effect::AddMana {
                mana: ManaSymbol::Colorless,
                amount: 1,
            }],
        },
        Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::Composite(vec![Cost::Mana(vec![ManaSymbol::Red]), Cost::TapSource]),
            targets: vec![crate::ir::creature_permanent_target()],
            effects: vec![Effect::GainAbilityTarget {
                keyword: Keyword::Haste,
                duration: Duration::EndOfTurn,
            }],
        },
        Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::Composite(vec![
                Cost::Mana(vec![
                    ManaSymbol::Generic(3),
                    ManaSymbol::Red,
                    ManaSymbol::Red,
                ]),
                Cost::TapSource,
            ]),
            targets: vec![],
            effects: vec![Effect::MeldSourceWith {
                partner: crate::ir::HANWEIR_MELD_PARTNER.into(),
                melded: crate::ir::HANWEIR_MELDED.into(),
            }],
        },
    ]
}

/// Extract Hanweir Battlements; `Ok(None)` if the card class is not `HanweirBattlements`, an
/// error for any deviation from the exact shape.
pub fn extract_hanweir(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let Ok(class) = card_class(source) else {
        return Ok(None);
    };
    if class != "HanweirBattlements" {
        return Ok(None);
    }
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    if statements.len() != STATEMENTS.len() {
        bail!(
            "unmapped Hanweir Battlements constructor: expected exactly {} statements in order, found {}",
            STATEMENTS.len(),
            statements.len()
        );
    }
    for (statement, template) in statements.iter().zip(STATEMENTS) {
        match match_template(statement.trim(), template)? {
            Some(captures) if captures.is_empty() => {}
            _ => bail!(
                "unmapped Hanweir Battlements statement (expected `{template}`): {}",
                statement.trim()
            ),
        }
    }
    for import in IMPORTS {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let stripped = strip_comments(source);
    let declared = java_tokens(&stripped)?
        .iter()
        .filter(|token| *token == "class")
        .count();
    // `class` appears once for the declaration and twice as the `.class` literals of the
    // meld pairing.
    if declared != 3 {
        bail!(
            "unmapped class declarations: expected 1 declaration and 2 meld class literals, found {declared} `class` tokens"
        );
    }
    if !java_tokens(&members_before_constructor(source, &class)?)?.is_empty() {
        bail!("unmapped Hanweir Battlements class members before its constructor");
    }
    let mut card = characteristics.clone();
    card.abilities = abilities();
    if !crate::ir::is_hanweir_battlements_card(&card) {
        bail!("unmapped Hanweir Battlements card shape");
    }
    Ok(Some((
        card,
        [
            "ColorlessManaAbility",
            "SimpleActivatedAbility",
            "GainAbilityTargetEffect",
            "HasteAbility",
            "ManaCostsImpl",
            "TapSourceCost",
            "TargetCreaturePermanent",
            "MeldEffect",
        ]
        .iter()
        .map(|name| (*name).to_owned())
        .collect(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = include_str!("../references/xmage/cards/hanweir-battlements/source.java");

    fn extract(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Hanweir Battlements", "HanweirBattlements")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_source_extracts_exactly() {
        let extraction = extract(SOURCE).unwrap();
        assert!(crate::ir::is_hanweir_battlements_card(&extraction.card));
        assert_eq!(
            extraction.card,
            *crate::generated::hanweir_battlements::definition()
        );
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            SOURCE,
            "        this.addAbility(new ColorlessManaAbility());",
            "        // TrampleAbility.getInstance() (comment only)\n        this.addAbility(new ColorlessManaAbility());",
        );
        assert_eq!(
            extract(&commented).unwrap().card,
            *crate::generated::hanweir_battlements::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(extract_hanweir(grip, &characteristics).unwrap().is_none());
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<String> = vec![
            edited(SOURCE, "new ColorlessManaAbility()", "new RedManaAbility()"),
            edited(
                SOURCE,
                "HasteAbility.getInstance()",
                "TrampleAbility.getInstance()",
            ),
            edited(SOURCE, "Duration.EndOfTurn", "Duration.WhileOnBattlefield"),
            edited(SOURCE, "\"{R}\"", "\"{1}{R}\""),
            edited(SOURCE, "\"{3}{R}{R}\"", "\"{2}{R}{R}\""),
            edited(
                SOURCE,
                "new TargetCreaturePermanent()",
                "new TargetPermanent()",
            ),
            edited(
                SOURCE,
                "\"Hanweir Garrison\", \"Hanweir",
                "\"Other Garrison\", \"Hanweir",
            ),
            edited(
                SOURCE,
                "new MeldEffect(\"Hanweir Garrison\", \"Hanweir, the Writhing Township\")",
                "new MeldEffect(\"Hanweir Garrison\", \"Hanweir, the Writhing Township\", true)",
            ),
            edited(
                SOURCE,
                "this.meldsWithClazz = mage.cards.h.HanweirGarrison.class;",
                "this.meldsWithClazz = mage.cards.g.GiselaTheBrokenBlade.class;",
            ),
            edited(
                SOURCE,
                "        this.meldsToClazz = mage.cards.h.HanweirTheWrithingTownship.class;\n",
                "",
            ),
            {
                // The meld ability without its `{T}` cost (the last `addCost`).
                let at = SOURCE
                    .rfind("        ability.addCost(new TapSourceCost());\n")
                    .unwrap();
                let mut source = SOURCE.to_owned();
                source.replace_range(
                    at..at + "        ability.addCost(new TapSourceCost());\n".len(),
                    "",
                );
                source
            },
            edited(
                SOURCE,
                "new CardType[]{CardType.LAND}",
                "new CardType[]{CardType.ARTIFACT, CardType.LAND}",
            ),
            edited(
                SOURCE,
                "public final class HanweirBattlements extends CardImpl {",
                "public final class HanweirBattlements extends CardImpl {\n    private int extra = 0;",
            ),
            edited(
                SOURCE,
                "import mage.abilities.effects.common.MeldEffect;",
                "",
            ),
            format!("{SOURCE}\nclass Extra {{}}\n"),
        ];
        for (index, source) in cases.into_iter().enumerate() {
            assert!(
                extract(&source).is_err(),
                "case {index} accepted:\n{source}"
            );
        }
    }
}
