#!/usr/bin/env python3
"""Run both verified planner decks and package the original JSON with a Markdown report."""

import argparse
import json
from pathlib import Path
import subprocess


DECKS = {
    "dumpster-dig": Path("decks/Dumpster Diving/Dumpster Dig/decklist.txt"),
    "baylen": Path("decks/Somebunny Is Having a Party/Somebunny Brought the Whole Warren/decklist.txt"),
}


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
        f"**{wins:,} wins ({wins / result['games']:.2%})** · "
        f"{outcomes['deck_player_defeated']} defeats · {outcomes['empty_library']} deck-outs · "
        f"{outcomes['turn_limit']} turn limits",
        "",
        "| Own turn | Mean | Median | p95 | Never |",
        "|---|---:|---:|---:|---:|",
    ]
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--games", required=True, type=int)
    args = parser.parse_args()
    decks = {}
    for name, decklist in DECKS.items():
        compiled = Path(f"simulation/reports/{name}.compile.json")
        decks[name] = compiled, check_deck(decklist, compiled)

    args.output.mkdir()
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    sections = [f"# Verified goldfish · {args.games:,} games per deck\n\n"
                f"Commit `{revision}` · seeds 1 through {args.games:,} · 40 own turns maximum."]
    for name, (compiled, commander) in decks.items():
        print(f"Playing {commander}", flush=True)
        path = args.output / f"{name}.json"
        with path.open("w") as output:
            subprocess.run([
                "simulation/target/release/cic-sim", "benchmark-planner", compiled,
                "--commander", commander, "--games", str(args.games), "--max-turns", "40",
            ], stdout=output, check=True)
        sections.append(render(commander, json.loads(path.read_text())))
    (args.output / "report.md").write_text("\n\n".join(sections) + "\n")


if __name__ == "__main__":
    main()
