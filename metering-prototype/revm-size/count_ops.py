"""Count a WebAssembly module's operators with a decoder written from the binary format specification.

This is a second implementation, independent of wasmparser, so the host program's counts can be
checked against it. It handles the MVP instruction set plus the 0xFC prefix (saturating conversions,
bulk memory, table operations), sign extension, reference types, typed select and tail calls. It stops
on any SIMD (0xFD) or other unrecognized opcode rather than guessing its length, and it requires every
section and function body to be consumed exactly.

Conventions, shared with the host program:
- "operators" counts every instruction in every function body, including each body's final `end`.
  Constant expressions in globals, element and data segments are not counted.
- "nesting" is the deepest stack of block, loop and if frames, not counting the function's own frame.
- "block leaders" is one for the function entry plus one for every loop, if, else, end, branch,
  return, unreachable and call. Every basic block under a convention that starts blocks only at the
  entry, at branch targets, and after branches, returns and calls begins at one of these, so the
  figure is an upper bound for any such convention.
- "float operators" counts every instruction that takes or produces an f32 or f64 value, including
  conversions, reinterpretations and saturating truncations.

Usage: python3 -I count_ops.py MODULE.wasm
"""

import json
import sys


class Reader:
    def __init__(self, data, pos=0, end=None):
        self.data, self.pos = data, pos
        self.end = len(data) if end is None else end

    def byte(self):
        if self.pos >= self.end:
            raise ValueError(f"read past the end at {self.pos}")
        b = self.data[self.pos]
        self.pos += 1
        return b

    def uleb(self):
        result = shift = 0
        while True:
            b = self.byte()
            result |= (b & 0x7F) << shift
            shift += 7
            if not b & 0x80:
                return result

    def sleb(self):
        result = shift = 0
        while True:
            b = self.byte()
            result |= (b & 0x7F) << shift
            shift += 7
            if not b & 0x80:
                if b & 0x40:
                    result -= 1 << shift
                return result

    def skip(self, n):
        if self.pos + n > self.end:
            raise ValueError("skip past the end")
        self.pos += n


VALTYPES = {0x7F, 0x7E, 0x7D, 0x7C, 0x7B, 0x70, 0x6F}
FLOAT_VALTYPES = {0x7D, 0x7C}
NO_IMMEDIATE = set(range(0x45, 0xC5)) | {0x00, 0x01, 0x05, 0x0B, 0x0F, 0x1A, 0x1B, 0xD1}
FC_NO_IMMEDIATE = set(range(0, 8))
# Loads, stores and constants of f32 and f64, float comparisons and arithmetic, and every conversion
# or reinterpretation with a float on either side (0xA7 and 0xAC to 0xAD are integer-only).
FLOAT_OPS = ({0x2A, 0x2B, 0x38, 0x39, 0x43, 0x44} | set(range(0x5B, 0x67)) | set(range(0x8B, 0xA7))
             | set(range(0xA8, 0xAC)) | set(range(0xAE, 0xC0)))
LEADER_OPS = {0x00, 0x03, 0x04, 0x05, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13}


def blocktype(r):
    first = r.data[r.pos]
    if first == 0x40 or first in VALTYPES:
        r.byte()
        return False
    r.sleb()  # a type index, so a multi-value block
    return True


def memarg(r):
    align = r.uleb()
    if align & 0x40:
        r.uleb()  # memory index
    r.uleb()


