//! Exact-shape extraction of Belbe's Portal, Moonsilver Key, and Mystic Forge at the pinned
//! XMage commit. Every statement of the primary constructor must match, in order, the card's
//! expected statement template token for token (see `xmage_sokenzan_utopia_rex::match_template`);
//! the imports the semantics depend on must be present, the class members before the
//! constructor (the static filters) and any card-local predicate must equal the pinned ones
//! token for token, the source must declare no other class or enum, and the parsed card must
//! match its exact IR shape, or extraction fails closed.
//!
//! - Belbe's Portal (`ir::is_belbes_portal_card`): `AsEntersBattlefieldAbility(new
//!   ChooseCreatureTypeEffect(Outcome.PutCreatureInPlay))`, then `{3}, {T}:` with
//!   `PutCardFromHandOntoBattlefieldEffect(FilterCreatureCard + ChosenSubtypePredicate.TRUE)`.
//! - Moonsilver Key (`ir::is_moonsilver_key_card`): `{1}, {T}, sacrifice:` with
//!   `SearchLibraryPutInHandEffect(new TargetCardInLibrary(filter), true)` whose static filter
//!   holds only the card-local `MoonsilverKeyPredicate` (`MOONSILVER_PREDICATE`: a basic land,
//!   or an artifact with a mana ability).
//! - Mystic Forge (`ir::is_mystic_forge_card`): `LookAtTopCardOfLibraryAnyTimeEffect`,
//!   `PlayFromTopOfLibraryEffect(FilterNonlandCard + (ColorlessPredicate OR artifact))`, then
//!   `{T}, Pay 1 life:` with `ExileCardsFromTopOfLibraryControllerEffect(1)`.
//!
//! A source naming none of the three markers is not claimed (`Ok(None)`).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};

use crate::ir::{Ability, AbilityKind, CardDefinition, Cost, Effect, ManaSymbol};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

const PORTAL_MARKER: &str = "ChosenSubtypePredicate";
const KEY_MARKER: &str = "MoonsilverKeyPredicate";
const FORGE_MARKER: &str = "PlayFromTopOfLibraryEffect";

pub(crate) const MOONSILVER_PREDICATE: &str = r#"enum MoonsilverKeyPredicate implements Predicate<Card> {
    instance;

    @Override
    public boolean apply(Card input, Game game) {
        if (input.isLand(game) && input.isBasic(game)) {
            return true;
        }
        return input.isArtifact(game)
                && input
                .getAbilities(game)
                .stream()
                .anyMatch(ManaAbility.class::isInstance);
    }
}"#;

const KEY_MEMBERS: &str = r#"
    private static final FilterCard filter
            = new FilterCard("an artifact card with a mana ability or a basic land card");

    static {
        filter.add(MoonsilverKeyPredicate.instance);
    }
"#;

const FORGE_MEMBERS: &str = r#"
    private static final FilterCard filter = new FilterNonlandCard("cast artifact spells and colorless spells");

    static {
        filter.add(Predicates.or(
                ColorlessPredicate.instance,
                CardType.ARTIFACT.getPredicate()
        ));
    }
"#;

const PORTAL_IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.AsEntersBattlefieldAbility",
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.common.ChooseCreatureTypeEffect",
    "mage.abilities.effects.common.PutCardFromHandOntoBattlefieldEffect",
    "mage.constants.CardType",
    "mage.constants.Outcome",
    "mage.filter.common.FilterCreatureCard",
    "mage.filter.predicate.mageobject.ChosenSubtypePredicate",
];

const KEY_IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.costs.common.SacrificeSourceCost",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.GenericManaCost",
    "mage.abilities.effects.common.search.SearchLibraryPutInHandEffect",
    "mage.abilities.mana.ManaAbility",
    "mage.cards.Card",
    "mage.constants.CardType",
    "mage.filter.FilterCard",
    "mage.filter.predicate.Predicate",
    "mage.game.Game",
    "mage.target.common.TargetCardInLibrary",
];

const FORGE_IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.common.SimpleStaticAbility",
    "mage.abilities.costs.common.PayLifeCost",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.effects.common.ExileCardsFromTopOfLibraryControllerEffect",
    "mage.abilities.effects.common.continuous.LookAtTopCardOfLibraryAnyTimeEffect",
    "mage.abilities.effects.common.continuous.PlayFromTopOfLibraryEffect",
    "mage.constants.CardType",
    "mage.filter.FilterCard",
    "mage.filter.common.FilterNonlandCard",
    "mage.filter.predicate.Predicates",
    "mage.filter.predicate.mageobject.ColorlessPredicate",
];

