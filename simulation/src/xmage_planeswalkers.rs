//! Exact-shape extraction of the supported planeswalkers at the pinned XMage commit. Every
//! statement of the primary constructor must match, in order, its expected statement template
//! token for token (see `xmage_sokenzan_utopia_rex::match_template`); the imports the
//! semantics depend on must be present, the class members before the constructor (static
//! filters and their predicate registration) must match the pinned source token for token
//! (comments aside), and the parsed card must match `ir::is_planeswalker_card`, or extraction
//! fails closed.
//!
//! - Sarkhan Unbroken (`SarkhanUnbroken`): `setStartingLoyalty(4)`;
//!   `LoyaltyAbility(new DrawCardSourceControllerEffect(1), 1)` +
//!   `addEffect(new AddManaOfAnyColorEffect().concatBy(", then"))` (the concatenation only
//!   changes rules text); `LoyaltyAbility(new CreateTokenEffect(new DragonToken(), 1), -2)`;
//!   `LoyaltyAbility(new SearchLibraryPutInPlayEffect(new TargetCardInLibrary(0,
//!   Integer.MAX_VALUE, dragonFilter)), -8)` with `dragonFilter` a `FilterCard` whose only
//!   predicate is `SubType.DRAGON.getPredicate()`.
//!
//! Claimed by the class name, so any deviation fails closed; every other source is not
//! claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{CardDefinition, Effect, TokenDefinition};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

const SARKHAN_IMPORTS: &[&str] = &[
    "mage.abilities.LoyaltyAbility",
    "mage.abilities.effects.common.CreateTokenEffect",
    "mage.abilities.effects.common.DrawCardSourceControllerEffect",
    "mage.abilities.effects.common.search.SearchLibraryPutInPlayEffect",
    "mage.abilities.effects.mana.AddManaOfAnyColorEffect",
    "mage.constants.CardType",
    "mage.constants.SubType",
    "mage.constants.SuperType",
    "mage.filter.FilterCard",
    "mage.game.permanent.token.DragonToken",
    "mage.target.common.TargetCardInLibrary",
];

const SARKHAN_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.PLANESWALKER}, "{2}{G}{U}{R}")"#,
    "this.supertype.add(SuperType.LEGENDARY)",
    "this.subtype.add(SubType.SARKHAN)",
    "this.setStartingLoyalty(4)",
    "LoyaltyAbility loyaltyAbility = new LoyaltyAbility(new DrawCardSourceControllerEffect(1), 1)",
    r#"loyaltyAbility.addEffect(new AddManaOfAnyColorEffect().concatBy(", then"))"#,
    "this.addAbility(loyaltyAbility)",
    "this.addAbility(new LoyaltyAbility(new CreateTokenEffect(new DragonToken(), 1), -2))",
    "this.addAbility(new LoyaltyAbility(new SearchLibraryPutInPlayEffect(new TargetCardInLibrary(0, Integer.MAX_VALUE, dragonFilter)), -8))",
];

/// The class members before the constructor, verbatim from the pinned source.
const SARKHAN_MEMBERS: &str = r#"
    private static final FilterCard dragonFilter = new FilterCard("Dragon creature cards");

    static {
        dragonFilter.add(SubType.DRAGON.getPredicate());
    }
"#;

fn sarkhan_abilities() -> Vec<crate::ir::Ability> {
    use crate::ir::{loyalty_ability, sarkhan_unbroken_dragon_search, starting_loyalty_ability};
    vec![
        starting_loyalty_ability(4),
        loyalty_ability(
            1,
            vec![
                Effect::DrawCards { amount: 1 },
                Effect::AddManaAnyColor { amount: 1 },
            ],
        ),
        loyalty_ability(
            -2,
            vec![Effect::CreateToken {
                token: TokenDefinition::dragon_4_4_flying(),
                amount: 1,
            }],
        ),
        loyalty_ability(-8, vec![sarkhan_unbroken_dragon_search()]),
    ]
}

