//! Exact-shape extraction of two cards whose primary constructor uses no ability constructor
//! the other extractors map, at the pinned XMage commit:
//!
//! - Mole Module (an artifact Vehicle): `this.subtype.add(SubType.VEHICLE)` and the printed
//!   power/toughness (characteristics), then exactly, in order, `this.addAbility(new
//!   MenaceAbility(false))`, `this.addAbility(new DealsCombatDamageToAPlayerTriggeredAbility(new
//!   MoleModuleEffect(), false))`, and `this.addAbility(new CrewAbility(<N>))`, with the
//!   card-local `MoleModuleEffect` verified token-for-token (`MOLE_MODULE_EFFECT`: mill four,
//!   then `TargetCard(0, 1, Zone.ALL, StaticFilters.FILTER_CARD_PERMANENT)` chosen among the
//!   milled cards and moved to the battlefield);
//! - Displaced Dinosaurs (a creature): `this.subtype.add(SubType.DINOSAUR)` and the printed
//!   power/toughness, then exactly `this.addAbility(new SimpleStaticAbility(new
//!   DisplacedDinosaursEntersBattlefieldEffect()))`, with the card-local replacement effect
//!   verified token-for-token (`DISPLACED_DINOSAURS_EFFECT`: `ENTERS_THE_BATTLEFIELD`, the
//!   entering permanent is controlled by the source's controller, historic, and not the
//!   source; it gets creature, Dinosaur, and base 7/7 with `Duration.Custom` on a
//!   `FixedTarget` to the entering object).
//!
//! Every statement of the primary constructor must be the `super(...)` call, a characteristic
//! statement, or one of the statements above (argument-exact, in order), the imports the
//! semantics depend on must be present, the card must declare exactly its card class and the
//! one local class, and the parsed card must match its exact IR shape
//! (`ir::is_mole_module_card`, `ir::is_displaced_dinosaurs_card`), or extraction fails closed.
//! A source naming neither local class is not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Cost, Effect, Keyword, Trigger, TriggerEvent,
    TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};

/// Mole Module's card-local one-shot effect class at the pinned commit.
pub(crate) const MOLE_MODULE_EFFECT_NAME: &str = "MoleModuleEffect";
pub(crate) const MOLE_MODULE_EFFECT: &str = r#"class MoleModuleEffect extends OneShotEffect {

    MoleModuleEffect() {
        super(Outcome.Benefit);
        staticText = "mill four cards. You may put a permanent card from among them onto the battlefield";
    }

    private MoleModuleEffect(final MoleModuleEffect effect) {
        super(effect);
    }

    @Override
    public MoleModuleEffect copy() {
        return new MoleModuleEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player player = game.getPlayer(source.getControllerId());
        if (player == null) {
            return false;
        }
        Cards cards = player.millCards(4, source, game);
        TargetCard target = new TargetCard(0, 1, Zone.ALL, StaticFilters.FILTER_CARD_PERMANENT);
        player.choose(outcome, cards, target, source, game);
        player.moveCards(new CardsImpl(target.getTargets()), Zone.BATTLEFIELD, source, game);
        return true;
    }
}"#;

/// Displaced Dinosaurs' card-local replacement effect class at the pinned commit.
pub(crate) const DISPLACED_DINOSAURS_EFFECT_NAME: &str =
    "DisplacedDinosaursEntersBattlefieldEffect";