const PORTAL_STATEMENTS: &[&str] = &[
    r#"super(ownerId,setInfo,new CardType[]{CardType.ARTIFACT},"{5}")"#,
    "this.addAbility(new AsEntersBattlefieldAbility(new ChooseCreatureTypeEffect(Outcome.PutCreatureInPlay)))",
    r#"FilterCreatureCard filter = new FilterCreatureCard("a creature card of the chosen type")"#,
    "filter.add(ChosenSubtypePredicate.TRUE)",
    r#"Ability ability = new SimpleActivatedAbility(new PutCardFromHandOntoBattlefieldEffect(filter), new ManaCostsImpl<>("{3}"))"#,
    "ability.addCost(new TapSourceCost())",
    "this.addAbility(ability)",
];

const KEY_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{2}")"#,
    "Ability ability = new SimpleActivatedAbility(new SearchLibraryPutInHandEffect(new TargetCardInLibrary(filter), true), new GenericManaCost(1))",
    "ability.addCost(new TapSourceCost())",
    "ability.addCost(new SacrificeSourceCost())",
    "this.addAbility(ability)",
];

const FORGE_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{4}")"#,
    "this.addAbility(new SimpleStaticAbility(new LookAtTopCardOfLibraryAnyTimeEffect()))",
    "this.addAbility(new SimpleStaticAbility(new PlayFromTopOfLibraryEffect(filter)))",
    "Ability ability = new SimpleActivatedAbility(new ExileCardsFromTopOfLibraryControllerEffect(1), new TapSourceCost())",
    "ability.addCost(new PayLifeCost(1))",
    "this.addAbility(ability)",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Portal,
    Key,
    Forge,
}

fn ability(kind: AbilityKind, cost: Cost, effect: Effect) -> Ability {
    Ability {
        kind,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects: vec![effect],
    }
}

fn static_ability(effect: Effect) -> Ability {
    ability(AbilityKind::Static, Cost::None, effect)
}

/// The comment-stripped source from the card-local `enum name` declaration to its closing
/// brace.
fn local_enum(source: &str, name: &str) -> Result<String> {
    let stripped = strip_comments(source);
    let declaration = format!("enum {name} ");
    let found: Vec<_> = stripped.match_indices(&declaration).collect();
    let [(start, _)] = found.as_slice() else {
        bail!(
            "expected exactly one local enum {name}, found {}",
            found.len()
        );
    };
    let rest = &stripped[*start..];
    let open = rest
        .find('{')
        .with_context(|| format!("unterminated local enum {name}"))?;
    let mut depth = 0usize;
    for (offset, character) in rest[open..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(rest[..open + offset + 1].to_owned());
                }
            }
            _ => {}
        }
    }
    bail!("unterminated local enum {name}")
}

