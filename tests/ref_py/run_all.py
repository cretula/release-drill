# SPDX-License-Identifier: AGPL-3.0-only
# Independent reference for the drill package: FNV-1a 32 in Python
# (standard library only, Python 3.9+), against tests/vectors.txt.

import pathlib
import sys


def fnv1a32(data: bytes) -> int:
    h = 0x811C9DC5
    for b in data:
        h ^= b
        h = (h * 0x01000193) & 0xFFFFFFFF
    return h


def main() -> int:
    path = pathlib.Path(__file__).resolve().parent.parent / "vectors.txt"
    n = 0
    for line in path.read_text(encoding="ascii").splitlines():
        if not line or line.startswith("#"):
            continue
        text, want = line.split(" ")
        data = b"" if text == "-" else text.encode("ascii")
        got = fnv1a32(data)
        if got != int(want, 16):
            print(f"FAIL {text!r}: {got:08x}, expected {want}")
            return 1
        n += 1
    if n != 3:
        print(f"FAIL: {n} vectors, expected 3")
        return 1
    print(f"ref-py ok: {n} vectors")
    return 0


if __name__ == "__main__":
    sys.exit(main())
