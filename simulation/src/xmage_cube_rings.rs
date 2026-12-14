//! Exact-shape extraction of the last two cards whose primary constructor uses no ability
//! constructor the other extractors map, at the pinned XMage commit:
//!
//! - Cosmic Cube (an artifact): exactly, in order, `this.addAbility(new WardAbility(new
//!   ManaCostsImpl<>("{N}"), false))` and `this.addAbility(new
//!   AttacksWithCreaturesTriggeredAbility(new CosmicCubeEffect(), 1))`, with the card-local
//!   `CosmicCubeEffect` verified token-for-token (`COSMIC_CUBE_EFFECT`: the greatest power
//!   among attacking creatures you control, 0 if none; the top six cards; cast one with mana
//!   value at most that power for free; the rest that are still in the library to the bottom
//!   in a random order);
//! - Rings of Brighthearth (an artifact): exactly `this.addAbility(new
//!   ActivateAbilityTriggeredAbility(new DoIfCostPaid(new CopyStackObjectEffect(), new
//!   ManaCostsImpl<>("{N}")), filter, SetTargetPointer.SPELL))`, where `filter` is the class's
//!   only member before the constructor, verified token-for-token with its static initializer
//!   (`RINGS_FILTER`: `FilterActivatedOrTriggeredAbility` plus `NotManaAbilityPredicate`).
//!
//! Every statement of the primary constructor must be the `super(...)` call or one of the
//! statements above (argument-exact, in order), the imports the semantics depend on must be
//! present, the card must declare exactly its card class (and Cosmic Cube's one local class),
//! and the parsed card must match its exact IR shape (`ir::is_cosmic_cube_card`,
//! `ir::is_rings_of_brighthearth_card`), or extraction fails closed. A source naming neither
//! `CosmicCubeEffect` nor `ActivateAbilityTriggeredAbility` is not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Context, Result, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Cost, Effect, ManaSymbol, Trigger, TriggerEvent,
    TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};

/// Cosmic Cube's card-local one-shot effect class at the pinned commit.
pub(crate) const COSMIC_CUBE_EFFECT_NAME: &str = "CosmicCubeEffect";
pub(crate) const COSMIC_CUBE_EFFECT: &str = r#"class CosmicCubeEffect extends OneShotEffect {

    CosmicCubeEffect() {
        super(Outcome.Benefit);
        staticText = "look at the top six cards of your library. You may cast a spell from among them "
                + "with mana value less than or equal to the greatest power among attacking creatures "
                + "you control without paying its mana cost. Put the rest on the bottom of your library "
                + "in a random order";
    }

    private CosmicCubeEffect(final CosmicCubeEffect effect) {
        super(effect);
    }

    @Override
    public CosmicCubeEffect copy() {
        return new CosmicCubeEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player player = game.getPlayer(source.getControllerId());
        if (player == null) {
            return false;
        }
        int greatestPower = game.getBattlefield()
                .getActivePermanents(
                        StaticFilters.FILTER_PERMANENT_CREATURES,
                        source.getControllerId(), source, game
                )
                .stream()
                .filter(permanent -> permanent.isAttacking())
                .mapToInt(permanent -> permanent.getPower().getValue())
                .max()
                .orElse(0);
        Cards cards = new CardsImpl(player.getLibrary().getTopCards(game, 6));
        FilterCard filter = new FilterCard();
        filter.add(new ManaValuePredicate(ComparisonType.OR_LESS, greatestPower));
        CardUtil.castSpellWithAttributesForFree(player, source, game, cards, filter);
        cards.retainZone(Zone.LIBRARY, game);
        player.putCardsOnBottomOfLibrary(cards, game, source, false);
        return true;
    }
}"#;

/// Rings of Brighthearth's class members before its primary constructor at the pinned commit:
/// the stack-object filter and its static initializer.
pub(crate) const RINGS_FILTER: &str = r#"private static final FilterStackObject filter = new FilterActivatedOrTriggeredAbility("an ability, if it isn't a mana ability");

    static {
        filter.add(NotManaAbilityPredicate.instance);
    }"#;

