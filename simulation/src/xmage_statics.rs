//! Pinned-source extraction of the entry statics and Seedborn Muse at the pinned XMage commit:
//!
//! - Anointed Procession ({3}{W}) and Parallel Lives ({3}{G}): `SimpleStaticAbility(new
//!   CreateTwiceThatManyTokensEffect())`, a `CREATE_TOKEN` replacement doubling the tokens an
//!   effect creates under the source's controller's control (`Effect::CreateTwiceThatManyTokens`).
//!   Parallel Lives' oracle text doubles creature tokens only; the pinned XMage class reuses the
//!   unfiltered effect. The definition follows the oracle (`creature_tokens_only: true`); the
//!   noncreature-token case is the known divergence and is not live-verified.
//! - Impact Tremors ({1}{R}): `EntersBattlefieldControlledTriggeredAbility(Zone.BATTLEFIELD,
//!   new DamagePlayersEffect(Outcome.Damage, StaticValue.get(1), TargetController.OPPONENT),
//!   StaticFilters.FILTER_PERMANENT_A_CREATURE, false)`: whenever a creature you control
//!   enters, 1 damage to each opponent.
//! - Panharmonicon ({4}): its card-local `PanharmoniconEffect` (`NUMBER_OF_TRIGGERS`
//!   replacement: +1 trigger for the source controller's triggers of permanents caused by an
//!   artifact or creature entering), `Effect::EntersTriggersTriggerAdditionalTime`.
//! - Seedborn Muse ({3}{G}{G} 2/4 Spirit): `UntapAllDuringEachOtherPlayersUntapStepEffect(new
//!   FilterControlledPermanent("permanents you control"))`: once per other player's untap
//!   step, untap every permanent its controller controls that restriction effects allow
//!   (`Effect::UntapDuringUntapStep` with no card-type filter, shared with Unwinding Clock).
//! - Burrowguard Mentor ({G}{W} 0/0 Rabbit Soldier): `TrampleAbility.getInstance()` and
//!   `SimpleStaticAbility(Zone.ALL, new SetBasePowerToughnessSourceEffect(
//!   CreaturesYouControlCount.PLURAL))` (`Effect::SetBasePowerToughnessSourcePerCount`,
//!   `PowerToughnessCount::CreaturesYouControl`).
//! - Regal Bunnicorn ({1}{W} 0/0 Rabbit Unicorn): `SimpleStaticAbility(Zone.ALL, new
//!   SetBasePowerToughnessSourceEffect(new PermanentsOnBattlefieldCount(filter)))`, `filter`
//!   the card-local `FilterControlledPermanent` restricted by
//!   `Predicates.not(CardType.LAND.getPredicate())` (`PowerToughnessCount::NonlandPermanentsYouControl`).
//!
//! - Cabaretti Charm ({R}{G}{W} instant): the spell ability's `DamageTargetEffect(
//!   CreaturesYouControlCount.PLURAL)` + `TargetCreatureOrPlaneswalker()`, then `addMode(new
//!   Mode(new BoostControlledEffect(1, 1, Duration.EndOfTurn,
//!   StaticFilters.FILTER_PERMANENT_CREATURES)).addEffect(new GainAbilityControlledEffect(
//!   TrampleAbility.getInstance(), Duration.EndOfTurn, StaticFilters.FILTER_CONTROLLED_CREATURE)))`
//!   and `addMode(new Mode(new CreateTokenEffect(new CitizenGreenWhiteToken(), 2)))`
//!   (`ir::is_cabaretti_charm_spell`).
//! - Pawpatch Formation ({1}{G} instant): the spell ability's `DestroyTargetEffect()` +
//!   `TargetPermanent(StaticFilters.FILTER_CREATURE_FLYING)`, then `addMode(new Mode(new
//!   DestroyTargetEffect()).addTarget(new TargetEnchantmentPermanent()))` and `addMode(new
//!   Mode(new DrawCardSourceControllerEffect(1)).addEffect(new CreateTokenEffect(new
//!   FoodToken())))` (`ir::is_pawpatch_formation_spell`).
//!
//! - For the Common Good ({X}{X}{G} sorcery): the card-local `ForTheCommonGoodEffect` (X
//!   token copies of target token you control), `GainAbilityControlledEffect(Indestructible,
//!   Duration.UntilYourNextTurn, FILTER_PERMANENT_TOKENS)`, and `GainLifeEffect(
//!   PermanentsOnBattlefieldCount(token you control))` (`ir::is_for_the_common_good_card`).
//! - Enduring Vitality ({1}{G}{G} 3/3 Elk Glimmer enchantment creature): vigilance,
//!   `GainAbilityControlledEffect(new AnyColorManaAbility(), WhileOnBattlefield,
//!   FILTER_PERMANENT_CREATURES)` (`Effect::ControlledCreaturesHaveAnyColorMana`), and
//!   `EnduringGlimmerTriggeredAbility` (dies, if it was a creature, return it as an enchantment:
//!   `Condition::SourceWasCreature`, `Effect::ReturnDiedSourceAsEnchantment`;
//!   `ir::is_enduring_vitality_card`).
//! - Caretaker's Talent ({2}{W} Class enchantment): `EntersBattlefieldOneOrMoreTriggeredAbility(
//!   DrawCardSourceControllerEffect(1), FILTER_PERMANENT_TOKENS, TargetController.YOU)
//!   .setTriggersLimitEachTurn(1)` (`TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn`),
//!   `ClassLevelAbility(2, "{W}")` / `ClassLevelAbility(3, "{3}{W}")` (sorcery-speed level-ups,
//!   `Condition::ClassLevelIs`, `Effect::GainClassLevel`), `BecomesClassLevelTriggeredAbility(
//!   CreateTokenCopyTargetEffect(), 2)` targeting a token you control
//!   (`Effect::CreateTokenCopyOfTarget`), and `GainClassAbilitySourceEffect(BoostControlledEffect(
//!   2, 2, WhileOnBattlefield, FILTER_CREATURE_TOKENS), 3)`
//!   (`Effect::BoostCreatureTokensYouControlAtClassLevel`; `ir::is_caretakers_talent_card`). The
//!   `ClassReminderAbility` is reminder text only.
//! - Clever Concealment ({2}{W}{W} instant): `ConvokeAbility` (`Effect::Convoke`) and
//!   `PhaseOutTargetEffect()` with `TargetPermanent(0, Integer.MAX_VALUE, filter)`, `filter` a
//!   `FilterControlledPermanent` excluding lands (`Effect::PhaseOutTarget`;
//!   `ir::is_clever_concealment_card`).
//! - Warren Warleader ({2}{W}{W} 4/4 Rabbit Knight): `OffspringAbility("{2}")` (optional
//!   additional cost, `Effect::OffspringCost`; ETB if paid, `Condition::OffspringPaid`,
//!   `Effect::CreateOneOneTokenCopyOfSource`) and `AttacksWithCreaturesTriggeredAbility(
//!   CreateTokenEffect(RabbitToken, 1, true, true), 1)` with `addMode(BoostControlledEffect(1,
//!   1, EndOfTurn, FILTER_ATTACKING_CREATURES))` (`ir::is_warren_warleader_card`).
//! - Jetmir, Nexus of Revels ({1}{R}{G}{W} legendary 5/4 Cat Demon): the card-local
//!   `JetmirNexusOfRevelsEffect` (`Effect::TieredControlledCreatureAnthem { step: 3 }`,
//!   `ir::is_jetmir_card`).
//! - The Great Henge ({7}{G}{G} legendary artifact): the card-local
//!   `TheGreatHengeCostReductionEffect` (`Effect::ReduceSourceSpellCostByGreatestControlledPower`),
//!   `SimpleManaAbility(Mana.GreenMana(2), TapSourceCost)` + `GainLifeEffect(2)`, and
//!   `EntersBattlefieldControlledTriggeredAbility(AddCountersTargetEffect(P1P1),
//!   FILTER_CREATURE_NON_TOKEN, SetTargetPointer.PERMANENT)` + `DrawCardSourceControllerEffect(1)`
//!   (`ir::is_the_great_henge_card`).
//! - Second Harvest ({2}{G}{G} instant): the card-local `SecondHarvestEffect` (a
//!   `CreateTokenCopyTargetEffect` per token the controller controls,
//!   `Effect::CreateTokenCopyOfEachControlledToken`, `ir::is_second_harvest_card`).
//! - Eiganjo, Seat of the Empire (legendary land): `WhiteManaAbility()` and `ChannelAbility(
//!   "{2}{W}", new DamageTargetEffect(4, "it"))` + `TargetAttackingOrBlockingCreature()` +
//!   `LegendaryCreatureCostAdjuster` (`ir::is_eiganjo_card`).
//! - Sylvan Library ({1}{G} enchantment): `BeginningOfDrawTriggeredAbility(new
//!   SylvanLibraryEffect(), true)` with the card-local cards-drawn-this-turn watcher
//!   (`Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards`, `ir::is_sylvan_library_card`).
//!
//! Each class is claimed only with its canonical name and its exact pinned source (SHA-256),
//! so any change at the pinned commit fails closed. Sources of any other class are not claimed
//! (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{
    Ability, AbilityKind, AbilityMode, AffectedPlayer, CardDefinition, Cost, Effect, Keyword,
    PowerToughnessCount, TokenDefinition, Trigger, TriggerEvent, TriggerScope, TurnCondition,
};
use crate::xmage::verify_pinned_source;

