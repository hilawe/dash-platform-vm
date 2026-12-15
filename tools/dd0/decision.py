"""The Direction Decision 0 finding procedure, as an executable function (version 10 model).

SHELVED by decision D-38 on 2026-12-14, as the executable record of the draft method. If the study
resumes, the code and the method prose must agree before any finding, and a disagreement blocks one.

THE UNIT. A1 is the PERMANENT BASELINE, the current Platform, always present and never a combinable
family and never eliminable. The ADDABLE families are A2, A3 and A4. A CONFIGURATION is what is deployed
ON TOP of the baseline, a subset of {A2, A3, A4}, so there are eight configurations including the EMPTY
addition, which means the current Platform suffices.

CLASSIFICATION. For each need, EVERY one of the eight configurations is explicitly SERVED, NOT_SERVED or
UNKNOWN. There is no implicit default: an unclassified configuration is invalid input, never a silent
NOT_SERVED. NOT_SERVED is the closure of the EXCLUDED (forbidden) combinations, so any configuration
containing a forbidden combination is NOT_SERVED. SERVED is upward-closed off exclusions, so a superset
of a served configuration serves unless it contains a forbidden combination. An UNKNOWN configuration
that upward closure already forces to SERVED is a contradiction and is rejected.

COVERAGE is judged on the DEPLOYED configuration: a configuration covers the corpus when it is SERVED for
every adequately-sourced need. The PRIMARY result is the set of minimal covering configurations; the
status and the literal set predicates are summaries of it.

WHAT THIS CANNOT ESTABLISH. That a human classified a need correctly or that a described mechanism is
real. Those are human judgments the module discloses, which is why the tests can encode a wrong oracle
and an independent review is the check on the tests themselves.
"""

A1 = "A1"
A2, A3, A4 = "A2", "A3", "A4"
BASELINE = A1
ADD_FAMILIES = (A2, A3, A4)

SERVED = "SERVED"
NOT_SERVED = "NOT_SERVED"
UNKNOWN = "UNKNOWN"
CELL_VALUES = (SERVED, NOT_SERVED, UNKNOWN)

NO_ADEQUATELY_SOURCED_NEEDS = "NO_ADEQUATELY_SOURCED_NEEDS"
RESOLVED = "RESOLVED"
TAXONOMY_INSUFFICIENT = "TAXONOMY_INSUFFICIENT"
INCONCLUSIVE = "INCONCLUSIVE"
STATUSES = (NO_ADEQUATELY_SOURCED_NEEDS, RESOLVED, TAXONOMY_INSUFFICIENT, INCONCLUSIVE)

# Summary facts over the minimal covering set. The minimal set is authoritative and these are
# summaries. Only STRUCTURAL, family-symmetric facts are reported, since naming selected families in the
# facts weakened objectivity. Per-family necessity is the unavoidable_families intersection, and per-
# family avoidability is available symmetrically through the minimal set itself.
FACT_KEYS = (
    "empty_addition_covers",        # some minimal cover is the empty addition (current Platform suffices)
    "every_cover_is_multi_family",  # every minimal cover has two or more addable families
)


def _subsets_of_size(items, size):
    if size == 0:
        yield ()
        return
    for i in range(len(items)):
        for rest in _subsets_of_size(items[i + 1:], size - 1):
            yield (items[i],) + rest


def _all_configs():
    """All eight configurations, the subsets of the addable families {A2, A3, A4}, empty included."""
    configs = []
    for r in range(len(ADD_FAMILIES) + 1):
        for combo in _subsets_of_size(ADD_FAMILIES, r):
            configs.append(frozenset(combo))
    return configs


ALL_CONFIGS = _all_configs()


def _closure_up(seeds):
    return set(c for c in ALL_CONFIGS if any(seed <= c for seed in seeds))


