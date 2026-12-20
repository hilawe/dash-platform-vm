# An execution layer for Dash Platform

Dash Platform can store, index, prove, and authorize state, and it can settle value, but its rules for
changing state are built in. It cannot run a program a developer supplies, one that takes inputs, does
arithmetic or logic, and writes the result back in a way every participant is guaranteed to agree on.
This repository asks one question, what would it take to add that ability without giving up what makes
the platform distinctive, and works the answer out as a design backed by running code.

This is exploratory research by [@hilawe](https://github.com/hilawe). It is not a Dash roadmap item, not
a Dash Improvement Proposal, and not an official position of the Dash project. Nothing here is built
into a shipping product.

## Where this stands now

PAUSED 2026-12-19, decision D-40. No further work is planned here. DashVM's limits and instruction
weights are still provisional and may change, so the measurements below are a dated snapshot against
the September 2026 starting values, and no rerun is scheduled. Everything stays available under the
Apache-2.0 license. The directory `metering-prototype/revm-size` holds what a rerun needs, with the
admission limits in `host/src/main.rs` and the run-time limits and weights in `host/src/bin/runtime.rs`.

In September 2026 the Dash core team published its smart-contract plan for Platform, DashVM, in
[dashpay/platform#4626](https://github.com/dashpay/platform/issues/4626). The plan calls for Rust
contracts compiled to WebAssembly and run on a pinned upstream release of Wasmtime with the Cranelift
compiler, and the exact release and configuration remain open. The official roadmap lists smart
contracts under Platform 6.0. With that direction set, this repository now provides independent evidence
for DashVM (decision D-38).

Start with the [DashVM evidence crosswalk](docs/DASHVM_CROSSWALK.md), which maps twelve findings to the
plan, identifies two gaps and proposes three priority tests. The direction study is shelved, and the
engine comparison below records the earlier work. Decision D-39 proposes that an Ethereum Virtual
Machine interpreter could later run as an ordinary DashVM contract. A full interpreter fits DashVM's
provisional size limits. Measured against the provisional run-time limits on synthetic workloads, one
call projects to about 427,000 gas of plain EVM arithmetic in the faster of two builds, and the heaviest
cryptographic precompiles exceed a call on their own. The rest of the proposal is reasoned from a guest
demonstration that ran on CosmWasm and not on DashVM.

## The control package

Four short documents govern the earlier engine study and remain its record. Read these before the older
material, because they say what that study settled and what it left open.

- **[docs/RESEARCH_CHARTER.md](docs/RESEARCH_CHARTER.md)** records the four original arms, including the
  no-general-VM baseline, and a later control arm for proven execution. Only CosmWasm was examined in
  depth, which is not a ranking.
- **[docs/REQUIREMENTS_REGISTER.md](docs/REQUIREMENTS_REGISTER.md)** separates binding platform
  properties from owner policy choices, workload guesses, and preferences.
- **[docs/GATE_SPECIFICATION.md](docs/GATE_SPECIFICATION.md)** gives each gate a candidate-neutral
  question with pass, fail, inconclusive, evidence, and reversal declared in advance. The study
  recorded two gates as failing and three as inconclusive, with none passing. Applied to the build-time
  compiler choice that fails G5, the written G1 fail rule gives three failures and two inconclusive
  results.
- **[docs/DECISION_REGISTER.md](docs/DECISION_REGISTER.md)** tracks each decision's state, and lists
  what has been superseded and by what.

## Start here

- **[docs/DASHVM_CROSSWALK.md](docs/DASHVM_CROSSWALK.md)** maps this repository's findings onto the
  DashVM plan, with an evidence grade and a relationship to the plan for each.
- **[docs/PLAIN_EXPLAINER.md](docs/PLAIN_EXPLAINER.md)** is the plain-language walkthrough. It assumes
  no blockchain engineering background and covers the whole arc, the gap, the method, the hard problem,
  and the recommendation.
- **[docs/COMMUNITY_BRIEF.md](docs/COMMUNITY_BRIEF.md)** is the short version for a reader who already
  knows the ecosystem.
- **[SUMMARY.md](SUMMARY.md)** is the research summary with the findings and recommendations.
- **[docs/DIRECTION_DECISION_0_METHOD.md](docs/DIRECTION_DECISION_0_METHOD.md)** is the method for the
  question that comes before the engine question, which is whether general programmability is wanted at
  all. Version 10, DRAFT, and SHELVED by decision D-38, so it no longer sits on any critical path. A1 is
  the current-Platform baseline and each need is classified per capability configuration over the
  addable families A2, A3 and A4. The primary result is the set of minimal covering configurations, with
  an order-free status and literal set predicates. The finding procedure is specified twice, as prose
  and as an executable function under `tools/dd0/`, which freeze together. It decides what the RESEARCH
  recommends, not what Dash does.
- **[docs/DIRECTION_DECISION_0_MANIFEST.md](docs/DIRECTION_DECISION_0_MANIFEST.md)** is the shelved
  version 6 draft of the discovery manifest. It describes discovery and outreach, and some source
  identifiers, query procedures and the cutoff date remain open. Outreach can establish demand,
  inadequate coverage yields an inconclusive result, and adequate coverage with no qualifying needs
  yields a separate finding.
- **[docs/ENGINE_SCREEN.md](docs/ENGINE_SCREEN.md)** is the latest screen of the earlier study, re-run
  after the P1 decision changed its first filter. CosmWasm and MoveVM both clear it.
- **[docs/B7_FEASIBILITY.md](docs/B7_FEASIBILITY.md)** checks the assumption the current requirement
  split rests on. The storage substrate for writing native indexed collections exists and is
  repository-resolved. The host operation and its authority model are unproven, and that is where the
  cost sits.
- **[docs/GATE3_ZK_SCREEN.md](docs/GATE3_ZK_SCREEN.md)** screens the zero-knowledge engines and finds
  that gate 3 ranks nobody, since every candidate verifies proofs through a host primitive. The engines
  that PROVE execution answer a different question and are now a control arm rather than a candidate.
- **[docs/EXECUTION_ENGINE_VM_COMPARISON.md](docs/EXECUTION_ENGINE_VM_COMPARISON.md)** is the earlier
  head-to-head, retained for its per-engine reasoning. Its screen section is superseded.
- **[docs/EXECUTION_ENGINE_ADOPT_VS_BUILD.md](docs/EXECUTION_ENGINE_ADOPT_VS_BUILD.md)** records the
  earlier comparison of adopting an engine against building one, with its five research conditions. They
  do not govern the DashVM selection.
- **[docs/EVALUATION_DIMENSIONS.md](docs/EVALUATION_DIMENSIONS.md)** records the scoring rubric. One
  external design had already been read when it was written, as the rubric itself discloses.
- **[docs/FORK_OR_INTEGRATE.md](docs/FORK_OR_INTEGRATE.md)** asks whether an engine should be forked the
  way Tendermint became Tenderdash, or integrated through the extension points it already provides.
- **[DESIGN.md](DESIGN.md)** is the full architecture, version 12, frozen as the reviewed HISTORICAL
  record. Decision D-38 explains how the project now uses that work.

## How engines are evaluated

This section records the earlier study, whose engine question DashVM has since settled. No engine was
assumed there. Candidates are screened against Platform's own requirements rather than against a
capability the storage engine happens to have. The last screen in that study was
[docs/ENGINE_SCREEN.md](docs/ENGINE_SCREEN.md), re-run on 2026-08-30.

Four filters. Program state must be provable at a known key. The engine must offer a principled way for
the host to expose native operations, since that is how programs reach Dash tokens, identities, groups,
and the native indexed collections that carry completeness proofs. The engine must own its determinism
story rather than leaving it to the integrator. And it must coexist with existing Platform state instead
of forcing every native feature through a wrapper. That last filter is the study's own judgment rather
than a requirement, since requirement B3 in the requirements register permits wrapping.

The second and fourth filters are the discriminating ones. That is a change. An earlier screen demanded
that a candidate's own storage interface support ordered range iteration, which turned out to be a
storage-engine capability promoted to a selection criterion. Once the requirement was restated as what a
light client must VERIFY, point-provability turned out to be satisfiable by almost any authenticated
key-value store, so an engine can no longer be removed for the shape of its own storage.

CosmWasm and MoveVM both clear the screen, and the screen does not rank them. CosmWasm has
execution-produced evidence and Move has none, because nothing has been run against Move at all. That is
a difference in work done. The Ethereum Virtual Machine's storage objection fell with the same filter
change, and it is now rejected on coexistence instead, which is a weaker and more contestable objection
than the one it replaces. Recording that substitution rather than keeping the conclusion and quietly
swapping its foundation. In the CosmWasm study two gates failed and three were inconclusive, or three
and two under the written G1 fail rule, and these are not DashVM results.

## Dependency support policy

A consensus runtime cannot be patched quickly, because a fix to it is a consensus change. The policy
that follows from that is recorded in the requirements register, and an automated check covers the
recorded dependency and its required disclosures.

A candidate line must have at least two Dash upgrade cycles of remaining support, about 180 days, when
integration begins. Every gate is re-run on a new major line by default, and carrying one forward needs
a written justification, since gate evidence is tied to an exact dependency graph. A binary may hold
several runtime versions, but the active one is a function of the activated protocol version, so exactly
one executes at any height.

The CosmWasm evidence here was produced against cosmwasm-vm 1.5.11. Security support for cosmwasm-vm
1.5.11 ended on 2025-04-30, so evidence produced against it is for feasibility only and the version is
not eligible for integration. `tools/check_dependency_support.py` checks the recorded support row
against the lockfile, requires that sentence on this page while the line is below the runway, and
requires the gate summary table to mark no gate as passing. Other statements about support need a
reader. Continuous integration runs it on pushes to main, on pull requests and on manual runs, because
an expiry date passes on its own while nobody is looking.

## Evidence grades

Claims in this repository are graded, and the grade is part of the claim.

- **EXECUTION-PRODUCED** means demonstrated by running the named component at a frozen revision. The
  storage spikes ran against GroveDB, the cleanup queue ran as an in-memory model, and the compute
  benchmark used the wasmi interpreter.
- **REPOSITORY-RESOLVED** means read from checked-out source of the system in question.
- **ASSERTED** means stated from knowledge of an external system that is not checked out here and has
  not been run. Everything said about MoveVM and the other alternative engines is this grade, and the
  comparison says so rather than implying it was measured.

## The prototype

`metering-prototype/` holds the running code. It is prototype-grade and its boundary is written down
in [metering-prototype/SCOPE_AND_LIMITATIONS.md](metering-prototype/SCOPE_AND_LIMITATIONS.md), which
names four things it deliberately does not do. Read that before drawing conclusions from it.

| Crate | What it demonstrates |
| --- | --- |
| `meter-core` | The terminal-work meter, with its invariants certified under fault injection |
| `cosmwasm-host` | CosmWasm's host and contract storage traits running over GroveDB, with a cost adapter deriving gas from GroveDB's measured operation cost |
| `cosmwasm-spike` | The contract-facing storage trait through the real `cw-storage-plus` map |
| `evm-guest-contract` | A minimal Ethereum interpreter compiled to WebAssembly as a CosmWasm contract |
| `revm-size` | revm, a full Ethereum interpreter, built for WebAssembly, checked against DashVM's provisional size limits, and run under Wasmtime on synthetic workloads and a fixed selection of go-ethereum's test vectors to measure it against the provisional run-time limits |
| `compute-bench` | The compute-cost measurements |

`meter-core` is self-contained and needs nothing but a Rust toolchain.

```bash
cargo test --manifest-path metering-prototype/meter-core/Cargo.toml
```

The GroveDB-backed crates need two things. A Linux toolchain with clang, since GroveDB pulls in RocksDB,
and a GroveDB checkout as a SIBLING of this repository, because the crates depend on it through a
relative path. The revision is pinned by commit rather than by branch, since the GroveDB measurements
recorded here were taken against that exact revision.

```bash
git clone https://github.com/dashpay/grovedb.git ../grovedb
git -C ../grovedb checkout 9b98a35644cdea73cc1b21d7c122cb58ae9fafd8
cargo test --manifest-path metering-prototype/cosmwasm-host/Cargo.toml
```

Continuous integration uses this GroveDB revision, adds `--locked` to both test commands, and also runs
the Phase D scenario, so it is the reference for a working setup.

`revm-size` builds and measures inside a pinned container and needs Docker, curl, Python 3 and
shasum. Its results are in `metering-prototype/revm-size/RESULTS.md` for size and
`metering-prototype/revm-size/RUNTIME.md` for run time, and continuous integration runs the same script.

```bash
bash metering-prototype/revm-size/reproduce.sh
```

The spike binaries print their measurements and are run the same way, for example
`cargo run --manifest-path metering-prototype/cosmwasm-host/Cargo.toml --bin evm`. Sample output from
earlier runs is kept under `metering-prototype/results/`. It is not regenerated when the repository is
published, so a sample can predate later changes to the code.

## Method, and what "review-complete" means

The design came out of a clean-room exercise. The requirements were written down without naming a
candidate solution and leak-checked to keep candidate-solution vocabulary out, though two domain facts
were disclosed on purpose, the consensus engine's lineage and the Rust codebase, and the first of them
leans toward one ecosystem's standards. Several independent sources then each designed the system from
those requirements alone, with no contact between them and no sight of the author's design, which was
committed to version control first. That chronology is in the private project record rather than in
this repository. Agreements were treated as forced by the requirements. Disagreements became deliberate
decisions with reasons recorded.

One limit of that exercise is worth stating, because it bounds what it can be cited for. The
convergence supports a broad architecture FAMILY, a deterministic metered sandboxed WebAssembly runtime
reached through host functions. It does not establish that any particular implementation of that family
is the right one, so it cannot be cited as having selected CosmWasm.

The synthesized architecture and the metering prototype were then checked repeatedly and independently.
A finding raised by several checks of the same kind counted once, and the checking stopped only when a
fresh full read found nothing real left to fix.

Review-complete means exactly one thing, that independent reviewers attacked the full design and found
nothing left to fix in the text. It is a statement about a design on paper and deliberately nothing
more. Nothing here is deployed, so nothing has been tested by running at scale, and by this project's
own evidence rules no part of the design is closed in the strong sense until an implementation exists
and independent review confirms the behavior against it.

The raw review record is kept with the project rather than published, since it is reviewers' verbatim
output. The adjudications and the findings that survived them are reflected throughout `DESIGN.md`.

## Status and license

`DESIGN.md` is at version 12 and frozen as a historical record rather than as a settled conclusion. The
core team's DashVM plan selects Wasmtime with Cranelift, so this repository's engine comparison remains
a research record, with its five gates and their evidence limits preserved. The two prototype defects
below appear in the crosswalk as test cases for DashVM rather than as code to merge.

Two defects are open in the prototype and both are recorded rather than pending quietly. A range scan
performs unbounded work before its gas charge is enforced, so the charge is accounting rather than
admission control. And a terminal-work item larger than the per-block drain rate is never drained and
blocks everything behind it, which a published measurement here had misread as a tuning result. The
crosswalk also records a related gap, since the prototype adds the commit cost after its budget check
and never compares the total against the budget. Separately, all CosmWasm evidence was produced against
a release line whose security support ended on 2025-04-30, so it is feasibility evidence rather than a
basis for a current decision.

The [crosswalk](docs/DASHVM_CROSSWALK.md) lists the proposed tests, and `TODO.md` records the earlier
study's work list.

Licensed under Apache-2.0, see [LICENSE](LICENSE). `metering-prototype/cosmwasm-host/testdata/`
contains `hackatom.wasm`, third-party test data from the CosmWasm project, also Apache-2.0, with its
provenance recorded in that directory's README. `metering-prototype/revm-size/` uses go-ethereum's
precompile test vectors, which are LGPL-3.0, so it fetches them at build time, checks them against
recorded SHA-256 values, and does not redistribute them.
