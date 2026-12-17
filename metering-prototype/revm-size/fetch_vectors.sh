#!/bin/bash
# Fetch go-ethereum's precompile test vectors at a pinned commit, check each file against the SHA-256
# recorded in vectors.sha256, select the vectors the hosts use, check the hashes of the selection
# (vectors.txt) and of its gas prices (vectors_gas.txt) too, and only then put them in place. Earlier
# copies are removed first, and the new ones arrive by renames within this directory, so a failed or
# interrupted run leaves nothing a later build could use. go-ethereum's library code and test data are LGPL-3.0, so the files are fetched at
# build time and not kept in this Apache-2.0 repository.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
commit=6d3db943b561b39ee09c654c0d3c877d68a796b1
manifest="$here/vectors.sha256"
rm -f "$here/vectors.txt" "$here/vectors.txt.tmp" "$here/vectors_gas.txt" "$here/vectors_gas.txt.tmp"

# One strict reading of the manifest serves both the downloads and the checks. Every line that is not
# a comment must be a hash and a name, and there must be fifteen distinct source files, one selection
# and one list of gas prices.
entry='^[0-9a-f]{64}  ([A-Za-z0-9_]+\.json|vectors\.txt|vectors_gas\.txt)$'
if grep -v '^#' "$manifest" | grep -Evq "$entry"; then
  echo "vectors.sha256 has a malformed line" >&2
  exit 1
fi
sources="$(grep -E '^[0-9a-f]{64}  [A-Za-z0-9_]+\.json$' "$manifest")"
selection="$(grep -E '^[0-9a-f]{64}  vectors\.txt$' "$manifest")"
gas="$(grep -E '^[0-9a-f]{64}  vectors_gas\.txt$' "$manifest")"
if [ "$(printf '%s\n' "$sources" | awk '{print $2}' | sort -u | wc -l | tr -d ' ')" != 15 ] \
   || [ "$(printf '%s\n' "$sources" | wc -l | tr -d ' ')" != 15 ] \
   || [ "$(printf '%s\n' "$selection" | wc -l | tr -d ' ')" != 1 ] \
   || [ "$(printf '%s\n' "$gas" | wc -l | tr -d ' ')" != 1 ]; then
  echo "vectors.sha256 must list fifteen distinct source files, one selection and one gas list" >&2
  exit 1
fi

src="$(mktemp -d)"
trap 'rm -rf "${src:?}"; rm -f "$here/vectors.txt.tmp" "$here/vectors_gas.txt.tmp"' EXIT
echo "$commit" > "$src/SOURCE_COMMIT"
for name in $(printf '%s\n' "$sources" | awk '{print $2}'); do
  curl -sfL -o "$src/$name" \
    "https://raw.githubusercontent.com/ethereum/go-ethereum/$commit/core/vm/testdata/precompiles/$name"
done
(cd "$src" && printf '%s\n' "$sources" | shasum -a 256 --strict -c -)
python3 -I "$here/select_vectors.py" "$src" "$src/vectors.txt" "$src/vectors_gas.txt"
(cd "$src" && printf '%s\n%s\n' "$selection" "$gas" | shasum -a 256 --strict -c -)
cp "$src/vectors.txt" "$here/vectors.txt.tmp"
cp "$src/vectors_gas.txt" "$here/vectors_gas.txt.tmp"
mv "$here/vectors.txt.tmp" "$here/vectors.txt"
mv "$here/vectors_gas.txt.tmp" "$here/vectors_gas.txt"