class Branch(object):
    """One requirement interpretation, an EXPLICIT classification of all eight configurations.

    Built from served and excluded seeds plus an explicit statement about the rest. served seeds serve
    (upward-closed off exclusions); excluded seeds are forbidden combinations (upward-closed to
    NOT_SERVED); `unknown` names configurations that are genuinely undetermined. Pass unknown="rest" to
    declare that every configuration not fixed by the seeds is UNKNOWN. Every one of the eight cells must
    end up classified, or construction fails.
    """

    def __init__(self, served=(), excluded=(), unknown=(), rest=None):
        served = set(frozenset(c) for c in served)
        excluded = set(frozenset(c) for c in excluded)
        explicit_unknown = set(frozenset(c) for c in unknown)
        for c in served | excluded | explicit_unknown:
            if not c <= set(ADD_FAMILIES):
                raise ValueError("a configuration names a family that is not addable (A1 is the baseline)")

        forbidden = _closure_up(excluded)                # NOT_SERVED, upward closure of forbidden combos
        served_closed = _closure_up(served)              # forbidden cells are set NOT_SERVED below

        # A served SEED that is itself a forbidden combination is the real contradiction.
        if any(s in forbidden for s in served):
            raise ValueError("a served configuration is itself a forbidden combination")

        classification = {}
        for c in served_closed:
            classification[c] = SERVED
        for c in forbidden:
            classification[c] = NOT_SERVED
        for c in explicit_unknown:
            if c in served_closed:
                raise ValueError("an unknown configuration is already served by upward closure")
            if c in forbidden:
                raise ValueError("an unknown configuration is already forbidden by exclusion")
            classification[c] = UNKNOWN

        remaining = [c for c in ALL_CONFIGS if c not in classification]
        if remaining:
            if rest == NOT_SERVED:
                for c in remaining:
                    classification[c] = NOT_SERVED
            elif rest == UNKNOWN:
                for c in remaining:
                    classification[c] = UNKNOWN
            else:
                raise ValueError(
                    "every configuration must be explicitly classified; unclassified: %s. Pass "
                    "rest='NOT_SERVED' or rest='UNKNOWN' to declare the remainder, never a silent default"
                    % sorted(sorted(m) for m in remaining))

        # INSUFFICIENT cells are those classified NOT_SERVED that are not forbidden combinations. A
        # served configuration's upward closure must never reach an insufficient cell, or the matrix is
        # inconsistent: it would both serve and not-serve the same deployed configuration. The right way
        # to say "adding this family breaks it" is an exclusion, which is upward-closed.
        insufficient = set(c for c, v in classification.items() if v == NOT_SERVED) - forbidden
        if served_closed & insufficient:
            raise ValueError("a NOT_SERVED configuration is a superset of a served one but is not an "
                             "exclusion; record it as an exclusion or reclassify")

        self.classification = classification
        self.served = frozenset(served)
        self.excluded = frozenset(excluded)
        self.forbidden = frozenset(forbidden)
        self.insufficient = frozenset(insufficient)
        self.unknown = frozenset(c for c, v in classification.items() if v == UNKNOWN)

    def status(self, config):
        return self.classification[frozenset(config)]


def need_establishes_demand(discovery_mode, research_conflict, ecosystem_role, commitment, confidence,
                            specific_and_attributable, corroborated_outside_conflict):
    """Whether one entry, on its own, may enter the working set that moves the configuration result.

    Two separate relationship axes, per the owner amendment. research_conflict is a direct tie to this
    research, its author, funder or sponsor, and it REQUIRES outside corroboration. ecosystem_role is the
    party's role in the wider Dash ecosystem, which is recorded and NEVER disqualifying, so an ecosystem
    participant is not discounted. Discovery mode (search or outreach) is not a disqualifier either.
    """
    if discovery_mode not in ("search", "outreach"):
        raise ValueError("discovery_mode must be search or outreach")
    if not isinstance(research_conflict, bool):
        raise ValueError("research_conflict must be a bool")
    if commitment not in ("building", "requesting", "opinion"):
        raise ValueError("bad commitment")
    if confidence not in ("HIGH", "MEDIUM", "LOW"):
        raise ValueError("bad confidence")
    # ecosystem_role is descriptive and unvalidated beyond being recorded.
    if commitment == "opinion":
        return False
    if confidence == "LOW":
        return False
    if not specific_and_attributable:
        return False
    if research_conflict and not corroborated_outside_conflict:
        return False
    return True


