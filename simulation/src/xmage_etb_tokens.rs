//! Exact-shape extraction of the ETB trigger family at the pinned XMage commit:
//!
//! - Hare Apparent: "When this creature enters, create a number of 1/1 white Rabbit creature
//!   tokens equal to the number of other creatures you control named Hare Apparent." The
//!   class-level filter (`FilterControlledCreaturePermanent` + `AnotherPredicate` +
//!   `NamePredicate("Hare Apparent")`), its `PermanentsOnBattlefieldCount`, and the
//!   `ValueHint` are verified token for token. The hint only annotates the client UI. The
//!   spell ability's `InfoEffect("a deck can have any number of cards named Hare Apparent")`
//!   is a deck-construction rule (CR 100.2a's exception) with no in-game effect in XMage
//!   (`InfoEffect.apply` returns true without changing the game); it is not represented.
//! - Craterhoof Behemoth: haste, and "When this enters, creatures you control gain trample
//!   and get +X/+X until end of turn, where X is the number of creatures you control." (two
//!   effects on one `EntersBattlefieldTriggeredAbility`; `CreaturesYouControlHint` only
//!   annotates the client UI).
//! - Farmer Cotton ({X}{G}{W}): "When Farmer Cotton enters, create X 1/1 white Halfling
//!   creature tokens and X Food tokens." X is the value announced when it was cast (XMage
//!   `GetXValue` reads the source's cost tag; 0 when it was not cast, CR 107.3m).
//! - Springleaf Parade ({X}{G}{G} enchantment): "When this enchantment enters, create X 1/1
//!   colorless Shapeshifter creature tokens with changeling." and "Creature tokens you control
//!   have '{T}: Add one mana of any color.'" (`ir::is_springleaf_parade_card`).
//!
//! Every statement of the primary constructor and every class member before it must match the
//! pinned text token for token, the semantic imports must be present, and the card must
//! declare exactly one class, or extraction fails closed. A source of any other class is not
//! claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Cost, Effect, Keyword, Trigger, TriggerEvent,
    TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments, xmage_token};
use crate::xmage_sokenzan_utopia_rex::{card_class, members_before_constructor};

struct Shape {
    class: &'static str,
    name: &'static str,
    members: &'static str,
    statements: &'static [&'static str],
    imports: &'static [&'static str],
    constructors: &'static [&'static str],
}

const HARE_APPARENT: Shape = Shape {
    class: "HareApparent",
    name: "Hare Apparent",
    members: r#"private static final FilterPermanent filter
            = new FilterControlledCreaturePermanent("other creatures you control named Hare Apparent");

    static {
        filter.add(AnotherPredicate.instance);
        filter.add(new NamePredicate("Hare Apparent"));
    }

    private static final DynamicValue xValue = new PermanentsOnBattlefieldCount(filter);
    private static final Hint hint = new ValueHint("Other creatures you control named Hare Apparent", xValue);"#,
    statements: &[
        r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{1}{W}")"#,
        "this.subtype.add(SubType.RABBIT)",
        "this.subtype.add(SubType.NOBLE)",
        "this.power = new MageInt(2)",
        "this.toughness = new MageInt(2)",
        r#"this.addAbility(new EntersBattlefieldTriggeredAbility(
                new CreateTokenEffect(new RabbitToken(), xValue)
                        .setText("create a number of 1/1 white Rabbit creature tokens equal " +
                                "to the number of other creatures you control named Hare Apparent")
        ).addHint(hint))"#,
        r#"this.getSpellAbility().addEffect(new InfoEffect("a deck can have any number of cards named Hare Apparent"))"#,
    ],
    imports: &[
        "mage.abilities.common.EntersBattlefieldTriggeredAbility",
        "mage.abilities.dynamicvalue.DynamicValue",
        "mage.abilities.dynamicvalue.common.PermanentsOnBattlefieldCount",
        "mage.abilities.effects.common.CreateTokenEffect",
        "mage.abilities.effects.common.InfoEffect",
        "mage.abilities.hint.Hint",
        "mage.abilities.hint.ValueHint",
        "mage.filter.FilterPermanent",
        "mage.filter.common.FilterControlledCreaturePermanent",
        "mage.filter.predicate.mageobject.AnotherPredicate",
        "mage.filter.predicate.mageobject.NamePredicate",
        "mage.game.permanent.token.RabbitToken",
    ],
    constructors: &[
        "FilterControlledCreaturePermanent",
        "NamePredicate",
        "PermanentsOnBattlefieldCount",
        "ValueHint",
        "MageInt",
        "EntersBattlefieldTriggeredAbility",
        "CreateTokenEffect",
        "RabbitToken",
        "InfoEffect",
    ],
};

