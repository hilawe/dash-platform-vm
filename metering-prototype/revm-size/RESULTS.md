# revm against the provisional DashVM admission limits

STATUS, 2026-12-16. Under D-38 this repository is independent evidence for the DashVM plan, mapped in
`docs/DASHVM_CROSSWALK.md`. This directory runs the test that decision D-39 names as its falsifier, a
full EVM interpreter measured against DashVM's admission limits. Those limits are the "Provisional
measurement starting values" of the DashVM shared allocation register, dashpay/platform#4626 comment
5637748712 (2026-09-11), which the plan calls provisional starting proposals with no production
constant finalized. The corrections made after independent checking are listed at the end.

## Result

revm 43.0.3, built for wasm32-unknown-unknown with its pure-Rust precompile backends, falls within
every limit in the register that can be checked on a module before it runs. That holds for a speed
build (opt-level 3) and a size build (opt-level z). The largest measured share is 27.3 percent, the
speed build's total of decoded operators. The largest share of all is 28.9 percent, an upper bound on
the basic blocks in one function, which no count under the conventions described below can exceed.
Both modules compiled under Wasmtime 51.0.1 with Cranelift, NaN canonicalization on and SIMD off. Run
there, each passed all 55 execution checks. Fifty of them compare with values taken from outside revm,
namely go-ethereum's test vectors, hashes computed without an EVM and the anchor program's known
results.

What was measured is the revm interpreter as configured here, with the hardfork chosen at run time,
called through an in-memory test harness. A production EVM guest would add host calls for GroveDB
storage, an ABI the plan has not fixed, and transaction handling this harness does not exercise, so it
would be somewhat larger. For D-39 the result moves the size question from reasoned to measured against
provisional values. It leaves the other open items in D-39 (a wallet gateway, proof translation,
Keccak cost, a second metering layer) where they were.

## Measurements

| Register limit | Speed build (O3) | Size build (Oz) | Limit | Largest share |
| --- | --- | --- | --- | --- |
| Canonical WebAssembly per version | 1,287,351 bytes | 680,132 bytes | 16 MiB | 7.7% |
| Decoded operators, all function bodies | 546,127 | 267,703 | 2,000,000 | 27.3% |
| Operators in one function | 24,870 | 5,247 | 100,000 | 24.9% |
| Basic blocks in one function, upper bound | 1,183 | 515 | 4,096 | 28.9% |
| Structural nesting | 45 | 35 | 512 | 8.8% |
| Functions | 1,005 | 2,823 | 50,000 | 5.6% |
| Types | 41 | 62 | 10,000 | 0.6% |
| Parameters in one function | 15 | 15 | 128 | 11.7% |
| Parameters plus locals in one function | 146 | 133 | 1,024 | 14.3% |
| Exports | 3 | 3 | 1,024 | 0.3% |
| Function table entries | 397 | 444 | 65,536 | 0.7% |
| Declared initial memory | 1.06 MiB | 1.06 MiB | 16 MiB proposed | 6.6% |

The register defines neither a decoded operator nor a basic block, so the counts follow stated
conventions, the same in both decoders.

- Decoded operators are every instruction in every function body, each body's final `end` included.
  The handful of operators in constant expressions (globals, element and data segments) are not.
- Nesting is the deepest stack of block, loop and if frames, not counting the function's own frame.
- The basic-block figure counts block leaders, one for the function entry and one for every loop, if,
  else, end, branch, return, unreachable and call. Any convention that starts blocks only at the
  entry, at branch targets, and after branches, returns and calls gives at most this many.

Two decoders produced the counts. The host program uses wasmparser 0.264.0 and classifies operators by
their wasmparser names. `count_ops.py` decodes the binary format directly and classifies by opcode. Both
were written by the same author and share the conventions above, so their agreement checks the
decoding and not the conventions. They agree on every figure both report, which covers module bytes,
types, functions, total and per-function operators, locals, nesting, block leaders, float operators,
sign extension and bulk memory. Parameters, exports and the memory and table shape come from the host
program alone.

