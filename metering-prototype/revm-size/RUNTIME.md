# revm against the provisional DashVM run-time limits

STATUS, 2026-12-16. Under D-38 this repository is independent evidence for the DashVM plan, mapped in
`docs/DASHVM_CROSSWALK.md`. This file extends the size measurement in `RESULTS.md` to the run-time
limits of the same provisional register, dashpay/platform#4626 comment 5637748712 (2026-09-11), using
the same two revm modules, revm 43.0.3 with its pure-Rust precompile backends. The register's weights
and limits are starting proposals. The corrections made after independent checking are listed at the
end.

## Result

In the workloads tested, both builds stay inside the register's memory and stack limits, while the
compute budget holds a small and workload-dependent amount of EVM work. Figures are for the speed build
(opt-level 3) unless the size build (opt-level z) is named.

- Plain EVM arithmetic costs 58.29 units per unit of EVM gas, so at that rate one call's 25 million
  units hold about 427,000 gas of it, about 2.5 percent of the 16,777,216-gas cap an Osaka transaction
  may carry. KECCAK256 over 32 KiB of memory costs 429.31 units per gas, about 58,000 gas per call.
  Storage writes are dear in gas and cheap in guest compute here, so a measured 11.1-million-gas run of
  fresh SSTOREs took 4.8 million units, though against an in-memory database with no GroveDB cost. In
  the size build arithmetic costs 128.87 units per gas, about 192,000 gas per call.
- Single precompile calls can exceed a call outright. Counting the whole call, 12 of the 43 vectors,
  from five precompiles, exceed 25 million units in the speed build (BN254 and BLS12-381 pairings, KZG
  point evaluation, a larger BLS12-381 G1 multi-exponentiation and P-256 verification), and 16 vectors
  from seven precompiles in the size build, while 31 and 27 fit. A valid ecrecover takes 10.6 million
  units, 42.5 percent of a call, in the speed build and 64.0 percent in the size build. The ten-pair
  BLS12-381 pairing also exceeds the register's 250-million-unit block budget.
- Measured against go-ethereum's gas prices, across the 42 vectors with a nonzero price, the
  precompiles' incremental cost runs from 18 to 3,807 units per gas in the speed build and from 69 to
  6,128 in the size build, against 58.29 and 128.87 for arithmetic, so EVM gas cannot be turned into
  DashVM units at one rate.
- The largest linear memory was 33.7 MiB, from a chain of nested calls that each expand their EVM memory
  by 64 KiB, against 128 MiB per instance. The deepest call stack was 17 frames and 4,920 logical bytes
  in the speed build and 30 frames and 4,008 bytes in the size build, against 512 frames and 1 MiB.

For D-39 this means an EVM guest running inside one ordinary call fits some transactions and not others,
depending on what they do. Calls dominated by cryptographic precompiles or hashing could be served by
native host functions priced directly, and heavier general computation would need a larger budget for
such calls or a lower-overhead way to run EVM code, such as translating it ahead of time. None of these
was tested here.

## Method

Compute is Wasmtime 51.0.1 fuel with a per-operator cost table (`Config::operator_cost`) set to the
register's provisional weights.

| Operators | Units |
| --- | --- |
| Simple and control operations, including block, loop, drop, nop, call, branch, comparisons, float abs, min, max and rounding, integer width changes and sign extension | 1 |
| Integer multiply, float add, subtract and multiply | 2 |
| Loads and stores, and memory.copy, memory.fill and memory.init | 4 |
| Integer divide and remainder, float divide and square root, conversions and reinterpretations | 8 |

Where the register is silent the table makes the choices shown, with subtraction weighted as addition.
Wasmtime never charges `else` or `end`, and it charges 1 unit on every function entry whatever the table
says, because its translator starts each function's count at 1 (under 1 percent of the arithmetic
figure). memory.copy and memory.fill move bytes the register gives no rate for, so the bytes are counted
separately. memory.grow costs 1 unit, and the engine's zeroing of new pages is not charged, since the
register reserves memory before execution.

`host/src/bin/runtime.rs` checks its instruments before measuring.

- An empty function must cost exactly the entry charge, and 30 probes must each cost their family's
  weight plus their constant pushes, a drop where they leave a value, and the entry. They cover loads,
  stores, multiplies, float arithmetic, divides, square root, conversions and width changes, and
  memory.copy, memory.fill and memory.init with and without a charge of 1 unit per byte.