class Need(object):
    """A sourced need. adequately_sourced is COMPUTED from the evidence attributes via
    need_establishes_demand, never a free caller flag."""

    def __init__(self, discovery_mode, research_conflict, ecosystem_role, commitment, confidence,
                 specific_and_attributable, corroborated_outside_conflict, branches, label=""):
        if not branches:
            raise ValueError("a need must carry at least one branch")
        self.discovery_mode = discovery_mode
        self.research_conflict = research_conflict
        self.ecosystem_role = ecosystem_role
        self.commitment = commitment
        self.confidence = confidence
        self.specific_and_attributable = specific_and_attributable
        self.corroborated_outside_conflict = corroborated_outside_conflict
        self.branches = list(branches)
        self.label = label

    @property
    def adequately_sourced(self):
        return need_establishes_demand(
            self.discovery_mode, self.research_conflict, self.ecosystem_role, self.commitment,
            self.confidence, self.specific_and_attributable, self.corroborated_outside_conflict)


class CoverageRecord(object):
    """A structured coverage record. decide REQUIRES one, so there is no default that could pass
    unchecked. adequate() computes the boolean from the recorded floors and the outreach counts, so the
    coverage decision is derived, not an opaque flag. The individual floor booleans remain human inputs,
    which is the irreducible judgment the method discloses."""

    def __init__(self, gov_code_floor_met, community_floor_met, developer_channel_searched,
                 community_archive_complete, selection_procedures_completed, outreach_completed,
                 selected, substantive, declined,
                 all_strings_applied, reference_following_done, vocabulary_expansion_done):
        self.gov_code_floor_met = gov_code_floor_met
        self.community_floor_met = community_floor_met
        # The developer channel is covered EITHER by a direct search OR by a complete archive, matching
        # the manifest, which offers both. The code no longer always demands the archive.
        self.developer_channel_searched = developer_channel_searched
        self.community_archive_complete = community_archive_complete
        self.selection_procedures_completed = selection_procedures_completed
        # Every selected party approached and given the required follow-up. Response counts do not
        # establish this, so it is a separate recorded fact.
        self.outreach_completed = outreach_completed
        self.selected = selected
        self.substantive = substantive
        self.declined = declined
        self.all_strings_applied = all_strings_applied
        self.reference_following_done = reference_following_done
        self.vocabulary_expansion_done = vocabulary_expansion_done

    def adequate(self):
        developer_channel_ok = self.developer_channel_searched or self.community_archive_complete
        community_ok = self.community_floor_met and developer_channel_ok
        outreach_ok = outreach_coverage_ok(
            self.selected, self.substantive, self.declined,
            self.gov_code_floor_met, community_ok, self.selection_procedures_completed)
        return bool(self.gov_code_floor_met and community_ok and self.outreach_completed
                    and self.all_strings_applied and self.reference_following_done
                    and self.vocabulary_expansion_done and outreach_ok)


def outreach_coverage_ok(selected, substantive, declined,
                         gov_code_floor_met, community_floor_met,
                         selection_procedures_completed):
    if selected < 0 or substantive < 0 or declined < 0 or (substantive + declined) > selected:
        raise ValueError("impossible outreach counts")
    contacted = substantive + declined
    if selected == 0:
        return bool(gov_code_floor_met and community_floor_met and selection_procedures_completed)
    if selected <= 4:
        return contacted == selected
    return (contacted * 100) >= (60 * selected)


