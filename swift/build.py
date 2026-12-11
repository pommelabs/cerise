#!/usr/bin/env python3
"""Builds the Swift half of the cerise SDKs.

Writes, into sdk/iPhoneOS.sdk/usr/lib/swift and
sdk/iPhoneSimulator.sdk/usr/lib/swift:

  <Module>.swiftmodule/<target>.swiftinterface   what swiftc imports
  libswift<Module>.tbd                           what the linker links against

for the standard library (Swift, SwiftOnoneSupport, _Concurrency), built from
the open-source Swift sources at the pinned tag, and for cerise's own overlays
in swift/overlays/. Apps link against the OS's Swift libraries, which are
never copied into an app (iOS has shipped them since 12.2), so the SDK only
describes them.

usage: swift/build.py --toolchain DIR [--swift-src DIR] [--jobs N]

--toolchain is a Swift toolchain's usr/ directory for the pinned version
(the Linux release from swift.org works). --swift-src is a checkout of
github.com/swiftlang/swift at the pinned tag; without it the script fetches
one into build/swift-src. See swift/README.md.
"""
import argparse
import concurrent.futures
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import swift_crypto  # noqa: E402
import swift_system  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent
SWIFT_TAG = "swift-6.4.3-RELEASE"
SWIFT_VERSION = "6.4.3"
DEPLOYMENT = "15.0"
# The OS version the libraries built from Swift's own sources (the standard
# library, _Concurrency, _StringProcessing, RegexBuilder, Observation, Cxx)
# are compiled for, as Apple compiles them for the OS they ship in. Their
# availability macros then give each API the OS version it arrived in; built
# for DEPLOYMENT instead, APIs from iOS 16 and later (Duration, Clock and
# others) would be marked iOS 15.0. The SDK's own version.
STDLIB_OS = json.loads((ROOT / "sdk/iPhoneOS.sdk/SDKSettings.json").read_text())["Version"]

# (SDK directory, triple used to build, file name stem Apple's layout uses)
TARGETS = [
    ("iPhoneOS.sdk", "arm64-apple-ios", "arm64-apple-ios"),
    ("iPhoneSimulator.sdk", "arm64-apple-ios-simulator", "arm64-apple-ios-simulator"),
    ("iPhoneSimulator.sdk", "x86_64-apple-ios-simulator", "x86_64-apple-ios-simulator"),
]
TBD_TARGETS = {"iPhoneOS.sdk": ["arm64-ios"],
               "iPhoneSimulator.sdk": ["arm64-ios-simulator", "x86_64-ios-simulator"]}

# Overlays, in dependency order: (module, current version of the OS library
# as an Xcode 27.2 build of conformance's hello-swift links it).
OVERLAYS = [
    # DarwinBoolean (which C's Boolean imports through), POSIXErrorCode,
    # MachErrorCode, errno, stdin/stdout/stderr and the type-generic math
    # functions.
    ("Darwin", "1.0.0"),
    ("ObjectiveC", "973.1.0"),
    # Has CGFloat (moved from CoreGraphics in iOS 14).
    ("CoreFoundation", "120.100.0"),
    # Mostly inlined into the app, but the geometry structs' Equatable
    # conformances live in the library (Expo's prebuilt frameworks link it).
    # cerise has no Xcode build that links it, so 1.0.0 is a placeholder.
    ("CoreGraphics", "1.0.0"),
    # DispatchQueue and the rest of Dispatch's Swift API, over the C
    # library's classes (which Dispatch.apinotes renames).
    ("Dispatch", "1.0.0"),
    # os_log(), Logger, os_signpost() and OSAllocatedUnfairLock.
    ("os", "1.0.0"),
    # @Observable and observation tracking: the Swift project's own library
    # (stdlib/public/Observation), built from the pinned tag like the
    # standard library. Its macros are the toolchain's ObservationMacros.
    ("Observation", "1.0.0"),
    ("Foundation", "1.0.0"),
    # StoreKit 2: Product, Transaction, VerificationResult and AppStore. On
    # iOS this Swift API is in StoreKit.framework (SWIFT_IN_FRAMEWORK).
    ("StoreKit", "1.0.0"),
    # CMTime's initializers, properties and operators.
    ("CoreMedia", "1.0.0"),
    # UTType. On iOS its Swift API is in this library, not in
    # UniformTypeIdentifiers.framework.
    ("UniformTypeIdentifiers", "1.0.0"),
    # CAFrameRateRange's initializer, which Flutter's engine calls.
    ("QuartzCore", "1.0.0"),
    # SymbolEffect and the content transitions, which UIKit's overlay uses.
    ("Symbols", "1.0.0"),
    ("UIKit", "1.0.0"),
    # INPlayMediaIntent's Bool? and Double? properties and initializers,
    # and INIntent's key-path image accessors.
    ("Intents", "1.0.0"),
    # WKWebView's Result-based and async methods (iOS 14).
    ("WebKit", "1.0.0"),
    # PhotosPickerItem, which is Transferable.
    ("PhotosUI", "1.0.0"),
    # SpeechAnalyzer and SpeechTranscriber (iOS 26). On iOS this Swift API
    # is in Speech.framework (SWIFT_IN_FRAMEWORK).
    ("Speech", "1.0.0"),
]

# Overlays cerise has no interface for yet: (library, current version; not
# checked against iOS's, so 1.0.0). Apps
# built with Xcode that use them autolink the library and reference its
# __swift_FORCE_LOAD_$_<library> symbol, so the SDK has a link stub that
# exports only that symbol. Godot's engine (libgodot.a) references these.
LINK_ONLY_OVERLAYS = [
    ("swiftAVFoundation", "1.0.0"),
    ("swiftAccelerate", "1.0.0"),
    ("swiftCoreAudio", "1.0.0"),
    ("swiftCoreImage", "1.0.0"),
    ("swiftCoreLocation", "1.0.0"),
    ("swiftCoreMIDI", "1.0.0"),
    ("swiftMetal", "1.0.0"),
    ("swiftOSLog", "1.0.0"),
    ("swiftSpatial", "1.0.0"),
    ("swiftXPC", "1.0.0"),
    ("swift_Builtin_float", "1.0.0"),
    ("swiftsimd", "1.0.0"),
]

