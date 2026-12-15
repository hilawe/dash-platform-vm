"""Tests for the Direction Decision 0 finding procedure (version 10 model).

EXPECTED CASES carry results computed by hand and cross-checked against an independent derivation, since
a wrong hand-computed oracle once enshrined a real bug. PROPERTY TESTS assert invariants over
exhaustively generated inputs.

Every test takes the module under test so the mutation harness can run it against a broken copy.
"""


def _fs(*families):
    return frozenset(families)


def _cov(mod, ok=True):
    """A CoverageRecord that is adequate (ok=True) or inadequate (ok=False)."""
    if ok:
        return mod.CoverageRecord(True, True, True, True, True, True, 3, 2, 1, True, True, True)
    return mod.CoverageRecord(False, True, True, True, True, True, 3, 2, 1, True, True, True)


def _need(mod, served=(), excluded=(), unknown=(), rest="NOT_SERVED", sourced=True, label=""):
    branch = mod.Branch(served=served, excluded=excluded, unknown=unknown, rest=rest)
    if sourced:
        return mod.Need("search", False, "app_builder", "building", "HIGH", True, False, [branch], label)
    return mod.Need("search", False, "app_builder", "opinion", "HIGH", True, False, [branch], label)


def _configs(result):
    return set(result.minimal_configs)


def _subsets(items, size):
    if size == 0:
        yield ()
        return
    for i in range(len(items)):
        for rest in _subsets(items[i + 1:], size - 1):
            yield (items[i],) + rest


# --------------------------------------------------------------------------------------------
# Expected cases
# --------------------------------------------------------------------------------------------

def t_no_adequately_sourced_needs(mod):
    n = _need(mod, served=[_fs(mod.A4)], sourced=False)
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.NO_ADEQUATELY_SOURCED_NEEDS, r


def t_empty_corpus(mod):
    r = mod.decide([], _cov(mod))
    assert r.status == mod.NO_ADEQUATELY_SOURCED_NEEDS, r


def t_current_platform_suffices(mod):
    # Served by the empty addition, meaning the current Platform (A1 baseline) suffices.
    n = _need(mod, served=[frozenset()])
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.RESOLVED, r
    assert r.minimal_configs == [frozenset()], r
    assert r.facts["empty_addition_covers"] is True, r.facts


def t_general_unavoidable(mod):
    n = _need(mod, served=[_fs(mod.A4)])
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.RESOLVED, r
    assert r.minimal_configs == [_fs(mod.A4)], r
    assert mod.A4 in r.unavoidable_families, r


def t_joint_only_service(mod):
    n = _need(mod, served=[_fs(mod.A2, mod.A3)], label="joint")
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.RESOLVED, r
    assert r.minimal_configs == [_fs(mod.A2, mod.A3)], r
    assert r.unavoidable_families == _fs(mod.A2, mod.A3), r
    assert r.facts["every_cover_is_multi_family"] is True, r.facts


def t_either_or_covers(mod):
    n = _need(mod, served=[_fs(mod.A3), _fs(mod.A2, mod.A4)], label="either")
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.RESOLVED, r
    assert _configs(r) == set([_fs(mod.A3), _fs(mod.A2, mod.A4)]), r
    assert r.unavoidable_families == frozenset(), r
    assert r.facts["every_cover_is_multi_family"] is False, r.facts
    assert r.unavoidable_families == frozenset(), r


def t_several_needs_joint_minimum_is_composite(mod):
    n1 = _need(mod, served=[_fs(mod.A2)], label="native")
    n2 = _need(mod, served=[_fs(mod.A4)], label="general")
    r = mod.decide([n1, n2], _cov(mod))
    assert r.status == mod.RESOLVED, r
    assert r.minimal_configs == [_fs(mod.A2, mod.A4)], r


def t_exclusion_is_upward_closed(mod):
    # {A2} serves; {A2, A3} is a forbidden combination. {A2, A3, A4} contains it, so it is NOT_SERVED.
    n = _need(mod, served=[_fs(mod.A2)], excluded=[_fs(mod.A2, mod.A3)])
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.RESOLVED, r
    assert r.minimal_configs == [_fs(mod.A2)], r
    assert n.branches[0].status(_fs(mod.A2, mod.A3, mod.A4)) == mod.NOT_SERVED, "closure"