class Result(object):
    def __init__(self, status, reason="", minimal_configs=None, responsible=None,
                 competing_signatures=None):
        self.status = status
        self.reason = reason
        self.minimal_configs = minimal_configs or []
        self.responsible = responsible or []
        self.competing_signatures = competing_signatures or []

    @property
    def unavoidable_families(self):
        if not self.minimal_configs:
            return frozenset()
        inter = set(self.minimal_configs[0])
        for c in self.minimal_configs[1:]:
            inter &= set(c)
        return frozenset(inter)

    @property
    def facts(self):
        if self.status != RESOLVED:
            return {}
        m = self.minimal_configs
        return {
            "empty_addition_covers": any(len(c) == 0 for c in m),
            "every_cover_is_multi_family": all(len(c) >= 2 for c in m),
        }

    def __repr__(self):
        return "Result(%s, %r, configs=%s)" % (
            self.status, self.reason, sorted(sorted(c) for c in self.minimal_configs))


def _minimal_elements(configs):
    configs = list(configs)
    return [c for c in configs if not any(o < c for o in configs)]


def _serving_possibilities(need):
    """The distinct serving sets a need can take, across branches and every resolution of its UNKNOWN
    cells. A resolution adds a subset of the unknown cells to the served seeds; the serving set is the
    upward closure of the served seeds and the chosen unknowns, minus the closure of the excluded seeds,
    so a resolved unknown carries its supersets and no forbidden combination ever serves."""
    poss = set()
    for branch in need.branches:
        u = list(branch.unknown)
        for mask in range(1 << len(u)):
            chosen = set(u[i] for i in range(len(u)) if (mask >> i) & 1)
            closed = _closure_up(set(branch.served) | chosen)
            # A resolution is INVALID if resolving an unknown to served would, by upward closure, force
            # a fixed NOT_SERVED (non-exclusion) cell to served. Every resolution must stay consistent
            # with the complete eight-cell matrix, so such resolutions are dropped.
            if closed & branch.insufficient:
                continue
            serving = closed - branch.forbidden
            poss.add(frozenset(serving))
    return poss


def _signatures(per_need):
    sigs = set()

    def rec(i, covering):
        if i == len(per_need):
            sigs.add(frozenset(_minimal_elements(covering)))
            return
        for serving in per_need[i]:
            nxt = serving if covering is None else (covering & serving)
            rec(i + 1, nxt)

    if per_need:
        rec(0, None)
    return sigs


def decide(needs, coverage):
    """Return exactly one Result. `coverage` is a REQUIRED CoverageRecord."""
    if not isinstance(coverage, CoverageRecord):
        raise TypeError("coverage must be a CoverageRecord")

    if not coverage.adequate():
        return Result(INCONCLUSIVE, "coverage below the manifest minimum")

    working = [n for n in needs if n.adequately_sourced]
    if not working:
        return Result(NO_ADEQUATELY_SOURCED_NEEDS,
                      "coverage met and no need reached the adequately-sourced threshold")

    per_need = [list(_serving_possibilities(n)) for n in working]
    sigs = _signatures(per_need)

    if len(sigs) > 1:
        responsible = _responsible_needs(per_need, working, sigs)
        who = ", ".join(responsible) if responsible else "an unresolved configuration"
        competing = sorted([sorted(sorted(c) for c in sig) for sig in sigs])
        return Result(INCONCLUSIVE,
                      "an unresolved configuration or conflicting branch changes the minimal set; "
                      "responsible needs: " + who,
                      responsible=responsible, competing_signatures=competing)

    minimal = _minimal_elements(next(iter(sigs)))
    if not minimal:
        return Result(TAXONOMY_INSUFFICIENT, "no configuration serves every adequately-sourced need")
    return Result(RESOLVED, "", minimal)


def _responsible_needs(per_need, working, sigs):
    """Only the needs whose variation actually changes the signature set."""
    responsible = []
    for i, poss in enumerate(per_need):
        if len(poss) <= 1:
            continue
        for p in poss:
            pinned = [poss_j if j != i else [p] for j, poss_j in enumerate(per_need)]
            if len(_signatures(pinned)) < len(sigs):
                responsible.append(working[i].label or "unlabeled need")
                break
    return responsible
