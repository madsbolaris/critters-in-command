//! Exact-shape extraction of three cards whose primary constructor uses no ability constructor
//! the other extractors map, at the pinned XMage commit:
//!
//! - Yavimaya, Cradle of Growth (a land): `this.supertype.add(SuperType.LEGENDARY)` (already
//!   read as a characteristic) and `this.addAbility(new SimpleStaticAbility(new
//!   AddBasicLandTypeAllLandsEffect(SubType.FOREST)))`, nothing else;
//! - Burgeoning (an enchantment): `this.addAbility(new BurgeoningTriggeredAbility())`, with
//!   the card-local `BurgeoningTriggeredAbility` verified token-for-token (`BURGEONING_TRIGGER`:
//!   `LAND_PLAYED`, the played land's controller is an opponent,
//!   `PutCardFromHandOntoBattlefieldEffect(StaticFilters.FILTER_CARD_LAND_A)`);
//! - Vandalblast (a sorcery): `OverloadAbility.implementOverloadAbility(this, new
//!   ManaCostsImpl<>("<cost>"), new TargetPermanent(FILTER), new DestroyTargetEffect())`, with
//!   the card-local `FILTER` verified token-for-token (`VANDALBLAST_FILTER`: a
//!   `FilterArtifactPermanent` restricted by `TargetController.NOT_YOU` and nothing else).
//!
//! Every statement of the primary constructor must be the `super(...)` call or one of the
//! statements above (argument-exact), the imports the semantics depend on must be present, the
//! card must declare no other classes, and the parsed card must match its exact IR shape
//! (`ir::is_yavimaya_card`, `ir::is_burgeoning_card`, `ir::is_vandalblast_card`), or
//! extraction fails closed. A source naming none of the three markers is not claimed
//! (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};
use regex::Regex;

use crate::ir::{Ability, AbilityKind, CardDefinition, Cost, Effect, ManaSymbol, Subtype};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};

/// Burgeoning's card-local triggered ability class at the pinned commit.
pub(crate) const BURGEONING_TRIGGER_NAME: &str = "BurgeoningTriggeredAbility";
pub(crate) const BURGEONING_TRIGGER: &str = r#"class BurgeoningTriggeredAbility extends TriggeredAbilityImpl {

    BurgeoningTriggeredAbility() {
        super(Zone.BATTLEFIELD, new PutCardFromHandOntoBattlefieldEffect(StaticFilters.FILTER_CARD_LAND_A));
    }

    private BurgeoningTriggeredAbility(final BurgeoningTriggeredAbility ability) {
        super(ability);
    }

    @Override
    public boolean checkEventType(GameEvent event, Game game) {
        return event.getType() == GameEvent.EventType.LAND_PLAYED;
    }

    @Override
    public boolean checkTrigger(GameEvent event, Game game) {
        Permanent land = game.getPermanent(event.getTargetId());
        return land != null && game.getOpponents(controllerId).contains(land.getControllerId());
    }

    @Override
    public BurgeoningTriggeredAbility copy() {
        return new BurgeoningTriggeredAbility(this);
    }

    @Override
    public String getRule() {
        return "Whenever an opponent plays a land, you may put a land card from your hand onto the battlefield.";
    }
}"#;

/// Vandalblast's locally defined filter variable name.
pub(crate) const VANDALBLAST_FILTER_VARIABLE: &str = "FILTER";

/// Vandalblast's filter declaration and its single static initializer.
pub(crate) const VANDALBLAST_FILTER: &str = r#"private static final FilterArtifactPermanent FILTER = new FilterArtifactPermanent("artifact you don't control");

    static {
        FILTER.add(TargetController.NOT_YOU.getControllerPredicate());
    }"#;

const YAVIMAYA_IMPORTS: &[&str] = &[
    "mage.abilities.common.SimpleStaticAbility",
    "mage.abilities.effects.common.continuous.AddBasicLandTypeAllLandsEffect",
    "mage.constants.SubType",
];

const BURGEONING_IMPORTS: &[&str] = &[
    "mage.abilities.TriggeredAbilityImpl",
    "mage.abilities.effects.common.PutCardFromHandOntoBattlefieldEffect",
    "mage.constants.Zone",
    "mage.filter.StaticFilters",
    "mage.game.Game",
    "mage.game.events.GameEvent",
    "mage.game.permanent.Permanent",
];

const VANDALBLAST_IMPORTS: &[&str] = &[
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.common.DestroyTargetEffect",
    "mage.abilities.keyword.OverloadAbility",
    "mage.constants.TargetController",
    "mage.filter.common.FilterArtifactPermanent",
    "mage.target.TargetPermanent",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Yavimaya,
    Burgeoning,
    Vandalblast,
}

