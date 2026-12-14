//! Exact-shape extraction of Bonehoard Dracosaur, Coercive Portal, and The Immortal Sun at the
//! pinned XMage commit. Every statement of the primary constructor must match, in order, the
//! card's expected statement template token for token (see
//! `xmage_sokenzan_utopia_rex::match_template`); the imports the semantics depend on must be
//! present, the card must declare exactly its own classes (card-local classes verified token
//! for token), the card class must declare no members before its constructor, and the parsed
//! card must match its exact IR shape, or extraction fails closed.
//!
//! - Bonehoard Dracosaur (`ir::is_bonehoard_dracosaur_card`): flying, first strike, and
//!   `BeginningOfUpkeepTriggeredAbility(new BoneahoardDracosaurEffect())` (XMage's spelling);
//!   the card-local effect (`DRACOSAUR_EFFECT`) exiles the top two cards, lets the controller
//!   play them this turn, and creates a `Dinosaur31Token` if a land was exiled and a
//!   `TreasureToken` if a nonland card was.
//! - Coercive Portal (`ir::is_coercive_portal_card`): the will-of-the-council
//!   `BeginningOfUpkeepTriggeredAbility(new CoercivePortalEffect())` (the ability word is
//!   cosmetic); the card-local effect (`PORTAL_EFFECT`) runs XMage's `TwoChoiceVote` (carnage
//!   needs strictly more votes: sacrifice the Portal if it is still yours, then destroy all
//!   nonland permanents; otherwise draw a card).
//! - The Immortal Sun (`ir::is_immortal_sun_card`): the card-local loyalty-ability lock
//!   (`SUN_LOCK`), `BeginningOfDrawTriggeredAbility(DrawCardSourceControllerEffect(1), false)`,
//!   `SpellsCostReductionControllerEffect(new FilterCard("Spells"), 1)` (every spell you cast,
//!   generic only, not optional), and `BoostControlledEffect(1, 1, WhileOnBattlefield)` (the
//!   default creature filter, the source included).
//!
//! A source naming none of the three cards' markers is not claimed (`Ok(None)`).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Cost, Effect, Keyword, TokenDefinition, Trigger,
    TriggerEvent, TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

pub(crate) const DRACOSAUR_EFFECT_NAME: &str = "BoneahoardDracosaurEffect";
pub(crate) const DRACOSAUR_EFFECT: &str = r#"class BoneahoardDracosaurEffect extends OneShotEffect {

    BoneahoardDracosaurEffect() {
        super(Outcome.Benefit);
        staticText = "exile the top two cards of your library. You may play them this turn. "
                + "If you exiled a land card this way, create a 3/1 red Dinosaur creature token. "
                + "If you exiled a nonland card this way, create a Treasure token.";
    }

    private BoneahoardDracosaurEffect(final BoneahoardDracosaurEffect effect) {
        super(effect);
    }

    @Override
    public BoneahoardDracosaurEffect copy() {
        return new BoneahoardDracosaurEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player controller = game.getPlayer(source.getControllerId());
        if (controller == null) {
            return false;
        }

        Set<Card> cards = controller.getLibrary().getTopCards(game, 2);
        if (cards.isEmpty()) {
            return true;
        }

        UUID exileId = CardUtil.getExileZoneId("BonehoardDragon::" + source.getSourceId() + "::" + game.getTurn(), game);
        String exileName = CardUtil.getSourceIdName(game, source) + " turn:" + game.getTurnNum();

        controller.moveCardsToExile(cards, source, game, true, exileId, exileName);
        ExileZone zone = game.getExile().getExileZone(exileId);
        zone.setCleanupOnEndTurn(true);

        cards.removeIf(card -> !Zone.EXILED.equals(game.getState().getZone(card.getId())));
        if (!cards.isEmpty()) {
            game.addEffect(new PlayFromNotOwnHandZoneTargetEffect(Zone.EXILED, Duration.EndOfTurn)
                    .setTargetPointer(new FixedTargets(cards, game)), source);
        }

        boolean exiledLand = cards.stream().anyMatch(c -> c.isLand(game));
        boolean exiledNonLand = cards.stream().anyMatch(c -> !c.isLand(game));

        if (exiledLand) {
            new CreateTokenEffect(new Dinosaur31Token())
                    .apply(game, source);
        }
        if (exiledNonLand) {
            new CreateTokenEffect(new TreasureToken())
                    .apply(game, source);
        }

        return true;
    }

}"#;

