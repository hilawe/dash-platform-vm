# Adding a general execution layer to Dash Platform

STATUS, 2026-12-14. The core team's smart-contract plan for Dash Platform, DashVM in
dashpay/platform#4626, selects general programmability and an engine for it, upstream Wasmtime with the
Cranelift compiler, with the exact pinned release still open. This repository now serves as independent
evidence for that plan (decision D-38), which also shelved Direction Decision 0, and
`docs/DASHVM_CROSSWALK.md` maps its findings onto the plan. This document is kept as the record of the
earlier study, and any engine direction or next step it recommends is SUPERSEDED by the plan.

A community brief, dated 2026-08-11. This note summarizes an exploratory research effort on what it
would take to give Dash Platform general programmability, and it addresses one question that comes up
immediately whenever on-chain programs are discussed, which is how this relates to Ethereum Virtual
Machine (EVM) compatibility. It is written for the Dash community and for Core and Platform
contributors.
It is a concept note, not a proposal to build, and it does not itself carry the weight of a
specification.
The design record it summarizes lives in `DESIGN.md`, the plain-language companion in
`docs/PLAIN_EXPLAINER.md`, and the fuller research summary in `SUMMARY.md`.

## What the research asked and where it stands

Dash Platform can store data, index it, prove a stored fact to a light client, authorize changes by
signature, and settle value. What it cannot do today is run a user-supplied program that takes inputs,
computes, and writes results back in a way every validator is guaranteed to reproduce. That missing
ability is what forces most applications to push their real logic onto trusted off-chain servers. The
research asked what execution layer would add that ability given Platform's specific stack, namely
Tenderdash consensus, GroveDB authenticated state with light-client proofs, data contracts, native
tokens, identities and groups, masternode threshold signatures, and the credit fee unit.

The effort ran a clean-room design process. The requirements were written down with no
preferred solution named, then several independent designs were produced from those requirements, then
the synthesized design was attacked over repeated rounds of adversarial review by reviewers drawn from
different independent sources, with each round's verified findings folded into the next version. Between
the early and late rounds, a measurement phase checked the design's assumptions against the real
platform at a frozen revision. The review loop closed when a fresh full pass found nothing left to fix.

Two boundaries on that status matter for a community reader. The design is review-complete on paper,
which means independent reviewers found nothing left to correct in the text, and it is measured where a
measurement was possible, because a metering prototype has since measured the resource dials the design
left open against the real storage engine. It is not implemented. No execution layer exists in the node,
so nothing here has been tested by running it in production, and the strongest claim available is a
hardened design with its cost model measured, not a working system.

## The architecture in one paragraph

Five independent designs converged, with no coordination, on the same core. The execution layer is a
deterministic WebAssembly (Wasm) runtime embedded in the Layer 2 state transition function. Programs
reach the platform only through host functions, so tokens, identities, groups, and documents stay native
and callable rather than reimplemented. Program state lives in the existing authenticated store, so the
light-client provability that distinguishes Platform survives. Execution is integer-only and metered in
the existing credit unit against per-block bounds. Deployment is governance-gated first and
permissionless later, and no new mandatory trusted party is introduced. Every one of those choices was
reached independently by designs from different sources, which is evidence that the architecture is
strongly suggested by the requirements rather than being one designer's preference. CORRECTED
2026-08-30, this previously said forced. Independent convergence is evidence that a conclusion is common
or easily inferred, not that it is correct, and the exercise established an architecture family rather
than a specific choice.

## The EVM question, in the right order

The most common first question is whether this makes Dash EVM-compatible. The accurate answer has an
order to it, and the order is the point.

Platform is not EVM-compatible at its foundation, and that was a deliberate, unanimous finding. Every
one
of the five independent designs rejected the EVM as the base execution model for the same reason.
CORRECTED 2026-12-17. The five designs agreed on rejecting the EVM as the base but not on one reason.
Their stated reasons, kept in the private design record, include storage and proof structure, the
account model, gas rules, authorization and upgrade burden. The EVM's account-and-storage model, in
which each contract owns a separate storage trie keyed by 256-bit slots and addressed through Keccak-256
hashing, does not fit GroveDB. Adopting it as the foundation would either break Platform's uniform
light-client provability, which is built on a different tree and a different hash, or force a wrapper
around every native feature the platform already provides. The rejection is about making the EVM the
foundation, and it is firm. CORRECTED 2026-12-17. The 2026-08-30 re-run withdrew the storage objection
to the EVM, since a light client can verify a known slot by contract address and slot number, and kept
only the objection about coexistence with native Platform features (see `docs/ENGINE_SCREEN.md`).

