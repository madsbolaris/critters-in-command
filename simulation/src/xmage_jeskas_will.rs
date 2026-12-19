//! Exact-shape extraction of Jeska's Will at the pinned XMage commit. Every statement of the
//! primary constructor must match, in order, the card's expected statement template token for
//! token (see `xmage_sokenzan_utopia_rex::match_template`); the imports the semantics depend
//! on must be present, the card must declare exactly its own two classes (the card-local
//! effect verified token for token), the card class must declare no members before its
//! constructor, and the parsed card must match its exact IR shape (`ir::is_jeskas_will_card`),
//! or extraction fails closed.
//!
//! - "Choose one. If you control a commander as you cast this spell, you may choose both
//!   instead." (`getModes().setChooseText(..)` and `setMoreCondition(2,
//!   ControlACommanderCondition.instance)`): the card's fixed rule, applied by
//!   `GameState::cast_jeskas_will`.
//! - Mode 1: the card-local `JeskasWillEffect` ("Add {R} for each card in target opponent's
//!   hand": `Mana.RedMana(hand size)` added to the controller's pool, nothing for an empty
//!   hand) with `TargetOpponent()`.
//! - Mode 2: `ExileTopXMayPlayUntilEffect(3, Duration.EndOfTurn)`.
//!
//! A source not naming `JeskasWillEffect` is not claimed (`Ok(None)`).

use std::collections::BTreeSet;

use anyhow::{Result, bail};

use crate::ir::{Ability, AbilityKind, AbilityMode, CardDefinition, Cost, Effect, ManaSymbol};
use crate::xmage::java_tokens;
use crate::xmage_mana::{
    primary_constructor_body, split_statements, strip_comments, verify_local_class,
};
use crate::xmage_sokenzan_utopia_rex::{card_class, match_template, members_before_constructor};

pub(crate) const JESKAS_EFFECT_NAME: &str = "JeskasWillEffect";
pub(crate) const JESKAS_EFFECT: &str = r#"class JeskasWillEffect extends OneShotEffect {

    JeskasWillEffect() {
        super(Outcome.Benefit);
        staticText = "Add {R} for each card in target opponent's hand.";
    }

    private JeskasWillEffect(final JeskasWillEffect effect) {
        super(effect);
    }

    @Override
    public JeskasWillEffect copy() {
        return new JeskasWillEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Player controller = game.getPlayer(source.getControllerId());
        Player player = game.getPlayer(source.getFirstTarget());
        if (controller == null || player == null || player.getHand().isEmpty()) {
            return false;
        }
        controller.getManaPool().addMana(Mana.RedMana(player.getHand().size()), game, source);
        return true;
    }
}"#;

const JESKAS_IMPORTS: &[&str] = &[
    "mage.Mana",
    "mage.abilities.Ability",
    "mage.abilities.Mode",
    "mage.abilities.condition.common.ControlACommanderCondition",
    "mage.abilities.effects.OneShotEffect",
    "mage.abilities.effects.common.ExileTopXMayPlayUntilEffect",
    "mage.constants.CardType",
    "mage.constants.Duration",
    "mage.constants.Outcome",
    "mage.game.Game",
    "mage.players.Player",
    "mage.target.common.TargetOpponent",
];

const JESKAS_STATEMENTS: &[&str] = &[
    r#"super(ownerId, setInfo, new CardType[]{CardType.SORCERY}, "{2}{R}")"#,
    r#"this.getSpellAbility().getModes().setChooseText("Choose one. If you control a commander as you cast this spell, you may choose both instead.")"#,
    "this.getSpellAbility().getModes().setMoreCondition(2, ControlACommanderCondition.instance)",
    "this.getSpellAbility().addEffect(new JeskasWillEffect())",
    "this.getSpellAbility().addTarget(new TargetOpponent())",
    r#"this.getSpellAbility().addMode(new Mode(new ExileTopXMayPlayUntilEffect(3, Duration.EndOfTurn).withTextOptions("them", true)))"#,
];

