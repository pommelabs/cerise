#!/usr/bin/env python3
"""Gives libc++'s stub the names its exports have on 32-bit ARM.

    scripts/libcxx-32bit.py <llvm-project checkout at the vendored tag>

LLVM only publishes the export list of Apple's 64-bit build
(libcxx/lib/abi/arm64-apple-darwin.*.abilist), which is what
vendor-libcxx.py writes. Some of those names differ on armv6 and armv7,
where pointers are 4 bytes and ptrdiff_t is int:

- std::streamsize and ptrdiff_t parameters mangle as `i`, not `l`
  (basic_streambuf::xsputn(char const*, int));
- intmax_t is long long, so ratio<1, 1000000000> is `ILx1E`, not `ILl1E`,
  and uintmax_t parameters are `y`;
- virtual-base and this-adjusting thunks, and construction vtables, carry
  offsets that are half as large (`_ZTv0_n12_`, `_ZThn8_`).

This compiles libc++'s sources (libcxx/src) for arm64-apple-ios and
armv7-apple-ios against this SDK's headers, then pairs each exported 64-bit
name that the armv7 objects don't define with the armv7 name from the same
source file that demangles the same once integer widths and literal
suffixes are ignored, taking the closest spelling when more than one does
(a constructor's C1 and C2). Those 64-bit names move to an arm64-ios
section of usr/lib/libc++.1.tbd and the 32-bit names go in an armv6-ios,
armv7-ios section. Run scripts/make-simulator-sdk.sh afterwards.

Nothing from Apple is read: the sources and the 64-bit list are LLVM's
(Apache-2.0 WITH LLVM-exception). Needs clang++ and llvm-nm from LLVM 20 or
later (Swift 6.2's toolchain has both) and llvm-cxxfilt.
"""
import glob
import os
import re
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from importlib import import_module

tbd_add = import_module("tbd-add")

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SDK = os.path.join(ROOT, "sdk", "iPhoneOS.sdk")
TBD = os.path.join(SDK, "usr", "lib", "libc++.1.tbd")
ARCHS = {"arm64": "arm64-apple-ios14.0", "armv7": "armv7-apple-ios10.0"}
# Sources that are not part of libc++.1.dylib on Apple platforms.
SKIP = ("experimental/", "support/win32/", "support/ibm/")


def tool(*names):
    for n in names:
        if shutil.which(n):
            return n
    sys.exit(f"none of {', '.join(names)} found")


def versions(name):
    return [name] + [f"{name}-{v}" for v in range(30, 17, -1)]


def compile_all(llvm, out):
    src = os.path.join(llvm, "libcxx", "src")
    cxx = tool(*versions("clang++"))
    files = sorted(
        os.path.relpath(p, src)
        for p in glob.glob(os.path.join(src, "**", "*.cpp"), recursive=True)
        if not os.path.relpath(p, src).startswith(SKIP)
    )
    for arch, target in ARCHS.items():
        os.makedirs(os.path.join(out, arch))
        for f in files:
            obj = os.path.join(out, arch, f.replace("/", "_") + ".o")
            # Bitcode: Swift 6.2's clang crashes generating armv7 code for
            # locale.cpp, and the symbols are already settled by then.
            subprocess.run(
                [cxx, "-target", target, "-isysroot", SDK, "-std=c++23", "-O0",
                 "-emit-llvm", "-c", "-w", "-faligned-allocation",
                 "-D_LIBCPP_BUILDING_LIBRARY", "-DLIBCXX_BUILDING_LIBCXXABI",
                 "-D_LIBCPP_DISABLE_DEPRECATION_WARNINGS",
                 "-fvisibility-inlines-hidden",
                 "-I", src, "-I", os.path.join(src, "include"), "-I", os.path.join(llvm, "libc"),
                 os.path.join(src, f), "-o", obj],
                check=True,
            )
    return [f.replace("/", "_") + ".o" for f in files]


def defined(nm, obj):
    out = subprocess.run([nm, "-g", "--defined-only", obj], capture_output=True, text=True, check=True).stdout
    return {f[-1] for f in (l.split() for l in out.splitlines()) if len(f) >= 2 and f[-2].isupper()}


def demangle(filt, names):
    names = sorted(names)
    out = subprocess.run([filt, "-_"], input="\n".join(names), capture_output=True, text=True, check=True)
    return dict(zip(names, out.stdout.splitlines()))


def width_free(d):
    d = re.sub(r"(\d)(ull|ul|ll|l)\b", r"\1", d)
    d = re.sub(r"\bunsigned (long long|long|int|__int128)\b", "UINT", d)
    return re.sub(r"\b(long long|long|int|__int128)\b", "INT", d)


def distance(a, b):
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def exported():
    text = open(TBD).read()
    m = re.search(r"\n  - targets:\s+\[ armv6-ios, armv7-ios, arm64-ios \]\n    symbols:\s+\[(.*?)\]", text, re.S)
    return {s.strip().strip("'") for s in m.group(1).replace("\n", " ").split(",") if s.strip()}


def main():
    llvm = sys.argv[1]
    nm = tool(*versions("llvm-nm"))
    filt = tool(*versions("llvm-cxxfilt"))
    want = exported()
    pairs = {}
    with tempfile.TemporaryDirectory() as out:
        for obj in compile_all(llvm, out):
            s64 = defined(nm, os.path.join(out, "arm64", obj))
            s32 = defined(nm, os.path.join(out, "armv7", obj))
            missing = (s64 - s32) & want
            if not missing:
                continue
            index = {}
            for s, d in demangle(filt, s32 - s64).items():
                index.setdefault(width_free(d), []).append(s)
            for s, d in demangle(filt, missing).items():
                found = index.get(width_free(d))
                if not found:
                    sys.exit(f"no 32-bit name for {s} ({d})")
                pairs[s] = min(found, key=lambda c: distance(s, c))
    tbd_add.update(TBD, set(), remove=set(pairs))
    tbd_add.update(TBD, set(pairs), targets=["arm64-ios"])
    tbd_add.update(TBD, set(pairs.values()), targets=["armv6-ios", "armv7-ios"])
    for s, t in sorted(pairs.items()):
        print(f"{s} -> {t}")
    print(f"{len(pairs)} names differ on 32-bit ARM")


if __name__ == "__main__":
    main()
