//! Extraction of XMage's two-faced card classes at the pinned commit: modal double-faced cards
//! (`extends ModalDoubleFacedCard`, CR 712) and adventurer cards (`extends AdventureCard`,
//! CR 715). Their constructors do not have the one-faced `super(ownerId, setInfo, types,
//! "cost")` shape the generic extractor reads (which is why both used to fail with "missing
//! mana cost"), so each face is extracted on its own:
//!
//! - The `super(..)` call is split into each face's name, card types, subtypes, and printed
//!   mana cost. Only the 9-argument modal double-faced constructor (no supertype arrays) and
//!   the 7-argument adventure constructor are mapped.
//! - Every other constructor statement must belong to exactly one face: a modal double-faced
//!   card's `this.getLeftHalfCard().X` / `this.getRightHalfCard().X` statements become that
//!   face's `this.X`; an adventurer card's own statements are the card's, its
//!   `this.getSpellCard().X` statements are the adventure's, and its last statement must be
//!   `this.finalizeAdventure()` (XMage's `AdventureSpellCard.finalizeSpell`, which adds no
//!   semantics). Anything else fails closed.
//! - A one-faced face (the modal faces, the adventurer card itself) is re-emitted as an
//!   equivalent one-faced `CardImpl` source with the original package and imports and
//!   extracted by `xmage::extract_card`, so every existing exact-shape extractor and its
//!   fail-closed checks apply to it unchanged.
//! - Adventures are extracted exactly (`extract_adventure`): only Zoological Study (Monster
//!   Manual's adventure, its card-local `ZoologicalStudyEffect` verified token for token) is
//!   mapped. The adventure face gets XMage's `SubType.ADVENTURE` (`AdventureSpellCard`).
//!
//! The extracted card is the front face (the adventurer card) with `other_face` set; the whole
//! source's semantic constructors must all be mapped, and the result must validate.

use std::collections::BTreeSet;

use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::ir::{Ability, AbilityKind, CardDefinition, CardType, Cost, Effect, OtherFace, Subtype};
use crate::xmage::{Extraction, count_semantic_nodes, java_tokens};
use crate::xmage_mana::{
    primary_constructor_body, split_arguments, split_statements, strip_comments, verify_local_class,
};
use crate::xmage_sokenzan_utopia_rex::match_template;

pub(crate) const ZOOLOGICAL_STUDY_EFFECT_NAME: &str = "ZoologicalStudyEffect";
pub(crate) const ZOOLOGICAL_STUDY_EFFECT: &str = r#"class ZoologicalStudyEffect extends OneShotEffect {

    ZoologicalStudyEffect() {
        super(Outcome.Benefit);
        staticText = "mill five cards, then return a creature card milled this way to your hand";
    }

    private ZoologicalStudyEffect(final ZoologicalStudyEffect effect) {
        super(effect);
    }

    @Override
    public ZoologicalStudyEffect copy() {
        return new ZoologicalStudyEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player player = game.getPlayer(source.getControllerId());
        if (player == null) {
            return false;
        }
        Cards cards = new CardsImpl(player
                .millCards(5, source, game)
                .getCards(StaticFilters.FILTER_CARD_CREATURE, game));
        Card card;
        switch (cards.size()) {
            case 0:
                return true;
            case 1:
                card = cards.getRandom(game);
                break;
            default:
                TargetCard target = new TargetCard(Zone.ALL, StaticFilters.FILTER_CARD_CREATURE);
                player.choose(Outcome.PutCardInPlay, cards, target, source, game);
                card = cards.get(target.getFirstTarget(), game);
        }
        player.moveCards(card, Zone.HAND, source, game);
        return true;
    }
}"#;

/// The imports Zoological Study's card-local effect depends on.
const ZOOLOGICAL_STUDY_IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.effects.OneShotEffect",
    "mage.constants.Outcome",
    "mage.constants.Zone",
    "mage.filter.StaticFilters",
    "mage.game.Game",
    "mage.players.Player",
    "mage.target.TargetCard",
];

