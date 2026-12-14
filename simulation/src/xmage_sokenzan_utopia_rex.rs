//! Exact-shape extraction of three cards whose constructors use no ability constructor the
//! other extractors map, at the pinned XMage commit. Every statement of the primary
//! constructor must match, in order, the card's expected statement template token for token
//! (a `$NAME` template token captures one identifier, number, or string literal and must be
//! consistent wherever it recurs); the imports the semantics depend on must be present, the
//! card must declare exactly its own classes (local classes verified token for token), and the
//! parsed card must match its exact IR shape, or extraction fails closed.
//!
//! - Sokenzan, Crucible of Defiance (`ir::is_sokenzan_card`): `RedManaAbility`, then `Ability
//!   <v> = new ChannelAbility("<mana>", new SokenzanCrucibleOfDefianceEffect())` with
//!   `<v>.setCostAdjuster(LegendaryCreatureCostAdjuster.instance)` and
//!   `this.addAbility(<v>.addHint(LegendaryCreatureCostAdjuster.getHint()))`; the card-local
//!   effect (`SOKENZAN_EFFECT`) creates two `SpiritToken`s and fixes
//!   `GainAbilityTargetEffect(HasteAbility)` to exactly those tokens (until end of turn).
//! - Utopia Sprawl (`ir::is_utopia_sprawl_card`): `private static final FilterPermanent filter
//!   = new FilterPermanent(SubType.FOREST, "Forest")` (the only class member), the Aura's
//!   `TargetPermanent(filter)` spell target, `AttachEffect(Outcome.AddAbility)`,
//!   `EnchantAbility`, `AsEntersBattlefieldAbility(new ChooseColorEffect(Outcome.Detriment))`,
//!   and `EnchantedTappedTriggeredManaAbility(new UtopiaSprawlEffect(), "Forest")`, with the
//!   card-local effect (`UTOPIA_EFFECT`) adding one mana of the chosen color to the enchanted
//!   permanent's controller.
//! - Tyrranax Rex (`ir::is_tyrranax_rex_card`): `CantBeCounteredSourceAbility`, trample, ward
//!   `{N}`, haste, and `ToxicAbility(N)`, in that order.
//!
//! A source naming none of the three cards' markers is not claimed (`Ok(None)`).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, CardDefinition, Cost, Effect, Keyword, ManaSymbol, TokenDefinition,
    Trigger, TriggerEvent, TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};

pub(crate) const SOKENZAN_EFFECT_NAME: &str = "SokenzanCrucibleOfDefianceEffect";
pub(crate) const SOKENZAN_EFFECT: &str = r#"class SokenzanCrucibleOfDefianceEffect extends OneShotEffect {

    SokenzanCrucibleOfDefianceEffect() {
        super(Outcome.Benefit);
        staticText = "create two 1/1 colorless Spirit creature tokens. They gain haste until end of turn. " +
                "This ability costs {1} less to activate for each legendary creature you control";
    }

    private SokenzanCrucibleOfDefianceEffect(final SokenzanCrucibleOfDefianceEffect effect) {
        super(effect);
    }

    @Override
    public SokenzanCrucibleOfDefianceEffect copy() {
        return new SokenzanCrucibleOfDefianceEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Token token = new SpiritToken();
        token.putOntoBattlefield(2, game, source);
        game.addEffect(new GainAbilityTargetEffect(HasteAbility.getInstance())
                .setTargetPointer(new FixedTargets(token, game)), source);
        return true;
    }
}"#;

pub(crate) const UTOPIA_EFFECT_NAME: &str = "UtopiaSprawlEffect";
pub(crate) const UTOPIA_EFFECT: &str = r#"class UtopiaSprawlEffect extends ManaEffect {

    UtopiaSprawlEffect() {
        super();
        staticText = "its controller adds an additional one mana of the chosen color";
    }

    private UtopiaSprawlEffect(final UtopiaSprawlEffect effect) {
        super(effect);
    }

    @Override
    public Player getPlayer(Game game, Ability source) {
        Permanent enchantment = game.getPermanent(source.getSourceId());
        if (enchantment != null) {
            Permanent land = game.getPermanent(enchantment.getAttachedTo());
            if (land != null) {
                return game.getPlayer(land.getControllerId());
            }
        }
        return null;
    }

    @Override
    public Mana produceMana(Game game, Ability source) {
        if (game != null) {
            ObjectColor color = (ObjectColor) game.getState().getValue(source.getSourceId() + "_color");
            if (color != null) {
                return new Mana(ColoredManaSymbol.lookup(color.toString().charAt(0)));
            }
        }
        return new Mana();
    }

    @Override
    public UtopiaSprawlEffect copy() {
        return new UtopiaSprawlEffect(this);
    }
}"#;

