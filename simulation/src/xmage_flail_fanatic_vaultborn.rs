//! Exact-shape extraction of Conqueror's Flail, Fanatic of Rhonas, and Vaultborn Tyrant at the
//! pinned XMage commit. Every statement of the primary constructor must match, in order, the
//! card's expected statement template token for token (`xmage_sokenzan_utopia_rex::
//! match_template`, no captures); the import set must equal the pinned one exactly; the class
//! members before the constructor (Vaultborn Tyrant's static filters and condition) and each
//! card-local class (`ConquerorsFlailEffect`, `VaultbornTyrantCreateCopyEffect`) must equal the
//! pinned ones token for token; the source must declare no other class or enum; and the
//! parsed card must match its exact IR shape, or extraction fails closed.
//!
//! - Conqueror's Flail (`ir::is_conquerors_flail_card`): `BoostEquippedEffect(
//!   ColorsAmongControlledPermanentsCount.ALL_PERMANENTS x2, WhileOnBattlefield)` with its hint,
//!   the card-local `ConquerorsFlailEffect` (`FLAIL_EFFECT`: active player = controller, caster
//!   an opponent, the source attached to a permanent that is a creature), and
//!   `EquipAbility(Outcome.BoostCreature, new GenericManaCost(2), false)`.
//! - Fanatic of Rhonas (`ir::is_fanatic_of_rhonas_card`): `GreenManaAbility`, Ferocious
//!   `ActivateIfConditionManaAbility(BATTLEFIELD, BasicManaEffect(GreenMana(4)), TapSourceCost,
//!   FerociousCondition)`, and `EternalizeAbility(ManaCostsImpl("{2}{G}{G}"), this)`.
//! - Vaultborn Tyrant (`ir::is_vaultborn_tyrant_card`): trample, `EntersBattlefieldThisOrAnother
//!   TriggeredAbility(GainLifeEffect(3), filter, false, false)` + draw a card over the
//!   controlled-creature power >= 4 filter, and `DiesSourceTriggeredAbility(card-local
//!   VaultbornTyrantCreateCopyEffect)` with the not-a-token intervening-if.
//!
//! A source naming none of the three markers is not claimed (`Ok(None)`); any other source
//! using `EternalizeAbility` is claimed and fails closed.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};

use crate::ir::{
    AffectedPlayer, CardDefinition, Condition, Cost, Effect, Keyword, ManaSymbol, Trigger,
    TriggerEvent, TriggerScope,
};
use crate::xmage::java_tokens;
use crate::xmage_mana::{primary_constructor_body, split_statements, strip_comments};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

const FLAIL_MARKER: &str = "ConquerorsFlailEffect";
const FANATIC_MARKER: &str = "EternalizeAbility";
const VAULTBORN_MARKER: &str = "VaultbornTyrantCreateCopyEffect";

pub(crate) const FLAIL_EFFECT: &str = r#"class ConquerorsFlailEffect extends ContinuousRuleModifyingEffectImpl {

    ConquerorsFlailEffect() {
        super(Duration.WhileOnBattlefield, Outcome.Benefit);
        staticText = "as long as {this} is attached to a creature, your opponents can't cast spells during your turn";
    }

    private ConquerorsFlailEffect(final ConquerorsFlailEffect effect) {
        super(effect);
    }

    @Override
    public ConquerorsFlailEffect copy() {
        return new ConquerorsFlailEffect(this);
    }

    @Override
    public boolean checksEventType(GameEvent event, Game game) {
        return event.getType() == GameEvent.EventType.CAST_SPELL;
    }

    @Override
    public boolean applies(GameEvent event, Ability source, Game game) {
        return game.isActivePlayer(source.getControllerId())
                && game.getOpponents(source.getControllerId()).contains(event.getPlayerId())
                && Optional
                .ofNullable(source.getSourcePermanentIfItStillExists(game))
                .map(Permanent::getAttachedTo)
                .map(game::getPermanent)
                .map(permanent -> permanent.isCreature(game))
                .orElse(false);
    }
}"#;

