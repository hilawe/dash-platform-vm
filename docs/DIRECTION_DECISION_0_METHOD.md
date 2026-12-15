# Direction Decision 0, method, version 10 (DRAFT, SHELVED)

STATUS, 2026-12-14. The core team's smart-contract plan for Dash Platform, DashVM in
dashpay/platform#4626, selects general programmability and an engine for it, upstream Wasmtime with the
Cranelift compiler, with the exact pinned release still open. This repository now serves as independent
evidence for that plan (decision D-38), which also shelved Direction Decision 0, and
`docs/DASHVM_CROSSWALK.md` maps its findings onto the plan. This document is kept as the record of the
earlier study, and any engine direction or next step it recommends is SUPERSEDED by the plan.

Dated 2026-09-01. Version 10 folds a four-review round on version 9 and the owner decisions that
followed. Method only. No conclusion, no corpus.

STATUS: DRAFT, and SHELVED on 2026-12-14 by decision D-38, because dashpay/platform#4626 now answers the
question this method was built to decide. It stays as written, unapproved, and applies again only if
D-38 reverses. Not approved. No discovery begins until the owner approves this document, the discovery
manifest (`docs/DIRECTION_DECISION_0_MANIFEST.md`), the executable procedure in `tools/dd0/`, AND the
Freeze One materials are complete (see "Freeze One materials, which are not yet complete"). These freeze
together as FREEZE ONE.

## The method and its code are CO-NORMATIVE

The finding procedure is specified as this prose and as `tools/dd0/decision.py` with its tests and
mutation check. Neither overrides the other; a disagreement blocks a finding. This version was written
FROM the executable model.

## The three decisions

DD0 determines what capability sourced demand REQUIRES. DD1 compares concrete reference designs. DD2
decides migration. **A DD0 RESULT NEVER NAMES AN ENGINE and never recommends adoption.** Where a result
warrants further work, that work is CONCRETE DESIGN RESEARCH at DD1.

## The capability families, with A1 as the permanent baseline

| | Family | Meaning |
| --- | --- | --- |
| **A1** | The current Platform | The PERMANENT BASELINE, always present, never combined into a configuration, never eliminated |
| **A2** | A finite catalog of native operations | New operations, only ones shipped in a release |
| **A3** | A constrained language or policy engine | Bounded by construction, not necessarily domain-specific |
| **A4** | A general-purpose virtual machine | Turing-complete under a resource meter |

CORRECTED in version 10. A review found A1 was overloaded as both a family and the baseline, which
produced a nonsensical `{A1, A2}` composite and left the empty configuration and `{A1}` both meaning
"current platform." A1 is now the BASELINE. The ADDABLE families are A2, A3 and A4, and there is no
order among them.

Proven execution is NOT a family. It is a cross-cutting realization recorded in a serving mechanism and
compared at DD1.

## The unit: a need with an explicit per-configuration classification

A CONFIGURATION is what is deployed ON TOP of the baseline, a subset of {A2, A3, A4}. There are EIGHT
configurations, including the EMPTY addition, which means the current Platform suffices.

For each need, EVERY one of the eight configurations is explicitly classified SERVED, NOT_SERVED or
UNKNOWN. There is NO implicit default: an unclassified configuration is invalid input, never a silent
NOT_SERVED. In the executable form the author supplies served and excluded seeds and an explicit
statement about the remainder, and construction fails if any cell is left unclassified.

- **SERVED** requires ONE described mechanism showing how that exact configuration meets every mandatory
  property. SERVED is UPWARD-CLOSED: a superset of a served configuration serves too, unless it contains
  a forbidden combination.
- **NOT_SERVED** requires a recorded conflict. A forbidden combination (an EXCLUSION) is upward-closed:
  every configuration containing it is NOT_SERVED, so deploying a forbidden combination never serves
  even if a subset would. A configuration that simply lacks the capability a need requires is also
  NOT_SERVED, recorded explicitly.
- **UNKNOWN** is undetermined. An UNKNOWN configuration that upward closure already forces to SERVED
  is a contradiction and is rejected.

The requirement vector (consensus execution, authority on D2 through D6, behavior-change frequency,
deployment timing, configurability, composability, state access, asynchronous behavior, exclusion
properties, and other mandatory workload properties) is what a classification is justified against, and
it is recorded architecture-free.

### The acceptance grain

A described mechanism must name the specific operations, programs or catalog entries it introduces, show
property by property how each mandatory requirement is met, and be checkable by a second reader. A
description that would justify any need is a restatement of the family and does not establish SERVED.
Whether a described mechanism is REAL is a human judgment the procedure cannot check, which is why
decisive classifications require a second reader (see the stopping rule).

### Binding requirements B1 through B7

Defined in `docs/REQUIREMENTS_REGISTER.md`, which FREEZES WITH THIS METHOD as part of the Freeze One
triad, so a family cannot be eliminated by a proof the frozen record does not carry. A binding
requirement eliminates an ADDABLE family only when proven impossible for the whole family at the stated
proof standard. A1, the baseline, is never eliminated.

## The primary result and the summary facts

