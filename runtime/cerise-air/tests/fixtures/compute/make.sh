#!/bin/sh
# Rebuilds compute.metallib and reference/ on a Mac with Xcode (and its
# Metal toolchain). compute.metallib is compute.metal compiled for iOS,
# which is what the tests translate. reference/ is what this Mac's GPU
# computes from the same source compiled for macOS: each case's inputs,
# its results and cases.txt.
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
xcrun -sdk iphoneos metal -o compute.metallib compute.metal
xcrun -sdk macosx metal -o "$tmp/compute-macos.metallib" compute.metal
swiftc -O run.swift -o "$tmp/run"
rm -rf reference
"$tmp/run" "$tmp/compute-macos.metallib" reference
