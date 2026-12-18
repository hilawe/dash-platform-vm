# PolkaVM storage and determinism spike, specification

STATUS, 2026-12-14. The core team's smart-contract plan for Dash Platform, DashVM in
dashpay/platform#4626, selects general programmability and an engine for it, upstream Wasmtime with the
Cranelift compiler, with the exact pinned release still open. This repository now serves as independent
evidence for that plan (decision D-38), which also shelved Direction Decision 0, and
`docs/DASHVM_CROSSWALK.md` maps its findings onto the plan. This document is kept as the record of the
earlier study, and any engine direction or next step it recommends is SUPERSEDED by the plan.

Dated 2026-09-10. SPECIFICATION ONLY. Nothing is built. Written spec-first, per the project's
write-time discipline, so the done-conditions exist before any code does.

## Why the requested scope needs widening before it is worth running

The request was a storage spike against GroveDB, matching the one run for CosmWasm. That spike earned
its keep because CosmWasm has a STANDARD, ecosystem-defined contract-facing storage interface
(`cosmwasm_std::Storage`, driven through `cw-storage-plus`), so backing it with GroveDB was a real
question with a real way to fail. The spike answered it by running an unmodified third-party storage
library over a GroveDB subtree.

PolkaVM has no equivalent interface to satisfy. It is a RISC-V virtual machine whose host functions are
whatever the embedder defines, which is exactly why the current screen already records F1 point-provable
and F2 host extension as "Yes, host-defined." A storage spike would therefore mostly re-demonstrate
something the screen already grants by construction, and it would not move PolkaVM's standing.

What the screen leaves genuinely open for PolkaVM is F3, recorded as "Partly, maturity thin," which is
the determinism story, and by extension gate 1 and gate 5. That is where evidence would change the
answer. This specification therefore covers the requested storage work as Phase A, because it is cheap
and it builds the harness everything else needs, and puts the decision-relevant work in Phase B.

## What this spike can and cannot settle

CAN settle, if it runs and its assertions hold:

- That a RISC-V guest program can read and write Dash-shaped state in GroveDB through host functions,
  with the committed state provable against the live root.
- Whether PolkaVM's execution is bit-identical across processor architectures and across its execution
  backends, which is the gate 1 evidence bar.
- Whether its metering is deterministic and reproducible, and at what granularity it is charged.
- Whether the guest toolchain produces a reproducible artifact that validators could pin, which is part
  of gate 5.

CANNOT settle:

- Whether PolkaVM should be adopted. A spike produces evidence for a gate. It does not decide an engine,
  and the charter forbids describing any engine as chosen before the gates produce comparable evidence.
- Coexistence with existing Platform state (F4), which is an integration design question rather than a
  runtime measurement.
- Anything about performance under adversarial load, which is gate 2 and needs a different harness.

## Phase 0. Resolve the asserted facts before building anything

Every PolkaVM property named below is currently ASSERTED, meaning reasoned from knowledge of a system
this project has never checked out. Phase 0 converts them to REPOSITORY-RESOLVED against a frozen
revision, and it exists because building on an unverified premise is how a spike becomes an expensive
way to learn a fact a source read would have given cheaply.

Resolve, at a pinned revision, and record the revision:

1. The instruction set actually targeted, and specifically whether any floating-point extension is
   reachable by a guest. If floats are absent by construction, that is a stronger determinism position
   than the incumbent's, which permits floats and relies on compiler canonicalization, and it is worth
   knowing before anything else.
2. The execution backends that exist (interpreter, recompiler, any others), which are selectable, and
   whether backend choice is observable in guest-visible results.
3. The metering mechanism, its granularity, and whether the charge for a given program is a pure
   function of the program and inputs rather than of the host or backend.
4. The host-function calling convention and what it can pass, which determines the storage interface
   shape in Phase A.
5. The guest toolchain, its target triple, and the pinned compiler version needed to reproduce an
   artifact.
6. The support and release policy, measured against the project's runway rule of two Dash upgrade
   cycles, roughly 180 days, since gate 5 already failed the incumbent on exactly this.

DONE CONDITION. A findings note recording each item at REPOSITORY-RESOLVED grade with file and revision,
and an explicit list of anything that could not be resolved from source. If item 1 or item 3 cannot be
resolved, STOP AND REPORT rather than proceeding, because Phase B's value depends on both.

## Phase A. Storage over GroveDB through host functions

The requested work. A minimal RISC-V guest program, compiled by the real toolchain, running under
PolkaVM, reaching a GroveDB subtree through host functions the spike defines.

Scope, deliberately mirroring the CosmWasm spike so the two are comparable:

- Host functions for get, set and remove over a per-contract GroveDB subtree.
- An ordered range read, ascending and descending, and one bounded range.
- Read-your-writes inside a single transaction, then a commit.
- Determinism of the committed root across two identical runs.
- `prove_query` over the committed state, verified against the live root, with a specific expected key
  and its decoded value compared.

DONE CONDITION. Every item above guarded by an assertion, not a print. The proof check compares the
exact key and the exact decoded value, and asserts absence for a removed key, so a proof that verifies
against the root but proves nothing about content cannot pass.