pub(crate) const PORTAL_EFFECT_NAME: &str = "CoercivePortalEffect";
pub(crate) const PORTAL_EFFECT: &str = r#"class CoercivePortalEffect extends OneShotEffect {

    CoercivePortalEffect() {
        super(Outcome.Benefit);
        this.staticText = "starting with you, each player votes for carnage or homage. " +
                "If carnage gets more votes, sacrifice {this} and destroy all nonland permanents. " +
                "If homage gets more votes or the vote is tied, draw a card";
    }

    private CoercivePortalEffect(final CoercivePortalEffect effect) {
        super(effect);
    }

    @Override
    public CoercivePortalEffect copy() {
        return new CoercivePortalEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        TwoChoiceVote vote = new TwoChoiceVote("Carnage (sacrifice and destroy)", "Homage (draw a card)", Outcome.Detriment);
        vote.doVotes(source, game);

        int carnageCount = vote.getVoteCount(true);
        int homageCount = vote.getVoteCount(false);
        if (carnageCount > homageCount) {
            Permanent permanent = source.getSourcePermanentIfItStillExists(game);
            if (permanent != null && permanent.isControlledBy(source.getControllerId())) {
                permanent.sacrifice(source, game);
            }
            new DestroyAllEffect(StaticFilters.FILTER_PERMANENT_NON_LAND).apply(game, source);
        } else {
            Player player = game.getPlayer(source.getControllerId());
            if (player != null) {
                player.drawCards(1, source, game);
            }
        }
        return true;
    }
}"#;

pub(crate) const SUN_LOCK_NAME: &str = "TheImmortalSunCantActivateEffect";
pub(crate) const SUN_LOCK: &str = r#"class TheImmortalSunCantActivateEffect extends ContinuousRuleModifyingEffectImpl {

    TheImmortalSunCantActivateEffect() {
        super(Duration.WhileOnBattlefield, Outcome.Detriment);
        staticText = "Players can't activate planeswalkers' loyalty abilities";
    }

    private TheImmortalSunCantActivateEffect(final TheImmortalSunCantActivateEffect effect) {
        super(effect);
    }

    @Override
    public TheImmortalSunCantActivateEffect copy() {
        return new TheImmortalSunCantActivateEffect(this);
    }

    @Override
    public String getInfoMessage(Ability source, GameEvent event, Game game) {
        MageObject mageObject = game.getObject(source);
        if (mageObject != null) {
            return "You can't activate loyalty abilities of planeswalkers (" + mageObject.getIdName() + ").";
        }
        return null;
    }

    @Override
    public boolean checksEventType(GameEvent event, Game game) {
        return event.getType() == GameEvent.EventType.ACTIVATE_ABILITY;
    }

    @Override
    public boolean applies(GameEvent event, Ability source, Game game) {
        Permanent permanent = game.getPermanentOrLKIBattlefield(event.getSourceId());
        if (permanent == null) {
            return false;
        }
        if (permanent.isPlaneswalker(game)) {
            Optional<Ability> ability = game.getAbility(event.getTargetId(), event.getSourceId());
            return ability.isPresent() && (ability.get() instanceof LoyaltyAbility);
        }
        return false;
    }
}"#;

const DRACOSAUR_IMPORTS: &[&str] = &[
    "mage.MageInt",
    "mage.abilities.triggers.BeginningOfUpkeepTriggeredAbility",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.effects.common.CreateTokenEffect",
    "mage.abilities.effects.common.asthought.PlayFromNotOwnHandZoneTargetEffect",
    "mage.abilities.keyword.FirstStrikeAbility",
    "mage.abilities.keyword.FlyingAbility",
    "mage.game.ExileZone",
    "mage.game.permanent.token.Dinosaur31Token",
    "mage.game.permanent.token.TreasureToken",
    "mage.target.targetpointer.FixedTargets",
    "mage.util.CardUtil",
];

const PORTAL_IMPORTS: &[&str] = &[
    "mage.abilities.triggers.BeginningOfUpkeepTriggeredAbility",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.effects.common.DestroyAllEffect",
    "mage.choices.TwoChoiceVote",
    "mage.filter.StaticFilters",
    "mage.game.permanent.Permanent",
];

const SUN_IMPORTS: &[&str] = &[
    "mage.abilities.LoyaltyAbility",
    "mage.abilities.triggers.BeginningOfDrawTriggeredAbility",
    "mage.abilities.common.SimpleStaticAbility",
    "mage.abilities.effects.ContinuousRuleModifyingEffectImpl",
    "mage.abilities.effects.common.DrawCardSourceControllerEffect",
    "mage.abilities.effects.common.continuous.BoostControlledEffect",
    "mage.abilities.effects.common.cost.SpellsCostReductionControllerEffect",
    "mage.filter.FilterCard",
    "mage.game.events.GameEvent",
];

