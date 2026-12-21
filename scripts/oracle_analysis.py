#!/usr/bin/env python3
"""Diff mining for the goldfish oracle line search (`cic-sim oracle-goldfish`).

Reads the per-seed JSON lines and clusters the oracle's deviations from the policy into named
behaviors: frequency, mean turn gain, and how often the gain survives without future
knowledge (shuffle-preserving lines draw from identically ordered libraries; mulligans and
lines that change the library shuffle count exploit known draws).

Usage: oracle_analysis.py RESULTS.jsonl [--json OUT.json]
"""

from __future__ import annotations

import argparse
import json
import statistics
from collections import Counter, defaultdict

FETCH_LANDS = {
    "Arid Mesa",
    "Bloodstained Mire",
    "Flooded Strand",
    "Marsh Flats",
    "Misty Rainforest",
    "Polluted Delta",
    "Prismatic Vista",
    "Scalding Tarn",
    "Verdant Catacombs",
    "Windswept Heath",
    "Wooded Foothills",
    "Fabled Passage",
    "Evolving Wilds",
    "Terramorphic Expanse",
}


def classify(deviation: dict) -> str:
    kind = deviation["kind"]
    policy = deviation["policy"]
    oracle = deviation["oracle"]
    if kind == "mulligan":
        return "mulligan: keep a hand the policy mulligans" if oracle.startswith("keep") else (
            "mulligan: mulligan a hand the policy keeps"
        )
    if kind == "land":
        p_fetch, o_fetch = policy in FETCH_LANDS, oracle in FETCH_LANDS
        if p_fetch and not o_fetch:
            return "land: play a non-fetch instead of a fetch"
        if o_fetch and not p_fetch:
            return "land: play a fetch instead of a non-fetch"
        if p_fetch and o_fetch:
            return "land: other fetch"
        return "land: other non-fetch land"
    if kind == "cast":
        if oracle == "hold":
            return "cast: hold (cast nothing more this phase)"
        return "cast: cast a different affordable spell first"
    if kind == "gate":
        return f"action: {oracle}"
    if kind == "search":
        return "search: find a different card"
    if kind == "bottom":
        return "mulligan: bottom a different card"
    if kind == "discard":
        return "cleanup: discard a different card"
    return f"{kind}: other"


def mean(values):
    return statistics.fmean(values) if values else 0.0