const CRATERHOOF_BEHEMOTH: Shape = Shape {
    class: "CraterhoofBehemoth",
    name: "Craterhoof Behemoth",
    members: "",
    statements: &[
        r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{5}{G}{G}{G}")"#,
        "this.subtype.add(SubType.BEAST)",
        "this.power = new MageInt(5)",
        "this.toughness = new MageInt(5)",
        "this.addAbility(HasteAbility.getInstance())",
        r#"Ability ability = new EntersBattlefieldTriggeredAbility(new GainAbilityControlledEffect(
                TrampleAbility.getInstance(), Duration.EndOfTurn, StaticFilters.FILTER_CONTROLLED_CREATURES
        ).setText("creatures you control gain trample"))"#,
        r#"ability.addEffect(new BoostControlledEffect(
                CreaturesYouControlCount.PLURAL, CreaturesYouControlCount.PLURAL,
                Duration.EndOfTurn, StaticFilters.FILTER_CONTROLLED_CREATURES, false
        ).setText("and get +X/+X until end of turn, where X is the number of creatures you control"))"#,
        "ability.addHint(CreaturesYouControlHint.instance)",
        "this.addAbility(ability)",
    ],
    imports: &[
        "mage.abilities.Ability",
        "mage.abilities.common.EntersBattlefieldTriggeredAbility",
        "mage.abilities.dynamicvalue.common.CreaturesYouControlCount",
        "mage.abilities.effects.common.continuous.BoostControlledEffect",
        "mage.abilities.effects.common.continuous.GainAbilityControlledEffect",
        "mage.abilities.hint.common.CreaturesYouControlHint",
        "mage.abilities.keyword.HasteAbility",
        "mage.abilities.keyword.TrampleAbility",
        "mage.constants.Duration",
        "mage.filter.StaticFilters",
    ],
    constructors: &[
        "MageInt",
        "EntersBattlefieldTriggeredAbility",
        "GainAbilityControlledEffect",
        "BoostControlledEffect",
    ],
};

const FARMER_COTTON: Shape = Shape {
    class: "FarmerCotton",
    name: "Farmer Cotton",
    members: "",
    statements: &[
        r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{X}{G}{W}")"#,
        "this.supertype.add(SuperType.LEGENDARY)",
        "this.subtype.add(SubType.HALFLING)",
        "this.subtype.add(SubType.PEASANT)",
        "this.power = new MageInt(1)",
        "this.toughness = new MageInt(1)",
        r#"this.addAbility(new EntersBattlefieldTriggeredAbility(new CreateTokenEffect(new HalflingToken(),
                GetXValue.instance).withAdditionalTokens(new FoodToken())))"#,
    ],
    imports: &[
        "mage.abilities.common.EntersBattlefieldTriggeredAbility",
        "mage.abilities.dynamicvalue.common.GetXValue",
        "mage.abilities.effects.common.CreateTokenEffect",
        "mage.constants.SuperType",
        "mage.game.permanent.token.FoodToken",
        "mage.game.permanent.token.HalflingToken",
    ],
    constructors: &[
        "MageInt",
        "EntersBattlefieldTriggeredAbility",
        "CreateTokenEffect",
        "HalflingToken",
        "FoodToken",
    ],
};

const SPRINGLEAF_PARADE: Shape = Shape {
    class: "SpringleafParade",
    name: "Springleaf Parade",
    members: "",
    statements: &[
        r#"super(ownerId, setInfo, new CardType[]{CardType.ENCHANTMENT}, "{X}{G}{G}")"#,
        r#"this.addAbility(new EntersBattlefieldTriggeredAbility(new CreateTokenEffect(new ShapeshifterColorlessToken(), GetXValue.instance)
            .setText("create X 1/1 colorless Shapeshifter creature tokens with changeling.")
        ))"#,
        r#"this.addAbility(new SimpleStaticAbility(new GainAbilityControlledEffect(
            new AnyColorManaAbility(), Duration.WhileOnBattlefield, StaticFilters.FILTER_CREATURE_TOKENS)
        ))"#,
    ],
    imports: &[
        "mage.abilities.common.EntersBattlefieldTriggeredAbility",
        "mage.abilities.common.SimpleStaticAbility",
        "mage.abilities.dynamicvalue.common.GetXValue",
        "mage.abilities.effects.common.CreateTokenEffect",
        "mage.abilities.effects.common.continuous.GainAbilityControlledEffect",
        "mage.abilities.mana.AnyColorManaAbility",
        "mage.constants.Duration",
        "mage.filter.StaticFilters",
        "mage.game.permanent.token.ShapeshifterColorlessToken",
    ],
    constructors: &[
        "EntersBattlefieldTriggeredAbility",
        "CreateTokenEffect",
        "ShapeshifterColorlessToken",
        "SimpleStaticAbility",
        "GainAbilityControlledEffect",
        "AnyColorManaAbility",
    ],
};