# Extra flags an overlay needs: the private clang module of static inline
# helpers that its bodies call (swift/overlays/<Module>/shims), which its
# interface doesn't import.
OVERLAY_FLAGS = {
    "Dispatch": ["-I", str(ROOT / "swift/overlays/Dispatch/shims")],
    "os": ["-I", str(ROOT / "swift/overlays/os/shims")],
    # Data.bytes and Data.mutableBytes are spans with lifetimes (iOS 26).
    "Foundation": ["-I", str(ROOT / "swift/overlays/Foundation/shims"),
                   "-enable-experimental-feature", "Lifetimes"],
    # The version `canImport(UIKit, _version:)` checks. Without one the
    # check is ignored and passes, so packages compile code for UIKit APIs
    # cerise doesn't have (expo-status-bar gates iOS 27's vertical bar API on
    # 9127.0.85). This is an iOS 26 UIKit's version: cerise's UIKit covers
    # APIs up to iOS 26.
    "UIKit": ["-user-module-version", "9126.2"],
}

# Swift API that iOS exports from a framework rather than from the
# overlay's libswift<Module>.dylib: (overlay, framework, prefixes of the
# mangled names, or None for all of them). The symbols move from the
# overlay's .tbd to the framework's, so apps bind them where Apple's builds
# do (seen in what VLC built with Xcode 27.2 imports). On iOS the Swift API
# of Symbols is in Symbols.framework, and there is no libswiftSymbols.dylib.
# pomme finds them in the overlay's library (guest_parts in its loader).
SWIFT_IN_FRAMEWORK = [
    ("Symbols", "Symbols", None),
    ("Speech", "Speech", None),
    ("UIKit", "UIKit", [
        "$sSo25UISymbolContentTransitionC5UIKitE_7options",
        "$sSo6UIViewC5UIKitE19cornerConfiguration",
    ]),
]

# Cross-import overlays: (declaring module, bystanding module, overlay).
# A file that imports both of the first two also imports the third, as
# Swift reads it from <declaring>.swiftcrossimport/<bystander>.swiftoverlay
# beside the declaring module.
CROSS_IMPORTS = [
    ("StoreKit", "SwiftUI", "_StoreKit_SwiftUI"),
]

# Overlays whose OS library exports __swift_FORCE_LOAD_$_<library>, which
# apps built with Xcode (and Godot's prebuilt engine) reference.
FORCE_LOAD = {"Dispatch", "os", "QuartzCore"}

# Swift-only frameworks written for cerise, in swift/frameworks/<Module>/:
# (module, current version of the OS framework as an Xcode 27.2 build of
# conformance's hello-swiftui links it, the overlay it must be built after,
# the framework that apps link for it). They go in
# System/Library/Frameworks/<Module>.framework, like Apple's.
FRAMEWORKS = [
    # Foundation re-exports it and uses it, as on iOS, so it comes before
    # Foundation; it extends DispatchQueue, so after Dispatch. (Version: no
    # Xcode reference build links it yet.)
    ("Combine", "1.0.0", "os", "Combine"),
    # The UIKit overlay uses its ColorResource and ImageResource.
    ("DeveloperToolsSupport", "24.20.2", "Foundation", "DeveloperToolsSupport"),
    # Transferable and its representations. SwiftUI re-exports it, as on
    # iOS, and PhotosUI's overlay uses it.
    ("CoreTransferable", "1.0.0", "UIKit", "CoreTransferable"),
    # SwiftUI re-exports SwiftUICore, and apps link SwiftUI only.
    ("SwiftUICore", None, "UIKit", "SwiftUI"),
    ("SwiftUI", "8.1.13", "UIKit", "SwiftUI"),
    # Built from swift-crypto (swift/swift_crypto.py). (Version: no Xcode
    # reference build links it yet.)
    ("CryptoKit", "1.0.0", "Foundation", "CryptoKit"),
    # FilePath, FileDescriptor, Errno and the rest, built from swift-system
    # (swift/swift_system.py). It imports only Darwin. (Version: no Xcode
    # reference build links it yet.)
    ("System", "1.0.0", "Darwin", "System"),
    # SwiftUI's Quick Look modifier, a framework of its own on iOS.
    ("_QuickLook_SwiftUI", "1.0.0", "UIKit", "_QuickLook_SwiftUI"),
    # StoreKit's SwiftUI API (the purchase action), a cross-import overlay
    # of StoreKit and SwiftUI (CROSS_IMPORTS). (Version: no Xcode reference
    # build links it yet.)
    ("_StoreKit_SwiftUI", "1.0.0", "UIKit", "_StoreKit_SwiftUI"),
    # Live Text image analysis. (Version: no Xcode reference build links it
    # yet.)
    ("VisionKit", "1.0.0", "UIKit", "VisionKit"),
    # Path monitoring and endpoints. (Versions: no Xcode reference build
    # links these yet.)
    # WebKit's overlay re-exports it and extends WKWebsiteDataStore with its
    # ProxyConfiguration, as on iOS, so it comes before that overlay.
    ("Network", "1.0.0", "Intents", "Network"),
    # The on-device language model, which cerise doesn't have (iOS 26).
    ("FoundationModels", "1.0.0", "Foundation", "FoundationModels"),
    # Intents, entities and App Shortcuts.
    ("AppIntents", "1.0.0", "Foundation", "AppIntents"),
    # Live Activities, which cerise can't show. (Version: no Xcode
    # reference build links it yet.)
    ("ActivityKit", "1.0.0", "Foundation", "ActivityKit"),
    # WidgetCenter, and what widget extensions declare. It extends SwiftUI
    # and uses AppIntents, ActivityKit and the Intents overlay (intent
    # widgets' INIntent), so it comes after all of them.
    ("WidgetKit", "1.0.0", "Intents", "WidgetKit"),
    # Swift Charts: marks and the Chart view. (Version: no Xcode reference
    # build links it yet.)
    ("Charts", "1.0.0", "Intents", "Charts"),
    # Tips, shown with SwiftUI or UIKit. (Version: no Xcode reference build
    # links it yet.)
    ("TipKit", "1.0.0", "Intents", "TipKit"),
    # Language identification. (Version: no Xcode reference build links it
    # yet.)
    ("NaturalLanguage", "1.0.0", "Foundation", "NaturalLanguage"),
    # Siri's audio and video search requests (iOS 27). (Version: no Xcode
    # reference build links it yet.)
    ("MediaIntents", "1.0.0", "Foundation", "MediaIntents"),
    # App extensions a host app defines, discovers and launches (iOS 26
    # for the host side). (Version: no Xcode reference build links it yet.)
    ("ExtensionFoundation", "1.0.0", "Foundation", "ExtensionFoundation"),
]

