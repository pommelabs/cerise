#!/bin/sh
# Compile and link a small UIKit app against each cerise SDK (device and
# simulator), with clang modules (frameworks auto-linked, as Xcode does by
# default) and without (frameworks named on the link line).
# Needs clang and lld (any recent LLVM). Usage: tests/smoke/run.sh [SDKS]
# where SDKS holds the two SDKs (default: this repository's sdk/), such as
# an older version written by scripts/make-sdk-version.py.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sdks=$(cd "${1:-$here/../../sdk}" && pwd)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

ld=$(command -v ld64.lld || ls /usr/bin/ld64.lld-* /usr/lib/llvm-*/bin/ld64.lld 2>/dev/null | head -n 1 || true)
[ -n "$ld" ] || { echo "ld64.lld not found; install lld" >&2; exit 1; }

build() { # sdk triple label
  sdk="$sdks/$1"
  target="-target $2 -isysroot $sdk"
  objs=""
  for f in main AppDelegate SceneDelegate ViewController Media Motion Navigation Images Games; do
    clang $target -fobjc-arc -fmodules -fmodules-cache-path="$out/mc-$3" -Wall -Werror \
      -c "$here/$f.m" -o "$out/$f-$3.o"
    objs="$objs $out/$f-$3.o"
  done
  clang $target -fuse-ld=lld --ld-path="$ld" $objs -o "$out/Hello-$3-modules"

  objs=""
  for f in main AppDelegate SceneDelegate ViewController Media Motion Navigation Images Games; do
    clang $target -fobjc-arc -Wall -Werror -c "$here/$f.m" -o "$out/$f-$3.o"
    objs="$objs $out/$f-$3.o"
  done
  clang $target -fuse-ld=lld --ld-path="$ld" $objs -o "$out/Hello-$3" \
    -framework UIKit -framework Foundation \
    -framework UserNotifications -framework CoreMedia -framework CoreVideo \
    -framework CoreMotion -framework Security -framework JavaScriptCore \
    -framework UniformTypeIdentifiers -framework CoreImage -framework GameKit -framework StoreKit \
    -framework AuthenticationServices -framework AVFoundation -framework Photos
  echo "ok: $3"
}

build iPhoneOS.sdk arm64-apple-ios15.0 device
build iPhoneSimulator.sdk arm64-apple-ios15.0-simulator simulator-arm64
build iPhoneSimulator.sdk x86_64-apple-ios15.0-simulator simulator-x86_64

echo "smoke test passed"
