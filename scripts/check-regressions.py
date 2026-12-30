#!/usr/bin/env python3
"""Check that a complete ignored test run matches the reference game's report."""
import argparse
from collections import Counter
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


def observed(log, status):
    counts = TOTAL.findall(log)
    if len(counts) != 1:
        raise ValueError("expected one complete integration test result")
    conclusion, passed, failed, ignored = counts[0]
    if int(ignored) or int(passed) or status != (101 if int(failed) else 0):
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", choices=["core", "gen3"])
    profile = parser.parse_args().profile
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
    if "GITHUB_STEP_SUMMARY" in os.environ:
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf8") as summary:
            print(message, file=summary)


if __name__ == "__main__":
    main()
