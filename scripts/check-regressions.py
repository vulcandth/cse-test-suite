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
# A bad game command can stop the CPU before the test reaches its assertion.
# Match the complete turn and fault so a different stop or harness error fails CI.
TURN_FAULT = re.compile(
    r"Error: (turn \d+, after [\w.]+, rolls \[.*\])\n\nCaused by:\n"
    r"    execution stopped: (Fault at [0-9a-f]+:[0-9a-f]{4} in \S+ "
    r"with SP=[0-9a-f]{4}, return=[0-9a-f]{4})"
)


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
        if name in results:
            raise ValueError(f"duplicate failure in {name}")
        if assertion:
            results[name] = f"{assertion[1]}, expected {assertion[2]}"
        elif fault := TURN_FAULT.fullmatch(body.strip()):
            results[name] = f"{fault[2]} on {fault[1]}"
        else:
            raise ValueError(f"unexpected failure in {name}:\n{body}")
    if len(results) != int(failed):
        raise ValueError(f"read {len(results)} failures from {failed} failing tests")
    return results


def reference_cases(expected, reference):
    """Check every Core group against the game that implements the interaction."""
    rev = (ROOT / "scripts/core.rev").read_text().strip()[:8]
    title = {"crystal": "Crystal", "pc16": "PC16"}[reference]
    results = {}
    for section in REPORT.read_text(encoding="utf8").split("\n## ")[1:]:
        rows = {match[2]: line for line in section.splitlines()
                if (match := ROW.search(line)) and match[1] == rev}
        if not rows:
            continue
        group = section.splitlines()[0]
        # PC16 added runtime tables to Crystal. Some tests, e.g. selection
        # of a Tower opponent, also have a meaningful retail comparison.
        lines = [line for line in section.splitlines() if line.startswith(f"**{title}.**")]
        required = any(name.startswith("pc16::") == (reference == "pc16") for name in rows)
        if not required and not lines:
            continue
        if len(lines) != 1:
            raise ValueError(f"missing or ambiguous {title} comparison in {group}")
        tag = rf"<!-- {reference} (passes|matches|observed .+?) -->"
        default = re.findall(tag, lines[0])
        if len(default) != 1 or default[0].startswith("observed "):
            raise ValueError(f"missing or ambiguous {title} result in {group}")
        for name, line in rows.items():
            override = re.findall(tag, line)
            if len(override) > 1:
                raise ValueError(f"ambiguous {title} override for {name}")
            decision, = override or default
            if decision == "passes":
                results[name] = None
            elif decision == "matches":
                results[name] = expected[name]
            else:
                results[name] = decision.removeprefix("observed ")
    return results


def compare_reference(expected, reference):
    """Re-run each applicable Core check, including passing controls."""
    if reference == "crystal":
        title = "Crystal v1.0"
        data = (ROOT / ".local/crystal/pokecrystal.gbc").read_bytes()
        if hashlib.sha1(data, usedforsecurity=False).hexdigest() != "f4cd194bdee0d04ca4eac29e09b8e4e9d818c133":
            sys.exit("Crystal v1.0 checksum mismatch. See pret/pokecrystal roms.sha1.")
    else:
        title = "PC16"
    results = reference_cases(expected, reference)
    extra = {}
    path = ROOT / f"scripts/{reference}-controls.txt"
    for line in path.read_text(encoding="utf8").splitlines():
        entry = line.partition("#")[0].strip()
        if not entry:
            continue
        name, _, observation = entry.partition(" = ")
        if name.endswith("::*"):
            extra.update({name[:-1] + side: None for side in ("player", "opponent")})
        else:
            extra[name] = observation or None
    # Resolved Core cases move to the controls. Keep replaying them even
    # when the report has no open discrepancies for this comparison game.
    if not extra or extra.keys() & expected.keys():
        sys.exit(f"expected nonempty controls separate from Core discrepancies for {title}")
    combined = results | extra
    cases = sorted(combined)
    env = dict(os.environ)
    env.pop("CSE_COMPARE_CRYSTAL", None)
    env.pop("CSE_COMPARE_PC16", None)
    env[f"CSE_COMPARE_{reference.upper()}"] = "1"
    # Bound command lengths on Windows. --exact also catches stale names.
    for start in range(0, len(cases), 120):
        batch = cases[start:start + 120]
        run = subprocess.run(
            ["cargo", "test", "--locked", "--features", "crystal-reference",
             "--test", "core", "--", "--color", "never", "--include-ignored",
             "--exact", *batch],
            cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            encoding="utf8", errors="replace", check=False,
            env=env,
        )
        required = {key: combined[key] for key in batch if combined[key] is not None}
        try:
            actual = observed(run.stdout, run.returncode, len(batch) - len(required))
        except ValueError:
            print(run.stdout)
            raise
        if actual != required:
            print(run.stdout)
            sys.exit(f"{title} comparison changed. Check each assertion and its evidence.")
    passed = sum(value is None for value in results.values())
    same = sum(value == expected[name] for name, value in results.items())
    controls = sum(value is None for value in extra.values())
    if results:
        print(f"{title} passed {passed} Core discrepancies, reproduced {same} exactly "
              f"and differed on {len(results) - passed - same}.")
    print(f"{title} passed {controls} controls and matched "
          f"{len(extra) - controls} upstream-only failures.")


def check_totals(profile, log, failures):
    # With --ignored and no name filter, Rust filters out the default suite.
    counts = re.findall(r"^test result: .*; (\d+) filtered out;", log, re.M)
    if len(counts) != 1:
        raise ValueError("expected the default test count in the ignored run")
    regular = int(counts[0])
    rev = (ROOT / "scripts" / f"{profile}.rev").read_text().strip()[:8]
    label = {"core": "Core", "gen3": "Gen3"}[profile]
    expected = f"[{label} {rev}][game-{rev}] passed {regular:,} of {regular + failures:,} checks."
    header = REPORT.read_text(encoding="utf8").partition("\n## ")[0]
    if expected not in header:
        sys.exit(f"Update the totals in {REPORT}. Expected {expected}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", choices=["core", "gen3"])
    parser.add_argument("--crystal", action="store_true",
                        help="also verify each Core group against original Crystal or PC16")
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
    check_totals(profile, run.stdout, len(actual))
    message = f"{profile} reproduced {len(actual)} documented failures with unchanged values."
    if not actual:
        message = f"{profile} has no documented failures or ignored tests."
    print(message)
    if args.crystal:
        compare_reference(expected, "crystal")
        compare_reference(expected, "pc16")
    if "GITHUB_STEP_SUMMARY" in os.environ:
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf8") as summary:
            print(message, file=summary)


if __name__ == "__main__":
    main()
