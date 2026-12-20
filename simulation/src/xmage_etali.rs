//! Exact-shape extraction of Etali, Primal Conqueror (a `TransformingDoubleFacedCard`) at the
//! pinned XMage commit. Every statement of the primary constructor must match, in order, its
//! expected statement template token for token (see `xmage_sokenzan_utopia_rex::match_template`);
//! the imports the semantics depend on must be present, the class must have no members before
//! its constructor, its two card-local effect classes must match the pinned source token for
//! token (comments aside), and the parsed card must match `ir::is_etali_card`, or extraction
//! fails closed.
//!
//! - front face (left half): legendary Elder Dinosaur creature {5}{R}{R} 7/7 with
//!   `TrampleAbility`, `EntersBattlefieldTriggeredAbility(new EtaliPrimalConquerorEffect())`
//!   (each player exiles until a nonland card; cast any number free), and
//!   `ActivateAsSorceryActivatedAbility(new TransformSourceEffect(), new
//!   ManaCostsImpl<>("{9}{G/P}"))`;
//! - back face (right half): "Etali, Primal Sickness", legendary Phyrexian Elder Dinosaur
//!   creature 11/11 with color indicator "RG" (red and green), `TrampleAbility`,
//!   `IndestructibleAbility`, and `DealsCombatDamageToAPlayerTriggeredAbility(new
//!   EtaliPrimalSicknessEffect(), false, true)` (that many poison counters).
//!
//! Claimed by the class declaration `EtaliPrimalConqueror extends TransformingDoubleFacedCard`,
//! so any deviation fails closed; every other source is not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, CardType, Color, Condition, Cost, Effect, Keyword,
    ManaSymbol, OtherFace, Subtype, Supertype, Trigger, TriggerEvent, TriggerScope,
};
use crate::xmage::{Extraction, count_semantic_nodes, java_tokens};
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::match_template;

const CLASS: &str = "EtaliPrimalConqueror";

const IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.ActivateAsSorceryActivatedAbility",
    "mage.abilities.common.DealsCombatDamageToAPlayerTriggeredAbility",
    "mage.abilities.common.EntersBattlefieldTriggeredAbility",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.effects.common.TransformSourceEffect",
    "mage.abilities.keyword.IndestructibleAbility",
    "mage.abilities.keyword.TrampleAbility",
    "mage.cards.*",
    "mage.constants.*",
    "mage.counters.CounterType",
    "mage.filter.StaticFilters",
    "mage.game.Game",
    "mage.players.Player",
    "mage.util.CardUtil",
];

const STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new SuperType[]{SuperType.LEGENDARY}, new CardType[]{CardType.CREATURE}, new SubType[]{SubType.ELDER, SubType.DINOSAUR}, "{5}{R}{R}", "Etali, Primal Sickness", new SuperType[]{SuperType.LEGENDARY}, new CardType[]{CardType.CREATURE}, new SubType[]{SubType.PHYREXIAN, SubType.ELDER, SubType.DINOSAUR}, "RG")"#,
    "this.getLeftHalfCard().setPT(7, 7)",
    "this.getLeftHalfCard().addAbility(TrampleAbility.getInstance())",
    "this.getLeftHalfCard().addAbility(new EntersBattlefieldTriggeredAbility(new EtaliPrimalConquerorEffect()))",
    r#"this.getLeftHalfCard().addAbility(new ActivateAsSorceryActivatedAbility(new TransformSourceEffect(), new ManaCostsImpl<>("{9}{G/P}")))"#,
    "this.getRightHalfCard().setPT(11, 11)",
    "this.getRightHalfCard().addAbility(TrampleAbility.getInstance())",
    "this.getRightHalfCard().addAbility(IndestructibleAbility.getInstance())",
    "this.getRightHalfCard().addAbility(new DealsCombatDamageToAPlayerTriggeredAbility(new EtaliPrimalSicknessEffect(), false, true))",
];

/// The two card-local effect classes, verbatim from the pinned source (compared token for
/// token, comments and whitespace aside).
const LOCAL_CLASSES: &str = r#"
class EtaliPrimalConquerorEffect extends OneShotEffect {

    EtaliPrimalConquerorEffect() {
        super(Outcome.Benefit);
        staticText = "each player exiles cards from the top of their library until they exile a nonland card. " +
                "You may cast any number of spells from among the nonland cards exiled this way without paying their mana costs";
    }

    private EtaliPrimalConquerorEffect(final EtaliPrimalConquerorEffect effect) {
        super(effect);
    }

