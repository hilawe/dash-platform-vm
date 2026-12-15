#!/usr/bin/env python3
"""Check the execution-engine dependency's support status against the runway policy, and check that
the front page says so.

Requirements register P4 sets the runway threshold. P7 says an expired line keeps its
architecture-level feasibility evidence, but every version-bound gate becomes stale and the line may
not be described as an integration target.

This is a consistency check rather than an expiry check. Research on an expired line is allowed.
Shipping one while the documents imply it is current is not, so the check fails when the recorded
status and the disclosure disagree. Disclosure can always satisfy it, and waiting never can.

Usage:
    check_dependency_support.py ROOT

ROOT is the top of the public repository. The check reads tools/dependency_support.txt, the lockfile
named in LOCKFILE, README.md, and the summary table in docs/GATE_SPECIFICATION.md.

For each row of the policy, a pass means all of the following:
- the crate is locked at exactly the recorded version, and at no other version
- when the remaining support is below the runway, README.md carries the disclosure sentence that
  disclosure() builds from the row, word for word apart from line wrapping
- when the remaining support is below the runway, the gate summary table marks no gate as passing

What it cannot check. The end date is whatever the policy file records, and nothing here compares it
with the upstream schedule. The disclosure test matches one sentence, so it says nothing about any
other statement in the documents.

Exit status:
    0  the recorded status and the documents agree
    1  they disagree, each problem printed
    2  the check could not run (a missing or unreadable file, a malformed policy, a lockfile not in
       cargo's own layout, or a malformed summary table)

Exit 2 is never a pass.
"""

import datetime
import os
import re
import sys

POLICY = "tools/dependency_support.txt"
LOCKFILE = "metering-prototype/cosmwasm-host/Cargo.lock"
FRONT_PAGE = "README.md"
GATE_SPEC = "docs/GATE_SPECIFICATION.md"
TABLE_HEADING = "## Summary of current standing"
GATES = ("G1", "G2", "G3", "G4", "G5")
STATES = ("pass", "fail", "inconclusive")
DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


class CannotRun(Exception):
    """An input is missing, unreadable or malformed. Exit 2."""