def t_exclusion_can_force_taxonomy_insufficient(mod):
    # N serves via {A2} but forbids A2+A3. M serves only via {A3}. Any config serving M contains A3; any
    # serving N contains A2 without A3. No single configuration serves both -> TAXONOMY_INSUFFICIENT.
    n = _need(mod, served=[_fs(mod.A2)], excluded=[_fs(mod.A2, mod.A3)], label="N")
    m = _need(mod, served=[_fs(mod.A3)], label="M")
    r = mod.decide([n, m], _cov(mod))
    assert r.status == mod.TAXONOMY_INSUFFICIENT, r


def t_genuinely_taxonomy_insufficient(mod):
    # No configuration serves the need at all: every cell NOT_SERVED.
    n = _need(mod, served=[], rest="NOT_SERVED", label="unservable")
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.TAXONOMY_INSUFFICIENT, r


def t_incomplete_classification_is_invalid(mod):
    # served {A2} with no statement about the rest leaves cells unclassified -> invalid input.
    raised = False
    try:
        mod.Branch(served=[_fs(mod.A2)], rest=None)
    except ValueError:
        raised = True
    assert raised, "an unclassified configuration must be rejected, never a silent NOT_SERVED"


def t_unknown_resolution_cannot_override_fixed_not_served(mod):
    # THE OWNER'S REGRESSION. {A2} is UNKNOWN and every other configuration is fixed NOT_SERVED.
    # Resolving {A2} to SERVED would, by upward closure, force {A2,A3}, {A2,A4}, {A2,A3,A4} to served,
    # but those are fixed NOT_SERVED. That resolution is invalid and dropped, so no serving possibility
    # contains a fixed NOT_SERVED cell, {A2} is effectively forced not-served, and the single need is
    # served by nothing.
    A23 = _fs(mod.A2, mod.A3)
    n = _need(mod, served=[], unknown=[_fs(mod.A2)], rest="NOT_SERVED", label="N")
    poss = mod._serving_possibilities(n)
    assert all(A23 not in p for p in poss), "a resolved unknown must never override a fixed NOT_SERVED"
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.TAXONOMY_INSUFFICIENT, r



def t_unknown_contradicted_by_closure_rejected(mod):
    # {A2} served, so {A2, A3} is served by upward closure; marking it UNKNOWN is a contradiction.
    raised = False
    try:
        mod.Branch(served=[_fs(mod.A2)], unknown=[_fs(mod.A2, mod.A3)], rest="NOT_SERVED")
    except ValueError:
        raised = True
    assert raised, "an unknown already served by upward closure must be rejected"


def t_unknown_changes_result_is_inconclusive(mod):
    # {A4} served, {A2} UNKNOWN, everything else NOT_SERVED. If {A2} serves, minimal covers are {A2}
    # and {A4}; if not, only {A4}. The minimal sets differ, so INCONCLUSIVE, and the competing
    # signatures are preserved.
    # The supersets of {A2} must also be uncertain for {A2} to be able to serve, so rest is UNKNOWN.
    n = _need(mod, served=[_fs(mod.A4)], rest="UNKNOWN", label="uncertain")
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.INCONCLUSIVE, r
    assert "uncertain" in r.reason, r.reason
    assert r.competing_signatures, "competing signatures must be preserved"


def t_conflicting_branches_that_matter(mod):
    b1 = mod.Branch(served=[_fs(mod.A4)], rest="NOT_SERVED")
    b2 = mod.Branch(served=[_fs(mod.A2)], rest="NOT_SERVED")
    n = mod.Need("search", False, "app_builder", "building", "HIGH", True, False, [b1, b2], "conflicted")
    r = mod.decide([n], _cov(mod))
    assert r.status == mod.INCONCLUSIVE, r


def t_coverage_shortfall_is_inconclusive(mod):
    n = _need(mod, served=[_fs(mod.A4)])
    r = mod.decide([n], _cov(mod, ok=False))
    assert r.status == mod.INCONCLUSIVE, r


def t_coverage_is_required(mod):
    n = _need(mod, served=[_fs(mod.A4)])
    raised = False
    try:
        mod.decide([n])
    except TypeError:
        raised = True
    except Exception as exc:
        raise AssertionError("a missing coverage record must raise TypeError, not %s" % type(exc).__name__)
    assert raised, "coverage is a required argument"