const DRACOSAUR_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{3}{R}{R}")"#,
    "this.subtype.add(SubType.DINOSAUR)",
    "this.subtype.add(SubType.DRAGON)",
    "this.power = new MageInt(5)",
    "this.toughness = new MageInt(5)",
    "this.addAbility(FlyingAbility.getInstance())",
    "this.addAbility(FirstStrikeAbility.getInstance())",
    "this.addAbility(new BeginningOfUpkeepTriggeredAbility(new BoneahoardDracosaurEffect()))",
];

const PORTAL_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{4}")"#,
    "this.addAbility(new BeginningOfUpkeepTriggeredAbility(new CoercivePortalEffect()).setAbilityWord(AbilityWord.WILL_OF_THE_COUNCIL))",
];

const SUN_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{6}")"#,
    "this.supertype.add(SuperType.LEGENDARY)",
    "this.addAbility(new SimpleStaticAbility(new TheImmortalSunCantActivateEffect()))",
    r#"this.addAbility(new BeginningOfDrawTriggeredAbility(new DrawCardSourceControllerEffect(1).setText("draw an additional card"), false))"#,
    r#"this.addAbility(new SimpleStaticAbility(new SpellsCostReductionControllerEffect(new FilterCard("Spells"), 1)))"#,
    "this.addAbility(new SimpleStaticAbility(new BoostControlledEffect(1, 1, Duration.WhileOnBattlefield)))",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Dracosaur,
    Portal,
    Sun,
}

fn static_ability(effect: Effect) -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![effect],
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