# The -D conditions the Swift CMake build passes when building the standard
# library for Apple platforms (stdlib/cmake/modules/SwiftSource.cmake).
# Leaving one out silently drops API: without SWIFT_ENABLE_REFLECTION, for
# example, Mirror is unavailable.
STDLIB_DEFINES = [
    "SWIFT_ENABLE_REFLECTION", "SWIFT_RUNTIME_OS_VERSIONING",
    "SWIFT_STDLIB_ENABLE_UNICODE_DATA", "SWIFT_STDLIB_ENABLE_VECTOR_TYPES",
    "SWIFT_STDLIB_HAS_COMMANDLINE", "SWIFT_STDLIB_HAS_STDIN", "SWIFT_STDLIB_HAS_ENVIRON",
    "SWIFT_CONCURRENCY_USES_DISPATCH", "SWIFT_THREADING_DARWIN",
    "SWIFT_ENABLE_EXPERIMENTAL_CONCURRENCY", "SWIFT_ENABLE_EXPERIMENTAL_DISTRIBUTED",
    "SWIFT_ENABLE_EXPERIMENTAL_STRING_PROCESSING", "SWIFT_ENABLE_EXPERIMENTAL_OBSERVATION",
    "SWIFT_ENABLE_SYNCHRONIZATION",
]

STDLIB_FEATURES = [
    "Macros", "FreestandingMacros", "Extern", "BitwiseCopyable", "ValueGenerics",
    "AddressableParameters", "AddressableTypes", "AllowUnsafeAttribute",
    "SuppressedAssociatedTypesWithDefaults", "Reparenting", "Lifetimes",
    "BorrowAndMutateAccessors", "BorrowInout", "NonescapableTypes", "LifetimeDependence",
    "InoutLifetimeDependence", "LifetimeDependenceMutableAccessors",
]

SPARSE_PATHS = [
    "stdlib/public/core", "stdlib/public/SwiftShims", "stdlib/public/SwiftOnoneSupport",
    "stdlib/public/Concurrency", "stdlib/public/runtime", "stdlib/public/stubs",
    "stdlib/public/Cxx", "stdlib/public/Observation",
    "include/swift/Runtime", "/utils/gyb.py", "/utils/gyb_syntax_support",
    "/utils/SwiftIntTypes.py", "/utils/SwiftFloatingPointTypes.py",
    "/utils/availability-macros.def",
]


def run(cmd, **kw):
    r = subprocess.run(cmd, capture_output=True, text=True, **kw)
    if r.returncode != 0:
        sys.stderr.write(r.stdout + r.stderr)
        raise SystemExit("failed: " + " ".join(map(str, cmd[:6])) + " ...")
    return r


def fetch_swift_src(dest):
    if (dest / "stdlib/public/core/CMakeLists.txt").exists():
        if (dest / ".git").exists():
            # A checkout from before SPARSE_PATHS grew.
            run(["git", "-C", str(dest), "sparse-checkout", "set", "--no-cone", *SPARSE_PATHS])
        return
    dest.parent.mkdir(parents=True, exist_ok=True)
    run(["git", "clone", "--quiet", "--depth", "1", "--branch", SWIFT_TAG,
         "--filter=blob:none", "--sparse", "https://github.com/swiftlang/swift.git", str(dest)])
    run(["git", "-C", str(dest), "sparse-checkout", "set", "--no-cone", *SPARSE_PATHS])


def fetch_string_processing_src(dest):
    """swift-experimental-string-processing at the pinned tag: the sources of
    _RegexParser, _StringProcessing (regex literals and Regex) and
    RegexBuilder, which the Swift project builds into the standard library
    (stdlib/public/{RegexParser,StringProcessing,RegexBuilder})."""
    if (dest / "Sources/_StringProcessing").exists():
        return
    dest.parent.mkdir(parents=True, exist_ok=True)
    run(["git", "clone", "--quiet", "--depth", "1", "--branch", SWIFT_TAG,
         "https://github.com/swiftlang/swift-experimental-string-processing.git", str(dest)])


