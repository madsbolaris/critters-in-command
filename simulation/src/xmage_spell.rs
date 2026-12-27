//! Exact-shape extraction of instants and sorceries built on `getSpellAbility()`.
//!
//! Targeted removal instants (`ir::is_removal_spell`):
//!
//! - Beast Within: `addTarget(new TargetPermanent())`, `addEffect(new DestroyTargetEffect())`,
//!   `addEffect(new CreateTokenControllerTargetEffect(new BeastToken()))`;
//! - Abrade: `addEffect(new DamageTargetEffect(N))` + `addTarget(new
//!   TargetCreaturePermanent())`, then a second mode `Mode mode = new Mode(new
//!   DestroyTargetEffect()); mode.addTarget(new TargetArtifactPermanent());
//!   this.getSpellAbility().addMode(mode);`;
//! - Chaos Warp: `addEffect(new ChaosWarpShuffleIntoLibraryEffect())`, `addTarget(new
//!   TargetPermanent())`, `addEffect(new ChaosWarpRevealEffect())`, with both card-local
//!   effect classes verified token-for-token against the pinned commit;
//! - Swords to Plowshares: `addTarget(new TargetCreaturePermanent())`, `addEffect(new
//!   ExileAndGainLifeEqualPowerTargetEffect())`;
//! - Path to Exile: `addTarget(new TargetCreaturePermanent())`, `addEffect(new
//!   ExileTargetEffect())`, `addEffect(new SearchLibraryPutInPlayTargetControllerEffect(true)
//!   .setText("..."))` (a chained `setText` on an added effect changes rules text only).
//!
//! X sorceries (`ir::is_x_spell`, a printed cost with exactly one leading `{X}`):
//!
//! - Finale of Devastation: `addEffect(new SearchLibraryGraveyardWithLessMVPutIntoPlay(
//!   StaticFilters.FILTER_CARD_CREATURE))`, `addEffect(new FinaleOfDevastationEffect())`;
//! - Subterranean Tremors: `addEffect(new SubterraneanTremorsEffect())`;
//!
//! with both card-local effect classes verified token-for-token against the pinned commit and
//! the imports their semantics depend on required.
//!
//! Convoke spells (`addAbility(new ConvokeAbility())`, `Effect::Convoke` before the spell
//! ability), only on the X-token shape (March of the Multitudes) and Chord of Calling's
//! `addEffect(new SearchLibraryWithLessCMCPutInPlayEffect(StaticFilters.FILTER_CARD_CREATURE))`
//! (`ir::is_chord_of_calling_spell`, a convoke instant).
//!
//! Utility spells:
//!
//! - Heroic Intervention (instant): a local `Effect effect = new GainAbilityAllEffect(
//!   HexproofAbility.getInstance(), Duration.EndOfTurn, StaticFilters.FILTER_CONTROLLED_PERMANENT,
//!   false)`, an optional `effect.setText("...")` (rules text only), `getSpellAbility().addEffect(
//!   effect)`, then the same reassigned with `IndestructibleAbility.getInstance()`: exactly that
//!   local-variable shape, each assignment added before the next;
//! - Krosan Grip (instant): `addAbility(new SplitSecondAbility())`, `addTarget(new
//!   TargetPermanent(StaticFilters.FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT))`, `addEffect(new
//!   DestroyTargetEffect())`;
//! - Vitalize (instant): `addEffect(new UntapAllControllerEffect(
//!   StaticFilters.FILTER_PERMANENT_CREATURE, "Untap all creatures you control"))`;
//! - Raise the Past (sorcery): `addEffect(new ReturnFromYourGraveyardToBattlefieldAllEffect(
//!   filter))` where `filter` is the pinned local `FilterCreatureCard("creature cards with mana
//!   value 2 or less")` restricted by `ManaValuePredicate(ComparisonType.FEWER_THAN, 3)` and
//!   nothing else (`utility::RAISE_FILTER`, token-for-token);
//! - Commune with Dinosaurs (sorcery): `addEffect(new LookLibraryAndPickControllerEffect(5, 1,
//!   filter, PutCards.HAND, PutCards.BOTTOM_ANY))` where `filter` is the pinned local
//!   `FilterCard("a Dinosaur or land card")` restricted by `Predicates.or(CardType.LAND,
//!   SubType.DINOSAUR)` and nothing else (`utility::COMMUNE_FILTER`, token-for-token).
//!
//! Every statement of the primary constructor must be the `super(...)` call or one of the
//! statements above; every constructor must be argument-exact (`DamageTargetEffect` takes a
//! single integer literal). The parsed ability must then match exactly one of the removal
//! shapes on an instant or one of the X shapes on a sorcery, or extraction fails closed.

use std::collections::BTreeSet;

use anyhow::{Context, Result, bail};
use regex::Regex;

use crate::ir::{
    Ability, AbilityKind, AbilityMode, CardDefinition, CardType, Cost, Effect, TargetSpec,
};
use crate::xmage_mana::{
    parse_constructor_expression, parse_target, primary_constructor_body, split_statements,
    strip_comments, verify_local_class, xmage_token,
};

mod chaos_warp;
pub(crate) mod utility;
mod x_spells;

/// One spell mode under construction: its targets and effects in source order.
#[derive(Default)]
struct PendingMode {
    targets: Vec<TargetSpec>,
    effects: Vec<Effect>,
}

