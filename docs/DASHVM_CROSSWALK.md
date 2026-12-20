# DashVM evidence crosswalk

Dated 2026-12-14, with the EVM section updated on 2026-12-16. This document maps the evidence in this
repository onto DashVM, the smart-contract plan for Dash Platform recorded in
[dashpay/platform#4626](https://github.com/dashpay/platform/issues/4626) at revision 11 (11 September
2026). Each row names a finding here, its evidence grade, the part of the plan it bears on, and what the
finding contributes. The purpose is to make this repository useful to that plan rather than to run
beside it, as recorded in decision D-38.

PAUSED 2026-12-19. Work on this repository has stopped (decision D-40), so the three tests proposed at
the end of this document are not scheduled here. They are left for the DashVM work or for anyone else
who wants to take them up, and the rows below describe the evidence as it stood on that date.

## How to read it

Every row carries one of five relationships to the plan. A GAP means the plan is silent on something the
evidence here speaks to. SUPPORTS means the evidence backs a choice or a check the plan already states,
and may add a test for it. A RISK means the plan's structure recreates a defect found here. COVERED
means the plan already addresses the point and the finding calls for no change to its stated
requirements, although a reusable test or measurement method may still be relevant. OUTSIDE means the
point lies beyond the plan's stated scope.

Evidence grades follow the rest of this repository. ASSERTED means stated from knowledge and not checked
here. REPOSITORY-RESOLVED means determined by reading the relevant source at a named revision.
EXECUTION-PRODUCED means demonstrated by running the system under examination at a pinned revision, and
a qualification such as "in-memory model" limits the claim to the component actually exercised. A grade
describes the finding as it stands here and says nothing about whether the same result holds under
DashVM.

The engine findings come from cosmwasm-vm 1.5.11 on Wasmer, and one separate compute experiment used the
wasmi interpreter. DashVM selects Wasmtime with the Cranelift compiler, so the engine findings supply
test cases for its eventual profile rather than results about it. The revm measurements in the EVM
section ran on Wasmtime 51.0.1 with Cranelift, a current release rather than DashVM's pin. The
remaining rows draw on GroveDB experiments, Platform source inspection, a local-network load run and
an in-memory cleanup model, and how far each applies depends on which components and execution rules
DashVM shares.

## Summary

| # | Finding here | Grade | DashVM reference | DIP drafts | Relationship |
| --- | --- | --- | --- | --- | --- |
| 1 | Host floating-point control registers can change guest results | ASSERTED | Q04 in section 8, float tests under the engine profile, R08-08 | #4664, #4669 | GAP |
| 2 | A determinism setting can be configured and not in force | REPOSITORY-RESOLVED | Q04, NaN canonicalization, R08-08 | #4664, #4669 | SUPPORTS |
| 3 | Separate configuration objects can hide which checks are in force | REPOSITORY-RESOLVED | The validation and runtime crates, R11-01 | #4664, #4669 | SUPPORTS |
| 4 | Compiler backend selectable at build time | REPOSITORY-RESOLVED | Engine profile, Q01 to Q04, R11-01 | #4664, #4669 | SUPPORTS |
| 5 | Cache compatibility, compilation cost, optional memory limits, host errors | ASSERTED, one item read in source | Section 8, Q14, resource register, R08-02 | #4664, #4669 | COVERED |
| 6 | Range reads do their work before their charge | REPOSITORY-RESOLVED | Section 9.2, resource register, R09-02, R09-09 | #4664, #4666, #4668, #4672 | SUPPORTS |
| 7 | Commit cost falls outside the checked budget | REPOSITORY-RESOLVED | Section 12.2, R12-05 | #4663, #4668, #4669 | SUPPORTS |
| 8 | Cleanup backlog under a per-block budget | EXECUTION-PRODUCED, in-memory model, throughput derived | Sections 6 and 10, resource register, R06-10, R10-05 | #4668, #4669, #4670 | GAP, narrow |
| 9 | Unchecked direct Drive writes can bypass user authority checks | REPOSITORY-RESOLVED | Shared native services, R04-07, R10-10 | #4663, #4666, #4668, #4669 | SUPPORTS |
| 10 | Contract state provable against the live root | EXECUTION-PRODUCED, GroveDB as a library | Current-state proofs, R09-08 | #4666, #4672 | SUPPORTS |
| 11 | Per-operation fees and block execution time | EXECUTION-PRODUCED, local network, light load | Resource register, Q39 to Q40, R12-04 | #4663, #4668, #4669 | COVERED |
| 12 | An EVM interpreter running as a guest contract, and a full one's size and run-time cost against the provisional limits | EXECUTION-PRODUCED, a minimal interpreter on CosmWasm and revm under Wasmtime | EVM placed outside the plan, provisional register | none | OUTSIDE |

