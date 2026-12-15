# The scored unit for Direction Decision 0, options note (DECIDED)

STATUS, 2026-12-14. The core team's smart-contract plan for Dash Platform, DashVM in
dashpay/platform#4626, selects general programmability and an engine for it, upstream Wasmtime with the
Cranelift compiler, with the exact pinned release still open. This repository now serves as independent
evidence for that plan (decision D-38), which also shelved Direction Decision 0, and
`docs/DASHVM_CROSSWALK.md` maps its findings onto the plan. This document is kept as the record of the
earlier study, and any engine direction or next step it recommends is SUPERSEDED by the plan.

**DECIDED 2026-09-01. The owner adopted OPTION 3 with amendments.** Implemented by method version 7
and manifest version 3, and recorded as D-30, D-31 and D-32 in the decision register.

Two amendments changed what was proposed here. The "lowest describable mechanism" burden rule in
qualification 2 below was REJECTED, because any finite application can be described as a bespoke
native operation, so the rule would have assigned almost every need to A2 and preselected native
implementation. It is replaced by the requirement-vector classification with SERVED, NOT SERVED and
UNKNOWN kept distinct, and with neither direction presumed true. The old rule is recorded in the
method as rejected so it is not reintroduced. Qualification 4 was also tightened, since an unmet need
opens follow-on work only when it passes an evidence threshold, and a transition-only need opens DD2
only once DD1 has identified a technically credible target.

The rest of this note stands as the record of how the decision was reached. Its quotation of the
research charter reflects the charter's wording at that time. The charter was reworded on
2026-09-09 to drop the ranking vocabulary, and this note is left as written because it records a
decision as it was made.

Dated 2026-08-31. Written after the independent review of method version 6 returned BLOCK. Decides ONE
thing, which is what object Direction Decision 0 scores. No method revision follows until that is
approved.

## Why this question is open

The review found four blockers and majors that are one defect. A package as version 6 defines it fixes a
capability CLASS and a set of authority LABELS. The criteria score DESIGNS. Security surface, upgrade
burden, operating burden and reversibility are determined by an engine, a state model, an audit path, a
tooling story and an operating model, none of which a capability label contains. Two general-purpose
designs with identical authority tuples can differ by a wide margin on every one of those properties.

The generator's collapse step is the same defect in its clearest form. It avoided substituting one
authority value for another, which is correct, by letting a collapsed position carry its whole value
set. That leaves an object with no single trust, burden or reversibility value at all.

So the method has been trying to answer two questions with one scored object. What capability does
sourced demand require, and which concrete design should serve it. The options below differ in whether
those stay joined.

## Option 1. Continue scoring capability-and-authority tuples

**The question it answers.** Which abstract capability and authority configuration should Dash target.

**The evidence it requires.** A needs corpus, plus a defensible score for each tuple on trust, security
surface, three burden criteria and reversibility. That second half is the problem, because the evidence
that would ground those scores is a property of designs and no design is named.

**What it can legitimately conclude.** Very little. C1 coverage of sourced needs is a property of the
needs and survives. C5 developer autonomy follows from the authority values and survives. C2, C3, C4b,
C4c, C6 and C7 cannot be derived from the scored object, and C3 alone carries 20 to 30 percent of the
weight depending on scenario. A conclusion resting on them is a conclusion resting on evaluator
judgment exercised after the corpus is known, which is the failure mode the two-freeze sequence exists
to prevent.

**Weights and criteria.** Retained as written. The review's blocker B3 is not repairable by better
rubrics, because thresholds cannot extract information the unit does not carry. Repairing it means
specifying the designs, which is option 2.

**Verdict.** Not viable. The review's finding is structural rather than a rubric problem.

## Option 2. Replace tuples with concrete reference designs inside Direction Decision 0

**The question it answers.** Which concrete design should Dash pursue.

**The evidence it requires.** A full specification per design, covering the execution model, state
model, metering, authority lifecycle, audit path, upgrade process, emergency controls, operating model
and interaction with native Platform state. Every design must be specified to COMPARABLE depth, since a
criterion scored from a thick specification and a thin one measures the specifications rather than the
designs.

**What it can legitimately conclude.** A design ranking, but only if comparable depth is actually
achieved and only after demand is known.

**Weights and criteria.** All nine become scoreable, because the unit now determines them. The weights
would apply roughly as proposed.

**Verdict.** Right unit, wrong decision to put it in, for two reasons.

It inverts the project's order. It answers the engine question before establishing whether general
programmability is wanted at all, which is the question this decision exists to ask.

It hands the result to whichever design has been researched most. Comparable depth is not currently
available. CosmWasm carries five execution-produced spikes covering the storage trait, the host backend
with gas and iterators, a compiled contract through the virtual machine down to a proof, the querier and
write halves, and an EVM interpreter as a guest. MoveVM has a superseded specification and no spike. The
research charter's operative line already names this asymmetry, which is that CosmWasm leads on evidence
volume and may lose. Scoring designs now would convert that asymmetry into the answer.

It also spends the specification work before knowing whether any of it is needed. If the corpus shows no
sourced need requiring new consensus computation, several full reference designs were written to
discover that.

## Option 3. Split demand and capability determination from concrete technical comparison

**The question it answers.** Two questions, in order, each with its own unit.

Direction Decision 0 asks what capability sourced demand actually requires. Its unit is a SOURCED NEED
together with its minimum capability requirement and its authority constraints. A later technical
comparison asks which concrete design should serve the capability that Direction Decision 0 establishes.
Its unit is a REFERENCE DESIGN specified deeply enough to determine the technical criteria.