That rejection does not close the door on EVM compatibility arriving later as a hosted layer. The design
that was chosen, a metered deterministic Wasm sandbox whose only interface is host functions, is a good
substrate for running an EVM interpreter as an ordinary deployed program. This inverts the relationship.
Instead of the platform conforming to the EVM, an EVM would run inside the platform's own sandbox, its
emulated contract storage held in GroveDB, its execution metered by the same credit unit. That guest
shape has since been demonstrated with a running spike (`docs/EVM_GUEST_SPIKE.md`), where a minimal EVM
interpreter compiled as a Wasm contract executed real EVM bytecode whose storage write landed in GroveDB
and was proven. Several properties make the route reachable rather than hand-waving:

- Determinism is already satisfied, because the EVM is integer-only and deterministic, which is the
  constraint the base design enforces regardless.
- The signature primitive is native, because Dash is a secp256k1 chain, so the one precompile that
  everything depends on, ecrecover, maps onto a host function rather than a reimplementation.
- No consensus change is required, because a guest interpreter is Wasm plus host calls, so it touches
  none of the trust model the adversarial review hardened. CORRECTED 2026-12-17. This was reasoned, not
  tested. At DashVM's provisional limits the heaviest precompile calls exceed one call, and serving them
  with native host functions, one option D-39 names, would add consensus-visible host functions.

Three things would not come for free, and a community discussion should name them plainly:

- Ethereum-style state proofs would not carry over. A hosted EVM would produce GroveDB proofs of its
  emulated state, which serve Platform's own light clients, but Ethereum tooling that expects
  Merkle-Patricia Trie (MPT) proofs from an `eth_getProof` call would not verify them without a
  proof-translation layer.
- Keccak-256 and the EVM gas schedule are not native costs. Keccak is pervasive in EVM addressing and
  becomes a metered host call, deterministic but likely priced above native operations, and the EVM's
  own gas accounting sits as a second metering layer over the credit metering.
- Wallet and JSON-RPC (JavaScript Object Notation Remote Procedure Call) tooling, such as the endpoints
  a browser wallet expects, would need a compatibility gateway that translates Ethereum-style
  transactions and calls into Platform state transitions. That gateway lives outside the virtual
  machine, at the access layer, which is the correct place for it.

There is one interaction with the hardest part of the base design worth flagging. The base design's
terminal-work meter governs how state is funded and eventually reclaimed. EVM contracts grow storage
without a lease and historically could self-destruct, a behavior mostly removed by Ethereum's EIP-6780.
A hosted EVM would need a disposition class in that meter for EVM-contract storage. That is an added
piece of design work, not a barrier.

A lighter option is worth naming so the community can weigh it against full bytecode compatibility.
Solidity, or a useful subset, can be compiled to Wasm and run directly on the base layer. That captures
much of the developer familiarity of the Ethereum toolchain, but it is language familiarity, not
bytecode
compatibility, so existing deployed contracts and the tooling that speaks to them would not run
unchanged.

The recommendation on EVM compatibility, stated as a recommendation and not a plan, is to treat it as
its
own clean-room design question if and when it is pursued, and to validate it with a thin end-to-end
slice
first, meaning one trivial contract deployed, called, and proven, before committing to the
storage-mapping and proof-translation choices, which are the expensive and hard-to-reverse parts. It is
not a bolt-on to the base layer.

## Adopting an existing Wasm execution layer, and the CosmWasm option

A separate and more promising option than EVM compatibility is to adopt an existing, hardened
WebAssembly execution layer. CORRECTED 2026-08-30, this previously framed that as preferable to building
a bespoke one, which prejudges a question that is open. Adopting versus building is unresolved. The
candidate with the most evidence behind it is CosmWasm, the smart-contract framework used across the
Cosmos ecosystem. Two facts make it more relevant here than the EVM. First, the consensus lineage
aligns, because Dash Platform runs on Tenderdash, which is a fork of Tendermint (now CometBFT), the same
Byzantine-fault-tolerant engine the Cosmos ecosystem is built on. Second, and more important, CosmWasm
is ONE IMPLEMENTATION of the architecture class the clean-room designs converged on independently, which
is a weaker claim than being that class. It is a gas-metered, sandboxed Wasm runtime whose contracts are
written in Rust and reach the chain only through a defined host-function interface. It is NOT
integer-only. It permits floating-point operations and obtains determinism through NaN canonicalization
in the compiler instead, which the determinism gate established by reading the source. Both of those
claims are CORRECTED here, since this document previously described it as the architecture class itself
and as integer-only. In other words, CosmWasm is a mature implementation of the same architecture FAMILY
this research arrived at from first principles. CORRECTED 2026-08-30, this previously called it an
implementation of the architecture, which claimed more identity between the two than the evidence
supports.

