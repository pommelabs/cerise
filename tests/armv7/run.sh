#!/bin/sh
# Builds an iOS 10-era Objective-C app for 32-bit iPhones (armv7) against
# cerise's device SDK: the headers must compile with 32-bit sizes (Sizes.c
# checks them, for arm64 too) and every symbol the objects use must be in
# the armv7 stubs. ld64.lld cannot link 32-bit ARM, so check-symbols.py
# stands in for the link.
# Needs clang, llvm-nm and python3 with PyYAML. Usage: tests/armv7/run.sh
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
# shellcheck disable=SC2086
/usr/bin/env python3 "$here/check-symbols.py" "$sdk" armv7-ios $objs

# The smoke test's app, for wider header and stub coverage at 32-bit sizes.
# It calls iOS 11+ APIs unguarded, so those warnings are expected here.
smoke="$here/../smoke"
objs=""
for f in main AppDelegate SceneDelegate ViewController Media Motion Navigation Images Games; do
  clang -target armv7-apple-ios10.0 -isysroot "$sdk" -fobjc-arc -fmodules \
    -fmodules-cache-path="$out/mc" -Wall -Werror -Wno-unguarded-availability-new \
    -c "$smoke/$f.m" -o "$out/smoke-$f.o"
  objs="$objs $out/smoke-$f.o"
done
# shellcheck disable=SC2086
/usr/bin/env python3 "$here/check-symbols.py" "$sdk" armv7-ios $objs
echo "armv7 test passed"
