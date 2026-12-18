# Execution engine, adopt versus build

STATUS, 2026-12-14. The core team's smart-contract plan for Dash Platform, DashVM in
dashpay/platform#4626, selects general programmability and an engine for it, upstream Wasmtime with the
Cranelift compiler, with the exact pinned release still open. This repository now serves as independent
evidence for that plan (decision D-38), which also shelved Direction Decision 0, and
`docs/DASHVM_CROSSWALK.md` maps its findings onto the plan. This document is kept as the record of the
earlier study, and any engine direction or next step it recommends is SUPERSEDED by the plan. The
2026-08-30 screen in `docs/ENGINE_SCREEN.md` also withdrew the objection to proving Ethereum storage
slots, so any use of that objection below predates that correction.

Dated 2026-08-12. This note is the decision synthesis the CosmWasm and EVM spikes were built to inform.
DESIGN.md v12 is review-complete and frozen as the reviewed HISTORICAL architecture. That freeze records
what was concluded at the time and does not settle current-facing requirements or conclusions, which
remain open. The open question it left is
the execution engine itself, whether to adopt CosmWasm, backed by GroveDB, as the runtime that gives
Dash Platform general programmability, or to build a bespoke virtual machine (VM). The spikes under
`metering-prototype/` now supply running evidence for that choice. This note reads that evidence, states
the recommendation, and names the conditions that must close before the choice is committed.

Evidence grades follow the project convention. EXECUTION-PRODUCED means demonstrated by running code
against GroveDB at the frozen revision. REPOSITORY-RESOLVED means read from the checked-out GroveDB
source. ASSERTED means stated from knowledge of an external system not checked out here.

## A version caveat that qualifies everything below

Added 2026-08-30 after an independent review of the code, and VERIFIED against the upstream
support schedule the same day. Every CosmWasm result in this project was produced against cosmwasm-vm
1.5.11, and the 1.5.x line reached end of security support on 2025-04-30.

Checking the schedule directly sharpened the finding rather than merely confirming it. The published
support windows are 2.2.x until 2026-05-31, 2.3.x until 2026-09-30, and 3.0.x until 2026-12-31, with
3.0.9 the latest stable release. Read against today's date (2026-08-30), the 2.2.x long-term-support
line has ALREADY expired and 2.3.x expires within a month, so the only line with meaningful runway is
3.0.x. A port to 2.3.x would buy weeks. This makes the target version a decision rather than a default,
and it makes a dependency-support policy part of the adoption commitment rather than an afterthought.

VERIFIED 2026-08-30 against the upstream schedule. It holds. The consequence is specific rather than
fatal. The storage and provability results remain valid feasibility evidence, since they turn on the
shape of the storage interface rather than on a patch version. They cannot carry a current adoption
recommendation, because interface changes, gas rules, host functions, compiler behavior, and supported
toolchains all have to be re-established on a supported line, and the gate 1 findings are tied to the
old dependency graph specifically. Read the recommendation below as being about an architecture on
evidence from a version that may no longer be supported.

## Recommendation

The study examined CosmWasm backed by GroveDB in depth, which under D-01 is not a ranking, and treated
Ethereum Virtual Machine (EVM) compatibility as a later guest-shape design question rather than a
base-layer commitment. Three things carried that focus. The gating provability question is answered with
running evidence at every layer. The fit is structural rather than lucky, because CosmWasm was designed
against exactly the kind of authenticated ordered key-value store GroveDB is. And the work that remains
was characterized as bounded node integration and Dash-native bindings. That characterization is now too
narrow. Two defects have since been found in the prototype itself, the range scan that performs
unbounded work before its charge and the terminal-work item that can become permanently undrainable, and
the evidence base sits on an unsupported release line.

The original argument placed the burden of proof on building a new engine, so that building would be
justified only if a specific determinism, gas-bound, sandbox, or native-capability requirement proved
unmeetable within CosmWasm. An independent review identified that framing as premature, and the gates
did not produce comparable evidence across candidates, so the study could not justify the preference.
The spikes did produce two open defects of their own, and the DashVM plan has since chosen to integrate
Wasmtime with Cranelift rather than adopt CosmWasm.

## What the spikes established

The question that ruled out the EVM as a base was provability. The EVM's fixed 256-bit-slot storage
model does not keep program state in an authenticated store that light clients can prove. CORRECTED
2026-12-17. The 2026-08-30 re-run withdrew the storage objection to the EVM, since a light client can
verify a known slot by contract address and slot number, and kept only the objection about coexistence
with native Platform features (see `docs/ENGINE_SCREEN.md`). The gating test for CosmWasm was whether
its storage interface can sit on GroveDB with Platform's proofs intact. That test now passes at every
layer, EXECUTION-PRODUCED (`docs/COSMWASM_STORAGE_ASSESSMENT.md`, `docs/COSMWASM_MODULE_BINDINGS.md`,
`docs/EVM_GUEST_SPIKE.md`):