That reframes the question. CORRECTED 2026-08-30, this previously said the two are largely the same
design, which claims more identity than the evidence supports. They share an architecture FAMILY, and a
family is not a design. The question is whether to ADOPT a hardened engine and its contract ecosystem
instead of writing a runtime, which could shorten the path to a working system and inherit years of
security review and tooling. The deciding factor is the same provability constraint that ruled out the
EVM, but the answer is far more likely to be favorable. CosmWasm's storage interface is a generic
key-value abstraction (contracts read and write bytes by key and range over them), not the EVM's rigid
fixed-slot model, and a generic key-value interface is much more plausibly backed by GroveDB while
keeping Platform's light-client proofs intact. Whether that backing preserves provability is the first
question to answer, and unlike the EVM case it is answerable. CORRECTED 2026-12-17. The 2026-08-30
re-run withdrew the storage objection to the EVM, since a light client can verify a known slot by
contract address and slot number, and kept only the objection about coexistence with native Platform
features (see `docs/ENGINE_SCREEN.md`).

That first question has now been checked and comes back favorable, and confirmed by a running spike
(`docs/COSMWASM_STORAGE_ASSESSMENT.md`), not only by an interface read. Every storage primitive CosmWasm
requires (get, set, remove,
ordered range iteration, streaming iterators, lexicographic byte-key ordering, per-contract isolation,
and transactions) has a direct GroveDB counterpart verified in the GroveDB source, and GroveDB's native
proofs cover the resulting contract state without a translation layer. The structural reason is that
CosmWasm was designed against an authenticated ordered key-value store to begin with (Cosmos chains back
it with IAVL, itself a Merkle tree), so GroveDB is a substitution in kind rather than a foreign graft.
The check is interface-level, so it justifies a spike rather than concluding adoption, and it leaves a
few items (transactional iteration behavior, the gas-to-cost adapter, and the exact CosmWasm backend
trait in the targeted version) for a running end-to-end slice to settle.

Several other items would need checking before treating adoption as the plan, and none is a wall:

- Native bindings. CosmWasm's ecosystem leans on Cosmos SDK modules (bank, staking, inter-blockchain
  communication). Dash's native features (tokens, identities, groups, the credit unit) would replace
  those as host functions, which is the host-function work the base design already scopes.
- Gas and credits. CosmWasm carries its own gas model, which would need reconciling with Dash's credit
  fee unit and per-block bounds.
- The cleanup meter still applies. CosmWasm has no equivalent of Dash's storage-lease and terminal-work
  accounting, so the hardest part of this design carries over whichever runtime is chosen.
- A likely favorable detail to confirm. The core execution engine is a Rust crate, with the Go binding
  most Cosmos chains use wrapping it, so a Rust node such as Platform's Drive could integrate the engine
  directly. This should be verified against the current CosmWasm sources rather than assumed.

The storage question that gated this is now answered with running evidence, and the whole path from a
compiled contract down to a proof is demonstrated (the storage backend, the host-side backend with a
cost-to-gas adapter, an end-to-end compiled contract, and the module-binding read and write paths), so
the comparison has moved from open to evidenced, though NOT to decided. CORRECTED 2026-08-30. The
decision document examined CosmWasm backed by GroveDB in depth, which is not a ranking, and treats EVM
compatibility as a separate later layer on top. In the study two gates failed and three were
inconclusive. CORRECTED 2026-12-17. Under the written G1 fail rule it was three and two. It names five
conditions to verify before committing, beginning with determinism across validators (the failure that
would split the record, so it goes first), then the worst-case block bound including proof generation,
on-chain zero-knowledge verification, asynchronous native capabilities such as the masternode threshold
signature, and pinning the engine version identically across validators. Adoption was argued to be the
shorter path because the remaining work is node integration rather than inventing a VM. CORRECTED
2026-08-30, that is no longer accurate. Two defects have since been found in the prototype itself, an
unbounded range scan and a terminal-work item that can become permanently undrainable, and the evidence
base sits on a line whose support ended on 2025-04-30. The path may still be shorter, but not for the
reason given, and no gate passes today.

## On whether this becomes a DIP

A natural question is whether this work should become a Dash Improvement Proposal (DIP). A DIP is a
normative specification that contributors can implement to consensus, with exact encodings, state
transitions, validation rules, and activation. This work is one layer earlier than that. It is a design
record with a measured cost model, which is the input a DIP is built from, not the DIP itself. Filing a
normative standard for a system that has no reference implementation, and that deliberately leaves a few
choices open, would be premature.

