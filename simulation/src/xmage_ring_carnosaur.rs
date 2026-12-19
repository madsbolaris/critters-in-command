//! Exact-shape extraction of The One Ring and Trumpeting Carnosaur at the pinned XMage commit.
//! Every statement of the primary constructor must match, in order, the card's expected
//! statement template token for token (see `xmage_sokenzan_utopia_rex::match_template`); the
//! imports the semantics depend on must be present, the card must declare exactly its own
//! class (neither card has a card-local class), the members before the constructor must be
//! exactly the card's own, and the parsed card must match its exact IR shape, or extraction
//! fails closed.
//!
//! - The One Ring (`ir::is_the_one_ring_card`): the only member is `private static final
//!   DynamicValue xValue = new CountersSourceCount(CounterType.BURDEN)`; indestructible;
//!   `EntersBattlefieldTriggeredAbility(GainAbilityControllerEffect(new
//!   ProtectionFromEverythingAbility(), Duration.UntilYourNextTurn))` with
//!   `withInterveningIf(CastFromEverywhereSourceCondition.instance)`;
//!   `BeginningOfUpkeepTriggeredAbility(new LoseLifeSourceControllerEffect(xValue))`; and
//!   `SimpleActivatedAbility(new AddCountersSourceEffect(CounterType.BURDEN.createInstance()),
//!   new TapSourceCost())` with `addEffect(new DrawCardSourceControllerEffect(xValue)
//!   .concatBy(", then"))` (the `concatBy` is cosmetic text).
//! - Trumpeting Carnosaur (`ir::is_trumpeting_carnosaur_card`): no members; trample;
//!   `EntersBattlefieldTriggeredAbility(new DiscoverEffect(5))`; and
//!   `SimpleActivatedAbility(Zone.HAND, new DamageTargetEffect(3, "It"), new
//!   ManaCostsImpl<>("{2}{R}"))` with `addCost(new DiscardSourceCost())` and
//!   `addTarget(new TargetCreatureOrPlaneswalker())` (the `"It"` is cosmetic text).
//!
//! Both are claimed by their card class names (`TheOneRing`, `TrumpetingCarnosaur`), so any
//! deviation fails closed; every other source is not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Condition, Cost, CounterType, Effect, Keyword,
    ManaSymbol, Trigger, TriggerEvent, TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

const RING_MEMBERS: &str =
    "private static final DynamicValue xValue = new CountersSourceCount(CounterType.BURDEN);";

const RING_IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.EntersBattlefieldTriggeredAbility",
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.condition.common.CastFromEverywhereSourceCondition",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.dynamicvalue.DynamicValue",
    "mage.abilities.dynamicvalue.common.CountersSourceCount",
    "mage.abilities.effects.common.DrawCardSourceControllerEffect",
    "mage.abilities.effects.common.LoseLifeSourceControllerEffect",
    "mage.abilities.effects.common.continuous.GainAbilityControllerEffect",
    "mage.abilities.effects.common.counter.AddCountersSourceEffect",
    "mage.abilities.keyword.IndestructibleAbility",
    "mage.abilities.keyword.ProtectionFromEverythingAbility",
    "mage.abilities.triggers.BeginningOfUpkeepTriggeredAbility",
    "mage.constants.CardType",
    "mage.constants.Duration",
    "mage.constants.SuperType",
    "mage.counters.CounterType",
];

const RING_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{4}")"#,
    "this.supertype.add(SuperType.LEGENDARY)",
    "this.addAbility(IndestructibleAbility.getInstance())",
    "this.addAbility(new EntersBattlefieldTriggeredAbility(new GainAbilityControllerEffect(new ProtectionFromEverythingAbility(), Duration.UntilYourNextTurn)).withInterveningIf(CastFromEverywhereSourceCondition.instance))",
    "this.addAbility(new BeginningOfUpkeepTriggeredAbility(new LoseLifeSourceControllerEffect(xValue)))",
    "Ability ability = new SimpleActivatedAbility(new AddCountersSourceEffect(CounterType.BURDEN.createInstance()), new TapSourceCost())",
    r#"ability.addEffect(new DrawCardSourceControllerEffect(xValue).concatBy(", then"))"#,
    "this.addAbility(ability)",
];

const CARNOSAUR_IMPORTS: &[&str] = &[
    "mage.MageInt",
    "mage.abilities.Ability",
    "mage.abilities.common.EntersBattlefieldTriggeredAbility",
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.costs.common.DiscardSourceCost",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.common.DamageTargetEffect",
    "mage.abilities.effects.keyword.DiscoverEffect",
    "mage.abilities.keyword.TrampleAbility",
    "mage.constants.CardType",
    "mage.constants.SubType",
    "mage.constants.Zone",
    "mage.target.common.TargetCreatureOrPlaneswalker",
];