The DIP drafts column names the DashVM Dash Improvement Proposal (DIP) drafts, which are
dashpay/platform issues #4663 to #4674. Every row that maps to a draft cites at least one task, and the
column lists the drafts that the plan's own task-to-draft table assigns to those tasks. The repository's
check on 14 December 2026 found no draft updated after 12 September 2026, and the draft bodies were not
compared row by row, so the column says where a finding belongs rather than what a draft already
contains.

## Determinism

### Host floating-point control registers, a gap

The plan confirms 32-bit and 64-bit floats with Cranelift NaN canonicalization under Q04 in section 8,
and the float tests listed under its engine profile cover signed zero, NaN bit reinterpretation,
rounding and conversions, subnormals and traps. It does not mention the host's floating-point control
registers, which are MXCSR on x86-64 and FPCR on aarch64. Those registers hold the rounding mode and the
flush-to-zero bits, and a host process can set them for its own reasons, so a guest result could depend
on state that no contract input controls.

This repository's determinism note records the registers as part of the floating-point environment of
the host process, the category it ranks most likely to be overlooked, and the finding is ASSERTED
because no test here exercised it. The open question is whether the selected embedding sets the required
floating-point environment before guest execution and restores the host's own afterward. Saving and
restoring the incoming values alone would carry a nondefault rounding mode into the guest. The
contribution is a corpus case that changes the host rounding mode and the flush-to-zero setting before
guest entry and requires the canonical results regardless. Source is `docs/GATE1_DETERMINISM.md`, the
list of divergence sources added after the first reading.

### A determinism setting configured and not in force

The plan turns on `cranelift_nan_canonicalization(true)`, which matches the mechanism this repository
found in the CosmWasm engine, where float determinism comes from canonicalizing NaN bits in the compiler
rather than from rejecting float instructions. This repository also found that the parser's
`deterministic_only` field is set to `true`, but the examined build disables the feature that activates
its enforcement check, and even with that feature enabled the configured value would permit float
operators, the opposite of what the field's name suggests. A setting that reads correctly in
configuration can therefore fail to hold on the path a contract actually takes. Source is
`docs/GATE1_DETERMINISM.md`, the correction section.

The contribution is a check of the canonicalization in force rather than as configured. It compares the
observed bits of selected arithmetic results with the canonical patterns the profile requires, then runs
the same cases with canonicalization deliberately disabled, where at least one known discriminating case
must fail. Agreement between architectures alone would not show canonicalization, since both could
return the same noncanonical bits. This matches the plan's own caution that normalization alone does not
prove the whole host deterministic.

### Configuration objects that can hide which checks are in force

The plan assigns deterministic WebAssembly validation, instrumentation and transformed-output validation
to `rs-dashvm-validation`. The runtime crate `rs-dashvm` depends on that crate and handles compilation,
caching and execution, both draw their profiles from the central `rs-platform-version` register, and
stateful authority and active-capability checks remain in the native integration layer. In CosmWasm, the
parser and the Gatekeeper filter use separate configuration objects. Both permit floats in the examined
build, although the parser's named determinism flag suggests otherwise, so the two agree in effect while
their configuration reads as if they disagree. Source is `docs/GATE1_DETERMINISM.md`, the correction
section and the corrected bullet on separate configuration objects.

The plan already calls for detecting accidental configuration drift, under task R11-01. The finding
supports that requirement with a concrete test. Modules admitted and transformed under a protocol
profile should compile under the matching runtime profile, and forbidden features should be rejected at
admission. As a negative control, disabling a runtime feature that an admitted test module needs should
make the compatibility test fail, since an arbitrary profile change need not touch anything the corpus
exercises. A runtime can support instructions the protocol excludes, so the test checks agreement on
what is admitted, not equality of everything each side could run.

### Compiler backend selected at build time