/// Extract Bonehoard Dracosaur, Coercive Portal, or The Immortal Sun; `Ok(None)` if the source
/// names none of their markers, an error for any deviation from the exact shapes.
pub fn extract_upkeep_draw_family(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let stripped = strip_comments(source);
    let markers = [
        (DRACOSAUR_EFFECT_NAME, Shape::Dracosaur),
        (PORTAL_EFFECT_NAME, Shape::Portal),
        (SUN_LOCK_NAME, Shape::Sun),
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
            "unmapped combination of Bonehoard Dracosaur's, Coercive Portal's, and The Immortal Sun's statements"
        ),
    };
    let body = strip_comments(primary_constructor_body(source)?);
    let templates = match shape {
        Shape::Dracosaur => DRACOSAUR_STATEMENTS,
        Shape::Portal => PORTAL_STATEMENTS,
        Shape::Sun => SUN_STATEMENTS,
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
    let (imports, local_name, local_class) = match shape {
        Shape::Dracosaur => (DRACOSAUR_IMPORTS, DRACOSAUR_EFFECT_NAME, DRACOSAUR_EFFECT),
        Shape::Portal => (PORTAL_IMPORTS, PORTAL_EFFECT_NAME, PORTAL_EFFECT),
        Shape::Sun => (SUN_IMPORTS, SUN_LOCK_NAME, SUN_LOCK),
    };
    for import in imports {
        if !source.contains(&format!("import {import};")) {
            bail!("missing import {import}");
        }
    }
    let declared = java_tokens(&stripped)?
        .iter()
        .filter(|token| *token == "class")
        .count();
    if declared != 2 {
        bail!("unmapped class declarations: expected 2, found {declared}");
    }
    if !java_tokens(&members_before_constructor(source, &class)?)?.is_empty() {
        bail!("unmapped {shape:?} class members before its constructor");
    }
    verify_local_class(source, local_name, local_class)?;

    let mut card = characteristics.clone();
    let mut mapped = BTreeSet::<String>::new();
    match shape {
        Shape::Dracosaur => {
            card.abilities = vec![
                static_ability(Effect::StaticSourceKeyword {
                    keyword: Keyword::Flying,
                }),
                static_ability(Effect::StaticSourceKeyword {
                    keyword: Keyword::FirstStrike,
                }),
                triggered(
                    TriggerEvent::Upkeep,
                    Effect::ExileTopMayPlayThisTurnCreateTokensByKind {
                        count: 2,
                        land_token: TokenDefinition::dinosaur_3_1(),
                        nonland_token: TokenDefinition::treasure(),
                    },
                ),
            ];
            mapped.extend(
                [
                    "MageInt",
                    "FlyingAbility",
                    "FirstStrikeAbility",
                    "BeginningOfUpkeepTriggeredAbility",
                    DRACOSAUR_EFFECT_NAME,
                    "PlayFromNotOwnHandZoneTargetEffect",
                    "FixedTargets",
                    "CreateTokenEffect",
                    "Dinosaur31Token",
                    "TreasureToken",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_bonehoard_dracosaur_card(&card) {
                bail!("unmapped Bonehoard Dracosaur card shape");
            }
        }
        Shape::Portal => {
            card.abilities = vec![triggered(TriggerEvent::Upkeep, Effect::VoteCarnageOrHomage)];
            mapped.extend(
                [
                    "BeginningOfUpkeepTriggeredAbility",
                    PORTAL_EFFECT_NAME,
                    "TwoChoiceVote",
                    "DestroyAllEffect",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_coercive_portal_card(&card) {
                bail!("unmapped Coercive Portal card shape");
            }
        }
        Shape::Sun => {
            card.abilities = vec![
                static_ability(Effect::PlayersCantActivateLoyaltyAbilities),
                triggered(TriggerEvent::Draw, Effect::DrawCards { amount: 1 }),
                static_ability(Effect::ReduceSpellGenericCost {
                    amount: 1,
                    card_types: vec![],
                    optional: false,
                }),
                static_ability(Effect::BoostCreaturesYouControl {
                    power: 1,
                    toughness: 1,
                }),
            ];
            mapped.extend(
                [
                    "SimpleStaticAbility",
                    SUN_LOCK_NAME,
                    "BeginningOfDrawTriggeredAbility",
                    "DrawCardSourceControllerEffect",
                    "SpellsCostReductionControllerEffect",
                    "FilterCard",
                    "BoostControlledEffect",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_immortal_sun_card(&card) {
                bail!("unmapped The Immortal Sun card shape");
            }
        }
    }
    Ok(Some((card, mapped)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRACOSAUR: &str =
        include_str!("../references/xmage/cards/bonehoard-dracosaur/source.java");
    const PORTAL: &str = include_str!("../references/xmage/cards/coercive-portal/source.java");
    const SUN: &str = include_str!("../references/xmage/cards/the-immortal-sun/source.java");

    fn dracosaur(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Bonehoard Dracosaur", "BonehoardDracosaur")
    }

    fn portal(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Coercive Portal", "CoercivePortal")
    }

    fn sun(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "The Immortal Sun", "TheImmortalSun")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let dracosaur = dracosaur(DRACOSAUR).unwrap();
        assert!(crate::ir::is_bonehoard_dracosaur_card(&dracosaur.card));
        assert_eq!(
            dracosaur.card,
            *crate::generated::bonehoard_dracosaur::definition()
        );
        let portal = portal(PORTAL).unwrap();
        assert!(crate::ir::is_coercive_portal_card(&portal.card));
        assert_eq!(
            portal.card,
            *crate::generated::coercive_portal::definition()
        );
        let sun = sun(SUN).unwrap();
        assert!(crate::ir::is_immortal_sun_card(&sun.card));
        assert_eq!(sun.card, *crate::generated::the_immortal_sun::definition());
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = DRACOSAUR.replace(
            "        // Flying\n",
            "        // Flying (BoneahoardDracosaurEffect is mentioned here only)\n",
        );
        assert_eq!(
            dracosaur(&commented).unwrap().card,
            *crate::generated::bonehoard_dracosaur::definition()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<(&str, String)> = vec![
            // Bonehoard Dracosaur: keywords, trigger, count, play permission, tokens, P/T.
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "this.addAbility(FirstStrikeAbility.getInstance());",
                    "",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "FlyingAbility.getInstance()",
                    "ReachAbility.getInstance()",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "new BeginningOfUpkeepTriggeredAbility(new BoneahoardDracosaurEffect())",
                    "new BeginningOfUpkeepTriggeredAbility(new BoneahoardDracosaurEffect(), true)",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "new BeginningOfUpkeepTriggeredAbility(new BoneahoardDracosaurEffect())",
                    "new BeginningOfEndStepTriggeredAbility(new BoneahoardDracosaurEffect())",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "new BeginningOfUpkeepTriggeredAbility(new BoneahoardDracosaurEffect())",
                    "new BeginningOfUpkeepTriggeredAbility(TargetController.EACH_PLAYER, new BoneahoardDracosaurEffect(), false)",
                ),
            ),
            (
                "dracosaur",
                edited(DRACOSAUR, "getTopCards(game, 2)", "getTopCards(game, 3)"),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "Duration.EndOfTurn",
                    "Duration.UntilYourNextTurn",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "new PlayFromNotOwnHandZoneTargetEffect(Zone.EXILED, Duration.EndOfTurn)",
                    "new PlayFromNotOwnHandZoneTargetEffect(Zone.EXILED, TargetController.ANY, Duration.EndOfTurn, false, false)",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "new Dinosaur31Token()",
                    "new DinosaurVanillaToken()",
                ),
            ),
            (
                "dracosaur",
                edited(DRACOSAUR, "new TreasureToken()", "new FoodToken()"),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "cards.stream().anyMatch(c -> c.isLand(game));",
                    "cards.stream().allMatch(c -> c.isLand(game));",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "new CreateTokenEffect(new TreasureToken())",
                    "new CreateTokenEffect(new TreasureToken(), 2)",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "cards.removeIf(card -> !Zone.EXILED.equals(game.getState().getZone(card.getId())));",
                    "",
                ),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "new MageInt(5);\n        this.toughness",
                    "new MageInt(4);\n        this.toughness",
                ),
            ),
            (
                "dracosaur",
                edited(DRACOSAUR, "this.subtype.add(SubType.DRAGON);", ""),
            ),
            (
                "dracosaur",
                edited(
                    DRACOSAUR,
                    "import mage.game.permanent.token.TreasureToken;",
                    "",
                ),
            ),
            // Coercive Portal: ability word, trigger, vote, threshold, sacrifice, destroy, draw.
            (
                "portal",
                edited(
                    PORTAL,
                    "new BeginningOfUpkeepTriggeredAbility(\n                new CoercivePortalEffect()\n        )",
                    "new BeginningOfDrawTriggeredAbility(\n                new CoercivePortalEffect(), false\n        )",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "AbilityWord.WILL_OF_THE_COUNCIL",
                    "AbilityWord.COUNCILS_DILEMMA",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "carnageCount > homageCount",
                    "carnageCount >= homageCount",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "StaticFilters.FILTER_PERMANENT_NON_LAND",
                    "StaticFilters.FILTER_PERMANENT_CREATURE",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "if (permanent != null && permanent.isControlledBy(source.getControllerId())) {",
                    "if (permanent != null) {",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "player.drawCards(1, source, game);",
                    "player.drawCards(2, source, game);",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "new TwoChoiceVote(\"Carnage (sacrifice and destroy)\", \"Homage (draw a card)\", Outcome.Detriment)",
                    "new TwoChoiceVote(\"Carnage (sacrifice and destroy)\", \"Homage (draw a card)\", Outcome.Detriment, true)",
                ),
            ),
            (
                "portal",
                edited(
                    PORTAL,
                    "new CardType[]{CardType.ARTIFACT}, \"{4}\"",
                    "new CardType[]{CardType.ARTIFACT}, \"{3}\"",
                ),
            ),
            (
                "portal",
                edited(PORTAL, "import mage.choices.TwoChoiceVote;", ""),
            ),
            // The Immortal Sun: lock, draw, reduction, anthem, legendary.
            (
                "sun",
                edited(
                    SUN,
                    "return ability.isPresent() && (ability.get() instanceof LoyaltyAbility);",
                    "return ability.isPresent();",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "this.addAbility(new SimpleStaticAbility(new TheImmortalSunCantActivateEffect()));",
                    "",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "new DrawCardSourceControllerEffect(1)",
                    "new DrawCardSourceControllerEffect(2)",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "\"draw an additional card\"), false",
                    "\"draw an additional card\"), true",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "new BeginningOfDrawTriggeredAbility(new",
                    "new BeginningOfUpkeepTriggeredAbility(new",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "new FilterCard(\"Spells\"), 1)",
                    "new FilterCard(\"Spells\"), 2)",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "new FilterCard(\"Spells\"), 1)",
                    "StaticFilters.FILTER_CARD_CREATURE, 1)",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "new BoostControlledEffect(1, 1, Duration.WhileOnBattlefield)",
                    "new BoostControlledEffect(1, 1, Duration.WhileOnBattlefield, true)",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "new BoostControlledEffect(1, 1, Duration.WhileOnBattlefield)",
                    "new BoostControlledEffect(2, 2, Duration.WhileOnBattlefield)",
                ),
            ),
            (
                "sun",
                edited(SUN, "this.supertype.add(SuperType.LEGENDARY);", ""),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "public final class TheImmortalSun extends CardImpl {",
                    "public final class TheImmortalSun extends CardImpl {\n    private int extra = 0;",
                ),
            ),
            (
                "sun",
                edited(
                    SUN,
                    "import mage.abilities.effects.common.cost.SpellsCostReductionControllerEffect;",
                    "",
                ),
            ),
        ];
        for (index, (card, source)) in cases.into_iter().enumerate() {
            let result = match card {
                "dracosaur" => dracosaur(&source),
                "portal" => portal(&source),
                _ => sun(&source),
            };
            assert!(result.is_err(), "case {index}: {card} accepted:\n{source}");
        }
    }
}