const CARNOSAUR_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{4}{R}{R}")"#,
    "this.subtype.add(SubType.DINOSAUR)",
    "this.power = new MageInt(7)",
    "this.toughness = new MageInt(6)",
    "this.addAbility(TrampleAbility.getInstance())",
    "this.addAbility(new EntersBattlefieldTriggeredAbility(new DiscoverEffect(5)))",
    r#"Ability ability = new SimpleActivatedAbility(Zone.HAND, new DamageTargetEffect(3, "It"), new ManaCostsImpl<>("{2}{R}"))"#,
    "ability.addCost(new DiscardSourceCost())",
    "ability.addTarget(new TargetCreatureOrPlaneswalker())",
    "this.addAbility(ability)",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Ring,
    Carnosaur,
}

fn static_keyword(keyword: Keyword) -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::StaticSourceKeyword { keyword }],
    }
}

fn trigger(event: TriggerEvent, condition: Option<Condition>, effect: Effect) -> Ability {
    Ability {
        kind: AbilityKind::Triggered,
        trigger: Some(Trigger {
            event,
            condition,
            scope: TriggerScope::Controller,
        }),
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![effect],
    }
}

fn ring_abilities() -> Vec<Ability> {
    vec![
        static_keyword(Keyword::Indestructible),
        trigger(
            TriggerEvent::EntersBattlefield,
            Some(Condition::SourceWasCast),
            Effect::ControllerGainsProtectionFromEverythingUntilYourNextTurn,
        ),
        trigger(
            TriggerEvent::Upkeep,
            None,
            Effect::ControllerLosesLifePerSourceCounter {
                counter: CounterType::Burden,
            },
        ),
        Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::TapSource,
            targets: vec![],
            effects: vec![
                Effect::AddCountersToSource {
                    counter: CounterType::Burden,
                    amount: 1,
                },
                Effect::DrawCardsPerSourceCounter {
                    counter: CounterType::Burden,
                },
            ],
        },
    ]
}

fn carnosaur_abilities() -> Vec<Ability> {
    vec![
        static_keyword(Keyword::Trample),
        trigger(
            TriggerEvent::EntersBattlefield,
            None,
            Effect::Discover { amount: 5 },
        ),
        Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: None,
            cost: Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(2), ManaSymbol::Red]),
                Cost::DiscardSource,
            ]),
            targets: vec![crate::ir::creature_or_planeswalker_target()],
            effects: vec![Effect::DealDamageToTarget { amount: 3 }],
        },
    ]
}