/// Extract Belbe's Portal, Moonsilver Key, or Mystic Forge; `Ok(None)` if the source names
/// none of their markers, an error for any deviation from the exact shapes.
pub fn extract_portal_key_forge(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let stripped = strip_comments(source);
    let markers = [
        (PORTAL_MARKER, Shape::Portal),
        (KEY_MARKER, Shape::Key),
        (FORGE_MARKER, Shape::Forge),
    ];
    let claimed: Vec<Shape> = markers
        .iter()
        .filter(|(marker, _)| stripped.contains(marker))
        .map(|(_, shape)| *shape)
        .collect();
    let shape = match claimed.as_slice() {
        [] => return Ok(None),
        [shape] => *shape,
        _ => bail!(
            "unmapped combination of Belbe's Portal's, Moonsilver Key's, and Mystic Forge's statements"
        ),
    };
    let body = strip_comments(primary_constructor_body(source)?);
    let (templates, imports, members) = match shape {
        Shape::Portal => (PORTAL_STATEMENTS, PORTAL_IMPORTS, ""),
        Shape::Key => (KEY_STATEMENTS, KEY_IMPORTS, KEY_MEMBERS),
        Shape::Forge => (FORGE_STATEMENTS, FORGE_IMPORTS, FORGE_MEMBERS),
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
    for import in imports {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let class = card_class(source)?;
    if java_tokens(&members_before_constructor(source, &class)?)? != java_tokens(members)? {
        bail!("unmapped {shape:?} class members before its constructor");
    }
    let tokens = java_tokens(&stripped)?;
    // `ManaAbility.class` (a class literal) is not a declaration.
    let declarations = |keyword: &str| {
        tokens
            .iter()
            .enumerate()
            .filter(|(index, token)| *token == keyword && (*index == 0 || tokens[index - 1] != "."))
            .count()
    };
    let classes = declarations("class");
    let enums = declarations("enum");
    let expected_enums = usize::from(shape == Shape::Key);
    if classes != 1 || enums != expected_enums {
        bail!(
            "unmapped {shape:?} declarations: expected 1 class and {expected_enums} enum, found {classes} and {enums}"
        );
    }
    if shape == Shape::Key
        && java_tokens(&local_enum(source, KEY_MARKER)?)? != java_tokens(MOONSILVER_PREDICATE)?
    {
        bail!("unmapped semantics in local enum {KEY_MARKER}");
    }

    let mut card = characteristics.clone();
    let mapped: &[&str] = match shape {
        Shape::Portal => {
            card.abilities = vec![
                static_ability(Effect::ChooseCreatureTypeAsEnters),
                ability(
                    AbilityKind::Activated,
                    Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(3)]),
                        Cost::TapSource,
                    ]),
                    Effect::PutCreatureCardOfChosenTypeFromHandOntoBattlefield,
                ),
            ];
            if !crate::ir::is_belbes_portal_card(&card) {
                bail!("unmapped Belbe's Portal card shape");
            }
            &[
                "AsEntersBattlefieldAbility",
                "ChooseCreatureTypeEffect",
                "FilterCreatureCard",
                "SimpleActivatedAbility",
                "PutCardFromHandOntoBattlefieldEffect",
                "ManaCostsImpl",
                "TapSourceCost",
            ]
        }
        Shape::Key => {
            card.abilities = vec![ability(
                AbilityKind::Activated,
                Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Generic(1)]),
                    Cost::TapSource,
                    Cost::SacrificeSource,
                ]),
                Effect::SearchLibraryPutInHandManaArtifactOrBasicLand { reveal: true },
            )];
            if !crate::ir::is_moonsilver_key_card(&card) {
                bail!("unmapped Moonsilver Key card shape");
            }
            &[
                "FilterCard",
                "SimpleActivatedAbility",
                "SearchLibraryPutInHandEffect",
                "TargetCardInLibrary",
                "GenericManaCost",
                "TapSourceCost",
                "SacrificeSourceCost",
            ]
        }
        Shape::Forge => {
            card.abilities = vec![
                static_ability(Effect::LookAtTopCardOfLibraryAnyTime),
                static_ability(Effect::CastArtifactAndColorlessSpellsFromTopOfLibrary),
                ability(
                    AbilityKind::Activated,
                    Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)]),
                    Effect::ExileTopCardsOfLibrary { count: 1 },
                ),
            ];
            if !crate::ir::is_mystic_forge_card(&card) {
                bail!("unmapped Mystic Forge card shape");
            }
            &[
                "FilterNonlandCard",
                "SimpleStaticAbility",
                "LookAtTopCardOfLibraryAnyTimeEffect",
                "PlayFromTopOfLibraryEffect",
                "SimpleActivatedAbility",
                "ExileCardsFromTopOfLibraryControllerEffect",
                "TapSourceCost",
                "PayLifeCost",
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

    const PORTAL: &str = include_str!("../references/xmage/cards/belbes-portal/source.java");
    const KEY: &str = include_str!("../references/xmage/cards/moonsilver-key/source.java");
    const FORGE: &str = include_str!("../references/xmage/cards/mystic-forge/source.java");

    fn extract(card: &str, source: &str) -> Result<crate::xmage::Extraction> {
        match card {
            "portal" => crate::xmage::extract_card(source, "Belbe's Portal", "BelbesPortal"),
            "key" => crate::xmage::extract_card(source, "Moonsilver Key", "MoonsilverKey"),
            _ => crate::xmage::extract_card(source, "Mystic Forge", "MysticForge"),
        }
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let portal = extract("portal", PORTAL).unwrap();
        assert!(crate::ir::is_belbes_portal_card(&portal.card));
        assert_eq!(portal.card, *crate::generated::belbes_portal::definition());
        let key = extract("key", KEY).unwrap();
        assert!(crate::ir::is_moonsilver_key_card(&key.card));
        assert_eq!(key.card, *crate::generated::moonsilver_key::definition());
        let forge = extract("forge", FORGE).unwrap();
        assert!(crate::ir::is_mystic_forge_card(&forge.card));
        assert_eq!(forge.card, *crate::generated::mystic_forge::definition());
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            KEY,
            "        ability.addCost(new TapSourceCost());",
            "        // PlayFromTopOfLibraryEffect ChosenSubtypePredicate (comment only)\n        ability.addCost(new TapSourceCost());",
        );
        assert_eq!(
            extract("key", &commented).unwrap().card,
            *crate::generated::moonsilver_key::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_portal_key_forge(grip, &characteristics)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<(&str, String)> = vec![
            // Belbe's Portal: cost, type, choice effect, filter, chosen-type predicate,
            // activation cost, tap, extra statement, extra members/classes, imports.
            ("portal", edited(PORTAL, "\"{5}\"", "\"{4}\"")),
            (
                "portal",
                edited(
                    PORTAL,
                    "new CardType[]{CardType.ARTIFACT}",
                    "new CardType[]{CardType.ARTIFACT, CardType.CREATURE}",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "new ChooseCreatureTypeEffect(Outcome.PutCreatureInPlay)",
                    "new ChooseColorEffect(Outcome.PutCreatureInPlay)",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "new FilterCreatureCard(\"a creature card of the chosen type\")",
                    "new FilterPermanentCard(\"a creature card of the chosen type\")",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "ChosenSubtypePredicate.TRUE",
                    "ChosenSubtypePredicate.FALSE",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "        filter.add(ChosenSubtypePredicate.TRUE);\n",
                    "",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "new ManaCostsImpl<>(\"{3}\")",
                    "new ManaCostsImpl<>(\"{2}\")",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "        ability.addCost(new TapSourceCost());\n",
                    "",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "new PutCardFromHandOntoBattlefieldEffect(filter)",
                    "new PutCardFromHandOntoBattlefieldEffect(filter, false, true)",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "        this.addAbility(ability);",
                    "        this.addAbility(ability);\n        this.addAbility(VigilanceAbility.getInstance());",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "public final class BelbesPortal extends CardImpl {",
                    "public final class BelbesPortal extends CardImpl {\n    private int extra = 0;",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "import mage.filter.predicate.mageobject.ChosenSubtypePredicate;",
                    "",
                ),
            ),
            ("portal", format!("{PORTAL}\nclass Extra {{}}\n")),
            // Moonsilver Key: cost, activation mana, tap, sacrifice, reveal, filter, the
            // predicate's basic/artifact/mana-ability clauses, extra enum.
            ("key", edited(KEY, "\"{2}\"", "\"{3}\"")),
            (
                "key",
                edited(KEY, "new GenericManaCost(1)", "new GenericManaCost(2)"),
            ),
            (
                "key",
                edited(KEY, "        ability.addCost(new TapSourceCost());\n", ""),
            ),
            (
                "key",
                edited(
                    KEY,
                    "        ability.addCost(new SacrificeSourceCost());\n",
                    "",
                ),
            ),
            (
                "key",
                edited(
                    KEY,
                    "new TargetCardInLibrary(filter), true",
                    "new TargetCardInLibrary(filter), false",
                ),
            ),
            (
                "key",
                edited(
                    KEY,
                    "filter.add(MoonsilverKeyPredicate.instance);",
                    "filter.add(MoonsilverKeyPredicate.instance);\n        filter.add(CardType.ARTIFACT.getPredicate());",
                ),
            ),
            (
                "key",
                edited(
                    KEY,
                    "input.isLand(game) && input.isBasic(game)",
                    "input.isLand(game)",
                ),
            ),
            (
                "key",
                edited(
                    KEY,
                    "return input.isArtifact(game)\n                && input",
                    "return input.isCreature(game)\n                && input",
                ),
            ),
            (
                "key",
                edited(
                    KEY,
                    ".anyMatch(ManaAbility.class::isInstance)",
                    ".anyMatch(ActivatedAbility.class::isInstance)",
                ),
            ),
            (
                "key",
                edited(
                    KEY,
                    "new SearchLibraryPutInHandEffect(",
                    "new SearchLibraryPutOnLibraryEffect(",
                ),
            ),
            ("key", format!("{KEY}\nenum Extra {{ instance }}\n")),
            // Mystic Forge: cost, look/cast statics, filter, exile count, life cost, tap.
            ("forge", edited(FORGE, "\"{4}\"", "\"{3}\"")),
            (
                "forge",
                edited(
                    FORGE,
                    "        this.addAbility(new SimpleStaticAbility(new LookAtTopCardOfLibraryAnyTimeEffect()));\n",
                    "",
                ),
            ),
            (
                "forge",
                edited(
                    FORGE,
                    "new FilterNonlandCard(\"cast artifact spells and colorless spells\")",
                    "new FilterCard(\"cast artifact spells and colorless spells\")",
                ),
            ),
            (
                "forge",
                edited(FORGE, "                ColorlessPredicate.instance,\n", ""),
            ),
            (
                "forge",
                edited(
                    FORGE,
                    "CardType.ARTIFACT.getPredicate()",
                    "CardType.CREATURE.getPredicate()",
                ),
            ),
            ("forge", edited(FORGE, "Predicates.or(", "Predicates.and(")),
            (
                "forge",
                edited(
                    FORGE,
                    "new ExileCardsFromTopOfLibraryControllerEffect(1)",
                    "new ExileCardsFromTopOfLibraryControllerEffect(2)",
                ),
            ),
            (
                "forge",
                edited(FORGE, "new PayLifeCost(1)", "new PayLifeCost(2)"),
            ),
            (
                "forge",
                edited(FORGE, "        ability.addCost(new PayLifeCost(1));\n", ""),
            ),
            (
                "forge",
                edited(
                    FORGE,
                    "new PlayFromTopOfLibraryEffect(filter)",
                    "new PlayFromTopOfLibraryEffect()",
                ),
            ),
            (
                "forge",
                edited(
                    FORGE,
                    "import mage.filter.predicate.mageobject.ColorlessPredicate;",
                    "",
                ),
            ),
        ];
        for (index, (card, source)) in cases.into_iter().enumerate() {
            assert!(
                extract(card, &source).is_err(),
                "case {index}: {card} accepted:\n{source}"
            );
        }
    }
}