## Phase B. Determinism and metering, the phase that carries the decision

This is the evidence gate 1 requires and the reason to run the spike at all.

**B1. Cross-architecture differential.** The same guest artifact and the same inputs executed on two
processor architectures, comparing the WHOLE observable result: return values, every host-call
observation in order, the metering charge, the trap or error outcome, and the committed GroveDB root.
Bit-identical or it is a finding. The available path is an aarch64 container locally and an x86_64
runner in continuous integration, since this project already runs both.

**B2. Cross-backend differential.** The same comparison across every execution backend Phase 0 found
selectable. The screen's F3 doubt is precisely that a backend choice might be guest-observable, and gate
1 fails any execution-affecting behavior selectable at build time outside consensus control.

**B3. Metering determinism.** The charge for a fixed program and input is identical across runs,
architectures and backends. Then a deliberately different program produces a different charge, so the
check cannot pass by the meter returning a constant, which is the derived-quantity rule.

**B4. The divergence catalog, applied.** Take the project's existing divergence catalog and, for each
source, either demonstrate the mechanism in force or record that no mechanism exists. A source with no
mechanism is a gate 1 fail and is reported as one.

**B5. Fault injection, watched failing.** For each invariant above, a deliberately broken variant that
actually breaks it. An invariant whose broken variant still passes is hollow and the fault injection is
fixed rather than the assertion.

DONE CONDITION. A results file per differential, the exact revisions and build configurations recorded,
and every claim in the note traceable to a passing assertion.

## Phase C. Artifact reproducibility

Gate 5 asks whether the exact executing artifact can be pinned and independently reproduced. Build the
guest twice from a clean checkout at the pinned toolchain version and compare the artifacts byte for
byte. Record the full pinning surface, meaning lockfile, feature matrix, target triple and compiler
version. If the artifact is not byte-reproducible, that is a finding and the cause is recorded.

DONE CONDITION. Either byte-identical artifacts with the pinning surface recorded, or a recorded reason
they differ.

## The invariant contract

Each of these is an assertion in the code, watched failing under a deliberate fault before it is
trusted:

1. A value written through a host function is readable at the exact key, with the exact bytes.
2. A removed key is absent, checked as absence rather than as a falsy read.
3. An ordered range returns the exact expected sequence, in both directions, and a bounded range
   returns exactly the in-range members.
4. Uncommitted writes are visible to the same transaction and invisible outside it.
5. The committed root is identical across two identical runs.
6. A proof verifies against the live root AND the proven entry matches the expected key and decoded
   value.
7. The whole observable result is identical across architectures.
8. The whole observable result is identical across backends.
9. The metering charge is identical across runs, architectures and backends, and differs for a
   different program.
10. A guest fault or trap surfaces as itself and is not mapped to success, not-found or zero.

## Evidence rules

Results are HARNESS-MEASURED, not Platform-measured. The spike links GroveDB as a library at the frozen
candidate revision, with no consensus, no networking and no Platform integration, exactly as the
existing prototypes do. Nothing it produces licenses a claim about behavior inside a running node.

Claim width is stated on every artifact. Where a component is a stand-in, it is named as a stand-in.
Where a fixture is synthetic, it is called synthetic. The words "proves", "measured" and "demonstrated"
appear only where an assertion in the code checks the thing.

## Build and environment constraints

Container only, never a native long-running process on this Mac, which is the standing rule here. The
existing prototypes give the pattern, meaning a Rust container with GroveDB pinned at the frozen
candidate revision and named cache volumes. Two additions this spike needs are a RISC-V guest target in
the toolchain and an x86_64 runner for the B1 differential, the latter through continuous integration
since the local machine is aarch64.

## What this spike does NOT do

No Platform integration, no consensus, no networking, no node. No adoption recommendation. No claim
that PolkaVM clears any gate, since a spike produces evidence and the gate specification decides.
No comparison scoring against the incumbent, because comparable evidence across candidates is what the
gates are for.

## Sequencing note, which is a judgment for the owner

Two things are worth weighing before this runs.

The direction decision is paused pending Freeze One, and comparing concrete engines is DD1 work that
the method says follows a DD0 result warranting design research. Running this spike now is
evidence-gathering rather than deciding, so it does not breach the two-freeze discipline, but it does
consume effort that the outstanding Freeze One materials also need. CORRECTED 2026-12-17. The direction
decision is no longer paused. D-38 shelved Direction Decision 0 and its Freeze One materials in favor of
the core team's DashVM plan.

Against that, the charter's whole position is that the incumbent stands out only because it is the only
candidate examined in depth. Producing execution-produced evidence on a second engine is the one thing
that corrects that asymmetry directly, and it is worth doing whatever DD0 returns. The same argument
applies at least as strongly to MoveVM, which clears the current screen with no evidence against it,
and whose spike specification is already recorded as superseded and needing a rewrite.

The recommended order, if both are run, is Phase 0 for PolkaVM first, because it is cheap and item 1
alone (whether floats are reachable) could reorder the whole comparison.