/// Extract Yavimaya, Burgeoning, or Vandalblast; `Ok(None)` if the primary constructor names
/// none of their markers, an error for any deviation from the exact shapes.
pub fn extract_land_trigger_overload(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let body = strip_comments(primary_constructor_body(source)?);
    let markers = [
        ("AddBasicLandTypeAllLandsEffect", Shape::Yavimaya),
        (BURGEONING_TRIGGER_NAME, Shape::Burgeoning),
        ("implementOverloadAbility", Shape::Vandalblast),
    ];
    let claimed: Vec<_> = markers
        .iter()
        .filter(|(marker, _)| body.contains(marker))
        .map(|(_, shape)| *shape)
        .collect();
    let shape = match claimed.as_slice() {
        [] => return Ok(None),
        [shape] => *shape,
        _ => bail!("unmapped combination of land-type, land-played, and overload statements"),
    };
    let superclass = Regex::new(
        r#"^super\s*\(\s*ownerId\s*,\s*setInfo\s*,\s*new\s+CardType\s*\[\s*\]\s*\{\s*CardType\.[A-Z_]+(?:\s*,\s*CardType\.[A-Z_]+)*\s*\}\s*,\s*"[{}A-Z0-9/]*"\s*\)$"#,
    )?;
    let supertype =
        Regex::new(r"^this\s*\.\s*supertype\s*\.\s*add\s*\(\s*SuperType\s*\.\s*[A-Z_]+\s*\)$")?;
    let yavimaya = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+SimpleStaticAbility\s*\(\s*new\s+AddBasicLandTypeAllLandsEffect\s*\(\s*SubType\s*\.\s*FOREST\s*\)\s*\)\s*\)$",
    )?;
    let burgeoning = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+BurgeoningTriggeredAbility\s*\(\s*\)\s*\)$",
    )?;
    let overload = Regex::new(
        r#"^OverloadAbility\s*\.\s*implementOverloadAbility\s*\(\s*this\s*,\s*new\s+ManaCostsImpl\s*<\s*>\s*\(\s*"([{}A-Z0-9]+)"\s*\)\s*,\s*new\s+TargetPermanent\s*\(\s*FILTER\s*\)\s*,\s*new\s+DestroyTargetEffect\s*\(\s*\)\s*\)$"#,
    )?;

    let mut superclass_calls = 0;
    let mut abilities = Vec::new();
    let mut mapped = BTreeSet::new();
    for statement in split_statements(&body)? {
        let statement = statement.trim();
        if superclass.is_match(statement) {
            superclass_calls += 1;
            continue;
        }
        // Supertypes are characteristics, already read by `xmage::extract_card`.
        if supertype.is_match(statement) {
            continue;
        }
        if shape == Shape::Yavimaya && yavimaya.is_match(statement) {
            abilities.push(Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::AllLandsHaveBasicLandType {
                    subtype: Subtype::Forest,
                }],
            });
            mapped.extend(
                ["SimpleStaticAbility", "AddBasicLandTypeAllLandsEffect"].map(str::to_owned),
            );
            continue;
        }
        if shape == Shape::Burgeoning && burgeoning.is_match(statement) {
            abilities.push(Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(crate::ir::Trigger {
                    event: crate::ir::TriggerEvent::OpponentPlaysLand,
                    condition: None,
                    scope: crate::ir::TriggerScope::Controller,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::PutFromHandOntoBattlefield {
                    filter: crate::ir::land_card_filter(),
                    optional: true,
                    tapped: false,
                    maximum: Some(1),
                }],
            });
            mapped.extend(
                [
                    BURGEONING_TRIGGER_NAME,
                    "PutCardFromHandOntoBattlefieldEffect",
                ]
                .map(str::to_owned),
            );
            continue;
        }
        if shape == Shape::Vandalblast
            && let Some(captures) = overload.captures(statement)
        {
            let cost = crate::xmage::parse_mana_symbols(&captures[1])?;
            if cost.is_empty() || cost.contains(&ManaSymbol::X) {
                bail!("unmapped overload cost {}", &captures[1]);
            }
            let target = crate::ir::artifact_you_dont_control_target();
            abilities.push(Ability {
                kind: AbilityKind::Spell,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![target.clone()],
                effects: vec![Effect::DestroyTarget],
            });
            abilities.push(Ability {
                kind: AbilityKind::Spell,
                trigger: None,
                activation_condition: None,
                cost: Cost::Mana(cost),
                targets: vec![],
                effects: vec![Effect::DestroyEach {
                    filter: target.filter,
                }],
            });
            mapped.extend(
                [
                    "ManaCostsImpl",
                    "TargetPermanent",
                    "DestroyTargetEffect",
                    "FilterArtifactPermanent",
                ]
                .map(str::to_owned),
            );
            continue;
        }
        bail!("unmapped land-type, land-played, or overload statement: {statement}");
    }
    if superclass_calls != 1 {
        bail!("expected exactly one superclass constructor call");
    }
    let (imports, classes) = match shape {
        Shape::Yavimaya => (YAVIMAYA_IMPORTS, 1),
        Shape::Burgeoning => (BURGEONING_IMPORTS, 2),
        Shape::Vandalblast => (VANDALBLAST_IMPORTS, 1),
    };
    require_imports(source, imports)?;
    let declared = java_tokens(&strip_comments(source))?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != classes {
        bail!("unmapped class declarations: expected {classes}, found {declared}");
    }
    match shape {
        Shape::Yavimaya => {}
        Shape::Burgeoning => {
            verify_local_class(source, BURGEONING_TRIGGER_NAME, BURGEONING_TRIGGER)?
        }
        Shape::Vandalblast => crate::xmage_spell::utility::verify_fragment(
            source,
            VANDALBLAST_FILTER,
            VANDALBLAST_FILTER_VARIABLE,
            1,
        )?,
    }
    let mut card = characteristics.clone();
    card.abilities = abilities;
    let exact = match shape {
        Shape::Yavimaya => crate::ir::is_yavimaya_card(&card),
        Shape::Burgeoning => crate::ir::is_burgeoning_card(&card),
        Shape::Vandalblast => crate::ir::is_vandalblast_card(&card),
    };
    if !exact {
        bail!(
            "unmapped {shape:?} card shape: the statements must make exactly Yavimaya, Cradle of Growth's land, Burgeoning's enchantment, or Vandalblast's sorcery"
        );
    }
    Ok(Some((card, mapped)))
}

