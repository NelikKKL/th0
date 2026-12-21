#!/usr/bin/env python3
"""Builds the wasm module and assembles dist/ (wasm + web shell).

Usage: python tools/build.py [--debug]
"""
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
CRATE = "th01_web"


def main() -> int:
    release = "--debug" not in sys.argv
    cmd = ["cargo", "build", "--lib", "--target", "wasm32-unknown-unknown"]
    if release:
        cmd.append("--release")
    subprocess.check_call(cmd, cwd=ROOT)

    profile = "release" if release else "debug"
    wasm = ROOT / "target" / "wasm32-unknown-unknown" / profile / f"{CRATE}.wasm"
    if not wasm.exists():
        print(f"missing {wasm}", file=sys.stderr)
        return 1

    if DIST.exists():
        shutil.rmtree(DIST)
    DIST.mkdir()
    shutil.copy2(wasm, DIST / f"{CRATE}.wasm")
    for f in (ROOT / "web").iterdir():
        if f.is_file():
            shutil.copy2(f, DIST / f.name)
    print(f"dist/ ready ({(DIST / f'{CRATE}.wasm').stat().st_size // 1024} KiB wasm)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