In the CosmWasm engine the compiler is chosen by a cargo feature, so the compiler a validator runs is a
property of how its binary was built, and this repository records that as part of the failure of its
gate on version and build governance. The plan requires the release, the dependency lockfile, the
compiler backend, the instrumentation, the processor features, the memory guards and the engine settings
to be pinned together, and states that a version range alone is insufficient. It selects Wasmtime with
Cranelift and leaves the exact release and configuration open for engineering tests.

The finding supports that requirement and its drift check under R11-01. A build check could enforce the
selected backend and dependency versions, and a startup or integration test could compare the engine
configuration actually constructed at runtime with the protocol profile. A build check alone cannot show
the settings applied when the engine is built at runtime, which is why both are needed. Source is
`docs/GATE1_DETERMINISM.md` and `docs/GATE_SPECIFICATION.md`.

### Points the plan already covers

Four further subjects from this repository's determinism catalog are addressed in the plan. Compiled
artifacts take the code hash, the engine and its configuration, the protocol semantics and the
architecture as inputs to compatibility. Code is checked against structural and compilation-complexity
limits before admission, the deployer pays bounded validation, and nodes pay their own compilation.
Guest errors get a stable classification, every runtime and host error mapping is to be validated, and
memory limits are proposed in the provisional resource register.

Three of the four entered this repository's catalog from a design discussion and are ASSERTED. The
fourth was read in source, since the CosmWasm engine constructor accepted an optional memory limit and
installed its limiting tunables only when a limit was supplied, although the tunables themselves were
not examined. A useful integration check would omit each optional limit and verify that a
protocol-defined bound still applies or that initialization fails. Source is
`docs/GATE1_DETERMINISM.md`, the list of added divergence sources and the note on the optional memory
limit.

## Storage reads and fees

### Range reads do their work before their charge

This repository's gate on bounded work fails on one path. The prototype's range read builds its GroveDB
query with no row limit, runs it to completion, walks every pending overlay entry including those
outside the range, and only then returns its cost. The charge is accounting after the work, not a bound
before it, and the plan's resource register already makes the general point, stating that output limits
alone do not bound query cost and that scanned and visited work must also be charged. Source is
`metering-prototype/cosmwasm-host/src/lib.rs`, the `effective_range` function.

The prototype's storage interface receives no remaining gas allowance, so it cannot derive a scan limit
from what the caller has left. A bounded implementation could pass that allowance into the read path, or
use independently bounded pages with a conservative cost reserved before each page. The bound has to
cover database visits and overlay traversal as well as returned records. The proposed test is listed at
the end of this document.

### Commit cost outside the checked budget

The prototype's `commit_within_budget` path checks accumulated gas after each staged insert or delete
and rolls back if the total exceeds the budget. It adds the reported cost of committing the transaction
only after a successful commit, without checking the resulting total against the budget, so a commit
cost larger than the remaining allowance would produce an overrun. Source is
`metering-prototype/cosmwasm-host/src/lib.rs`, the commit functions.

The plan requires full live affordability before any user code runs and one actual charge for consumed
work. The finding supports checking that the affordability estimate covers every charge attributable to
the invocation, including serialization and storage work. The integration also has to specify how it
accounts for shared commit work and any proof-related work charged to the caller. A test for each charge
would calculate the expected admission bound independently, hold the other costs fixed, and use an
otherwise valid invocation that succeeds with enough funds. It would require refusal before guest entry
one fee unit below the bound and admission at the bound, and on the accepted execution it would check
that the final debit equals the actual attributable cost, charged once.

## Scheduled work

The plan schedules contract jobs on one `jobs_due_time` index, keyed by due consensus time with
deterministic tie-break keys, and drops a recurring job at its first failure to pay. Its provisional
resource register allows 25 million compute units per outer invocation and 250 million contract units
per block, with scheduled work counted inside the per-block figure. Task R06-10 in section 6 calls for a
test of bounded backlog processing, and section 6 leaves the details of scheduled-work admission open.

This repository's metering prototype studied a related queue, one that services deferred cleanup work
under a per-block budget, as an in-memory model. At an offered load of 15 single-owner cleanups per
block against capacity for 10, the governed run ended each block with no backlog, while bypassing
admission added five queued items per block and reached 1,000 after 200 blocks. A separate GroveDB
measurement recorded a cost of 63,576 propagation units (replaced bytes) for one cleanup at a fan-out of
64, against the model's budget of 40,730 propagation units per block, so the calculated whole-item
throughput is zero. Sources are `metering-prototype/meter-core/src/bin/phase_d.rs` and
`docs/METERING_RESULTS.md`.