def t_coverage_must_be_a_record(mod):
    n = _need(mod, served=[_fs(mod.A4)])
    raised = False
    try:
        mod.decide([n], True)
    except TypeError:
        raised = True
    except Exception as exc:
        raise AssertionError("a non-record coverage must raise TypeError, not %s" % type(exc).__name__)
    assert raised, "coverage must be a CoverageRecord, not an opaque boolean"


def t_a1_is_not_addable(mod):
    raised = False
    try:
        mod.Branch(served=[_fs(mod.A1)], rest="NOT_SERVED")
    except ValueError:
        raised = True
    assert raised, "A1 is the baseline and is not an addable family in a configuration"


def t_no_a1_a2_composite(mod):
    # Two needs, one served by the empty addition, one by {A2}. The minimal cover is {A2}, never a
    # nonsensical {A1, A2}, because A1 is the baseline and not part of a configuration.
    n1 = _need(mod, served=[frozenset()], label="baseline")
    n2 = _need(mod, served=[_fs(mod.A2)], label="native")
    r = mod.decide([n1, n2], _cov(mod))
    assert r.status == mod.RESOLVED, r
    assert r.minimal_configs == [_fs(mod.A2)], r


def t_responsible_names_only_the_cause(mod):
    # Exercises the pin check directly. need M has two serving possibilities that yield different
    # minimal sets, so it causes the disagreement. need K has two possibilities that never change the
    # signature set, so pinning K reduces nothing and K must NOT be named. Dropping the pin check would
    # name both.
    empty = frozenset()
    p_M = [frozenset(), frozenset([empty])]                       # serves nothing, or serves {empty}
    p_K = [frozenset([empty]), frozenset([empty, _fs(mod.A2)])]    # two options, neither shifts the split
    per = [p_M, p_K]
    sigs = mod._signatures(per)
    assert len(sigs) > 1, "the constructed case must actually disagree"

    class _N(object):
        def __init__(self, label):
            self.label = label

    resp = mod._responsible_needs(per, [_N("M"), _N("K")], sigs)
    assert "M" in resp and "K" not in resp, resp


# --------------------------------------------------------------------------------------------
# Coverage and demand
# --------------------------------------------------------------------------------------------

def t_outreach_zero_needs_both_floors(mod):
    assert mod.outreach_coverage_ok(0, 0, 0, True, True, True) is True
    assert mod.outreach_coverage_ok(0, 0, 0, True, False, True) is False


def t_outreach_small_population_census(mod):
    assert mod.outreach_coverage_ok(3, 2, 1, True, True, True) is True


def t_outreach_small_population_nonresponse(mod):
    assert mod.outreach_coverage_ok(3, 2, 0, True, True, True) is False


def t_outreach_large_population_threshold(mod):
    assert mod.outreach_coverage_ok(5, 2, 1, True, True, True) is True
    assert mod.outreach_coverage_ok(5, 2, 0, True, True, True) is False


def t_coverage_developer_channel_direct_or_archive(mod):
    # Direct search of the developer channel satisfies coverage even with no complete archive.
    direct = mod.CoverageRecord(True, True, True, False, True, True, 3, 2, 1, True, True, True)
    assert direct.adequate() is True, "a direct developer-channel search satisfies coverage"
    # Neither a direct search nor a complete archive fails coverage.
    neither = mod.CoverageRecord(True, True, False, False, True, True, 3, 2, 1, True, True, True)
    assert neither.adequate() is False, "neither direct search nor archive fails coverage"


def t_coverage_requires_outreach_completed(mod):
    rec = mod.CoverageRecord(True, True, True, True, True, False, 3, 2, 1, True, True, True)
    assert rec.adequate() is False, "coverage requires outreach completion, not just response counts"


def t_demand_opinion_never(mod):
    assert mod.need_establishes_demand("outreach", False, "core_dev", "opinion", "HIGH", True, True) is False


def t_demand_building_via_outreach_ok(mod):
    assert mod.need_establishes_demand("outreach", False, "app_builder", "building", "MEDIUM", True, False) is True


def t_demand_research_conflict_needs_corroboration(mod):
    assert mod.need_establishes_demand("search", True, "app_builder", "requesting", "HIGH", True, False) is False
    assert mod.need_establishes_demand("search", True, "app_builder", "requesting", "HIGH", True, True) is True