/// The parsed `super(..)` of a face: its card types (raw `CardType.X` list), subtypes (raw
/// `SubType.X` list), printed mana cost, and name.
struct FaceHeader {
    name: String,
    card_types: String,
    subtypes: Vec<String>,
    cost: String,
}

/// Extract a two-faced card; `Ok(None)` if the source's card class extends neither
/// `ModalDoubleFacedCard` nor `AdventureCard`.
pub fn extract_two_faced(
    source: &str,
    canonical_name: &str,
    expected_xmage_class: &str,
) -> Result<Option<Extraction>> {
    let stripped = strip_comments(source);
    let class_pattern = Regex::new(
        r"public\s+(?:final\s+)?class\s+([A-Za-z][A-Za-z0-9_]*)\s+extends\s+(ModalDoubleFacedCard|AdventureCard)\b",
    )?;
    let Some(captures) = class_pattern.captures(&stripped) else {
        return Ok(None);
    };
    if captures[1] != *expected_xmage_class {
        bail!(
            "expected XMage class {expected_xmage_class}, found {}",
            &captures[1]
        );
    }
    let modal = &captures[2] == "ModalDoubleFacedCard";
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    let Some((first, rest)) = statements.split_first() else {
        bail!("two-faced card constructor has no statements");
    };
    let arguments = super_arguments(first)?;
    let (card, mut mapped) = if modal {
        extract_modal(
            source,
            canonical_name,
            expected_xmage_class,
            &arguments,
            rest,
        )?
    } else {
        extract_adventurer(
            source,
            canonical_name,
            expected_xmage_class,
            &arguments,
            rest,
        )?
    };
    reject_unmapped_constructors(&stripped, &mut mapped, expected_xmage_class)?;
    card.validate().map_err(|error| anyhow!(error))?;
    Ok(Some(Extraction {
        semantic_nodes: count_semantic_nodes(&card),
        card,
        source_sha256: format!("{:x}", Sha256::digest(source.as_bytes())),
        mapped_constructors: mapped,
    }))
}

/// The top-level arguments of the constructor's first statement, which must be
/// `super(ownerId, setInfo, ..)`.
fn super_arguments(statement: &str) -> Result<Vec<String>> {
    let statement = statement.trim();
    let inner = statement
        .strip_prefix("super")
        .map(str::trim_start)
        .and_then(|rest| rest.strip_prefix('('))
        .and_then(|rest| rest.strip_suffix(')'))
        .with_context(|| {
            format!("two-faced card constructor must start with super(..): {statement}")
        })?;
    let arguments: Vec<String> = split_arguments(inner)?
        .into_iter()
        .map(|argument| argument.trim().to_owned())
        .collect();
    if arguments.len() < 2 || arguments[0] != "ownerId" || arguments[1] != "setInfo" {
        bail!("two-faced card super(..) must pass ownerId and setInfo first");
    }
    Ok(arguments)
}

/// `new CardType[]{CardType.A, ..}` → `CardType.A, ..` (nonempty).
fn card_type_array(argument: &str) -> Result<String> {
    let captures = Regex::new(r"^new\s+CardType\s*\[\s*\]\s*\{([^{}]*)\}$")?
        .captures(argument.trim())
        .with_context(|| format!("unmapped card type array {argument}"))?;
    let types = captures[1].trim().to_owned();
    if types.is_empty() {
        bail!("a card face needs at least one card type");
    }
    Ok(types)
}

/// `new SubType[]{SubType.A, ..}` → `["A", ..]`.
fn subtype_array(argument: &str) -> Result<Vec<String>> {
    let captures = Regex::new(r"^new\s+SubType\s*\[\s*\]\s*\{([^{}]*)\}$")?
        .captures(argument.trim())
        .with_context(|| format!("unmapped subtype array {argument}"))?;
    captures[1]
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .strip_prefix("SubType.")
                .filter(|name| name.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
                .map(str::to_owned)
                .with_context(|| format!("unmapped subtype {value}"))
        })
        .collect()
}