pub(crate) const DISPLACED_DINOSAURS_EFFECT: &str = r#"class DisplacedDinosaursEntersBattlefieldEffect extends ReplacementEffectImpl {

    DisplacedDinosaursEntersBattlefieldEffect() {
        super(Duration.WhileOnBattlefield, Outcome.BoostCreature);
        staticText = "As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature in addition to its other types. <i>(Artifacts, legendaries, and Sagas are historic.)</i>";
    }

    private DisplacedDinosaursEntersBattlefieldEffect(mage.cards.d.DisplacedDinosaursEntersBattlefieldEffect effect) {
        super(effect);
    }

    @Override
    public boolean checksEventType(GameEvent event, Game game) {
        return event.getType() == GameEvent.EventType.ENTERS_THE_BATTLEFIELD;
    }

    @Override
    public boolean applies(GameEvent event, Ability source, Game game) {
        Permanent historic = ((EntersTheBattlefieldEvent) event).getTarget();
        return historic != null && historic.isControlledBy(source.getControllerId())
                && historic.isHistoric(game)
                && !event.getTargetId().equals(source.getSourceId());
    }

    @Override
    public boolean replaceEvent(GameEvent event, Ability source, Game game) {
        Permanent historic = ((EntersTheBattlefieldEvent) event).getTarget();
        if (historic != null) {
            TargetPointer blueprintTarget = new FixedTarget(historic.getId(), historic.getZoneChangeCounter(game) + 1);
            ContinuousEffect creatureEffect = new AddCardTypeTargetEffect(Duration.Custom, CardType.CREATURE);
            creatureEffect.setTargetPointer(blueprintTarget.copy());
            game.addEffect(creatureEffect, source);
            ContinuousEffect dinosaurEffect = new AddCardSubTypeTargetEffect(SubType.DINOSAUR, Duration.Custom);
            dinosaurEffect.setTargetPointer(blueprintTarget.copy());
            game.addEffect(dinosaurEffect, source);
            ContinuousEffect sevenSevenEffect = new SetBasePowerToughnessTargetEffect(7, 7, Duration.Custom);
            sevenSevenEffect.setTargetPointer(blueprintTarget.copy());
            game.addEffect(sevenSevenEffect, source);
        }
        return false;
    }

    @Override
    public mage.cards.d.DisplacedDinosaursEntersBattlefieldEffect copy() {
        return new mage.cards.d.DisplacedDinosaursEntersBattlefieldEffect(this);
    }
}"#;

const MOLE_MODULE_IMPORTS: &[&str] = &[
    "mage.MageInt",
    "mage.constants.SubType",
    "mage.constants.Zone",
    "mage.filter.StaticFilters",
    "mage.target.TargetCard",
    "mage.abilities.keyword.MenaceAbility",
    "mage.abilities.common.DealsCombatDamageToAPlayerTriggeredAbility",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.keyword.CrewAbility",
    "mage.cards.CardsImpl",
];

const DISPLACED_DINOSAURS_IMPORTS: &[&str] = &[
    "mage.MageInt",
    "mage.abilities.common.SimpleStaticAbility",
    "mage.abilities.effects.ContinuousEffect",
    "mage.abilities.effects.ReplacementEffectImpl",
    "mage.abilities.effects.common.continuous.AddCardSubTypeTargetEffect",
    "mage.abilities.effects.common.continuous.AddCardTypeTargetEffect",
    "mage.abilities.effects.common.continuous.SetBasePowerToughnessTargetEffect",
    "mage.constants.Duration",
    "mage.constants.SubType",
    "mage.constants.CardType",
    "mage.game.events.EntersTheBattlefieldEvent",
    "mage.game.events.GameEvent",
    "mage.target.targetpointer.FixedTarget",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    MoleModule,
    DisplacedDinosaurs,
}

fn plain(kind: AbilityKind, cost: Cost, effects: Vec<Effect>) -> Ability {
    Ability {
        kind,
        trigger: None,
        activation_condition: None,
        cost,
        targets: vec![],
        effects,
    }
}

