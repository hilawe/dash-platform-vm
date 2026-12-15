"""Mutation check for the Direction Decision 0 finding procedure (version 10 model).

A test does not exist until it has been watched failing. This harness breaks each outcome branch and
each load-bearing rule in `decision.py`, runs the full suite against the broken copy, and requires that
the suite FAILS every time. A surviving mutation is an untested branch, and it stops this check.

A mutation counts as caught only when the mutant loads and at least one test fails an assertion. A
mutant that does not load is a broken mutation rather than a caught one, and a mutant that only makes
tests raise some other exception has not been caught by a check. Both stop this check, as does an
empty list of tests or mutations.

Exit status: 0 every mutation caught, 1 a mutation survived, 2 the check could not run.
"""

import os
import sys
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import test_decision  # noqa: E402

SOURCE = open(os.path.join(HERE, "decision.py")).read()

MUTATIONS = [
    ("exclusion closure dropped (exact match)",
     "        forbidden = _closure_up(excluded)                # NOT_SERVED, upward closure of forbidden combos",
     "        forbidden = set(frozenset(c) for c in excluded)  # broken: exact match, not closure"),

    ("unknown-contradicted-by-closure check disabled",
     '            if c in served_closed:\n                raise ValueError("an unknown configuration is already served by upward closure")',
     '            if False:\n                raise ValueError("an unknown configuration is already served by upward closure")'),

    ("coverage record type check disabled",
     "    if not isinstance(coverage, CoverageRecord):\n        raise TypeError(\"coverage must be a CoverageRecord\")",
     "    if True:\n        pass  # broken: type check removed"),

    ("coverage adequacy ignored",
     "    if not coverage.adequate():",
     "    if False and not coverage.adequate():"),

    ("adequately-sourced filter ignored",
     "    working = [n for n in needs if n.adequately_sourced]",
     "    working = list(needs)"),

    ("signature disagreement branch disabled",
     "    if len(sigs) > 1:",
     "    if False:"),

    ("empty covering not taxonomy insufficient",
     "    if not minimal:\n        return Result(TAXONOMY_INSUFFICIENT,",
     "    if False:\n        return Result(TAXONOMY_INSUFFICIENT,"),

    ("minimality filter removed",
     "    return [c for c in configs if not any(o < c for o in configs)]",
     "    return list(configs)"),

    ("serving intersection replaced by union",
     "            nxt = serving if covering is None else (covering & serving)",
     "            nxt = serving if covering is None else (covering | serving)"),

    ("unavoidable via union not intersection",
     "            inter &= set(c)",
     "            inter |= set(c)"),

    ("fact: empty addition covers constant",
     '            "empty_addition_covers": any(len(c) == 0 for c in m),',
     '            "empty_addition_covers": True,'),

    ("fact: multi-family uses any not all",
     '            "every_cover_is_multi_family": all(len(c) >= 2 for c in m),',
     '            "every_cover_is_multi_family": any(len(c) >= 2 for c in m),'),

    ("responsible over-names (drop the pin check)",
     "            if len(_signatures(pinned)) < len(sigs):\n                responsible.append(working[i].label or \"unlabeled need\")\n                break",
     "            responsible.append(working[i].label or \"unlabeled need\")\n            break"),

    ("demand: opinion allowed",
     '    if commitment == "opinion":\n        return False',
     '    if commitment == "opinion":\n        return True'),

    ("demand: research conflict needs no corroboration",
     "    if research_conflict and not corroborated_outside_conflict:\n        return False",
     "    if False:\n        return False"),

    ("outreach large threshold removed",
     "    return (contacted * 100) >= (60 * selected)",
     "    return True"),

    ("coverage ignores developer-channel evidence",
     "        developer_channel_ok = self.developer_channel_searched or self.community_archive_complete\n        community_ok = self.community_floor_met and developer_channel_ok",
     "        developer_channel_ok = True\n        community_ok = self.community_floor_met and developer_channel_ok"),

    ("coverage ignores outreach completion",
     "        return bool(self.gov_code_floor_met and community_ok and self.outreach_completed",
     "        return bool(self.gov_code_floor_met and community_ok and True"),

    ("unknown resolution overrides fixed NOT_SERVED (consistency skip removed)",
     "            if closed & branch.insufficient:\n                continue",
     "            if False:\n                continue"),
]


def build(source):
    mod = types.ModuleType("decision_mutant")
    mod.__dict__["__file__"] = "decision_mutant.py"
    exec(compile(source, "decision_mutant.py", "exec"), mod.__dict__)
    return mod


def main():
    if not __debug__:
        print("the tests need Python assertions, so the check cannot run under -O")
        return 2
    if not test_decision.TESTS or not MUTATIONS:
        print("no tests or no mutations, which is not a pass")
        return 2
    baseline = build(SOURCE)
    base_failures = test_decision.run_all(baseline)
    if base_failures:
        print("BASELINE IS NOT GREEN, mutation results would be meaningless")
        for name, msg in base_failures:
            print("  FAIL %s: %s" % (name, msg))
        return 1
    print("baseline green: %d tests, 0 failures\n" % len(test_decision.TESTS))

    survivors = []
    for name, old, new in MUTATIONS:
        count = SOURCE.count(old)
        if count != 1:
            print("MUTATION SPEC BROKEN: %r matches %d times for %s" % (old, count, name))
            return 2
        try:
            mutant = build(SOURCE.replace(old, new, 1))
        except Exception as exc:
            print("MUTATION DOES NOT LOAD: %s (%s: %s)" % (name, type(exc).__name__, exc))
            return 2
        failures = test_decision.run_all_detailed(mutant)
        checked = [f for f in failures if f[1]]
        if checked:
            print("  caught  %-52s %d assertions failed, first: %s" % (name, len(checked), checked[0][0]))
        elif failures:
            print("  SURVIVED %-52s only raised %s, no assertion failed" % (name, failures[0][2]))
            survivors.append(name)
        else:
            print("  SURVIVED %-52s NO TEST FAILED" % name)
            survivors.append(name)

    print("\n%d mutations, %d caught, %d survived"
          % (len(MUTATIONS), len(MUTATIONS) - len(survivors), len(survivors)))
    if survivors:
        print("\nSURVIVING MUTATIONS MEAN UNCOVERED BRANCHES:")
        for s in survivors:
            print("  " + s)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