def resource_dir(toolchain, build):
    """The toolchain's lib/swift, minus the Linux-only modules that would
    shadow the SDK's, plus the parent module map Apple toolchains install so
    that clang finds SwiftShims."""
    rd = build / "resource-dir"
    if rd.exists():
        shutil.rmtree(rd)
    rd.mkdir(parents=True)
    for name in ("clang", "shims", "host", "apinotes"):
        src = toolchain / "lib/swift" / name
        if src.exists():
            os.symlink(src, rd / name)
    (rd / "module.modulemap").write_text(
        'extern module SwiftShims "shims/module.modulemap"\n'
        'extern module _SwiftConcurrencyShims "shims/module.modulemap"\n'
        'extern module SwiftOverlayShims "shims/module.modulemap"\n')
    return rd


def availability_flags(src):
    flags = []
    for line in (src / "utils/availability-macros.def").read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        flags += ["-Xfrontend", "-define-availability", "-Xfrontend", line]
        if line.startswith("SwiftStdlib "):
            # StdlibDeploymentTarget X is SwiftStdlib X, as the Swift build
            # defines it with SWIFT_STDLIB_ENABLE_STRICT_AVAILABILITY: the
            # OS versions Apple's SDKs give. The CMake default clamps it to
            # the deployment target instead, which here would mark APIs that
            # arrived in iOS 16 or later (Duration, Clock and others) as
            # iOS 15.0, so apps targeting iOS 15 could use them without an
            # availability check and then fail to launch there.
            flags += ["-Xfrontend", "-define-availability", "-Xfrontend",
                      line.replace("SwiftStdlib", "StdlibDeploymentTarget", 1)]
    return flags


def cmake_sources(cmake_file, first_list=True):
    """Swift sources named in the first split_embedded_sources() list."""
    text = cmake_file.read_text()
    blocks = text.split("split_embedded_sources(")
    names = []
    for block in blocks[1:3]:
        block = block.split("\n  )")[0]
        names += re.findall(r"^\s*(?:EMBEDDED|NORMAL)\s+([A-Za-z0-9_+/]+\.swift(?:\.gyb)?)\b",
                            block, flags=re.M)
    return names


def gyb(src, template, out):
    out.parent.mkdir(parents=True, exist_ok=True)
    run([sys.executable, str(src / "utils/gyb.py"), "-DCMAKE_SIZEOF_VOID_P=8",
         "--line-directive", "", "-o", str(out), str(template)])
    return out


def stdlib_sources(src, gen):
    core = src / "stdlib/public/core"
    files = []
    for name in cmake_sources(core / "CMakeLists.txt") + ["SIMDVector.swift"]:
        if name.endswith(".gyb"):
            files.append(gyb(src, core / name, gen / "core" / name[:-4]))
        else:
            files.append(core / name)
    for name in ("SIMDIntegerConcreteOperations", "SIMDFloatConcreteOperations",
                 "SIMDMaskConcreteOperations", "SIMDVectorTypes"):
        files.append(gyb(src, core / f"{name}.swift.gyb", gen / "core" / f"{name}.swift"))
    return files


def concurrency_sources(src, gen):
    conc = src / "stdlib/public/Concurrency"
    text = (conc / "CMakeLists.txt").read_text()
    block = text.split("set(SWIFT_RUNTIME_CONCURRENCY_SWIFT_SOURCES")[1].split(")")[0]
    names = re.findall(r"([A-Za-z0-9_+/]+\.swift)\b", block)
    # Darwin uses the Dispatch-based global executor.
    names += ["DispatchExecutor.swift", "CFExecutor.swift", "ExecutorImpl.swift"]
    files = [conc / n for n in names]
    for name in ("Task+init", "TaskGroup+addTask", "Task+immediate"):
        files.append(gyb(src, conc / f"{name}.swift.gyb", gen / "Concurrency" / f"{name}.swift"))
    return files


