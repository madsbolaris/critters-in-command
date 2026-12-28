//! Exact-shape extraction of Command Beacon, Horizon of Progress, and Forsaken Monument at the
//! pinned XMage commit. Every statement of the primary constructor must match, in order, the
//! card's expected statement template token for token (see
//! `xmage_sokenzan_utopia_rex::match_template`); the imports the semantics depend on must be
//! present, the card must declare exactly its own classes (card-local classes verified token
//! for token), class members before the constructor must be exactly the card's, and the parsed
//! card must match its exact IR shape, or extraction fails closed.
//!
//! - Command Beacon (`ir::is_command_beacon_card`): `ColorlessManaAbility`, then a
//!   `SimpleActivatedAbility(new CommandBeaconEffect(), new TapSourceCost())` with an added
//!   `SacrificeSourceCost`; the card-local effect (`COMMAND_BEACON_EFFECT`) moves the single
//!   commander of the controller from the command zone to their hand (two: a choice).
//! - Horizon of Progress (`ir::is_horizon_of_progress_card`): `AnyColorLandsProduceManaAbility(
//!   TargetController.YOU, false)` with an added `PayLifeCost(1)`, `{3},{T}: may put a land
//!   card from hand onto the battlefield tapped`, and `{1},{T}, sacrifice: draw a card`.
//! - Reflecting Pool (`ir::is_reflecting_pool_card`): the same `AnyColorLandsProduceManaAbility(
//!   TargetController.YOU, false)` as its only ability, with no added cost.
//! - Sungrass Prairie (`ir::is_sungrass_prairie_card`): `SimpleManaAbility(Zone.BATTLEFIELD,
//!   new Mana(1, 0, 0, 0, 1, 0, 0, 0), new ManaCostsImpl<>("{1}"))` plus an added
//!   `TapSourceCost`: `{1}, {T}: Add {G}{W}.`, one mana ability producing both.
//! - Forsaken Monument (`ir::is_forsaken_monument_card`): its two colorless filters, the
//!   +2/+2 colorless-creature anthem, the card-local triggered mana ability
//!   (`FORSAKEN_MONUMENT_TRIGGER`), and the colorless-spell life gain.
//!
//! A source naming none of the three cards' markers is not claimed (`Ok(None)`).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, AffectedPlayer, CardDefinition, Cost, Effect, ManaSymbol, Trigger,
    TriggerEvent, TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

pub(crate) const COMMAND_BEACON_EFFECT_NAME: &str = "CommandBeaconEffect";
pub(crate) const COMMAND_BEACON_EFFECT: &str = r#"class CommandBeaconEffect extends OneShotEffect {

    CommandBeaconEffect() {
        super(Outcome.ReturnToHand);
        this.staticText = "Put your commander into your hand from the command zone";
    }

    private CommandBeaconEffect(final CommandBeaconEffect effect) {
        super(effect);
    }

    @Override
    public CommandBeaconEffect copy() {
        return new CommandBeaconEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player controller = game.getPlayer(source.getControllerId());
        if (controller != null) {
            List<Card> commandersInCommandZone = new ArrayList<>(game.getCommanderCardsFromCommandZone(controller, CommanderCardType.COMMANDER_OR_OATHBREAKER));
            if (commandersInCommandZone.size() == 1) {
                controller.moveCards(commandersInCommandZone.get(0), Zone.HAND, source, game);
            } else if (commandersInCommandZone.size() == 2) {
                Card firstCommander = commandersInCommandZone.get(0);
                Card secondCommander = commandersInCommandZone.get(1);
                if (controller.chooseUse(Outcome.ReturnToHand, "Return which commander to hand?", null, firstCommander.getName(), secondCommander.getName(), source, game)) {
                    controller.moveCards(firstCommander, Zone.HAND, source, game);
                } else {
                    controller.moveCards(secondCommander, Zone.HAND, source, game);
                }
            }
            return true;
        }
        return false;
    }
}"#;

