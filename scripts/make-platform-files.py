#!/usr/bin/env python3
"""Writes the files that describe cerise's SDKs and platforms to build systems
that read Xcode's layout, such as Swift Build:

- sdk/<SDK>.sdk/SDKSettings.plist: SDKSettings.json as a property list.
- platforms/<Platform>.platform/Info.plist: the platform's name, identifier
  and the keys every app's Info.plist gets (CFBundleSupportedPlatforms,
  DTPlatformName, MinimumOSVersion, ...).

SDKSettings.json is the source; run this after changing it. With a
directory argument, writes them for the copy of sdk/ and platforms/ there
instead (see make-sdk-version.py). The key names
are the ones Swift Build reads (SWBCore/PlatformRegistry.swift and
SDKRegistry.swift in github.com/swiftlang/swift-build).
"""
import json
import pathlib
import plistlib

ROOT = pathlib.Path(__file__).resolve().parent.parent

PLATFORMS = [
    # (SDK and platform directory name, platform name, description, CFBundleSupportedPlatforms)
    ("iPhoneOS", "iphoneos", "iOS", "iPhoneOS"),
    ("iPhoneSimulator", "iphonesimulator", "iOS Simulator", "iPhoneSimulator"),
]


def main(root=ROOT):
    for dirname, name, description, supported in PLATFORMS:
        sdk = root / "sdk" / f"{dirname}.sdk"
        settings = json.loads((sdk / "SDKSettings.json").read_text())
        settings["IsBaseSDK"] = "YES"
        with open(sdk / "SDKSettings.plist", "wb") as f:
            plistlib.dump(settings, f, sort_keys=True)

        version = settings["Version"]
        info = {
            "Type": "Platform",
            "Name": name,
            "Identifier": f"com.apple.platform.{name}",
            "Version": version,
            "Description": description,
            "FamilyName": "iOS",
            "FamilyDisplayName": "iOS",
            "FamilyIdentifier": "ios",
            "DefaultProperties": {
                "PLATFORM_NAME": name,
                "DEFAULT_COMPILER": "com.apple.compilers.llvm.clang.1_0",
                "DEPLOYMENT_TARGET_SETTING_NAME": "IPHONEOS_DEPLOYMENT_TARGET",
                # As Xcode's iOS platforms: strings files are copied into
                # the bundle as binary plists, PNGs through copypng.
                "STRINGS_FILE_OUTPUT_ENCODING": "binary",
                "COMPRESS_PNG_FILES": "YES",
                "STRIP_PNG_TEXT": "YES",
            },
            # Merged into every app's Info.plist. Xcode also writes build
            # numbers of the SDK, Xcode and the Mac (DTSDKBuild, DTXcode,
            # BuildMachineOSBuild, ...); cerise has no such builds to name.
            "AdditionalInfo": {
                "CFBundleSupportedPlatforms": [supported],
                "DTCompiler": "$(GCC_VERSION)",
                "DTPlatformName": name,
                "DTPlatformVersion": version,
                "DTSDKName": "$(SDK_NAME)",
                "MinimumOSVersion": "$($(DEPLOYMENT_TARGET_SETTING_NAME))",
            },
        }
        out = root / "platforms" / f"{dirname}.platform"
        out.mkdir(parents=True, exist_ok=True)
        with open(out / "Info.plist", "wb") as f:
            plistlib.dump(info, f, sort_keys=True)
        print(f"wrote {out.relative_to(root)}/Info.plist and {sdk.relative_to(root)}/SDKSettings.plist")


if __name__ == "__main__":
    import sys

    main(pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT)