The model's drain loop stops at the first item that does not fit, and a separate test confirms that an
oversized front item holds back the items behind it, so with an unchanged budget and no partial progress
such an item would remain queued indefinitely. Under the provisional limits, one outer invocation can
use at most a tenth of a full block's contract compute, which rules out a job whose permitted compute
alone exceeds a whole block. It leaves open what happens when the remaining allowance in a block cannot
accommodate the next due job. This crosswalk found no explicit rule for that cutoff, for keeping the
unselected jobs, or for resuming them in later blocks, and the cleanup model supplies a test case for
the question rather than a defect in DashVM.

## Authority for contract writes

This repository read the Drive write path at the Platform 4.0.0 revision it pins. Drive takes the owner
identity as data and does not itself verify that the caller may act as that owner, since enforcement
lives above it in the action validation that a signed state transition drives. A host operation that
exposed Drive writes without first enforcing the applicable authority checks could therefore let a
program act for an owner without authorization, and for document types governed by data triggers,
bypassing the trigger layer would also bypass those native rules. Nothing was executed for this finding.
Source is `docs/B7_FEASIBILITY.md`.

The plan provides native operation services shared by ordinary state transitions and guest calls,
extracts reusable stateful validation into those services rather than copying it, and separates signer,
caller, contract and delegated rights. The finding supports that design. The integration should route
guest-requested writes through shared native services that enforce the applicable authority checks,
document rules and triggers before applying Drive operations. An earlier revision of the plan described
native-only paths that write Drive operations directly and skip triggers by design, with the call
executor writing receipts, and guest code must not gain access to paths of that kind.

## Current-state proofs

The CosmWasm prototypes here ran a compiled contract, wrote its state into GroveDB, and verified the
stored entry by proof against the live root, with the decoded value compared. Reads inside a transaction
saw the transaction's own earlier writes. Both points match the plan's current-state proofs and its rule
that reads include earlier accepted transitions and the transition's own writes. Source is
`docs/COSMWASM_STORAGE_ASSESSMENT.md`.

The match is weaker than it first looks. The prototypes linked GroveDB as a library and stored contract
state as raw key-value entries in a subtree, while DashVM stores it as Platform documents using existing
indexes. The proof result therefore supports the storage layer in general, and it demonstrates neither
DashVM's document mapping nor ordered visibility across separate Platform transitions.

## Cost and timing baselines

A load run on a local Platform 4.0.0 network measured per-operation fees and block execution time.
Identity creation cost about 0.00116 DASH, data contract creation about 0.12 DASH, and document creation
about 0.000095 DASH. Block execution work was about 158 ms at one transaction per block, with the
finalize step about 85 percent of it. Source is `docs/PHASE0_FINDINGS.md`.

These are aggregate fees and light-load timings from one local network. The execution time is a baseline
for a nearly empty chain, and the run did not measure saturation or minimum fees for other workloads.
The plan keeps its resource and price values provisional and defers the final proposer-timer policy, so
these figures add nothing to its decisions, although the load harness may be useful for comparable
numbers once DashVM transactions exist.

## Outside the plan, an EVM guest

This repository ran a minimal Ethereum Virtual Machine interpreter as a CosmWasm contract, with its
state written to GroveDB and verified by proof. The interpreter supports a small subset of opcodes, and
its main demonstration stored 42 in slot 1, with further short programs exercising storage clearing, the
stack limit and failure handling. The plan places EVM and Solidity compatibility outside its scope.
Sources are `docs/EVM_GUEST_SPIKE.md` and `metering-prototype/cosmwasm-host/src/bin/evm.rs`.

Decision D-39 records that an EVM interpreter could later run on DashVM as an ordinary contract. Its
size and its run-time cost are now measured. revm 43.0.3, a full interpreter with every precompile,
built for WebAssembly in a speed and a size build, falls within every limit in the provisional register
that can be checked on a module before it runs. Those cover canonical size (16 MiB per version),
compilation complexity (2 million decoded operators, and per function 100,000 operators, 4,096 basic
blocks and a nesting depth of 512), module structure, and memory and table shape. The largest measured
share is 27.3 percent of the operator budget, and an upper bound on the basic blocks in one function
reaches 28.9 percent. Both builds compiled and ran under Wasmtime with Cranelift, NaN canonicalization
on and SIMD off. They matched a fixed selection of go-ethereum's test vectors for fifteen precompiles
and independently computed values for the other three. Source is
`metering-prototype/revm-size/RESULTS.md`.