/// Utopia Sprawl's only class member before its constructor at the pinned commit.
const UTOPIA_FILTER: &str = r#"private static final FilterPermanent filter = new FilterPermanent(SubType.FOREST, "Forest");"#;

const SOKENZAN_IMPORTS: &[&str] = &[
    "mage.abilities.costs.costadjusters.LegendaryCreatureCostAdjuster",
    "mage.abilities.effects.common.continuous.GainAbilityTargetEffect",
    "mage.abilities.keyword.ChannelAbility",
    "mage.abilities.keyword.HasteAbility",
    "mage.abilities.mana.RedManaAbility",
    "mage.game.permanent.token.SpiritToken",
    "mage.target.targetpointer.FixedTargets",
];

const UTOPIA_IMPORTS: &[&str] = &[
    "mage.abilities.common.AsEntersBattlefieldAbility",
    "mage.abilities.effects.common.AttachEffect",
    "mage.abilities.effects.common.ChooseColorEffect",
    "mage.abilities.keyword.EnchantAbility",
    "mage.abilities.mana.EnchantedTappedTriggeredManaAbility",
    "mage.filter.FilterPermanent",
    "mage.target.TargetPermanent",
];

const REX_IMPORTS: &[&str] = &[
    "mage.abilities.common.CantBeCounteredSourceAbility",
    "mage.abilities.keyword.TrampleAbility",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.keyword.WardAbility",
    "mage.abilities.keyword.HasteAbility",
    "mage.abilities.keyword.ToxicAbility",
];

const SOKENZAN_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.LAND}, "")"#,
    "this.supertype.add(SuperType.LEGENDARY)",
    "this.addAbility(new RedManaAbility())",
    r#"Ability $V = new ChannelAbility($MANA, new SokenzanCrucibleOfDefianceEffect())"#,
    "$V.setCostAdjuster(LegendaryCreatureCostAdjuster.instance)",
    "this.addAbility($V.addHint(LegendaryCreatureCostAdjuster.getHint()))",
];

const UTOPIA_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ENCHANTMENT}, "{G}")"#,
    "this.subtype.add(SubType.AURA)",
    "TargetPermanent $V = new TargetPermanent(filter)",
    "this.getSpellAbility().addTarget($V)",
    "this.getSpellAbility().addEffect(new AttachEffect(Outcome.AddAbility))",
    "this.addAbility(new EnchantAbility($V))",
    "this.addAbility(new AsEntersBattlefieldAbility(new ChooseColorEffect(Outcome.Detriment)))",
    r#"this.addAbility(new EnchantedTappedTriggeredManaAbility(new UtopiaSprawlEffect(), "Forest"))"#,
];

const REX_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, $COST)"#,
    "this.subtype.add(SubType.PHYREXIAN)",
    "this.subtype.add(SubType.DINOSAUR)",
    "this.power = new MageInt($POWER)",
    "this.toughness = new MageInt($TOUGHNESS)",
    "this.addAbility(new CantBeCounteredSourceAbility())",
    "this.addAbility(TrampleAbility.getInstance())",
    "this.addAbility(new WardAbility(new ManaCostsImpl<>($WARD), false))",
    "this.addAbility(HasteAbility.getInstance())",
    "this.addAbility(new ToxicAbility($TOXIC))",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Sokenzan,
    Utopia,
    Rex,
}

