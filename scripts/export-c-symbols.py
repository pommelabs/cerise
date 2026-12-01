#!/usr/bin/env python3
"""Adds every function and extern variable the C headers declare to the
export lists of libSystem.B.tbd, libobjc.A.tbd and CoreFoundation.tbd in
sdk/iPhoneOS.sdk.

Usage: scripts/export-c-symbols.py <clang> [<llvm-nm>]

It asks clang for the declarations (AST dump of usr/include/_darwin.h, objc/
and CoreFoundation.h), takes the address of each one in a C file, compiles that for arm64
iOS and reads the undefined symbols back, so asm labels such as
realpath$DARWIN_EXTSN come out exactly as callers will reference them.
Existing entries are kept. Run scripts/make-simulator-sdk.sh afterwards.
"""
import os
import re
import subprocess
import sys
import tempfile

clang = sys.argv[1]
nm = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(clang), "llvm-nm")
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sdk = os.path.join(root, "sdk", "iPhoneOS.sdk")
inc = os.path.join(sdk, "usr", "include")
TARGET = "arm64-apple-ios15.1"
# Declared for source compatibility but unavailable on iOS.
UNAVAILABLE = {"system"}

DECL = re.compile(r"^[|`]-(FunctionDecl|VarDecl) 0x[0-9a-f]+ (?:prev 0x[0-9a-f]+ )?"
                  r"<[^>]*> (?:col:\d+|line:\d+:\d+|\S+:\d+:\d+)(?: used)?(?: referenced)? (\w+) '[^']*'(.*)$")


def declared(header, lang, base=inc):
    ast = subprocess.run([clang, "-target", TARGET, "-isysroot", sdk, "-fblocks",
                          "-fsyntax-only", "-Xclang", "-ast-dump", "-fno-color-diagnostics",
                          "-x", lang, os.path.join(base, header)],
                         capture_output=True, text=True, check=True).stdout
    names = set()
    for line in ast.splitlines():
        m = DECL.match(line)
        if not m:
            continue
        kind, name, rest = m.groups()
        if "static" in rest or "inline" in rest:
            continue
        if kind == "VarDecl" and "extern" not in rest:
            continue
        names.add(name)
    return names - UNAVAILABLE


def symbols(includes, names, lang):
    names = set(names)
    for _ in range(10):
        try:
            return _symbols(includes, names, lang)
        except subprocess.CalledProcessError as e:
            bad = set(re.findall(r"'(\w+)' is unavailable", e.stderr or ""))
            if not bad:
                sys.stderr.write(e.stderr or "")
                raise
            names -= bad
    raise SystemExit("too many unavailable declarations")


def _symbols(includes, names, lang):
    with tempfile.TemporaryDirectory() as d:
        src = os.path.join(d, "refs." + ("m" if lang == "objective-c" else "c"))
        obj = os.path.join(d, "refs.o")
        lines = [f"#include <{h}>" for h in includes]
        lines.append("void *refs[] = {")
        lines += [f"  (void *)&{n}," for n in sorted(names)]
        lines.append("};")
        open(src, "w").write("\n".join(lines) + "\n")
        subprocess.run([clang, "-target", TARGET, "-isysroot", sdk, "-fblocks", "-w", "-c",
                        src, "-o", obj], check=True, capture_output=True, text=True)
        out = subprocess.run([nm, "-u", obj], capture_output=True, text=True, check=True).stdout
    return {s.strip() for s in out.split() if s.strip()}


def update(tbd, new):
    text = open(tbd).read()
    m = re.search(r"(  - targets:\s+\[ arm64-ios \]\n    symbols:\s+\[)(.*?)(\])", text, re.S)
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


c = symbols(["_darwin.h"], declared("_darwin.h", "c"), "c")
c |= symbols(["dispatch/dispatch.h"], declared("dispatch/dispatch.h", "c") - declared("_darwin.h", "c"), "c")
objc_names = declared("objc/runtime.h", "objective-c") | declared("objc/message.h", "objective-c")
objc = symbols(["objc/runtime.h", "objc/message.h"], objc_names, "objective-c")
fw = os.path.join(sdk, "System", "Library", "Frameworks")
cf_names = declared("CoreFoundation.framework/Headers/CoreFoundation.h", "c", fw) - declared("_darwin.h", "c")
cf = symbols(["CoreFoundation/CoreFoundation.h"], cf_names, "c")
lib = os.path.join(sdk, "usr", "lib")
print(f"libSystem: +{update(os.path.join(lib, 'libSystem.B.tbd'), c)}")
print(f"libobjc: +{update(os.path.join(lib, 'libobjc.A.tbd'), objc)}")
print(f"CoreFoundation: +{update(os.path.join(fw, 'CoreFoundation.framework', 'CoreFoundation.tbd'), cf)}")
