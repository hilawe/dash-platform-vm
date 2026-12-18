# Research charter

STATUS, 2026-12-14. The core team's smart-contract plan for Dash Platform, DashVM in
dashpay/platform#4626, selects general programmability and an engine for it, upstream Wasmtime with the
Cranelift compiler, with the exact pinned release still open. This repository now serves as independent
evidence for that plan (decision D-38), which also shelved Direction Decision 0, and
`docs/DASHVM_CROSSWALK.md` maps its findings onto the plan. This document is kept as the record of the
earlier study, and any engine direction or next step it recommends is SUPERSEDED by the plan.

Dated 2026-08-30. This charter governed the earlier engine study. It supersedes any earlier framing in
which an engine had been selected.

## What this project is

Requirements-led comparative research into what execution layer would give Dash Platform general
programmability. It is exploratory. There is no delivery target, no Dash Improvement Proposal
obligation, and no official standing.

## What is settled and what is not

`DESIGN.md` v12 is frozen as the reviewed HISTORICAL architecture. It records what was concluded at the
time and it is not a statement of current conclusions. The freeze does not prevent current-facing
requirements, gates, or candidate rankings from changing, and it must not be cited as though it does.

The clean-room round established a broad architecture FAMILY, a deterministic metered sandboxed
WebAssembly runtime reached through host functions. It did not establish that any particular
implementation of that family is the right one. It therefore cannot be cited as having selected a
candidate.

## The standing position on candidates

CosmWasm is the ONLY CANDIDATE EXAMINED IN DEPTH. That is a fact about where the work went, and it
is not a ranking.

That sentence is the charter's operative commitment. Depth of examination is not evidence of merit, an
unexamined candidate is not behind, and no gate passes for CosmWasm today. Two consequences follow and
both are binding on how this research is written.

- No document may describe an engine as chosen, adopted, forced by the requirements, or settled, until
  the gates have produced comparable evidence across the candidate set.
- Every gate must be stated as a question a candidate can FAIL. A gate phrased so that its expected
  answer confirms the leader is not a gate, and rewriting such a phrasing is a correction, not a
  preference.

## The candidate set

The study began with four arms, kept deliberately small. Proven execution was added on 2026-08-30 as an
architectural control arm, so the table below has five rows. Each arm exists to test something the
others cannot.

| Arm | What it is | Why it is in the set |
| --- | --- | --- |
| CosmWasm on a supported line | The only engine examined in depth, with a port off the expired 1.5.x line proposed (D-10) | Most evidence exists here, and the storage fit is demonstrated |
| Strict integer-only interpreted Wasm | A reference implementation that forbids floats outright and interprets rather than compiles | Isolates how much of the determinism difficulty is inherent to WebAssembly versus specific to a compiling runtime |
| Move, or a concrete Move framework | **Cleared the 2026-08-30 re-run screen** | The storage objection that removed it is gone under the P1 split, confirmed by the re-run in `docs/ENGINE_SCREEN.md`. It carries the stronger determinism story of the two mature candidates. Its remaining obstacles are coexistence and integration rather than disqualifications: adopting the Aptos or Sui framework brings a state model with it, there is no request-and-resolve pattern for asynchronous capabilities, and the Ethereum-guest result does not transfer. It has NO evidence produced against it, which is now the main thing separating it from the leader. CORRECTED 2026-12-17. D-01 retired any leader, and more testing of CosmWasm established no ranking |
| Narrow native modules, no general VM | The baseline | The honest alternative to adding programmability at all. Without it, every comparison is between ways of doing the thing rather than whether to do it |
| Proven execution, verify rather than re-execute | Architectural control arm, added 2026-08-30 | Not an engine choice. Validators verify a proof of off-chain execution instead of re-executing, which DISSOLVES the determinism gate rather than passing it, and breaks the assumption that execution fits the block path. Carries a new prover role and an unresolved fee model. Recorded in `docs/GATE3_ZK_SCREEN.md` and not evaluated |

The baseline arm is not a formality. If the applications Platform actually wants can be served by a
small number of native modules, then the entire general-execution direction is the wrong answer however
well a candidate performs on the gates.

## Evidence discipline

Unchanged from the project's existing convention and restated here because it governs the gates.

- **EXECUTION-PRODUCED** means demonstrated by running code against the real system at a pinned
  revision.
- **REPOSITORY-RESOLVED** means read from checked-out source of the system in question.
- **ASSERTED** means stated from knowledge of a system not checked out and not run.

A gate cannot be passed on ASSERTED evidence. Documentation, field names, and defaults are not evidence
that a control is in force, which the determinism round demonstrated concretely by finding a named
control that enforced nothing.

## How this package is used

Five documents, each with one job.

- This charter states the position and the candidate set.
- `docs/REQUIREMENTS_REGISTER.md` separates what is binding from what is chosen, guessed, or preferred.
- `docs/GATE_SPECIFICATION.md` gives every gate a candidate-neutral question with pass, fail,
  inconclusive, evidence, and reversal conditions declared in advance.
- `docs/DECISION_REGISTER.md` tracks each decision's state so that a superseded decision cannot quietly
  keep operating.
- `docs/ENGINE_SCREEN.md` is the study's last screen, re-run after the P1 decision changed its first
  filter.

Predeclaring the thresholds is the point. A threshold written after the evidence arrives is a
description of the evidence.
