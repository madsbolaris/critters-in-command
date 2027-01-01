#!/usr/bin/env python3
"""Run both verified planner decks and package the original JSON with a Markdown report."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import tempfile


DECKS = {
    "dumpster-dig": Path("decks/Dumpster Diving/Dumpster Dig/decklist.txt"),
    "baylen": Path("decks/Somebunny Is Having a Party/Somebunny Brought the Whole Warren/decklist.txt"),
}
PLANNER = Path("simulation/target/release/cic-sim")
MAX_TURNS = 40


def digest(data):
    return hashlib.sha256(data).hexdigest()


def cache_key(inputs):
    return digest(json.dumps(inputs, sort_keys=True).encode())


def save(path, data):
    # A superseded Actions run can be cancelled between decks.
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as tmp:
        tmp.write(data)
    Path(tmp.name).replace(path)


def build_inputs():
    # Cargo's dep-info includes Rust modules and include_str!/include_bytes! data.
    dependencies = PLANNER.with_suffix(".d").read_text().split(": ", 1)[1]
    return [Path(p).resolve().relative_to(Path.cwd()) for p in shlex.split(dependencies)]


def source_key(revision, compiled, decklist, settings):
    # Index measurements by source tree too: the PR base need not be built
    # again, and a squash merge can have a different SHA from the PR checkout.
    tree = subprocess.check_output([
        "git", "ls-tree", "-r", "-z", revision, "--", ".cargo", *build_inputs(),
        "simulation/Cargo.toml", "simulation/Cargo.lock", "simulation/rust-toolchain.toml",
        "simulation/.cargo", "simulation/build.rs", compiled, decklist,
    ])
    return cache_key([digest(tree), settings])


def planner_command(compiled, commander, settings):
    return [str(PLANNER), "benchmark-planner", str(compiled), "--report-p59", "--commander", commander,
            "--games", str(settings["games"]), "--max-turns", str(settings["max_turns"])]


def measurement_key(binary, compiled, commander, settings):
    # Formatting doesn't change the parsed deck. Preserve the order of its cards.
    deck = json.loads(compiled.read_bytes())
    return cache_key([binary, deck, planner_command(compiled, commander, settings), settings])


def measure(cache, binary, compiled, commander, settings):
    key = measurement_key(binary, compiled, commander, settings)
    path = cache / f"{key}.json" if cache else None
    if path and path.exists():
        print(f"Cache hit: {commander} ({key})", flush=True)
        raw = path.read_bytes()
        status = "cached"
    else:
        print(f"Simulating {commander} ({key})", flush=True)
        # Fix the default policy and seed range; never inherit local A/B or checkpoint settings.
        env = {k: v for k, v in os.environ.items() if not k.startswith("CIC_")}
        raw = subprocess.check_output(planner_command(compiled, commander, settings), env=env)
        status = "simulated"
    result = json.loads(raw)
    failures = result.get("failed_seeds", {})
    if (result["games"] + len(failures) != settings["games"] or result["max_turns"] != settings["max_turns"]
            or sum(result["outcome_counts"].values()) != result["games"]):
        raise ValueError(f"Incomplete planner output for {commander}")
    for seed, reason in failures.items():
        print(f"Excluded {commander} seed {seed}: {reason}", flush=True)
    if path and status == "simulated":
        save(path, raw)
    return raw, status


def comparison(result, baseline):
    if baseline is None:
        return "No cached measurements for this base. No extra games were run."
    def turn(run, event, stat):
        distribution = run["deck_metrics"][event]
        return distribution[stat] if distribution["histogram"] else None

    lines = ["| Metric | Base | Current | Change |", "|---|---:|---:|---:|"]
    for label, value in [
        ("Valid games", lambda r: r["games"]),
        ("Failed seeds", lambda r: len(r.get("failed_seeds", {}))),
        ("Wins", lambda r: r["outcome_counts"]["opponents_defeated"]),
        ("Mean first knockout", lambda r: turn(r, "first_knockout_turn", "mean")),
        ("Mean win turn", lambda r: turn(r, "third_knockout_turn", "mean")),
        ("Median win turn", lambda r: turn(r, "third_knockout_turn", "median")),
        ("p95 win turn", lambda r: turn(r, "third_knockout_turn", "p95")),
        ("Mean mulligans", lambda r: r["deck_metrics"]["mean_mulligans"]),
    ]:
        before, after = value(baseline), value(result)
        values = ["-" if v is None else f"{v:.4f}" for v in (before, after)]
        delta = "-" if None in (before, after) else f"{after - before:+.4f}"
        lines.append(f"| {label} | {values[0]} | {values[1]} | {delta} |")
    return "\n".join(lines)


def check_deck(decklist, compiled):
    cards = json.loads(compiled.read_text())["cards"]
    lines = [line.strip() for line in decklist.read_text().splitlines() if line.strip()]
    if lines != [f"{card['quantity']} {card['name']}" for card in cards]:
        raise ValueError(f"{compiled} does not match {decklist}; regenerate it with compile-deck")
    return cards[0]["name"]


def render(commander, result):
    metrics = result["deck_metrics"]
    outcomes = result["outcome_counts"]
    wins = outcomes["opponents_defeated"]
    lines = [
        f"## {commander}",
        "",
        f"**{result['games']:,} valid games** · {len(result.get('failed_seeds', {}))} failed seeds",
        "",
    ]
    if result.get("failed_seeds"):
        lines.append("P59 failures excluded from all gameplay metrics and the result hash:\n")
        for seed, reason in result["failed_seeds"].items():
            lines.append(f"- Seed {seed}: `{reason}`")
        lines.append("")
    lines.extend([
        f"**{wins:,} wins ({wins / result['games']:.2%})** · "
        f"{outcomes['deck_player_defeated']} defeats · {outcomes['empty_library']} deck-outs · "
        f"{outcomes['turn_limit']} turn limits",
        "",
        "| Own turn | Mean | Median | p95 | Never |",
        "|---|---:|---:|---:|---:|",
    ])
    for label, key in [
        ("First commander cast", "commander_first_cast_turn"),
        ("First knockout", "first_knockout_turn"),
        ("Second knockout", "second_knockout_turn"),
        ("First lethal board", "first_lethal_on_board_turn"),
        ("Win", "third_knockout_turn"),
    ]:
        dist = metrics[key]
        stats = f"{dist['mean']:.4f} | {dist['median']} | {dist['p95']}" if dist["histogram"] else "- | - | -"
        lines.append(f"| {label} | {stats} | {dist['never']} |")
    lines.extend([
        "",
        f"Kept seven: {metrics['keep_seven_rate']:.2%}. Mean mulligans: {metrics['mean_mulligans']:.3f}. "
        f"Mean commander casts: {metrics['commander_casts_mean']:.3f}, "
        f"recasts: {metrics['commander_recasts_mean']:.3f}, "
        f"departures: {metrics['commander_left_battlefield_mean']:.3f} "
        f"({metrics['games_commander_left_battlefield_rate']:.2%} of games with a departure).",
        "",
        "### Pressure and resources",
        "",
        "Mean / median. Totals and lethal rates include finished games. Other columns use games still live.",
        "",
        "| Turn | Live | Lethal by turn | Life lost total | Combat total | Power | Cards drawn total | "
        "Lands | Land drop | Mana made | Spent on spells | Made total | Spent total |",
        "|---:" * 13 + "|",
    ])
    for turn in metrics["per_turn"]:
        def pair(key):
            value = turn[key]
            return f"{value['mean']:.2f} / {value['median']:g}"

        lines.append(
            f"| {turn['turn']} | {turn['games_alive']} | {turn['lethal_on_board_rate_by_turn']:.2%} | "
            f"{pair('opponent_life_lost_cumulative')} | {pair('combat_damage_cumulative')} | "
            f"{pair('board_power_live')} | {pair('cards_drawn_cumulative')} | "
            f"{pair('lands_on_battlefield_live')} | {turn['land_drop_hit_rate_live']:.2%} | "
            f"{pair('mana_produced_live')} | {pair('mana_spent_on_spells_live')} | "
            f"{pair('mana_produced_cumulative')} | {pair('mana_spent_on_spells_cumulative')} |"
        )
    lines.extend([
        "",
        f"{result['games_per_second']:.2f} games/s · median {result['median_game_ns'] / 1e6:.1f} ms · "
        f"p95 {result['p95_game_ns'] / 1e6:.1f} ms per game.",
        "",
        f"Result SHA-256: `{result['result_sha256']}`",
    ])
    return "\n".join(lines)


def benchmark_record(name, revision, settings, result, status):
    metrics = result["deck_metrics"]
    return {
        "revision": revision, "deck": "bello" if name == "dumpster-dig" else name,
        "status": status, "first_seed": settings["first_seed"], "attempts": settings["games"],
        "max_turns": result["max_turns"], "games": result["games"],
        "failed_seeds": result.get("failed_seeds", {}), "outcome_counts": result["outcome_counts"],
        "mean_own_turns": result["mean_own_turns"], "mean_mulligans": metrics["mean_mulligans"],
        "keep_seven_rate": metrics["keep_seven_rate"], "result_sha256": result["result_sha256"],
        "milestones": {
            name: {stat: metrics[name][stat] for stat in ("mean", "median", "p95", "never")}
            for name in ("commander_first_cast_turn", "first_knockout_turn", "second_knockout_turn",
                         "third_knockout_turn", "first_lethal_on_board_turn")
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--games", required=True, type=int)
    parser.add_argument("--cache", type=Path)
    parser.add_argument("--base", help="PR base commit available in the local checkout")
    args = parser.parse_args()
    decks = {}
    for name, decklist in DECKS.items():
        compiled = Path(f"simulation/reports/{name}.compile.json")
        decks[name] = compiled, check_deck(decklist, compiled)

    if args.base and not args.cache:
        parser.error("--base requires --cache")
    args.output.mkdir()
    if args.cache:
        args.cache.mkdir(parents=True, exist_ok=True)
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    binary = digest(PLANNER.read_bytes())
    settings = {"games": args.games, "max_turns": MAX_TURNS, "first_seed": 1,
                "rustc": subprocess.check_output(["rustc", "-Vv"], cwd="simulation", text=True)}
    sections = [f"# Verified goldfish · {args.games:,} attempts per deck\n\n"
                f"Commit `{revision}` · seeds 1 through {args.games:,} · {MAX_TURNS} own turns maximum."]
    if args.base:
        sections.append(f"Compared with `{args.base}`. Negative turn changes mean earlier events.")
    records = []
    for name, (compiled, commander) in decks.items():
        raw, status = measure(args.cache, binary, compiled, commander, settings)
        result = json.loads(raw)
        records.append(benchmark_record(name, revision, settings, result, status))
        (args.output / f"{name}.json").write_bytes(raw)
        report = render(f"{commander} ({status})", result)
        if args.base:
            index = args.cache / source_key(args.base, compiled, DECKS[name], settings)
            baseline = None
            if index.exists():
                base_raw = index.read_bytes()
                baseline = json.loads(base_raw)
                (args.output / f"{name}.base.json").write_bytes(base_raw)
            report += "\n\n### Change from base\n\n" + comparison(result, baseline)
        if args.cache:
            index = source_key(revision, compiled, DECKS[name], settings)
            save(args.cache / index, raw)
        sections.append(report)
    (args.output / "report.md").write_text("\n\n".join(sections) + "\n")
    (args.output / "benchmarks.jsonl").write_text("".join(json.dumps(row) + "\n" for row in records))


if __name__ == "__main__":
    main()
