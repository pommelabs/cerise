#!/usr/bin/env python3
"""Add symbols and Objective-C classes to a cerise .tbd stub by hand.

    scripts/tbd-add.py sdk/iPhoneOS.sdk/.../Foundation.tbd \\
        --symbols _NSFoo _NSBar --classes NSBaz

Lists stay sorted and wrapped as export-c-symbols.py writes them (update()
is the same). Run scripts/make-simulator-sdk.sh afterwards.
"""

import argparse
import re


def update(tbd, new, key="symbols"):
    text = open(tbd).read()
    exports = text.index("exports:")
    m = re.compile(r"(\n    " + key + r":\s+\[)(.*?)(\])", re.S).search(text, exports)
    if not m:
        sym = re.compile(r"\n    symbols:\s+\[.*?\]", re.S).search(text, exports)
        pad = " " * (17 - len(key) - 1)
        text = text[:sym.end()] + f"\n    {key}:{pad}[ ]" + text[sym.end():]
        open(tbd, "w").write(text)
        return update(tbd, new, key)
    old = {s.strip().strip("'") for s in m.group(2).replace("\n", " ").split(",") if s.strip()}
    syms = sorted(old | new)
    lines, cur = [], ""
    for s in syms:
        s = f"'{s}'" if "$" in s else s
        if cur and len(cur) + len(s) + 2 > 76:
            lines.append(cur.rstrip())
            cur = ""
        cur += s + ", "
    lines.append(cur.rstrip().rstrip(","))
    body = (" " + ("\n" + " " * 23).join(lines) + " ")
    text = text[:m.start(2)] + body + text[m.end(2):]
    open(tbd, "w").write(text)
    return len(syms) - len(old)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("tbd")
    ap.add_argument("--symbols", nargs="*", default=[])
    ap.add_argument("--classes", nargs="*", default=[])
    a = ap.parse_args()
    if a.symbols:
        update(a.tbd, set(a.symbols))
    if a.classes:
        update(a.tbd, set(a.classes), "objc-classes")


if __name__ == "__main__":
    main()