/// Extract Jeska's Will; `Ok(None)` if the source does not name its card-local effect, an
/// error for any deviation from the exact shape.
pub fn extract_jeskas_will(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    let stripped = strip_comments(source);
    if !stripped.contains(JESKAS_EFFECT_NAME) {
        return Ok(None);
    }
    let body = strip_comments(primary_constructor_body(source)?);
    let statements = split_statements(&body)?;
    if statements.len() != JESKAS_STATEMENTS.len() {
        bail!(
            "unmapped Jeska's Will constructor: expected exactly {} statements in order, found {}",
            JESKAS_STATEMENTS.len(),
            statements.len()
        );
    }
    for (statement, template) in statements.iter().zip(JESKAS_STATEMENTS) {
        match match_template(statement.trim(), template)? {
            Some(captures) if captures.is_empty() => {}
            _ => bail!(
                "unmapped Jeska's Will statement (expected `{template}`): {}",
                statement.trim()
            ),
        }
    }
    let class = card_class(source)?;
    for import in JESKAS_IMPORTS {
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
        bail!("unmapped Jeska's Will class members before its constructor");
    }
    verify_local_class(source, JESKAS_EFFECT_NAME, JESKAS_EFFECT)?;

    let mut card = characteristics.clone();
    card.abilities = vec![Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets: vec![],
        effects: vec![Effect::Modal {
            modes: vec![
                AbilityMode {
                    targets: vec![crate::ir::opponent_player_target()],
                    effects: vec![Effect::AddManaForEachCardInTargetOpponentHand {
                        mana: ManaSymbol::Red,
                    }],
                },
                AbilityMode {
                    targets: vec![],
                    effects: vec![Effect::ExileTopMayPlayThisTurn { count: 3 }],
                },
            ],
        }],
    }];
    if !crate::ir::is_jeskas_will_card(&card) {
        bail!("unmapped Jeska's Will card shape");
    }
    Ok(Some((
        card,
        [
            JESKAS_EFFECT_NAME,
            "TargetOpponent",
            "Mode",
            "ExileTopXMayPlayUntilEffect",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const JESKAS: &str = include_str!("../references/xmage/cards/jeskas-will/source.java");

    fn jeskas(source: &str) -> Result<crate::xmage::Extraction> {
        crate::xmage::extract_card(source, "Jeska's Will", "JeskasWill")
    }

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "fixture lacks {from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_source_extracts_exactly() {
        let extraction = jeskas(JESKAS).unwrap();
        assert!(crate::ir::is_jeskas_will_card(&extraction.card));
        assert_eq!(
            extraction.card,
            *crate::generated::jeskas_will::definition()
        );
    }

    #[test]
    fn comments_do_not_change_the_extraction() {
        let commented = edited(
            JESKAS,
            "        this.getSpellAbility().addTarget(new TargetOpponent());",
            "        // TargetPlayer TargetCreaturePermanent (comment only)\n        this.getSpellAbility().addTarget(new TargetOpponent());",
        );
        assert_eq!(
            jeskas(&commented).unwrap().card,
            *crate::generated::jeskas_will::definition()
        );
    }

    #[test]
    fn unrelated_sources_are_not_claimed() {
        let characteristics = crate::generated::krosan_grip::definition().clone();
        let grip = include_str!("../references/xmage/cards/krosan-grip/source.java");
        assert!(
            extract_jeskas_will(grip, &characteristics)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn near_miss_shapes_fail_closed() {
        let cases: Vec<String> = vec![
            edited(JESKAS, "\"{2}{R}\"", "\"{1}{R}\""),
            edited(
                JESKAS,
                "new CardType[]{CardType.SORCERY}",
                "new CardType[]{CardType.INSTANT}",
            ),
            // The commander rule: its condition, its threshold, the choose text.
            edited(
                JESKAS,
                "setMoreCondition(2, ControlACommanderCondition.instance)",
                "setMoreCondition(3, ControlACommanderCondition.instance)",
            ),
            edited(
                JESKAS,
                "        this.getSpellAbility().getModes().setMoreCondition(2, ControlACommanderCondition.instance);\n",
                "",
            ),
            edited(
                JESKAS,
                "you may choose both instead.",
                "you may choose three.",
            ),
            // Targets and modes.
            edited(JESKAS, "new TargetOpponent()", "new TargetPlayer()"),
            edited(JESKAS, "new TargetOpponent()", "new TargetOpponent(0, 1)"),
            edited(
                JESKAS,
                "new ExileTopXMayPlayUntilEffect(3, Duration.EndOfTurn)",
                "new ExileTopXMayPlayUntilEffect(2, Duration.EndOfTurn)",
            ),
            edited(
                JESKAS,
                "new ExileTopXMayPlayUntilEffect(3, Duration.EndOfTurn)",
                "new ExileTopXMayPlayUntilEffect(3, Duration.EndOfGame)",
            ),
            edited(
                JESKAS,
                "new ExileTopXMayPlayUntilEffect(3, Duration.EndOfTurn)",
                "new ExileTopXMayPlayUntilEffect(3, true, Duration.EndOfTurn)",
            ),
            edited(
                JESKAS,
                "        this.getSpellAbility().addEffect(new JeskasWillEffect());\n",
                "",
            ),
            // The card-local effect: mana, source of the count, guard, controller.
            edited(
                JESKAS,
                "Mana.RedMana(player.getHand().size())",
                "Mana.RedMana(player.getHand().size() + 1)",
            ),
            edited(
                JESKAS,
                "Mana.RedMana(player.getHand().size())",
                "Mana.BlackMana(player.getHand().size())",
            ),
            edited(
                JESKAS,
                "Mana.RedMana(player.getHand().size())",
                "Mana.RedMana(controller.getHand().size())",
            ),
            edited(
                JESKAS,
                "controller == null || player == null || player.getHand().isEmpty()",
                "controller == null || player == null",
            ),
            edited(
                JESKAS,
                "game.getPlayer(source.getFirstTarget())",
                "controller",
            ),
            edited(JESKAS, "import mage.Mana;", ""),
            edited(
                JESKAS,
                "public final class JeskasWill extends CardImpl {",
                "public final class JeskasWill extends CardImpl {\n    private int extra = 0;",
            ),
            format!("{JESKAS}\nclass Extra {{}}\n"),
        ];
        for (index, source) in cases.into_iter().enumerate() {
            assert!(jeskas(&source).is_err(), "case {index} accepted:\n{source}");
        }
    }
}