/// Extract Mole Module or Displaced Dinosaurs; `Ok(None)` if the primary constructor names
/// neither local class, an error for any deviation from the exact shapes.
pub fn extract_vehicle_historic(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let body = strip_comments(primary_constructor_body(source)?);
    let markers = [
        (MOLE_MODULE_EFFECT_NAME, Shape::MoleModule),
        (DISPLACED_DINOSAURS_EFFECT_NAME, Shape::DisplacedDinosaurs),
    ];
    let claimed: Vec<_> = markers
        .iter()
        .filter(|(marker, _)| body.contains(marker))
        .map(|(_, shape)| *shape)
        .collect();
    let shape = match claimed.as_slice() {
        [] => return Ok(None),
        [shape] => *shape,
        _ => bail!("unmapped combination of Mole Module's and Displaced Dinosaurs' statements"),
    };
    let superclass = Regex::new(
        r#"^super\s*\(\s*ownerId\s*,\s*setInfo\s*,\s*new\s+CardType\s*\[\s*\]\s*\{\s*CardType\.[A-Z_]+(?:\s*,\s*CardType\.[A-Z_]+)*\s*\}\s*,\s*"[{}A-Z0-9/]*"\s*\)$"#,
    )?;
    let subtype =
        Regex::new(r"^this\s*\.\s*subtype\s*\.\s*add\s*\(\s*SubType\s*\.\s*([A-Z_]+)\s*\)$")?;
    let pt = Regex::new(r"^this\s*\.\s*(power|toughness)\s*=\s*new\s+MageInt\s*\(\s*\d+\s*\)$")?;
    let menace = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+MenaceAbility\s*\(\s*false\s*\)\s*\)$",
    )?;
    let mole_trigger = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+DealsCombatDamageToAPlayerTriggeredAbility\s*\(\s*new\s+MoleModuleEffect\s*\(\s*\)\s*,\s*false\s*\)\s*\)$",
    )?;
    let crew = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+CrewAbility\s*\(\s*(\d+)\s*\)\s*\)$",
    )?;
    let displaced = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+SimpleStaticAbility\s*\(\s*new\s+DisplacedDinosaursEntersBattlefieldEffect\s*\(\s*\)\s*\)\s*\)$",
    )?;

    let mut superclass_calls = 0;
    let mut subtypes = Vec::new();
    let mut pt_fields = Vec::new();
    let mut abilities = Vec::new();
    let mut mapped = BTreeSet::new();
    for statement in split_statements(&body)? {
        let statement = statement.trim();
        if superclass.is_match(statement) {
            superclass_calls += 1;
            continue;
        }
        // Subtypes and power/toughness are characteristics, already read by
        // `xmage::extract_card`; they are only counted here.
        if let Some(captures) = subtype.captures(statement) {
            subtypes.push(captures[1].to_owned());
            continue;
        }
        if let Some(captures) = pt.captures(statement) {
            pt_fields.push(captures[1].to_owned());
            continue;
        }
        if shape == Shape::MoleModule && menace.is_match(statement) {
            abilities.push(plain(
                AbilityKind::Static,
                Cost::None,
                vec![Effect::StaticSourceKeyword {
                    keyword: Keyword::Menace,
                }],
            ));
            mapped.insert("MenaceAbility".to_owned());
            continue;
        }
        if shape == Shape::MoleModule && mole_trigger.is_match(statement) {
            let mut ability = plain(
                AbilityKind::Triggered,
                Cost::None,
                vec![Effect::MillThenMayPutPermanentFromMilled { count: 4 }],
            );
            ability.trigger = Some(Trigger {
                event: TriggerEvent::DealsCombatDamageToPlayer,
                condition: None,
                scope: TriggerScope::Controller,
            });
            abilities.push(ability);
            mapped.extend(
                [
                    "DealsCombatDamageToAPlayerTriggeredAbility",
                    MOLE_MODULE_EFFECT_NAME,
                    "TargetCard",
                    "CardsImpl",
                ]
                .map(str::to_owned),
            );
            continue;
        }
        if shape == Shape::MoleModule
            && let Some(captures) = crew.captures(statement)
        {
            let power: u8 = captures[1].parse()?;
            if power == 0 {
                bail!("unmapped crew 0");
            }
            abilities.push(plain(
                AbilityKind::Activated,
                Cost::CrewPower(power),
                vec![Effect::BecomesArtifactCreatureUntilEndOfTurn],
            ));
            mapped.insert("CrewAbility".to_owned());
            continue;
        }
        if shape == Shape::DisplacedDinosaurs && displaced.is_match(statement) {
            abilities.push(plain(
                AbilityKind::Static,
                Cost::None,
                vec![Effect::HistoricEntersAsCreature {
                    power: 7,
                    toughness: 7,
                    subtype: crate::ir::dinosaur_subtype(),
                }],
            ));
            mapped.extend(
                [
                    "SimpleStaticAbility",
                    DISPLACED_DINOSAURS_EFFECT_NAME,
                    "FixedTarget",
                    "AddCardTypeTargetEffect",
                    "AddCardSubTypeTargetEffect",
                    "SetBasePowerToughnessTargetEffect",
                ]
                .map(str::to_owned),
            );
            continue;
        }
        bail!("unmapped Mole Module or Displaced Dinosaurs statement: {statement}");
    }
    if superclass_calls != 1 {
        bail!("expected exactly one superclass constructor call");
    }
    let expected_subtype = match shape {
        Shape::MoleModule => "VEHICLE",
        Shape::DisplacedDinosaurs => "DINOSAUR",
    };
    if subtypes != [expected_subtype] {
        bail!("unmapped subtypes {subtypes:?}: expected exactly {expected_subtype}");
    }
    if pt_fields != ["power", "toughness"] {
        bail!("unmapped power/toughness statements {pt_fields:?}");
    }
    mapped.insert("MageInt".to_owned());
    let (imports, local_name, local_class) = match shape {
        Shape::MoleModule => (
            MOLE_MODULE_IMPORTS,
            MOLE_MODULE_EFFECT_NAME,
            MOLE_MODULE_EFFECT,
        ),
        Shape::DisplacedDinosaurs => (
            DISPLACED_DINOSAURS_IMPORTS,
            DISPLACED_DINOSAURS_EFFECT_NAME,
            DISPLACED_DINOSAURS_EFFECT,
        ),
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
    if declared != 2 {
        bail!("unmapped class declarations: expected 2, found {declared}");
    }
    verify_local_class(source, local_name, local_class)?;
    let mut card = characteristics.clone();
    card.abilities = abilities;
    let exact = match shape {
        Shape::MoleModule => crate::ir::is_mole_module_card(&card),
        Shape::DisplacedDinosaurs => crate::ir::is_displaced_dinosaurs_card(&card),
    };
    if !exact {
        bail!(
            "unmapped {shape:?} card shape: the statements must make exactly Mole Module's Vehicle or Displaced Dinosaurs' creature"
        );
    }
    Ok(Some((card, mapped)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::ManaSymbol;

    const MOLE_MODULE: &str = include_str!("../references/xmage/cards/mole-module/source.java");
    const DISPLACED_DINOSAURS: &str =
        include_str!("../references/xmage/cards/displaced-dinosaurs/source.java");

    fn mole(source: String) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(&source, "Mole Module", "MoleModule")
    }

    fn displaced(source: String) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(&source, "Displaced Dinosaurs", "DisplacedDinosaurs")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let module = mole(MOLE_MODULE.to_owned()).unwrap().card;
        assert!(crate::ir::is_mole_module_card(&module));
        assert_eq!(module.mana_cost, [ManaSymbol::Generic(5)]);
        assert_eq!((module.power, module.toughness), (6, 6));
        assert_eq!(module.abilities[2].cost, Cost::CrewPower(2));
        assert_eq!(module, *crate::generated::mole_module::definition());
        let dinosaurs = displaced(DISPLACED_DINOSAURS.to_owned()).unwrap().card;
        assert!(crate::ir::is_displaced_dinosaurs_card(&dinosaurs));
        assert_eq!(
            dinosaurs.mana_cost,
            [ManaSymbol::Generic(5), ManaSymbol::Green, ManaSymbol::Green]
        );
        assert_eq!(
            dinosaurs,
            *crate::generated::displaced_dinosaurs::definition()
        );
    }

    #[test]
    fn variants_fail_closed() {
        let rejected = [
            // Mole Module: menace with its hint, no menace, a second trigger, the trigger
            // optional, mill three, a creature-card or land-card filter, put two, put tapped,
            // another event, the abilities reordered, a missing import, an extra class, a
            // creature, an extra subtype, no subtype, crew 0.
            mole(edited(MOLE_MODULE, "new MenaceAbility(false)", "new MenaceAbility()")),
            mole(edited(
                MOLE_MODULE,
                "        this.addAbility(new MenaceAbility(false));\n",
                "",
            )),
            mole(edited(
                MOLE_MODULE,
                "this.addAbility(new CrewAbility(2));",
                "this.addAbility(new CrewAbility(2));\n        this.addAbility(new DealsCombatDamageToAPlayerTriggeredAbility(new MoleModuleEffect(), false));",
            )),
            mole(edited(
                MOLE_MODULE,
                "new MoleModuleEffect(), false)",
                "new MoleModuleEffect(), true)",
            )),
            mole(edited(
                MOLE_MODULE,
                "player.millCards(4, source, game)",
                "player.millCards(3, source, game)",
            )),
            mole(edited(
                MOLE_MODULE,
                "StaticFilters.FILTER_CARD_PERMANENT);",
                "StaticFilters.FILTER_CARD_CREATURE);",
            )),
            mole(edited(
                MOLE_MODULE,
                "StaticFilters.FILTER_CARD_PERMANENT);",
                "StaticFilters.FILTER_CARD_LAND);",
            )),
            mole(edited(
                MOLE_MODULE,
                "new TargetCard(0, 1, Zone.ALL",
                "new TargetCard(0, 2, Zone.ALL",
            )),
            mole(edited(
                MOLE_MODULE,
                "Zone.BATTLEFIELD, source, game);",
                "Zone.BATTLEFIELD, source, game, true, false, false, null);",
            )),
            mole(edited(
                MOLE_MODULE,
                "Zone.BATTLEFIELD, source, game);",
                "Zone.HAND, source, game);",
            )),
            mole(edited(
                MOLE_MODULE,
                "        this.addAbility(new MenaceAbility(false));\n",
                "",
            )
            .replacen(
                "this.addAbility(new CrewAbility(2));",
                "this.addAbility(new CrewAbility(2));\n        this.addAbility(new MenaceAbility(false));",
                1,
            )),
            mole(edited(MOLE_MODULE, "import mage.cards.CardsImpl;\n", "")),
            mole(format!("{MOLE_MODULE}\nclass Extra {{}}\n")),
            mole(edited(
                MOLE_MODULE,
                "CardType.ARTIFACT}",
                "CardType.ARTIFACT, CardType.CREATURE}",
            )),
            mole(edited(
                MOLE_MODULE,
                "this.subtype.add(SubType.VEHICLE);",
                "this.subtype.add(SubType.VEHICLE);\n        this.subtype.add(SubType.EQUIPMENT);",
            )),
            mole(edited(MOLE_MODULE, "this.subtype.add(SubType.VEHICLE);", "")),
            mole(edited(MOLE_MODULE, "new CrewAbility(2)", "new CrewAbility(0)")),
            mole(edited(
                MOLE_MODULE,
                "new CrewAbility(2)",
                "new CrewAbility(2, new TapSourceCost())",
            )),
            // Displaced Dinosaurs: another P/T, another subtype, a non-Custom duration, the
            // source not excluded, any controller, no historic check, a second ability, the
            // effect in another zone, a legendary, a missing import, an extra class.
            displaced(edited(
                DISPLACED_DINOSAURS,
                "SetBasePowerToughnessTargetEffect(7, 7,",
                "SetBasePowerToughnessTargetEffect(6, 6,",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "AddCardSubTypeTargetEffect(SubType.DINOSAUR,",
                "AddCardSubTypeTargetEffect(SubType.ELEMENTAL,",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "new AddCardTypeTargetEffect(Duration.Custom, CardType.CREATURE)",
                "new AddCardTypeTargetEffect(Duration.EndOfTurn, CardType.CREATURE)",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "\n                && !event.getTargetId().equals(source.getSourceId());",
                ";",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "historic != null && historic.isControlledBy(source.getControllerId())\n                && historic.isHistoric(game)",
                "historic != null\n                && historic.isHistoric(game)",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "\n                && historic.isHistoric(game)",
                "",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "this.addAbility(new SimpleStaticAbility(new DisplacedDinosaursEntersBattlefieldEffect()));",
                "this.addAbility(new SimpleStaticAbility(new DisplacedDinosaursEntersBattlefieldEffect()));\n        this.addAbility(new SimpleStaticAbility(new DisplacedDinosaursEntersBattlefieldEffect()));",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "new SimpleStaticAbility(new DisplacedDinosaursEntersBattlefieldEffect())",
                "new SimpleStaticAbility(Zone.GRAVEYARD, new DisplacedDinosaursEntersBattlefieldEffect())",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "this.subtype.add(SubType.DINOSAUR);",
                "this.supertype.add(SuperType.LEGENDARY);\n        this.subtype.add(SubType.DINOSAUR);",
            )),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "import mage.target.targetpointer.FixedTarget;\n",
                "",
            )),
            displaced(format!("{DISPLACED_DINOSAURS}\nclass Extra {{}}\n")),
            displaced(edited(
                DISPLACED_DINOSAURS,
                "CardType.CREATURE}, \"{5}{G}{G}\"",
                "CardType.ARTIFACT}, \"{5}{G}{G}\"",
            )),
        ];
        for (index, result) in rejected.into_iter().enumerate() {
            assert!(result.is_err(), "variant {index} was accepted: {result:?}");
        }
        // Valid variants: another crew number and another printed power/toughness keep the
        // exact shapes.
        let crew_three = mole(edited(
            MOLE_MODULE,
            "new CrewAbility(2)",
            "new CrewAbility(3)",
        ))
        .unwrap()
        .card;
        assert_eq!(crew_three.abilities[2].cost, Cost::CrewPower(3));
        let smaller = displaced(edited(
            DISPLACED_DINOSAURS,
            "this.power = new MageInt(7);",
            "this.power = new MageInt(5);",
        ))
        .unwrap()
        .card;
        assert_eq!(smaller.power, 5);
    }
}
