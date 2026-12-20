//! Halo Fountain's card-local pieces at the pinned XMage commit: the "tapped creature you
//! control" filter (declaration and its single static initializer, verified token-for-token
//! with every use of the variable accounted for) and the `UntapTargetCost` it feeds.

use std::collections::BTreeSet;

use anyhow::{Context, Result, bail};
use regex::Regex;

use crate::ir::Cost;
use crate::xmage_mana::split_arguments;
use crate::xmage_spell::{require_imports, utility::verify_fragment};

/// The filter variable's name.
const FILTER_VARIABLE: &str = "filter";

/// The pinned declaration and static initializer: a controlled creature filter restricted to
/// tapped permanents, with nothing else added to it.
const FILTER: &str = r#"private static final FilterControlledPermanent filter
            = new FilterControlledCreaturePermanent("tapped creature you control");

    static {
        filter.add(TappedPredicate.TAPPED);
    }"#;

/// Uses of `filter` in the card besides its declaration and initializer: one
/// `TargetControlledPermanent` argument per `UntapTargetCost`.
const FILTER_USES: usize = 3;

/// `UntapTargetCost(new TargetControlledPermanent(filter))` or `(…(N, filter))`: untap N
/// tapped creatures you control. The target never targets (`withNotTarget`), so the choice
/// ignores hexproof and protection.
pub(crate) fn parse_untap_target_cost(
    arguments: &str,
    source: &str,
    mapped: &mut BTreeSet<String>,
) -> Result<Cost> {
    let (constructor, target_arguments) =
        crate::xmage_mana::parse_constructor_expression(arguments)
            .context("unmapped UntapTargetCost arguments")?;
    if constructor != "TargetControlledPermanent" {
        bail!("unmapped UntapTargetCost target {constructor}");
    }
    let parts = split_arguments(&target_arguments)?;
    let count = match parts.as_slice() {
        [filter] if filter.trim() == FILTER_VARIABLE => 1,
        [count, filter] if filter.trim() == FILTER_VARIABLE => Regex::new(r"^\s*(\d+)\s*$")?
            .captures(count)
            .with_context(|| format!("unmapped UntapTargetCost count {count}"))?[1]
            .parse::<usize>()
            .context("UntapTargetCost count")?,
        _ => bail!("unmapped TargetControlledPermanent arguments: {target_arguments}"),
    };
    if count == 0 {
        bail!("unmapped UntapTargetCost count 0");
    }
    verify_fragment(source, FILTER, FILTER_VARIABLE, FILTER_USES)?;
    require_imports(
        source,
        &[
            "mage.abilities.costs.common.UntapTargetCost",
            "mage.filter.common.FilterControlledCreaturePermanent",
            "mage.filter.common.FilterControlledPermanent",
            "mage.filter.predicate.permanent.TappedPredicate",
            "mage.target.common.TargetControlledPermanent",
        ],
    )?;
    mapped.extend(
        [
            "TargetControlledPermanent",
            "FilterControlledCreaturePermanent",
        ]
        .map(str::to_owned),
    );
    Ok(Cost::UntapTappedCreatures { count })
}