fn require_imports(source: &str, imports: &[&str]) -> Result<()> {
    for import in imports {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const YAVIMAYA: &str =
        include_str!("../references/xmage/cards/yavimaya-cradle-of-growth/source.java");
    const BURGEONING: &str = include_str!("../references/xmage/cards/burgeoning/source.java");
    const VANDALBLAST: &str = include_str!("../references/xmage/cards/vandalblast/source.java");

    fn extract(source: &str, name: &str, class: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, name, class)
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let yavimaya = extract(
            YAVIMAYA,
            "Yavimaya, Cradle of Growth",
            "YavimayaCradleOfGrowth",
        )
        .unwrap()
        .card;
        assert!(crate::ir::is_yavimaya_card(&yavimaya));
        assert_eq!(yavimaya.supertypes, [crate::ir::Supertype::Legendary]);
        assert_eq!(
            yavimaya,
            *crate::generated::yavimaya_cradle_of_growth::definition()
        );
        let burgeoning = extract(BURGEONING, "Burgeoning", "Burgeoning")
            .unwrap()
            .card;
        assert!(crate::ir::is_burgeoning_card(&burgeoning));
        assert_eq!(burgeoning.mana_cost, [ManaSymbol::Green]);
        assert_eq!(burgeoning, *crate::generated::burgeoning::definition());
        let vandalblast = extract(VANDALBLAST, "Vandalblast", "Vandalblast")
            .unwrap()
            .card;
        assert!(crate::ir::is_vandalblast_card(&vandalblast));
        assert_eq!(vandalblast.mana_cost, [ManaSymbol::Red]);
        assert_eq!(
            vandalblast.abilities[1].cost,
            Cost::Mana(vec![ManaSymbol::Generic(4), ManaSymbol::Red])
        );
        assert_eq!(vandalblast, *crate::generated::vandalblast::definition());
    }

    #[test]
    fn variants_fail_closed() {
        let yavimaya = |source: String| {
            extract(
                &source,
                "Yavimaya, Cradle of Growth",
                "YavimayaCradleOfGrowth",
            )
        };
        let burgeoning = |source: String| extract(&source, "Burgeoning", "Burgeoning");
        let vandalblast = |source: String| extract(&source, "Vandalblast", "Vandalblast");
        let rejected = [
            // Yavimaya: another basic land type, a second ability, a subtype, a mana ability,
            // a missing import, a nonland, a duplicated grant.
            yavimaya(edited(YAVIMAYA, "SubType.FOREST)))", "SubType.ISLAND)))")),
            yavimaya(edited(
                YAVIMAYA,
                "this.supertype.add(SuperType.LEGENDARY);",
                "this.supertype.add(SuperType.LEGENDARY);\n        this.addAbility(new GreenManaAbility());",
            )),
            yavimaya(edited(
                YAVIMAYA,
                "this.supertype.add(SuperType.LEGENDARY);",
                "this.supertype.add(SuperType.LEGENDARY);\n        this.subtype.add(SubType.FOREST);",
            )),
            yavimaya(edited(YAVIMAYA, "import mage.constants.SubType;\n", "")),
            yavimaya(edited(YAVIMAYA, "CardType.LAND}", "CardType.ENCHANTMENT}")),
            yavimaya(edited(
                YAVIMAYA,
                "this.addAbility(new SimpleStaticAbility(new AddBasicLandTypeAllLandsEffect(SubType.FOREST)));",
                "this.addAbility(new SimpleStaticAbility(new AddBasicLandTypeAllLandsEffect(SubType.FOREST)));\n        this.addAbility(new SimpleStaticAbility(new AddBasicLandTypeAllLandsEffect(SubType.FOREST)));",
            )),
            yavimaya(edited(
                YAVIMAYA,
                "new SimpleStaticAbility(new AddBasicLandTypeAllLandsEffect(SubType.FOREST))",
                "new SimpleStaticAbility(Zone.GRAVEYARD, new AddBasicLandTypeAllLandsEffect(SubType.FOREST))",
            )),
            // Burgeoning: the trigger class edited (any controller, tapped put, another
            // filter, another event), a second trigger, an extra class, a nonenchantment.
            burgeoning(edited(
                BURGEONING,
                "return land != null && game.getOpponents(controllerId).contains(land.getControllerId());",
                "return land != null;",
            )),
            burgeoning(edited(
                BURGEONING,
                "FILTER_CARD_LAND_A));",
                "FILTER_CARD_LAND_A, false, true));",
            )),
            burgeoning(edited(
                BURGEONING,
                "FILTER_CARD_LAND_A));",
                "FILTER_CARD_A_PERMANENT));",
            )),
            burgeoning(edited(
                BURGEONING,
                "EventType.LAND_PLAYED",
                "EventType.ENTERS_THE_BATTLEFIELD",
            )),
            burgeoning(edited(
                BURGEONING,
                "this.addAbility(new BurgeoningTriggeredAbility());",
                "this.addAbility(new BurgeoningTriggeredAbility());\n        this.addAbility(new BurgeoningTriggeredAbility());",
            )),
            burgeoning(format!("{BURGEONING}\nclass Extra {{}}\n")),
            burgeoning(edited(
                BURGEONING,
                "CardType.ENCHANTMENT}",
                "CardType.ARTIFACT}",
            )),
            burgeoning(edited(
                BURGEONING,
                "import mage.filter.StaticFilters;\n",
                "",
            )),
            // Vandalblast: the filter widened (any controller) or renamed, another target, an
            // extra effect, an {X} overload, an instant.
            vandalblast(edited(
                VANDALBLAST,
                "FILTER.add(TargetController.NOT_YOU.getControllerPredicate());",
                "FILTER.add(TargetController.OPPONENT.getControllerPredicate());",
            )),
            vandalblast(edited(
                VANDALBLAST,
                "        FILTER.add(TargetController.NOT_YOU.getControllerPredicate());\n",
                "",
            )),
            vandalblast(edited(
                VANDALBLAST,
                "new TargetPermanent(FILTER)",
                "new TargetPermanent()",
            )),
            vandalblast(edited(
                VANDALBLAST,
                "new DestroyTargetEffect());",
                "new DestroyTargetEffect(), new DestroyTargetEffect());",
            )),
            vandalblast(edited(VANDALBLAST, "\"{4}{R}\"", "\"{X}{R}\"")),
            vandalblast(edited(
                VANDALBLAST,
                "CardType.SORCERY}",
                "CardType.INSTANT}",
            )),
            vandalblast(edited(
                VANDALBLAST,
                "new DestroyTargetEffect());",
                "new DestroyTargetEffect());\n        FILTER.add(TokenPredicate.TRUE);",
            )),
            vandalblast(edited(
                VANDALBLAST,
                "import mage.constants.TargetController;\n",
                "",
            )),
        ];
        for (index, result) in rejected.into_iter().enumerate() {
            assert!(result.is_err(), "variant {index} was accepted: {result:?}");
        }
        // A valid variant: a different overload cost is still the exact shape.
        let cheaper = vandalblast(edited(VANDALBLAST, "\"{4}{R}\"", "\"{3}{R}\""))
            .unwrap()
            .card;
        assert_eq!(
            cheaper.abilities[1].cost,
            Cost::Mana(vec![ManaSymbol::Generic(3), ManaSymbol::Red])
        );
    }
}