/// Extract a supported planeswalker; `Ok(None)` if the card class is not one, an error for
/// any deviation from its exact shape.
pub fn extract_planeswalker(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let Ok(class) = card_class(source) else {
        return Ok(None);
    };
    if class != "SarkhanUnbroken" {
        return Ok(None);
    }
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    if statements.len() != SARKHAN_STATEMENTS.len() {
        bail!(
            "unmapped Sarkhan Unbroken constructor: expected exactly {} statements in order, found {}",
            SARKHAN_STATEMENTS.len(),
            statements.len()
        );
    }
    for (statement, template) in statements.iter().zip(SARKHAN_STATEMENTS) {
        match match_template(statement.trim(), template)? {
            Some(captures) if captures.is_empty() => {}
            _ => bail!(
                "unmapped Sarkhan Unbroken statement (expected `{template}`): {}",
                statement.trim()
            ),
        }
    }
    for import in SARKHAN_IMPORTS {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    if java_tokens(&members_before_constructor(source, &class)?)? != java_tokens(SARKHAN_MEMBERS)? {
        bail!("unmapped Sarkhan Unbroken class members before its constructor");
    }
    let tokens = java_tokens(&strip_comments(source))?;
    let classes = tokens.iter().filter(|token| *token == "class").count();
    let enums = tokens.iter().filter(|token| *token == "enum").count();
    if classes != 1 || enums != 0 {
        bail!(
            "unmapped type declarations: expected 1 class and no enum, found {classes} and {enums}"
        );
    }
    let mut card = characteristics.clone();
    card.abilities = sarkhan_abilities();
    if !crate::ir::is_sarkhan_unbroken_card(&card) {
        bail!("unmapped Sarkhan Unbroken card shape");
    }
    Ok(Some((
        card,
        [
            "LoyaltyAbility",
            "DrawCardSourceControllerEffect",
            "AddManaOfAnyColorEffect",
            "CreateTokenEffect",
            "DragonToken",
            "SearchLibraryPutInPlayEffect",
            "TargetCardInLibrary",
            "FilterCard",
        ]
        .iter()
        .map(|name| (*name).to_owned())
        .collect(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = include_str!("../references/xmage/cards/sarkhan-unbroken/source.java");

    fn extract(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Sarkhan Unbroken", "SarkhanUnbroken")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_source_extracts_exactly() {
        let extraction = extract(SOURCE).unwrap();
        assert!(crate::ir::is_sarkhan_unbroken_card(&extraction.card));
        assert_eq!(
            extraction.card,
            *crate::generated::sarkhan_unbroken::definition()
        );
        assert_eq!(crate::ir::starting_loyalty(&extraction.card), Some(4));
    }

    #[test]
    fn deviations_fail_closed() {
        for (from, to) in [
            ("this.setStartingLoyalty(4);", "this.setStartingLoyalty(5);"),
            (
                "new DrawCardSourceControllerEffect(1), 1)",
                "new DrawCardSourceControllerEffect(2), 1)",
            ),
            (
                "new DrawCardSourceControllerEffect(1), 1)",
                "new DrawCardSourceControllerEffect(1), 2)",
            ),
            ("new DragonToken(), 1), -2)", "new DragonToken(), 2), -2)"),
            ("new DragonToken(), 1), -2)", "new DragonToken(), 1), -3)"),
            ("dragonFilter)), -8)", "dragonFilter)), -7)"),
            (
                "TargetCardInLibrary(0, Integer.MAX_VALUE",
                "TargetCardInLibrary(1, Integer.MAX_VALUE",
            ),
            (
                "SubType.DRAGON.getPredicate()",
                "SubType.GOBLIN.getPredicate()",
            ),
            (
                "new SearchLibraryPutInPlayEffect(new TargetCardInLibrary(0, Integer.MAX_VALUE, dragonFilter))",
                "new SearchLibraryPutInPlayEffect(new TargetCardInLibrary(0, Integer.MAX_VALUE, dragonFilter), true)",
            ),
            (
                "loyaltyAbility.addEffect(new AddManaOfAnyColorEffect().concatBy(\", then\"));",
                "",
            ),
            (
                "import mage.game.permanent.token.DragonToken;",
                "import mage.game.permanent.token.DragonTokenGold;",
            ),
        ] {
            let source = edited(SOURCE, from, to);
            assert!(extract(&source).is_err(), "accepted {from} -> {to}");
        }
    }

    #[test]
    fn other_planeswalkers_fail_closed() {
        let mut card = crate::generated::sarkhan_unbroken::definition().clone();
        card.name = "Sarkhan Rebroken".into();
        assert!(card.validate().is_err());
        let mut card = crate::generated::sarkhan_unbroken::definition().clone();
        card.abilities.pop();
        assert!(card.validate().is_err());
    }
}