**The PRIMARY result is the set of MINIMAL COVERING CONFIGURATIONS.** A configuration COVERS the corpus
when it is SERVED for every adequately-sourced need. A covering configuration is MINIMAL when no proper
subset covers, under set inclusion, with no family order. UNAVOIDABLE families are the intersection of
the minimal covers.

A RESOLVED result reports the minimal set and the UNAVOIDABLE families (its intersection, which gives
per-family necessity SYMMETRICALLY across A2, A3 and A4) as authoritative, plus two STRUCTURAL summary
facts with no capability ladder and no selected-family naming:

- **empty_addition_covers**, some minimal cover is the empty addition (the current Platform suffices).
- **every_cover_is_multi_family**, every minimal cover has two or more addable families.

Family-specific summaries were removed, since naming selected families weakened the objective framing; a
reader who wants per-family facts reads the authoritative minimal set and the unavoidable intersection.

## The status, and the procedure

A result carries exactly one order-free STATUS. The executable form is co-normative with this text.

| Status | Holds when |
| --- | --- |
| **NO_ADEQUATELY_SOURCED_NEEDS** | No need reaches the adequately-sourced threshold |
| **RESOLVED** | Coverage adequate, every unknown and branch agrees on the minimal set, and some configuration covers |
| **TAXONOMY_INSUFFICIENT** | Coverage adequate and no configuration serves every need |
| **INCONCLUSIVE** | Coverage below the manifest minimum, or an unresolved configuration or branch changes the minimal set |

The procedure: require a structured coverage record (below); if coverage is inadequate the status is
INCONCLUSIVE; restrict to adequately-sourced needs, and if none the status is
NO_ADEQUATELY_SOURCED_NEEDS; enumerate every resolution of the UNKNOWN configurations and every branch,
computing the minimal covering set for each; if two resolutions give different minimal sets the status
is INCONCLUSIVE, the result NAMES ONLY the needs whose variation actually causes the disagreement, and
it PRESERVES the competing signatures; otherwise if the single minimal set is empty the status is
TAXONOMY_INSUFFICIENT, and if non-empty it is RESOLVED with the facts computed from it.

## Coverage is a structured record, never a bare flag

Coverage is a REQUIRED structured record, not a default and not an opaque boolean. It carries the
governance-and-code floor, the community floor, whether the developer channel was SEARCHED DIRECTLY,
whether a complete community archive was obtained, whether the selection procedures completed, whether
OUTREACH WAS COMPLETED (every selected party approached and given the required follow-up, which response
counts alone do not establish), the outreach counts (selected, substantive, declined), and whether all
strings, reference following and vocabulary expansion were done. The developer channel is covered by a
direct search OR a complete archive, matching the manifest. Adequacy is COMPUTED from these fields. The
individual floor booleans remain human inputs, which is the irreducible judgment the method discloses.

## Demand: two separate relationship attributes

Whether one entry may alone move the result is computed, not asserted, from its evidence. The
relationship is recorded on TWO separate axes, per the owner amendment.

- **Research conflict**, a direct tie to this research, its author, funder or sponsor. A need with a
  research conflict REQUIRES corroboration outside that relationship before it may alone change the
  result.
- **Ecosystem role**, the party's role in the wider Dash ecosystem. This is RECORDED and NEVER
  disqualifying, so the Dash developers and organizations most likely to have real needs are not
  discounted.

An entry may alone establish demand when its commitment is BUILDING or REQUESTING, it is SPECIFIC and
ATTRIBUTABLE, its confidence is MEDIUM or HIGH, and any research conflict is corroborated outside the
relationship. A BUILDING claim needs real evidence such as code, funding, a running deployment or an
on-record commitment. An OPINION never qualifies. Discovery mode, search or outreach, is not a
disqualifier, so outreach can discover demand. Because the working set is gated on individual
establishment, sub-threshold entries cannot jointly move the result, which closes capture by splitting.

## Unmet needs, reversal, and DD1 boundary

Every unserved need and every need set aside is recorded with its attributes and a reversal condition.
A need automatically opens a scoped DD1 investigation only when it meets the establish-demand test. A
transition-only need opens DD2 only once DD1 finds a technically credible target. The version 6 scoring
machinery moves to DD1 as unapproved source material, predeclared again before comparative evidence.

## Freeze One materials, which are not yet complete

FREEZE ONE cannot complete until ALL of the following are committed, which the manifest's own gate
requires and which are still outstanding:

1. Every manifest source identifier RESOLVED to RECORDED, with container rows enumerated and validated
   against an independent count.
2. The non-GitHub per-source query procedures written.
3. The cutoff date set.
4. `docs/REQUIREMENTS_REGISTER.md` frozen alongside this method, since B1 through B7 can eliminate a
   family.

## The stopping rule

Run one final two-family review of version 10 and the complete Freeze One payload. FREEZE when no
unresolved finding can change corpus membership, a configuration classification, demand eligibility,
coverage adequacy, or the resulting minimal set or status. Document the remaining human judgment as a
limitation, and require a SECOND READER for decisive corpus entries and serving mechanisms. Do not
demand zero minor findings.