class Builder:
    def __init__(self, toolchain, src, build, rdir, sp_src):
        self.swiftc = toolchain / "bin/swiftc"
        self.src = src
        self.sp_src = sp_src
        self.build = build
        self.rdir = rdir
        self.avail = availability_flags(src)

    def stage_sdk(self, sdk_name, stem):
        """A copy of the SDK's headers and stubs with an empty usr/lib/swift,
        filled as modules are built."""
        stage = self.build / "stage" / stem
        if stage.exists():
            shutil.rmtree(stage)
        shutil.copytree(ROOT / "sdk" / sdk_name, stage, symlinks=True)
        swift_dir = stage / "usr/lib/swift"
        if swift_dir.exists():
            shutil.rmtree(swift_dir)
        swift_dir.mkdir(parents=True)
        # Clang doesn't notice API notes changes in cached modules.
        shutil.rmtree(self.build / "module-cache" / stem, ignore_errors=True)
        return stage

    def compile(self, stage, triple, stem, module, files, flags, link_name, install_name,
                framework=False, os_version=DEPLOYMENT):
        out = self.build / "out" / stem / module
        if out.exists():
            shutil.rmtree(out)
        out.mkdir(parents=True)
        if framework:
            mod_dir = (stage / "System/Library/Frameworks" / f"{module}.framework" / "Modules"
                       / f"{module}.swiftmodule")
        else:
            mod_dir = stage / "usr/lib/swift" / f"{module}.swiftmodule"
        mod_dir.mkdir(parents=True, exist_ok=True)
        cmd = [
            str(self.swiftc), "-target", triple.replace("-apple-ios", "-apple-ios" + os_version),
            "-sdk", str(stage), "-resource-dir", str(self.rdir),
            "-module-cache-path", str(self.build / "module-cache" / stem),
            "-module-name", module,
            # A Swift module in a framework autolinks `-framework <Module>`
            # by itself (ModuleFile::collectLinkLibraries); a link name
            # would add a `-l` the linker can't find.
            *(["-module-link-name", link_name] if link_name and not framework else []),
            "-swift-version", "5", "-O", "-wmo", "-parse-as-library",
            "-enable-library-evolution", "-library-level", "api",
            "-runtime-compatibility-version", "none",
            "-disable-autolinking-runtime-compatibility-dynamic-replacements",
            "-Xfrontend", "-disable-autolinking-runtime-compatibility-concurrency",
            "-experimental-skip-non-inlinable-function-bodies",
            "-emit-module", "-emit-module-path", str(out / f"{module}.swiftmodule"),
            "-emit-module-interface-path", str(mod_dir / f"{stem}.swiftinterface"),
            "-emit-private-module-interface-path", str(mod_dir / f"{stem}.private.swiftinterface"),
            *(["-emit-tbd", "-emit-tbd-path", str(out / "lib.tbd"),
               "-Xfrontend", "-tbd-install_name", "-Xfrontend", install_name]
              if link_name else []),
            *flags, *map(str, files),
        ]
        run(cmd)
        return out / "lib.tbd" if link_name else None

    def observation_sources(self, stem):
        """Observation's sources, with Locking.swift taking os_unfair_lock
        from the os module: Apple's Darwin module has os.lock as a
        submodule (Darwin.os.lock), cerise's os module has it as os.lock."""
        src = self.src / "stdlib/public/Observation/Sources/Observation"
        out = self.build / "observation-src" / stem
        if out.exists():
            shutil.rmtree(out)
        out.mkdir(parents=True)
        for f in sorted(src.glob("*.swift")):
            text = f.read_text()
            if f.name == "Locking.swift":
                text = text.replace("canImport(Darwin.os.lock)", "canImport(os.lock)")
                text = text.replace("import Darwin.os.lock", "import os.lock")
            (out / f.name).write_text(text)
        return sorted(out.glob("*.swift"))

    def string_processing(self, stage, triple, stem):
        """_StringProcessing and RegexBuilder, and the _RegexParser module
        they import. _RegexParser is built without library evolution, as the
        Swift project builds it, and stays out of the SDK: _StringProcessing
        imports it internally, so apps never see it."""
        srcs = self.sp_src / "Sources"
        no_implicit = ["-Xfrontend", "-disable-implicit-string-processing-module-import"]
        print(f"  {stem}: _RegexParser", flush=True)
        rp = self.build / "out" / stem / "_RegexParser"
        if rp.exists():
            shutil.rmtree(rp)
        rp.mkdir(parents=True)
        run([str(self.swiftc), "-target",
             triple.replace("-apple-ios", "-apple-ios" + STDLIB_OS),
             "-sdk", str(stage), "-resource-dir", str(self.rdir),
             "-module-cache-path", str(self.build / "module-cache" / stem),
             "-module-name", "_RegexParser", "-module-link-name", "swift_RegexParser",
             "-swift-version", "5", "-O", "-wmo", "-parse-as-library",
             "-runtime-compatibility-version", "none",
             "-experimental-skip-non-inlinable-function-bodies",
             "-enable-experimental-feature", "AllowRuntimeSymbolDeclarations",
             *no_implicit, *self.avail,
             "-emit-module", "-emit-module-path", str(rp / "_RegexParser.swiftmodule"),
             *map(str, sorted((srcs / "_RegexParser").rglob("*.swift")))])
        tbds = {}
        print(f"  {stem}: _StringProcessing", flush=True)
        tbds["_StringProcessing"] = self.compile(
            stage, triple, stem, "_StringProcessing",
            sorted((srcs / "_StringProcessing").rglob("*.swift")),
            ["-I", str(rp), "-D", "RESILIENT_LIBRARIES", *no_implicit, *self.avail],
            "swift_StringProcessing", "/usr/lib/swift/libswift_StringProcessing.dylib",
            os_version=STDLIB_OS)
        print(f"  {stem}: RegexBuilder", flush=True)
        tbds["RegexBuilder"] = self.compile(
            stage, triple, stem, "RegexBuilder",
            sorted((srcs / "RegexBuilder").rglob("*.swift")),
            ["-I", str(rp), *self.avail],
            "swiftRegexBuilder", "/usr/lib/swift/libswiftRegexBuilder.dylib",
            os_version=STDLIB_OS)
        return tbds

    def cxx(self, stage, triple, stem, features):
        """Cxx and CxxStdlib, the Swift overlays for C++ interop (String from
        std.string, C++ containers as Swift collections). Xcode has them in
        its toolchain; the Swift toolchains for Linux and Windows don't have
        iOS builds of them, so the SDK carries their interfaces and the
        libcxxshim module map (usr/lib/swift/<platform>/), which swiftc looks
        for in the SDK after the resource directory. Their code is
        @inlinable, so they have no library to link here."""
        cxx = self.src / "stdlib/public/Cxx"
        platform = "iphonesimulator" if triple.endswith("-simulator") else "iphoneos"
        shim_dir = stage / "usr/lib/swift" / platform
        shim_dir.mkdir(parents=True, exist_ok=True)
        for name in ("libcxxshim.modulemap", "libcxxshim.h", "libcxxstdlibshim.h"):
            shutil.copy(cxx / "cxxshim" / name, shim_dir / name)
        text = (cxx / "CMakeLists.txt").read_text().split("add_swift_target_library(swiftCxx")[1]
        names = re.findall(r"^\s+(\w+\.swift)$", text.split("SWIFT_COMPILE_FLAGS")[0], re.M)
        flags = ["-cxx-interoperability-mode=default", "-strict-memory-safety",
                 *features, *self.avail]
        print(f"  {stem}: Cxx", flush=True)
        self.compile(stage, triple, stem, "Cxx", [cxx / n for n in names],
                     [*flags, "-enable-experimental-feature", "BuiltinModule",
                      "-Xcc", "-nostdinc++"], None, None, os_version=STDLIB_OS)
        print(f"  {stem}: CxxStdlib", flush=True)
        self.compile(stage, triple, stem, "CxxStdlib",
                     [cxx / "std" / n for n in ("std.swift", "Chrono.swift", "String.swift")],
                     [*flags, "-Xfrontend", "-module-interface-preserve-types-as-written",
                      "-Xfrontend", "-disable-module-selectors-in-module-interface",
                      "-enable-experimental-feature", "AssumeResilientCxxTypes",
                      "-disable-upcoming-feature", "MemberImportVisibility"], None, None,
                     os_version=STDLIB_OS)

    def build_target(self, sdk_name, triple, stem):
        stage = self.stage_sdk(sdk_name, stem)
        gen = self.build / "gen" / stem  # one per target: they build in parallel
        shims = ["-I", str(self.src / "stdlib/public/SwiftShims/swift/shims")]
        features = [f for name in STDLIB_FEATURES for f in ("-enable-experimental-feature", name)]
        features += [f for name in STDLIB_DEFINES for f in ("-D", name)]
        stdlib_flags = [
            "-nostdimport", "-parse-stdlib", *shims, *features, *self.avail,
            "-Xfrontend", "-require-explicit-availability=ignore",
            "-Xfrontend", "-group-info-path", "-Xfrontend",
            str(self.src / "stdlib/public/core/GroupInfo.json"),
            "-Xfrontend", "-empty-abi-descriptor",
            "-Xfrontend", "-enable-experimental-concise-pound-file",
            "-strict-memory-safety", "-enable-upcoming-feature", "MemberImportVisibility",
            "-Xcc", "-DswiftCore_EXPORTS",
        ]
        tbds = {}
        print(f"  {stem}: Swift", flush=True)
        tbds["Core"] = self.compile(stage, triple, stem, "Swift", stdlib_sources(self.src, gen),
                                    stdlib_flags, "swiftCore", "/usr/lib/swift/libswiftCore.dylib",
            os_version=STDLIB_OS)
        print(f"  {stem}: SwiftOnoneSupport", flush=True)
        tbds["SwiftOnoneSupport"] = self.compile(
            stage, triple, stem, "SwiftOnoneSupport",
            [self.src / "stdlib/public/SwiftOnoneSupport/SwiftOnoneSupport.swift"],
            ["-parse-stdlib", "-strict-memory-safety", "-enable-experimental-feature",
             "AllowUnsafeAttribute", "-Xfrontend", "-disable-access-control", *self.avail],
            "swiftSwiftOnoneSupport", "/usr/lib/swift/libswiftSwiftOnoneSupport.dylib",
            os_version=STDLIB_OS)
        print(f"  {stem}: _Concurrency", flush=True)
        tbds["_Concurrency"] = self.compile(
            stage, triple, stem, "_Concurrency", concurrency_sources(self.src, gen),
            ["-parse-stdlib", "-I", str(self.src / "stdlib/public/Concurrency/InternalShims"),
             "-enable-experimental-feature", "IsolatedAny",
             "-strict-memory-safety", "-enable-experimental-feature", "AllowUnsafeAttribute",
             "-enable-experimental-feature", "Extern", *features, *self.avail,
             "-Xfrontend", "-swift-async-frame-pointer=always"],
            "swift_Concurrency", "/usr/lib/swift/libswift_Concurrency.dylib",
            os_version=STDLIB_OS)
        tbds.update(self.string_processing(stage, triple, stem))
        self.cxx(stage, triple, stem, features)
        def build_framework(module, linked):
            print(f"  {stem}: {module} framework", flush=True)
            fw = stage / "System/Library/Frameworks" / f"{module}.framework"
            if fw.exists():
                shutil.rmtree(fw)
            files = sorted((ROOT / "swift/frameworks" / module).glob("*.swift"))
            flags = []
            if module == "CryptoKit":
                # Built from swift-crypto (swift/swift_crypto.py).
                files, flags = self.crypto
            elif module == "System":
                # Built from swift-system (swift/swift_system.py).
                files, flags = self.system
            tbds[module] = self.compile(
                stage, triple, stem, module, files, flags, linked,
                f"/System/Library/Frameworks/{linked}.framework/{linked}", framework=True)

        for module, version in OVERLAYS:
            print(f"  {stem}: {module} overlay", flush=True)
            files = sorted((ROOT / "swift/overlays" / module).glob("*.swift"))
            extra = ["-Xfrontend", "-disable-objc-attr-requires-foundation-module"] \
                if module == "ObjectiveC" else []
            if module == "Observation":
                files = self.observation_sources(stem)
                extra = ["-enable-experimental-feature", "Macros",
                         "-enable-experimental-feature", "ExtensionMacros",
                         "-Xfrontend", "-disable-implicit-string-processing-module-import",
                         *self.avail]
            # Declarations that need modules cerise's runtime doesn't have yet;
            # see overlays/UIKit/Resources.swift.
            extra += ["-D", "CERISE_SDK_INTERFACE", *OVERLAY_FLAGS.get(module, [])]
            tbds[module] = self.compile(
                stage, triple, stem, module, files, extra,
                f"swift{module}" if version else None,
                f"/usr/lib/swift/libswift{module}.dylib",
                os_version=STDLIB_OS if module == "Observation" else DEPLOYMENT)
            for fw, _, after, linked in FRAMEWORKS:
                if after == module:
                    build_framework(fw, linked)
        return stage, tbds