The lighter and more useful first step is a community discussion that asks whether an execution-layer
direction is worth a DIP at all, backed by this brief, the design record, and the prototype
measurements. The single thing that step tests, which a DIP cannot test in advance, is whether the
people
who would implement it see it as a direction worth carrying. If that interest exists, the design record
and the prototype become the backing evidence for a DIP that someone with implementation intent drives,
ideally with a reference implementation or at least a thin end-to-end slice in hand. CORRECTED
2026-12-17. This was the study's August suggestion. D-38 shelved the direction study in favor of the
core team's DashVM plan.

## Where to read more, and how to engage

The depth behind this brief is in the repository. `SUMMARY.md` gives the research summary and
recommendations, `DESIGN.md` is the design record with its full revision history,
`docs/PLAIN_EXPLAINER.md`
is a non-engineer walkthrough, `docs/METERING_RESULTS.md` holds the prototype measurements, and
`docs/EXECUTION_ENGINE_ADOPT_VS_BUILD.md` is the adopt-versus-build decision synthesis.

CORRECTED 2026-12-17. The steps below were the study's August next steps. D-38 shelved the direction
study in favor of the core team's DashVM plan, and the current test proposals are in
`docs/DASHVM_CROSSWALK.md`.

Concrete next steps, for whoever picks this up:

- Read `SUMMARY.md` first for the research summary, then `DESIGN.md` for the design decisions and their
  reasoning.
-  Decide whether to open a community discussion thread proposing an execution-layer direction, using
  this
  brief as the opening note. CORRECTED 2026-12-17. Historical, see the note above this list.
-  For Core and Platform maintainers, signal whether an execution-layer direction has appetite, since
  that
  signal, not a specification, is what gates the next step. CORRECTED 2026-12-17. Historical, see the
  note above this list.
- CORRECTED 2026-08-30. This list previously went straight to scoping an implementation slice, which
  skipped the question that decides whether any of this is worth building. The order below is the
  current one. CORRECTED 2026-12-17. Historical, see the note above this list.
- FIRST, answer whether general programmability is wanted at all. The alternatives are no new on-chain
  computation, a finite catalog of native modules, governance-admitted restricted programmability, and
  permissionless general programmability. This is a direction decision rather than a technical gate, and
  the research treats it as the largest unexamined assumption in the project. CORRECTED 2026-12-17.
  Historical, see the note above this list.
- The engine question is downstream of that. Two candidates currently clear the screen, CosmWasm and
  MoveVM, and nothing has been run against MoveVM at all. No gate has been passed and two have failed,
  one on a storage scan that does unbounded work before being charged for it, one on a software line
  whose security support ended in April 2025. CORRECTED 2026-12-17. Under the written G1 fail rule a
  third had failed too, determinism, on a compiler selectable at build time.
- Two smaller decisions are open and do not depend on the engine. Whether program code containing
  floating-point operations should be refused at deployment, and under whose identity a program writes
  native records.
- A known weakness in the evidence itself. Continuous integration runs the test suites but does not
  execute most of the programs whose output this research cites, so a green badge currently proves less
  than it appears to.
- Only if the direction survives all that, scope a thin end-to-end implementation slice as the evidence
  a future DIP would rest on, and treat EVM compatibility as a separate later question with its own
  design round. CORRECTED 2026-12-17. Historical, see the note above this list.
- Treat CosmWasm as the candidate with the MOST EVIDENCE behind it rather than as the chosen engine
  (`docs/EXECUTION_ENGINE_ADOPT_VS_BUILD.md`). CORRECTED 2026-12-17. Historical, see the note above this
  list. CORRECTED 2026-08-30, this previously said to prefer it over building a bespoke runtime, which
  settles an open question by wording. A second engine clears the same screen with no evidence either
  way, and whether to adopt or build is undecided. The gating storage question is now answered by
  running spikes (`docs/COSMWASM_STORAGE_ASSESSMENT.md`, favorable), covering both the contract-facing
  storage over a GroveDB subtree with provability confirmed, and the host-side cosmwasm-vm backend with
  a GroveDB-cost-to-gas adapter and iterator management. A compiled contract has now been run through
  the VM end to end over the GroveDB backend with its state proven, so the remaining step there is
  the Dash-native module bindings (bank/staking/IBC replaced by host functions to Dash tokens,
  identities,
  and groups), which is no longer a storage question and is now started, with both its read path (the
  Querier
  answering a contract's queries against Dash token state in GroveDB) and its write path (a real
  contract
  emitting a transfer that a stand-in router applies to GroveDB, provably) already demonstrated
  (`docs/COSMWASM_MODULE_BINDINGS.md`). CORRECTED 2026-12-17. These were seeded test balances in
  GroveDB, not Platform's own token records, and the router was a stand-in. CORRECTED 2026-08-30. What
  remains is not only the production node router and catalog work. It also includes the two open
  prototype defects and, under the split, a host operation for writing native indexed collections whose
  authority model is undesigned.
