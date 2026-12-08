#!/bin/sh
# Generates sdk/iPhoneSimulator.sdk from sdk/iPhoneOS.sdk.
#
# The two SDKs share every header and module map (TargetConditionals.h checks
# the target environment). Only SDKSettings.json and the .tbd targets differ:
# simulator stubs are for arm64-ios-simulator and x86_64-ios-simulator. The
# Swift files in usr/lib/swift and the Swift-only frameworks are per target
# and come from swift/build.py.
# Edit iPhoneOS.sdk, then run this script; CI checks the output is in sync.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
src="$root/sdk/iPhoneOS.sdk"
dst="$root/sdk/iPhoneSimulator.sdk"
# usr/lib/swift differs per target and comes from swift/build.py, which
# writes both SDKs; keep the simulator's.
keep=$(mktemp -d)
trap 'rm -rf "$keep"' EXIT
if [ -d "$dst/usr/lib/swift" ]; then
  mv "$dst/usr/lib/swift" "$keep/swift"
fi
# So do the Swift-only frameworks (those with a Modules/*.swiftmodule).
mkdir "$keep/frameworks"
for m in "$dst"/System/Library/Frameworks/*.framework/Modules/*.swiftmodule; do
  [ -d "$m" ] || continue
  fw=$(dirname "$(dirname "$m")")
  mv "$fw" "$keep/frameworks/"
done
rm -rf "$dst"
cp -R "$src" "$dst"
rm -rf "$dst/usr/lib/swift"
if [ -d "$keep/swift" ]; then
  mv "$keep/swift" "$dst/usr/lib/swift"
fi
for fw in "$keep"/frameworks/*.framework; do
  [ -d "$fw" ] || continue
  rm -rf "$dst/System/Library/Frameworks/$(basename "$fw")"
  mv "$fw" "$dst/System/Library/Frameworks/"
done
# Device stubs are for armv7 and arm64, with a section each for symbols only
# one of them has. The simulator has neither armv7 nor (yet) i386: drop
# armv7-only sections and fold arm64-only ones into the shared section, as
# the simulator's x86_64 has them too (___chkstk_darwin, 128-bit division).
python3 - "$root/scripts" "$dst" <<'PY'
import os, re, sys
sys.path.insert(0, sys.argv[1])
tbd_add = __import__("tbd-add")
head = re.compile(r"\n  - targets:\s+\[ (.*?) \]")
dst = sys.argv[2]
tbds = sorted(os.path.join(d, n) for d, _, names in os.walk(dst) for n in names
              if n.endswith(".tbd") and not os.path.islink(os.path.join(d, n))
              and not os.path.join(d, n).startswith(os.path.join(dst, "usr/lib/swift/")))
for f in tbds:
    text = open(f).read()
    exports = re.search(r"^exports:", text, re.M)
    if exports:
        end = re.compile(r"\n(?! )").search(text, exports.end()).start()
        heads = list(head.finditer(text, exports.end(), end))
        spans = list(zip(heads, [m.start() for m in heads[1:]] + [end]))
        moved = {}
        for h, e in reversed(spans[1:]):
            if h.group(1) == "arm64-ios":
                for key in ("symbols", "objc-classes"):
                    m = re.search(r"\n    " + key + r":\s+\[(.*?)\]", text[h.start():e], re.S)
                    if m:
                        moved.setdefault(key, set()).update(
                            s.strip().strip("'") for s in m.group(1).replace("\n", " ").split(",")
                            if s.strip())
            if h.group(1) in ("arm64-ios", "armv7-ios"):
                text = text[:h.start()] + text[e:]
        open(f, "w").write(text)
        for key, syms in moved.items():
            tbd_add.update(f, syms, key)
        text = open(f).read()
    text = text.replace("[ armv7-ios, arm64-ios ]", "[ arm64-ios-simulator, x86_64-ios-simulator ]")
    text = text.replace("[ arm64-ios ]", "[ arm64-ios-simulator, x86_64-ios-simulator ]")
    open(f, "w").write(text)
PY
# x86_64 has struct-return and floating-point-return message senders.
python3 - "$dst/usr/lib/libobjc.A.tbd" <<'PY'
import sys
p = sys.argv[1]
s = open(p).read()
extra = """  - targets:         [ x86_64-ios-simulator ]
    symbols:         [ _objc_msgSendSuper2_stret, _objc_msgSendSuper_stret, _objc_msgSend_fp2ret,
                       _objc_msgSend_fpret, _objc_msgSend_stret ]
"""
assert s.rstrip().endswith("...")
s = s.rstrip()[:-3] + extra + "...\n"
open(p, "w").write(s)
PY
python3 - "$dst/SDKSettings.json" <<'PY'
import json, sys
p = sys.argv[1]
d = json.load(open(p))
v = d["Version"]
d["CanonicalName"] = f"iphonesimulator{v}"
d["DisplayName"] = f"cerise iOS Simulator {v}"
d["DefaultProperties"]["PLATFORM_NAME"] = "iphonesimulator"
t = d["SupportedTargets"].pop("iphoneos")
t["Archs"] = ["arm64", "x86_64"]
# armv7 devices run iOS 10; the simulator SDK starts at iOS 15.
t["MinimumDeploymentTarget"] = "15.0"
t["LLVMTargetTripleEnvironment"] = "simulator"
t["PlatformFamilyName"] = "iOS"
t["BuildVersionPlatformID"] = "7"  # LC_BUILD_VERSION's PLATFORM_IOSSIMULATOR
d["SupportedTargets"]["iphonesimulator"] = t
json.dump(d, open(p, "w"), indent=2)
open(p, "a").write("\n")
PY
echo "wrote $dst"
"$(dirname "$0")/make-platform-files.py"