pub(crate) const FORSAKEN_MONUMENT_TRIGGER_NAME: &str = "ForsakenMonumentTriggeredManaAbility";
pub(crate) const FORSAKEN_MONUMENT_TRIGGER: &str = r#"class ForsakenMonumentTriggeredManaAbility extends TriggeredManaAbility {

    ForsakenMonumentTriggeredManaAbility() {
        super(Zone.BATTLEFIELD, new BasicManaEffect(Mana.ColorlessMana(1)));
    }

    private ForsakenMonumentTriggeredManaAbility(final ForsakenMonumentTriggeredManaAbility ability) {
        super(ability);
    }

    @Override
    public boolean checkEventType(GameEvent event, Game game) {
        return event.getType() == GameEvent.EventType.TAPPED_FOR_MANA;
    }

    @Override
    public boolean checkTrigger(GameEvent event, Game game) {
        TappedForManaEvent mEvent = (TappedForManaEvent) event;
        Permanent permanent = mEvent.getPermanent();
        return permanent != null
                && isControlledBy(event.getPlayerId())
                && mEvent.getMana().getColorless() > 0;
    }

    @Override
    public ForsakenMonumentTriggeredManaAbility copy() {
        return new ForsakenMonumentTriggeredManaAbility(this);
    }

    @Override
    public String getRule() {
        return "Whenever you tap a permanent for {C}, add an additional {C}.";
    }
}"#;

/// The class members of Forsaken Monument before its constructor at the pinned commit.
const MONUMENT_MEMBERS: &str = r#"private static final FilterCreaturePermanent filter = new FilterCreaturePermanent("colorless creatures");
    private static final FilterSpell filter2 = new FilterSpell("a colorless spell");

    static {
        filter.add(ColorlessPredicate.instance);
        filter2.add(ColorlessPredicate.instance);
    }"#;

const BEACON_IMPORTS: &[&str] = &[
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.costs.common.SacrificeSourceCost",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.mana.ColorlessManaAbility",
];

const HORIZON_IMPORTS: &[&str] = &[
    "mage.abilities.common.SimpleActivatedAbility",
    "mage.abilities.costs.common.PayLifeCost",
    "mage.abilities.costs.common.SacrificeSourceCost",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.GenericManaCost",
    "mage.abilities.effects.common.DrawCardSourceControllerEffect",
    "mage.abilities.effects.common.PutCardFromHandOntoBattlefieldEffect",
    "mage.abilities.mana.AnyColorLandsProduceManaAbility",
    "mage.constants.TargetController",
    "mage.filter.StaticFilters",
];

const POOL_IMPORTS: &[&str] = &[
    "mage.abilities.mana.AnyColorLandsProduceManaAbility",
    "mage.constants.TargetController",
];

const PRAIRIE_IMPORTS: &[&str] = &[
    "mage.Mana",
    "mage.abilities.Ability",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.mana.SimpleManaAbility",
    "mage.constants.Zone",
];

/// Sungrass Prairie's marker: XMage `Mana(white, blue, black, red, green, generic, any,
/// colorless)`, so `Mana(1, 0, 0, 0, 1, 0, 0, 0)` is {W}{G}, for a `{1}` activation cost.
const PRAIRIE_MARKER: &str = r#"new SimpleManaAbility(Zone.BATTLEFIELD, new Mana(1, 0, 0, 0, 1, 0, 0, 0), new ManaCostsImpl<>("{1}"))"#;

const BASTION_IMPORTS: &[&str] = &[
    "mage.Mana",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.mana.ColorlessManaAbility",
    "mage.abilities.mana.SimpleManaAbility",
    "mage.constants.Zone",
];

/// Wooded Bastion's marker: a `{G/W}` hybrid mana-ability cost.
const BASTION_MARKER: &str = r#"new ManaCostsImpl<>("{G/W}")"#;

const MONUMENT_IMPORTS: &[&str] = &[
    "mage.abilities.common.SimpleStaticAbility",
    "mage.abilities.common.SpellCastControllerTriggeredAbility",
    "mage.abilities.effects.common.GainLifeEffect",
    "mage.abilities.effects.common.continuous.BoostControlledEffect",
    "mage.abilities.effects.mana.BasicManaEffect",
    "mage.abilities.mana.TriggeredManaAbility",
    "mage.constants.Duration",
    "mage.filter.FilterSpell",
    "mage.filter.common.FilterCreaturePermanent",
    "mage.filter.predicate.mageobject.ColorlessPredicate",
    "mage.game.events.TappedForManaEvent",
];

