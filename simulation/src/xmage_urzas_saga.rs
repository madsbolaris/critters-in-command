//! Exact-shape extraction of Urza's Saga at the pinned XMage commit. Every statement of the
//! primary constructor must match, in order, its expected statement template token for token
//! (see `xmage_sokenzan_utopia_rex::match_template`); the imports the semantics depend on must
//! be present, the class members before the constructor (the static filter and its predicate
//! registration) and the card-local predicate enum must match the pinned source token for
//! token (comments aside), and the parsed card must match `ir::is_urzas_saga_card`, or
//! extraction fails closed.
//!
//! - `SagaAbility(this)`: three chapters; a lore counter as it enters and after its
//!   controller's draw step; sacrificed after chapter III;
//! - chapter I: `GainAbilitySourceEffect(new ColorlessManaAbility(), Duration.Custom)`;
//! - chapter II: `GainAbilitySourceEffect(ability, Duration.Custom)` where `ability` is
//!   `SimpleActivatedAbility(new CreateTokenEffect(new KarnConstructToken()), new
//!   GenericManaCost(2))` + `TapSourceCost`;
//! - chapter III: `SearchLibraryPutInPlayEffect(new TargetCardInLibrary(filter))`, `filter` an
//!   artifact card whose joined mana cost symbols are exactly "{0}" or "{1}"
//!   (`UrzasSagaPredicate`).
//!
//! Claimed by the class name `UrzasSaga`, so any deviation fails closed; every other source is
//! not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Cost, Effect, Trigger, TriggerEvent, TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

const IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.SagaAbility",
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.GenericManaCost",
    "mage.abilities.effects.common.CreateTokenEffect",
    "mage.abilities.effects.common.continuous.GainAbilitySourceEffect",
    "mage.abilities.effects.common.search.SearchLibraryPutInPlayEffect",
    "mage.abilities.mana.ColorlessManaAbility",
    "mage.cards.Card",
    "mage.constants.CardType",
    "mage.constants.Duration",
    "mage.constants.SagaChapter",
    "mage.constants.SubType",
    "mage.filter.FilterCard",
    "mage.filter.common.FilterArtifactCard",
    "mage.filter.predicate.Predicate",
    "mage.game.Game",
    "mage.game.permanent.token.KarnConstructToken",
    "mage.target.common.TargetCardInLibrary",
    "java.util.Arrays",
    "java.util.List",
];

const STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ENCHANTMENT, CardType.LAND}, "")"#,
    "this.subtype.add(SubType.URZAS)",
    "this.subtype.add(SubType.SAGA)",
    "SagaAbility sagaAbility = new SagaAbility(this)",
    r#"sagaAbility.addChapterEffect(this, SagaChapter.CHAPTER_I, new GainAbilitySourceEffect(new ColorlessManaAbility(), Duration.Custom).setText("{this} gains \"{T}: Add {C}.\""))"#,
    "Ability ability = new SimpleActivatedAbility(new CreateTokenEffect(new KarnConstructToken()), new GenericManaCost(2))",
    "ability.addCost(new TapSourceCost())",
    r#"sagaAbility.addChapterEffect(this, SagaChapter.CHAPTER_II, new GainAbilitySourceEffect(ability, Duration.Custom).setText("{this} gains \"{2}, {T}: Create a 0/0 colorless Construct artifact creature token with " + "'This creature gets +1/+1 for each artifact you control.'\""))"#,
    "sagaAbility.addChapterEffect(this, SagaChapter.CHAPTER_III, new SearchLibraryPutInPlayEffect(new TargetCardInLibrary(filter)))",
    "this.addAbility(sagaAbility)",
];

/// The class members before the constructor, verbatim from the pinned source.
const MEMBERS: &str = r#"
    private static final FilterCard filter = new FilterArtifactCard("artifact card with mana cost {0} or {1}");

    static {
        filter.add(UrzasSagaPredicate.instance);
    }
"#;

/// The card-local predicate, verbatim from the pinned source.
const PREDICATE: &str = r#"
enum UrzasSagaPredicate implements Predicate<Card> {
    instance;

    private static final List<String> costs = Arrays.asList("{0}", "{1}");

    @Override
    public boolean apply(Card input, Game game) {
        return costs.contains(String.join("", input.getManaCostSymbols()));
    }
}
"#;

fn chapter(chapter: u8, effect: Effect) -> Ability {
    Ability {
        kind: AbilityKind::Triggered,
        trigger: Some(Trigger {
            event: TriggerEvent::SagaChapter { chapter },
            condition: None,
            scope: TriggerScope::Controller,
        }),
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![effect],
    }
}

fn abilities() -> Vec<Ability> {
    vec![
        Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::SagaLoreCounters { final_chapter: 3 }],
        },
        chapter(
            1,
            Effect::SourceGainsAbility {
                ability: Box::new(crate::ir::urzas_saga_mana_ability()),
            },
        ),
        chapter(
            2,
            Effect::SourceGainsAbility {
                ability: Box::new(crate::ir::urzas_saga_construct_ability()),
            },
        ),
        chapter(
            3,
            Effect::SearchLibraryPutArtifactWithManaCost {
                costs: crate::ir::urzas_saga_search_costs(),
            },
        ),
    ]
}

