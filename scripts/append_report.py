"""Append a completed Actions batch to the current main checkout."""

import argparse
import json
import os
from pathlib import Path


def append_batch(destination, source, revision, run_id, artifact_id):
    benchmarks = destination.name == "benchmarks.jsonl"

    def key(row):
        if benchmarks:
            return row["revision"], row["deck"]
        return row.get("artifact_id"), row["output"]

    with destination.open() as history:
        seen = set()
        for line in history:
            if not line.endswith("\n"):
                raise ValueError(f"Unterminated record in {destination}")
            seen.add(key(json.loads(line)))
    with source.open() as batch:
        rows = [json.loads(line) for line in batch]
    if benchmarks and sorted(row["deck"] for row in rows) != ["baylen", "bello"]:
        raise ValueError("Expected one benchmark per deck")
    additions = []
    for row in rows:
        if not revision.startswith(row["revision"]) or len(row["revision"]) < 7:
            raise ValueError(f"Unexpected measurement revision: {row['revision']}")
        row.update(revision=revision, run_id=run_id, artifact_id=artifact_id)
        if key(row) not in seen:
            additions.append(json.dumps(row, allow_nan=False) + "\n")
            seen.add(key(row))
    with destination.open("a") as history:
        history.writelines(additions)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", choices=["runs", "benchmarks"])
    parser.add_argument("directory", type=Path)
    parser.add_argument("artifact", type=int)
    args = parser.parse_args()
    name = args.report + ".jsonl"
    append_batch(Path("simulation/reports/oracle") / name, args.directory / name,
                 os.environ["GITHUB_SHA"], int(os.environ["GITHUB_RUN_ID"]), args.artifact)
