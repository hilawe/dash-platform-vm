"""Select precompile test vectors from go-ethereum's published test data, by a fixed rule.

go-ethereum implements the precompiles independently of revm, in Go, so its expected outputs are an
oracle that does not share code with the module under test. The rule is fixed in advance so the choice
of vectors does not depend on the results. From each file, take the first three entries with a
nonempty expected output and an input of at most 4,096 bytes, and, where the file has one, the first
entry whose expected output is empty (an input the precompile answers with no output).

Usage: python3 -I select_vectors.py VECTOR_DIR OUTPUT
VECTOR_DIR holds the JSON files from core/vm/testdata/precompiles at the commit named in its
SOURCE_COMMIT file.
"""

import json
import os
import sys

ADDRESSES = [
    ("ecRecover", 0x01),
    ("modexp_eip7883", 0x05),
    ("bn256Add", 0x06),
    ("bn256ScalarMul", 0x07),
    ("bn256Pairing", 0x08),
    ("blake2F", 0x09),
    ("pointEvaluation", 0x0A),
    ("blsG1Add", 0x0B),
    ("blsG1MultiExp", 0x0C),
    ("blsG2Add", 0x0D),
    ("blsG2MultiExp", 0x0E),
    ("blsPairing", 0x0F),
    ("blsMapG1", 0x10),
    ("blsMapG2", 0x11),
    ("p256Verify", 0x100),
]


def main(vector_dir, output):
    commit = open(os.path.join(vector_dir, "SOURCE_COMMIT")).read().strip()
    lines = [
        f"# go-ethereum {commit}, core/vm/testdata/precompiles, selected by select_vectors.py",
        "# address file name expected-output-hex input-hex, with - for empty",
    ]
    for name, address in ADDRESSES:
        entries = json.load(open(os.path.join(vector_dir, name + ".json")))
        valid = [e for e in entries if e["Expected"] and len(e["Input"]) // 2 <= 4096][:3]
        empty = [e for e in entries if not e["Expected"]][:1]
        if not valid:
            raise SystemExit(f"{name}: no entry meets the rule")
        for e in valid + empty:
            label = e["Name"].replace(" ", "_")
            lines.append(f"{address:#x} {name} {label} {e['Expected'] or '-'} {e['Input'] or '-'}")
    with open(output, "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{len(lines) - 2} vectors written to {output}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