/// Match `statement` against `template` token for token, capturing `$NAME` tokens. `$V` must
/// be an identifier, `$MANA`/`$COST`/`$WARD` a string literal, the others a number.
pub(crate) fn match_template(
    statement: &str,
    template: &str,
) -> Result<Option<BTreeMap<String, String>>> {
    let actual = java_tokens(statement)?;
    let expected = java_tokens(template)?;
    if actual.len() != expected.len() {
        return Ok(None);
    }
    let identifier = Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$")?;
    let number = Regex::new(r"^[0-9]+$")?;
    let mut captures = BTreeMap::new();
    for (token, pattern) in actual.iter().zip(&expected) {
        if let Some(name) = pattern.strip_prefix('$') {
            let valid = match name {
                "V" => identifier.is_match(token),
                "MANA" | "COST" | "WARD" => token.starts_with('"') && !token.contains('\\'),
                _ => number.is_match(token),
            };
            if !valid {
                return Ok(None);
            }
            if let Some(previous) = captures.insert(name.to_owned(), token.clone())
                && previous != *token
            {
                return Ok(None);
            }
        } else if token != pattern {
            return Ok(None);
        }
    }
    Ok(Some(captures))
}

fn literal(token: &str) -> &str {
    token.trim_matches('"')
}

/// The comment-stripped class members between the card class's opening brace and its primary
/// constructor.
pub(crate) fn members_before_constructor(source: &str, class: &str) -> Result<String> {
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

pub(crate) fn card_class(source: &str) -> Result<String> {
    Ok(
        Regex::new(r"public\s+final\s+class\s+([A-Za-z][A-Za-z0-9_]*)\s+extends\s+CardImpl")?
            .captures(source)
            .context("missing XMage card class")?[1]
            .to_owned(),
    )
}

/// Extract Sokenzan, Utopia Sprawl, or Tyrranax Rex; `Ok(None)` if the source names none of
/// their markers, an error for any deviation from the exact shapes.
pub fn extract_sokenzan_utopia_rex(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let body = strip_comments(primary_constructor_body(source)?);
    let markers = [
        (SOKENZAN_EFFECT_NAME, Shape::Sokenzan),
        (UTOPIA_EFFECT_NAME, Shape::Utopia),
        ("CantBeCounteredSourceAbility", Shape::Rex),
        ("ToxicAbility", Shape::Rex),
    ];
    let claimed: BTreeSet<_> = markers
        .iter()
        .filter(|(marker, _)| body.contains(marker))
        .map(|(_, shape)| format!("{shape:?}"))
        .collect();
    let shape = match claimed
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => return Ok(None),
        ["Sokenzan"] => Shape::Sokenzan,
        ["Utopia"] => Shape::Utopia,
        ["Rex"] => Shape::Rex,
        _ => bail!(
            "unmapped combination of Sokenzan's, Utopia Sprawl's, and Tyrranax Rex's statements"
        ),
    };
    let templates = match shape {
        Shape::Sokenzan => SOKENZAN_STATEMENTS,
        Shape::Utopia => UTOPIA_STATEMENTS,
        Shape::Rex => REX_STATEMENTS,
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
        Shape::Sokenzan => (SOKENZAN_IMPORTS, 2),
        Shape::Utopia => (UTOPIA_IMPORTS, 2),
        Shape::Rex => (REX_IMPORTS, 1),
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
        Shape::Sokenzan => {
            if !members.is_empty() {
                bail!("unmapped Sokenzan class members before its constructor");
            }
            verify_local_class(source, SOKENZAN_EFFECT_NAME, SOKENZAN_EFFECT)?;
            let raw = literal(&captures["MANA"]);
            let symbols = crate::xmage::parse_mana_symbols(raw)?;
            if symbols.is_empty()
                || symbols
                    .iter()
                    .any(|symbol| matches!(symbol, ManaSymbol::X | ManaSymbol::Generic(0)))
                || !Regex::new(r"^(?:\{[^}]+\})+$")?.is_match(raw)
            {
                bail!(
                    "unmapped ChannelAbility cost {raw} (only a nonempty mana cost without {{X}} is mapped)"
                );
            }
            card.abilities = vec![
                Ability {
                    kind: AbilityKind::Mana,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::TapSource,
                    targets: vec![],
                    effects: vec![Effect::AddMana {
                        mana: ManaSymbol::Red,
                        amount: 1,
                    }],
                },
                Ability {
                    kind: AbilityKind::Activated,
                    trigger: None,
                    activation_condition: None,
                    cost: Cost::Composite(vec![
                        Cost::ManaReducedPerLegendaryCreature(symbols),
                        Cost::DiscardSource,
                    ]),
                    targets: vec![],
                    effects: vec![Effect::CreateTokensWithHasteUntilEndOfTurn {
                        token: TokenDefinition::spirit(),
                        amount: 2,
                    }],
                },
            ];
            mapped.extend(
                [
                    "RedManaAbility",
                    "ChannelAbility",
                    SOKENZAN_EFFECT_NAME,
                    "SpiritToken",
                    "GainAbilityTargetEffect",
                    "FixedTargets",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_sokenzan_card(&card) {
                bail!("unmapped Sokenzan card shape");
            }
        }
        Shape::Utopia => {
            if members != java_tokens(UTOPIA_FILTER)? {
                bail!(
                    "unmapped Utopia Sprawl filter: expected exactly a FilterPermanent of the subtype Forest"
                );
            }
            verify_local_class(source, UTOPIA_EFFECT_NAME, UTOPIA_EFFECT)?;
            let spell_and_static = |effects: Vec<Effect>, kind: AbilityKind| Ability {
                kind,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects,
            };
            let mut spell = spell_and_static(vec![Effect::AttachToTarget], AbilityKind::Spell);
            spell.targets = vec![crate::ir::forest_permanent_target()];
            card.abilities = vec![
                spell,
                spell_and_static(vec![Effect::EnchantForest], AbilityKind::Static),
                spell_and_static(vec![Effect::ChooseColorAsEnters], AbilityKind::Static),
                Ability {
                    kind: AbilityKind::Triggered,
                    trigger: Some(Trigger {
                        event: TriggerEvent::EnchantedPermanentTappedForMana,
                        condition: None,
                        scope: TriggerScope::Controller,
                    }),
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::AddManaOfChosenColorToEnchantedPermanentController {
                        amount: 1,
                    }],
                },
            ];
            mapped.extend(
                [
                    "TargetPermanent",
                    "FilterPermanent",
                    "AttachEffect",
                    "EnchantAbility",
                    "AsEntersBattlefieldAbility",
                    "ChooseColorEffect",
                    "EnchantedTappedTriggeredManaAbility",
                    UTOPIA_EFFECT_NAME,
                    "Mana",
                ]
                .map(str::to_owned),
            );
            if !crate::ir::is_utopia_sprawl_card(&card) {
                bail!("unmapped Utopia Sprawl card shape");
            }
        }
        Shape::Rex => {
            if !members.is_empty() {
                bail!("unmapped Tyrranax Rex class members before its constructor");
            }
            let static_ability = |effect: Effect| Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![effect],
            };
            let keyword = |keyword| static_ability(Effect::StaticSourceKeyword { keyword });
            let ward = Regex::new(r"^\{(\d+)\}$")?
                .captures(literal(&captures["WARD"]))
                .map(|found| found[1].parse::<u8>())
                .context("unmapped ward cost: only a single generic {N} is mapped")??;
            if ward == 0 {
                bail!("unmapped {{0}} ward cost");
            }
            let toxic: u8 = captures["TOXIC"].parse()?;
            if toxic == 0 {
                bail!("unmapped toxic 0");
            }
            card.abilities = vec![
                static_ability(Effect::CantBeCounteredSource),
                keyword(Keyword::Trample),
                Ability {
                    kind: AbilityKind::Triggered,
                    trigger: Some(Trigger {
                        event: TriggerEvent::BecomesTargetOfOpponentObject,
                        condition: None,
                        scope: TriggerScope::Controller,
                    }),
                    activation_condition: None,
                    cost: Cost::None,
                    targets: vec![],
                    effects: vec![Effect::CounterTargetingObjectUnlessItsControllerPays {
                        cost: Cost::Mana(vec![ManaSymbol::Generic(ward)]),
                    }],
                },
                keyword(Keyword::Haste),
                keyword(Keyword::Toxic(toxic)),
            ];
            mapped.extend(
                [
                    "MageInt",
                    "CantBeCounteredSourceAbility",
                    "WardAbility",
                    "ManaCostsImpl",
                    "ToxicAbility",
                ]
                .map(str::to_owned),
            );
            let cost = literal(&captures["COST"]);
            if crate::xmage::parse_mana_symbols(cost)? != characteristics.mana_cost
                || characteristics.power != captures["POWER"].parse::<i32>()?
                || characteristics.toughness != captures["TOUGHNESS"].parse::<i32>()?
            {
                bail!("Tyrranax Rex's characteristics disagree with its constructor statements");
            }
            if !crate::ir::is_tyrranax_rex_card(&card) {
                bail!("unmapped Tyrranax Rex card shape");
            }
        }
    }
    Ok(Some((card, mapped)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOKENZAN: &str =
        include_str!("../references/xmage/cards/sokenzan-crucible-of-defiance/source.java");
    const UTOPIA: &str = include_str!("../references/xmage/cards/utopia-sprawl/source.java");
    const REX: &str = include_str!("../references/xmage/cards/tyrranax-rex/source.java");

    fn sokenzan(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(
            source,
            "Sokenzan, Crucible of Defiance",
            "SokenzanCrucibleOfDefiance",
        )
    }

    fn utopia(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Utopia Sprawl", "UtopiaSprawl")
    }

    fn rex(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Tyrranax Rex", "TyrranaxRex")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let sokenzan = sokenzan(SOKENZAN).unwrap();
        assert!(crate::ir::is_sokenzan_card(&sokenzan.card));
        assert_eq!(
            sokenzan.card,
            *crate::generated::sokenzan_crucible_of_defiance::definition()
        );
        let utopia = utopia(UTOPIA).unwrap();
        assert!(crate::ir::is_utopia_sprawl_card(&utopia.card));
        assert_eq!(utopia.card, *crate::generated::utopia_sprawl::definition());
        let rex = rex(REX).unwrap();
        assert!(crate::ir::is_tyrranax_rex_card(&rex.card));
        assert_eq!(rex.card, *crate::generated::tyrranax_rex::definition());
        assert_eq!(rex.card.power, 8);
        assert_eq!(rex.card.toughness, 8);
    }

    #[test]
    fn renamed_local_variables_are_tracked() {
        let renamed = SOKENZAN
            .replace("Ability ability", "Ability channel")
            .replace("ability.", "channel.")
            .replace("(ability", "(channel");
        assert_eq!(
            sokenzan(&renamed).unwrap().card,
            *crate::generated::sokenzan_crucible_of_defiance::definition()
        );
        let renamed = UTOPIA.replace("auraTarget", "forestTarget");
        assert_eq!(
            utopia(&renamed).unwrap().card,
            *crate::generated::utopia_sprawl::definition()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<(&str, String)> = vec![
            // Sokenzan: cost, effect, adjuster, hint, supertype, mana ability, local effect.
            ("sokenzan", edited(SOKENZAN, "\"{3}{R}\"", "\"{X}{R}\"")),
            ("sokenzan", edited(SOKENZAN, "\"{3}{R}\"", "\"\"")),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "new SokenzanCrucibleOfDefianceEffect())",
                    "new DestroyTargetEffect())",
                ),
            ),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "ability.setCostAdjuster(LegendaryCreatureCostAdjuster.instance);",
                    "",
                ),
            ),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "LegendaryCreatureCostAdjuster.instance",
                    "AffinityForArtifactsCostAdjuster.instance",
                ),
            ),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "this.addAbility(ability.addHint(LegendaryCreatureCostAdjuster.getHint()));",
                    "",
                ),
            ),
            (
                "sokenzan",
                edited(SOKENZAN, "this.supertype.add(SuperType.LEGENDARY);", ""),
            ),
            (
                "sokenzan",
                edited(SOKENZAN, "new RedManaAbility()", "new GreenManaAbility()"),
            ),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "token.putOntoBattlefield(2, game, source)",
                    "token.putOntoBattlefield(3, game, source)",
                ),
            ),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "HasteAbility.getInstance())\n                .setTargetPointer",
                    "FlyingAbility.getInstance())\n                .setTargetPointer",
                ),
            ),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "new FixedTargets(token, game)",
                    "new FixedTarget(token, game)",
                ),
            ),
            (
                "sokenzan",
                edited(SOKENZAN, "new SpiritToken()", "new GoblinToken()"),
            ),
            (
                "sokenzan",
                edited(
                    SOKENZAN,
                    "this.addAbility(new RedManaAbility());",
                    "this.addAbility(new RedManaAbility());\n        this.addAbility(new RedManaAbility());",
                ),
            ),
            // Utopia Sprawl: filter, target, attach, enchant, choice, trigger text, local effect.
            ("utopia", edited(UTOPIA, "SubType.FOREST", "SubType.ISLAND")),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "new FilterPermanent(SubType.FOREST, \"Forest\")",
                    "new FilterLandPermanent(SubType.FOREST, \"Forest\")",
                ),
            ),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "new TargetPermanent(filter)",
                    "new TargetLandPermanent()",
                ),
            ),
            (
                "utopia",
                edited(UTOPIA, "this.getSpellAbility().addTarget(auraTarget);", ""),
            ),
            (
                "utopia",
                edited(UTOPIA, "Outcome.AddAbility", "Outcome.Detriment"),
            ),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "new EnchantAbility(auraTarget)",
                    "new EnchantAbility(otherTarget)",
                ),
            ),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "this.addAbility(new AsEntersBattlefieldAbility(new ChooseColorEffect(Outcome.Detriment)));",
                    "",
                ),
            ),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "new ChooseColorEffect(Outcome.Detriment)",
                    "new ChooseColorEffect(Outcome.Detriment, \"Red\")",
                ),
            ),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "new UtopiaSprawlEffect(), \"Forest\"",
                    "new UtopiaSprawlEffect(), \"land\"",
                ),
            ),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "return new Mana(ColoredManaSymbol.lookup(color.toString().charAt(0)));",
                    "return Mana.GreenMana(1);",
                ),
            ),
            (
                "utopia",
                edited(
                    UTOPIA,
                    "land.getControllerId()",
                    "enchantment.getControllerId()",
                ),
            ),
            ("utopia", edited(UTOPIA, "+ \"_color\"", "+ \"_colour\"")),
            // Tyrranax Rex: each ability, order, amounts, characteristics.
            (
                "rex",
                edited(
                    REX,
                    "this.addAbility(new CantBeCounteredSourceAbility());",
                    "",
                ),
            ),
            (
                "rex",
                edited(REX, "this.addAbility(TrampleAbility.getInstance());", ""),
            ),
            (
                "rex",
                edited(REX, "this.addAbility(HasteAbility.getInstance());", ""),
            ),
            (
                "rex",
                edited(REX, "new ToxicAbility(4)", "new ToxicAbility(0)"),
            ),
            (
                "rex",
                edited(
                    REX,
                    "this.addAbility(new ToxicAbility(4));",
                    "this.addAbility(new ToxicAbility(4));\n        this.addAbility(new ToxicAbility(1));",
                ),
            ),
            (
                "rex",
                edited(
                    REX,
                    "new WardAbility(new ManaCostsImpl<>(\"{4}\"), false)",
                    "new WardAbility(new ManaCostsImpl<>(\"{4}\"), true)",
                ),
            ),
            (
                "rex",
                edited(
                    REX,
                    "new ManaCostsImpl<>(\"{4}\")",
                    "new ManaCostsImpl<>(\"{X}\")",
                ),
            ),
            (
                "rex",
                edited(
                    REX,
                    "new ManaCostsImpl<>(\"{4}\")",
                    "new ManaCostsImpl<>(\"{G}\")",
                ),
            ),
            (
                "rex",
                edited(
                    REX,
                    "new ManaCostsImpl<>(\"{4}\")",
                    "new ManaCostsImpl<>(\"{0}\")",
                ),
            ),
            (
                "rex",
                edited(REX, "this.subtype.add(SubType.DINOSAUR);", ""),
            ),
            (
                "rex",
                edited(
                    REX,
                    "this.power = new MageInt(8);",
                    "this.power = new MageInt(0);",
                ),
            ),
            ("rex", edited(REX, "this.toughness = new MageInt(8);", "")),
            (
                "rex",
                edited(
                    REX,
                    "this.addAbility(TrampleAbility.getInstance());",
                    "this.addAbility(FlyingAbility.getInstance());",
                ),
            ),
            (
                "rex",
                edited(
                    REX,
                    "new CantBeCounteredSourceAbility()",
                    "new CantBeCounteredSourceAbility(Zone.ALL)",
                ),
            ),
            (
                "rex",
                edited(REX, "import mage.abilities.keyword.ToxicAbility;", ""),
            ),
        ];
        for (index, (card, source)) in cases.into_iter().enumerate() {
            let result = match card {
                "sokenzan" => sokenzan(&source),
                "utopia" => utopia(&source),
                _ => rex(&source),
            };
            assert!(result.is_err(), "case {index}: {card} accepted:\n{source}");
        }
    }
}