Both modules declare one 32-bit, unshared memory of 17 pages with no declared maximum, so the
register's 128 MiB ceiling would rest on the host and is not tested here. Each has one fixed-size table
of function references. Neither has imports, custom sections or SIMD operators. The speed build has no
float operators. The size build has four (two `i32.reinterpret_f32` and two `i64.reinterpret_f64`) and
two function types with a float value. The plan admits scalar floats with NaN canonicalization, so
these are not a limit question. The plan does not define the canonical encoding, and with no custom
sections to strip, the sizes above are the modules as built.

At the register's candidate deployment price, which it calls unbenchmarked (100,000 credits, plus 20
per canonical byte and 5 per decoded operator), validating the speed build would cost 28,577,655
credits, about 0.00029 DASH, and the size build 15,041,155 credits, about 0.00015 DASH.

## Execution

The host instantiates each module under Wasmtime with fuel metering and calls it through two exports,
`guest_alloc` and `evm_run`. Every check asserts the expected status and the expected output bytes, and
also that the result equals the same Rust function built natively. The native build uses the same
features, so that comparison shows the WebAssembly build behaves like its native twin, not that revm is
right. The expected values carry that.

- An anchor program stores 42 in slot 1 and reads it back, hashes zero bytes with Keccak-256, and sums
  1 to 100 in a loop. Under FRONTIER, CANCUN and OSAKA it returned 42, the Keccak-256 of empty input and
  5050.
- A STOP-only program under OSAKA is a control for the cost of a call. It used 65,342 fuel against the
  anchor's 249,380 in the speed build (26 percent), and 109,931 against 547,263 in the size build (20
  percent). The anchor program is too small to estimate how much EVM gas fits in one invocation.
- 43 precompile calls under OSAKA use go-ethereum's published test vectors (commit 6d3db94,
  core/vm/testdata/precompiles), chosen by the fixed rule in `select_vectors.py`. go-ethereum
  implements the precompiles separately, in Go. Its test data is LGPL-3.0, so `fetch_vectors.sh`
  downloads it at build time and checks every file, and the selection, against `vectors.sha256`
  rather than keeping a copy here. The vectors cover ecrecover,
  modexp, BN254 addition, multiplication and pairing, BLAKE2 compression, KZG point evaluation, all
  seven BLS12-381 operations and P-256 verification, including an invalid ecrecover key and an invalid
  P-256 signature, both of which go-ethereum expects to answer with empty output.
- SHA-256 and RIPEMD-160 of empty input and the identity precompile check against values computed
  without any EVM.
- Three activation controls call a precompile before and after its hardfork. A valid KZG proof gets
  empty output under SHANGHAI, where the address is an empty account, and the verified result under
  CANCUN. A valid P-256 signature gets empty output under PRAGUE. Together with the valid-input
  vectors, this shows both precompiles are present and working in the pure-Rust build, where revm
  verifies KZG proofs through arkworks.
- KZG point evaluation refuses a malformed 191-byte input, and refuses the valid proof with the claimed
  value y altered in its last byte, which no longer satisfies the pairing equation. So it does more
  than check the input length.

## What this does not show

- The limits are starting proposals. Final values and the admitted feature set are open in the plan
  (allocations A05 and A06), and a lower final value could change the result.
- The modules use bulk-memory operators (1,667 in O3, 2,550 in Oz) and sign extension (10 and 25),
  both among Rust 1.100.1's default target features for wasm32-unknown-unknown. The register does not
  yet say whether either is admitted. If one is not, the standard library would have to be rebuilt
  without it, which was not tried.
- Taking the hardfork at run time keeps every hardfork's instruction table and precompiles reachable,
  which the activation controls exercise. The harness still fixes the caller, the target and a plain
  call transaction, and its in-memory database cannot fail, so link-time optimization may remove
  database error handling, top-level contract creation and typed-transaction paths that a production
  guest would keep. How much that adds was not measured.
- The 64 MiB cap on instrumented bytes applies to DashVM's own instrumentation, which does not exist
  yet. Wasmtime's compiled output for the speed build was 2.46 MiB, and 2.84 MiB with its fuel
  instrumentation. That is a related figure, not the same one.
- This file covers limits checked before a module runs. The run-time limits (25 million compute units
  per invocation, 128 MiB of memory, a 1 MiB logical stack and 512 frames) are measured in
  `RUNTIME.md`.
- State lives in an in-memory database. A DashVM EVM guest would read and write GroveDB through host
  calls, as D-03 did on CosmWasm, under an ABI the plan has not fixed (A07).