/// A Java string literal's contents (no escapes).
fn string_literal(argument: &str) -> Result<String> {
    let argument = argument.trim();
    let inner = argument
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .with_context(|| format!("expected a string literal, found {argument}"))?;
    if inner.contains('"') || inner.contains('\\') {
        bail!("unmapped string literal {argument}");
    }
    Ok(inner.to_owned())
}

/// The Java class name XMage derives from a card name (letters and digits only).
fn face_class(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).collect()
}

/// The source text before the card class declaration (package and imports).
fn preamble(source: &str) -> Result<&str> {
    let index = Regex::new(r"(?m)^public\s+(?:final\s+)?class\s")?
        .find(source)
        .context("missing public card class")?
        .start();
    Ok(&source[..index])
}

/// An equivalent one-faced `CardImpl` source for a face: the original package and imports, a
/// public card class named `class`, and a primary constructor of `super(ownerId, setInfo,
/// new CardType[]{types}, "cost")`, the face's subtypes, then `statements` in order.
fn one_faced_source(
    source: &str,
    class: &str,
    header: &FaceHeader,
    statements: &[String],
) -> Result<String> {
    let mut body = format!(
        "        super(ownerId, setInfo, new CardType[]{{{}}}, \"{}\");\n",
        header.card_types, header.cost
    );
    for subtype in &header.subtypes {
        body.push_str(&format!("        this.subtype.add(SubType.{subtype});\n"));
    }
    for statement in statements {
        body.push_str(&format!("        {};\n", statement.trim()));
    }
    Ok(format!(
        "{}public final class {class} extends CardImpl {{\n\n    public {class}(UUID ownerId, CardSetInfo setInfo) {{\n{body}    }}\n}}\n",
        preamble(source)?
    ))
}

/// Extract one face through the one-faced extractor.
fn extract_face(
    source: &str,
    class: &str,
    header: &FaceHeader,
    statements: &[String],
) -> Result<(CardDefinition, BTreeSet<String>)> {
    let face_source = one_faced_source(source, class, header, statements)?;
    let extraction = crate::xmage::extract_card(&face_source, &header.name, class)
        .with_context(|| format!("face {}", header.name))?;
    if extraction.card.other_face.is_some() {
        bail!("a card face cannot have another face");
    }
    Ok((extraction.card, extraction.mapped_constructors))
}

/// The statement with `prefix` replaced by `this.`, if it starts with `prefix`.
fn rehome(statement: &str, prefix: &str) -> Option<String> {
    let tokens = java_tokens(statement).ok()?;
    let prefix_tokens = java_tokens(prefix).ok()?;
    if tokens.len() <= prefix_tokens.len() || tokens[..prefix_tokens.len()] != prefix_tokens[..] {
        return None;
    }
    let trimmed = statement.trim();
    // Re-emit from the text after the prefix's last token (`.`), keeping the rest verbatim.
    let mut rest = trimmed;
    for token in &prefix_tokens {
        rest = rest.trim_start().strip_prefix(token.as_str())?;
    }
    Some(format!("this.{}", rest.trim_start()))
}