- The contract-facing `cosmwasm_std::Storage` trait runs over a GroveDB subtree through the real
  `cw-storage-plus` `Map`, with get, set, remove, ordered and bounded range iteration, read-your-writes
  in a transaction, deterministic root hashes across runs, and the committed state proven with
  `prove_query` and verified against the live root.
- The host-side `cosmwasm_vm::Storage` trait runs with a cost adapter that derives CosmWasm gas from
  GroveDB's measured `OperationCost` (seeks, storage bytes, loaded bytes, hash-node calls) rather than a
  flat schedule, plus concurrent iterator-id management. Pricing storage by its real measured cost is an
  improvement over the flat schedule a Cosmos chain uses on IAVL, the versioned Merkle tree that backs
  CosmWasm there.
- A real compiled contract (hackatom) instantiates and is queried through the real cosmwasm-vm (wasmer,
  singlepass compiler) over the GroveDB-backed store, and the state it writes is provable in GroveDB.
- The module bindings' read path (a bank balance query and a custom Dash token-supply query over
  Dash-native state in GroveDB) and write path (a contract emitting a `BankMsg::Send`, applied to
  GroveDB balances by a stand-in router, then proven) both run through the real VM traits. CORRECTED
  2026-12-17. The state was seeded test balances, and Platform's token handlers were outside the
  experiment.
- A minimal EVM interpreter compiled as a CosmWasm contract executes EVM bytecode whose `SSTORE` lands
  in GroveDB and is provable, which shows EVM compatibility is reachable through the guest shape without
  giving up provability. CORRECTED 2026-12-17. It shows a minimal interpreter (pushes, ADD, POP, SLOAD,
  SSTORE and STOP) can run this way. Full Ethereum compatibility was not tested.

The fit is structural. CosmWasm's storage contract assumes an authenticated, lexicographically-ordered
byte-key store with range iteration and cryptographic proofs, which is the shape GroveDB already has.
Replacing IAVL with GroveDB is a substitution between two authenticated ordered key-value stores, not a
graft of a foreign storage model onto GroveDB. That is the difference from the EVM, whose storage model
has no such affinity, and it is why the storage question came back favorable at REPOSITORY-RESOLVED
grade before any spike and EXECUTION-PRODUCED after.

## What adoption still costs

CORRECTED 2026-08-30. This section previously said none of the remaining work is a storage question or
a demonstrated soundness hole, and described the remainder as node integration. Both are now false. The
range-scan path performs unbounded work before its charge is enforced, which IS a storage question and a
demonstrated defect, and B7's host operation and authority model are unproven. What follows is the node
integration work, which is real but is no longer the whole of it.

- The production message router. A contract's outbound messages (a `CosmosMsg`, for example a bank
  send) are applied by the node after the contract returns. The spike used a stand-in router, and a node
  uses its production router, which applies the messages within the block transaction. This is node
  wiring against existing Dash handlers, not VM-internal work. CORRECTED 2026-12-17. More than wiring
  remains. The node must also decide which program may write which native record under which validation
  rules, an authority model that is not designed (see `docs/DASHVM_CROSSWALK.md`).
- The backend application binary interface. A real `cosmwasm_vm::BackendApi` binding Dash identity ids
  as addresses and Dash's secp256k1 for signature verification, replacing the mock the spikes use. Small
  and well-scoped, and secp256k1 is already native to Dash.
- The custom Dash operation catalogs. The concrete custom-message and custom-query sets for identities,
  groups, and token mint and burn under a program's authority, each with its host-side handler. The
  token-supply query and the bank transfer already demonstrate the query and message shapes, and the
  rest follow the same extension-point pattern rather than needing a new VM.
- Deliberate non-mappings. Masternode staking is a Core-level concern and is left unsupported rather
  than bound. Inter-blockchain communication (IBC) is out of scope, because it needs ICS-23 proofs,
  which is a proof-translation problem of the same shape the EVM faced, and is a separate later
  question.