/// Extract Urza's Saga; `Ok(None)` if the card class is not `UrzasSaga`, an error for any
/// deviation from the exact shape.
pub fn extract_urzas_saga(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let Ok(class) = card_class(source) else {
        return Ok(None);
    };
    if class != "UrzasSaga" {
        return Ok(None);
    }
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    if statements.len() != STATEMENTS.len() {
        bail!(
            "unmapped Urza's Saga constructor: expected exactly {} statements in order, found {}",
            STATEMENTS.len(),
            statements.len()
        );
    }
    for (statement, template) in statements.iter().zip(STATEMENTS) {
        match match_template(statement.trim(), template)? {
            Some(captures) if captures.is_empty() => {}
            _ => bail!(
                "unmapped Urza's Saga statement (expected `{template}`): {}",
                statement.trim()
            ),
        }
    }
    for import in IMPORTS {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    if java_tokens(&members_before_constructor(source, &class)?)? != java_tokens(MEMBERS)? {
        bail!("unmapped Urza's Saga class members before its constructor");
    }
    let stripped = strip_comments(source);
    let Some(predicate) = stripped.find("enum UrzasSagaPredicate") else {
        bail!("missing card-local UrzasSagaPredicate");
    };
    if java_tokens(&stripped[predicate..])? != java_tokens(PREDICATE)? {
        bail!("unmapped Urza's Saga card-local predicate");
    }
    let tokens = java_tokens(&stripped)?;
    let classes = tokens.iter().filter(|token| *token == "class").count();
    let enums = tokens.iter().filter(|token| *token == "enum").count();
    if classes != 1 || enums != 1 {
        bail!(
            "unmapped type declarations: expected 1 class and 1 enum, found {classes} and {enums}"
        );
    }
    let mut card = characteristics.clone();
    card.abilities = abilities();
    if !crate::ir::is_urzas_saga_card(&card) {
        bail!("unmapped Urza's Saga card shape");
    }
    Ok(Some((
        card,
        [
            "SagaAbility",
            "GainAbilitySourceEffect",
            "ColorlessManaAbility",
            "SimpleActivatedAbility",
            "CreateTokenEffect",
            "KarnConstructToken",
            "GenericManaCost",
            "TapSourceCost",
            "SearchLibraryPutInPlayEffect",
            "TargetCardInLibrary",
            "FilterArtifactCard",
        ]
        .iter()
        .map(|name| (*name).to_owned())
        .collect(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = include_str!("../references/xmage/cards/urzas-saga/source.java");

    fn extract(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Urza's Saga", "UrzasSaga")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_source_extracts_exactly() {
        let extraction = extract(SOURCE).unwrap();
        assert!(crate::ir::is_urzas_saga_card(&extraction.card));
        assert_eq!(extraction.card, *crate::generated::urzas_saga::definition());
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            SOURCE,
            "        this.addAbility(sagaAbility);",
            "        // TrampleAbility.getInstance() (comment only)\n        this.addAbility(sagaAbility);",
        );
        assert_eq!(
            extract(&commented).unwrap().card,
            *crate::generated::urzas_saga::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_urzas_saga(grip, &characteristics)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<String> = vec![
            edited(
                SOURCE,
                "new SagaAbility(this)",
                "new SagaAbility(this, SagaChapter.CHAPTER_IV)",
            ),
            edited(
                SOURCE,
                "new ColorlessManaAbility(), Duration.Custom",
                "new RedManaAbility(), Duration.Custom",
            ),
            edited(SOURCE, "new GenericManaCost(2)", "new GenericManaCost(1)"),
            edited(SOURCE, "new KarnConstructToken()", "new GolemToken()"),
            edited(
                SOURCE,
                "        ability.addCost(new TapSourceCost());\n",
                "",
            ),
            edited(
                SOURCE,
                "SagaChapter.CHAPTER_III,",
                "SagaChapter.CHAPTER_II,",
            ),
            edited(
                SOURCE,
                "new GainAbilitySourceEffect(\n                        ability, Duration.Custom",
                "new GainAbilitySourceEffect(\n                        ability, Duration.EndOfTurn",
            ),
            edited(
                SOURCE,
                "Arrays.asList(\"{0}\", \"{1}\")",
                "Arrays.asList(\"{0}\", \"{1}\", \"{2}\")",
            ),
            edited(SOURCE, "new FilterArtifactCard(", "new FilterCard("),
            edited(SOURCE, "filter.add(UrzasSagaPredicate.instance);", ""),
            edited(SOURCE, "this.subtype.add(SubType.URZAS);", ""),
            edited(
                SOURCE,
                "new SearchLibraryPutInPlayEffect(new TargetCardInLibrary(filter))",
                "new SearchLibraryPutInPlayEffect(new TargetCardInLibrary(filter), true)",
            ),
            edited(
                SOURCE,
                "import mage.game.permanent.token.KarnConstructToken;",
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