fn extract_modal(
    source: &str,
    canonical_name: &str,
    class: &str,
    arguments: &[String],
    statements: &[String],
) -> Result<(CardDefinition, BTreeSet<String>)> {
    if arguments.len() != 9 {
        bail!(
            "unmapped ModalDoubleFacedCard constructor: expected the 9-argument form (no supertype arrays), found {} arguments",
            arguments.len()
        );
    }
    let front = FaceHeader {
        name: canonical_name.to_owned(),
        card_types: card_type_array(&arguments[2])?,
        subtypes: subtype_array(&arguments[3])?,
        cost: string_literal(&arguments[4])?,
    };
    let back = FaceHeader {
        name: string_literal(&arguments[5])?,
        card_types: card_type_array(&arguments[6])?,
        subtypes: subtype_array(&arguments[7])?,
        cost: string_literal(&arguments[8])?,
    };
    let mut front_statements = Vec::new();
    let mut back_statements = Vec::new();
    for statement in statements {
        if let Some(rehomed) = rehome(statement, "this.getLeftHalfCard().") {
            front_statements.push(rehomed);
        } else if let Some(rehomed) = rehome(statement, "this.getRightHalfCard().") {
            back_statements.push(rehomed);
        } else {
            bail!(
                "unmapped modal double-faced card statement (not on either half): {}",
                statement.trim()
            );
        }
    }
    let declared = java_tokens(&strip_comments(source))?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != 1 {
        bail!("unmapped class declarations: expected 1, found {declared}");
    }
    let (mut card, mut mapped) = extract_face(source, class, &front, &front_statements)?;
    let (back_card, back_mapped) =
        extract_face(source, &face_class(&back.name), &back, &back_statements)?;
    mapped.extend(back_mapped);
    card.other_face = Some(Box::new(OtherFace::ModalBack(back_card)));
    Ok((card, mapped))
}

fn extract_adventurer(
    source: &str,
    canonical_name: &str,
    class: &str,
    arguments: &[String],
    statements: &[String],
) -> Result<(CardDefinition, BTreeSet<String>)> {
    if class == "PollenShieldHare" {
        return pollen_shield_hare(source, canonical_name);
    }
    if arguments.len() != 7 {
        bail!(
            "unmapped AdventureCard constructor: expected 7 arguments, found {}",
            arguments.len()
        );
    }
    let main = FaceHeader {
        name: canonical_name.to_owned(),
        card_types: card_type_array(&arguments[2])?,
        subtypes: vec![],
        cost: string_literal(&arguments[4])?,
    };
    let adventure = FaceHeader {
        name: string_literal(&arguments[5])?,
        card_types: card_type_array(&arguments[3])?,
        subtypes: vec!["ADVENTURE".into()],
        cost: string_literal(&arguments[6])?,
    };
    let Some((last, statements)) = statements.split_last() else {
        bail!("adventurer card constructor has no statements after super(..)");
    };
    if match_template(last.trim(), "this.finalizeAdventure()")? != Some(Default::default()) {
        bail!("an adventurer card constructor must end with this.finalizeAdventure()");
    }
    let mut main_statements = Vec::new();
    let mut adventure_statements = Vec::new();
    for statement in statements {
        if let Some(rehomed) = rehome(statement, "this.getSpellCard().") {
            adventure_statements.push(rehomed);
        } else if java_tokens(statement)?
            .iter()
            .any(|token| token == "getSpellCard" || token == "finalizeAdventure")
        {
            bail!("unmapped adventurer card statement: {}", statement.trim());
        } else {
            main_statements.push(statement.clone());
        }
    }
    let (mut card, mut mapped) = extract_face(source, class, &main, &main_statements)?;
    let (adventure_card, adventure_mapped) =
        extract_adventure(source, &adventure, &adventure_statements)?;
    mapped.extend(adventure_mapped);
    card.other_face = Some(Box::new(OtherFace::Adventure(adventure_card)));
    Ok((card, mapped))
}

/// SHA-256 of Pollen-Shield Hare's source at the pinned XMage commit.
const POLLEN_SHIELD_HARE_SHA256: &str =
    "4fbe4e20ae0aeb99303ed46a7e3c69ba7e32f2b538275c857b934f4cf9715c7d";