- Wasmtime 51.0.1 is a current release, not DashVM's pin, which is open (A04). Compile times in the
  final log (0.59 s and 0.34 s without fuel, on a four-core Linux VM) differ from run to run and are
  indicative only.

## Inputs

| Input | Value |
| --- | --- |
| revm | 43.0.3, default features off, so k256 and arkworks replace the secp256k1, blst and c-kzg C libraries, KZG included |
| Wasmtime | 51.0.1, Cranelift, NaN canonicalization on, SIMD, relaxed SIMD, threads, memory64 and multi-memory off |
| wasmparser | 0.264.0 |
| Rust | 1.100.1, image rust@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85, pinned in `Dockerfile` |
| Guest build | LTO, one codegen unit, panic abort, symbols stripped, release profile, locked dependencies |
| Test vectors | go-ethereum 6d3db943b561b39ee09c654c0d3c877d68a796b1, fetched by `fetch_vectors.sh`, checked against `vectors.sha256`, selected by `select_vectors.py` |
| Modules | SHA-256 in `results/modules.sha256` |

## Review and rework

Independent checking of earlier versions found no error in the size, operator or structure counts,
and a rebuild from a frozen copy reproduced both module hashes. It changed the evidence in these ways.

- Both decoders had left out float conversions and reinterpretations, so the claim that neither module
  contains float operators was false for the size build. Both now count them.
- The basic-block figures were called bounds but were not, since a convention that splits blocks at
  calls exceeded the old upper figure in one function. The leader count replaces them.
- Most precompile checks compared only with native revm, never asserted the inner call's status, and
  could pass on matching failures. The P-256 case could not tell a working precompile from an empty
  account, and a malformed KZG input could not show a valid proof is accepted. Every check now asserts
  status and output, the go-ethereum vectors replace most hand-made inputs, and the activation controls
  settle presence.
- `run_all.sh` hid build failures and failing measurements. It now stops on a failed build and exits
  nonzero when a measurement fails. The image is pinned by digest and builds are locked.
- The first version said a call's fuel was mostly setup. The STOP-only control measures it.
- The Python decoder accepted bytes after a function body's end and sections running past the module,
  and the host counted custom-section headers from a recomputed size. Both are fixed.
- The reproduction steps ran one after another, so a late success could hide an early failure. They
  are now one script that stops at the first failure.
- An error while instantiating or running a module ended the run as one that could not start, hiding
  any checks already failed. It now counts as a failed check.
- Nothing showed that KZG verification does more than check the input length. A correctly sized proof
  with an altered value must now be refused.
- The vector fetch could leave a stale or unverified selection in place, the checksum checks skipped
  malformed lines, and the reproduction printed the independent counts without comparing them. The
  fetch now reads one strictly validated manifest for both its downloads and its checks, removes any
  earlier selection and installs a new one only after its hash checks, every checksum check is strict,
  and the counts must equal the committed ones.

The first run (`results/run_first_gas_limit_defect.log`) refused every OSAKA call before execution,
natively as well. The log did not keep the refusal text. revm's source caps an Osaka transaction's gas
at 2^24 (EIP-7825) and the harness asked for 30 million, and the next run passed after the limit was
lowered to 16 million, which supports that cause without proving it. `results/run_before_review.log` is
the run of the first checked version, and `results/run_final.log` is a fresh reproduction from this
directory.

## Reproducing

    bash metering-prototype/revm-size/reproduce.sh

It needs Docker, curl, Python 3 and shasum. It copies this directory to a fresh directory under
`~/.cache` (Colima on macOS shares only paths under the home directory), fetches and checks the test
vectors, builds the pinned image, runs `run_all.sh`, checks both module hashes against
`results/modules.sha256`, and runs `count_ops.py` on both modules, whose output must equal the
committed counts in `results/`. It stops at the first step that fails. On Linux the container writes
as root, so removing the copy afterward may need sudo. Continuous integration runs the same script
on a 64-bit Arm Linux runner, the architecture the recorded hashes were built on. `run_all.sh` exits 0
only when both measurements pass. The host exits 0 when every check holds, 1 when a check fails
(including a module Wasmtime refuses or that fails while running) and 2 when the program cannot start
its work.