const BEACON_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.LAND}, "")"#,
    "this.addAbility(new ColorlessManaAbility())",
    "Ability $V = new SimpleActivatedAbility(new CommandBeaconEffect(), new TapSourceCost())",
    "$V.addCost(new SacrificeSourceCost())",
    "this.addAbility($V)",
];

const HORIZON_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.LAND}, "")"#,
    "Ability $V = new AnyColorLandsProduceManaAbility(TargetController.YOU, false)",
    "$V.addCost(new PayLifeCost(1))",
    "this.addAbility($V)",
    "$V = new SimpleActivatedAbility(new PutCardFromHandOntoBattlefieldEffect(StaticFilters.FILTER_CARD_LAND_A, false, true), new GenericManaCost(3))",
    "$V.addCost(new TapSourceCost())",
    "this.addAbility($V)",
    "$V = new SimpleActivatedAbility(new DrawCardSourceControllerEffect(1), new GenericManaCost(1))",
    "$V.addCost(new TapSourceCost())",
    "$V.addCost(new SacrificeSourceCost())",
    "this.addAbility($V)",
];

const POOL_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.LAND}, "")"#,
    "this.addAbility(new AnyColorLandsProduceManaAbility(TargetController.YOU, false))",
];

const PRAIRIE_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.LAND}, "")"#,
    r#"Ability $V = new SimpleManaAbility(Zone.BATTLEFIELD, new Mana(1, 0, 0, 0, 1, 0, 0, 0), new ManaCostsImpl<>("{1}"))"#,
    "$V.addCost(new TapSourceCost())",
    "this.addAbility($V)",
];

const BASTION_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.LAND}, "")"#,
    "this.addAbility(new ColorlessManaAbility())",
    r#"SimpleManaAbility $V = new SimpleManaAbility(Zone.BATTLEFIELD, Mana.GreenMana(2), new ManaCostsImpl<>("{G/W}"))"#,
    "$V.addCost(new TapSourceCost())",
    "this.addAbility($V)",
    r#"$V = new SimpleManaAbility(Zone.BATTLEFIELD, new Mana(1, 0, 0, 0, 1, 0, 0, 0), new ManaCostsImpl<>("{G/W}"))"#,
    "$V.addCost(new TapSourceCost())",
    "this.addAbility($V)",
    r#"$V = new SimpleManaAbility(Zone.BATTLEFIELD, Mana.WhiteMana(2), new ManaCostsImpl<>("{G/W}"))"#,
    "$V.addCost(new TapSourceCost())",
    "this.addAbility($V)",
];

const MONUMENT_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{5}")"#,
    "this.supertype.add(SuperType.LEGENDARY)",
    "this.addAbility(new SimpleStaticAbility(new BoostControlledEffect(2, 2, Duration.WhileOnBattlefield, filter)))",
    "this.addAbility(new ForsakenMonumentTriggeredManaAbility())",
    "this.addAbility(new SpellCastControllerTriggeredAbility(new GainLifeEffect(2), filter2, false))",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Beacon,
    Horizon,
    Pool,
    Prairie,
    Bastion,
    Monument,
}

fn ability(kind: AbilityKind, cost: Cost, effects: Vec<Effect>) -> Ability {
    Ability {
        kind,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects,
    }
}

fn triggered(event: TriggerEvent, effects: Vec<Effect>) -> Ability {
    Ability {
        kind: AbilityKind::Triggered,
        trigger: Some(Trigger {
            event,
            condition: None,
            scope: TriggerScope::Controller,
        }),
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects,
    }
}