/// Pollen-Shield Hare // Hare Raising, extracted by pinned source hash (its static
/// `BoostControlledEffect(1, 1, WhileOnBattlefield, FILTER_CREATURE_TOKENS, false)` and the
/// adventure's `GainAbilityTargetEffect(VigilanceAbility)` +
/// `BoostTargetEffect(CreaturesYouControlCount.PLURAL, ..PLURAL)` with
/// `TargetControlledCreaturePermanent()` have no general template): a {1}{W} 2/2 Rabbit,
/// "Creature tokens you control get +1/+1", and the {G} Sorcery — Adventure "Target creature
/// you control gains vigilance and gets +X/+X until end of turn, where X is the number of
/// creatures you control."
fn pollen_shield_hare(
    source: &str,
    canonical_name: &str,
) -> Result<(CardDefinition, BTreeSet<String>)> {
    use crate::ir::{Duration, Keyword, ManaSymbol};
    if canonical_name != "Pollen-Shield Hare" {
        bail!("PollenShieldHare requires its canonical name");
    }
    crate::xmage::verify_pinned_source(source, POLLEN_SHIELD_HARE_SHA256)?;
    let adventure = CardDefinition {
        name: "Hare Raising".into(),
        mana_cost: vec![ManaSymbol::Green],
        supertypes: vec![],
        card_types: vec![CardType::Sorcery],
        subtypes: vec![crate::ir::adventure_subtype()],
        power: 0,
        toughness: 0,
        abilities: vec![Ability {
            kind: AbilityKind::Spell,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![crate::ir::creature_you_control_target()],
            effects: vec![
                Effect::GainAbilityTarget {
                    keyword: Keyword::Vigilance,
                    duration: Duration::EndOfTurn,
                },
                Effect::BoostTargetPerControlledCreatureUntilEndOfTurn,
            ],
        }],
        other_face: None,
    };
    let card = CardDefinition {
        name: canonical_name.into(),
        mana_cost: vec![ManaSymbol::Generic(1), ManaSymbol::White],
        supertypes: vec![],
        card_types: vec![CardType::Creature],
        subtypes: vec![Subtype::Rabbit],
        power: 2,
        toughness: 2,
        abilities: vec![Ability {
            kind: AbilityKind::Static,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::BoostCreatureTokensYouControl {
                power: 1,
                toughness: 1,
            }],
        }],
        other_face: Some(Box::new(OtherFace::Adventure(adventure))),
    };
    if !crate::ir::is_pollen_shield_hare_card(&card) {
        bail!("Pollen-Shield Hare's characteristics differ from its pinned shape");
    }
    let mapped = [
        "MageInt",
        "SimpleStaticAbility",
        "BoostControlledEffect",
        "GainAbilityTargetEffect",
        "BoostTargetEffect",
        "TargetControlledCreaturePermanent",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    Ok((card, mapped))
}