pub(crate) const VAULTBORN_EFFECT: &str = r#"class VaultbornTyrantCreateCopyEffect extends OneShotEffect {

    VaultbornTyrantCreateCopyEffect() {
        super(Outcome.PutCreatureInPlay);
        staticText = "create a token that's a copy of it, except it's an artifact in addition to its other types";
    }

    private VaultbornTyrantCreateCopyEffect(final VaultbornTyrantCreateCopyEffect effect) {
        super(effect);
    }

    @Override
    public VaultbornTyrantCreateCopyEffect copy() {
        return new VaultbornTyrantCreateCopyEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Permanent permanent = source.getSourcePermanentOrLKI(game);
        return permanent != null && new CreateTokenCopyTargetEffect(
                source.getControllerId(), CardType.ARTIFACT, false
        ).setSavedPermanent(permanent).apply(game, source);
    }
}"#;

const VAULTBORN_MEMBERS: &str = r#"
    private static final FilterPermanent filter = new FilterControlledCreaturePermanent("creature you control with power 4 or greater");
    private static final FilterPermanent filter2 = new FilterPermanent("it's not a token");

    static {
        filter.add(new PowerPredicate(ComparisonType.OR_GREATER, 4));
        filter2.add(TokenPredicate.FALSE);
    }

    private static final Condition condition = new SourceMatchesFilterCondition(filter2);
"#;

const FLAIL_IMPORTS: &[&str] = &[
    "mage.abilities.Ability",
    "mage.abilities.common.SimpleStaticAbility",
    "mage.abilities.costs.mana.GenericManaCost",
    "mage.abilities.dynamicvalue.common.ColorsAmongControlledPermanentsCount",
    "mage.abilities.effects.ContinuousRuleModifyingEffectImpl",
    "mage.abilities.effects.common.continuous.BoostEquippedEffect",
    "mage.abilities.keyword.EquipAbility",
    "mage.cards.CardImpl",
    "mage.cards.CardSetInfo",
    "mage.constants.CardType",
    "mage.constants.Duration",
    "mage.constants.Outcome",
    "mage.constants.SubType",
    "mage.game.Game",
    "mage.game.events.GameEvent",
    "mage.game.permanent.Permanent",
    "java.util.Optional",
    "java.util.UUID",
];

const FANATIC_IMPORTS: &[&str] = &[
    "mage.MageInt",
    "mage.Mana",
    "mage.abilities.condition.common.FerociousCondition",
    "mage.abilities.costs.common.TapSourceCost",
    "mage.abilities.costs.mana.ManaCostsImpl",
    "mage.abilities.effects.mana.BasicManaEffect",
    "mage.abilities.hint.common.FerociousHint",
    "mage.abilities.keyword.EternalizeAbility",
    "mage.abilities.mana.ActivateIfConditionManaAbility",
    "mage.abilities.mana.GreenManaAbility",
    "mage.cards.CardImpl",
    "mage.cards.CardSetInfo",
    "mage.constants.AbilityWord",
    "mage.constants.CardType",
    "mage.constants.SubType",
    "mage.constants.Zone",
    "java.util.UUID",
];

const VAULTBORN_IMPORTS: &[&str] = &[
    "mage.MageInt",
    "mage.abilities.Ability",
    "mage.abilities.common.DiesSourceTriggeredAbility",
    "mage.abilities.common.EntersBattlefieldThisOrAnotherTriggeredAbility",
    "mage.abilities.condition.Condition",
    "mage.abilities.condition.common.SourceMatchesFilterCondition",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.effects.common.CreateTokenCopyTargetEffect",
    "mage.abilities.effects.common.DrawCardSourceControllerEffect",
    "mage.abilities.effects.common.GainLifeEffect",
    "mage.abilities.keyword.TrampleAbility",
    "mage.cards.CardImpl",
    "mage.cards.CardSetInfo",
    "mage.constants.CardType",
    "mage.constants.ComparisonType",
    "mage.constants.Outcome",
    "mage.constants.SubType",
    "mage.filter.FilterPermanent",
    "mage.filter.common.FilterControlledCreaturePermanent",
    "mage.filter.predicate.mageobject.PowerPredicate",
    "mage.filter.predicate.permanent.TokenPredicate",
    "mage.game.Game",
    "mage.game.permanent.Permanent",
    "java.util.UUID",
];

