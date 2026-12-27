//! Exact-shape extraction of Tibalt's Trickery and Reckless Handling at the pinned XMage
//! commit. Every statement of the primary constructor must match, in order, the card's
//! expected statement template token for token (see `xmage_sokenzan_utopia_rex::match_template`);
//! the imports the semantics depend on must be present, the card must declare exactly its own
//! two classes (the card-local effect verified token for token), the card class must declare
//! no members before its constructor, and the parsed card must match its exact IR shape, or
//! extraction fails closed.
//!
//! - Tibalt's Trickery (`ir::is_tibalts_trickery_card`): `TargetSpell()` with the card-local
//!   `TibaltsTrickeryEffect` (`TRICKERY_EFFECT`): counter the spell (result ignored), choose 1-3
//!   at random, its controller mills that many, exiles from the top until a nonland card with a
//!   different name than the spell, may cast it without paying its mana cost, then puts the
//!   cards still in the linked exile zone on the bottom in a random order.
//! - Reckless Handling (`ir::is_reckless_handling_card`): `SearchLibraryPutInHandEffect(new
//!   TargetCardInLibrary(StaticFilters.FILTER_CARD_ARTIFACT_AN), true)` (reveal; the `setText`
//!   is cosmetic), then the card-local `RecklessHandlingEffect` (`RECKLESS_EFFECT`): with a
//!   nonempty hand discard a card at random, and if it is an artifact card deal 2 damage to
//!   each opponent.
//!
//! - Gamble (`ir::is_gamble_card`): no card-local class. `Effect effect = new
//!   SearchLibraryPutInHandEffect(new TargetCardInLibrary(), false)` (any card, no reveal; the
//!   `setText` is cosmetic), then `effect = new DiscardControllerEffect(1, true)` (one card at
//!   random). Claimed by the card class name `Gamble`, so any deviation fails closed.
//!
//! - Eladamri's Call (`ir::is_eladamris_call_card`): claimed by the card class name
//!   `EladamrisCall`; its only members are the `FilterCard("creature card")` with
//!   `CardType.CREATURE.getPredicate()` (verified token for token), and its spell is
//!   `SearchLibraryPutInHandEffect(new TargetCardInLibrary(filter), true, true)` (revealed).
//!
//! A source naming no card-local effect and not Gamble is not claimed (`Ok(None)`).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};

use crate::ir::{Ability, AbilityKind, CardDefinition, Cost, Effect};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

pub(crate) const TRICKERY_EFFECT_NAME: &str = "TibaltsTrickeryEffect";
pub(crate) const TRICKERY_EFFECT: &str = r#"class TibaltsTrickeryEffect extends OneShotEffect {

    TibaltsTrickeryEffect() {
        super(Outcome.Detriment);
        staticText = "Counter target spell. Choose 1, 2, or 3 at random. Its controller mills that many cards, "
                + "then exiles cards from the top of their library until they exile a nonland card "
                + "with a different name than that spell. They may cast that card without paying its mana cost. "
                + "Then they put the exiled cards on the bottom of their library in a random order.";
    }

    private TibaltsTrickeryEffect(final TibaltsTrickeryEffect effect) {
        super(effect);
    }

    @Override
    public TibaltsTrickeryEffect copy() {
        return new TibaltsTrickeryEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Spell spell = game.getStack().getSpell(getTargetPointer().getFirst(game, source));
        if (spell != null) {
            String spellName = spell.getName();
            Player controller = game.getPlayer(spell.getControllerId());
            game.getStack().counter(spell.getId(), source, game);
            if (controller != null) {
                int random = RandomUtil.nextInt(3) + 1;
                game.informPlayers(random + " was chosen at random");
                controller.millCards(random, source, game);
                Card cardToCast = null;
                Set<Card> cardsToExile = new HashSet<>();
                FilterCard filter = new FilterCard();
                filter.add(Predicates.not(CardType.LAND.getPredicate()));
                filter.add(Predicates.not(new NamePredicate(spellName)));
                for (Card card : controller.getLibrary().getCards(game)) {
                    cardsToExile.add(card);
                    if (filter.match(card, game)) {
                        cardToCast = card;
                        break;
                    }
                }
                controller.moveCardsToExile(cardsToExile, source, game, true, source.getSourceId(),
                        CardUtil.createObjectRelatedWindowTitle(source, game, null));
                if (cardToCast != null) {
                    if (controller.chooseUse(Outcome.PlayForFree, "Cast " + cardToCast.getLogName() + " for free?", source, game)) {
                        game.getState().setValue("PlayFromNotOwnHandZone" + cardToCast.getId(), Boolean.TRUE);
                        controller.cast(controller.chooseAbilityForCast(cardToCast, game, true),
                                game, true, new ApprovingObject(source, game));
                        game.getState().setValue("PlayFromNotOwnHandZone" + cardToCast.getId(), null);
                    }
                }
                ExileZone exile = game.getExile().getExileZone(source.getSourceId());
                if (exile != null) {
                    controller.putCardsOnBottomOfLibrary(exile, game, source, false);
                }
            }
            return true;
        }
        return false;
    }
}"#;

