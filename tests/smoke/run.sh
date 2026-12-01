#!/bin/sh
# Compile and link a small UIKit app against the cerise SDK.
# Needs clang and lld (any recent LLVM). Usage: tests/smoke/run.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sdk="$here/../../sdk/iPhoneOS.sdk"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
for f in main AppDelegate ViewController; do
  clang -target arm64-apple-ios15.0 -isysroot "$sdk" -fobjc-arc -Wall -Werror \
    -c "$here/$f.m" -o "$out/$f.o"
done
lld -flavor darwin -arch arm64 -platform_version ios 15.0 26.0 -syslibroot "$sdk" \
  -o "$out/Hello" "$out/main.o" "$out/AppDelegate.o" "$out/ViewController.o" \
  -lSystem -lobjc -framework Foundation -framework UIKit -framework CoreFoundation
file "$out/Hello" 2>/dev/null || true
echo "smoke test passed"