const SHAPES: &[Shape] = &[
    HARE_APPARENT,
    CRATERHOOF_BEHEMOTH,
    FARMER_COTTON,
    SPRINGLEAF_PARADE,
];

fn same_tokens(left: &str, right: &str) -> Result<bool> {
    Ok(java_tokens(left)? == java_tokens(right)?)
}

fn plain_etb_trigger(effects: Vec<Effect>) -> Ability {
    Ability {
        kind: AbilityKind::Triggered,
        trigger: Some(Trigger {
            event: TriggerEvent::EntersBattlefield,
            condition: None,
            scope: TriggerScope::Controller,
        }),
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects,
    }
}

fn abilities(shape: &Shape) -> Result<Vec<Ability>> {
    Ok(match shape.class {
        "HareApparent" => vec![plain_etb_trigger(vec![
            Effect::CreateTokensPerOtherControlledCreatureNamed {
                token: xmage_token("RabbitToken")?,
                name: "Hare Apparent".into(),
            },
        ])],
        "CraterhoofBehemoth" => vec![
            Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::StaticSourceKeyword {
                    keyword: Keyword::Haste,
                }],
            },
            plain_etb_trigger(vec![
                Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                    keyword: Keyword::Trample,
                },
                Effect::BoostControlledCreaturesPerControlledCreatureUntilEndOfTurn,
            ]),
        ],
        // `withAdditionalTokens`: one `CreateTokenEffect` puts X of each token onto the
        // battlefield, the Halflings first (`Token.putOntoBattlefield` with the token list).
        "FarmerCotton" => vec![plain_etb_trigger(vec![
            Effect::CreateTokensByX {
                token: xmage_token("HalflingToken")?,
            },
            Effect::CreateTokensByX {
                token: xmage_token("FoodToken")?,
            },
        ])],
        // Changeling Shapeshifters (`TokenDefinition::shapeshifter_changeling`), and the
        // layer-6 grant to creature tokens its controller controls.
        "SpringleafParade" => vec![
            plain_etb_trigger(vec![Effect::CreateTokensByX {
                token: xmage_token("ShapeshifterColorlessToken")?,
            }]),
            Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::ControlledCreatureTokensHaveAnyColorMana],
            },
        ],
        other => bail!("unmapped ETB family class {other}"),
    })
}

/// Extract a card of the family; `Ok(None)` if the source's card class is not one of them, an
/// error for any deviation from its exact shape.
pub fn extract_etb_tokens(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let class = card_class(source)?;
    let Some(shape) = SHAPES.iter().find(|shape| shape.class == class) else {
        return Ok(None);
    };
    if characteristics.name != shape.name {
        bail!("{} requires its canonical name {}", shape.class, shape.name);
    }
    if !same_tokens(&members_before_constructor(source, &class)?, shape.members)? {
        bail!(
            "unmapped {} class members before its constructor",
            shape.name
        );
    }
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    if statements.len() != shape.statements.len() {
        bail!(
            "unmapped {} constructor: expected exactly {} statements in order, found {}",
            shape.name,
            shape.statements.len(),
            statements.len()
        );
    }
    for (statement, template) in statements.iter().zip(shape.statements) {
        if !same_tokens(statement.trim(), template)? {
            bail!(
                "unmapped {} statement (expected `{}`): {}",
                shape.name,
                template,
                statement.trim()
            );
        }
    }
    for import in shape.imports {
        if !source.contains(&format!("import {import};")) {
            bail!("{} is missing import {import}", shape.name);
        }
    }
    let declared = java_tokens(&strip_comments(source))?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != 1 {
        bail!(
            "unmapped {} class declarations: expected 1, found {declared}",
            shape.name
        );
    }
    let mut card = characteristics.clone();
    card.abilities = abilities(shape)?;
    card.validate().map_err(|error| anyhow::anyhow!(error))?;
    Ok(Some((
        card,
        shape
            .constructors
            .iter()
            .map(|name| (*name).to_owned())
            .collect(),
    )))
}