struct Pinned {
    class: &'static str,
    name: &'static str,
    sha256: &'static str,
    constructors: &'static [&'static str],
}

const PINNED: [Pinned; 24] = [
    Pinned {
        class: "CleverConcealment",
        name: "Clever Concealment",
        sha256: "4de98535e0c7c818ee3b41421f1159db603def34be2a01381471fb8ce9553127",
        constructors: &[
            "FilterControlledPermanent",
            "ConvokeAbility",
            "PhaseOutTargetEffect",
            "TargetPermanent",
        ],
    },
    Pinned {
        class: "CaretakersTalent",
        name: "Caretaker's Talent",
        sha256: "913dc5d9a4ef1b373bac778f243826471a1f3e7e024851b4ee9968d96809d5e5",
        constructors: &[
            "ClassReminderAbility",
            "EntersBattlefieldOneOrMoreTriggeredAbility",
            "DrawCardSourceControllerEffect",
            "ClassLevelAbility",
            "BecomesClassLevelTriggeredAbility",
            "CreateTokenCopyTargetEffect",
            "TargetPermanent",
            "FilterControlledPermanent",
            "SimpleStaticAbility",
            "GainClassAbilitySourceEffect",
            "BoostControlledEffect",
        ],
    },
    Pinned {
        class: "WarrenWarleader",
        name: "Warren Warleader",
        sha256: "2db41bd54f5c1117b1e6980e3f03d965860d1c41dff521e2bd1d590d70e76776",
        constructors: &[
            "MageInt",
            "OffspringAbility",
            "AttacksWithCreaturesTriggeredAbility",
            "CreateTokenEffect",
            "RabbitToken",
            "Mode",
            "BoostControlledEffect",
        ],
    },
    Pinned {
        class: "JetmirNexusOfRevels",
        name: "Jetmir, Nexus of Revels",
        sha256: "2604ad76916e646caca01cf51311a0798512083335a2de1b8672f6958c24b673",
        constructors: &[
            "MageInt",
            "SimpleStaticAbility",
            "JetmirNexusOfRevelsEffect",
        ],
    },
    Pinned {
        class: "TheGreatHenge",
        name: "The Great Henge",
        sha256: "1cc0961c97f7ed1ef18e8ecb7c4b67648aa8284c803f19a95106196f5e6ae900",
        constructors: &[
            "SimpleStaticAbility",
            "TheGreatHengeCostReductionEffect",
            "SimpleManaAbility",
            "TapSourceCost",
            "GainLifeEffect",
            "EntersBattlefieldControlledTriggeredAbility",
            "AddCountersTargetEffect",
            "DrawCardSourceControllerEffect",
        ],
    },
    Pinned {
        class: "EnduringVitality",
        name: "Enduring Vitality",
        sha256: "b18a98f101eaaf04fd963aa95fca45580276136db585e80c8a87ff48e09eef3a",
        constructors: &[
            "MageInt",
            "SimpleStaticAbility",
            "GainAbilityControlledEffect",
            "AnyColorManaAbility",
            "EnduringGlimmerTriggeredAbility",
        ],
    },
    Pinned {
        class: "ForTheCommonGood",
        name: "For the Common Good",
        sha256: "b512f7bbaa7e1c5b3325a40d14e217ed34057a2772834104bef98b26ee7454b1",
        constructors: &[
            "FilterControlledPermanent",
            "PermanentsOnBattlefieldCount",
            "ValueHint",
            "ForTheCommonGoodEffect",
            "TargetPermanent",
            "GainAbilityControlledEffect",
            "GainLifeEffect",
            "CreateTokenCopyTargetEffect",
        ],
    },
    Pinned {
        class: "SecondHarvest",
        name: "Second Harvest",
        sha256: "fd318877d01aab8da48c611d9b68dee4b17ffcdfbb7afecbbc20195c73add6e0",
        constructors: &[
            "SecondHarvestEffect",
            "FilterControlledPermanent",
            "CreateTokenCopyTargetEffect",
            "FixedTarget",
        ],
    },
    Pinned {
        class: "EiganjoSeatOfTheEmpire",
        name: "Eiganjo, Seat of the Empire",
        sha256: "21a8c6da0782207976ba2cb6d84464cdfa550d1b6748b6e18fa0a97bedfe1726",
        constructors: &[
            "WhiteManaAbility",
            "ChannelAbility",
            "DamageTargetEffect",
            "InfoEffect",
            "TargetAttackingOrBlockingCreature",
        ],
    },
    Pinned {
        class: "SylvanLibrary",
        name: "Sylvan Library",
        sha256: "707069f016f69a358b53f0e1ac0b2b3961863f3eeec6101b31d5589733617dd7",
        constructors: &[
            "BeginningOfDrawTriggeredAbility",
            "SylvanLibraryEffect",
            "SylvanLibraryCardsDrawnThisTurnWatcher",
            "CardsImpl",
            "FilterCard",
            "CardIdPredicate",
            "TargetCardInHand",
        ],
    },
    Pinned {
        class: "Skullclamp",
        name: "Skullclamp",
        sha256: "b5b9fa7e474ac4a724812f06ad47b4901e153ccfd3bd5f76cf04ffa7b893a778",
        constructors: &[
            "SimpleStaticAbility",
            "BoostEquippedEffect",
            "DiesAttachedTriggeredAbility",
            "DrawCardSourceControllerEffect",
            "EquipAbility",
            "GenericManaCost",
        ],
    },
    Pinned {
        class: "ValleyQuestcaller",
        name: "Valley Questcaller",
        sha256: "5154709aa077fd57c149285422157e2e449f5ac3e16872d833e6ec3b907357c9",
        constructors: &[
            "FilterControlledPermanent",
            "MageInt",
            "EntersBattlefieldOneOrMoreTriggeredAbility",
            "ScryEffect",
            "SimpleStaticAbility",
            "BoostControlledEffect",
        ],
    },
    Pinned {
        class: "JackedRabbit",
        name: "Jacked Rabbit",
        sha256: "d32514a166f8aafd5ea0844ee954fc22c19db96ac8874006f259357c1c693fa4",
        constructors: &[
            "MageInt",
            "RavenousAbility",
            "AttacksTriggeredAbility",
            "CreateTokenEffect",
            "RabbitToken",
        ],
    },
    Pinned {
        class: "HarvestriteHost",
        name: "Harvestrite Host",
        sha256: "724c5798e36cca1c572ca6b87eb5278a189078887eb47621d000bcf8390f0d67",
        constructors: &[
            "MageInt",
            "FilterPermanent",
            "EntersBattlefieldThisOrAnotherTriggeredAbility",
            "BoostTargetEffect",
            "IfAbilityHasResolvedXTimesEffect",
            "DrawCardSourceControllerEffect",
            "TargetControlledCreaturePermanent",
            "AbilityResolvedWatcher",
        ],
    },
    Pinned {
        class: "AuraShards",
        name: "Aura Shards",
        sha256: "356e95f59551c32dd61b7ff7b282d1d6e9c939d6696a51d900536714c0793b4e",
        constructors: &[
            "EntersBattlefieldControlledTriggeredAbility",
            "DestroyTargetEffect",
            "TargetPermanent",
        ],
    },
    Pinned {
        class: "AnointedProcession",
        name: "Anointed Procession",
        sha256: "f2ce172963130be035d08f834dbef4003e8c8df5c8471739ea0af5e7b1ffb3c6",
        constructors: &["SimpleStaticAbility", "CreateTwiceThatManyTokensEffect"],
    },
    Pinned {
        class: "ParallelLives",
        name: "Parallel Lives",
        sha256: "314e826fb153696dcb0b89fbfb63fecd18f333a07acdc745be25154bb22bab0c",
        constructors: &["SimpleStaticAbility", "CreateTwiceThatManyTokensEffect"],
    },
    Pinned {
        class: "ImpactTremors",
        name: "Impact Tremors",
        sha256: "b87b687e180bb27f13726a9341064fa8054e6bcc28c18c4479aa71406cf11cd5",
        constructors: &[
            "EntersBattlefieldControlledTriggeredAbility",
            "DamagePlayersEffect",
        ],
    },
    Pinned {
        class: "Panharmonicon",
        name: "Panharmonicon",
        sha256: "8799600612b6c1def1d903d7e09d1a5e143cbab02d131b40a0ce1c2e3090dd39",
        constructors: &["SimpleStaticAbility", "PanharmoniconEffect"],
    },
    Pinned {
        class: "SeedbornMuse",
        name: "Seedborn Muse",
        sha256: "8fa6c0d83d980854579a72012d3897879a0c006cd65846241880c880b0cf035d",
        constructors: &[
            "MageInt",
            "SimpleStaticAbility",
            "UntapAllDuringEachOtherPlayersUntapStepEffect",
            "FilterControlledPermanent",
        ],
    },
    Pinned {
        class: "BurrowguardMentor",
        name: "Burrowguard Mentor",
        sha256: "e1a556b4b3ba3937b435498f64f67bb9981712e25ad95b292232382c8d317326",
        constructors: &[
            "MageInt",
            "TrampleAbility",
            "SimpleStaticAbility",
            "SetBasePowerToughnessSourceEffect",
            "CreaturesYouControlCount",
            "CreaturesYouControlHint",
        ],
    },
    Pinned {
        class: "RegalBunnicorn",
        name: "Regal Bunnicorn",
        sha256: "14c194adcdcd7ff5db57d93dfe8489a3bacdeb254d8b22fd079ae051cf836836",
        constructors: &[
            "MageInt",
            "FilterControlledPermanent",
            "PermanentsOnBattlefieldCount",
            "SimpleStaticAbility",
            "SetBasePowerToughnessSourceEffect",
        ],
    },
    Pinned {
        class: "CabarettiCharm",
        name: "Cabaretti Charm",
        sha256: "9c33695d7da02fdbd88287a8a352c5bbf14badc1cb31d48b503bbe20f9535a4e",
        constructors: &[
            "DamageTargetEffect",
            "CreaturesYouControlCount",
            "TargetCreatureOrPlaneswalker",
            "CreaturesYouControlHint",
            "Mode",
            "BoostControlledEffect",
            "GainAbilityControlledEffect",
            "TrampleAbility",
            "CreateTokenEffect",
            "CitizenGreenWhiteToken",
        ],
    },
    Pinned {
        class: "PawpatchFormation",
        name: "Pawpatch Formation",
        sha256: "617b8abe1de3ad06dbc478facb5557de28dc1434a26647c04699f66b934cdda7",
        constructors: &[
            "DestroyTargetEffect",
            "TargetPermanent",
            "Mode",
            "TargetEnchantmentPermanent",
            "DrawCardSourceControllerEffect",
            "CreateTokenEffect",
            "FoodToken",
        ],
    },
];