def merge_tbds(paths, targets, current_version, extra_text=(), objc_classes=()):
    """One TBD for all of an SDK's targets: the union of each build's
    symbols, which in practice are the same."""
    symbols = {"text": set(), "data": set(), "weak": set(), "objc_class": set(objc_classes)}
    base = None
    for p in paths:
        d = json.loads(p.read_text())
        base = base or d
        for group in d["main_library"].get("exported_symbols", []):
            for kind in ("text", "data"):
                for k, names in group.get(kind, {}).items():
                    if k == "objc_class":
                        symbols["objc_class"].update(names)
                    else:
                        symbols["weak" if k == "weak" else kind].update(names)
    symbols["text"].update("_" + s for s in extra_text)
    symbols["text"] -= symbols["data"]
    lib = base["main_library"]
    lib["target_info"] = [{"target": t, "min_deployment": DEPLOYMENT} for t in targets]
    lib["current_versions"] = [{"version": current_version}]
    lib["compatibility_versions"] = [{"version": "1.0.0" if current_version != "0.0.0" else "0.0.0"}]
    exported = {"text": {"global": sorted(symbols["text"])},
                "data": {"global": sorted(symbols["data"])}}
    if symbols["weak"]:
        exported["text"]["weak"] = sorted(symbols["weak"])
    if symbols["objc_class"]:
        exported["data"]["objc_class"] = sorted(symbols["objc_class"])
    lib["exported_symbols"] = [exported]
    lib.pop("swift_abi", None)
    return json.dumps(base, indent=1, sort_keys=True) + "\n"