def parse_policy(text):
    """Return (runway_days, rows), each row a dict. A malformed policy raises CannotRun."""
    runway = None
    rows = []
    seen = set()
    for number, raw in enumerate(text.split("\n"), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("RUNWAY_DAYS="):
            value = line[len("RUNWAY_DAYS="):]
            if runway is not None:
                raise CannotRun(f"{POLICY}:{number}: RUNWAY_DAYS is set twice")
            if not value.isdigit() or not value.isascii():
                raise CannotRun(f"{POLICY}:{number}: RUNWAY_DAYS is not a whole number")
            runway = int(value)
            continue
        fields = [f.strip() for f in line.split("|")]
        if len(fields) != 5 or not all(fields):
            raise CannotRun(f"{POLICY}:{number}: a row needs five nonempty fields separated by |")
        crate, version, support_line, ends, source = fields
        if not DATE.match(ends):
            raise CannotRun(f"{POLICY}:{number}: the end date is not YYYY-MM-DD: {ends}")
        try:
            end_date = datetime.date.fromisoformat(ends)
        except ValueError:
            raise CannotRun(f"{POLICY}:{number}: the end date is not a real date: {ends}")
        if crate in seen:
            raise CannotRun(f"{POLICY}:{number}: {crate} has two rows")
        seen.add(crate)
        rows.append({"crate": crate, "version": version, "line": support_line, "ends": ends,
                     "end_date": end_date, "source": source})
    if runway is None:
        raise CannotRun(f"{POLICY} sets no RUNWAY_DAYS")
    if not rows:
        raise CannotRun(f"{POLICY} lists no dependency")
    return runway, rows


def locked_versions(lock_text, crate):
    """Return every version of crate in a Cargo.lock written in the layout cargo generates. Any other
    table header, a repeated or malformed name or version, or a package without both raises."""
    blocks = []
    for raw in lock_text.split("\n"):
        line = raw.strip()
        if line.startswith("["):
            if line != "[[package]]":
                raise CannotRun(f"{LOCKFILE} has a table this check does not read: {line!r}")
            blocks.append({})
        elif blocks and re.match(r"^(name|version)\b", line):
            match = re.fullmatch(r'(name|version) = "([^"\\]+)"', line)
            if not match or match.group(1) in blocks[-1]:
                raise CannotRun(f"{LOCKFILE} has a malformed or repeated package field: {line!r}")
            blocks[-1][match.group(1)] = match.group(2)
    if not blocks or any(set(b) != {"name", "version"} for b in blocks):
        raise CannotRun(f"{LOCKFILE} has no packages, or a package without a name and a version")
    return [b["version"] for b in blocks if b["name"] == crate]


def gate_states(spec_text):
    """Return {G1..G5: state} from the summary table. Anything other than one known row per gate raises."""
    lines = spec_text.split("\n")
    if lines.count(TABLE_HEADING) != 1:
        raise CannotRun(f"{GATE_SPEC} does not have exactly one '{TABLE_HEADING}' heading")
    start = lines.index(TABLE_HEADING)
    rest = lines[start + 1:]
    while rest and not rest[0].strip():
        rest = rest[1:]
    # The table runs to the first blank line, and every line in it must be a plain three-column row,
    # so an escaped bar or a row without its leading bar cannot hide a state.
    table = []
    for line in rest:
        if not line.strip():
            break
        line = line.strip()
        if not line.startswith("|") or not line.endswith("|") or line.count("|") != 4 or "\\|" in line:
            raise CannotRun(f"unsupported summary row: {line!r}")
        table.append(line)
    if len(table) != 2 + len(GATES):
        raise CannotRun(f"the table under '{TABLE_HEADING}' does not have exactly one row per gate")
    header = [c.strip() for c in table[0].strip().strip("|").split("|")]
    separator = [c.strip() for c in table[1].strip().strip("|").split("|")]
    if header != ["Gate", "State", "Blocking issue"]:
        raise CannotRun(f"the table under '{TABLE_HEADING}' does not have the columns Gate, State, Blocking issue")
    if len(separator) != 3 or not all(re.fullmatch(r":?-{3,}:?", c) for c in separator):
        raise CannotRun(f"the table under '{TABLE_HEADING}' has no three-column separator row")
    states = {}
    for row in table[2:]:
        cells = [c.strip() for c in row.strip().strip("|").split("|")]
        if len(cells) != 3:
            raise CannotRun(f"a summary row does not have three cells: {row}")
        gate = cells[0].split(" ", 1)[0]
        state = cells[1].replace("*", "").strip().lower()
        if gate not in GATES or gate in states or state not in STATES:
            raise CannotRun(f"a summary row names an unknown or repeated gate or state: {row}")
        states[gate] = state
    if len(states) != len(GATES):
        raise CannotRun(f"the summary table does not hold all of {', '.join(GATES)}")
    return states


def disclosure(row, runway, remaining):
    """The sentence the front page must carry for a row below the runway."""
    if remaining < 0:
        return (f"Security support for {row['crate']} {row['version']} ended on {row['ends']}, so evidence "
                f"produced against it is for feasibility only and the version is not eligible for "
                f"integration.")
    return (f"Security support for {row['crate']} {row['version']} ends on {row['ends']}, less than the "
            f"{runway}-day runway away, so evidence produced against it is for feasibility only and the "
            f"version is not eligible for integration.")


def collapse(text):
    return " ".join(text.split())


def evaluate(policy_text, lock_text, front_page_text, spec_text, today):
    """Return (report lines, problems, rows checked). Malformed inputs raise CannotRun."""
    runway, rows = parse_policy(policy_text)
    page = collapse(front_page_text)
    states = None
    report, problems, checked = [], [], 0
    for row in rows:
        checked += 1
        remaining = (row["end_date"] - today).days
        report.append(f"{row['crate']} {row['version']}, line {row['line']}, support ends {row['ends']}, "
                      f"{remaining} days remaining against a runway of {runway}")
        versions = locked_versions(lock_text, row["crate"])
        if versions != [row["version"]]:
            problems.append(f"{row['crate']}: the lockfile holds {versions or 'no version'}, "
                            f"the policy records {row['version']}")
        if remaining >= runway:
            report.append("  integration-eligible under P4")
            continue
        report.append("  not integration-eligible, so the front page must say so")
        sentence = disclosure(row, runway, remaining)
        if collapse(sentence) not in page:
            problems.append(f"{FRONT_PAGE} does not carry the disclosure for {row['crate']}: {sentence}")
        if states is None:
            states = gate_states(spec_text)
        passing = [g for g in GATES if states[g] == "pass"]
        if passing:
            problems.append(f"the gate summary marks {', '.join(passing)} as passing while "
                            f"{row['crate']} is not integration-eligible")
    return report, problems, checked


def read_text(root, rel):
    path = os.path.join(root, rel)
    try:
        with open(path, "rb") as fh:
            data = fh.read()
        return data.decode("utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        raise CannotRun(f"cannot read {rel}: {exc}")


def main(argv):
    if len(argv) != 1 or not os.path.isdir(argv[0]):
        print("usage: check_dependency_support.py ROOT (an existing directory)", file=sys.stderr)
        return 2
    root = argv[0]
    try:
        report, problems, checked = evaluate(
            read_text(root, POLICY), read_text(root, LOCKFILE), read_text(root, FRONT_PAGE),
            read_text(root, GATE_SPEC), datetime.datetime.now(datetime.timezone.utc).date())
    except CannotRun as exc:
        print(f"could not run: {exc}", file=sys.stderr)
        return 2
    for line in report:
        print(line)
    for problem in problems:
        print(f"PROBLEM: {problem}")
    print(f"checked {checked} dependencies, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
