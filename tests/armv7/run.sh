#!/bin/sh
# Builds an iOS 10-era Objective-C app for 32-bit iPhones (armv7) against
# cerise's device SDK: the headers must compile with 32-bit sizes (Sizes.c
# checks them, for arm64 too) and every symbol the objects use must be in
# the armv7 stubs. ld64.lld cannot link 32-bit ARM, so check-symbols.py
# stands in for the link.
# Needs clang, llvm-nm and python3 with PyYAML, and clang++ 19 or later
# for the C++ part. Usage: tests/armv7/run.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sdk="$here/../../sdk/iPhoneOS.sdk"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

clang -target arm64-apple-ios15.0 -isysroot "$sdk" -Wall -Werror -fsyntax-only "$here/Sizes.c"
objs=""
for f in main.m AppDelegate.m ViewController.m Sizes.c; do
  clang -target armv7-apple-ios10.0 -isysroot "$sdk" -fobjc-arc -fmodules \
    -fmodules-cache-path="$out/mc" -Wall -Werror -c "$here/$f" -o "$out/${f%.*}.o"
  objs="$objs $out/${f%.*}.o"
done
# libc++'s armv7 names (C++ streams). The SDK's libc++ headers need clang
# 19 or later.
cxx=""
for c in ${CXX:-} clang++ clang++-22 clang++-21 clang++-20 clang++-19; do
  v=$("$c" -dumpversion 2>/dev/null | cut -d. -f1) || continue
  [ -n "$v" ] && [ "$v" -ge 19 ] && { cxx=$c; break; }
done
if [ -n "$cxx" ]; then
  "$cxx" -target armv7-apple-ios10.0 -isysroot "$sdk" -std=c++17 -Wall -Werror \
    -c "$here/Streams.cpp" -o "$out/Streams.o"
  objs="$objs $out/Streams.o"
else
  echo "skipping C++ streams: no clang++ 19 or later (set CXX)"
fi
# shellcheck disable=SC2086
/usr/bin/env python3 "$here/check-symbols.py" "$sdk" armv7-ios $objs

# The first iPhones (armv6, iPhone OS 3.1 to iOS 4.2): the same headers
# compile there, and the 32-bit stubs list armv6 too. (ARC before iOS 5
# references entry points banane links itself, so the symbol check is
# armv7's.)
clang -target armv6-apple-ios3.1 -isysroot "$sdk" -Wall -Werror -fsyntax-only "$here/Sizes.c"
for f in main.m AppDelegate.m ViewController.m; do
  clang -target armv6-apple-ios4.2 -isysroot "$sdk" -fobjc-arc -fmodules \
    -fmodules-cache-path="$out/mc" -Wall -Werror -Wno-unguarded-availability-new \
    -c "$here/$f" -o "$out/armv6-${f%.*}.o"
done

# The smoke test's app, for wider header and stub coverage at 32-bit sizes.
# It calls iOS 11+ APIs unguarded, so those warnings are expected here.
smoke="$here/../smoke"
objs=""
for f in main AppDelegate SceneDelegate ViewController Media Motion Navigation Images Games Graphics; do
  clang -target armv7-apple-ios10.0 -isysroot "$sdk" -fobjc-arc -fmodules \
    -fmodules-cache-path="$out/mc" -Wall -Werror -Wno-unguarded-availability-new \
    -c "$smoke/$f.m" -o "$out/smoke-$f.o"
  objs="$objs $out/smoke-$f.o"
done
# shellcheck disable=SC2086
/usr/bin/env python3 "$here/check-symbols.py" "$sdk" armv7-ios $objs
echo "armv7 test passed"
