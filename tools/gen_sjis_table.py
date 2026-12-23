#!/usr/bin/env python3
"""Generates src/shiftjis_table.bin: Unicode -> Shift-JIS (CP932) for all
double-byte characters, as sorted (u16 unicode, u16 sjis) little-endian pairs.

Usage: python tools/gen_sjis_table.py
"""
from pathlib import Path

best = {}
for lead in list(range(0x81, 0xA0)) + list(range(0xE0, 0xFD)):
    for trail in range(0x40, 0xFD):
        if trail == 0x7F:
            continue
        try:
            ch = bytes([lead, trail]).decode("cp932")
        except UnicodeDecodeError:
            continue
        if len(ch) != 1 or ord(ch) >= 0x10000:
            continue
        sjis = (lead << 8) | trail
        u = ord(ch)
        # Prefer the lowest code (the JIS X 0208 one over NEC/IBM duplicates)
        if u not in best or sjis < best[u]:
            best[u] = sjis

out = bytearray()
for u in sorted(best):
    out += u.to_bytes(2, "little") + best[u].to_bytes(2, "little")
(Path(__file__).resolve().parent.parent / "src/shiftjis_table.bin").write_bytes(out)
print(len(best), "entries,", len(out), "bytes")
