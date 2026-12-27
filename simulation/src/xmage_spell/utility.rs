//! Pinned source fragments of the utility spells (Heroic Intervention, Krosan Grip, Commune
//! with Dinosaurs) at the pinned XMage commit, verified token-for-token against the card
//! source (`verify_fragment`, comments stripped) before the spell is extracted.

use anyhow::{Result, bail};

use crate::xmage::java_tokens;
use crate::xmage_mana::strip_comments;

/// Commune with Dinosaurs' locally defined filter variable name.
pub(crate) const COMMUNE_FILTER_VARIABLE: &str = "filter";

/// Commune with Dinosaurs' filter declaration and its single static initializer: "a Dinosaur
/// or land card" is a plain `FilterCard` restricted by `Predicates.or(CardType.LAND,
/// SubType.DINOSAUR)`, with nothing else added to it.
pub(crate) const COMMUNE_FILTER: &str = r#"private static final FilterCard filter = new FilterCard("a Dinosaur or land card");

    static {
        filter.add(Predicates.or(
                CardType.LAND.getPredicate(),
                SubType.DINOSAUR.getPredicate()
        ));
    }"#;

/// Raise the Past's locally defined filter variable name.
pub(crate) const RAISE_FILTER_VARIABLE: &str = "filter";

/// Raise the Past's filter declaration and its single static initializer: "creature cards with
/// mana value 2 or less" is a `FilterCreatureCard` restricted by `ManaValuePredicate(
/// ComparisonType.FEWER_THAN, 3)`, with nothing else added to it.
pub(crate) const RAISE_FILTER: &str = r#"private static final FilterCard filter = new FilterCreatureCard("creature cards with mana value 2 or less");

    static {
        filter.add(new ManaValuePredicate(ComparisonType.FEWER_THAN, 3));
    }"#;

/// The card source contains `fragment` exactly once as a contiguous Java token run, and the
/// variable `variable` appears nowhere else except `extra_uses` more times (its use as an
/// argument), so no other statement can modify it.
pub(crate) fn verify_fragment(
    source: &str,
    fragment: &str,
    variable: &str,
    extra_uses: usize,
) -> Result<()> {
    // Import and package lines name packages (`mage.filter...`), not variables.
    let code = strip_comments(source)
        .lines()
        .filter(|line| {
            let line = line.trim_start();
            !line.starts_with("import ") && !line.starts_with("package ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let source_tokens = java_tokens(&code)?;
    let fragment_tokens = java_tokens(fragment)?;
    let runs = source_tokens
        .windows(fragment_tokens.len())
        .filter(|window| *window == fragment_tokens.as_slice())
        .count();
    if runs != 1 {
        bail!("unmapped locally defined filter {variable}: pinned declaration found {runs} times");
    }
    let uses = |tokens: &[String]| tokens.iter().filter(|token| *token == variable).count();
    if uses(&source_tokens) != uses(&fragment_tokens) + extra_uses {
        bail!("unmapped locally defined filter {variable}: other uses of the variable");
    }
    Ok(())
}