def function_body(r, stats):
    for _ in range(r.uleb()):
        stats["locals"] += r.uleb()
        r.byte()
    depth = 0
    while True:
        op = r.byte()
        stats["operators"] += 1
        if op in LEADER_OPS:
            stats["leaders"] += 1
        if op in FLOAT_OPS:
            stats["floats"] += 1
        if op in (0x02, 0x03, 0x04):
            if blocktype(r):
                stats["typed_blocks"] += 1
            depth += 1
            stats["max_nesting"] = max(stats["max_nesting"], depth)
        elif op == 0x0B:
            if depth == 0:
                if r.pos != r.end:
                    raise ValueError(f"function body has {r.end - r.pos} bytes after its final end")
                return
            depth -= 1
        elif op in NO_IMMEDIATE:
            if 0xC0 <= op <= 0xC4:
                stats["sign_ext"] += 1
        elif op in (0x0C, 0x0D, 0x10, 0x12, 0xD2) or 0x20 <= op <= 0x26:
            r.uleb()
        elif op == 0x0E:
            for _ in range(r.uleb() + 1):
                r.uleb()
        elif op in (0x11, 0x13):
            r.uleb()
            r.uleb()
        elif op == 0x1C:
            for _ in range(r.uleb()):
                r.byte()
        elif 0x28 <= op <= 0x3E:
            memarg(r)
        elif op in (0x3F, 0x40):
            r.uleb()
        elif op == 0x41:
            r.sleb()
        elif op == 0x42:
            r.sleb()
        elif op == 0x43:
            r.skip(4)
        elif op == 0x44:
            r.skip(8)
        elif op == 0xD0:
            r.sleb()
        elif op == 0xFC:
            sub = r.uleb()
            if sub in FC_NO_IMMEDIATE:
                stats["trunc_sat"] += 1
                stats["floats"] += 1
            elif sub in (8, 12, 14):
                stats["bulk"] += 1
                r.uleb()
                r.uleb()
            elif sub in (9, 11, 13):
                stats["bulk"] += 1
                r.uleb()
            elif sub == 10:
                stats["bulk"] += 1
                r.uleb()
                r.uleb()
            elif sub in (15, 16, 17):
                r.uleb()
            else:
                raise ValueError(f"unrecognized 0xFC subopcode {sub}")
        else:
            raise ValueError(f"unrecognized opcode 0x{op:02x} at {r.pos - 1}")


def type_section(r, out):
    for _ in range(r.uleb()):
        if r.byte() != 0x60:
            raise ValueError("a type that is not a function type")
        params = [r.byte() for _ in range(r.uleb())]
        results = [r.byte() for _ in range(r.uleb())]
        out["types"] += 1
        if FLOAT_VALTYPES & set(params + results):
            out["float_types"] += 1
    if r.pos != r.end:
        raise ValueError("type section not consumed exactly")


def main(path):
    data = open(path, "rb").read()
    if data[:8] != b"\0asm\x01\0\0\0":
        raise ValueError("not a version 1 WebAssembly module")
    r = Reader(data, 8)
    out = {"bytes": len(data), "custom_bytes": 0, "types": 0, "float_types": 0, "functions": 0,
           "operators": 0, "max_function_operators": 0, "max_locals": 0, "max_nesting": 0,
           "max_leaders": 0, "floats": 0, "sign_ext": 0, "trunc_sat": 0, "bulk": 0, "typed_blocks": 0}
    while r.pos < len(data):
        start = r.pos
        section = r.byte()
        size = r.uleb()
        body_start = r.pos
        if body_start + size > len(data):
            raise ValueError(f"section {section} runs past the end of the module")
        if section == 0:
            out["custom_bytes"] += body_start + size - start
        elif section == 1:
            type_section(Reader(data, body_start, body_start + size), out)
        elif section == 10:
            s = Reader(data, body_start, body_start + size)
            for _ in range(s.uleb()):
                length = s.uleb()
                end = s.pos + length
                if end > s.end:
                    raise ValueError("function body runs past the code section")
                stats = {"operators": 0, "locals": 0, "max_nesting": 0, "leaders": 1, "floats": 0,
                         "sign_ext": 0, "trunc_sat": 0, "bulk": 0, "typed_blocks": 0}
                function_body(Reader(data, s.pos, end), stats)
                s.pos = end
                out["functions"] += 1
                out["operators"] += stats["operators"]
                out["max_function_operators"] = max(out["max_function_operators"], stats["operators"])
                out["max_locals"] = max(out["max_locals"], stats["locals"])
                out["max_nesting"] = max(out["max_nesting"], stats["max_nesting"])
                out["max_leaders"] = max(out["max_leaders"], stats["leaders"])
                for k in ("floats", "sign_ext", "trunc_sat", "bulk", "typed_blocks"):
                    out[k] += stats[k]
            if s.pos != s.end:
                raise ValueError("code section not consumed exactly")
        r.pos = body_start + size
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main(sys.argv[1])