- A hand-written loop must cost exactly what its operators add up to, with and without byte charges.
- Every operator the module uses must appear in the table's explicit lists, and the configured table
  must charge it exactly that list's weight, so none falls to Wasmtime's default unseen. The speed build
  uses 94 kinds and the size build 96.
- The depth instrumentation must give the worked-out answer on a small module of four functions with
  different frame sizes, each called from the host on its own, with nested calls and a call through the
  table before a direct call. Calling each function alone pins down its frame, so frames paired with
  the wrong functions fail the check, and so does a missing restore after a call through the table.
  Both were tried and failed it.

Each workload then runs in three fresh instances, one weighted without byte charges, one with 1 unit per
byte moved (the difference is the bytes moved), and one of an instrumented copy that records call depth,
logical stack and function entries. All three results must equal revm built natively and the expected
result, which for a precompile call is go-ethereum's output with a successful inner call, and for its
baseline a successful call with no output.

Memory is the instance's linear memory after the workload, which only grows, so it is the peak. The
instrumented copy adds 1 to a depth counter on every function entry and restores the caller's values
after every call returns, and the host resets the counters after writing the inputs and before the
measured call. A function's frame is its parameters, its declared locals and its deepest operand stack,
as wasmparser's validator reports it, at 8 bytes per slot, since no value is wider than 64 bits. The
register says to charge locals and operand slots but gives no slot size, so 8 bytes is an assumption.
Frames are paired with functions in module order, which walrus follows when it parses the code section,
and each pairing's parameter count is checked.

Workloads run under OSAKA with a 16 million gas limit. Per-gas rates come from the difference between
the two larger sizes of each loop, so a call's fixed cost drops out. For arithmetic and hashing the two
smaller sizes must give the same rate within 1 percent, and they agree to the printed precision. The
gas a call could hold is a linear projection from that rate, given only for those two. A precompile is
judged on the whole call. Its incremental cost is the difference from sending the same input to an empty
account, which also contains the difference between a warm precompile and a cold account and the
copying of the output, so the incremental figure is least exact for the cheapest vectors.

## Measurements

| Workload, speed build | EVM gas | Units | Bytes moved | Memory, bytes | Frames |
| --- | --- | --- | --- | --- | --- |
| STOP only (the fixed cost of a call) | 21,000 | 133,306 | 26,932 | 1,441,792 | 11 |
| Arithmetic loop, 10,000 iterations | 471,005 | 26,363,926 | 27,003 | 1,441,792 | 11 |
| Arithmetic loop, 100,000 iterations | 4,521,005 | 262,433,926 | 27,003 | 1,441,792 | 11 |
| SSTORE to 500 fresh slots | 11,087,005 | 4,792,549 | 311,298 | 1,900,544 | 13 |
| KECCAK256 of 32 KiB, 100 times | 646,934 | 266,653,726 | 170,309 | 1,507,328 | 12 |
| KECCAK256 of 32 KiB, 250 times | 1,578,134 | 666,429,376 | 329,909 | 1,507,328 | 12 |
| EVM memory expanded to 2 MiB | 8,606,225 | 136,214 | 2,128,236 | 3,604,480 | 12 |
| Self-call chain, 512 levels asked for | 97,780 | 5,546,114 | 531,676 | 16,842,752 | 12 |
| Self-call chain, 64 KiB of EVM memory per level | 2,708,102 | 2,432,397 | 29,014,895 | 35,323,904 | 12 |

| Mix | Units per gas, speed build | Gas per call, projected | Units per gas, size build |
| --- | --- | --- | --- |
| Arithmetic | 58.29 (57.87 without the entry charge) | about 426,600 | 128.87 |
| KECCAK256 of 32 KiB | 429.31 | about 57,900 | 547.89 |
| SSTORE to fresh slots, in-memory database | 0.43 (0.37 between the smaller runs) | not projected | 0.74 |

| Precompile vector | Whole call, speed build | Share of a call | Whole call, size build | go-ethereum gas |
| --- | --- | --- | --- | --- |
| BLS12-381 pairing, 10 pairs | 403,516,243 | 1,614% | 502,918,245 | 363,700 |
| KZG point evaluation | 168,395,187 | 674% | 210,028,289 | 50,000 |
| BLS12-381 G1 multi-exponentiation, larger | 153,982,886 | 616% | 185,969,588 | 193,500 |
| BLS12-381 pairing, 2 pairs | 119,229,175 | 477% | 150,206,622 | 102,900 |
| BN254 pairing, 2 pairs | 77,318,480 | 309% | 101,020,371 | 113,000 |
| P-256 verification | 26,423,716 | 106% | 42,574,312 | 6,900 |
| BLS12-381 map to G2 | 22,719,741 | 91% | 28,735,134 | 23,800 |
| BLS12-381 G2 multi-exponentiation, multiple | 20,476,262 | 82% | 28,654,606 | 62,302 |
| ecrecover, valid key | 10,628,125 | 42.5% | 15,995,511 | 3,000 |

