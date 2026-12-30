#!/usr/bin/env python3
"""Check that a complete ignored test run matches the reference game's report."""
import argparse
from collections import Counter
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
REPORT = ROOT / "docs/regressions.md"
ROW = re.compile(
    r"\[game-([0-9a-f]+)\] <!-- test ([\w:]+) --> <!-- observed (.*?) -->"
)
TOTAL = re.compile(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;")


def read_report(profile):
    rev = (ROOT / "scripts" / f"{profile}.rev").read_text().strip()
    doc = REPORT.read_text(encoding="utf8")
    link = f"[game-{rev[:8]}]: https://github.com/fellowship-of-the-roms/CrystalShireEngine/commit/{rev}"
    if link not in doc.splitlines():
        raise ValueError(f"missing game commit {rev} in {REPORT}")
    summary = dict(re.findall(r"^\| \[([^\]]+)\]\(#[^)]+\) \| (\d+) \|", doc, re.M))
    counts = Counter()
    recorded = {}
    group = None
    source = ""
    for line in doc.splitlines():
        if line.startswith("## "):
            group = line[3:]
            source = ""
        if line.startswith("**Cause.**"):
            source = line
        if "<!-- test " not in line:
            continue
        match = ROW.search(line)
        if not match or group not in summary:
            raise ValueError(f"unrecognized regression row: {line}")
        commit, name, values = match.groups()
        counts[group] += 1
        if commit != rev[:8]:
            continue
        if f"/blob/{rev}/" not in source:
            raise ValueError(f"{group} needs a cause linked to {rev}")
        if name in recorded:
            raise ValueError(f"duplicate {profile} row for {name}")
        recorded[name] = values
    if counts != Counter({group: int(count) for group, count in summary.items()}):
        raise ValueError(f"summary counts disagree with the report: {counts}")
    return recorded


def observed(log, status, passing=0):
    counts = TOTAL.findall(log)
    if len(counts) != 1:
        raise ValueError("expected one complete integration test result")
    conclusion, passed, failed, ignored = counts[0]
    if int(ignored) or int(passed) != passing or status != (101 if int(failed) else 0):
        raise ValueError(f"unexpected pass, skipped case or process status {status}: {counts}")
    if conclusion != ("FAILED" if int(failed) else "ok"):
        raise ValueError(f"invalid test summary: {counts}")
    results = {}
    for name, body in re.findall(
        r"^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |\nfailures:|\Z)", log, re.M | re.S
    ):
        assertion = re.search(r"^  left: (.+)\n right: (.+)$", body, re.M)
        if not assertion or name in results:
            raise ValueError(f"unexpected failure in {name}:\n{body}")
        results[name] = f"{assertion[1]}, expected {assertion[2]}"
    if len(results) != int(failed):
        raise ValueError(f"read {len(results)} failures from {failed} failing tests")
    return results


def crystal_cases(expected):
    """Require an explicit original-game result for each Core group."""
    rev = (ROOT / "scripts/core.rev").read_text().strip()[:8]
    matches = {}
    passes = set()
    for section in REPORT.read_text(encoding="utf8").split("\n## ")[1:]:
        names = {name for pin, name, _ in ROW.findall(section) if pin == rev}
        if not names:
            continue
        # A group can have both Gen3 and Core failures. Only compare Core.
        decisions = re.findall(r"^\*\*Crystal\.\*\* .*?<!-- crystal (passes|matches) -->", section, re.M)
        if len(decisions) != 1:
            raise ValueError(f"missing or ambiguous Crystal result in {section.splitlines()[0]}")
        if decisions == ["passes"]:
            passes.update(names)
        else:
            matches.update({name: expected[name] for name in names})
    if passes & matches.keys() or passes | matches.keys() != expected.keys():
        raise ValueError("each Core discrepancy needs one Crystal result")
    return passes, matches


def compare_crystal(expected):
    """Compare the same fixtures with the verified original Crystal game."""
    game = ROOT / ".local/crystal"
    data = (game / "pokecrystal.gbc").read_bytes()
    if hashlib.sha1(data, usedforsecurity=False).hexdigest() != "f4cd194bdee0d04ca4eac29e09b8e4e9d818c133":
        sys.exit("Crystal v1.0 checksum mismatch. See pret/pokecrystal roms.sha1.")
    passes, matches = crystal_cases(expected)
    controls = set()
    for line in (ROOT / "scripts/crystal-controls.txt").read_text().splitlines():
        name = line.partition("#")[0].strip()
        if name:
            if name.endswith("::*"):
                controls.update(name[:-1] + side for side in ("player", "opponent"))
            else:
                controls.add(name)
    if not controls or controls & expected.keys():
        sys.exit("expected non-regression controls for Crystal")
    cases = sorted(controls | expected.keys())
    # Bound command lengths on Windows. --exact also catches stale names.
    for start in range(0, len(cases), 120):
        batch = cases[start:start + 120]
        run = subprocess.run(
            ["cargo", "test", "--locked", "--features", "crystal-reference",
             "--test", "core", "--", "--color", "never", "--include-ignored",
             "--exact", *batch],
            cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            encoding="utf8", errors="replace", check=False,
            env={**os.environ, "CSE_COMPARE_CRYSTAL": "1"},
        )
        required = {key: matches[key] for key in batch if key in matches}
        try:
            actual = observed(run.stdout, run.returncode, len(batch) - len(required))
        except ValueError:
            print(run.stdout)
            raise
        if actual != required:
            print(run.stdout)
            sys.exit("Crystal comparison changed. Check each assertion and its evidence.")
    print(f"Crystal v1.0 passed {len(passes)} Core discrepancies and reproduced "
          f"{len(matches)} with identical values. All {len(controls)} controls passed.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", choices=["core", "gen3"])
    parser.add_argument("--crystal", action="store_true",
                        help="also verify each Core group against original Crystal")
    args = parser.parse_args()
    profile = args.profile
    if args.crystal and profile != "core":
        parser.error("--crystal requires core")
    expected = read_report(profile)
    run = subprocess.run(
        ["cargo", profile, "--", "--ignored", "--color", "never"],
        cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        encoding="utf8", errors="replace", check=False,
    )
    print(run.stdout)
    actual = observed(run.stdout, run.returncode)
    if expected != actual:
        for key in sorted(actual.keys() | expected.keys()):
            if actual.get(key) != expected.get(key):
                print(f"{key}: expected report {expected.get(key)!r}, got {actual.get(key)!r}")
        sys.exit("Regression report mismatch")
    message = f"{profile} reproduced {len(actual)} documented failures with unchanged values."
    print(message)
    if args.crystal:
        compare_crystal(expected)
    if "GITHUB_STEP_SUMMARY" in os.environ:
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf8") as summary:
            print(message, file=summary)


if __name__ == "__main__":
    main()