def analyse(rows: list[dict]) -> dict:
    seeds = len(rows)
    gains = [row["gain"] for row in rows]
    policy_turns = [row["policy_turns"] for row in rows]
    oracle_turns = [row["oracle_turns"] for row in rows]
    preserving = [row for row in rows if row["gain"] > 0 and row["oracle_shuffle_preserving"]]
    summary = {
        "seeds": seeds,
        "policy_mean": mean(policy_turns),
        "oracle_mean": mean(oracle_turns),
        "mean_gain": mean(gains),
        "gain_histogram": dict(sorted(Counter(gains).items())),
        "seeds_with_gain": sum(1 for gain in gains if gain > 0),
        "gain_seeds_shuffle_preserving": len(preserving),
        "oracle_mean_shuffle_preserving_only": mean(
            [
                row["oracle_turns"] if row["oracle_shuffle_preserving"] else row["policy_turns"]
                for row in rows
            ]
        ),
        "evaluations_mean": mean([row["evaluations"] for row in rows]),
        "elapsed_ms_mean": mean([row["elapsed_ms"] for row in rows]),
        "elapsed_ms_p95": sorted(row["elapsed_ms"] for row in rows)[int((seeds - 1) * 0.95)],
        "budget_exhausted": sum(1 for row in rows if row["budget_exhausted"]),
        "depth_reached": dict(Counter(row["depth_reached"] for row in rows)),
        "branch_points_mean": mean([row["branch_points"] for row in rows]),
        "deviations_per_gain_line": mean(
            [len(row["oracle_deviations"]) for row in rows if row["gain"] > 0]
        ),
    }

    # Behaviors in the minimized best lines.
    clusters: dict[str, dict] = defaultdict(
        lambda: {
            "seeds": set(),
            "gains": [],
            "preserving_seeds": set(),
            "turns": [],
            "examples": Counter(),
        }
    )
    for row in rows:
        if row["gain"] <= 0:
            continue
        for deviation in row["oracle_deviations"]:
            name = classify(deviation)
            cluster = clusters[name]
            if row["seed"] not in cluster["seeds"]:
                cluster["gains"].append(row["gain"])
            cluster["seeds"].add(row["seed"])
            if row["oracle_shuffle_preserving"]:
                cluster["preserving_seeds"].add(row["seed"])
            cluster["turns"].append(deviation["turn"])
            cluster["examples"][f'{deviation["policy"][:60]} -> {deviation["oracle"][:60]}'] += 1

    # Single deviations that win earlier on their own (depth-1 sweep, exhaustive).
    singles: dict[str, dict] = defaultdict(
        lambda: {"seeds": set(), "preserving_seeds": set(), "best_gain": {}, "examples": Counter()}
    )
    for row in rows:
        for single in row["single_gains"]:
            name = classify(single["deviation"])
            cluster = singles[name]
            cluster["seeds"].add(row["seed"])
            best = cluster["best_gain"]
            best[row["seed"]] = max(best.get(row["seed"], 0), single["gain"])
            if single["shuffle_preserving"]:
                cluster["preserving_seeds"].add(row["seed"])
            dev = single["deviation"]
            cluster["examples"][f'{dev["policy"][:50]} -> {dev["oracle"][:50]}'] += 1

    behaviors = []
    for name, cluster in clusters.items():
        single = singles.get(name)
        behaviors.append(
            {
                "behavior": name,
                "oracle_line_seeds": len(cluster["seeds"]),
                "oracle_line_mean_seed_gain": mean(cluster["gains"]),
                "oracle_line_shuffle_preserving_seeds": len(cluster["preserving_seeds"]),
                "mean_turn": mean(cluster["turns"]),
                "single_deviation_gain_seeds": len(single["seeds"]) if single else 0,
                "single_deviation_preserving_seeds": len(single["preserving_seeds"])
                if single
                else 0,
                "single_deviation_mean_best_gain": mean(list(single["best_gain"].values()))
                if single
                else 0.0,
                "top_examples": cluster["examples"].most_common(6),
            }
        )
    for name, single in singles.items():
        if name in clusters:
            continue
        behaviors.append(
            {
                "behavior": name,
                "oracle_line_seeds": 0,
                "oracle_line_mean_seed_gain": 0.0,
                "oracle_line_shuffle_preserving_seeds": 0,
                "mean_turn": 0.0,
                "single_deviation_gain_seeds": len(single["seeds"]),
                "single_deviation_preserving_seeds": len(single["preserving_seeds"]),
                "single_deviation_mean_best_gain": mean(list(single["best_gain"].values())),
                "top_examples": single["examples"].most_common(6),
            }
        )
    # Expected gain without future knowledge (library resampled right after the decision).
    checks: dict[str, list[float]] = defaultdict(list)
    for row in rows:
        seen = set()
        for checked in row.get("oracle_checks", []) + row.get("single_checks", []):
            deviation = checked["deviation"]
            key = (deviation["index"], deviation["oracle"])
            if key in seen:
                continue
            seen.add(key)
            checks[classify(deviation)].append(checked["expected_gain"])
    for item in behaviors:
        values = checks.get(item["behavior"], [])
        item["checked"] = len(values)
        item["expected_gain_mean"] = mean(values)
        item["expected_gain_positive"] = sum(1 for value in values if value > 0)
        item["expected_gain_negative"] = sum(1 for value in values if value < 0)
    behaviors.sort(key=lambda item: (-item["oracle_line_seeds"], -item["single_deviation_gain_seeds"]))
    return {"summary": summary, "behaviors": behaviors}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results")
    parser.add_argument("--json")
    args = parser.parse_args()
    with open(args.results, encoding="utf-8") as handle:
        rows = [json.loads(line) for line in handle if line.strip()]
    rows.sort(key=lambda row: row["seed"])
    analysis = analyse(rows)
    if args.json:
        with open(args.json, "w", encoding="utf-8") as handle:
            json.dump(analysis, handle, indent=1)
    summary = analysis["summary"]
    print(json.dumps(summary, indent=1))
    print()
    print("| behavior | oracle-line seeds | mean known gain | shuffle-preserving | single-dev seeds | single mean known gain | checked | expected gain (no foresight) | +/- | mean turn |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for item in analysis["behaviors"]:
        print(
            f'| {item["behavior"]} | {item["oracle_line_seeds"]} | '
            f'{item["oracle_line_mean_seed_gain"]:.2f} | {item["oracle_line_shuffle_preserving_seeds"]} | '
            f'{item["single_deviation_gain_seeds"]} | {item["single_deviation_mean_best_gain"]:.2f} | '
            f'{item["checked"]} | {item["expected_gain_mean"]:+.3f} | '
            f'{item["expected_gain_positive"]}/{item["expected_gain_negative"]} | {item["mean_turn"]:.1f} |'
        )
    print()
    for item in analysis["behaviors"]:
        print(item["behavior"])
        for example, count in item["top_examples"]:
            print(f"   {count:4d}  {example}")


if __name__ == "__main__":
    main()
