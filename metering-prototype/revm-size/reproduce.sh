#!/bin/bash
# Reproduce the measurement from a fresh copy of this directory. Every step must succeed, and the
# script stops at the first one that does not, so a later step cannot mask an earlier failure.
# The copy goes under ~/.cache because Colima on macOS shares only paths under the home directory.
# It fetches and checks the go-ethereum test vectors, builds in the pinned image, checks both module
# hashes, and counts both modules with the independent decoder, whose output must equal the committed
# counts. The run-time logs, which hold only deterministic counts, must equal the committed logs.
# It needs Docker, curl, Python 3 and shasum. On Linux the container writes as root, so removing the
# copy afterward may need sudo.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$HOME/.cache"
dir="$(mktemp -d "$HOME/.cache/revm-size-repro.XXXXXX")"
cp -R "$here/." "$dir"
cd "$dir"
bash fetch_vectors.sh
mkdir -p out
docker build -q -t revm-size:pinned .
docker volume create revm_size_target >/dev/null
docker run --rm -v "$PWD":/work -v revm_size_target:/target -e CARGO_HOME=/work/cargo-home \
  -e CARGO_TARGET_DIR=/target revm-size:pinned /work/run_all.sh
(cd out && shasum -a 256 --strict -c ../results/modules.sha256)
for level in O3 Oz; do
  python3 -I count_ops.py "out/revm_guest_$level.wasm" > "out/count_ops_$level.json"
  cat "out/count_ops_$level.json"
  diff "out/count_ops_$level.json" "results/count_ops_$level.json"
  diff "out/runtime_$level.log" "results/runtime_$level.log"
done
echo "REPRODUCED in $dir"