const COSMIC_CUBE_IMPORTS: &[&str] = &[
    "mage.abilities.common.AttacksWithCreaturesTriggeredAbility",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.keyword.WardAbility",
    "mage.cards.Cards",
    "mage.cards.CardsImpl",
    "mage.constants.ComparisonType",
    "mage.constants.Zone",
    "mage.filter.FilterCard",
    "mage.filter.StaticFilters",
    "mage.filter.predicate.mageobject.ManaValuePredicate",
    "mage.util.CardUtil",
];

const RINGS_IMPORTS: &[&str] = &[
    "mage.abilities.common.ActivateAbilityTriggeredAbility",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.common.CopyStackObjectEffect",
    "mage.abilities.effects.common.DoIfCostPaid",
    "mage.constants.SetTargetPointer",
    "mage.filter.FilterStackObject",
    "mage.filter.common.FilterActivatedOrTriggeredAbility",
    "mage.filter.predicate.other.NotManaAbilityPredicate",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    CosmicCube,
    Rings,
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

fn generic_cost(amount: &str) -> Result<Cost> {
    let amount: u8 = amount.parse()?;
    if amount == 0 {
        bail!("unmapped {{0}} cost");
    }
    Ok(Cost::Mana(vec![ManaSymbol::Generic(amount)]))
}

/// The comment-stripped class members between the card class's opening brace and its primary
/// constructor.
fn members_before_constructor(source: &str, class: &str) -> Result<String> {
    let source = strip_comments(source);
    let declaration = Regex::new(&format!(
        r"public\s+final\s+class\s+{class}\s+extends\s+CardImpl\s*\{{"
    ))?;
    let open = declaration
        .find(&source)
        .with_context(|| format!("missing card class {class}"))?
        .end();
    let constructor = Regex::new(&format!(r"public\s+{class}\s*\(\s*UUID"))?;
    let start = constructor
        .find_at(&source, open)
        .with_context(|| format!("missing primary constructor of {class}"))?
        .start();
    Ok(source[open..start].to_owned())
}

/// Extract Cosmic Cube or Rings of Brighthearth; `Ok(None)` if the primary constructor names
/// neither `CosmicCubeEffect` nor `ActivateAbilityTriggeredAbility`, an error for any deviation
/// from the exact shapes.
pub fn extract_cube_rings(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let body = strip_comments(primary_constructor_body(source)?);
    let markers = [
        (COSMIC_CUBE_EFFECT_NAME, Shape::CosmicCube),
        ("ActivateAbilityTriggeredAbility", Shape::Rings),
    ];
    let claimed: Vec<_> = markers
        .iter()
        .filter(|(marker, _)| body.contains(marker))
        .map(|(_, shape)| *shape)
        .collect();
    let shape = match claimed.as_slice() {
        [] => return Ok(None),
        [shape] => *shape,
        _ => bail!("unmapped combination of Cosmic Cube's and Rings of Brighthearth's statements"),
    };
    let superclass = Regex::new(
        r#"^super\s*\(\s*ownerId\s*,\s*setInfo\s*,\s*new\s+CardType\s*\[\s*\]\s*\{\s*CardType\.[A-Z_]+(?:\s*,\s*CardType\.[A-Z_]+)*\s*\}\s*,\s*"[{}A-Z0-9/]*"\s*\)$"#,
    )?;
    let ward = Regex::new(
        r#"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+WardAbility\s*\(\s*new\s+ManaCostsImpl\s*<\s*>\s*\(\s*"\{(\d+)\}"\s*\)\s*,\s*false\s*\)\s*\)$"#,
    )?;
    let cube_trigger = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+AttacksWithCreaturesTriggeredAbility\s*\(\s*new\s+CosmicCubeEffect\s*\(\s*\)\s*,\s*1\s*\)\s*\)$",
    )?;
    let rings_trigger = Regex::new(
        r#"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+ActivateAbilityTriggeredAbility\s*\(\s*new\s+DoIfCostPaid\s*\(\s*new\s+CopyStackObjectEffect\s*\(\s*\)\s*,\s*new\s+ManaCostsImpl\s*<\s*>\s*\(\s*"\{(\d+)\}"\s*\)\s*\)\s*,\s*filter\s*,\s*SetTargetPointer\s*\.\s*SPELL\s*\)\s*\)$"#,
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
        if shape == Shape::CosmicCube
            && let Some(captures) = ward.captures(statement)
        {
            abilities.push(triggered(
                TriggerEvent::BecomesTargetOfOpponentObject,
                vec![Effect::CounterTargetingObjectUnlessItsControllerPays {
                    cost: generic_cost(&captures[1])?,
                }],
            ));
            mapped.extend(["WardAbility", "ManaCostsImpl"].map(str::to_owned));
            continue;
        }
        if shape == Shape::CosmicCube && cube_trigger.is_match(statement) {
            abilities.push(triggered(
                TriggerEvent::YouAttack,
                vec![Effect::LookAtTopMayCastFreeByGreatestAttackingPower { count: 6 }],
            ));
            mapped.extend(
                [
                    "AttacksWithCreaturesTriggeredAbility",
                    COSMIC_CUBE_EFFECT_NAME,
                    "CardsImpl",
                    "FilterCard",
                    "ManaValuePredicate",
                ]
                .map(str::to_owned),
            );
            continue;
        }
        if shape == Shape::Rings
            && let Some(captures) = rings_trigger.captures(statement)
        {
            abilities.push(triggered(
                TriggerEvent::YouActivateNonManaAbility,
                vec![Effect::DoIfCostPaid {
                    cost: generic_cost(&captures[1])?,
                    effect: Box::new(Effect::CopyTriggeringAbility),
                }],
            ));
            mapped.extend(
                [
                    "ActivateAbilityTriggeredAbility",
                    "DoIfCostPaid",
                    "CopyStackObjectEffect",
                    "ManaCostsImpl",
                    "FilterActivatedOrTriggeredAbility",
                ]
                .map(str::to_owned),
            );
            continue;
        }
        bail!("unmapped Cosmic Cube or Rings of Brighthearth statement: {statement}");
    }
    if superclass_calls != 1 {
        bail!("expected exactly one superclass constructor call");
    }
    let (imports, class, classes) = match shape {
        Shape::CosmicCube => (COSMIC_CUBE_IMPORTS, "CosmicCube", 2),
        Shape::Rings => (RINGS_IMPORTS, "RingsOfBrighthearth", 1),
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
    let members = java_tokens(&members_before_constructor(source, class)?)?;
    match shape {
        Shape::CosmicCube => {
            if !members.is_empty() {
                bail!("unmapped Cosmic Cube class members before its constructor");
            }
            verify_local_class(source, COSMIC_CUBE_EFFECT_NAME, COSMIC_CUBE_EFFECT)?;
        }
        Shape::Rings => {
            if members != java_tokens(RINGS_FILTER)? {
                bail!(
                    "unmapped Rings of Brighthearth filter: expected exactly an activated-or-triggered ability that isn't a mana ability"
                );
            }
        }
    }
    let mut card = characteristics.clone();
    card.abilities = abilities;
    let exact = match shape {
        Shape::CosmicCube => crate::ir::is_cosmic_cube_card(&card),
        Shape::Rings => crate::ir::is_rings_of_brighthearth_card(&card),
    };
    if !exact {
        bail!(
            "unmapped {shape:?} card shape: the statements must make exactly Cosmic Cube's or Rings of Brighthearth's artifact"
        );
    }
    Ok(Some((card, mapped)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const COSMIC_CUBE: &str = include_str!("../references/xmage/cards/cosmic-cube/source.java");
    const RINGS: &str = include_str!("../references/xmage/cards/rings-of-brighthearth/source.java");

    fn cube(source: String) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(&source, "Cosmic Cube", "CosmicCube")
    }

    fn rings(source: String) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(&source, "Rings of Brighthearth", "RingsOfBrighthearth")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let cube_card = cube(COSMIC_CUBE.to_owned()).unwrap().card;
        assert!(crate::ir::is_cosmic_cube_card(&cube_card));
        assert_eq!(cube_card.mana_cost, [ManaSymbol::Generic(5)]);
        assert_eq!(crate::ir::ward_generic(&cube_card.abilities[0]), Some(2));
        assert_eq!(cube_card, *crate::generated::cosmic_cube::definition());
        let rings_card = rings(RINGS.to_owned()).unwrap().card;
        assert!(crate::ir::is_rings_of_brighthearth_card(&rings_card));
        assert_eq!(rings_card.mana_cost, [ManaSymbol::Generic(3)]);
        assert_eq!(
            rings_card,
            *crate::generated::rings_of_brighthearth::definition()
        );
    }

    #[test]
    fn variants_fail_closed() {
        let rejected = [
            // Cosmic Cube: ward with its hint, ward {0}, ward gone, ward twice, an attack
            // trigger for two or more attackers, an optional trigger, another effect count,
            // another comparison, a cast that pays, a non-random bottom, a missing import, an
            // extra class, a creature, abilities reordered, a class member, the AI-only path.
            cube(edited(
                COSMIC_CUBE,
                r#"new ManaCostsImpl<>("{2}"), false)"#,
                r#"new ManaCostsImpl<>("{2}"))"#,
            )),
            cube(edited(
                COSMIC_CUBE,
                r#"new ManaCostsImpl<>("{2}")"#,
                r#"new ManaCostsImpl<>("{0}")"#,
            )),
            cube(edited(
                COSMIC_CUBE,
                "        this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));\n",
                "",
            )),
            cube(edited(
                COSMIC_CUBE,
                "this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));",
                "this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));\n        this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));",
            )),
            cube(edited(
                COSMIC_CUBE,
                "new CosmicCubeEffect(), 1)",
                "new CosmicCubeEffect(), 2)",
            )),
            cube(edited(
                COSMIC_CUBE,
                "new CosmicCubeEffect(), 1)",
                "new CosmicCubeEffect(), 1, StaticFilters.FILTER_PERMANENT_CREATURES)",
            )),
            cube(edited(
                COSMIC_CUBE,
                "getTopCards(game, 6)",
                "getTopCards(game, 7)",
            )),
            cube(edited(
                COSMIC_CUBE,
                "ComparisonType.OR_LESS",
                "ComparisonType.FEWER_THAN",
            )),
            cube(edited(
                COSMIC_CUBE,
                "CardUtil.castSpellWithAttributesForFree(player, source, game, cards, filter);",
                "CardUtil.castSpellWithAttributes(player, source, game, cards, filter, null, false, false);",
            )),
            cube(edited(
                COSMIC_CUBE,
                "putCardsOnBottomOfLibrary(cards, game, source, false)",
                "putCardsOnBottomOfLibrary(cards, game, source, true)",
            )),
            cube(edited(
                COSMIC_CUBE,
                ".filter(permanent -> permanent.isAttacking())\n",
                "",
            )),
            cube(edited(COSMIC_CUBE, "import mage.util.CardUtil;\n", "")),
            cube(format!("{COSMIC_CUBE}\nclass Extra {{}}\n")),
            cube(edited(
                COSMIC_CUBE,
                "CardType.ARTIFACT}",
                "CardType.ARTIFACT, CardType.CREATURE}",
            )),
            cube(
                edited(
                    COSMIC_CUBE,
                    "        this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));\n",
                    "",
                )
                .replacen(
                    "this.addAbility(new AttacksWithCreaturesTriggeredAbility(new CosmicCubeEffect(), 1));",
                    "this.addAbility(new AttacksWithCreaturesTriggeredAbility(new CosmicCubeEffect(), 1));\n        this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));",
                    1,
                ),
            ),
            cube(edited(
                COSMIC_CUBE,
                "public final class CosmicCube extends CardImpl {\n",
                "public final class CosmicCube extends CardImpl {\n    private static final int SIX = 6;\n",
            )),
            cube(edited(
                COSMIC_CUBE,
                "this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));",
                "this.addAbility(new WardAbility(new ManaCostsImpl<>(\"{2}\"), false));\n        this.supertype.add(SuperType.LEGENDARY);",
            )),
            // Rings of Brighthearth: not optional (no DoIfCostPaid), another target pointer,
            // a mana-ability-inclusive filter, a triggered-ability filter, a missing static
            // initializer, {0}, a second trigger, a missing import, an extra class, a creature,
            // another zone.
            rings(edited(
                RINGS,
                r#"new DoIfCostPaid(new CopyStackObjectEffect(), new ManaCostsImpl<>("{2}"))"#,
                "new CopyStackObjectEffect()",
            )),
            rings(edited(RINGS, "SetTargetPointer.SPELL", "SetTargetPointer.NONE")),
            rings(edited(
                RINGS,
                "        filter.add(NotManaAbilityPredicate.instance);\n",
                "",
            )),
            rings(edited(
                RINGS,
                "new FilterActivatedOrTriggeredAbility(\"an ability, if it isn't a mana ability\")",
                "new FilterActivatedOrTriggeredAbility()",
            )),
            rings(edited(
                RINGS,
                "    static {\n        filter.add(NotManaAbilityPredicate.instance);\n    }\n",
                "",
            )),
            rings(edited(RINGS, r#"ManaCostsImpl<>("{2}")"#, r#"ManaCostsImpl<>("{0}")"#)),
            rings(edited(
                RINGS,
                "SetTargetPointer.SPELL));",
                "SetTargetPointer.SPELL));\n        this.addAbility(new ActivateAbilityTriggeredAbility(new DoIfCostPaid(new CopyStackObjectEffect(), new ManaCostsImpl<>(\"{2}\")), filter, SetTargetPointer.SPELL));",
            )),
            rings(edited(
                RINGS,
                "import mage.filter.predicate.other.NotManaAbilityPredicate;\n",
                "",
            )),
            rings(format!("{RINGS}\nclass Extra {{}}\n")),
            rings(edited(
                RINGS,
                "CardType.ARTIFACT}",
                "CardType.ARTIFACT, CardType.CREATURE}",
            )),
            rings(edited(
                RINGS,
                "new ActivateAbilityTriggeredAbility(new DoIfCostPaid",
                "new ActivateAbilityTriggeredAbility(Zone.GRAVEYARD, new DoIfCostPaid",
            )),
            rings(edited(
                RINGS,
                "new CopyStackObjectEffect()",
                "new CopyStackObjectEffect(\"it\")",
            )),
        ];
        for (index, result) in rejected.into_iter().enumerate() {
            assert!(result.is_err(), "variant {index} was accepted: {result:?}");
        }
        // Valid variants: another ward cost and another copy cost keep the exact shapes.
        let ward_three = cube(edited(
            COSMIC_CUBE,
            r#"new ManaCostsImpl<>("{2}")"#,
            r#"new ManaCostsImpl<>("{3}")"#,
        ))
        .unwrap()
        .card;
        assert_eq!(crate::ir::ward_generic(&ward_three.abilities[0]), Some(3));
        let rings_one = rings(edited(
            RINGS,
            r#"ManaCostsImpl<>("{2}")"#,
            r#"ManaCostsImpl<>("{1}")"#,
        ))
        .unwrap()
        .card;
        assert!(matches!(
            &rings_one.abilities[0].effects[0],
            Effect::DoIfCostPaid { cost: Cost::Mana(symbols), .. } if symbols == &[ManaSymbol::Generic(1)]
        ));
    }
}