**The evidence it requires.** For Direction Decision 0, only the corpus the discovery manifest already
specifies. The per-entry fields the manifest collects, meaning workload shape, fan-out, long-lived
obligations, asynchronous operations, native state accessed, authority required, how often genuinely new
behavior is needed, who must create, invoke, modify or stop an instance, and how quickly behavior must
change, are exactly the facts needed to determine a capability floor and an authority constraint. No
design specification is required, and none is written until the evidence warrants it.

**What it can legitimately conclude.** One of five findings about the capability floor.

1. No adequately sourced need requires new consensus computation.
2. Sourced needs exist and a finite native capability can cover them.
3. At least one sourced need requires constrained programmability.
4. At least one sourced need requires general programmability.
5. The evidence cannot yet distinguish the required capability floor.

PURSUE at this stage means pursue concrete design research. It does not mean adopt an execution layer,
and the finding must say so in those words wherever it is reported.

**Weights and criteria.** This is the consequence worth stating plainly, because it is larger than it
first appears. Sorting the nine criteria by what determines them gives:

| Criterion | Determined by | Where it belongs |
| --- | --- | --- |
| C1 Coverage of sourced needs | The corpus | Direction Decision 0 |
| C5 Developer autonomy | The authority values a need requires | Direction Decision 0, as a REQUIREMENT |
| C2 Trust | The design | Technical comparison |
| C3 Security surface | The design | Technical comparison |
| C4a Governance burden | Authority choice and design together | Split, constraint here, magnitude later |
| C4b Upgrade and maintenance burden | The design | Technical comparison |
| C4c Operating burden | The design | Technical comparison |
| C6 Reversibility | The design | Technical comparison |
| C7 Time to first useful capability | The design | Technical comparison |

Only C1 survives as a scored criterion at Direction Decision 0, and C5 converts from a score into a
requirement a need either does or does not impose. A single-criterion decision is not a weighted score.
So Direction Decision 0 becomes a CLASSIFICATION procedure over the corpus rather than a multi-criteria
scoring exercise, and the weights, the five sensitivity scenarios, the score formula, the tie rule and
the corner test all move to the technical comparison where the criteria they weigh can actually be
determined.

That removes most of the machinery the review attacked. Blockers B1, B3 and B4, and majors M1, M2, M6
and M12, are dissolved rather than patched, because the objects they concern no longer exist here.

**Binding requirements B1 through B7.** A requirement proven impossible for an entire capability family
eliminates that family at Direction Decision 0. Every other requirement is carried forward as a
requirement on concrete designs. An UNKNOWN never eliminates a capability family, since no concrete
design has been specified yet and absence of a specification is not evidence of impossibility. This
resolves the review's major M3 at this stage by moving most veto adjudication to where designs exist.

**Verdict.** Recommended, with four qualifications below.

## Comparison

| | Option 1, tuples | Option 2, designs now | Option 3, split |
| --- | --- | --- | --- |
| Answers the prior question first | Yes | No | Yes |
| Unit determines its own criteria | No | Yes | Yes |
| Evidence available today | Partly | No | Yes |
| Survives the review's blockers | No | Yes | Yes |
| Evidence asymmetry decides the result | Partly | Yes | No |
| Specification work before demand is known | None | Several full designs | None |
| Manifest work retained | Yes | Partly | Yes, and made more central |

## Recommendation

Adopt option 3. It is the only one that answers the prior question with evidence that exists, and it is
the only one that structurally prevents the best-researched candidate from settling a question that
precedes it.

Four qualifications, each needing a decision or a rule before the revision is written.

**1. The capability space is probably a PARTIAL order, not a line.** The whole output of Direction
Decision 0 under option 3 is a statement about a minimum capability floor, so "least capable family"
must be rigorously defined. A1 to A4 is not obviously a total order. A finite native catalog can include
an operation that a constrained policy engine cannot express, so A2 is not strictly below A3 on every
axis. If the order is partial, the honest output is a FRONTIER, meaning a set of minimal families no one
of which is below another, and the method must say so rather than forcing a line. The review's blocker
B5 already found that "lower-capability" is used and never defined, and under option 3 that term carries
the entire result.

**2. The need-to-floor inference is where this option can be gamed, so it needs a burden rule.** The
corpus is architecture-free by design, so assigning a need its minimum capability family is an inference
step, and it is exactly the step where a preferred answer could enter. The protective rule is that a
need is assigned the LOWEST family for which a concrete serving mechanism can be DESCRIBED, and the
burden of proof falls on any claim of a HIGHER floor, never on the lower one. Claiming that a need
requires general programmability then requires showing why each lower family cannot serve it. This makes
the method conservative about demand, which is the correct direction for a decision that could otherwise
inflate the case for building something.

**3. The name DD1 is already taken.** The current method assigns DD1 to the MIGRATION decision, meaning
whether a target is reached directly or through a gated phase. The technical comparison is a third
decision, not that one. Numbering needs settling now so the record does not collide later. Suggested,
DD0 demand and capability floor, DD1 concrete design comparison, DD2 migration path, with the method's
existing DD1 references updated.

**4. The transition finding needs a route that survives a negative outcome.** The review's major M13
found that a transition-only need is said to bring the migration decision forward, while that decision
runs only on PURSUE or DEFER. Under option 3 the same trap exists between the stages, so the rule must
be that a recorded unmet need opens the later stage on its own terms regardless of the Direction
Decision 0 outcome.

## What the owner is deciding

1. The scored unit, meaning option 1, 2 or 3.
2. If option 3, whether the capability space is treated as a partial order with a frontier output.
3. If option 3, whether the lowest-describable-mechanism burden rule is adopted as stated.
4. The decision numbering.
5. Confirmation that the weights, scenarios, score formula, tie rule and corner test move to the
   technical comparison rather than being deleted.

Nothing is revised until these are settled.