def add_to_tbd(tbd, names, key):
    """Adds names to a YAML .tbd's first export list `key` (symbols,
    weak-symbols), as scripts/export-c-symbols.py's update() does."""
    text = tbd.read_text()
    exports = text.index("exports:")
    m = re.compile(r"(\n    " + key + r":\s+\[)(.*?)(\])", re.S).search(text, exports)
    if not m:
        sym = re.compile(r"\n    symbols:\s+\[.*?\]", re.S).search(text, exports)
        pad = " " * (17 - len(key) - 1)
        tbd.write_text(text[:sym.end()] + f"\n    {key}:{pad}[ ]" + text[sym.end():])
        return add_to_tbd(tbd, names, key)
    old = {n.strip().strip("'") for n in m.group(2).replace("\n", " ").split(",") if n.strip()}
    lines, cur = [], ""
    for n in sorted(old | set(names)):
        n = f"'{n}'" if "$" in n else n
        if cur and len(cur) + len(n) + 2 > 76:
            lines.append(cur.rstrip())
            cur = ""
        cur += n + ", "
    lines.append(cur.rstrip().rstrip(","))
    body = " " + ("\n" + " " * 23).join(lines) + " "
    tbd.write_text(text[:m.start(2)] + body + text[m.end(2):])


def move_to_frameworks(swift_dir, frameworks):
    """Moves SWIFT_IN_FRAMEWORK's symbols from the overlays' .tbd files to
    the frameworks' (which scripts/export-c-symbols.py writes). Symbols are
    only added, so one dropped from the list stays until removed by hand."""
    for overlay, framework, prefixes in SWIFT_IN_FRAMEWORK:
        path = swift_dir / f"libswift{overlay}.tbd"
        d = json.loads(path.read_text())
        moved = {"symbols": set(), "weak-symbols": set()}
        for group in d["main_library"]["exported_symbols"]:
            for kind in group.values():
                for k, names in kind.items():
                    if k == "objc_class":
                        continue
                    keep = []
                    for n in names:
                        if n.startswith("__swift_FORCE_LOAD_$_") or (
                                prefixes is not None
                                and not any(n[1:].startswith(p) for p in prefixes)):
                            keep.append(n)
                        else:
                            moved["weak-symbols" if k == "weak" else "symbols"].add(n)
                    kind[k] = keep
        if prefixes is not None and not moved["symbols"]:
            raise SystemExit(f"SWIFT_IN_FRAMEWORK: nothing in {overlay} matches {prefixes}")
        path.write_text(json.dumps(d, indent=1, sort_keys=True) + "\n")
        tbd = frameworks / f"{framework}.framework/{framework}.tbd"
        for key, names in moved.items():
            if names:
                add_to_tbd(tbd, names, key)