Metered with Wasmtime's fuel at the register's provisional run-time weights on synthetic workloads, the
compute budget is the tightest of the run-time limits tested. The tested loops project to about 427,000
gas of plain EVM arithmetic per 25-million-unit call in the speed build, about 2.5 percent of an Osaka
transaction's gas cap, or about 58,000 gas of KECCAK256 over 32 KiB, and to about 192,000 gas of
arithmetic in the size build. Twelve of the 43 precompile vectors exceed a call on their own in the
speed build and sixteen in the size build, among them both pairings, KZG point evaluation and P-256
verification, while 31 and 27 fit, a valid ecrecover among them at 42.5 and 64.0 percent of a call. The
ten-pair BLS12-381 pairing exceeds even the provisional 250-million-unit block budget. Memory peaked at
33.7 MiB of 128 MiB in both builds, and the stack at 17 of 512 frames in the speed build and 30 in the
size build. Source is `metering-prototype/revm-size/RUNTIME.md`. Native host functions or a larger
budget could serve the heaviest precompile calls, and heavier general computation would need a larger
budget or a lower-overhead way to run EVM code. None of these was tried.

The rest of D-39 is still reasoned rather than shown. Wallet and proof tooling would need a gateway, and
EVM gas would form a second metering layer whose rate varies by workload. The register's values and
weights are provisional, its admitted feature set is open while the modules use bulk memory and sign
extension, its cap on instrumented code cannot be checked before DashVM's instrumentation exists, and it
gives no rate for bytes moved. On the self-call chain with 256 KiB of EVM memory per level the two
builds differ 322-fold, because one zeroes memory with priced operators and the other with memory.fill,
whose bytes are unpriced. A production guest would also add GroveDB host calls under an ABI the plan has
not fixed.

## What this evidence does not show

Apart from the revm measurement, which ran on a current Wasmtime release rather than DashVM's pinned
profile, the repository has no execution results on Wasmtime with Cranelift, and the proposed
determinism tests remain to be run on that profile. The storage experiments linked GroveDB as a
library, the cleanup queue ran in memory with costs taken from separate GroveDB measurements, the
authority finding came from reading Platform source, and the fee and timing baseline came from one local
Platform network. None of them ran with DashVM's node, consensus or document mapping.

The prototypes also carry known limits of their own. The CosmWasm line they used is past its security
support, the gas mapping is a hand-chosen calibration rather than a fee schedule, and the message router
is a stand-in. Those limits are why this repository offers findings and test cases, and not code to
merge.

## Proposed evidence, in order

1. **A float check on the pinned DashVM profile.** Run a corpus of float operations on pinned Wasmtime
   with Cranelift on x86-64 and aarch64, including signed zero, NaN payloads, rounding, subnormals and
   traps, with the host control registers deliberately changed before guest entry. Record the incoming
   rounding and flush-to-zero settings before each call. Done when results match the expected canonical
   patterns, consensus-visible outcomes and protocol-metered trap costs agree across architectures and
   host settings, raw trap fuel matches wherever it affects consensus, the original host rounding and
   flush-to-zero settings are back in place after both normal returns and traps, and a known
   discriminating case fails when NaN canonicalization is disabled.
2. **A bounded read over GroveDB.** Bound database visits, overlay entries examined and bytes
   materialized before each unit of work, then test a large index and a large pending overlay with few
   matching results. Record visits, processor time, peak memory and reported cost. Done when the read
   stays within its work and memory bounds, including when the iterator is abandoned, and when removing
   each bound in turn makes its test fail.
3. **Jobs due beyond one block's remaining budget.** Specify the cutoff and carryover rule first, then
   schedule a finite set of funded, eligible one-shot jobs at the same consensus time, with known
   compute costs and no competing work. Done when every node selects the same jobs, the unselected jobs
   keep their agreed status, the run reaches the predicted completion block, and a case where the next
   job fits a fresh block but not the remaining allowance behaves as the rule says.