/// Extract a removal instant or X sorcery, `Ok(None)` if the card is not an instant or
/// sorcery whose primary constructor uses `getSpellAbility()`, or an error for any unmapped
/// statement, constructor, argument, or overall shape.
pub fn extract_spell(
    source: &str,
    characteristics: &CardDefinition,
) -> Result<Option<(CardDefinition, BTreeSet<String>)>> {
    if !characteristics
        .card_types
        .iter()
        .any(|kind| matches!(kind, CardType::Instant | CardType::Sorcery))
    {
        return Ok(None);
    }
    let body = strip_comments(primary_constructor_body(source)?);
    if !body.contains("getSpellAbility") {
        return Ok(None);
    }
    let superclass = Regex::new(
        r#"^super\s*\(\s*ownerId\s*,\s*setInfo\s*,\s*new\s+CardType\s*\[\s*\]\s*\{\s*CardType\.[A-Z_]+(?:\s*,\s*CardType\.[A-Z_]+)*\s*\}\s*,\s*"[{}A-Z0-9/]*"\s*\)$"#,
    )?;
    let spell_call = Regex::new(
        r"(?s)^(?:this\s*\.\s*)?getSpellAbility\s*\(\s*\)\s*\.\s*(addTarget|addEffect)\s*\((.*)\)$",
    )?;
    let mode_declaration =
        Regex::new(r"(?s)^Mode\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*(new\s+Mode\s*\(.*\))$")?;
    let mode_target = Regex::new(r"(?s)^([A-Za-z][A-Za-z0-9_]*)\s*\.\s*addTarget\s*\((.*)\)$")?;
    let identifier = Regex::new(r"^[A-Za-z][A-Za-z0-9_]*$")?;
    let add_split_second = Regex::new(
        r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+SplitSecondAbility\s*\(\s*\)\s*\)$",
    )?;
    let add_convoke =
        Regex::new(r"^(?:this\s*\.\s*)?addAbility\s*\(\s*new\s+ConvokeAbility\s*\(\s*\)\s*\)$")?;
    let local_declaration = Regex::new(r"(?s)^Effect\s+([A-Za-z][A-Za-z0-9_]*)\s*=\s*(new\s+.*)$")?;
    let local_assignment = Regex::new(r"(?s)^([A-Za-z][A-Za-z0-9_]*)\s*=\s*(new\s+.*)$")?;
    let local_text = Regex::new(r#"^([A-Za-z][A-Za-z0-9_]*)\s*\.\s*setText\s*\(\s*"[^"]*"\s*\)$"#)?;
    let chained_text =
        Regex::new(r#"(?s)^\s*(new\s+.*\))\s*\.\s*setText\s*\(\s*"[^"]*"\s*\)\s*$"#)?;
    let add_mode = Regex::new(
        r"^(?:this\s*\.\s*)?getSpellAbility\s*\(\s*\)\s*\.\s*addMode\s*\(\s*([A-Za-z][A-Za-z0-9_]*)\s*\)$",
    )?;

    let mut mapped = BTreeSet::new();
    let mut modes = vec![PendingMode::default()];
    // The single declared, not yet added `Mode` variable.
    let mut pending_mode: Option<(String, PendingMode)> = None;
    let mut superclass_calls = 0;
    let mut split_second = false;
    let mut convoke = false;
    let mut local_effect = LocalEffect::default();
    for statement in split_statements(&body)? {
        let statement = statement.trim();
        if superclass.is_match(statement) {
            superclass_calls += 1;
            continue;
        }
        if add_split_second.is_match(statement) {
            if split_second {
                bail!("split second is mapped once: {statement}");
            }
            require_imports(source, &["mage.abilities.keyword.SplitSecondAbility"])?;
            split_second = true;
            mapped.insert("SplitSecondAbility".to_owned());
            continue;
        }
        if add_convoke.is_match(statement) {
            if convoke {
                bail!("convoke is mapped once: {statement}");
            }
            require_imports(source, &["mage.abilities.keyword.ConvokeAbility"])?;
            convoke = true;
            mapped.insert("ConvokeAbility".to_owned());
            continue;
        }
        if let Some(captures) = local_declaration.captures(statement) {
            local_effect.declare(&captures[1], &captures[2], source, &mut mapped)?;
            continue;
        }
        if let Some(captures) = local_text.captures(statement) {
            local_effect.set_text(&captures[1])?;
            continue;
        }
        if let Some(captures) = local_assignment.captures(statement) {
            local_effect.reassign(&captures[1], &captures[2], source, &mut mapped)?;
            continue;
        }
        if let Some(captures) = spell_call.captures(statement)
            && &captures[1] == "addEffect"
            && identifier.is_match(captures[2].trim())
        {
            modes[0].effects.push(local_effect.add(captures[2].trim())?);
            continue;
        }
        if let Some(captures) = spell_call.captures(statement) {
            // A chained `.setText("...")` on an added effect changes the rules text only.
            let expression = match chained_text.captures(&captures[2]) {
                Some(text) if &captures[1] == "addEffect" => text[1].to_owned(),
                _ => captures[2].to_owned(),
            };
            let (constructor, arguments) = parse_constructor_expression(&expression)?;
            let first = &mut modes[0];
            if &captures[1] == "addTarget" {
                first
                    .targets
                    .push(parse_spell_target(&constructor, &arguments, source)?);
            } else {
                first.effects.extend(parse_spell_effect(
                    &constructor,
                    &arguments,
                    source,
                    &mut mapped,
                )?);
            }
            mapped.insert(constructor);
            continue;
        }
        if let Some(captures) = mode_declaration.captures(statement) {
            if pending_mode.is_some() || modes.len() > 1 {
                bail!("only one additional spell mode is mapped: {statement}");
            }
            let (constructor, arguments) = parse_constructor_expression(&captures[2])?;
            if constructor != "Mode" {
                bail!("unmapped mode declaration: {statement}");
            }
            let (effect, effect_arguments) = parse_constructor_expression(&arguments)?;
            let mut mode = PendingMode::default();
            mode.effects.extend(parse_spell_effect(
                &effect,
                &effect_arguments,
                source,
                &mut mapped,
            )?);
            mapped.extend([constructor, effect]);
            pending_mode = Some((captures[1].to_owned(), mode));
            continue;
        }
        if let Some(captures) = add_mode.captures(statement) {
            let Some((variable, mode)) = pending_mode.take() else {
                bail!("addMode of an undeclared mode: {statement}");
            };
            if captures[1] != variable {
                bail!("addMode of an unknown mode variable: {statement}");
            }
            modes.push(mode);
            continue;
        }
        if let Some(captures) = mode_target.captures(statement) {
            let Some((variable, mode)) = pending_mode.as_mut() else {
                bail!("addTarget on an unknown variable: {statement}");
            };
            if captures[1] != *variable || !mode.targets.is_empty() {
                bail!("only one target on the declared mode is mapped: {statement}");
            }
            let (constructor, arguments) = parse_constructor_expression(&captures[2])?;
            mode.targets
                .push(parse_spell_target(&constructor, &arguments, source)?);
            mapped.insert(constructor);
            continue;
        }
        bail!("unmapped spell statement: {statement}");
    }
    if superclass_calls != 1 {
        bail!("expected exactly one superclass constructor call");
    }
    if pending_mode.is_some() {
        bail!("declared spell mode was never added");
    }
    local_effect.finish()?;
    let (targets, effects) = if modes.len() == 1 {
        let mode = modes.pop().expect("one mode");
        (mode.targets, mode.effects)
    } else {
        (
            vec![],
            vec![Effect::Modal {
                modes: modes
                    .into_iter()
                    .map(|mode| AbilityMode {
                        targets: mode.targets,
                        effects: mode.effects,
                    })
                    .collect(),
            }],
        )
    };
    let ability = Ability {
        kind: AbilityKind::Spell,
        trigger: None,
        activation_condition: None,
        cost: Cost::None,
        targets,
        effects,
    };
    let mut abilities = vec![ability.clone()];
    if split_second {
        // The static ability precedes the spell ability (`ir::is_krosan_grip_card`).
        abilities.insert(
            0,
            Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::SplitSecond],
            },
        );
    }
    if convoke {
        // Like split second, the static ability precedes the spell ability.
        abilities.insert(
            0,
            Ability {
                kind: AbilityKind::Static,
                trigger: None,
                activation_condition: None,
                cost: Cost::None,
                targets: vec![],
                effects: vec![Effect::Convoke],
            },
        );
        if split_second
            || !(crate::ir::is_x_token_spell(&ability)
                || crate::ir::is_chord_of_calling_spell(&ability))
        {
            bail!("convoke is only mapped on the X-token and X creature-search spell shapes");
        }
    }
    if split_second && !crate::ir::is_krosan_grip_spell(&ability) {
        bail!("split second is only mapped on Krosan Grip's spell shape");
    }
    if crate::ir::is_removal_spell(&ability) {
        if characteristics.card_types != [CardType::Instant] {
            bail!("removal spell shapes are only mapped on instants");
        }
        if crate::ir::is_krosan_grip_spell(&ability) && !split_second {
            bail!("Krosan Grip's shape requires split second");
        }
    } else if crate::ir::is_utility_spell(&ability) {
        let expected = if crate::ir::is_instant_utility_spell(&ability) {
            CardType::Instant
        } else {
            CardType::Sorcery
        };
        if characteristics.card_types != [expected] {
            bail!("utility spell shapes are only mapped on their instant or sorcery");
        }
    } else if crate::ir::is_x_spell(&ability) {
        if characteristics.card_types != [CardType::Sorcery] {
            bail!("X-spell shapes are only mapped on sorceries");
        }
    } else if crate::ir::is_chord_of_calling_spell(&ability) {
        if characteristics.card_types != [CardType::Instant] || !convoke {
            bail!("the X creature-search spell shape is only mapped on a convoke instant");
        }
    } else if crate::ir::is_token_spell(&ability) || crate::ir::is_x_token_spell(&ability) {
        if !matches!(
            characteristics.card_types.as_slice(),
            [CardType::Instant] | [CardType::Sorcery]
        ) {
            bail!("token spell shapes are only mapped on instants and sorceries");
        }
    } else {
        bail!(
            "unmapped spell shape: only Beast Within's, Abrade's, Chaos Warp's, Krosan Grip's, Heroic Intervention's, Commune with Dinosaurs', Finale of Devastation's, Subterranean Tremors', and the token spells' (create N or X tokens, optionally granting indestructible) are mapped"
        );
    }
    let mut card = characteristics.clone();
    card.abilities = abilities;
    Ok(Some((card, mapped)))
}