    @Override
    public EtaliPrimalConquerorEffect copy() {
        return new EtaliPrimalConquerorEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player controller = game.getPlayer(source.getControllerId());
        if (controller == null) {
            return false;
        }
        Cards cards = new CardsImpl();
        for (UUID playerId : game.getState().getPlayersInRange(source.getControllerId(), game)) {
            Player player = game.getPlayer(playerId);
            if (player == null) {
                continue;
            }
            for (Card card : player.getLibrary().getCards(game)) {
                player.moveCards(card, Zone.EXILED, source, game);
                if (!card.isLand(game)) {
                    cards.add(card);
                    break;
                }
            }
        }
        game.processAction();
        cards.retainZone(Zone.EXILED, game);
        CardUtil.castMultipleWithAttributeForFree(controller, source, game, cards, StaticFilters.FILTER_CARD);
        return true;
    }
}

class EtaliPrimalSicknessEffect extends OneShotEffect {

    EtaliPrimalSicknessEffect() {
        super(Outcome.Benefit);
        staticText = "they get that many poison counters";
    }

    private EtaliPrimalSicknessEffect(final EtaliPrimalSicknessEffect effect) {
        super(effect);
    }

    @Override
    public EtaliPrimalSicknessEffect copy() {
        return new EtaliPrimalSicknessEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player player = game.getPlayer(getTargetPointer().getFirst(game, source));
        int damage = (Integer) getValue("damage");
        return player != null && player.addCounters(CounterType.POISON.createInstance(damage), source.getControllerId(), source, game);
    }
}
"#;

fn named(values: &[&str]) -> Vec<Subtype> {
    values
        .iter()
        .map(|value| Subtype::Named((*value).to_owned()))
        .collect()
}

fn keyword(keyword: Keyword) -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::StaticSourceKeyword { keyword }],
    }
}

fn triggered(event: TriggerEvent, effect: Effect) -> Ability {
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
        effects: vec![effect],
    }
}

/// Etali, Primal Conqueror as the IR represents it (`ir::is_etali_card`).
pub fn etali_definition() -> CardDefinition {
    let back = CardDefinition {
        name: "Etali, Primal Sickness".into(),
        mana_cost: vec![],
        supertypes: vec![Supertype::Legendary],
        card_types: vec![CardType::Creature],
        subtypes: named(&["PHYREXIAN", "ELDER", "DINOSAUR"]),
        power: 11,
        toughness: 11,
        abilities: vec![
            keyword(Keyword::Trample),
            keyword(Keyword::Indestructible),
            triggered(
                TriggerEvent::DealsCombatDamageToPlayer,
                Effect::DamagedPlayerGetsPoisonCountersEqualToDamage,
            ),
        ],
        other_face: None,
    };
    CardDefinition {
        name: "Etali, Primal Conqueror".into(),
        mana_cost: vec![ManaSymbol::Generic(5), ManaSymbol::Red, ManaSymbol::Red],
        supertypes: vec![Supertype::Legendary],
        card_types: vec![CardType::Creature],
        subtypes: named(&["ELDER", "DINOSAUR"]),
        power: 7,
        toughness: 7,
        abilities: vec![
            keyword(Keyword::Trample),
            triggered(
                TriggerEvent::EntersBattlefield,
                Effect::EachPlayerExilesUntilNonlandYouMayCastFree,
            ),
            Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: Some(Condition::SorcerySpeed),
                cost: Cost::Mana(vec![ManaSymbol::Generic(9), ManaSymbol::PhyrexianGreen]),
                targets: vec![],
                effects: vec![Effect::TransformSource],
            },
        ],
        other_face: Some(Box::new(OtherFace::TransformBack {
            face: back,
            color_indicator: vec![Color::Red, Color::Green],
        })),
    }
}