Each row stands for its first vector, and the logs list every one. In the size build all three map-to-G2
vectors and the multiple G2 multi-exponentiation vector also exceed a call, which with the 12 above
makes 16. The 31 vectors under budget in the speed build stay at or under 91 percent of a call. The
precompiles named come from go-ethereum's vectors, which cover 15 of the 18 precompiles, and SHA-256,
RIPEMD-160 and identity are not in this set.

Four readings of these numbers need care.

- The plain self-call chain stops between 256 and 512 levels, since asking for 512 or 1,024 gives
  identical results. Each nested call passes on 63/64 of the remaining gas, and the gas runs out at
  about 467 levels, before the EVM's 1,024-level limit, which no Osaka transaction can reach with this
  code. The chains that also expand memory nest less deeply and reach the 33.7 MiB peak.
- Byte moves are not priced, and how a build zeroes memory changes the result by orders of magnitude.
  The 64 KiB-per-level chain costs 2.4 million units in the speed build, which uses memory.fill and
  moves 29.0 million bytes, and 223 million in the size build, which zeroes memory in a loop of priced
  operators. At 1 unit per byte the speed build's chain would come to about 31 million units and exceed
  a call. Expanding EVM memory to 2 MiB costs 136,214 units in the speed build and 38.0 million in the
  size build.
- SSTORE is cheap here because the database is in memory. Against GroveDB through host calls each write
  would add its own cost, which this measurement does not include.
- The memory peak is the largest seen in these workloads. Other mixes of nesting and memory could go
  higher, and no workload approached 128 MiB.

## What this does not show

- The weights and limits are provisional, and DashVM's own instrumentation, which does not exist yet,
  may charge differently from Wasmtime's fuel. The table's choices for operators the register does not
  name, the entry charge and the unpriced byte moves all shift the totals.
- The figures are for revm 43.0.3 as built here, with pure-Rust cryptography. A different EVM
  implementation, an ahead-of-time translation from EVM to WebAssembly, or native host functions for
  hashing and curve arithmetic could change them a great deal, and none was tried.
- The workloads are synthetic and measure arithmetic, hashing, storage, memory and precompiles
  separately. A real contract mixes them along with calls into GroveDB that are not modeled.
- The 8-byte slot is an assumption, and the logical stack figure scales with it. Even at 16 bytes per
  slot the deepest stack would use about 1 percent of 1 MiB.
- Wasmtime 51.0.1 is a current release, not DashVM's pin. Fuel counts operators, so the figures repeat
  exactly under this directory's pinned container build, and `reproduce.sh` requires both run-time logs
  to match the committed ones byte for byte. Continuous integration repeats that on a second machine.

## Corrections after independent checking

Independent checking of the first version found errors that changed figures and the scope of the
conclusions, and every one is corrected above.

- The depth counters were reset before the two allocation calls that precede each measured call rather
  than after them, so every depth, stack and entry figure included two finished calls. The reset now
  happens immediately before the measured call, and a fixture with known answers checks the
  instrumentation.
- The run-time checks did not look at a precompile call's inner result. Every precompile call and
  baseline now has to return its expected output.
- Fuel-read errors and reversed differences could have turned into zeros. They now stop the run or fail
  a check.
- The cost table was checked on one loop, which a wrong weight for a family the loop never ran could
  have passed. One-operator probes now cover each family, and an inventory check requires every operator
  the module uses to have an explicit weight. memory.init now costs 4 like memory.copy.
- The conclusions were stated for revm in general and from the speed build alone, and they said an EVM
  guest could serve only light transactions, which overstated them. They are now scoped to the workloads
  tested, give both builds, and separate what native host functions could address from what they could
  not.
- The storage projection extended far past the largest run and is no longer given, and every per-gas
  projection is labeled as one.
- A chain of calls that each expand memory was added, which raised the memory peak from 16.06 MiB to
  33.7 MiB.
- A second check of the corrected version found that the depth fixture could not tell two frames apart
  or catch a missing restore after a call through the table, that the inventory confirmed each
  operator was listed but not that the table charged it the listed weight, and that this file gave the
  new peak in decimal megabytes as mebibytes. The fixture and the inventory now catch those cases, and
  the figure is corrected.
