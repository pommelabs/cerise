"""System, built from swift-system.

swift-system (github.com/apple/swift-system, Apache 2.0 with the Runtime
Library Exception) is the open-source version of the System module that
iOS has had since iOS 14: FilePath, FileDescriptor, Errno,
FilePermissions and so on. SwiftPM builds it as SystemPackage; cerise
builds it as System, the way iOS has it, with the availability that
swift-system's Package.swift gives each version for Apple's systems.

The sources aren't changed. Two parts are left out:

- IORing, which is Linux's io_uring (SwiftPM leaves it out on Apple
  platforms too).
- MachPort.swift, which needs a `Darwin.Mach` submodule that cerise's
  Darwin module doesn't have yet.

CSystem, the C target that System imports with `internal import`, stays
out of System's interface; its shims.c goes into the library.
"""
import pathlib
import subprocess

TAG = "1.9.1"
URL = "https://github.com/apple/swift-system.git"
DEFINES = ["SYSTEM_PACKAGE_DARWIN"]
DROP_DIRS = {"IORing"}
DROP = {"MachPort.swift"}
# Package.swift's availability list: (version, availability on Apple's
# systems).
AVAILABILITY = [
    ("0.0.1", "macOS 11.0, iOS 14.0, watchOS 7.0, tvOS 14.0"),
    ("0.0.2", "macOS 12.0, iOS 15.0, watchOS 8.0, tvOS 15.0"),
    ("0.0.3", "macOS 12.3, iOS 15.4, watchOS 8.5, tvOS 15.4"),
    ("1.1.0", "macOS 12.3, iOS 15.4, watchOS 8.5, tvOS 15.4"),
    ("1.1.1", "macOS 14.4, iOS 17.4, watchOS 10.4, tvOS 17.4"),
    ("1.2.0", "macOS 14.4, iOS 17.4, watchOS 10.4, tvOS 17.4"),
    ("1.2.1", "macOS 14.4, iOS 17.4, watchOS 10.4, tvOS 17.4"),
    ("1.3.0", "macOS 14.4, iOS 17.4, watchOS 10.4, tvOS 17.4"),
    ("1.3.1", "macOS 14.4, iOS 17.4, watchOS 10.4, tvOS 17.4, visionOS 1.0"),
    ("1.3.2", "macOS 14.4, iOS 17.4, watchOS 10.4, tvOS 17.4, visionOS 1.0"),
    ("1.4.0", "macOS 14.4, iOS 17.4, watchOS 10.4, tvOS 17.4, visionOS 1.0"),
    ("1.7.0", "macOS 27.0, iOS 27.0, watchOS 27.0, tvOS 27.0, visionOS 27.0"),
    ("1.9.0", "macOS 9999, iOS 9999, watchOS 9999, tvOS 9999, visionOS 9999"),
    ("199", "macOS 9999, iOS 9999, watchOS 9999, tvOS 9999, visionOS 9999"),
]


def fetch(dest):
    dest = pathlib.Path(dest)
    if (dest / "Sources/System").exists():
        return dest
    dest.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["git", "clone", "--quiet", "--depth", "1", "--branch", TAG, URL, str(dest)],
                   check=True)
    return dest


def prepare(src):
    """Returns the System module's Swift files and swiftc flags."""
    src = pathlib.Path(src)
    root = src / "Sources/System"
    files = []
    for f in sorted(root.rglob("*.swift")):
        rel = f.relative_to(root)
        if rel.parts[0] in DROP_DIRS or rel.as_posix() in DROP:
            continue
        files.append(f)
    flags = [*[a for d in DEFINES for a in ("-D", d)],
             "-enable-experimental-feature", "Lifetimes",
             "-enable-upcoming-feature", "MemberImportVisibility",
             *[a for v, av in AVAILABILITY
               for a in ("-Xfrontend", "-define-availability",
                         "-Xfrontend", f"System {v}:{av}")],
             "-I", str(src / "Sources/CSystem/include")]
    return files, flags


def c_sources(src):
    """CSystem's shims: [(file, [flags])]."""
    c = pathlib.Path(src) / "Sources/CSystem"
    return [(c / "shims.c", ["-I", str(c / "include")])]