const FLAIL_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.ARTIFACT}, "{2}")"#,
    "this.subtype.add(SubType.EQUIPMENT)",
    "this.addAbility(new SimpleStaticAbility(new BoostEquippedEffect(ColorsAmongControlledPermanentsCount.ALL_PERMANENTS, ColorsAmongControlledPermanentsCount.ALL_PERMANENTS, Duration.WhileOnBattlefield)).addHint(ColorsAmongControlledPermanentsCount.ALL_PERMANENTS.getHint()))",
    "this.addAbility(new SimpleStaticAbility(new ConquerorsFlailEffect()))",
    "this.addAbility(new EquipAbility(Outcome.BoostCreature, new GenericManaCost(2), false))",
];

const FANATIC_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{1}{G}")"#,
    "this.subtype.add(SubType.SNAKE)",
    "this.subtype.add(SubType.DRUID)",
    "this.power = new MageInt(1)",
    "this.toughness = new MageInt(4)",
    "this.addAbility(new GreenManaAbility())",
    "this.addAbility(new ActivateIfConditionManaAbility(Zone.BATTLEFIELD, new BasicManaEffect(Mana.GreenMana(4)), new TapSourceCost(), FerociousCondition.instance).setAbilityWord(AbilityWord.FEROCIOUS).addHint(FerociousHint.instance))",
    r#"this.addAbility(new EternalizeAbility(new ManaCostsImpl<>("{2}{G}{G}"), this))"#,
];

const VAULTBORN_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.CREATURE}, "{5}{G}{G}")"#,
    "this.subtype.add(SubType.DINOSAUR)",
    "this.power = new MageInt(6)",
    "this.toughness = new MageInt(6)",
    "this.addAbility(TrampleAbility.getInstance())",
    "Ability ability = new EntersBattlefieldThisOrAnotherTriggeredAbility(new GainLifeEffect(3), filter, false, false)",
    r#"ability.addEffect(new DrawCardSourceControllerEffect(1).concatBy("and"))"#,
    "this.addAbility(ability)",
    "this.addAbility(new DiesSourceTriggeredAbility(new VaultbornTyrantCreateCopyEffect()).withInterveningIf(condition))",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Flail,
    Fanatic,
    Vaultborn,
}

/// The comment-stripped source from the card-local `class name` declaration to its closing
/// brace.
fn local_class(source: &str, name: &str) -> Result<String> {
    let stripped = strip_comments(source);
    let declaration = format!("class {name} ");
    let found: Vec<_> = stripped.match_indices(&declaration).collect();
    let [(start, _)] = found.as_slice() else {
        bail!(
            "expected exactly one local class {name}, found {}",
            found.len()
        );
    };
    let rest = &stripped[*start..];
    let open = rest
        .find('{')
        .with_context(|| format!("unterminated local class {name}"))?;
    let mut depth = 0usize;
    for (offset, character) in rest[open..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(rest[..open + offset + 1].to_owned());
                }
            }
            _ => {}
        }
    }
    bail!("unterminated local class {name}")
}

/// The source's import set (`import x.y.Z;` lines, comments stripped).
fn imports(source: &str) -> BTreeSet<String> {
    strip_comments(source)
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("import ")
                .and_then(|rest| rest.strip_suffix(';'))
                .map(|name| name.trim().to_owned())
        })
        .collect()
}

fn ability(
    kind: crate::ir::AbilityKind,
    trigger: Option<Trigger>,
    activation_condition: Option<Condition>,
    cost: Cost,
    targets: Vec<crate::ir::TargetSpec>,
    effects: Vec<Effect>,
) -> crate::ir::Ability {
    crate::ir::Ability {
        kind,
        trigger,
        activation_condition,
        cost,
        targets,
        effects,
    }
}

fn static_ability(effect: Effect) -> crate::ir::Ability {
    ability(
        crate::ir::AbilityKind::Static,
        None,
        None,
        Cost::None,
        vec![],
        vec![effect],
    )
}