/// Heroic Intervention's single local `Effect` variable: declared and assigned a
/// `GainAbilityAllEffect`, optionally given rules text, added to the spell ability, then
/// reassigned and added again; every assignment must be added exactly once, in order.
#[derive(Default)]
struct LocalEffect {
    name: Option<String>,
    /// The assigned effect not yet added to the spell ability.
    pending: Option<Effect>,
    text_set: bool,
    added: usize,
}

impl LocalEffect {
    fn declare(
        &mut self,
        name: &str,
        expression: &str,
        source: &str,
        mapped: &mut BTreeSet<String>,
    ) -> Result<()> {
        if self.name.is_some() {
            bail!("only one local effect variable is mapped: {name}");
        }
        self.name = Some(name.to_owned());
        self.assign(expression, source, mapped)
    }

    fn reassign(
        &mut self,
        name: &str,
        expression: &str,
        source: &str,
        mapped: &mut BTreeSet<String>,
    ) -> Result<()> {
        if self.name.as_deref() != Some(name) || self.pending.is_some() {
            bail!("unmapped assignment to {name}: the previous effect must be added first");
        }
        self.assign(expression, source, mapped)
    }

    fn assign(
        &mut self,
        expression: &str,
        source: &str,
        mapped: &mut BTreeSet<String>,
    ) -> Result<()> {
        let (constructor, arguments) = parse_constructor_expression(expression)?;
        if constructor != "GainAbilityAllEffect" {
            bail!("unmapped local effect constructor {constructor}");
        }
        let arguments = crate::xmage_mana::split_arguments(&arguments)?;
        let [ability, duration, filter, exclude_source] = arguments.as_slice() else {
            bail!("unmapped GainAbilityAllEffect arguments: {arguments:?}");
        };
        let keyword = match ability.trim() {
            "HexproofAbility.getInstance()" => crate::ir::Keyword::Hexproof,
            "IndestructibleAbility.getInstance()" => crate::ir::Keyword::Indestructible,
            other => bail!("unmapped GainAbilityAllEffect ability {other}"),
        };
        // Layer 6 from a resolving spell: the affected permanents are fixed on resolution
        // (`ContinuousEffectImpl.initAffectedObjectsSet`, CR 611.2c).
        if duration.trim() != "Duration.EndOfTurn"
            || filter.trim() != "StaticFilters.FILTER_CONTROLLED_PERMANENT"
            || exclude_source.trim() != "false"
        {
            bail!("unmapped GainAbilityAllEffect arguments: {arguments:?}");
        }
        require_imports(
            source,
            &[
                "mage.abilities.effects.Effect",
                "mage.abilities.effects.common.continuous.GainAbilityAllEffect",
                "mage.abilities.keyword.HexproofAbility",
                "mage.abilities.keyword.IndestructibleAbility",
                "mage.constants.Duration",
                "mage.filter.StaticFilters",
            ],
        )?;
        mapped.insert("GainAbilityAllEffect".to_owned());
        self.text_set = false;
        self.pending = Some(Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn { keyword });
        Ok(())
    }

    /// `setText` changes the rules text only; it needs a pending, not yet added, effect.
    fn set_text(&mut self, name: &str) -> Result<()> {
        if self.name.as_deref() != Some(name) || self.pending.is_none() || self.text_set {
            bail!("unmapped setText on {name}");
        }
        self.text_set = true;
        Ok(())
    }

    fn add(&mut self, name: &str) -> Result<Effect> {
        if self.name.as_deref() != Some(name) {
            bail!("addEffect of an unknown variable {name}");
        }
        let effect = self
            .pending
            .take()
            .with_context(|| format!("{name} was already added"))?;
        self.added += 1;
        Ok(effect)
    }

