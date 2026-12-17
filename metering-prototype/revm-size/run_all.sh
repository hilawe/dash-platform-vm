#!/bin/bash
# Build the guest at two optimization levels and the host, then measure both modules for size and at
# run time. Any build failure stops the script, and it exits nonzero if any measurement fails.
set -euo pipefail
mkdir -p /work/out
cd /work/guest
for level in 3 z; do
  rm -f /work/out/revm_guest_O$level.wasm
  CARGO_PROFILE_RELEASE_OPT_LEVEL=$level cargo build --locked --release \
    --target wasm32-unknown-unknown --message-format short 2>&1 \
    | awk '!/^ *(Compiling|Downloaded|Downloading)/'
  cp /target/wasm32-unknown-unknown/release/revm_guest.wasm /work/out/revm_guest_O$level.wasm
done
cd /work/host
cargo build --locked --release --message-format short 2>&1 \
  | awk '!/^ *(Compiling|Downloaded|Downloading)/'
rustc --version > /work/out/toolchain.txt
status=0
for level in 3 z; do
  echo "=== revm_guest_O$level.wasm"
  /target/release/revm-size-host /work/out/revm_guest_O$level.wasm || status=1
done
for level in 3 z; do
  echo "=== run time, revm_guest_O$level.wasm"
  /target/release/runtime /work/out/revm_guest_O$level.wasm > /work/out/runtime_O$level.log || status=1
  cat /work/out/runtime_O$level.log
done
echo "RUN-ALL-DONE status $status"
exit $status
