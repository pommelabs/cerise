#!/usr/bin/env python3
"""Checks that every symbol some object files leave undefined is exported,
for one target, by a .tbd stub in a cerise SDK.

    tests/armv7/check-symbols.py sdk/iPhoneOS.sdk armv7-ios a.o b.o ...

ld64.lld cannot link 32-bit ARM, so this stands in for the link step: it
reads the stubs' exports for the target (symbols, Objective-C classes,
metaclasses, exception types and ivars) and the objects' undefined symbols
from `llvm-nm`.
"""
import os
import re
import shutil
import subprocess
import sys

import yaml

yaml.add_multi_constructor("!", lambda loader, suffix, node: loader.construct_mapping(node, deep=True))

PREFIXES = {
    "symbols": [""], "weak-symbols": [""], "thread-local-symbols": [""],
    "objc-classes": ["_OBJC_CLASS_$_", "_OBJC_METACLASS_$_"],
    "objc-eh-types": ["_OBJC_EHTYPE_$_"], "objc-ivars": ["_OBJC_IVAR_$_"],
}


# Symbols the linker defines itself.
LINKER_DEFINED = {"___dso_handle", "__mh_execute_header", "__mh_dylib_header", "__mh_bundle_header"}


def exports(sdk, target):
    out = set()
    for d, _, names in os.walk(sdk):
        for n in names:
            if not n.endswith(".tbd"):
                continue
            doc = yaml.load(open(os.path.join(d, n)), yaml.Loader)
            if target not in doc.get("targets", []):
                continue
            for sec in ("exports", "reexports"):
                for e in doc.get(sec) or []:
                    if target not in e["targets"]:
                        continue
                    for key, prefixes in PREFIXES.items():
                        for s in e.get(key) or []:
                            out.update(p + s for p in prefixes)
    return out


def nm():
    for name in ["llvm-nm"] + [f"llvm-nm-{v}" for v in range(30, 13, -1)]:
        if shutil.which(name):
            return name
    sys.exit("llvm-nm not found; install LLVM")


def main():
    sdk, target, objs = sys.argv[1], sys.argv[2], sys.argv[3:]
    have = exports(sdk, target) | LINKER_DEFINED
    undefined, defined = set(), set()
    for line in subprocess.run([nm(), "-P", *objs], check=True, capture_output=True,
                               text=True).stdout.splitlines():
        parts = line.split()
        if len(parts) < 2 or parts[0].endswith(":"):
            continue
        (undefined if parts[1] == "U" else defined).add(parts[0])
    missing = sorted(undefined - defined - have)
    for s in missing:
        print(f"undefined for {target}: {s}", file=sys.stderr)
    if missing:
        sys.exit(1)
    print(f"ok: {len(undefined - defined)} symbols resolve against {target} stubs")


if __name__ == "__main__":
    main()