    fn finish(&self) -> Result<()> {
        if self.pending.is_some() {
            bail!("a local effect was assigned but never added");
        }
        Ok(())
    }
}

/// `TargetPermanent()` (any one permanent), or the empty-argument creature/artifact targets.
fn parse_spell_target(constructor: &str, arguments: &str, source: &str) -> Result<TargetSpec> {
    match constructor {
        "TargetPermanent" if arguments.trim().is_empty() => Ok(crate::ir::any_permanent_target()),
        // FilterArtifactOrEnchantmentPermanent("artifact or enchantment"): one artifact or
        // enchantment permanent (`Predicates.or` of the two card types), any controller.
        "TargetPermanent"
            if arguments.trim() == "StaticFilters.FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT" =>
        {
            require_imports(source, &["mage.filter.StaticFilters"])?;
            Ok(crate::ir::artifact_or_enchantment_target())
        }
        "TargetCreaturePermanent" | "TargetArtifactPermanent" if arguments.trim().is_empty() => {
            parse_target(constructor, arguments)
        }
        other => bail!("unmapped spell target {other}({arguments})"),
    }
}

/// Require every listed `import` (exact fully qualified name) in the card source, so a
/// pinned card-local class's simple names resolve to the classes its semantics assume.
pub(crate) fn require_imports(source: &str, imports: &[&str]) -> Result<()> {
    for import in imports {
        let pattern = Regex::new(&format!(r"(?m)^\s*import\s+{}\s*;", regex::escape(import)))?;
        if !pattern.is_match(source) {
            bail!("missing import {import}");
        }
    }
    Ok(())
}