pub(crate) const RECKLESS_EFFECT_NAME: &str = "RecklessHandlingEffect";
pub(crate) const RECKLESS_EFFECT: &str = r#"class RecklessHandlingEffect extends OneShotEffect {

    RecklessHandlingEffect() {
        super(Outcome.Benefit);
        staticText = ", then discard a card at random. If an artifact card " +
                "was discarded this way, {this} deals 2 damage to each opponent";
    }

    private RecklessHandlingEffect(final RecklessHandlingEffect effect) {
        super(effect);
    }

    @Override
    public RecklessHandlingEffect copy() {
        return new RecklessHandlingEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player player = game.getPlayer(source.getControllerId());
        if (player == null || player.getHand().isEmpty()) {
            return false;
        }
        Card card = player.discard(1, true, false, source, game).getRandom(game);
        if (card == null || !card.isArtifact(game)) {
            return false;
        }
        for (UUID playerId : game.getOpponents(source.getControllerId())) {
            Player opponent = game.getPlayer(playerId);
            if (opponent != null) {
                opponent.damage(2, source, game);
            }
        }
        return true;
    }
}"#;

const TRICKERY_IMPORTS: &[&str] = &[
    "mage.ApprovingObject",
    "mage.abilities.Ability",
    "mage.abilities.effects.OneShotEffect",
    "mage.cards.Card",
    "mage.constants.CardType",
    "mage.constants.Outcome",
    "mage.filter.FilterCard",
    "mage.filter.predicate.Predicates",
    "mage.filter.predicate.mageobject.NamePredicate",
    "mage.game.ExileZone",
    "mage.game.Game",
    "mage.game.stack.Spell",
    "mage.players.Player",
    "mage.target.TargetSpell",
    "mage.util.CardUtil",
    "mage.util.RandomUtil",
];

const RECKLESS_IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.effects.common.search.SearchLibraryPutInHandEffect",
    "mage.cards.Card",
    "mage.constants.CardType",
    "mage.constants.Outcome",
    "mage.filter.StaticFilters",
    "mage.game.Game",
    "mage.players.Player",
    "mage.target.common.TargetCardInLibrary",
];

const TRICKERY_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.INSTANT}, "{1}{R}")"#,
    "this.getSpellAbility().addEffect(new TibaltsTrickeryEffect())",
    "this.getSpellAbility().addTarget(new TargetSpell())",
];

const RECKLESS_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.SORCERY}, "{1}{R}")"#,
    r#"this.getSpellAbility().addEffect(new SearchLibraryPutInHandEffect(new TargetCardInLibrary(StaticFilters.FILTER_CARD_ARTIFACT_AN), true).setText("search your library for an artifact card, reveal it, put it into your hand, shuffle"))"#,
    "this.getSpellAbility().addEffect(new RecklessHandlingEffect())",
];

