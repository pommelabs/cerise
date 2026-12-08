#!/usr/bin/env python3
"""Builds the icon font cerise draws SF Symbol names with.

Usage: scripts/make-symbol-font.py [--font FILE --codepoints FILE]

SF Symbols are Apple's, so cerise draws each symbol name an app asks for
(`UIImage systemImageNamed:`) with the nearest icon of Google's Material
Symbols, an Apache 2.0 variable font with weight and fill axes, as SF
Symbols have. runtime/cerise-runtime/src/uikit/symbols.tsv lists the
names and their icons. This script downloads the Outlined variable font
and its codepoints list at a pinned commit of google/material-design-icons
(or takes them from --font and --codepoints), keeps only the icons the
table uses, pins the grade (0) and optical size (24) axes, and writes:

  runtime/cerise-runtime/fonts/MaterialSymbols.ttf   the font (FILL, wght)
  runtime/cerise-runtime/fonts/MaterialSymbols.tsv   SF name, icon, codepoint

Needs fontTools (pip install fonttools).
"""

import argparse
import pathlib
import sys
import tempfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
RUNTIME = ROOT / "runtime" / "cerise-runtime"
TABLE = RUNTIME / "src" / "uikit" / "symbols.tsv"
OUT_FONT = RUNTIME / "fonts" / "MaterialSymbols.ttf"
OUT_MAP = RUNTIME / "fonts" / "MaterialSymbols.tsv"
COMMIT = "10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7"
BASE = (f"https://raw.githubusercontent.com/google/material-design-icons/{COMMIT}"
        "/variablefont/MaterialSymbolsOutlined%5BFILL,GRAD,opsz,wght%5D")


def rows():
    for line in TABLE.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            sf, icon = line.split("\t")
            yield sf, icon


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--font")
    p.add_argument("--codepoints")
    args = p.parse_args()
    from fontTools import subset
    from fontTools.ttLib import TTFont
    from fontTools.varLib import instancer

    with tempfile.TemporaryDirectory() as tmp:
        font_path = args.font or str(pathlib.Path(tmp) / "font.ttf")
        cps_path = args.codepoints or str(pathlib.Path(tmp) / "font.codepoints")
        if not args.font:
            urllib.request.urlretrieve(BASE + ".ttf", font_path)
        if not args.codepoints:
            urllib.request.urlretrieve(BASE + ".codepoints", cps_path)
        cps = dict(line.split() for line in open(cps_path) if line.strip())

        table = list(rows())
        missing = [icon for _, icon in table if icon not in cps]
        if missing:
            sys.exit(f"icons not in Material Symbols: {missing}")
        used = sorted({int(cps[icon], 16) for _, icon in table})

        font = TTFont(font_path)
        font = instancer.instantiateVariableFont(font, {"GRAD": 0, "opsz": 24})
        options = subset.Options()
        options.layout_features = []
        options.name_IDs = ["*"]
        options.notdef_glyph = False
        sub = subset.Subsetter(options)
        sub.populate(unicodes=used)
        sub.subset(font)
        font.save(OUT_FONT)

    OUT_MAP.write_text(
        "".join(f"{sf}\t{icon}\t{cps[icon]}\n" for sf, icon in table))
    print(f"wrote {OUT_FONT} ({OUT_FONT.stat().st_size} bytes, {len(used)} icons) and {OUT_MAP}")


if __name__ == "__main__":
    main()