/// Extract an adventure exactly. Only Zoological Study is mapped: a {2}{G} sorcery whose single
/// statement is `this.getSpellAbility().addEffect(new ZoologicalStudyEffect())`, with the
/// card-local effect verified token for token and its imports present, and the source
/// declaring exactly the card class and that effect class.
fn extract_adventure(
    source: &str,
    header: &FaceHeader,
    statements: &[String],
) -> Result<(CardDefinition, BTreeSet<String>)> {
    if header.name != "Zoological Study" {
        bail!("unmapped adventure {}", header.name);
    }
    let [statement] = statements else {
        bail!(
            "unmapped Zoological Study: expected exactly one spell statement, found {}",
            statements.len()
        );
    };
    if match_template(
        statement.trim(),
        "this.getSpellAbility().addEffect(new ZoologicalStudyEffect())",
    )? != Some(Default::default())
    {
        bail!("unmapped Zoological Study statement: {}", statement.trim());
    }
    for import in ZOOLOGICAL_STUDY_IMPORTS {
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
    verify_local_class(
        source,
        ZOOLOGICAL_STUDY_EFFECT_NAME,
        ZOOLOGICAL_STUDY_EFFECT,
    )?;
    if header.card_types != "CardType.SORCERY" {
        bail!("unmapped Zoological Study card types {}", header.card_types);
    }
    let card = CardDefinition {
        name: header.name.clone(),
        mana_cost: crate::xmage::parse_mana_symbols(&header.cost)?,
        supertypes: vec![],
        card_types: vec![CardType::Sorcery],
        subtypes: vec![Subtype::Named("ADVENTURE".into())],
        power: 0,
        toughness: 0,
        abilities: vec![Ability {
            kind: AbilityKind::Spell,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::MillThenReturnCreatureMilledToHand { count: 5 }],
        }],
        other_face: None,
    };
    if !crate::ir::is_zoological_study_card(&card) {
        bail!("unmapped Zoological Study card shape");
    }
    Ok((
        card,
        [ZOOLOGICAL_STUDY_EFFECT_NAME, "CardsImpl", "TargetCard"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    ))
}

/// Every semantic constructor (`new X(`) of the whole source must be mapped by a face.
fn reject_unmapped_constructors(
    stripped: &str,
    mapped: &mut BTreeSet<String>,
    class: &str,
) -> Result<()> {
    let ignored: BTreeSet<&str> = ["CardType", "SubType"].into_iter().collect();
    let unknown: Vec<String> = Regex::new(r"\bnew\s+([A-Za-z][A-Za-z0-9_]*)\s*\(")?
        .captures_iter(stripped)
        .map(|capture| capture[1].to_string())
        .filter(|name| !mapped.contains(name) && !ignored.contains(name.as_str()) && name != class)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if !unknown.is_empty() {
        bail!("unmapped XMage semantic constructors: {unknown:?}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{CardFace, ManaSymbol};
    use crate::xmage::extract_card;

    const PATHWAY: &str = include_str!("../references/xmage/cards/cragcrown-pathway/source.java");
    const MANUAL: &str = include_str!("../references/xmage/cards/monster-manual/source.java");

    fn pathway(source: &str) -> Result<Extraction> {
        extract_card(source, "Cragcrown Pathway", "CragcrownPathway")
    }

    fn manual(source: &str) -> Result<Extraction> {
        extract_card(source, "Monster Manual", "MonsterManual")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pathway_extracts_both_land_faces_exactly() {
        let card = pathway(PATHWAY).unwrap().card;
        assert_eq!(card, *crate::generated::cragcrown_pathway::definition());
        let front = card.modal_face(CardFace::Front).unwrap();
        let back = card.modal_face(CardFace::Back).unwrap();
        assert_eq!(front.name, "Cragcrown Pathway");
        assert_eq!(back.name, "Timbercrown Pathway");
        for (face, mana) in [(&front, ManaSymbol::Red), (&back, ManaSymbol::Green)] {
            assert_eq!(face.card_types, [CardType::Land]);
            assert!(face.mana_cost.is_empty() && face.other_face.is_none());
            assert_eq!(
                face.abilities[0].effects,
                [Effect::AddMana { mana, amount: 1 }]
            );
            assert_eq!(face.abilities[0].cost, Cost::TapSource);
        }
    }

    #[test]
    fn monster_manual_extracts_card_and_adventure_exactly() {
        let card = manual(MANUAL).unwrap().card;
        assert_eq!(card, *crate::generated::monster_manual::definition());
        assert_eq!(card.mana_cost, [ManaSymbol::Generic(3), ManaSymbol::Green]);
        assert_eq!(card.card_types, [CardType::Artifact]);
        assert_eq!(card.subtypes, [Subtype::Named("BOOK".into())]);
        assert_eq!(
            card.abilities[0].cost,
            Cost::Composite(vec![
                Cost::Mana(vec![ManaSymbol::Generic(1), ManaSymbol::Green]),
                Cost::TapSource
            ])
        );
        assert!(card.abilities[0].activation_condition.is_none());
        assert!(crate::ir::is_zoological_study_card(
            card.adventure_face().unwrap()
        ));
    }

    #[test]
    fn comments_do_not_change_the_extractions() {
        let commented = edited(
            PATHWAY,
            "        this.getRightHalfCard().addAbility(new GreenManaAbility());",
            "        // this.getLeftHalfCard().addAbility(new BlueManaAbility());\n        this.getRightHalfCard().addAbility(new GreenManaAbility());",
        );
        assert_eq!(
            pathway(&commented).unwrap().card,
            pathway(PATHWAY).unwrap().card
        );
    }

    #[test]
    fn deviations_fail_closed() {
        // A different mapped ability is a different card, never this one.
        let blue = edited(
            PATHWAY,
            "this.getRightHalfCard().addAbility(new GreenManaAbility());",
            "this.getRightHalfCard().addAbility(new BlueManaAbility());",
        );
        if let Ok(extraction) = pathway(&blue) {
            assert_ne!(
                extraction.card,
                *crate::generated::cragcrown_pathway::definition()
            );
        }
        for (from, to) in [
            (
                "this.getRightHalfCard().addAbility(new GreenManaAbility());",
                "this.addAbility(new GreenManaAbility());",
            ),
            (
                "this.getLeftHalfCard().addAbility(new RedManaAbility());",
                "this.getLeftHalfCard().addAbility(new RedManaAbility());\n        this.getLeftHalfCard().addAbility(new GreenManaAbility());\n        this.getLeftHalfCard().addAbility(new FlyingAbility());",
            ),
            (
                "new CardType[]{CardType.LAND}, new SubType[]{}, \"\",\n                \"Timbercrown Pathway\"",
                "new CardType[]{CardType.LAND}, new SubType[]{}, \"\",\n                \"Cragcrown Pathway\"",
            ),
            (
                "\"Timbercrown Pathway\", new CardType[]{CardType.LAND}",
                "\"Timbercrown Pathway\", new CardType[]{CardType.CREATURE}",
            ),
        ] {
            let source = edited(PATHWAY, from, to);
            assert!(pathway(&source).is_err(), "{to}");
        }
        for (from, to) in [
            ("this.finalizeAdventure();", ""),
            (
                "this.getSpellCard().getSpellAbility().addEffect(new ZoologicalStudyEffect());",
                "this.getSpellCard().getSpellAbility().addEffect(new ZoologicalStudyEffect());\n        this.getSpellCard().getSpellAbility().addEffect(new ZoologicalStudyEffect());",
            ),
            (".millCards(5, source, game)", ".millCards(4, source, game)"),
            ("case 1:", "case 2:"),
            (
                "Zone.HAND, source, game);\n        return true;",
                "Zone.BATTLEFIELD, source, game);\n        return true;",
            ),
            (
                "\"Zoological Study\", \"{2}{G}\"",
                "\"Zoological Study\", \"{1}{G}\"",
            ),
            (
                "new CardType[]{CardType.SORCERY}",
                "new CardType[]{CardType.INSTANT}",
            ),
            (
                "new ManaCostsImpl<>(\"{1}{G}\")",
                "new ManaCostsImpl<>(\"{2}{G}\")",
            ),
        ] {
            let source = edited(MANUAL, from, to);
            if let Ok(extraction) = manual(&source) {
                assert_ne!(
                    extraction.card,
                    *crate::generated::monster_manual::definition(),
                    "{to}"
                );
            }
        }
        // Everything but the activation cost is exact and must fail closed.
        for (from, to) in [
            ("this.finalizeAdventure();", ""),
            (".millCards(5, source, game)", ".millCards(4, source, game)"),
            ("case 1:", "case 2:"),
            (
                "\"Zoological Study\", \"{2}{G}\"",
                "\"Zoological Study\", \"{1}{G}\"",
            ),
            (
                "new CardType[]{CardType.SORCERY}",
                "new CardType[]{CardType.INSTANT}",
            ),
        ] {
            assert!(manual(&edited(MANUAL, from, to)).is_err(), "{to}");
        }
    }
}