/// Extract The One Ring or Trumpeting Carnosaur; `Ok(None)` if the card class is neither, an
/// error for any deviation from the exact shapes.
pub fn extract_ring_carnosaur(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let Ok(class) = card_class(source) else {
        return Ok(None);
    };
    let shape = match class.as_str() {
        "TheOneRing" => Shape::Ring,
        "TrumpetingCarnosaur" => Shape::Carnosaur,
        _ => return Ok(None),
    };
    let (label, statements_template, imports, members) = match shape {
        Shape::Ring => ("The One Ring", RING_STATEMENTS, RING_IMPORTS, RING_MEMBERS),
        Shape::Carnosaur => (
            "Trumpeting Carnosaur",
            CARNOSAUR_STATEMENTS,
            CARNOSAUR_IMPORTS,
            "",
        ),
    };
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    if statements.len() != statements_template.len() {
        bail!(
            "unmapped {label} constructor: expected exactly {} statements in order, found {}",
            statements_template.len(),
            statements.len()
        );
    }
    for (statement, template) in statements.iter().zip(statements_template) {
        match match_template(statement.trim(), template)? {
            Some(captures) if captures.is_empty() => {}
            _ => bail!(
                "unmapped {label} statement (expected `{template}`): {}",
                statement.trim()
            ),
        }
    }
    for import in imports {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let stripped = strip_comments(source);
    let declared = java_tokens(&stripped)?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != 1 {
        bail!("unmapped class declarations: expected 1, found {declared}");
    }
    if java_tokens(&members_before_constructor(source, &class)?)? != java_tokens(members)? {
        bail!("unmapped {label} class members before its constructor");
    }

    let mut card = characteristics.clone();
    let mapped: &[&str] = match shape {
        Shape::Ring => {
            card.abilities = ring_abilities();
            if !crate::ir::is_the_one_ring_card(&card) {
                bail!("unmapped The One Ring card shape");
            }
            &[
                "IndestructibleAbility",
                "EntersBattlefieldTriggeredAbility",
                "GainAbilityControllerEffect",
                "ProtectionFromEverythingAbility",
                "CastFromEverywhereSourceCondition",
                "BeginningOfUpkeepTriggeredAbility",
                "LoseLifeSourceControllerEffect",
                "CountersSourceCount",
                "SimpleActivatedAbility",
                "AddCountersSourceEffect",
                "TapSourceCost",
                "DrawCardSourceControllerEffect",
            ]
        }
        Shape::Carnosaur => {
            card.abilities = carnosaur_abilities();
            if !crate::ir::is_trumpeting_carnosaur_card(&card) {
                bail!("unmapped Trumpeting Carnosaur card shape");
            }
            &[
                "MageInt",
                "TrampleAbility",
                "EntersBattlefieldTriggeredAbility",
                "DiscoverEffect",
                "SimpleActivatedAbility",
                "DamageTargetEffect",
                "ManaCostsImpl",
                "DiscardSourceCost",
                "TargetCreatureOrPlaneswalker",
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

    const RING: &str = include_str!("../references/xmage/cards/the-one-ring/source.java");
    const CARNOSAUR: &str =
        include_str!("../references/xmage/cards/trumpeting-carnosaur/source.java");

    fn ring(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "The One Ring", "TheOneRing")
    }

    fn carnosaur(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Trumpeting Carnosaur", "TrumpetingCarnosaur")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let extraction = ring(RING).unwrap();
        assert!(crate::ir::is_the_one_ring_card(&extraction.card));
        assert_eq!(
            extraction.card,
            *crate::generated::the_one_ring::definition()
        );
        let extraction = carnosaur(CARNOSAUR).unwrap();
        assert!(crate::ir::is_trumpeting_carnosaur_card(&extraction.card));
        assert_eq!(
            extraction.card,
            *crate::generated::trumpeting_carnosaur::definition()
        );
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            RING,
            "        this.addAbility(IndestructibleAbility.getInstance());",
            "        // HexproofAbility.getInstance() (comment only)\n        this.addAbility(IndestructibleAbility.getInstance());",
        );
        assert_eq!(
            ring(&commented).unwrap().card,
            *crate::generated::the_one_ring::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_ring_carnosaur(grip, &characteristics)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let ring_cases: Vec<String> = vec![
            edited(RING, "\"{4}\"", "\"{3}\""),
            edited(
                RING,
                "        this.supertype.add(SuperType.LEGENDARY);\n",
                "",
            ),
            edited(
                RING,
                "        this.addAbility(IndestructibleAbility.getInstance());\n",
                "",
            ),
            edited(RING, "Duration.UntilYourNextTurn", "Duration.EndOfTurn"),
            edited(
                RING,
                "new ProtectionFromEverythingAbility()",
                "HexproofAbility.getInstance()",
            ),
            edited(
                RING,
                ".withInterveningIf(CastFromEverywhereSourceCondition.instance)",
                "",
            ),
            edited(
                RING,
                "new LoseLifeSourceControllerEffect(xValue)",
                "new LoseLifeSourceControllerEffect(1)",
            ),
            edited(
                RING,
                "new DrawCardSourceControllerEffect(xValue)",
                "new DrawCardSourceControllerEffect(1)",
            ),
            edited(
                RING,
                "CounterType.BURDEN.createInstance()",
                "CounterType.BURDEN.createInstance(2)",
            ),
            edited(
                RING,
                "new CountersSourceCount(CounterType.BURDEN)",
                "new CountersSourceCount(CounterType.WISH)",
            ),
            edited(RING, "new TapSourceCost()", "new GenericManaCost(1)"),
            edited(
                RING,
                "public final class TheOneRing extends CardImpl {",
                "public final class TheOneRing extends CardImpl {\n    private int extra = 0;",
            ),
            edited(RING, "import mage.counters.CounterType;", ""),
            format!("{RING}\nclass Extra {{}}\n"),
        ];
        for (index, source) in ring_cases.into_iter().enumerate() {
            assert!(
                ring(&source).is_err(),
                "ring case {index} accepted:\n{source}"
            );
        }
        let carnosaur_cases: Vec<String> = vec![
            edited(CARNOSAUR, "\"{4}{R}{R}\"", "\"{3}{R}{R}\""),
            edited(CARNOSAUR, "new MageInt(7)", "new MageInt(6)"),
            edited(CARNOSAUR, "new MageInt(6)", "new MageInt(7)"),
            edited(
                CARNOSAUR,
                "TrampleAbility.getInstance()",
                "HasteAbility.getInstance()",
            ),
            edited(CARNOSAUR, "new DiscoverEffect(5)", "new DiscoverEffect(4)"),
            edited(
                CARNOSAUR,
                "new DamageTargetEffect(3, \"It\")",
                "new DamageTargetEffect(2, \"It\")",
            ),
            edited(CARNOSAUR, "\"{2}{R}\"", "\"{1}{R}\""),
            edited(CARNOSAUR, "Zone.HAND", "Zone.GRAVEYARD"),
            edited(
                CARNOSAUR,
                "        ability.addCost(new DiscardSourceCost());\n",
                "",
            ),
            edited(
                CARNOSAUR,
                "new TargetCreatureOrPlaneswalker()",
                "new TargetCreaturePermanent()",
            ),
            edited(CARNOSAUR, "SubType.DINOSAUR", "SubType.DRAGON"),
            edited(
                CARNOSAUR,
                "public final class TrumpetingCarnosaur extends CardImpl {",
                "public final class TrumpetingCarnosaur extends CardImpl {\n    private int extra = 0;",
            ),
            format!("{CARNOSAUR}\nclass Extra {{}}\n"),
        ];
        for (index, source) in carnosaur_cases.into_iter().enumerate() {
            assert!(
                carnosaur(&source).is_err(),
                "carnosaur case {index} accepted:\n{source}"
            );
        }
    }
}
