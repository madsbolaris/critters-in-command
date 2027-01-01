#!/usr/bin/env python3
"""Preview oracle experiments; add --run to execute and log each completed arm."""

import argparse
from collections import Counter
from datetime import datetime, timezone
from itertools import product
import json
from math import prod
import os
from pathlib import Path
import shlex
import subprocess

if __package__:
    from .goldfish_report import DECKS, PLANNER, check_deck
else:
    from goldfish_report import DECKS, PLANNER, check_deck


RUNS = Path(os.environ.get("ORACLE_ARTIFACT", "simulation/reports/oracle")) / "runs.jsonl"
KINDS = ("mulligan bottom land cast search discard gate tutor attack-target color "
         "force target free-cast finale-x timing payment block").split()
COMMANDS = {"line": "oracle-goldfish", "gap": "oracle-gap",
            "mulligan": "mulligan-audit", "tokens": "benchmark-planner"}


def axis(default, *, choices=None, minimum=1, maximum=None):
    def parse(value):
        items = value.split(",")
        if choices:
            if any(item not in choices for item in items):
                raise argparse.ArgumentTypeError("choose from " + ", ".join(choices))
        else:
            items = [int(item) for item in items]
            if any(n < minimum or (maximum is not None and n > maximum) for n in items):
                raise argparse.ArgumentTypeError(f"expected {minimum}..{maximum or 'larger'}")
        return list(dict.fromkeys(items))

    return {"type": parse, "default": str(default),
            "help": f"comma-separated; default {default}" + (f"; choices: {', '.join(choices)}" if choices else "")}