fn plain_static(effect: Effect) -> Ability {
    Ability {
        kind: AbilityKind::Static,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![effect],
    }
}

/// Extract one of the pinned classes, or `Ok(None)` for any other class.
pub fn extract_statics(
    source: &str,
    canonical_name: &str,
    expected_xmage_class: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let Some(pinned) = PINNED
        .iter()
        .find(|pinned| pinned.class == expected_xmage_class)
    else {
        return Ok(None);
    };
    if canonical_name != pinned.name {
        bail!("{} requires its canonical name", pinned.class);
    }
    verify_pinned_source(source, pinned.sha256)?;
    let cda = |count| plain_static(Effect::SetBasePowerToughnessSourcePerCount { count });
    let mut card = characteristics.clone();
    if pinned.class == "BurrowguardMentor" {
        card.abilities = vec![
            plain_static(Effect::StaticSourceKeyword {
                keyword: Keyword::Trample,
            }),
            cda(PowerToughnessCount::CreaturesYouControl),
        ];
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "CabarettiCharm" {
        card.abilities = vec![Ability {
            kind: AbilityKind::Spell,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::Modal {
                modes: vec![
                    AbilityMode {
                        targets: vec![crate::ir::creature_or_planeswalker_target()],
                        effects: vec![Effect::DealDamageToTargetPerControlledCreature],
                    },
                    AbilityMode {
                        targets: vec![],
                        effects: vec![
                            Effect::BoostControlledCreaturesUntilEndOfTurn {
                                power: 1,
                                toughness: 1,
                            },
                            Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                                keyword: Keyword::Trample,
                            },
                        ],
                    },
                    AbilityMode {
                        targets: vec![],
                        effects: vec![Effect::CreateToken {
                            token: TokenDefinition::citizen_green_white(),
                            amount: 2,
                        }],
                    },
                ],
            }],
        }];
        if !crate::ir::is_cabaretti_charm_card(&card) {
            bail!("Cabaretti Charm's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "PawpatchFormation" {
        card.abilities = vec![Ability {
            kind: AbilityKind::Spell,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::Modal {
                modes: vec![
                    AbilityMode {
                        targets: vec![crate::ir::creature_with_flying_target()],
                        effects: vec![Effect::DestroyTarget],
                    },
                    AbilityMode {
                        targets: vec![crate::ir::enchantment_permanent_target()],
                        effects: vec![Effect::DestroyTarget],
                    },
                    AbilityMode {
                        targets: vec![],
                        effects: vec![
                            Effect::DrawCards { amount: 1 },
                            Effect::CreateToken {
                                token: TokenDefinition::food(),
                                amount: 1,
                            },
                        ],
                    },
                ],
            }],
        }];
        if !crate::ir::is_pawpatch_formation_card(&card) {
            bail!("Pawpatch Formation's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "ForTheCommonGood" {
        card.abilities = vec![Ability {
            kind: AbilityKind::Spell,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![crate::ir::controlled_token_target()],
            effects: vec![
                Effect::CreateXTokenCopiesOfTarget,
                Effect::ControlledTokensGainIndestructibleUntilYourNextTurn,
                Effect::GainLifePerControlledToken,
            ],
        }];
        if !crate::ir::is_for_the_common_good_card(&card) {
            bail!("For the Common Good's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "CleverConcealment" {
        card.abilities = vec![
            plain_static(Effect::Convoke),
            Ability {
                kind: AbilityKind::Spell,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![crate::ir::any_number_of_nonland_permanents_you_control_target()],
                effects: vec![Effect::PhaseOutTarget],
            },
        ];
        if !crate::ir::is_clever_concealment_card(&card) {
            bail!("Clever Concealment's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "CaretakersTalent" {
        let triggered = |event, targets, effects| Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets,
            effects,
        };
        let level_up = |from: u8, cost| Ability {
            kind: AbilityKind::Activated,
            trigger: None,
            activation_condition: Some(crate::ir::Condition::And(vec![
                crate::ir::Condition::SorcerySpeed,
                crate::ir::Condition::ClassLevelIs(from),
            ])),
            cost: Cost::Mana(cost),
            targets: vec![],
            effects: vec![Effect::GainClassLevel { level: from + 1 }],
        };
        card.abilities = vec![
            triggered(
                TriggerEvent::OneOrMoreControlledTokensEnterOncePerTurn,
                vec![],
                vec![Effect::DrawCards { amount: 1 }],
            ),
            level_up(1, vec![crate::ir::ManaSymbol::White]),
            triggered(
                TriggerEvent::SourceBecomesClassLevel(2),
                vec![crate::ir::token_you_control_target()],
                vec![Effect::CreateTokenCopyOfTarget],
            ),
            level_up(
                2,
                vec![
                    crate::ir::ManaSymbol::Generic(3),
                    crate::ir::ManaSymbol::White,
                ],
            ),
            plain_static(Effect::BoostCreatureTokensYouControlAtClassLevel {
                level: 3,
                power: 2,
                toughness: 2,
            }),
        ];
        if !crate::ir::is_caretakers_talent_card(&card) {
            bail!("Caretaker's Talent's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "WarrenWarleader" {
        let triggered = |event, condition, effects| Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event,
                condition,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects,
        };
        card.abilities = vec![
            plain_static(Effect::OffspringCost {
                cost: vec![crate::ir::ManaSymbol::Generic(2)],
            }),
            triggered(
                TriggerEvent::EntersBattlefield,
                Some(crate::ir::Condition::OffspringPaid),
                vec![Effect::CreateOneOneTokenCopyOfSource],
            ),
            triggered(
                TriggerEvent::YouAttack,
                None,
                vec![crate::ir::warren_warleader_attack_modes()],
            ),
        ];
        if !crate::ir::is_warren_warleader_card(&card) {
            bail!("Warren Warleader's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "JetmirNexusOfRevels" {
        card.abilities = vec![plain_static(Effect::TieredControlledCreatureAnthem {
            step: 3,
        })];
        if !crate::ir::is_jetmir_card(&card) {
            bail!("Jetmir, Nexus of Revels' characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "TheGreatHenge" {
        card.abilities = vec![
            plain_static(Effect::ReduceSourceSpellCostByGreatestControlledPower),
            crate::ir::the_great_henge_mana_ability(),
            Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(Trigger {
                    event: TriggerEvent::NontokenCreatureEntersUnderYourControl,
                    condition: None,
                    scope: TriggerScope::Controller,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![
                    Effect::PutPlusOneCounterOnEnteredPermanent,
                    Effect::DrawCards { amount: 1 },
                ],
            },
        ];
        if !crate::ir::is_the_great_henge_card(&card) {
            bail!("The Great Henge's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "EnduringVitality" {
        card.abilities = vec![
            plain_static(Effect::StaticSourceKeyword {
                keyword: Keyword::Vigilance,
            }),
            plain_static(Effect::ControlledCreaturesHaveAnyColorMana),
            Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(Trigger {
                    event: TriggerEvent::Dies,
                    condition: Some(crate::ir::Condition::SourceWasCreature),
                    scope: TriggerScope::Controller,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::ReturnDiedSourceAsEnchantment],
            },
        ];
        if !crate::ir::is_enduring_vitality_card(&card) {
            bail!("Enduring Vitality's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "SecondHarvest" {
        card.abilities = vec![Ability {
            kind: AbilityKind::Spell,
            trigger: None,
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::CreateTokenCopyOfEachControlledToken],
        }];
        if !crate::ir::is_second_harvest_card(&card) {
            bail!("Second Harvest's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "EiganjoSeatOfTheEmpire" {
        card.abilities = vec![
            Ability {
                kind: AbilityKind::Mana,
                trigger: None,
                activation_condition: None,
                cost: Cost::TapSource,
                targets: vec![],
                effects: vec![Effect::AddMana {
                    mana: crate::ir::ManaSymbol::White,
                    amount: 1,
                }],
            },
            Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: None,
                cost: Cost::Composite(vec![
                    Cost::ManaReducedPerLegendaryCreature(vec![
                        crate::ir::ManaSymbol::Generic(2),
                        crate::ir::ManaSymbol::White,
                    ]),
                    Cost::DiscardSource,
                ]),
                targets: vec![crate::ir::attacking_or_blocking_creature_target()],
                effects: vec![Effect::DealDamageToTarget { amount: 4 }],
            },
        ];
        if !crate::ir::is_eiganjo_card(&card) {
            bail!("Eiganjo's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "SylvanLibrary" {
        card.abilities = vec![Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::Draw,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::MayDrawTwoThenPayLifeOrPutBackDrawnCards],
        }];
        if !crate::ir::is_sylvan_library_card(&card) {
            bail!("Sylvan Library's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "Skullclamp" {
        card.abilities = vec![
            plain_static(Effect::BoostEquippedCreature {
                power: 1,
                toughness: -1,
            }),
            Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(Trigger {
                    event: TriggerEvent::EquippedCreatureDies,
                    condition: None,
                    scope: TriggerScope::Controller,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::DrawCards { amount: 2 }],
            },
            Ability {
                kind: AbilityKind::Activated,
                trigger: None,
                activation_condition: Some(crate::ir::Condition::SorcerySpeed),
                cost: Cost::Mana(vec![crate::ir::ManaSymbol::Generic(1)]),
                targets: vec![crate::ir::controlled_creature_permanent_target()],
                effects: vec![Effect::AttachSourceEquipmentToTarget],
            },
        ];
        if !crate::ir::is_skullclamp_card(&card) {
            bail!("Skullclamp's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "ValleyQuestcaller" {
        card.abilities = vec![
            Ability {
                kind: AbilityKind::Triggered,
                trigger: Some(Trigger {
                    event: TriggerEvent::OneOrMoreOtherControlledRabbitsBatsBirdsMiceEnter,
                    condition: None,
                    scope: TriggerScope::Controller,
                }),
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::Scry { amount: 1 }],
            },
            plain_static(Effect::BoostOtherControlledRabbitsBatsBirdsMice {
                power: 1,
                toughness: 1,
            }),
        ];
        if !crate::ir::is_valley_questcaller_card(&card) {
            bail!("Valley Questcaller's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "JackedRabbit" {
        let triggered = |event, condition, effects| Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event,
                condition,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects,
        };
        card.abilities = vec![
            Ability {
                kind: AbilityKind::Replacement,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::EntersWithXPlusOneCounters],
            },
            triggered(
                TriggerEvent::EntersBattlefield,
                Some(crate::ir::Condition::XAtLeast(5)),
                vec![Effect::DrawCards { amount: 1 }],
            ),
            triggered(
                TriggerEvent::Attacks,
                None,
                vec![Effect::CreateTokensEqualToSourcePower {
                    token: crate::ir::TokenDefinition::rabbit(),
                }],
            ),
        ];
        if !crate::ir::is_jacked_rabbit_card(&card) {
            bail!("Jacked Rabbit's characteristics differ from its pinned shape");
        }
        return Ok(Some((card, constructors(pinned))));
    }
    if pinned.class == "RegalBunnicorn" {
        card.abilities = vec![cda(PowerToughnessCount::NonlandPermanentsYouControl)];
        return Ok(Some((card, constructors(pinned))));
    }
    let ability = match pinned.class {
        "AnointedProcession" => plain_static(Effect::CreateTwiceThatManyTokens {
            creature_tokens_only: false,
        }),
        "ParallelLives" => plain_static(Effect::CreateTwiceThatManyTokens {
            creature_tokens_only: true,
        }),
        "ImpactTremors" => Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::CreatureEntersUnderYourControl,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![],
            effects: vec![Effect::DealDamage {
                player: AffectedPlayer::EachOpponent,
                amount: 1,
            }],
        },
        "AuraShards" => Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::CreatureEntersUnderYourControl,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![crate::ir::artifact_or_enchantment_target()],
            effects: vec![Effect::MayDestroyTarget],
        },
        "HarvestriteHost" => Ability {
            kind: AbilityKind::Triggered,
            trigger: Some(Trigger {
                event: TriggerEvent::ThisOrAnotherControlledRabbitEnters,
                condition: None,
                scope: TriggerScope::Controller,
            }),
            activation_condition: None,
            cost: Cost::None,
            targets: vec![crate::ir::creature_you_control_target()],
            effects: vec![
                Effect::BoostTarget {
                    power: 1,
                    toughness: 0,
                    duration: crate::ir::Duration::EndOfTurn,
                },
                Effect::DrawCardsIfAbilityResolvedTimesThisTurn {
                    times: 2,
                    amount: 1,
                },
            ],
        },
        "Panharmonicon" => plain_static(Effect::EntersTriggersTriggerAdditionalTime),
        "SeedbornMuse" => plain_static(Effect::UntapDuringUntapStep {
            condition: TurnCondition::OtherPlayersTurn,
            card_types: vec![],
            controller: crate::ir::ControllerPredicate::You,
        }),
        _ => unreachable!("every pinned class is mapped"),
    };
    card.abilities = vec![ability];
    if pinned.class == "HarvestriteHost" && !crate::ir::is_harvestrite_host_card(&card) {
        bail!("Harvestrite Host's characteristics differ from its pinned shape");
    }
    Ok(Some((card, constructors(pinned))))
}

fn constructors(pinned: &Pinned) -> BTreeSet<String> {
    pinned
        .constructors
        .iter()
        .map(|name| (*name).to_owned())
        .collect()
}