/// Extract Command Beacon, Horizon of Progress, or Forsaken Monument; `Ok(None)` if the source
/// names none of their markers, an error for any deviation from the exact shapes.
pub fn extract_lands_family(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let body = strip_comments(primary_constructor_body(source)?);
    let markers = [
        (COMMAND_BEACON_EFFECT_NAME, Shape::Beacon),
        ("AnyColorLandsProduceManaAbility", Shape::Horizon),
        (FORSAKEN_MONUMENT_TRIGGER_NAME, Shape::Monument),
        (PRAIRIE_MARKER, Shape::Prairie),
        (BASTION_MARKER, Shape::Bastion),
    ];
    let claimed: Vec<Shape> = markers
        .iter()
        .filter(|(marker, _)| body.contains(marker))
        .map(|(_, shape)| *shape)
        .collect();
    let shape = match claimed.as_slice() {
        [] => return Ok(None),
        // Reflecting Pool is the same mana ability with no added cost; Horizon of Progress
        // adds its life payment. Each is then matched against its exact template.
        [Shape::Horizon] if !body.contains("PayLifeCost") => Shape::Pool,
        [shape] => *shape,
        _ => bail!(
            "unmapped combination of Command Beacon's, Horizon of Progress's, and Forsaken Monument's statements"
        ),
    };
    let templates = match shape {
        Shape::Beacon => BEACON_STATEMENTS,
        Shape::Horizon => HORIZON_STATEMENTS,
        Shape::Pool => POOL_STATEMENTS,
        Shape::Prairie => PRAIRIE_STATEMENTS,
        Shape::Bastion => BASTION_STATEMENTS,
        Shape::Monument => MONUMENT_STATEMENTS,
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
        for (name, value) in found {
            if let Some(previous) = captures.insert(name.clone(), value.clone())
                && previous != value
            {
                bail!("inconsistent {name} in {shape:?} statement: {statement}");
            }
        }
    }

    let class = card_class(source)?;
    let (imports, classes) = match shape {
        Shape::Beacon => (BEACON_IMPORTS, 2),
        Shape::Horizon => (HORIZON_IMPORTS, 1),
        Shape::Pool => (POOL_IMPORTS, 1),
        Shape::Prairie => (PRAIRIE_IMPORTS, 1),
        Shape::Bastion => (BASTION_IMPORTS, 1),
        Shape::Monument => (MONUMENT_IMPORTS, 2),
    };
    for import in imports {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let declared = java_tokens(&strip_comments(source))?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != classes {
        bail!("unmapped class declarations: expected {classes}, found {declared}");
    }
    let members = java_tokens(&members_before_constructor(source, &class)?)?;
    let mut mapped = BTreeSet::<String>::new();
    let mut card = characteristics.clone();
    match shape {
        Shape::Beacon => {
            if !members.is_empty() {
                bail!("unmapped Command Beacon class members before its constructor");
            }
            verify_local_class(source, COMMAND_BEACON_EFFECT_NAME, COMMAND_BEACON_EFFECT)?;
            card.abilities = vec![
                ability(
                    AbilityKind::Mana,
                    Cost::TapSource,
                    vec![Effect::AddMana {
                        mana: ManaSymbol::Colorless,
                        amount: 1,
                    }],
                ),
                ability(
                    AbilityKind::Activated,
                    Cost::Composite(vec![Cost::TapSource, Cost::SacrificeSource]),
                    vec![Effect::PutCommanderFromCommandZoneIntoHand],
                ),
            ];
            mapped.extend(
                [
                    "ColorlessManaAbility",
                    "SimpleActivatedAbility",
                    "TapSourceCost",
                    "SacrificeSourceCost",
                    COMMAND_BEACON_EFFECT_NAME,
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_command_beacon_card(&card) {
                bail!("unmapped Command Beacon card shape");
            }
        }
        Shape::Horizon => {
            if !members.is_empty() {
                bail!("unmapped Horizon of Progress class members before its constructor");
            }
            card.abilities = vec![
                ability(
                    AbilityKind::Mana,
                    Cost::Composite(vec![Cost::TapSource, Cost::PayLife(1)]),
                    vec![Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce],
                ),
                ability(
                    AbilityKind::Activated,
                    Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(3)]),
                        Cost::TapSource,
                    ]),
                    vec![Effect::PutFromHandOntoBattlefield {
                        filter: crate::ir::land_card_filter(),
                        optional: true,
                        tapped: true,
                        maximum: Some(1),
                    }],
                ),
                ability(
                    AbilityKind::Activated,
                    Cost::Composite(vec![
                        Cost::Mana(vec![ManaSymbol::Generic(1)]),
                        Cost::TapSource,
                        Cost::SacrificeSource,
                    ]),
                    vec![Effect::DrawCards { amount: 1 }],
                ),
            ];
            mapped.extend(
                [
                    "AnyColorLandsProduceManaAbility",
                    "PayLifeCost",
                    "SimpleActivatedAbility",
                    "PutCardFromHandOntoBattlefieldEffect",
                    "GenericManaCost",
                    "TapSourceCost",
                    "DrawCardSourceControllerEffect",
                    "SacrificeSourceCost",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_horizon_of_progress_card(&card) {
                bail!("unmapped Horizon of Progress card shape");
            }
        }
        Shape::Pool => {
            if !members.is_empty() {
                bail!("unmapped Reflecting Pool class members before its constructor");
            }
            card.abilities = vec![ability(
                AbilityKind::Mana,
                Cost::TapSource,
                vec![Effect::AddManaOfAnyTypeYourOtherLandsCouldProduce],
            )];
            mapped.insert("AnyColorLandsProduceManaAbility".to_owned());
            if !crate::ir::is_reflecting_pool_card(&card) {
                bail!("unmapped Reflecting Pool card shape");
            }
        }
        Shape::Prairie => {
            if !members.is_empty() {
                bail!("unmapped Sungrass Prairie class members before its constructor");
            }
            card.abilities = vec![ability(
                AbilityKind::Mana,
                Cost::Composite(vec![
                    Cost::Mana(vec![ManaSymbol::Generic(1)]),
                    Cost::TapSource,
                ]),
                vec![
                    Effect::AddMana {
                        mana: ManaSymbol::Green,
                        amount: 1,
                    },
                    Effect::AddMana {
                        mana: ManaSymbol::White,
                        amount: 1,
                    },
                ],
            )];
            mapped.extend(
                [
                    "SimpleManaAbility",
                    "Mana",
                    "ManaCostsImpl",
                    "TapSourceCost",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_sungrass_prairie_card(&card) {
                bail!("unmapped Sungrass Prairie card shape");
            }
        }
        Shape::Bastion => {
            if !members.is_empty() {
                bail!("unmapped Wooded Bastion class members before its constructor");
            }
            let mut abilities = vec![ability(
                AbilityKind::Mana,
                Cost::TapSource,
                vec![Effect::AddMana {
                    mana: ManaSymbol::Colorless,
                    amount: 1,
                }],
            )];
            abilities.extend(crate::ir::wooded_bastion_filter_abilities());
            card.abilities = abilities;
            mapped.extend(
                [
                    "ColorlessManaAbility",
                    "SimpleManaAbility",
                    "Mana",
                    "ManaCostsImpl",
                    "TapSourceCost",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_wooded_bastion_card(&card) {
                bail!("unmapped Wooded Bastion card shape");
            }
        }
        Shape::Monument => {
            if members != java_tokens(MONUMENT_MEMBERS)? {
                bail!(
                    "unmapped Forsaken Monument filters: expected exactly a colorless creature filter and a colorless spell filter"
                );
            }
            verify_local_class(
                source,
                FORSAKEN_MONUMENT_TRIGGER_NAME,
                FORSAKEN_MONUMENT_TRIGGER,
            )?;
            card.abilities = vec![
                ability(
                    AbilityKind::Static,
                    Cost::None,
                    vec![Effect::BoostColorlessCreaturesYouControl {
                        power: 2,
                        toughness: 2,
                    }],
                ),
                triggered(
                    TriggerEvent::YouTapPermanentForColorlessMana,
                    vec![Effect::AddMana {
                        mana: ManaSymbol::Colorless,
                        amount: 1,
                    }],
                ),
                triggered(
                    TriggerEvent::YouCastColorlessSpell,
                    vec![Effect::ChangeLife {
                        player: AffectedPlayer::Controller,
                        amount: 2,
                    }],
                ),
            ];
            mapped.extend(
                [
                    "SimpleStaticAbility",
                    "BoostControlledEffect",
                    "FilterCreaturePermanent",
                    "FilterSpell",
                    "ForsakenMonumentTriggeredManaAbility",
                    "SpellCastControllerTriggeredAbility",
                    "GainLifeEffect",
                    "BasicManaEffect",
                    "Mana",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_forsaken_monument_card(&card) {
                bail!("unmapped Forsaken Monument card shape");
            }
        }
    }
    Ok(Some((card, mapped)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEACON: &str = include_str!("../references/xmage/cards/command-beacon/source.java");
    const HORIZON: &str = include_str!("../references/xmage/cards/horizon-of-progress/source.java");
    const MONUMENT: &str = include_str!("../references/xmage/cards/forsaken-monument/source.java");
    const POOL: &str = include_str!("../references/xmage/cards/reflecting-pool/source.java");

    const PRAIRIE: &str = include_str!("../references/xmage/cards/sungrass-prairie/source.java");

    fn prairie(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Sungrass Prairie", "SungrassPrairie")
    }

    #[test]
    fn wooded_bastion_extracts_exactly_and_near_misses_fail_closed() {
        let source = include_str!("../references/xmage/cards/wooded-bastion/source.java");
        let card = crate::xmage::extract_card(source, "Wooded Bastion", "WoodedBastion")
            .expect("extracts")
            .card;
        assert!(crate::ir::is_wooded_bastion_card(&card));
        assert_eq!(card, *crate::generated::wooded_bastion::definition());
        for (from, to) in [
            ("Mana.GreenMana(2)", "Mana.GreenMana(3)"),
            (
                "Mana.WhiteMana(2), new ManaCostsImpl<>(\"{G/W}\")",
                "Mana.WhiteMana(2), new ManaCostsImpl<>(\"{G/U}\")",
            ),
            (
                "new Mana(1, 0, 0, 0, 1, 0, 0, 0)",
                "new Mana(0, 0, 0, 0, 2, 0, 0, 0)",
            ),
            ("this.addAbility(new ColorlessManaAbility());", ""),
        ] {
            assert!(source.contains(from), "{from}");
            let mutated = source.replacen(from, to, 1);
            assert!(
                crate::xmage::extract_card(&mutated, "Wooded Bastion", "WoodedBastion").is_err(),
                "{from} -> {to} must fail closed"
            );
        }
    }

    #[test]
    fn sungrass_prairie_extracts_exactly_and_near_misses_fail_closed() {
        let card = prairie(PRAIRIE).unwrap().card;
        assert!(crate::ir::is_sungrass_prairie_card(&card));
        assert_eq!(card, *crate::generated::sungrass_prairie::definition());
        for (from, to) in [
            (
                "new Mana(1, 0, 0, 0, 1, 0, 0, 0)",
                "new Mana(0, 0, 0, 1, 1, 0, 0, 0)",
            ),
            (
                "new Mana(1, 0, 0, 0, 1, 0, 0, 0)",
                "new Mana(1, 0, 0, 0, 2, 0, 0, 0)",
            ),
            (
                r#"new ManaCostsImpl<>("{1}")"#,
                r#"new ManaCostsImpl<>("{2}")"#,
            ),
            ("ability.addCost(new TapSourceCost());", ""),
            (
                "ability.addCost(new TapSourceCost());",
                "ability.addCost(new TapSourceCost());\n        ability.addCost(new PayLifeCost(1));",
            ),
            (
                "this.addAbility(ability);",
                "this.addAbility(ability);\n        this.addAbility(new GreenManaAbility());",
            ),
            ("import mage.Mana;", ""),
            (
                "public final class SungrassPrairie extends CardImpl {",
                "public final class SungrassPrairie extends CardImpl {\n    private int extra = 0;",
            ),
        ] {
            let edited = edited(PRAIRIE, from, to);
            assert!(prairie(&edited).is_err(), "accepted:\n{edited}");
        }
    }

    fn pool(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Reflecting Pool", "ReflectingPool")
    }

    #[test]
    fn reflecting_pool_extracts_exactly_and_near_misses_fail_closed() {
        let card = pool(POOL).unwrap().card;
        assert!(crate::ir::is_reflecting_pool_card(&card));
        assert!(!crate::ir::is_horizon_of_progress_card(&card));
        assert_eq!(card, *crate::generated::reflecting_pool::definition());
        for (from, to) in [
            ("TargetController.YOU, false", "TargetController.YOU, true"),
            (
                "TargetController.YOU, false",
                "TargetController.OPPONENT, false",
            ),
            (
                "this.addAbility(new AnyColorLandsProduceManaAbility(TargetController.YOU, false));",
                "this.addAbility(new AnyColorLandsProduceManaAbility(TargetController.YOU, false));\n        this.addAbility(new ColorlessManaAbility());",
            ),
            ("import mage.constants.TargetController;", ""),
            (
                "public final class ReflectingPool extends CardImpl {",
                "public final class ReflectingPool extends CardImpl {\n    private int extra = 0;",
            ),
        ] {
            let edited = edited(POOL, from, to);
            assert!(pool(&edited).is_err(), "accepted:\n{edited}");
        }
        // Horizon of Progress without its life payment is not Reflecting Pool.
        let lifeless = edited(HORIZON, "ability.addCost(new PayLifeCost(1));", "");
        assert!(horizon(&lifeless).is_err());
    }

    fn beacon(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Command Beacon", "CommandBeacon")
    }

    fn horizon(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Horizon of Progress", "HorizonOfProgress")
    }

    fn monument(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Forsaken Monument", "ForsakenMonument")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let beacon = beacon(BEACON).unwrap();
        assert!(crate::ir::is_command_beacon_card(&beacon.card));
        assert_eq!(beacon.card, *crate::generated::command_beacon::definition());
        let horizon = horizon(HORIZON).unwrap();
        assert!(crate::ir::is_horizon_of_progress_card(&horizon.card));
        assert_eq!(
            horizon.card,
            *crate::generated::horizon_of_progress::definition()
        );
        let monument = monument(MONUMENT).unwrap();
        assert!(crate::ir::is_forsaken_monument_card(&monument.card));
        assert_eq!(
            monument.card,
            *crate::generated::forsaken_monument::definition()
        );
    }

    #[test]
    fn renamed_local_variables_are_tracked() {
        let renamed = BEACON
            .replace("Ability ability", "Ability sacrifice")
            .replace("ability.addCost", "sacrifice.addCost");
        let renamed = renamed.replace("addAbility(ability)", "addAbility(sacrifice)");
        assert_eq!(
            beacon(&renamed).unwrap().card,
            *crate::generated::command_beacon::definition()
        );
        let renamed = HORIZON.replace("ability", "slot");
        assert_eq!(
            horizon(&renamed).unwrap().card,
            *crate::generated::horizon_of_progress::definition()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<(&str, String)> = vec![
            // Command Beacon: mana ability, activation cost, sacrifice, effect, local class.
            (
                "beacon",
                edited(
                    BEACON,
                    "new ColorlessManaAbility()",
                    "new GreenManaAbility()",
                ),
            ),
            (
                "beacon",
                edited(BEACON, "this.addAbility(new ColorlessManaAbility());", ""),
            ),
            (
                "beacon",
                edited(
                    BEACON,
                    "new TapSourceCost());\n        ability.addCost",
                    "new ManaCostsImpl<>(\"{1}\"));\n        ability.addCost",
                ),
            ),
            (
                "beacon",
                edited(BEACON, "ability.addCost(new SacrificeSourceCost());", ""),
            ),
            (
                "beacon",
                edited(
                    BEACON,
                    "new CommandBeaconEffect()",
                    "new DrawCardSourceControllerEffect(1)",
                ),
            ),
            (
                "beacon",
                edited(BEACON, "Outcome.ReturnToHand", "Outcome.Benefit"),
            ),
            (
                "beacon",
                edited(
                    BEACON,
                    "CommanderCardType.COMMANDER_OR_OATHBREAKER",
                    "CommanderCardType.COMMANDER",
                ),
            ),
            (
                "beacon",
                edited(
                    BEACON,
                    "commandersInCommandZone.size() == 1",
                    "commandersInCommandZone.size() >= 1",
                ),
            ),
            ("beacon", edited(BEACON, "Zone.HAND", "Zone.BATTLEFIELD")),
            (
                "beacon",
                edited(
                    BEACON,
                    "this.addAbility(ability);",
                    "this.addAbility(ability);\n        this.addAbility(new ColorlessManaAbility());",
                ),
            ),
            (
                "beacon",
                edited(
                    BEACON,
                    "import mage.abilities.costs.common.SacrificeSourceCost;",
                    "",
                ),
            ),
            (
                "beacon",
                edited(
                    BEACON,
                    "new CardType[]{CardType.LAND}",
                    "new CardType[]{CardType.ARTIFACT}",
                ),
            ),
            // Horizon of Progress: color restriction, life, put, draw.
            (
                "horizon",
                edited(
                    HORIZON,
                    "TargetController.YOU, false",
                    "TargetController.YOU, true",
                ),
            ),
            (
                "horizon",
                edited(
                    HORIZON,
                    "TargetController.YOU, false",
                    "TargetController.OPPONENT, false",
                ),
            ),
            (
                "horizon",
                edited(HORIZON, "new PayLifeCost(1)", "new PayLifeCost(2)"),
            ),
            (
                "horizon",
                edited(HORIZON, "ability.addCost(new PayLifeCost(1));", ""),
            ),
            (
                "horizon",
                edited(
                    HORIZON,
                    "StaticFilters.FILTER_CARD_LAND_A, false, true",
                    "StaticFilters.FILTER_CARD_LAND_A, false, false",
                ),
            ),
            (
                "horizon",
                edited(
                    HORIZON,
                    "StaticFilters.FILTER_CARD_LAND_A",
                    "StaticFilters.FILTER_CARD_A_PERMANENT",
                ),
            ),
            (
                "horizon",
                edited(HORIZON, "new GenericManaCost(3)", "new GenericManaCost(2)"),
            ),
            (
                "horizon",
                edited(
                    HORIZON,
                    "new DrawCardSourceControllerEffect(1)",
                    "new DrawCardSourceControllerEffect(2)",
                ),
            ),
            (
                "horizon",
                edited(HORIZON, "new GenericManaCost(1)", "new GenericManaCost(0)"),
            ),
            (
                "horizon",
                edited(HORIZON, "ability.addCost(new SacrificeSourceCost());", ""),
            ),
            (
                "horizon",
                edited(
                    HORIZON,
                    "import mage.abilities.mana.AnyColorLandsProduceManaAbility;",
                    "",
                ),
            ),
            (
                "horizon",
                edited(
                    HORIZON,
                    "public final class HorizonOfProgress extends CardImpl {",
                    "public final class HorizonOfProgress extends CardImpl {\n    private int extra = 0;",
                ),
            ),
            // Forsaken Monument: filters, anthem, trigger class, spell trigger.
            (
                "monument",
                edited(MONUMENT, "filter.add(ColorlessPredicate.instance);", ""),
            ),
            (
                "monument",
                edited(
                    MONUMENT,
                    "new FilterCreaturePermanent(\"colorless creatures\")",
                    "new FilterCreaturePermanent(\"creatures\")",
                ),
            ),
            (
                "monument",
                edited(
                    MONUMENT,
                    "2, 2, Duration.WhileOnBattlefield",
                    "3, 3, Duration.WhileOnBattlefield",
                ),
            ),
            (
                "monument",
                edited(
                    MONUMENT,
                    "2, 2, Duration.WhileOnBattlefield",
                    "2, 2, Duration.EndOfTurn",
                ),
            ),
            (
                "monument",
                edited(MONUMENT, "this.supertype.add(SuperType.LEGENDARY);", ""),
            ),
            (
                "monument",
                edited(
                    MONUMENT,
                    "new ForsakenMonumentTriggeredManaAbility()",
                    "new ForsakenMonumentTriggeredManaAbility(1)",
                ),
            ),
            (
                "monument",
                edited(MONUMENT, "Mana.ColorlessMana(1)", "Mana.ColorlessMana(2)"),
            ),
            (
                "monument",
                edited(
                    MONUMENT,
                    "mEvent.getMana().getColorless() > 0",
                    "mEvent.getMana().getColorless() >= 0",
                ),
            ),
            (
                "monument",
                edited(
                    MONUMENT,
                    "isControlledBy(event.getPlayerId())",
                    "!isControlledBy(event.getPlayerId())",
                ),
            ),
            (
                "monument",
                edited(
                    MONUMENT,
                    "GameEvent.EventType.TAPPED_FOR_MANA",
                    "GameEvent.EventType.MANA_ADDED",
                ),
            ),
            (
                "monument",
                edited(MONUMENT, "new GainLifeEffect(2)", "new GainLifeEffect(3)"),
            ),
            (
                "monument",
                edited(MONUMENT, "filter2, false", "filter2, true"),
            ),
            (
                "monument",
                edited(MONUMENT, "filter2.add(ColorlessPredicate.instance);", ""),
            ),
            ("monument", edited(MONUMENT, "\"{5}\"", "\"{4}\"")),
            (
                "monument",
                edited(MONUMENT, "import mage.game.events.TappedForManaEvent;", ""),
            ),
        ];
        for (index, (card, source)) in cases.into_iter().enumerate() {
            let result = match card {
                "beacon" => beacon(&source),
                "horizon" => horizon(&source),
                _ => monument(&source),
            };
            assert!(result.is_err(), "case {index}: {card} accepted:\n{source}");
        }
    }
}
