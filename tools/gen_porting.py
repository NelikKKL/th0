#!/usr/bin/env python3
"""Regenerates PORTING.md: which ReC98 th01 sources are ported to Rust.

Usage: python tools/gen_porting.py <path to ReC98>

Status rules (per source "unit" = same directory + same file stem, so that
foo.hpp + foo.cpp become one foo.rs):
  stub     - every file only contains #include / #pragma / comments
             (a translation-unit stub of ReC98's build system): nothing to port
  todo     - src/<unit>.rs does not exist
  partial  - src/<unit>.rs exists but still contains `TODO(port)` or todo_stub!
  done     - src/<unit>.rs exists and has no TODO markers
"""
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
rec98 = Path(sys.argv[1]).resolve()
th01 = rec98 / "th01"

# master.lib / platform functions that th01 calls (see grep over th01/),
# with the Rust module they were/will be ported to.
MASTER_LIB_USED = """
irand iatan2 isqrt random_seed
key_start key_end key_beep_off key_sense key_sense_bios
file_ropen file_read file_seek file_close file_create file_write file_exist
graph_start graph_clear graph_show graph_hide graph_accesspage graph_showpage
graph_mode_change graph_scrollup graph_pi_load_pack
grc_setclip grcg_setcolor grcg_off grcg_pset grcg_hline grcg_byteboxfill_x grcg_circlefill
palette_init palette_show palette_settone tone_black tone_100
respal_create respal_free resdata_free
super_entry_bfnt super_free super_put_8 super_wave_put
text_clear text_fillca text_width text_cursor_hide text_systemline_hide
mem_assign_all mem_unassign
egc_start egc_on egc_off
page_show page_access
""".split()

# Headers whose implementation lives in another file of the original.
RS_ALIASES = {
    ("th01/hardware", "palette"): ("th01/hardware", "graph"),
    ("th01/hardware", "egc"): ("th01/hardware", "egcrect"),
}

INC_ONLY = re.compile(r"^\s*(#\s*(include|pragma)\b.*|//.*|/\*.*|\*.*|\*/.*)?$")


def is_stub(path: Path) -> bool:
    text = path.read_text(encoding="latin1")
    return all(INC_ONLY.match(l) for l in text.splitlines())


def count_lines(path: Path) -> int:
    return len(path.read_text(encoding="latin1").splitlines())


units = defaultdict(list)
for f in sorted(th01.rglob("*")):
    if f.suffix in (".cpp", ".hpp", ".h"):
        rel = f.relative_to(rec98)
        units[(rel.parent.as_posix(), rel.stem)].append(f)

rows = []
for (d, stem), files in sorted(units.items()):
    lines = sum(count_lines(f) for f in files)
    exts = "+".join(sorted(f.suffix for f in files))
    stub = all(is_stub(f) for f in files)
    ad, astem = RS_ALIASES.get((d, stem), (d, stem))
    rs = ROOT / "src" / ad / f"{astem}.rs"
    if stub:
        status = "stub"
    elif not rs.exists():
        status = "todo"
    else:
        t = rs.read_text()
        status = "partial" if ("TODO(port)" in t or "todo_stub!" in t) else "done"
    rows.append((d, stem, exts, lines, status))

counts = defaultdict(int)
lines_by = defaultdict(int)
for d, stem, exts, lines, status in rows:
    counts[status] += 1
    lines_by[status] += lines
total_code_lines = sum(l for *_, l, s in rows if s != "stub")
done_lines = lines_by["done"] + lines_by["partial"] // 2

out = []
out.append("# Прогресс переноса th01 → Rust\n")
out.append("Файл генерируется: `python tools/gen_porting.py <путь к ReC98>`. Не править руками.\n")
out.append("Правила: `foo.hpp` + `foo.cpp` → один `src/<путь>/foo.rs`. "
           "`stub` — файл только из `#include` (артефакт сборки ReC98), портировать нечего. "
           "`partial` — файл есть, но в нём остались `TODO(port)` / `todo_stub!`.\n")
out.append(f"**Итого:** {counts['done']} done, {counts['partial']} partial, "
           f"{counts['todo']} todo, {counts['stub']} stub "
           f"(строк кода без стабов: {total_code_lines}, готово ≈ {100 * done_lines // max(total_code_lines, 1)}%).\n")

out.append("## master.lib / platform (asm → Rust)\n")
out.append("| Функция | Статус | Где |\n|---|---|---|")
src_files = list((ROOT / "src" / "libs").rglob("*.rs")) + list((ROOT / "src" / "platform").rglob("*.rs"))
for name in MASTER_LIB_USED:
    status, where = "todo", ""
    for f in src_files:
        t = f.read_text()
        m = re.search(r"\bpub (?:static mut|static|const|fn) " + re.escape(name) + r"\b", t)
        if m:
            where = f.relative_to(ROOT).as_posix()
            # a todo_stub!("name") inside means it is only a placeholder
            status = "stub" if f'todo_stub!("{name}")' in t else "done"
            break
    out.append(f"| `{name}` | {status} | {where} |")
out.append("")

out.append("## th01/\n")
cur = None
for d, stem, exts, lines, status in rows:
    if status == "stub":
        continue
    if d != cur:
        cur = d
        out.append(f"\n### `{d}/`\n")
        out.append("| Файл | Строк | Статус |\n|---|---:|---|")
    out.append(f"| `{stem}` ({exts}) | {lines} | {status} |")

stubs = [f"{d}/{stem}" for d, stem, e, l, s in rows if s == "stub"]
out.append("\n## Стабы (портировать не нужно)\n")
out.append(", ".join(f"`{s}`" for s in stubs) + "\n")

out.append("## Данные, собираемые ReC98 из исходников\n")
out.append("`th01/sprites/*.bmp` (+ `.hpp`) — битмапы спрайтов, которые билд ReC98 конвертирует "
           "в массивы. При переносе понадобится конвертер (TODO).\n")

(ROOT / "PORTING.md").write_text("\n".join(out), encoding="utf-8")
print(f"PORTING.md: {dict(counts)}")