def parse_args(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    tests = parser.add_subparsers(dest="test", required=True)
    for test, command in COMMANDS.items():
        deck = "Baylen policy comparison" if test == "tokens" else "Bello legacy oracle"
        sub = tests.add_parser(test, help=f"{deck}: {command}", description=__doc__)
        sub.add_argument("--run", action="store_true", help="execute instead of previewing")
        sub.add_argument("--smoke", action="store_true", help="label runs as smoke tests for filtering")
        sub.add_argument("--first", **axis(1))
        sub.add_argument("--seeds", **axis(1))
        sub.add_argument("--threads", type=int, default=4)
        if test != "tokens":
            sub.add_argument("--salts", **axis(4, minimum=1 if test == "line" else 0))
        if test == "line":
            sub.add_argument("--beam", **axis(6))
            sub.add_argument("--depth", **axis(3))
            budget = axis(3000)
            budget["help"] += "; limits deeper search, not depth 1 or resampling"
            sub.add_argument("--budget", **budget)
        if test == "gap":
            sub.add_argument("--kinds", **axis("all", choices=["all", *KINDS]))
            sub.add_argument("--per-kind", **axis(2))
            sub.add_argument("--max-options", **axis(6, minimum=2))
            sub.add_argument("--mode", **axis("passive", choices=["passive", "versus"]))
        if test == "mulligan":
            sub.add_argument("--steps", **axis("0,1,2", minimum=0, maximum=8))
            sub.add_argument("--bottoms", **axis(1, minimum=0, maximum=7))
            sub.add_argument("--max-turns", **axis(25, maximum=250))
        if test == "tokens":
            sub.add_argument("--draw", **axis("guarded", choices=["spare", "attackers", "guarded"]))
            sub.add_argument("--pump", **axis("lethal", choices=["always", "never", "lethal"]))
            sub.add_argument("--mana", **axis("normal", choices=["normal", "off", "0", "20"]))
            sub.add_argument("--max-turns", **axis(40, maximum=255))
    args = parser.parse_args(argv)
    if args.threads < 1:
        parser.error("--threads must be positive")
    if max(args.first) + max(args.seeds) - 1 >= 2**64:
        parser.error("seed range exceeds u64")
    if args.test == "gap":
        if "all" in args.kinds and len(args.kinds) > 1:
            parser.error("choose all or specific kinds")
        if "block" in args.kinds and "passive" in args.mode:
            parser.error("block requires --mode versus")
    return args


def permutations(args):
    axes = {k: v for k, v in vars(args).items() if isinstance(v, list)}
    for values in product(*axes.values()):
        yield dict(zip(axes, values))


def command_for(args, arm, compiled, commander):
    cmd = [str(PLANNER), COMMANDS[args.test], str(compiled), "--commander", commander]
    env = {}
    if args.test == "tokens":
        switches = ["p24", f"pump={arm['pump']}"]
        if arm["draw"] != "spare":
            switches.append("draw-attackers")
        if arm["draw"] == "guarded":
            switches.append("draw-guard")
        if arm["mana"] != "normal":
            switches.append("no-mana" if arm["mana"] == "off" else f"mana-penalty={arm['mana']}")
        env = {"CIC_PLANNER_TOKENS": ",".join(switches), "CIC_THREADS": str(args.threads),
               "CIC_SEED_OFFSET": str(arm["first"] - 1)}
        cmd += ["--games", str(arm["seeds"]), "--max-turns", str(arm["max_turns"])]
    else:
        if arm.get("mode") == "versus":
            env["CIC_ORACLE_VERSUS"] = "1"
        if arm.get("kinds", "all") != "all":
            env["CIC_GAP_KINDS"] = arm["kinds"]
        cmd += ["--threads", str(args.threads)]
        for key, value in arm.items():
            if key not in ("mode", "kinds"):
                flag = {"first": "first-seed", "bottoms": "max-alternative-bottoms"}.get(key, key.replace("_", "-"))
                cmd += [f"--{flag}", str(value)]
    return cmd, env


def observed(test, path, arm):
    if test == "tokens":
        data = json.loads(path.read_text())
        if data["games"] != arm["seeds"] or data.get("failed_seeds"):
            raise ValueError(f"Incomplete policy run: {path}")
        return {"games": data["games"], "wins": data["outcome_counts"]["opponents_defeated"],
                "mean_own_turns": data["mean_own_turns"]}
    counts = Counter(rows=0)
    breakdown = Counter()
    with path.open() as rows:
        for line in rows:
            row = json.loads(line)
            counts["rows"] += 1
            if test == "gap":
                breakdown[row["kind"]] += 1
                counts["options"] += len(row["options"])
            elif test == "mulligan":
                counts["keep_choices"] += len(row["keep"])
                counts["forced"] += int(row["forced"])
            else:
                counts["total_turns_saved"] += row["gain"]
                breakdown[str(row["depth_reached"])] += 1
                counts["evaluations"] += row["evaluations"]
                counts["budget_exhausted"] += int(row["budget_exhausted"])
                counts["depth1_complete"] += int(row["depth1_complete"])
    if test == "line" and counts["rows"] != arm["seeds"]:
        raise ValueError(f"Incomplete search: {path}")
    if test == "gap":
        return {**counts, "by_kind": dict(breakdown)}
    if test == "line":
        return {**counts, "by_depth": dict(breakdown)}
    return dict(counts)


def check_log():
    # Never join a new record to an interrupted write. Avoid reading the entire history.
    with RUNS.open("rb") as log:
        if log.seek(0, os.SEEK_END):
            log.seek(-1, os.SEEK_END)
            if log.read(1) != b"\n":
                raise ValueError(f"Unterminated record in {RUNS}")


def record_run(test, arm, threads, revision, recipe, path, *, smoke=False):
    metrics = observed(test, path, arm)
    method = {"line": "beam", "gap": "gap", "mulligan": "mulligan", "tokens": "policy"}[test]
    if arm.get("salts") == 0:
        method = "census" if test == "gap" else "known_order"
    record = {
        "deck": "baylen" if test == "tokens" else "bello", "test": test, "method": method,
        "smoke": smoke, "revision": revision, "params": {**arm, "threads": threads},
        "metrics": metrics, "recipe": recipe, "output": f"{path.parent.name}/{path.name}",
    }
    check_log()
    with RUNS.open("a") as log:
        log.write(json.dumps(record, allow_nan=False) + "\n")
    return metrics


def main():
    args = parse_args()
    name = "baylen" if args.test == "tokens" else "dumpster-dig"
    compiled = Path(f"simulation/reports/{name}.compile.json")
    commander = check_deck(DECKS[name], compiled)
    arms = prod(len(v) for v in vars(args).values() if isinstance(v, list))
    print(f"{arms} arms, {arms // len(args.seeds) * sum(args.seeds)} seed runs before branching and resampling")
    if args.run:
        check_log()
        subprocess.run(["cargo", "build", "--locked", "--release"], cwd="simulation", check=True)
        revision = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], text=True).strip()
        if subprocess.check_output(["git", "status", "--porcelain", "--", "simulation", "scripts",
                                    ":(exclude)simulation/reports/oracle/runs.jsonl"]):
            revision += "+dirty"
        root = Path(os.environ.get("ORACLE_ARTIFACT", "simulation/target/oracle"))
        directory = root / datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%S%fZ")
        directory.mkdir(parents=True)
        print(f"Results: {directory}", flush=True)
    for i, arm in enumerate(permutations(args), 1):
        cmd, overrides = command_for(args, arm, compiled, commander)
        flags = " ".join(f"--{k.replace('_', '-')} {v}" for k, v in arm.items())
        recipe = f"{args.test} {flags} --threads {args.threads}"
        print(f"{i}: {recipe}", flush=True)
        if not args.run:
            continue
        env = {k: v for k, v in os.environ.items() if not k.startswith("CIC_")}
        path = directory / f"{i}.jsonl"
        if args.test == "tokens":
            path = path.with_suffix(".json")
            overrides["CIC_GAME_LOG"] = str(path.with_suffix(".tsv"))
        else:
            cmd += ["--output", str(path)]
        env.update(overrides)
        with path.with_suffix(".command").open("w") as log:
            command = shlex.join(["env", *(f"{k}={v}" for k, v in overrides.items()), *cmd])
            print(command + (f" > {path}" if args.test == "tokens" else ""), file=log)
        if args.test == "tokens":
            with path.open("w") as output:
                subprocess.run(cmd, env=env, stdout=output, check=True)
        else:
            subprocess.run(cmd, env=env, check=True)
        metrics = record_run(args.test, arm, args.threads, revision, recipe, path, smoke=args.smoke)
        print(json.dumps(metrics), flush=True)


if __name__ == "__main__":
    main()