def runtime_symbols(src, macro_set, dirs):
    sys.path.insert(0, str(ROOT / "swift/tools"))
    import runtime_syms
    return runtime_syms.scan(macro_set, [src / d for d in dirs])


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--toolchain", required=True, type=pathlib.Path)
    ap.add_argument("--swift-src", type=pathlib.Path)
    ap.add_argument("--swift-crypto-src", type=pathlib.Path,
                    help=f"a checkout of apple/swift-crypto at {swift_crypto.TAG}")
    ap.add_argument("--swift-system-src", type=pathlib.Path,
                    help=f"a checkout of apple/swift-system at {swift_system.TAG}")
    ap.add_argument("--build-dir", type=pathlib.Path, default=ROOT / "build/swift")
    ap.add_argument("--jobs", type=int, default=3)
    args = ap.parse_args()

    toolchain = args.toolchain.resolve()
    version = run([str(toolchain / "bin/swiftc"), "--version"]).stdout
    if f"Swift version {SWIFT_VERSION} " not in version:
        raise SystemExit(f"need Swift {SWIFT_VERSION}, got: {version.splitlines()[0]}")
    build = args.build_dir.resolve()
    src = (args.swift_src or build / "swift-src").resolve()
    print(f"Swift sources: {src}", flush=True)
    fetch_swift_src(src)
    sp_src = build / "string-processing-src"
    fetch_string_processing_src(sp_src)
    rdir = resource_dir(toolchain, build)
    builder = Builder(toolchain, src, build, rdir, sp_src)
    crypto_src = swift_crypto.fetch(args.swift_crypto_src or build / "swift-crypto-src")
    builder.crypto = swift_crypto.prepare(crypto_src, build / "cryptokit")
    builder.system = swift_system.prepare(
        swift_system.fetch(args.swift_system_src or build / "swift-system-src"))

    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        results = list(pool.map(lambda t: builder.build_target(*t), TARGETS))

    core_rt = runtime_symbols(src, "core", ["stdlib/public/runtime", "stdlib/public/stubs",
                                            "include/swift/Runtime", "stdlib/public/SwiftShims"])
    sys.path.insert(0, str(ROOT / "swift/tools"))
    import runtime_syms
    core_rt += runtime_syms.builtin_metadata(src / "include/swift/Runtime/BuiltinTypes.def")
    conc_rt = runtime_symbols(src, "concurrency", ["stdlib/public/Concurrency",
                                                   "include/swift/Runtime"])
    # The root class of Swift classes that have no Objective-C superclass
    # (stdlib/public/runtime/SwiftObject.mm).
    libs = {"Core": ("swiftCore", "0.0.0", core_rt, ["_TtCs12_SwiftObject"]),
            "SwiftOnoneSupport": ("swiftSwiftOnoneSupport", "0.0.0", (), ()),
            "_Concurrency": ("swift_Concurrency", "0.0.0", conc_rt, ()),
            "_StringProcessing": ("swift_StringProcessing", "0.0.0", (), ()),
            "RegexBuilder": ("swiftRegexBuilder", "0.0.0", (), ())}
    for module, version in OVERLAYS:
        if version:
            libs[module] = (f"swift{module}", version, (), ())

    for sdk_name, targets in TBD_TARGETS.items():
        dest = ROOT / "sdk" / sdk_name / "usr/lib/swift"
        if dest.exists():
            shutil.rmtree(dest)
        dest.mkdir(parents=True)
        mine = [(t, r) for t, r in zip(TARGETS, results) if t[0] == sdk_name]
        for key, (lib, cur, extra, classes) in libs.items():
            text = merge_tbds([r[1][key] for _, r in mine], targets, cur, extra, classes)
            if key in FORCE_LOAD:
                d = json.loads(text)
                data = d["main_library"]["exported_symbols"][0]["data"]
                data["global"] = sorted(set(data["global"]) | {f"__swift_FORCE_LOAD_$_{lib}"})
                text = json.dumps(d, indent=1, sort_keys=True) + "\n"
            (dest / f"lib{lib}.tbd").write_text(text)
        move_to_frameworks(dest, ROOT / "sdk" / sdk_name / "System/Library/Frameworks")
        template = json.loads((dest / "libswiftUIKit.tbd").read_text())
        for lib, cur in LINK_ONLY_OVERLAYS:
            d = json.loads(json.dumps(template))
            m = d["main_library"]
            m["install_names"] = [{"name": f"/usr/lib/swift/lib{lib}.dylib"}]
            m["current_versions"] = [{"version": cur}]
            m["exported_symbols"] = [{"data": {"global": [f"__swift_FORCE_LOAD_$_{lib}"]}}]
            (dest / f"lib{lib}.tbd").write_text(json.dumps(d, indent=1, sort_keys=True) + "\n")
        frameworks = ROOT / "sdk" / sdk_name / "System/Library/Frameworks"
        for module, version, _, _ in FRAMEWORKS:
            fw = frameworks / f"{module}.framework"
            if fw.exists():
                shutil.rmtree(fw)
            (fw / "Modules" / f"{module}.swiftmodule").mkdir(parents=True)
            if version:
                # The framework's own symbols and those of the modules it
                # re-exports (whose link name is this framework).
                parts = [m for m, _, _, linked in FRAMEWORKS if linked == module]
                text = merge_tbds([r[1][m] for m in parts for _, r in mine], targets, version)
                # @_originallyDefinedIn(module: "SwiftUI", iOS 18.0) makes
                # the compiler hide SwiftUICore's symbols before iOS 18
                # ($ld$hide$os...), when they were in SwiftUI. Here they are
                # in SwiftUI, so they must not be hidden.
                d = json.loads(text)
                for group in d["main_library"]["exported_symbols"]:
                    for kind in group.values():
                        for k, names in kind.items():
                            kind[k] = [n for n in names if not n.startswith("$ld$hide$")]
                text = json.dumps(d, indent=1, sort_keys=True) + "\n"
            else:
                # A module whose symbols another framework exports. Its
                # module still autolinks this framework, so give the linker
                # a library with no symbols: never referenced, it gets no
                # load command, as apps built with Xcode have none.
                d = json.loads(merge_tbds([r[1][module] for _, r in mine], targets, "1.0.0"))
                lib = d["main_library"]
                lib["install_names"] = [
                    {"name": f"/System/Library/Frameworks/{module}.framework/{module}"}]
                lib["exported_symbols"] = []
                text = json.dumps(d, indent=1, sort_keys=True) + "\n"
            (fw / f"{module}.tbd").write_text(text)
        for (_, _, stem), (stage, _) in mine:
            for platform in stage.joinpath("usr/lib/swift").glob("iphone*"):
                shutil.copytree(platform, dest / platform.name, dirs_exist_ok=True)
            mods = [(m, dest / m.name)
                    for m in sorted((stage / "usr/lib/swift").glob("*.swiftmodule"))]
            mods += [(stage / "System/Library/Frameworks" / f"{m}.framework/Modules/{m}.swiftmodule",
                      frameworks / f"{m}.framework/Modules/{m}.swiftmodule")
                     for m, _, _, _ in FRAMEWORKS]
            for mod, out in mods:
                out.mkdir(exist_ok=True)
                for f in mod.glob(f"{stem}.*swiftinterface"):
                    text = f.read_text()
                    # Absolute build paths would make the output differ by machine.
                    text = text.replace(str(build), "$BUILD").replace(str(src), "$SWIFT_SRC")
                    (out / f.name).write_text(text)
        for declaring, bystander, overlay in CROSS_IMPORTS:
            d = dest / f"{declaring}.swiftcrossimport"
            d.mkdir(exist_ok=True)
            (d / f"{bystander}.swiftoverlay").write_text(
                f"---\nversion: 1\nmodules:\n  - name: {overlay}\n")
        print(f"wrote {dest.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