const GAMBLE_IMPORTS: &[&str] = &[
    "mage.abilities.effects.Effect",
    "mage.abilities.effects.common.discard.DiscardControllerEffect",
    "mage.abilities.effects.common.search.SearchLibraryPutInHandEffect",
    "mage.target.common.TargetCardInLibrary",
];

const GAMBLE_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.SORCERY}, "{R}")"#,
    "Effect effect = new SearchLibraryPutInHandEffect(new TargetCardInLibrary(), false)",
    r#"effect.setText("Search your library for a card, put that card into your hand")"#,
    "this.getSpellAbility().addEffect(effect)",
    "effect = new DiscardControllerEffect(1, true)",
    r#"effect.setText(", discard a card at random, then shuffle")"#,
    "this.getSpellAbility().addEffect(effect)",
];

const DEMONIC_TUTOR_IMPORTS: &[&str] = &[
    "mage.abilities.effects.common.search.SearchLibraryPutInHandEffect",
    "mage.target.common.TargetCardInLibrary",
];

const DEMONIC_TUTOR_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.SORCERY}, "{1}{B}")"#,
    "this.getSpellAbility().addEffect(new SearchLibraryPutInHandEffect(new TargetCardInLibrary(), false, true))",
];

const ELADAMRIS_CALL_IMPORTS: &[&str] = &[
    "mage.abilities.effects.common.search.SearchLibraryPutInHandEffect",
    "mage.constants.CardType",
    "mage.filter.FilterCard",
    "mage.target.common.TargetCardInLibrary",
];

/// Eladamri's Call's members before its constructor: the creature-card filter.
const ELADAMRIS_CALL_MEMBERS: &str = r#"private static final FilterCard filter = new FilterCard("creature card");
    static {
        filter.add(CardType.CREATURE.getPredicate());
    }"#;

const ELADAMRIS_CALL_STATEMENTS: &[&str] = &[
    r#"super(ownerId,setInfo,new CardType[]{CardType.INSTANT},"{G}{W}")"#,
    "this.getSpellAbility().addEffect(new SearchLibraryPutInHandEffect(new TargetCardInLibrary(filter), true, true))",
];

const COUNTERSPELL_IMPORTS: &[&str] = &[
    "mage.abilities.effects.common.CounterTargetEffect",
    "mage.target.TargetSpell",
];

const COUNTERSPELL_STATEMENTS: &[&str] = &[
    r#"super(ownerId,setInfo,new CardType[]{CardType.INSTANT},"{U}{U}")"#,
    "this.getSpellAbility().addEffect(new CounterTargetEffect())",
    "this.getSpellAbility().addTarget(new TargetSpell())",
];

const NEGATE_IMPORTS: &[&str] = &[
    "mage.abilities.effects.common.CounterTargetEffect",
    "mage.filter.StaticFilters",
    "mage.target.TargetSpell",
];

const NEGATE_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.INSTANT}, "{1}{U}")"#,
    "this.getSpellAbility().addTarget(new TargetSpell(StaticFilters.FILTER_SPELL_NON_CREATURE))",
    "this.getSpellAbility().addEffect(new CounterTargetEffect())",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Trickery,
    Reckless,
    Gamble,
    DemonicTutor,
    EladamrisCall,
    Counterspell,
    Negate,
}

fn spell(targets: Vec<crate::ir::TargetSpec>, effects: Vec<Effect>) -> Ability {
    Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets,
        effects,
    }
}