def t_demand_ecosystem_participant_not_discounted(mod):
    # A core-ecosystem participant with no research conflict establishes demand with no extra
    # corroboration, so the developers most likely to have needs are not discounted.
    assert mod.need_establishes_demand("outreach", False, "core_dev", "requesting", "HIGH", True, False) is True


def t_demand_low_or_vague_no(mod):
    assert mod.need_establishes_demand("search", False, "app_builder", "requesting", "LOW", True, True) is False
    assert mod.need_establishes_demand("search", False, "app_builder", "requesting", "HIGH", False, True) is False


# --------------------------------------------------------------------------------------------
# Property tests
# --------------------------------------------------------------------------------------------

def _pool():
    return [frozenset(), _fs("A2"), _fs("A3"), _fs("A4"),
            _fs("A2", "A3"), _fs("A2", "A4"), _fs("A3", "A4")]


def t_property_exactly_one_status_one_need(mod):
    for served in _pool():
        res = mod.decide([_need(mod, served=[served])], _cov(mod))
        assert res.status in mod.STATUSES, (served, res)
        if res.status == mod.RESOLVED:
            assert res.minimal_configs, res


def t_property_facts_never_contradict_configs(mod):
    pool = _pool()
    for a in pool:
        for b in pool:
            res = mod.decide([_need(mod, served=[a]), _need(mod, served=[b])], _cov(mod))
            if res.status != mod.RESOLVED:
                assert res.facts == {}, res
                continue
            m = res.minimal_configs
            f = res.facts
            assert f["empty_addition_covers"] == any(len(c) == 0 for c in m), res
            assert f["every_cover_is_multi_family"] == all(len(c) >= 2 for c in m), res


def t_property_unavoidable_is_intersection(mod):
    pool = _pool()
    for a in pool:
        for b in pool:
            res = mod.decide([_need(mod, served=[a]), _need(mod, served=[b])], _cov(mod))
            m = res.minimal_configs
            if m:
                inter = set(m[0])
                for c in m[1:]:
                    inter &= set(c)
            else:
                inter = set()
            assert res.unavoidable_families == frozenset(inter), (a, b, res)


def t_property_minimal_configs_are_antichain(mod):
    for served in _pool():
        res = mod.decide([_need(mod, served=[served])], _cov(mod))
        for x in res.minimal_configs:
            for y in res.minimal_configs:
                if x is not y:
                    assert not (x < y), (served, res)


def t_property_exclusion_never_serves_a_containing_config(mod):
    pool = [c for c in _pool() if c]
    for s in pool:
        for e in pool:
            if e <= s:
                continue
            try:
                b = mod.Branch(served=[s], excluded=[e], rest="NOT_SERVED")
            except ValueError:
                continue
            for cfg in mod.ALL_CONFIGS:
                if e <= cfg:
                    assert b.status(cfg) == mod.NOT_SERVED, (s, e, cfg)


def t_property_every_cell_classified(mod):
    for served in _pool():
        b = mod.Branch(served=[served] if served else [frozenset()], rest="NOT_SERVED")
        for cfg in mod.ALL_CONFIGS:
            assert b.status(cfg) in mod.CELL_VALUES, (served, cfg)


TESTS = [v for k, v in sorted(globals().items()) if k.startswith("t_")]


def run_all_detailed(mod):
    """Return (test name, True for a failed assertion and False for any other exception, message)."""
    failures = []
    for test in TESTS:
        try:
            test(mod)
        except AssertionError as exc:
            failures.append((test.__name__, True, "assertion: %s" % (exc,)))
        except Exception as exc:
            failures.append((test.__name__, False, "%s: %s" % (type(exc).__name__, exc)))
    return failures


def run_all(mod):
    return [(name, msg) for name, _, msg in run_all_detailed(mod)]


if __name__ == "__main__":
    import sys
    import os
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import decision

    if not __debug__:
        print("the tests need Python assertions, so they cannot run under -O")
        sys.exit(2)
    if not TESTS:
        print("no tests found, which is not a pass")
        sys.exit(2)
    fails = run_all(decision)
    for name, msg in fails:
        print("FAIL %s\n     %s" % (name, msg))
    print("%d tests, %d failures" % (len(TESTS), len(fails)))
    sys.exit(1 if fails else 0)