/// One constructor's effects (Subterranean Tremors' card-local effect is three IR effects).
fn parse_spell_effect(
    constructor: &str,
    arguments: &str,
    source: &str,
    mapped: &mut BTreeSet<String>,
) -> Result<Vec<Effect>> {
    use crate::ir::{Keyword, TokenDefinition};
    let empty = arguments.trim().is_empty();
    Ok(vec![match constructor {
        "DestroyTargetEffect" if empty => Effect::DestroyTarget,
        // Path to Exile: "Exile target creature."
        "ExileTargetEffect" if empty => {
            require_imports(source, &["mage.abilities.effects.common.ExileTargetEffect"])?;
            Effect::ExileTarget
        }
        // Swords to Plowshares: "Exile target creature. Its controller gains life equal to
        // its power."
        "ExileAndGainLifeEqualPowerTargetEffect" if empty => {
            require_imports(
                source,
                &["mage.abilities.effects.common.ExileAndGainLifeEqualPowerTargetEffect"],
            )?;
            Effect::ExileTargetControllerGainsLifeEqualPower
        }
        // Path to Exile: "Its controller may search their library for a basic land card, put
        // that card onto the battlefield tapped, then shuffle." (`(true)`: tapped,
        // `FILTER_CARD_BASIC_LAND`, the target's controller).
        "SearchLibraryPutInPlayTargetControllerEffect" if arguments.trim() == "true" => {
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.search.SearchLibraryPutInPlayTargetControllerEffect",
                ],
            )?;
            Effect::TargetControllerMaySearchBasicLandOntoBattlefieldTapped
        }
        // Chord of Calling: "Search your library for a creature card with mana value X or
        // less, put it onto the battlefield, then shuffle."
        "SearchLibraryWithLessCMCPutInPlayEffect"
            if arguments.trim() == "StaticFilters.FILTER_CARD_CREATURE" =>
        {
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.search.SearchLibraryWithLessCMCPutInPlayEffect",
                    "mage.filter.StaticFilters",
                ],
            )?;
            Effect::SearchLibraryPutWithManaValueAtMostX {
                card_types: vec![CardType::Creature],
            }
        }
        // Vitalize: "Untap all creatures you control." (the text argument is the rules text).
        "UntapAllControllerEffect"
            if arguments.trim()
                == r#"StaticFilters.FILTER_PERMANENT_CREATURE, "Untap all creatures you control""# =>
        {
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.UntapAllControllerEffect",
                    "mage.filter.StaticFilters",
                ],
            )?;
            Effect::UntapAllControlledCreatures
        }
        "DamageTargetEffect" => {
            let amount = Regex::new(r"^\s*(\d+)\s*$")?
                .captures(arguments)
                .with_context(|| format!("unmapped DamageTargetEffect arguments: {arguments}"))?[1]
                .parse::<u16>()
                .context("DamageTargetEffect amount")?;
            Effect::DealDamageToTarget { amount }
        }
        "CreateTokenControllerTargetEffect" => {
            let (token_class, token_arguments) = parse_constructor_expression(arguments)?;
            if !token_arguments.trim().is_empty() {
                bail!("unmapped token constructor arguments: {token_arguments}");
            }
            let token = xmage_token(&token_class)?;
            mapped.insert(token_class);
            Effect::CreateTokenForTargetController { token, amount: 1 }
        }
        // "Create N <token>." / "Create X <token>." (`CreateTokenEffect(token, amount)` on the
        // spell ability: the amount is an integer literal or `GetXValue.instance`).
        "CreateTokenEffect" => {
            let arguments = crate::xmage_mana::split_arguments(arguments)?;
            let [token_expression, amount] = arguments.as_slice() else {
                bail!("unmapped spell CreateTokenEffect arguments: {arguments:?}");
            };
            let (token_class, token_arguments) = parse_constructor_expression(token_expression)?;
            if !token_arguments.trim().is_empty() {
                bail!("unmapped token constructor arguments: {token_arguments}");
            }
            let token = xmage_token(&token_class)?;
            mapped.insert(token_class);
            if amount.trim() == "GetXValue.instance" {
                require_imports(source, &["mage.abilities.dynamicvalue.common.GetXValue"])?;
                Effect::CreateTokensByX { token }
            } else {
                let amount = Regex::new(r"^\s*(\d+)\s*$")?
                    .captures(amount)
                    .with_context(|| format!("unmapped CreateTokenEffect amount: {amount}"))?[1]
                    .parse::<u8>()
                    .context("CreateTokenEffect amount")?;
                if amount == 0 {
                    bail!("unmapped CreateTokenEffect amount 0");
                }
                Effect::CreateToken { token, amount }
            }
        }
        // "Creatures you control gain indestructible until end of turn." Layer 6 from a
        // resolving spell: the affected creatures are fixed on resolution (CR 611.2c).
        "GainAbilityAllEffect" => {
            let arguments = crate::xmage_mana::split_arguments(arguments)?;
            let [ability, duration, filter] = arguments.as_slice() else {
                bail!("unmapped spell GainAbilityAllEffect arguments: {arguments:?}");
            };
            if ability.trim() != "IndestructibleAbility.getInstance()"
                || duration.trim() != "Duration.EndOfTurn"
                || filter.trim() != "StaticFilters.FILTER_CONTROLLED_CREATURES"
            {
                bail!("unmapped spell GainAbilityAllEffect arguments: {arguments:?}");
            }
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.continuous.GainAbilityAllEffect",
                    "mage.abilities.keyword.IndestructibleAbility",
                    "mage.constants.Duration",
                    "mage.filter.StaticFilters",
                ],
            )?;
            Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                keyword: Keyword::Indestructible,
            }
        }
        "ChaosWarpShuffleIntoLibraryEffect" if empty => {
            verify_local_class(
                source,
                chaos_warp::SHUFFLE_EFFECT_NAME,
                chaos_warp::SHUFFLE_EFFECT,
            )?;
            Effect::ShuffleTargetIntoOwnersLibrary
        }
        "ChaosWarpRevealEffect" if empty => {
            verify_local_class(
                source,
                chaos_warp::REVEAL_EFFECT_NAME,
                chaos_warp::REVEAL_EFFECT,
            )?;
            // The pinned reveal effect's own constructors.
            mapped.extend(["CardsImpl", "FilterPermanentCard"].map(str::to_owned));
            Effect::OwnerRevealsTopPermanentOntoBattlefield
        }
        // The shared XMage effect, argument-exact: "Search your library and/or graveyard for
        // a creature card with mana value X or less and put it onto the battlefield. If you
        // search your library this way, shuffle."
        "SearchLibraryGraveyardWithLessMVPutIntoPlay"
            if arguments.trim() == "StaticFilters.FILTER_CARD_CREATURE" =>
        {
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.search.SearchLibraryGraveyardWithLessMVPutIntoPlay",
                    "mage.filter.StaticFilters",
                ],
            )?;
            Effect::SearchLibraryOrGraveyardPutWithManaValueAtMostX {
                card_types: vec![CardType::Creature],
            }
        }
        "FinaleOfDevastationEffect" if empty => {
            verify_local_class(
                source,
                x_spells::FINALE_EFFECT_NAME,
                x_spells::FINALE_EFFECT,
            )?;
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.continuous.BoostControlledEffect",
                    "mage.abilities.effects.common.continuous.GainAbilityControlledEffect",
                    "mage.abilities.keyword.HasteAbility",
                    "mage.constants.Duration",
                    "mage.filter.common.FilterCreaturePermanent",
                    "mage.util.CardUtil",
                ],
            )?;
            // The pinned effect's own constructors.
            mapped.extend(
                [
                    "BoostControlledEffect",
                    "GainAbilityControlledEffect",
                    "FilterCreaturePermanent",
                ]
                .map(str::to_owned),
            );
            Effect::IfXAtLeast {
                threshold: 10,
                effects: vec![
                    Effect::BoostControlledCreaturesByXUntilEndOfTurn,
                    Effect::GainKeywordControlledCreaturesUntilEndOfTurn {
                        keyword: Keyword::Haste,
                    },
                ],
            }
        }
        // Commune with Dinosaurs: five cards, one pick, the pinned local `filter`, to hand,
        // the rest to the bottom in any order.
        "LookLibraryAndPickControllerEffect" => {
            let arguments = crate::xmage_mana::split_arguments(arguments)?;
            let [count, pick, filter, picked, rest] = arguments.as_slice() else {
                bail!("unmapped LookLibraryAndPickControllerEffect arguments");
            };
            if count.trim() != "5"
                || pick.trim() != "1"
                || filter.trim() != utility::COMMUNE_FILTER_VARIABLE
                || picked.trim() != "PutCards.HAND"
                || rest.trim() != "PutCards.BOTTOM_ANY"
            {
                bail!("unmapped LookLibraryAndPickControllerEffect arguments: {arguments:?}");
            }
            utility::verify_fragment(
                source,
                utility::COMMUNE_FILTER,
                utility::COMMUNE_FILTER_VARIABLE,
                1,
            )?;
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.LookLibraryAndPickControllerEffect",
                    "mage.constants.CardType",
                    "mage.constants.PutCards",
                    "mage.constants.SubType",
                    "mage.filter.FilterCard",
                    "mage.filter.predicate.Predicates",
                ],
            )?;
            mapped.insert("FilterCard".to_owned());
            Effect::LookAtTopCardsPickToHandRestToBottom {
                count: 5,
                filter: crate::ir::dinosaur_or_land_filter(),
            }
        }
        // Raise the Past: "Return all creature cards with mana value 2 or less from your
        // graveyard to the battlefield." (the pinned local `filter`, untapped).
        "ReturnFromYourGraveyardToBattlefieldAllEffect"
            if arguments.trim() == utility::RAISE_FILTER_VARIABLE =>
        {
            utility::verify_fragment(
                source,
                utility::RAISE_FILTER,
                utility::RAISE_FILTER_VARIABLE,
                1,
            )?;
            require_imports(
                source,
                &[
                    "mage.abilities.effects.common.ReturnFromYourGraveyardToBattlefieldAllEffect",
                    "mage.constants.ComparisonType",
                    "mage.filter.FilterCard",
                    "mage.filter.common.FilterCreatureCard",
                    "mage.filter.predicate.mageobject.ManaValuePredicate",
                ],
            )?;
            mapped.extend(["FilterCreatureCard", "ManaValuePredicate"].map(str::to_owned));
            Effect::ReturnCreatureCardsFromGraveyardToBattlefield {
                maximum_mana_value: 2,
            }
        }
        "SubterraneanTremorsEffect" if empty => {
            verify_local_class(
                source,
                x_spells::TREMORS_EFFECT_NAME,
                x_spells::TREMORS_EFFECT,
            )?;
            require_imports(
                source,
                &[
                    "mage.abilities.keyword.FlyingAbility",
                    "mage.filter.common.FilterArtifactPermanent",
                    "mage.filter.common.FilterCreaturePermanent",
                    "mage.filter.predicate.Predicates",
                    "mage.filter.predicate.mageobject.AbilityPredicate",
                    "mage.game.permanent.token.SubterraneanTremorsLizardToken",
                    "mage.util.CardUtil",
                ],
            )?;
            mapped.extend(
                [
                    "FilterCreaturePermanent",
                    "FilterArtifactPermanent",
                    "AbilityPredicate",
                    "SubterraneanTremorsLizardToken",
                ]
                .map(str::to_owned),
            );
            return Ok(vec![
                Effect::DamageEachCreatureX {
                    except_keyword: Some(Keyword::Flying),
                },
                Effect::IfXAtLeast {
                    threshold: 4,
                    effects: vec![Effect::DestroyAll {
                        filter: crate::ir::all_artifacts_filter(),
                        no_regen: false,
                    }],
                },
                Effect::IfXAtLeast {
                    threshold: 8,
                    effects: vec![Effect::CreateToken {
                        token: TokenDefinition::subterranean_tremors_lizard(),
                        amount: 1,
                    }],
                },
            ]);
        }
        other => bail!("unmapped spell effect {other}({arguments})"),
    }])
}

