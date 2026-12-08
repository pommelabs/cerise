"""The architectures cerise's two SDKs have stubs for, in one place.

Headers need no list: they choose 32- or 64-bit types with __LP64__ (and
the CPU with __arm__, __arm64__ or __x86_64__), as Apple's do. Stubs list
.tbd targets. A device stub has a shared export section for every device
target and a section of its own for symbols only some targets have
(objc_msgSend_stret on armv6 and armv7, for example). make-simulator-sdk.sh maps
each device target to the simulator targets that get its symbols.

To add an architecture: add its target here, add its own symbols with
scripts/tbd-add.py --targets, and add its Archs to SDKSettings.json.
"""

# .tbd targets, in the order stubs list them.
DEVICE = ["armv6-ios", "armv7-ios", "arm64-ios"]
SIMULATOR = ["arm64-ios-simulator", "x86_64-ios-simulator"]

# Which simulator targets get a device target's symbols. The simulator has
# no 32-bit architecture. arm64-only symbols (__chkstk_darwin, 128-bit
# division) exist on x86_64 too.
TO_SIMULATOR = {
    "armv6-ios": [],
    "armv7-ios": [],
    "arm64-ios": ["arm64-ios-simulator", "x86_64-ios-simulator"],
}

# SDKSettings Archs (clang -arch names).
SIMULATOR_ARCHS = ["arm64", "x86_64"]


def simulator_targets(device_targets):
    out = {t for d in device_targets for t in TO_SIMULATOR[d]}
    return [t for t in SIMULATOR if t in out]