#[cfg(test)]
mod keyword_tests {
    /// A vanilla creature source with one extra keyword line: Belbe's Portal's chosen-type
    /// filter (XMage `hasSubtype`, which counts changeling's "all creature types") and Mystic
    /// Forge's colorless filter (devoid makes a colored-cost card colorless) are only exact
    /// because such cards are never extracted: the IR has no changeling or devoid.
    fn creature_with(keyword_import: &str, keyword_line: &str) -> String {
        format!(
            r#"package mage.cards.t;

import java.util.UUID;
import mage.MageInt;
import {keyword_import};
import mage.cards.CardImpl;
import mage.cards.CardSetInfo;
import mage.constants.CardType;
import mage.constants.SubType;

public final class TestShifter extends CardImpl {{

    public TestShifter(UUID ownerId, CardSetInfo setInfo) {{
        super(ownerId, setInfo, new CardType[]{{CardType.CREATURE}}, "{{1}}{{R}}");
        this.subtype.add(SubType.SHAPESHIFTER);
        this.power = new MageInt(1);
        this.toughness = new MageInt(1);

        {keyword_line}
    }}

    private TestShifter(final TestShifter card) {{
        super(card);
    }}

    @Override
    public TestShifter copy() {{
        return new TestShifter(this);
    }}
}}
"#
        )
    }

    #[test]
    fn changeling_and_devoid_cards_are_never_extracted() {
        // Control: the same creature with a mapped keyword extracts.
        let haste = creature_with(
            "mage.abilities.keyword.HasteAbility",
            "this.addAbility(HasteAbility.getInstance());",
        );
        crate::xmage::extract_card(&haste, "Test Shifter", "TestShifter").unwrap();
        for (import, line) in [
            (
                "mage.abilities.keyword.ChangelingAbility",
                "this.addAbility(new ChangelingAbility());",
            ),
            (
                "mage.abilities.keyword.DevoidAbility",
                "this.addAbility(new DevoidAbility(this.color));",
            ),
        ] {
            let source = creature_with(import, line);
            assert!(
                crate::xmage::extract_card(&source, "Test Shifter", "TestShifter").is_err(),
                "{line}"
            );
        }
    }
}
