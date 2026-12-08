#!/usr/bin/env python3
"""Add symbols and Objective-C classes to a cerise .tbd stub by hand.

    scripts/tbd-add.py sdk/iPhoneOS.sdk/.../Foundation.tbd \\
        --symbols _NSFoo _NSBar --classes NSBaz

Symbols go in the first export section, which is for every architecture.
For symbols that exist on one architecture only, name its section with
--targets (it is added if missing), and --remove takes symbols out of a
section:

    scripts/tbd-add.py .../libobjc.A.tbd --targets armv7-ios --symbols _objc_msgSend_stret

Lists stay sorted and wrapped as export-c-symbols.py writes them (update()
is the same). Run scripts/make-simulator-sdk.sh afterwards.
"""

import argparse
import re


def section(text, targets):
    """Start and end of the export section for exactly these targets (the
    first export section when targets is None), adding it if missing."""
    exports = re.search(r"^exports:", text, re.M).end()
    end_of_exports = re.compile(r"\n(?! )").search(text, exports).start()
    heads = list(re.compile(r"\n  - targets:\s+\[ (.*?) \]").finditer(text, exports, end_of_exports))
    ends = [m.start() for m in heads[1:]] + [end_of_exports]
    for h, e in zip(heads, ends):
        if targets is None or h.group(1) == ", ".join(targets):
            return text, h.start(), e
    pad = " " * 9
    add = f"\n  - targets:{pad}[ {', '.join(targets)} ]\n    symbols:         [ ]"
    text = text[:end_of_exports] + add + text[end_of_exports:]
    return text, end_of_exports, end_of_exports + len(add)


def update(tbd, new, key="symbols", targets=None, remove=frozenset()):
    text = open(tbd).read()
    text, exports, end = section(text, targets)
    m = re.compile(r"(\n    " + key + r":\s+\[)(.*?)(\])", re.S).search(text, exports, end)
    if not m:
        sym = re.compile(r"\n    symbols:\s+\[.*?\]", re.S).search(text, exports, end)
        pad = " " * (17 - len(key) - 1)
        text = text[:sym.end()] + f"\n    {key}:{pad}[ ]" + text[sym.end():]
        open(tbd, "w").write(text)
        return update(tbd, new, key, targets, remove)
    old = {s.strip().strip("'") for s in m.group(2).replace("\n", " ").split(",") if s.strip()}
    missing = set(remove) - old
    assert not missing, f"not in {tbd}: {sorted(missing)}"
    syms = sorted((old | new) - set(remove))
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
    ap.add_argument("--remove", nargs="*", default=[], help="symbols to take out")
    ap.add_argument("--targets", nargs="*", help="the export section, e.g. armv7-ios")
    a = ap.parse_args()
    if a.symbols or a.remove:
        update(a.tbd, set(a.symbols), targets=a.targets, remove=set(a.remove))
    if a.classes:
        update(a.tbd, set(a.classes), "objc-classes", targets=a.targets)


if __name__ == "__main__":
    main()