/// Extract Etali, Primal Conqueror; `Ok(None)` if the source does not declare
/// `EtaliPrimalConqueror extends TransformingDoubleFacedCard`, an error for any deviation from
/// the exact shape (or a canonical name other than the card's).
pub fn extract_etali(
    source: &str,
    canonical_name: &str,
    expected_xmage_class: &str,
) -> Result<Option<Extraction>> {
    let stripped = strip_comments(source);
    let declaration = Regex::new(
        r"public\s+final\s+class\s+([A-Za-z][A-Za-z0-9_]*)\s+extends\s+TransformingDoubleFacedCard\s*\{",
    )?;
    let Some(captures) = declaration.captures(&stripped) else {
        return Ok(None);
    };
    if &captures[1] != CLASS {
        bail!(
            "unsupported transforming double-faced card class {}",
            &captures[1]
        );
    }
    if expected_xmage_class != CLASS || canonical_name != "Etali, Primal Conqueror" {
        bail!("{CLASS} requires its canonical name and class");
    }
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    if statements.len() != STATEMENTS.len() {
        bail!(
            "unmapped Etali, Primal Conqueror constructor: expected exactly {} statements in order, found {}",
            STATEMENTS.len(),
            statements.len()
        );
    }
    for (statement, template) in statements.iter().zip(STATEMENTS) {
        match match_template(statement.trim(), template)? {
            Some(captures) if captures.is_empty() => {}
            _ => bail!(
                "unmapped Etali, Primal Conqueror statement (expected `{template}`): {}",
                statement.trim()
            ),
        }
    }
    for import in IMPORTS {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let class_open = captures.get(0).expect("whole match").end();
    let constructor = Regex::new(&format!(r"public\s+{CLASS}\s*\("))?
        .find(&stripped[class_open..])
        .map(|found| class_open + found.start());
    let Some(constructor) = constructor else {
        bail!("missing primary Etali, Primal Conqueror constructor");
    };
    if !java_tokens(&stripped[class_open..constructor])?.is_empty() {
        bail!("unmapped Etali, Primal Conqueror class members before its constructor");
    }
    let Some(locals) = stripped.find("class EtaliPrimalConquerorEffect") else {
        bail!("missing card-local EtaliPrimalConquerorEffect");
    };
    if java_tokens(&stripped[locals..])? != java_tokens(LOCAL_CLASSES)? {
        bail!("unmapped Etali, Primal Conqueror card-local effect classes");
    }
    let declared = java_tokens(&stripped)?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != 3 {
        bail!(
            "unmapped class declarations: expected 3 (the card and its two effects), found {declared}"
        );
    }
    let card = etali_definition();
    card.validate().map_err(|error| anyhow::anyhow!(error))?;
    if !crate::ir::is_etali_card(&card) {
        bail!("unmapped Etali, Primal Conqueror card shape");
    }
    Ok(Some(Extraction {
        semantic_nodes: count_semantic_nodes(&card),
        card,
        source_sha256: format!("{:x}", Sha256::digest(source.as_bytes())),
        mapped_constructors: [
            "TrampleAbility",
            "EntersBattlefieldTriggeredAbility",
            "EtaliPrimalConquerorEffect",
            "ActivateAsSorceryActivatedAbility",
            "TransformSourceEffect",
            "ManaCostsImpl",
            "IndestructibleAbility",
            "DealsCombatDamageToAPlayerTriggeredAbility",
            "EtaliPrimalSicknessEffect",
            "CardsImpl",
        ]
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<BTreeSet<_>>(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str =
        include_str!("../references/xmage/cards/etali-primal-conqueror/source.java");

    fn extract(source: &str) -> Result<Extraction> {
        crate::xmage::extract_card(source, "Etali, Primal Conqueror", CLASS)
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_source_extracts_exactly() {
        let extraction = extract(SOURCE).unwrap();
        assert!(crate::ir::is_etali_card(&extraction.card));
        assert_eq!(
            extraction.card,
            *crate::generated::etali_primal_conqueror::definition()
        );
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            SOURCE,
            "        // Trample\n        this.getLeftHalfCard()",
            "        // IndestructibleAbility.getInstance() (comment only)\n        this.getLeftHalfCard()",
        );
        assert_eq!(extract(&commented).unwrap().card, etali_definition());
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_etali(grip, "Krosan Grip", "KrosanGrip")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<String> = vec![
            edited(SOURCE, "\"{5}{R}{R}\"", "\"{4}{R}{R}\""),
            edited(SOURCE, "setPT(7, 7)", "setPT(7, 6)"),
            edited(SOURCE, "setPT(11, 11)", "setPT(10, 11)"),
            edited(SOURCE, "\"RG\"", "\"R\""),
            edited(SOURCE, "\"{9}{G/P}\"", "\"{9}{G}\""),
            edited(
                SOURCE,
                "new ActivateAsSorceryActivatedAbility(",
                "new SimpleActivatedAbility(",
            ),
            edited(
                SOURCE,
                "this.getRightHalfCard().addAbility(IndestructibleAbility.getInstance());",
                "",
            ),
            edited(SOURCE, "SubType.PHYREXIAN, ", ""),
            edited(
                SOURCE,
                "new EtaliPrimalSicknessEffect(), false, true",
                "new EtaliPrimalSicknessEffect(), true, true",
            ),
            edited(
                SOURCE,
                "if (!card.isLand(game)) {",
                "if (card.isCreature(game)) {",
            ),
            edited(
                SOURCE,
                "StaticFilters.FILTER_CARD",
                "StaticFilters.FILTER_CARD_CREATURE",
            ),
            edited(
                SOURCE,
                "CounterType.POISON.createInstance(damage)",
                "CounterType.POISON.createInstance(1)",
            ),
            edited(
                SOURCE,
                "public final class EtaliPrimalConqueror extends TransformingDoubleFacedCard {",
                "public final class EtaliPrimalConqueror extends TransformingDoubleFacedCard {\n    private int extra = 0;",
            ),
            edited(SOURCE, "import mage.util.CardUtil;", ""),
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