fn green_mana(amount: u8, condition: Option<Condition>) -> crate::ir::Ability {
    ability(
        crate::ir::AbilityKind::Mana,
        None,
        condition,
        Cost::TapSource,
        vec![],
        vec![Effect::AddMana {
            mana: ManaSymbol::Green,
            amount,
        }],
    )
}

/// Extract Conqueror's Flail, Fanatic of Rhonas, or Vaultborn Tyrant; `Ok(None)` if the source
/// names none of their markers, an error for any deviation from the exact shapes.
pub fn extract_flail_fanatic_vaultborn(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    use crate::ir::AbilityKind;
    let stripped = strip_comments(source);
    let markers = [
        (FLAIL_MARKER, Shape::Flail),
        (FANATIC_MARKER, Shape::Fanatic),
        (VAULTBORN_MARKER, Shape::Vaultborn),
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
            "unmapped combination of Conqueror's Flail's, Fanatic of Rhonas's, and Vaultborn Tyrant's statements"
        ),
    };
    let body = strip_comments(primary_constructor_body(source)?);
    let (templates, expected_imports, members, local) = match shape {
        Shape::Flail => (
            FLAIL_STATEMENTS,
            FLAIL_IMPORTS,
            "",
            Some((FLAIL_MARKER, FLAIL_EFFECT)),
        ),
        Shape::Fanatic => (FANATIC_STATEMENTS, FANATIC_IMPORTS, "", None),
        Shape::Vaultborn => (
            VAULTBORN_STATEMENTS,
            VAULTBORN_IMPORTS,
            VAULTBORN_MEMBERS,
            Some((VAULTBORN_MARKER, VAULTBORN_EFFECT)),
        ),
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
    let expected_imports: BTreeSet<String> = expected_imports
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    if imports(source) != expected_imports {
        bail!("unmapped {shape:?} imports");
    }
    let class = card_class(source)?;
    if java_tokens(&members_before_constructor(source, &class)?)? != java_tokens(members)? {
        bail!("unmapped {shape:?} class members before its constructor");
    }
    let tokens = java_tokens(&stripped)?;
    // A class literal (`X.class`) is not a declaration.
    let declarations = |keyword: &str| {
        tokens
            .iter()
            .enumerate()
            .filter(|(index, token)| *token == keyword && (*index == 0 || tokens[index - 1] != "."))
            .count()
    };
    let classes = declarations("class");
    let enums = declarations("enum");
    let expected_classes = 1 + usize::from(local.is_some());
    if classes != expected_classes || enums != 0 {
        bail!(
            "unmapped {shape:?} declarations: expected {expected_classes} classes and no enum, found {classes} and {enums}"
        );
    }
    if let Some((name, pinned)) = local
        && java_tokens(&local_class(source, name)?)? != java_tokens(pinned)?
    {
        bail!("unmapped semantics in local class {name}");
    }

    let mut card = characteristics.clone();
    let mapped: &[&str] = match shape {
        Shape::Flail => {
            card.abilities = vec![
                static_ability(Effect::BoostEquippedCreaturePerColorAmongPermanentsYouControl),
                static_ability(
                    Effect::OpponentsCantCastSpellsDuringYourTurnWhileAttachedToCreature,
                ),
                ability(
                    AbilityKind::Activated,
                    None,
                    Some(Condition::SorcerySpeed),
                    Cost::Mana(vec![ManaSymbol::Generic(2)]),
                    vec![crate::ir::controlled_creature_permanent_target()],
                    vec![Effect::AttachSourceEquipmentToTarget],
                ),
            ];
            if !crate::ir::is_conquerors_flail_card(&card) {
                bail!("unmapped Conqueror's Flail card shape");
            }
            &[
                "SimpleStaticAbility",
                "BoostEquippedEffect",
                "ConquerorsFlailEffect",
                "EquipAbility",
                "GenericManaCost",
            ]
        }
        Shape::Fanatic => {
            card.abilities = vec![
                green_mana(1, None),
                green_mana(4, Some(Condition::ControlsCreatureWithPowerAtLeast(4))),
                ability(
                    AbilityKind::Activated,
                    None,
                    Some(Condition::SorcerySpeed),
                    Cost::Composite(vec![
                        Cost::Mana(vec![
                            ManaSymbol::Generic(2),
                            ManaSymbol::Green,
                            ManaSymbol::Green,
                        ]),
                        Cost::ExileSourceFromGraveyard,
                    ]),
                    vec![],
                    vec![Effect::EternalizeSourceCard],
                ),
            ];
            if !crate::ir::is_fanatic_of_rhonas_card(&card) {
                bail!("unmapped Fanatic of Rhonas card shape");
            }
            &[
                "MageInt",
                "GreenManaAbility",
                "ActivateIfConditionManaAbility",
                "BasicManaEffect",
                "TapSourceCost",
                "EternalizeAbility",
                "ManaCostsImpl",
            ]
        }
        Shape::Vaultborn => {
            card.abilities = vec![
                static_ability(Effect::StaticSourceKeyword {
                    keyword: Keyword::Trample,
                }),
                ability(
                    AbilityKind::Triggered,
                    Some(Trigger {
                        event: TriggerEvent::ThisOrAnotherControlledCreatureEnters {
                            minimum_power: 4,
                        },
                        condition: None,
                        scope: TriggerScope::Controller,
                    }),
                    None,
                    Cost::None,
                    vec![],
                    vec![
                        Effect::ChangeLife {
                            player: AffectedPlayer::Controller,
                            amount: 3,
                        },
                        Effect::DrawCards { amount: 1 },
                    ],
                ),
                ability(
                    AbilityKind::Triggered,
                    Some(Trigger {
                        event: TriggerEvent::Dies,
                        condition: Some(Condition::SourceIsNotToken),
                        scope: TriggerScope::Controller,
                    }),
                    None,
                    Cost::None,
                    vec![],
                    vec![Effect::CreateArtifactTokenCopyOfSource],
                ),
            ];
            if !crate::ir::is_vaultborn_tyrant_card(&card) {
                bail!("unmapped Vaultborn Tyrant card shape");
            }
            &[
                "MageInt",
                "FilterControlledCreaturePermanent",
                "FilterPermanent",
                "PowerPredicate",
                "SourceMatchesFilterCondition",
                "EntersBattlefieldThisOrAnotherTriggeredAbility",
                "GainLifeEffect",
                "DrawCardSourceControllerEffect",
                "DiesSourceTriggeredAbility",
                "VaultbornTyrantCreateCopyEffect",
                "CreateTokenCopyTargetEffect",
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

    const FLAIL: &str = include_str!("../references/xmage/cards/conquerors-flail/source.java");
    const FANATIC: &str = include_str!("../references/xmage/cards/fanatic-of-rhonas/source.java");
    const VAULTBORN: &str = include_str!("../references/xmage/cards/vaultborn-tyrant/source.java");

    fn extract(card: &str, source: &str) -> Result<crate::xmage::Extraction> {
        match card {
            "flail" => crate::xmage::extract_card(source, "Conqueror's Flail", "ConquerorsFlail"),
            "fanatic" => crate::xmage::extract_card(source, "Fanatic of Rhonas", "FanaticOfRhonas"),
            _ => crate::xmage::extract_card(source, "Vaultborn Tyrant", "VaultbornTyrant"),
        }
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let flail = extract("flail", FLAIL).unwrap();
        assert!(crate::ir::is_conquerors_flail_card(&flail.card));
        assert_eq!(
            flail.card,
            *crate::generated::conquerors_flail::definition()
        );
        let fanatic = extract("fanatic", FANATIC).unwrap();
        assert!(crate::ir::is_fanatic_of_rhonas_card(&fanatic.card));
        assert_eq!(
            fanatic.card,
            *crate::generated::fanatic_of_rhonas::definition()
        );
        let vaultborn = extract("vaultborn", VAULTBORN).unwrap();
        assert!(crate::ir::is_vaultborn_tyrant_card(&vaultborn.card));
        assert_eq!(
            vaultborn.card,
            *crate::generated::vaultborn_tyrant::definition()
        );
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            FANATIC,
            "        // Eternalize {2}{G}{G}",
            "        // ConquerorsFlailEffect VaultbornTyrantCreateCopyEffect (comment only)\n        // Eternalize {2}{G}{G}",
        );
        assert_eq!(
            extract("fanatic", &commented).unwrap().card,
            *crate::generated::fanatic_of_rhonas::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_flail_fanatic_vaultborn(grip, &characteristics)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<(&str, String)> = vec![
            // Conqueror's Flail: cost, subtype, boost value/duration/hint, the local effect's
            // active-player, opponent, creature, and event checks, equip cost/outcome/target,
            // extra statement, extra class, import.
            ("flail", edited(FLAIL, "\"{2}\")", "\"{3}\")")),
            (
                "flail",
                edited(FLAIL, "        this.subtype.add(SubType.EQUIPMENT);\n", ""),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "ColorsAmongControlledPermanentsCount.ALL_PERMANENTS,\n                ColorsAmongControlledPermanentsCount.ALL_PERMANENTS,",
                    "ColorsAmongControlledPermanentsCount.MONOCOLORED_PERMANENTS,\n                ColorsAmongControlledPermanentsCount.MONOCOLORED_PERMANENTS,",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "Duration.WhileOnBattlefield\n",
                    "Duration.EndOfTurn\n",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    ")).addHint(ColorsAmongControlledPermanentsCount.ALL_PERMANENTS.getHint()));",
                    ")));",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "return game.isActivePlayer(source.getControllerId())",
                    "return !game.isActivePlayer(source.getControllerId())",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "&& game.getOpponents(source.getControllerId()).contains(event.getPlayerId())\n",
                    "",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    ".map(permanent -> permanent.isCreature(game))",
                    ".map(permanent -> permanent.isArtifact(game))",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "GameEvent.EventType.CAST_SPELL",
                    "GameEvent.EventType.ACTIVATE_ABILITY",
                ),
            ),
            ("flail", edited(FLAIL, ".orElse(false);", ".orElse(true);")),
            (
                "flail",
                edited(
                    FLAIL,
                    "new GenericManaCost(2), false)",
                    "new GenericManaCost(1), false)",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "new EquipAbility(Outcome.BoostCreature, new GenericManaCost(2), false)",
                    "new EquipAbility(Outcome.BoostCreature, new GenericManaCost(2), new TargetControlledCreaturePermanent(), false)",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "        this.addAbility(new SimpleStaticAbility(new ConquerorsFlailEffect()));\n",
                    "",
                ),
            ),
            (
                "flail",
                edited(
                    FLAIL,
                    "        // Equip {2}",
                    "        this.addAbility(VigilanceAbility.getInstance());\n        // Equip {2}",
                ),
            ),
            ("flail", format!("{FLAIL}\nclass Extra {{}}\n")),
            (
                "flail",
                edited(
                    FLAIL,
                    "import java.util.Optional;\n",
                    "import java.util.Optional;\nimport mage.filter.StaticFilters;\n",
                ),
            ),
            // Fanatic of Rhonas: cost, P/T, subtypes, green mana, ferocious amount/condition/
            // cost/zone, eternalize cost/kind, extra ability.
            ("fanatic", edited(FANATIC, "\"{1}{G}\"", "\"{G}{G}\"")),
            (
                "fanatic",
                edited(
                    FANATIC,
                    "this.power = new MageInt(1);",
                    "this.power = new MageInt(2);",
                ),
            ),
            (
                "fanatic",
                edited(
                    FANATIC,
                    "this.subtype.add(SubType.DRUID);",
                    "this.subtype.add(SubType.ELF);",
                ),
            ),
            (
                "fanatic",
                edited(FANATIC, "new GreenManaAbility()", "new RedManaAbility()"),
            ),
            (
                "fanatic",
                edited(FANATIC, "Mana.GreenMana(4)", "Mana.GreenMana(3)"),
            ),
            (
                "fanatic",
                edited(
                    FANATIC,
                    "FerociousCondition.instance\n",
                    "MetalcraftCondition.instance\n",
                ),
            ),
            (
                "fanatic",
                edited(FANATIC, "new TapSourceCost(),", "new GenericManaCost(1),"),
            ),
            (
                "fanatic",
                edited(FANATIC, "Zone.BATTLEFIELD,", "Zone.GRAVEYARD,"),
            ),
            ("fanatic", edited(FANATIC, "\"{2}{G}{G}\"", "\"{3}{G}{G}\"")),
            (
                "fanatic",
                edited(
                    FANATIC,
                    "new EternalizeAbility(new ManaCostsImpl<>(\"{2}{G}{G}\"), this)",
                    "new EmbalmAbility(new ManaCostsImpl<>(\"{2}{G}{G}\"), this)",
                ),
            ),
            (
                "fanatic",
                edited(
                    FANATIC,
                    "        // Eternalize {2}{G}{G}",
                    "        this.addAbility(TrampleAbility.getInstance());\n        // Eternalize {2}{G}{G}",
                ),
            ),
            (
                "fanatic",
                edited(
                    FANATIC,
                    ".setAbilityWord(AbilityWord.FEROCIOUS).addHint(FerociousHint.instance));",
                    ".addHint(FerociousHint.instance));",
                ),
            ),
            // Vaultborn Tyrant: cost, P/T, trample, trigger filter power/controller, the
            // optional and only-controlled flags, life amount, draw, dies effect/condition,
            // the local copy effect's added type and LKI source.
            (
                "vaultborn",
                edited(VAULTBORN, "\"{5}{G}{G}\"", "\"{4}{G}{G}\""),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "this.toughness = new MageInt(6);",
                    "this.toughness = new MageInt(5);",
                ),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "        this.addAbility(TrampleAbility.getInstance());\n",
                    "",
                ),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "ComparisonType.OR_GREATER, 4",
                    "ComparisonType.OR_GREATER, 3",
                ),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "new FilterControlledCreaturePermanent(\"creature you control with power 4 or greater\")",
                    "new FilterCreaturePermanent(\"creature you control with power 4 or greater\")",
                ),
            ),
            (
                "vaultborn",
                edited(VAULTBORN, "filter, false, false", "filter, true, false"),
            ),
            (
                "vaultborn",
                edited(VAULTBORN, "filter, false, false", "filter, false, true"),
            ),
            (
                "vaultborn",
                edited(VAULTBORN, "new GainLifeEffect(3)", "new GainLifeEffect(2)"),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "        ability.addEffect(new DrawCardSourceControllerEffect(1).concatBy(\"and\"));\n",
                    "",
                ),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "filter2.add(TokenPredicate.FALSE);",
                    "filter2.add(TokenPredicate.TRUE);",
                ),
            ),
            (
                "vaultborn",
                edited(VAULTBORN, ".withInterveningIf(condition)", ""),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "CardType.ARTIFACT, false",
                    "CardType.ENCHANTMENT, false",
                ),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "CardType.ARTIFACT, false",
                    "CardType.ARTIFACT, true",
                ),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "Permanent permanent = source.getSourcePermanentOrLKI(game);",
                    "Permanent permanent = source.getSourcePermanentIfItStillExists(game);",
                ),
            ),
            (
                "vaultborn",
                edited(
                    VAULTBORN,
                    "new DiesSourceTriggeredAbility(new VaultbornTyrantCreateCopyEffect())",
                    "new DiesSourceTriggeredAbility(new VaultbornTyrantCreateCopyEffect(), true)",
                ),
            ),
            (
                "vaultborn",
                format!("{VAULTBORN}\nenum Extra {{ instance }}\n"),
            ),
            (
                "vaultborn",
                edited(VAULTBORN, "import mage.game.Game;\n", ""),
            ),
            // Another eternalize creature is claimed by the marker and fails closed.
            (
                "fanatic",
                edited(
                    FANATIC,
                    "        this.addAbility(new GreenManaAbility());\n",
                    "",
                ),
            ),
        ];
        let count = cases.len();
        for (index, (card, source)) in cases.into_iter().enumerate() {
            assert!(
                extract(card, &source).is_err(),
                "case {index}: {card} accepted:\n{source}"
            );
        }
        assert!(count >= 40, "{count}");
    }
}
