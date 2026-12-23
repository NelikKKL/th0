#!/usr/bin/env python3
"""Generates the bitmap font data in src/platform/x86real/pc98/ (font16.bin, font8.bin).

The original game reads glyphs from the PC-98's CG ROM, which can't be
redistributed. As a stand-in, the glyphs are rasterized from Noto Sans CJK JP
(SIL Open Font License 1.1, see THIRD_PARTY.md) at 16 pixels.

Usage: python tools/gen_font.py <dir with NotoSansCJK-Medium.ttc and -Regular.ttc> [--preview out.png]
Requires: Pillow

 * font16.bin: JIS X 0208 rows 0x21..0x7E x cells 0x21..0x7E, 16 rows of 2
   bytes (left half, right half; MSB = leftmost dot) = 32 bytes per glyph.
   Rows 0x29..0x2B (halfwidth glyphs) and 0x76..0x77 (gaiji RAM) are empty.
 * font8.bin: Shift-JIS single bytes 0x00..0xFF, 16 rows of 1 byte each.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

font_dir = Path(sys.argv[1])
preview = sys.argv[sys.argv.index("--preview") + 1] if "--preview" in sys.argv else None
out_dir = Path(__file__).resolve().parent.parent / "src/platform/x86real/pc98"

KANJI = ImageFont.truetype(str(font_dir / "NotoSansCJK-Medium.ttc"), 15, index=0)   # Noto Sans CJK JP
MONO = ImageFont.truetype(str(font_dir / "NotoSansCJK-Regular.ttc"), 16, index=5)   # Noto Sans Mono CJK JP
THRESHOLD = 90


def jis_to_char(row, cell):
    """JIS X 0208 -> Unicode via Shift-JIS (cp932)."""
    c1, c2 = row, cell
    if row & 1:
        s2 = c2 + (0x1F if c2 < 0x60 else 0x20)
    else:
        s2 = c2 + 0x7E
    s1 = ((c1 - 0x21) >> 1) + (0x81 if c1 < 0x5F else 0xC1)
    try:
        return bytes([s1, s2]).decode("shift_jis")
    except UnicodeDecodeError:
        return None


def render(ch, font, w, h, baseline, x=0):
    img = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(img)
    d.fontmode = "L"
    d.text((x, baseline), ch, font=font, fill=255, anchor="ls")
    return img.point(lambda v: 255 if v > THRESHOLD else 0)


def rows16(img):
    out = bytearray()
    for y in range(16):
        bits = 0
        for x in range(16):
            bits = (bits << 1) | (1 if img.getpixel((x, y)) else 0)
        out += bytes([bits >> 8, bits & 0xFF])
    return out


def rows8(img):
    out = bytearray()
    for y in range(16):
        bits = 0
        for x in range(8):
            bits = (bits << 1) | (1 if img.getpixel((x, y)) else 0)
        out.append(bits)
    return out


font16 = bytearray()
count = 0
for row in range(0x21, 0x7F):
    for cell in range(0x21, 0x7F):
        ch = None
        if row not in (0x29, 0x2A, 0x2B, 0x76, 0x77):
            ch = jis_to_char(row, cell)
        if ch is None or ch.isspace():
            font16 += bytes(32)
            continue
        font16 += rows16(render(ch, KANJI, 16, 16, 14))
        count += 1
(out_dir / "font16.bin").write_bytes(font16)

font8 = bytearray()
for b in range(256):
    ch = None
    if 0x21 <= b <= 0x7E:
        ch = chr(b)
        if b == 0x5C:
            ch = "\u00a5"  # JIS X 0201: yen sign
        elif b == 0x7E:
            ch = "\u203e"  # overline
    elif 0xA1 <= b <= 0xDF:
        ch = chr(0xFF61 + b - 0xA1)
    if ch is None:
        font8 += bytes(16)
    else:
        font8 += rows8(render(ch, MONO, 8, 16, 13))
(out_dir / "font8.bin").write_bytes(font8)
print(f"{count} fullwidth glyphs, font16.bin = {len(font16)} bytes, font8.bin = {len(font8)} bytes")

if preview:
    sample = "東方靈異伝　神社「魔界」、。ー★○●"
    half = "Hello, World! 0123 gjpqy ｱｲｳｴｵ ﾊﾞｯｸ"
    img = Image.new("L", (16 * len(sample), 40), 0)
    x = 0
    for ch in sample:
        img.paste(render(ch, KANJI, 16, 16, 14), (x, 0))
        x += 16
    x = 0
    for ch in half:
        o = ord(ch)
        b = o if o < 0x80 else (o - 0xFF61 + 0xA1 if 0xFF61 <= o <= 0xFF9F else 0x20)
        g = font8[b * 16:(b + 1) * 16]
        for y in range(16):
            for k in range(8):
                if g[y] & (0x80 >> k):
                    img.putpixel((x + k, 20 + y), 255)
        x += 8
    img.resize((img.width * 4, img.height * 4), Image.NEAREST).save(preview)