/// Extract Tibalt's Trickery or Reckless Handling; `Ok(None)` if the source names neither
/// card-local effect, an error for any deviation from the exact shapes.
pub fn extract_random_spells(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let stripped = strip_comments(source);
    let markers = [
        (TRICKERY_EFFECT_NAME, Shape::Trickery),
        (RECKLESS_EFFECT_NAME, Shape::Reckless),
    ];
    let mut claimed: Vec<Shape> = markers
        .iter()
        .filter(|(marker, _)| stripped.contains(marker))
        .map(|(_, shape)| *shape)
        .collect();
    if card_class(source).is_ok_and(|class| class == "Gamble") {
        claimed.push(Shape::Gamble);
    }
    match card_class(source).as_deref() {
        Ok("DemonicTutor") => claimed.push(Shape::DemonicTutor),
        Ok("EladamrisCall") => claimed.push(Shape::EladamrisCall),
        Ok("Counterspell") => claimed.push(Shape::Counterspell),
        Ok("Negate") => claimed.push(Shape::Negate),
        _ => {}
    }
    let shape = match claimed.as_slice() {
        [] => return Ok(None),
        [shape] => *shape,
        _ => {
            bail!(
                "unmapped combination of Tibalt's Trickery's, Reckless Handling's, and Gamble's statements"
            )
        }
    };
    let body = strip_comments(primary_constructor_body(source)?);
    let templates = match shape {
        Shape::Trickery => TRICKERY_STATEMENTS,
        Shape::Reckless => RECKLESS_STATEMENTS,
        Shape::Gamble => GAMBLE_STATEMENTS,
        Shape::DemonicTutor => DEMONIC_TUTOR_STATEMENTS,
        Shape::EladamrisCall => ELADAMRIS_CALL_STATEMENTS,
        Shape::Counterspell => COUNTERSPELL_STATEMENTS,
        Shape::Negate => NEGATE_STATEMENTS,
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

    let class = card_class(source)?;
    let local = match shape {
        Shape::Trickery => Some((TRICKERY_EFFECT_NAME, TRICKERY_EFFECT)),
        Shape::Reckless => Some((RECKLESS_EFFECT_NAME, RECKLESS_EFFECT)),
        Shape::Gamble
        | Shape::DemonicTutor
        | Shape::EladamrisCall
        | Shape::Counterspell
        | Shape::Negate => None,
    };
    let imports = match shape {
        Shape::Trickery => TRICKERY_IMPORTS,
        Shape::Reckless => RECKLESS_IMPORTS,
        Shape::Gamble => GAMBLE_IMPORTS,
        Shape::DemonicTutor => DEMONIC_TUTOR_IMPORTS,
        Shape::EladamrisCall => ELADAMRIS_CALL_IMPORTS,
        Shape::Counterspell => COUNTERSPELL_IMPORTS,
        Shape::Negate => NEGATE_IMPORTS,
    };
    for import in imports {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let expected_classes = if local.is_some() { 2 } else { 1 };
    let declared = java_tokens(&stripped)?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != expected_classes {
        bail!("unmapped class declarations: expected {expected_classes}, found {declared}");
    }
    let members = java_tokens(&members_before_constructor(source, &class)?)?;
    let expected_members = if shape == Shape::EladamrisCall {
        java_tokens(ELADAMRIS_CALL_MEMBERS)?
    } else {
        vec![]
    };
    if members != expected_members {
        bail!("unmapped {shape:?} class members before its constructor");
    }
    if let Some((local_name, local_class)) = local {
        verify_local_class(source, local_name, local_class)?;
    }

    let mut card = characteristics.clone();
    let mapped: &[&str] = match shape {
        Shape::Trickery => {
            card.abilities = vec![spell(
                vec![crate::ir::stack_object_target()],
                vec![Effect::CounterTargetSpellMillRandomExileUntilMayCastFree],
            )];
            if !crate::ir::is_tibalts_trickery_card(&card) {
                bail!("unmapped Tibalt's Trickery card shape");
            }
            &[
                TRICKERY_EFFECT_NAME,
                "TargetSpell",
                "FilterCard",
                "NamePredicate",
                "ApprovingObject",
            ]
        }
        Shape::Reckless => {
            card.abilities = vec![spell(
                vec![],
                vec![
                    Effect::SearchLibraryPutInHand {
                        filter: crate::ir::artifact_card_search_filter(),
                        reveal: true,
                    },
                    Effect::DiscardAtRandomIfArtifactDamageEachOpponent { amount: 2 },
                ],
            )];
            if !crate::ir::is_reckless_handling_card(&card) {
                bail!("unmapped Reckless Handling card shape");
            }
            &[
                "SearchLibraryPutInHandEffect",
                "TargetCardInLibrary",
                RECKLESS_EFFECT_NAME,
            ]
        }
        Shape::Gamble => {
            card.abilities = vec![spell(
                vec![],
                vec![
                    Effect::SearchLibraryPutInHand {
                        filter: crate::ir::any_card_search_filter(),
                        reveal: false,
                    },
                    Effect::DiscardAtRandom,
                ],
            )];
            if !crate::ir::is_gamble_card(&card) {
                bail!("unmapped Gamble card shape");
            }
            &[
                "SearchLibraryPutInHandEffect",
                "TargetCardInLibrary",
                "DiscardControllerEffect",
            ]
        }
        Shape::DemonicTutor => {
            card.abilities = vec![spell(
                vec![],
                vec![Effect::SearchLibraryPutInHand {
                    filter: crate::ir::any_card_search_filter(),
                    reveal: false,
                }],
            )];
            if !crate::ir::is_demonic_tutor_card(&card) {
                bail!("unmapped Demonic Tutor card shape");
            }
            &["SearchLibraryPutInHandEffect", "TargetCardInLibrary"]
        }
        Shape::EladamrisCall => {
            card.abilities = vec![spell(
                vec![],
                vec![Effect::SearchLibraryPutInHand {
                    filter: crate::ir::creature_card_search_filter(),
                    reveal: true,
                }],
            )];
            if !crate::ir::is_eladamris_call_card(&card) {
                bail!("unmapped Eladamri's Call card shape");
            }
            &[
                "SearchLibraryPutInHandEffect",
                "TargetCardInLibrary",
                "FilterCard",
            ]
        }
        Shape::Counterspell | Shape::Negate => {
            let target = if shape == Shape::Counterspell {
                crate::ir::stack_object_target()
            } else {
                crate::ir::noncreature_spell_target()
            };
            card.abilities = vec![spell(vec![target], vec![Effect::CounterTargetSpell])];
            if !crate::ir::is_counter_target_spell_card(&card) {
                bail!("unmapped {shape:?} card shape");
            }
            &["CounterTargetEffect", "TargetSpell"]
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

    const TRICKERY: &str = include_str!("../references/xmage/cards/tibalts-trickery/source.java");
    const RECKLESS: &str = include_str!("../references/xmage/cards/reckless-handling/source.java");

    fn trickery(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Tibalt's Trickery", "TibaltsTrickery")
    }

    fn reckless(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Reckless Handling", "RecklessHandling")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let trickery = trickery(TRICKERY).unwrap();
        assert!(crate::ir::is_tibalts_trickery_card(&trickery.card));
        assert_eq!(
            trickery.card,
            *crate::generated::tibalts_trickery::definition()
        );
        let reckless = reckless(RECKLESS).unwrap();
        assert!(crate::ir::is_reckless_handling_card(&reckless.card));
        assert_eq!(
            reckless.card,
            *crate::generated::reckless_handling::definition()
        );
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            TRICKERY,
            "        this.getSpellAbility().addTarget(new TargetSpell());",
            "        // RecklessHandlingEffect TargetStackObject (comment only)\n        this.getSpellAbility().addTarget(new TargetSpell());",
        );
        assert_eq!(
            trickery(&commented).unwrap().card,
            *crate::generated::tibalts_trickery::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_random_spells(grip, &characteristics)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<(&str, String)> = vec![
            // Tibalt's Trickery: cost, type, target, extra statement, the effect's random
            // range, mill, filter, free cast, bottom order, counter, extra members/classes.
            ("trickery", edited(TRICKERY, "\"{1}{R}\"", "\"{2}{R}\"")),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "new CardType[]{CardType.INSTANT}",
                    "new CardType[]{CardType.SORCERY}",
                ),
            ),
            (
                "trickery",
                edited(TRICKERY, "new TargetSpell()", "new TargetStackObject()"),
            ),
            (
                "trickery",
                edited(TRICKERY, "new TargetSpell()", "new TargetSpell(0, 1)"),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "this.getSpellAbility().addTarget(new TargetSpell());",
                    "this.getSpellAbility().addTarget(new TargetSpell());\n        this.getSpellAbility().addEffect(new DrawCardSourceControllerEffect(1));",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "RandomUtil.nextInt(3) + 1",
                    "RandomUtil.nextInt(4) + 1",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "controller.millCards(random, source, game);",
                    "controller.millCards(random + 1, source, game);",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "filter.add(Predicates.not(CardType.LAND.getPredicate()));",
                    "filter.add(Predicates.not(CardType.CREATURE.getPredicate()));",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "filter.add(Predicates.not(new NamePredicate(spellName)));",
                    "",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "controller.putCardsOnBottomOfLibrary(exile, game, source, false);",
                    "controller.putCardsOnBottomOfLibrary(exile, game, source, true);",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "game.getStack().counter(spell.getId(), source, game);",
                    "",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "if (controller.chooseUse(Outcome.PlayForFree,",
                    "if (true || controller.chooseUse(Outcome.PlayForFree,",
                ),
            ),
            (
                "trickery",
                edited(
                    TRICKERY,
                    "public final class TibaltsTrickery extends CardImpl {",
                    "public final class TibaltsTrickery extends CardImpl {\n    private int extra = 0;",
                ),
            ),
            (
                "trickery",
                edited(TRICKERY, "import mage.target.TargetSpell;", ""),
            ),
            ("trickery", format!("{TRICKERY}\nclass Extra {{}}\n")),
            // Reckless Handling: cost, type, tutor filter, reveal, effect order, discard
            // randomness, damage amount and recipients, the empty-hand guard.
            ("reckless", edited(RECKLESS, "\"{1}{R}\"", "\"{R}\"")),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "new CardType[]{CardType.SORCERY}",
                    "new CardType[]{CardType.INSTANT}",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "StaticFilters.FILTER_CARD_ARTIFACT_AN",
                    "StaticFilters.FILTER_CARD_CREATURE",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "FILTER_CARD_ARTIFACT_AN), true",
                    "FILTER_CARD_ARTIFACT_AN), false",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "        this.getSpellAbility().addEffect(new RecklessHandlingEffect());\n",
                    "",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "player.discard(1, true, false, source, game)",
                    "player.discard(1, false, false, source, game)",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "opponent.damage(2, source, game);",
                    "opponent.damage(3, source, game);",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "card == null || !card.isArtifact(game)",
                    "card == null || !card.isCreature(game)",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "game.getOpponents(source.getControllerId())",
                    "game.getState().getPlayersInRange(source.getControllerId(), game)",
                ),
            ),
            (
                "reckless",
                edited(
                    RECKLESS,
                    "player == null || player.getHand().isEmpty()",
                    "player == null",
                ),
            ),
            (
                "reckless",
                edited(RECKLESS, "import mage.filter.StaticFilters;", ""),
            ),
        ];
        for (index, (card, source)) in cases.into_iter().enumerate() {
            let result = match card {
                "trickery" => trickery(&source),
                _ => reckless(&source),
            };
            assert!(result.is_err(), "case {index}: {card} accepted:\n{source}");
        }
    }
}
