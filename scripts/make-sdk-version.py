#!/usr/bin/env python3
"""Writes cerise as an older iOS SDK, such as 26.4, into a directory laid
out like this repository's (sdk/iPhoneOS.sdk, sdk/iPhoneSimulator.sdk and
platforms/), for banane to register next to the current one.

cerise is one SDK. An older version differs only in the version it gives:
SDKSettings, the platforms' Info.plist and __IPHONE_OS_VERSION_MAX_ALLOWED.
So an app built with it takes its code paths for that SDK, is stamped with
it (LC_BUILD_VERSION, DTSDKName, DTPlatformVersion), and the runtime gives
it that release's behaviour (runtime/cerise-runtime/src/sdk.rs). API newer
than the version stays declared, tagged with the version that introduced it.

cerise supports the current iOS SDK and the latest release of the one
before it.

Usage: scripts/make-sdk-version.py 26.4 build/cerise-26.4
"""
import importlib.util
import json
import pathlib
import re
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True
SDKS = ["iPhoneOS", "iPhoneSimulator"]
AVAILABILITY = "usr/include/Availability.h"
MAX_ALLOWED = re.compile(r"^#define __IPHONE_OS_VERSION_MAX_ALLOWED (__IPHONE_\w+)$", re.M)


def key(version):
    return tuple(int(p) for p in version.split("."))


def set_version(settings, old, new):
    settings["Version"] = new
    settings["CanonicalName"] = settings["CanonicalName"].replace(old, new)
    settings["DisplayName"] = settings["DisplayName"].replace(old, new)
    for d in [settings, *settings["SupportedTargets"].values()]:
        d["MaximumDeploymentTarget"] = f"{new}.99"
        d["DefaultDeploymentTarget"] = new


def main(version, out):
    current = json.loads((ROOT / "sdk/iPhoneOS.sdk/SDKSettings.json").read_text())["Version"]
    if key(version) >= key(current):
        sys.exit(f"{version} is not older than cerise's SDK ({current})")
    macro = "__IPHONE_" + "_".join(version.split("."))
    header = (ROOT / "sdk/iPhoneOS.sdk" / AVAILABILITY).read_text()
    if not re.search(rf"^#define {macro} ", header, re.M):
        sys.exit(f"{AVAILABILITY} defines no {macro}")
    if out.exists():
        if not (out / "sdk/iPhoneOS.sdk/SDKSettings.json").is_file():
            sys.exit(f"{out} exists and was not written by this script")
        shutil.rmtree(out)

    for name in SDKS:
        sdk = out / "sdk" / f"{name}.sdk"
        shutil.copytree(ROOT / "sdk" / f"{name}.sdk", sdk, symlinks=True)
        path = sdk / "SDKSettings.json"
        settings = json.loads(path.read_text())
        set_version(settings, current, version)
        path.write_text(json.dumps(settings, indent=2) + "\n")
        path = sdk / AVAILABILITY
        text, n = MAX_ALLOWED.subn(f"#define __IPHONE_OS_VERSION_MAX_ALLOWED {macro}", path.read_text())
        if n != 1:
            sys.exit(f"{path} does not define __IPHONE_OS_VERSION_MAX_ALLOWED once")
        path.write_text(text)

    spec = importlib.util.spec_from_file_location("platform_files", ROOT / "scripts/make-platform-files.py")
    platform_files = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(platform_files)
    platform_files.main(out.resolve())
    print(f"wrote cerise iOS {version} to {out}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__.strip().splitlines()[-1])
    main(sys.argv[1], pathlib.Path(sys.argv[2]))