#[cfg(test)]
mod tests {
    use crate::ir::{Effect, TokenDefinition};
    use crate::xmage::extract_card;

    const BEAST_WITHIN: &str = include_str!("../references/xmage/cards/beast-within/source.java");
    const ABRADE: &str = include_str!("../references/xmage/cards/abrade/source.java");
    const CHAOS_WARP: &str = include_str!("../references/xmage/cards/chaos-warp/source.java");
    const FINALE: &str =
        include_str!("../references/xmage/cards/finale-of-devastation/source.java");
    const TREMORS: &str =
        include_str!("../references/xmage/cards/subterranean-tremors/source.java");
    const HEROIC: &str = include_str!("../references/xmage/cards/heroic-intervention/source.java");
    const GRIP: &str = include_str!("../references/xmage/cards/krosan-grip/source.java");
    const COMMUNE: &str =
        include_str!("../references/xmage/cards/commune-with-dinosaurs/source.java");

    fn edited(source: &str, from: &str, to: &str) -> String {
        assert!(source.contains(from), "{from}");
        source.replacen(from, to, 1)
    }

    #[test]
    fn pinned_sources_extract_exactly() {
        let beast = extract_card(BEAST_WITHIN, "Beast Within", "BeastWithin").unwrap();
        assert_eq!(&beast.card, crate::generated::beast_within::definition());
        assert!(crate::ir::is_destroy_and_beast_spell(
            &beast.card.abilities[0]
        ));
        assert!(matches!(
            &beast.card.abilities[0].effects[1],
            Effect::CreateTokenForTargetController { token, amount: 1 } if *token == TokenDefinition::beast()
        ));
        let abrade = extract_card(ABRADE, "Abrade", "Abrade").unwrap();
        assert_eq!(&abrade.card, crate::generated::abrade::definition());
        assert!(crate::ir::is_modal_damage_or_destroy_artifact_spell(
            &abrade.card.abilities[0]
        ));
        let warp = extract_card(CHAOS_WARP, "Chaos Warp", "ChaosWarp").unwrap();
        assert_eq!(&warp.card, crate::generated::chaos_warp::definition());
        assert!(crate::ir::is_chaos_warp_spell(&warp.card.abilities[0]));
        for constructor in ["CardsImpl", "FilterPermanentCard", "TargetPermanent"] {
            assert!(
                warp.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn variants_fail_closed() {
        let cases = [
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "new TargetPermanent()",
                    "new TargetCreaturePermanent()",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "new DestroyTargetEffect()",
                    "new DestroyTargetEffect(true)",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "new BeastToken())",
                    "new BeastToken(), 2, false)",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(BEAST_WITHIN, "new BeastToken()", "new WolfToken()"),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(BEAST_WITHIN, "CardType.INSTANT", "CardType.SORCERY"),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "this.getSpellAbility().addEffect(new DestroyTargetEffect());",
                    "",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "this.getSpellAbility().addEffect(new DestroyTargetEffect());",
                    "this.getSpellAbility().addEffect(new DestroyTargetEffect()); this.getSpellAbility().addEffect(new DestroyTargetEffect());",
                ),
            ),
            (
                "Beast Within",
                "BeastWithin",
                edited(
                    BEAST_WITHIN,
                    "this.getSpellAbility().addTarget(new TargetPermanent());",
                    "this.getSpellAbility().addTarget(new TargetPermanent()); this.getSpellAbility().setAbilityWord(null);",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "new DamageTargetEffect(3)",
                    "new DamageTargetEffect(3, false)",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "new TargetArtifactPermanent()",
                    "new TargetCreaturePermanent()",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(ABRADE, "this.getSpellAbility().addMode(mode);", ""),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "this.getSpellAbility().addMode(mode);",
                    "this.getSpellAbility().addMode(mode); this.getSpellAbility().addMode(mode);",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "mode.addTarget(new TargetArtifactPermanent());",
                    "mode.addTarget(new TargetArtifactPermanent()); mode.addTarget(new TargetArtifactPermanent());",
                ),
            ),
            (
                "Abrade",
                "Abrade",
                edited(
                    ABRADE,
                    "new Mode(new DestroyTargetEffect())",
                    "new Mode(new DamageTargetEffect(3))",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "Zone.BATTLEFIELD, true, true",
                    "Zone.BATTLEFIELD, false, true",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "new FilterPermanentCard().match",
                    "new FilterCreatureCard().match",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "this.getSpellAbility().addEffect(new ChaosWarpRevealEffect());",
                    "",
                ),
            ),
            (
                "Chaos Warp",
                "ChaosWarp",
                edited(
                    CHAOS_WARP,
                    "new TargetPermanent()",
                    "new TargetNonlandPermanent()",
                ),
            ),
        ];
        for (name, class, source) in cases {
            assert!(
                extract_card(&source, name, class).is_err(),
                "{name} variant extracted: {source}"
            );
        }
    }

    #[test]
    fn pinned_x_sources_extract_exactly() {
        let finale = extract_card(FINALE, "Finale of Devastation", "FinaleOfDevastation").unwrap();
        assert_eq!(
            &finale.card,
            crate::generated::finale_of_devastation::definition()
        );
        assert!(crate::ir::is_finale_of_devastation_spell(
            &finale.card.abilities[0]
        ));
        assert_eq!(finale.card.mana_cost[0], crate::ir::ManaSymbol::X);
        let tremors = extract_card(TREMORS, "Subterranean Tremors", "SubterraneanTremors").unwrap();
        assert_eq!(
            &tremors.card,
            crate::generated::subterranean_tremors::definition()
        );
        assert!(crate::ir::is_subterranean_tremors_spell(
            &tremors.card.abilities[0]
        ));
        for constructor in [
            "BoostControlledEffect",
            "GainAbilityControlledEffect",
            "SearchLibraryGraveyardWithLessMVPutIntoPlay",
        ] {
            assert!(
                finale.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
        for constructor in [
            "AbilityPredicate",
            "FilterArtifactPermanent",
            "SubterraneanTremorsLizardToken",
        ] {
            assert!(
                tremors.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn pinned_utility_sources_extract_exactly() {
        use crate::ir::Keyword;
        let heroic = extract_card(HEROIC, "Heroic Intervention", "HeroicIntervention").unwrap();
        assert_eq!(
            &heroic.card,
            crate::generated::heroic_intervention::definition()
        );
        assert!(crate::ir::is_heroic_intervention_spell(
            &heroic.card.abilities[0]
        ));
        assert_eq!(
            heroic.card.abilities[0].effects,
            [
                Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                    keyword: Keyword::Hexproof
                },
                Effect::GrantKeywordToControlledPermanentsUntilEndOfTurn {
                    keyword: Keyword::Indestructible
                },
            ]
        );
        assert!(heroic.mapped_constructors.contains("GainAbilityAllEffect"));
        let grip = extract_card(GRIP, "Krosan Grip", "KrosanGrip").unwrap();
        assert_eq!(&grip.card, crate::generated::krosan_grip::definition());
        assert!(crate::ir::is_krosan_grip_card(&grip.card));
        assert_eq!(grip.card.abilities[0].effects, [Effect::SplitSecond]);
        for constructor in [
            "SplitSecondAbility",
            "TargetPermanent",
            "DestroyTargetEffect",
        ] {
            assert!(
                grip.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
        let commune =
            extract_card(COMMUNE, "Commune with Dinosaurs", "CommuneWithDinosaurs").unwrap();
        assert_eq!(
            &commune.card,
            crate::generated::commune_with_dinosaurs::definition()
        );
        assert!(crate::ir::is_commune_with_dinosaurs_spell(
            &commune.card.abilities[0]
        ));
        for constructor in ["FilterCard", "LookLibraryAndPickControllerEffect"] {
            assert!(
                commune.mapped_constructors.contains(constructor),
                "{constructor}"
            );
        }
    }

    #[test]
    fn utility_variants_fail_closed() {
        let heroic = |from: &str, to: &str| {
            (
                "Heroic Intervention",
                "HeroicIntervention",
                edited(HEROIC, from, to),
            )
        };
        let grip = |from: &str, to: &str| ("Krosan Grip", "KrosanGrip", edited(GRIP, from, to));
        let commune = |from: &str, to: &str| {
            (
                "Commune with Dinosaurs",
                "CommuneWithDinosaurs",
                edited(COMMUNE, from, to),
            )
        };
        let hexproof = "new GainAbilityAllEffect(HexproofAbility.getInstance(), Duration.EndOfTurn, StaticFilters.FILTER_CONTROLLED_PERMANENT, false)";
        let heroic_swapped = {
            let swapped = HEROIC
                .replace("HexproofAbility.getInstance()", "@@")
                .replace(
                    "IndestructibleAbility.getInstance()",
                    "HexproofAbility.getInstance()",
                )
                .replace("@@", "IndestructibleAbility.getInstance()");
            ("Heroic Intervention", "HeroicIntervention", swapped)
        };
        let cases = [
            // Heroic Intervention: arguments, duration, filter, effect count and order,
            // local-variable shape, imports, card type.
            heroic(
                "HexproofAbility.getInstance()",
                "ShroudAbility.getInstance()",
            ),
            heroic("Duration.EndOfTurn", "Duration.EndOfGame"),
            heroic(
                "StaticFilters.FILTER_CONTROLLED_PERMANENT",
                "StaticFilters.FILTER_PERMANENT",
            ),
            heroic(
                "FILTER_CONTROLLED_PERMANENT, false",
                "FILTER_CONTROLLED_PERMANENT, true",
            ),
            heroic(
                "FILTER_CONTROLLED_PERMANENT, false",
                "FILTER_CONTROLLED_PERMANENT",
            ),
            heroic(
                "new GainAbilityAllEffect(HexproofAbility",
                "new GainAbilityControlledEffect(HexproofAbility",
            ),
            heroic("getSpellAbility().addEffect(effect);", ""),
            heroic(
                "getSpellAbility().addEffect(effect);",
                "getSpellAbility().addEffect(effect); getSpellAbility().addEffect(effect);",
            ),
            heroic(
                "effect.setText(\"permanents you control gain hexproof\");",
                "effect.setText(\"a\"); effect.setText(\"b\");",
            ),
            heroic(
                "effect.setText(\"and indestructible until end of turn\");",
                &format!(
                    "getSpellAbility().addEffect(effect); effect = {hexproof}; effect.setText(\"x\");"
                ),
            ),
            heroic(
                "effect.setText(\"and indestructible until end of turn\");",
                &format!(
                    "effect.setText(\"x\"); getSpellAbility().addEffect(effect); effect = {hexproof};"
                ),
            ),
            heroic(
                "getSpellAbility().addEffect(effect);\n    }",
                "getSpellAbility().addEffect(effect); this.getSpellAbility().addEffect(new DestroyTargetEffect());\n    }",
            ),
            heroic("Effect effect = new", "ContinuousEffect effect = new"),
            heroic(
                "effect = new GainAbilityAllEffect(Indestructible",
                "other = new GainAbilityAllEffect(Indestructible",
            ),
            heroic(
                "IndestructibleAbility.getInstance()",
                "HexproofAbility.getInstance()",
            ),
            heroic("CardType.INSTANT", "CardType.SORCERY"),
            heroic(
                "import mage.abilities.keyword.HexproofAbility;",
                "import mage.abilities.keyword.ShroudAbility;",
            ),
            heroic(
                "import mage.filter.StaticFilters;",
                "import mage.filter.common.StaticFilters;",
            ),
            heroic(
                "effect.setText(\"permanents you control gain hexproof\");",
                "effect.setText(\"a\"); Effect second = effect;",
            ),
            heroic_swapped,
            // Krosan Grip: split second, target filter, effect, card type, imports.
            grip("this.addAbility(new SplitSecondAbility());", ""),
            grip(
                "this.addAbility(new SplitSecondAbility());",
                "this.addAbility(new SplitSecondAbility()); this.addAbility(new SplitSecondAbility());",
            ),
            grip("new SplitSecondAbility()", "new SplitSecondAbility(true)"),
            grip("new SplitSecondAbility()", "new FlashAbility()"),
            grip(
                "StaticFilters.FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT",
                "StaticFilters.FILTER_PERMANENT_ARTIFACT",
            ),
            grip(
                "new TargetPermanent(StaticFilters.FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT)",
                "new TargetPermanent()",
            ),
            grip(
                "new TargetPermanent(StaticFilters.FILTER_PERMANENT_ARTIFACT_OR_ENCHANTMENT)",
                "new TargetArtifactPermanent()",
            ),
            grip("new DestroyTargetEffect()", "new DestroyTargetEffect(true)"),
            grip(
                "this.getSpellAbility().addEffect(new DestroyTargetEffect());",
                "this.getSpellAbility().addEffect(new DestroyTargetEffect()); this.getSpellAbility().addEffect(new DestroyTargetEffect());",
            ),
            grip("CardType.INSTANT", "CardType.SORCERY"),
            grip(
                "import mage.abilities.keyword.SplitSecondAbility;",
                "import mage.abilities.keyword.FlashAbility;",
            ),
            grip(
                "import mage.filter.StaticFilters;",
                "import mage.filter.common.StaticFilters;",
            ),
            // Commune with Dinosaurs: the pinned local filter and every constructor argument.
            commune("\"a Dinosaur or land card\"", "\"a Dinosaur card\""),
            commune(
                "CardType.LAND.getPredicate()",
                "CardType.CREATURE.getPredicate()",
            ),
            commune(
                "SubType.DINOSAUR.getPredicate()",
                "SubType.DRAGON.getPredicate()",
            ),
            commune("Predicates.or(", "Predicates.and("),
            commune(
                "private static final FilterCard filter",
                "private static FilterCard filter",
            ),
            commune("new FilterCard(", "new FilterCreatureCard("),
            commune(
                "filter.add(Predicates.or(",
                "filter.add(CardType.ARTIFACT.getPredicate()); filter.add(Predicates.or(",
            ),
            commune(
                "this.getSpellAbility().addEffect(",
                "filter.add(CardType.ARTIFACT.getPredicate()); this.getSpellAbility().addEffect(",
            ),
            commune("(5, 1, filter,", "(4, 1, filter,"),
            commune("(5, 1, filter,", "(6, 1, filter,"),
            commune("(5, 1, filter,", "(5, 2, filter,"),
            commune("(5, 1, filter,", "(5, 1, StaticFilters.FILTER_CARD,"),
            commune("PutCards.HAND", "PutCards.GRAVEYARD"),
            commune("PutCards.BOTTOM_ANY", "PutCards.TOP_ANY"),
            commune("PutCards.BOTTOM_ANY", "PutCards.BOTTOM_RANDOM"),
            commune("PutCards.BOTTOM_ANY)", "PutCards.BOTTOM_ANY, true)"),
            commune("CardType.SORCERY", "CardType.INSTANT"),
            commune(
                "import mage.constants.SubType;",
                "import mage.constants.CardType;",
            ),
            commune(
                "import mage.filter.predicate.Predicates;",
                "import mage.filter.predicate.mageobject.Predicates;",
            ),
            commune(
                "import mage.abilities.effects.common.LookLibraryAndPickControllerEffect;",
                "import mage.abilities.effects.common.LookLibraryControllerEffect;",
            ),
        ];
        for (name, class, source) in cases {
            assert!(
                extract_card(&source, name, class).is_err(),
                "{name} variant extracted: {source}"
            );
        }
    }

    #[test]
    fn x_variants_fail_closed() {
        let finale = |from: &str, to: &str| {
            (
                "Finale of Devastation",
                "FinaleOfDevastation",
                edited(FINALE, from, to),
            )
        };
        let tremors = |from: &str, to: &str| {
            (
                "Subterranean Tremors",
                "SubterraneanTremors",
                edited(TREMORS, from, to),
            )
        };
        let cases = [
            finale(
                "StaticFilters.FILTER_CARD_CREATURE",
                "StaticFilters.FILTER_CARD",
            ),
            finale("\"{X}{G}{G}\"", "\"{X}{X}{G}\""),
            finale("\"{X}{G}{G}\"", "\"{G}{G}\""),
            finale("\"{X}{G}{G}\"", "\"{G}{X}{G}\""),
            finale("CardType.SORCERY", "CardType.INSTANT"),
            finale("xValue >= 10", "xValue >= 9"),
            finale(
                "new BoostControlledEffect(xValue, xValue, Duration.EndOfTurn)",
                "new BoostControlledEffect(xValue, xValue, Duration.WhileOnBattlefield)",
            ),
            finale("HasteAbility.getInstance()", "TrampleAbility.getInstance()"),
            finale(
                "new FilterCreaturePermanent());",
                "new FilterCreaturePermanent(), true);",
            ),
            finale(
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
                "",
            ),
            finale(
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect()); this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
            ),
            finale(
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect());",
                "this.getSpellAbility().addEffect(new FinaleOfDevastationEffect()); this.getSpellAbility().setAbilityWord(null);",
            ),
            finale(
                "import mage.abilities.effects.common.continuous.BoostControlledEffect;",
                "import mage.abilities.effects.common.BoostControlledEffect;",
            ),
            tremors("damage >= 4", "damage >= 3"),
            tremors("damage >= 8", "damage >= 7"),
            tremors(
                "Predicates.not(new AbilityPredicate(FlyingAbility.class))",
                "new AbilityPredicate(FlyingAbility.class)",
            ),
            tremors(
                "permanent.destroy(source, game, false)",
                "permanent.destroy(source, game, true)",
            ),
            tremors(
                "permanent.damage(damage, sourceId, source, game, false, true)",
                "permanent.damage(damage, sourceId, source, game, false, false)",
            ),
            tremors("putOntoBattlefield(1,", "putOntoBattlefield(2,"),
            tremors("\"{X}{R}\"", "\"{R}\""),
            tremors("\"{X}{R}\"", "\"{R}{X}\""),
            tremors(
                "new SubterraneanTremorsEffect()",
                "new SubterraneanTremorsEffect(1)",
            ),
            tremors(
                "import mage.filter.common.FilterArtifactPermanent;",
                "import mage.filter.FilterArtifactPermanent;",
            ),
            tremors(
                "import mage.game.permanent.token.SubterraneanTremorsLizardToken;",
                "import mage.game.permanent.token.LizardToken;",
            ),
        ];
        for (name, class, source) in cases {
            assert!(
                extract_card(&source, name, class).is_err(),
                "{name} variant extracted: {source}"
            );
        }
    }
}
