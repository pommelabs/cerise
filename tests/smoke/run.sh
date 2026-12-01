#!/bin/sh
# Compile and link a small UIKit app against the cerise SDK, twice: with clang
# modules (frameworks auto-linked, as Xcode does by default) and without
# (frameworks named on the link line).
# Needs clang and lld (any recent LLVM). Usage: tests/smoke/run.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sdk="$here/../../sdk/iPhoneOS.sdk"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

ld=$(command -v ld64.lld || ls /usr/bin/ld64.lld-* /usr/lib/llvm-*/bin/ld64.lld 2>/dev/null | head -n 1 || true)
[ -n "$ld" ] || { echo "ld64.lld not found; install lld" >&2; exit 1; }

target="-target arm64-apple-ios15.0 -isysroot $sdk"
objs=""
for f in main AppDelegate ViewController; do
  clang $target -fobjc-arc -fmodules -fmodules-cache-path="$out/mc" -Wall -Werror \
    -c "$here/$f.m" -o "$out/$f.o"
  objs="$objs $out/$f.o"
done
clang $target -fuse-ld=lld --ld-path="$ld" $objs -o "$out/Hello-modules"

objs=""
for f in main AppDelegate ViewController; do
  clang $target -fobjc-arc -Wall -Werror -c "$here/$f.m" -o "$out/$f.o"
  objs="$objs $out/$f.o"
done
clang $target -fuse-ld=lld --ld-path="$ld" $objs -o "$out/Hello" \
  -framework UIKit -framework Foundation -framework CoreFoundation

echo "smoke test passed"