- The metering integration. The terminal-work meter is demonstrated and reviewed to
  prototype-completeness, with its boundary written down in
  `metering-prototype/SCOPE_AND_LIMITATIONS.md`. Its four non-goals (a consensus block coordinator, a
  host and contract sandbox privilege boundary, a byte-complete production gas schedule, and
  serializable isolation beyond GroveDB's optimistic transaction) are execution-layer design questions,
  not spike patches, and they land on the adoption side as real work.

## The tradeoff, stated plainly

Adopting CosmWasm brings a mature, deterministic VM (wasmer with the singlepass compiler and gas
metering), a contract ecosystem and Rust toolchain, and a demonstrated GroveDB fit, at the cost of a
large external dependency whose version and validator quirks must be governed. The build gymnastics the
EVM guest needed (Rust 1.86 to predate the wasm32 bulk-memory default the cosmwasm-vm 1.5 validator
rejects, and the edition-2024 transitive dependency) are a concrete sign that the VM and its toolchain
must be pinned across the validator set and upgraded under consensus governance, because a version skew
in a deterministic VM presents as a consensus fork, not a bug.

Building a bespoke VM buys full control over determinism, the gas schedule, the sandbox boundary, and
native integration with no Cosmos impedance, at the cost of the largest security and engineering surface
in the system. The metering prototype's adversarial review is a useful calibration here.
It took fifteen rounds to make a MODEL of the meter arithmetic sound, which is a fraction of what a
real VM's determinism and metering demand. Building also discards the demonstrated CosmWasm and GroveDB
fit and starts the ecosystem from zero. The control a bespoke VM offers is real, and the study did not
measure the two options on equal terms.

## A related question, forking rather than adopting

Adopting an engine and forking one are different commitments, and the Tenderdash precedent makes the
second look more routine than it is. That question is treated separately in
`docs/FORK_OR_INTEGRATE.md`, which concludes that CosmWasm provides the extension points the
integration needs, demonstrated by the spikes running against unmodified upstream crates, so a fork is
not currently justified. It also records why an Ethermint-derived route fails on two independent
counts. CORRECTED 2026-12-17. The 2026-08-30 re-run withdrew the storage objection, since a known EVM
slot is point-provable by contract address and slot number, so of its two counts only the second, a
second application framework in a second language, still stands against Ethermint (see
`docs/FORK_OR_INTEGRATE.md`).

## Conditions to close before committing

These are the gates. Each maps to a high-weight evaluation dimension in `docs/EVALUATION_DIMENSIONS.md`
and is the kind of failure that presents as a fork or a dropped platform property, so each wants a
verified answer, not an assurance, before adoption is final.

1. Determinism, the first-weighted dimension. Establish what any candidate engine must satisfy to
   execute identically on every validator, and which candidates satisfy it. For CosmWasm the controls
   are the fixed singlepass compiler, gas-metering boundary timing, the Gatekeeper middleware's feature
   rejections, NaN canonicalization, and version pinning of cosmwasm-vm and wasmer across validators.
   CORRECTED 2026-12-17. The compiler is not fixed. A Cargo feature selects Cranelift at build time in
   place of the default Singlepass (see `docs/GATE1_DETERMINISM.md`). CORRECTED. An earlier version of
   this list named the absence of floating point as one of those controls, which reading the source
   disproved. Floats are permitted and NaN canonicalization carries the determinism instead, recorded in
   `docs/GATE1_DETERMINISM.md`. This is the failure mode that presents as consensus forks.
2. Worst-case block bound, the third-weighted dimension. The metering prototype measured the storage and
   compute cost dials. Confirm that VM execution plus GroveDB writes plus proof generation stays inside
   the roughly 0.5-second under-load block cadence measured in Phase 0, under adversarial load and not
   just typical load.
3. Shielded and zero-knowledge compatibility, a stated first-class goal. Confirm a CosmWasm contract can
   verify a zero-knowledge proof on-chain within the gas and block bound, whether through a precompile
   or in-Wasm, since gating an action on a proof without revealing its witness is a named requirement.
4. Asynchronous native capabilities, the fifth-weighted dimension. Masternode threshold signatures and
   bridge operations cannot complete synchronously inside one block. Confirm the request-now,
   resolve-in-a-later-block pattern maps onto CosmWasm's message and reply model rather than assuming a
   synchronous call.
5. Version-pinning governance. Decide how the VM and toolchain versions are pinned and upgraded under
   consensus governance, since the spike's build constraints show this is a standing operational duty,
   not a one-time setup.

## Suggested next step if the direction is taken

The conditions above are design and verification questions, and condition 1 (determinism) is the
assumption whose failure would kill adoption. It should go first, and because the execution engine is
architecture-bearing, the natural way to answer it is the clean-room design round the
project uses for such decisions, not another extension of the spike. The bindings work is well-defined
and can proceed in parallel once determinism clears, since its shape is already demonstrated and its
remaining pieces are node integration against known Dash primitives. CORRECTED 2026-12-17. That
understates what remains. Native writes also need an authority model, and the storage experiments left
range-scan work bounds and commit-cost accounting open (see `docs/DASHVM_CROSSWALK.md`).
