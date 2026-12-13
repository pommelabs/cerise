#!/usr/bin/env python3
"""Builds the system root that pomme runs Swift apps with.

iOS ships some libraries as real arm64 code in /usr/lib, and apps link them
there instead of embedding them. cerise implements most system libraries as
host code (runtime/), but these are compiled for arm64 iOS from source:

  usr/lib/swift/libswiftCore.dylib        the Swift runtime and standard
                                          library (github.com/swiftlang/swift)
  usr/lib/swift/libswift_Concurrency.dylib
                                          the concurrency runtime (same source)
  usr/lib/swift/libswift_StringProcessing.dylib
  usr/lib/swift/libswiftRegexBuilder.dylib
                                          Regex and RegexBuilder
                                          (swift-experimental-string-
                                          processing, as the Swift project
                                          builds them into the stdlib)
  usr/lib/swift/libswift<Overlay>.dylib   cerise's Swift overlays
                                          (swift/overlays/), with their bodies
  System/Library/Frameworks/<F>.framework the Swift-only frameworks
                                          (swift/frameworks/): SwiftUI and
                                          DeveloperToolsSupport
  usr/lib/libc++.1.dylib                  libc++ and libc++abi
  usr/lib/libc++abi.dylib                 (github.com/llvm/llvm-project)
  usr/lib/system/libunwind.dylib          libunwind, which libSystem
                                          re-exports on iOS
  usr/lib/libxml2.2.dylib                 libxml2 2.9.14, the version iOS's
                                          headers declare
                                          (gitlab.gnome.org/GNOME/libxml2)

The output is a folder laid out like the device's root file system. pomme
loads from it when POMME_SYSTEM_ROOT names it.

    swift/build-runtime.py --toolchain ~/swift-6.4.3-RELEASE-ubuntu24.04/usr

Needs the Swift 6.4.3 toolchain for Linux, LLVM's ld64.lld (the one in Swift
toolchains can't link for iOS; --ld, default: ld64.lld on PATH), CMake 3.29 or
newer and Ninja. Sources are fetched into build/runtime/ unless --swift-src
and --llvm-src point at checkouts of the pinned tags. Builds against
sdk/iPhoneOS.sdk.
"""
import argparse
import concurrent.futures
import importlib.util
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location("sdk_build", ROOT / "swift/build.py")
sdk_build = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(sdk_build)
swift_crypto = sdk_build.swift_crypto
swift_system = sdk_build.swift_system

SWIFT_TAG = sdk_build.SWIFT_TAG
DEPLOYMENT = sdk_build.DEPLOYMENT
TRIPLE = f"arm64-apple-ios{DEPLOYMENT}"
LLVM_TAG = "llvmorg-21.1.8"
LIBXML2_TAG = "v2.9.14"

SWIFT_SPARSE = [
    "/Runtimes", "/stdlib", "/include", "/cmake", "/CMakeLists.txt",
    "/utils/*.py", "/utils/gyb", "/utils/gyb_syntax_support", "/utils/line-directive",
    "/utils/availability-macros.def", "/utils/UnicodeData",
    "/lib/Demangling", "/lib/Threading", "/lib/Basic",
]
LLVM_SPARSE = [
    "/runtimes", "/libcxx", "/libcxxabi", "/libunwind", "/cmake", "/llvm/cmake",
    "/llvm/utils/llvm-lit", "/llvm/utils/lit", "/third-party",
    "/compiler-rt/lib/builtins", "/libc/shared", "/libc/src/__support", "/libc/hdr",
    "/libc/include/llvm-libc-macros", "/libc/include/llvm-libc-types", "/libc/config",
]

# compiler-rt builtins the libraries call: 128-bit division, and the
# availability checks behind `if #available`.
BUILTINS = ["divti3", "modti3", "udivti3", "umodti3", "udivmodti4", "divmodti4",
            "os_version_check"]

# Private libSystem functions libswift_Concurrency calls.
CONCURRENCY_SPI = ["dispatch_async_swift_job", "voucher_adopt", "voucher_copy",
                   "os_unfair_recursive_lock_lock_with_options",
                   "os_unfair_recursive_lock_unlock"]

# Overlays with a library, in dependency order (see OVERLAYS in build.py).
OVERLAYS = [m for m, version in sdk_build.OVERLAYS if version]
OVERLAY_LINKS = {
    "Darwin": [],
    "ObjectiveC": ["-lobjc"],
    "CoreFoundation": ["-framework", "CoreFoundation"],
    "CoreGraphics": ["-framework", "CoreGraphics", "-lswiftCoreFoundation"],
    "Dispatch": ["-lobjc", "-lswiftObjectiveC"],
    "os": ["-lobjc", "-lswiftObjectiveC"],
    "Observation": [],
    "Foundation": ["-lobjc", "-framework", "Foundation", "-lswiftObjectiveC",
                   "-lswiftCoreFoundation", "-lswiftDispatch", "-framework", "Combine"],
    "CoreMedia": ["-framework", "CoreMedia", "-lswiftCoreFoundation"],
    "UniformTypeIdentifiers": [],
    "QuartzCore": ["-lobjc", "-framework", "QuartzCore"],
    "Symbols": ["-lobjc", "-framework", "Foundation", "-framework", "Symbols",
                "-lswiftFoundation", "-lswiftCoreFoundation", "-lswiftObjectiveC"],
    "UIKit": ["-lobjc", "-framework", "Foundation", "-framework", "UIKit",
              "-lswiftFoundation", "-lswiftCoreFoundation", "-lswiftObjectiveC", "-lswiftSymbols"],
    "Intents": ["-lobjc", "-framework", "Foundation", "-framework", "Intents",
                "-lswiftFoundation", "-lswiftCoreFoundation", "-lswiftObjectiveC"],
    "WebKit": ["-lobjc", "-framework", "Foundation", "-framework", "WebKit", "-framework", "UIKit",
               "-lswiftFoundation", "-lswiftCoreFoundation", "-lswiftObjectiveC", "-lswiftUIKit",
               "-framework", "Network"],
    "PhotosUI": ["-lobjc", "-framework", "Foundation", "-framework", "PhotosUI",
                 "-framework", "CoreTransferable", "-lswiftFoundation", "-lswiftObjectiveC"],
    "StoreKit": ["-lobjc", "-framework", "Foundation", "-framework", "StoreKit",
                 "-lswiftFoundation", "-lswiftObjectiveC"],
    "Speech": ["-lobjc", "-framework", "Foundation", "-framework", "Speech", "-framework", "AVFAudio",
               "-lswiftFoundation", "-lswiftObjectiveC"],
}

# Swift-only frameworks with a library in the system root, in dependency
# order: (framework, the modules compiled into its library, what it links).
# SwiftUI's library holds SwiftUICore too: on iOS, SwiftUI re-exports
# SwiftUICore, and apps link SwiftUI's install name for both (see
# FRAMEWORKS in build.py).
# Frameworks built with the overlays, just before the overlay that uses them:
# Foundation's overlay uses Combine, WebKit's re-exports Network, and
# PhotosUI's uses CoreTransferable.
EARLY_FRAMEWORKS = {"Foundation": ("Combine",), "WebKit": ("Network",),
                    "PhotosUI": ("CoreTransferable",)}

# Frameworks whose Swift API is in /usr/lib/swift on iOS: an app built
# with Xcode links the framework, and ld64 records the public library the
# framework re-exports, so the app loads that library and binds the
# framework's Swift symbols to it (NWPathMonitor in libswiftNetwork.dylib).
# Here the Swift API is in the framework's own library, so the system root
# gets a library of that name which re-exports the framework.
SWIFT_LIBRARIES = {"Network": "libswiftNetwork.dylib"}

RUNTIME_FRAMEWORKS = [
    # Expo's modules use @Published, ObservableObject and MD5 digests. Built
    # before the Foundation overlay, which uses it (NotificationCenter's
    # publisher, RunLoop as a scheduler), as on iOS.
    ("Combine", ["Combine"], ["-lobjc", "-lswiftObjectiveC", "-lswiftDispatch", "-lswiftDarwin"]),
    # swift-crypto's API over BoringSSL, which is partly C++.
    ("CryptoKit", ["CryptoKit"],
     ["-lobjc", "-framework", "Foundation", "-lswiftFoundation", "-lswiftObjectiveC", "-lc++"]),
    # swift-system's API as System, with its C shims.
    ("System", ["System"], ["-lswiftDarwin"]),
    ("Network", ["Network"],
     ["-lobjc", "-framework", "Foundation", "-lswiftFoundation",
      "-lswiftObjectiveC", "-lswiftDispatch"]),
    ("FoundationModels", ["FoundationModels"],
     ["-lobjc", "-framework", "Foundation", "-lswiftFoundation", "-lswiftObjectiveC"]),
    ("CoreTransferable", ["CoreTransferable"],
     ["-lobjc", "-framework", "Foundation", "-lswiftFoundation", "-lswiftObjectiveC",
      "-lswiftUniformTypeIdentifiers"]),
    ("AppIntents", ["AppIntents"],
     ["-lobjc", "-framework", "Foundation", "-framework", "CoreSpotlight", "-lswiftFoundation",
      "-lswiftObjectiveC"]),
    ("VisionKit", ["VisionKit"],
     ["-lobjc", "-framework", "Foundation", "-framework", "UIKit", "-lswiftFoundation",
      "-lswiftObjectiveC", "-lswiftUIKit", "-lswiftCoreGraphics"]),
    ("DeveloperToolsSupport", ["DeveloperToolsSupport"],
     ["-lobjc", "-framework", "Foundation", "-lswiftFoundation", "-lswiftObjectiveC"]),
    ("SwiftUI", ["SwiftUICore", "SwiftUI"],
     ["-lobjc", "-framework", "Foundation", "-framework", "UIKit", "-framework", "CoreGraphics",
      "-framework", "DeveloperToolsSupport", "-framework", "Combine",
      "-framework", "QuartzCore", "-framework", "CoreTransferable", "-framework", "Symbols",
      "-lswiftFoundation", "-lswiftUIKit", "-lswiftCoreGraphics", "-lswiftCoreFoundation",
      "-lswiftObjectiveC", "-lswiftDispatch", "-lswiftDarwin", "-lswiftSymbols",
      "-lswiftObservation"]),
    ("ActivityKit", ["ActivityKit"],
     ["-lobjc", "-framework", "Foundation", "-lswiftFoundation", "-lswiftObjectiveC"]),
    # After SwiftUI, AppIntents and ActivityKit, which it extends and uses.
    ("WidgetKit", ["WidgetKit"],
     ["-lobjc", "-framework", "Foundation", "-framework", "UIKit", "-framework", "SwiftUI",
      "-framework", "AppIntents", "-framework", "ActivityKit", "-framework", "Intents",
      "-lswiftFoundation", "-lswiftObjectiveC", "-lswiftUIKit", "-lswiftIntents"]),
    ("Charts", ["Charts"],
     ["-lobjc", "-framework", "Foundation", "-framework", "UIKit", "-framework", "SwiftUI",
      "-lswiftFoundation", "-lswiftObjectiveC", "-lswiftUIKit"]),
    ("_StoreKit_SwiftUI", ["_StoreKit_SwiftUI"],
     ["-lobjc", "-framework", "Foundation", "-framework", "StoreKit", "-framework", "SwiftUI",
      "-lswiftFoundation", "-lswiftObjectiveC"]),
    ("TipKit", ["TipKit"],
     ["-lobjc", "-framework", "Foundation", "-framework", "UIKit", "-framework", "SwiftUI",
      "-lswiftFoundation", "-lswiftObjectiveC", "-lswiftUIKit"]),
    ("NaturalLanguage", ["NaturalLanguage"],
     ["-lobjc", "-framework", "Foundation", "-lswiftFoundation", "-lswiftObjectiveC"]),
    # After AppIntents, whose protocols its searches conform to.
    ("MediaIntents", ["MediaIntents"],
     ["-lobjc", "-framework", "Foundation", "-framework", "AppIntents", "-lswiftFoundation",
      "-lswiftObjectiveC"]),
]

run = sdk_build.run


def step(text):
    print(text, flush=True)


def sparse_clone(url, tag, paths, dest, marker):
    if (dest / marker).exists():
        return
    if dest.exists():
        shutil.rmtree(dest)
    dest.parent.mkdir(parents=True, exist_ok=True)
    run(["git", "clone", "--quiet", "--depth", "1", "--branch", tag, "--filter=blob:none",
         "--sparse", url, str(dest)])
    run(["git", "-C", str(dest), "sparse-checkout", "set", "--no-cone", *paths])


# Fonts the system root adds for text the bundled fonts can't draw: Noto
# Sans CJK (SIL OFL 1.1) for Chinese, Japanese and Korean, standing in for
# PingFang, Hiragino and Apple SD Gothic Neo. They're variable fonts, so
# every weight is real. Pomme points Core Text's fallback at
# System/Library/Fonts, and Core Text picks among them by language.
NOTO_CJK_TAG = "Sans2.004"
FONTS = [
    ("Sans/Variable/OTF/Subset/NotoSansSC-VF.otf", "NotoSansSC-VF.otf",
     "d13ed01ec8aa45d6178999b648e96fb92150683e9f8e2a581f2acf208dcbe44b"),
    ("Sans/Variable/OTF/Subset/NotoSansTC-VF.otf", "NotoSansTC-VF.otf",
     "a080726eee9d78ec74fd95184a79c58c3085f10713e26876aab0130f543e9120"),
    ("Sans/Variable/OTF/Subset/NotoSansHK-VF.otf", "NotoSansHK-VF.otf",
     "3432530bc55e0943f878a3b18bb062e7954654c04e9d66c2ae80b6eb62d176c6"),
    ("Sans/Variable/OTF/Subset/NotoSansJP-VF.otf", "NotoSansJP-VF.otf",
     "85e5ef353081175fb9f764f037c550dd4b5ad913cb030c0de98a5d4d4018014b"),
    ("Sans/Variable/OTF/Subset/NotoSansKR-VF.otf", "NotoSansKR-VF.otf",
     "e647f53b18a4823647a51bcbdac866617701a4dd8ce495bac2db5ecea88d8f21"),
    ("LICENSE", "NotoSansCJK-LICENSE.txt",
     "6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2"),
]
# Fonts earlier builds put there.
OLD_FONTS = ["NotoSansSC-Regular.otf"]


class Build:
    def __init__(self, args):
        self.tc = pathlib.Path(args.toolchain).expanduser().resolve()
        self.ld = shutil.which(args.ld) or args.ld
        self.cmake = args.cmake
        self.sdk = pathlib.Path(args.sdk).resolve() if args.sdk else ROOT / "sdk/iPhoneOS.sdk"
        self.dir = ROOT / "build/runtime"
        self.out = pathlib.Path(args.out).resolve() if args.out else ROOT / "build/system-root"
        self.swift_src = pathlib.Path(args.swift_src) if args.swift_src else self.dir / "swift-src"
        self.llvm_src = pathlib.Path(args.llvm_src) if args.llvm_src else self.dir / "llvm-src"
        self.crypto_src = (pathlib.Path(args.swift_crypto_src) if args.swift_crypto_src
                           else self.dir / "swift-crypto-src")
        self.system_src = (pathlib.Path(args.swift_system_src) if args.swift_system_src
                           else self.dir / "swift-system-src")
        self.link_flags = f"-fuse-ld=lld --ld-path={self.ld} -Wl,-fixup_chains"

    def clang(self, cxx=False):
        return str(self.tc / "bin" / ("clang++" if cxx else "clang"))

    def cmake_common(self):
        return [
            self.cmake, "-G", "Ninja", "-DCMAKE_BUILD_TYPE=Release",
            "-DCMAKE_SYSTEM_NAME=iOS", f"-DCMAKE_OSX_SYSROOT={self.sdk}",
            "-DCMAKE_OSX_ARCHITECTURES=arm64", f"-DCMAKE_OSX_DEPLOYMENT_TARGET={DEPLOYMENT}",
            f"-DCMAKE_C_COMPILER={self.clang()}", f"-DCMAKE_CXX_COMPILER={self.clang(True)}",
            f"-DCMAKE_C_COMPILER_TARGET={TRIPLE}", f"-DCMAKE_CXX_COMPILER_TARGET={TRIPLE}",
            f"-DCMAKE_ASM_COMPILER={self.clang()}", f"-DCMAKE_ASM_COMPILER_TARGET={TRIPLE}",
            f"-DCMAKE_AR={self.tc / 'bin/llvm-ar'}", f"-DCMAKE_RANLIB={self.tc / 'bin/llvm-ranlib'}",
            # Configure checks can't link for iOS before the libraries exist.
            "-DCMAKE_TRY_COMPILE_TARGET_TYPE=STATIC_LIBRARY",
            f"-DCMAKE_SHARED_LINKER_FLAGS={self.link_flags} {self.builtins}",
        ]

    def fonts(self):
        import hashlib
        import urllib.request
        dest = self.out / "System/Library/Fonts"
        dest.mkdir(parents=True, exist_ok=True)
        for name in OLD_FONTS:
            (dest / name).unlink(missing_ok=True)
        for src, name, sha in FONTS:
            path = dest / name
            if path.exists() and hashlib.sha256(path.read_bytes()).hexdigest() == sha:
                continue
            step(f"font: {name}")
            url = f"https://raw.githubusercontent.com/notofonts/noto-cjk/{NOTO_CJK_TAG}/{src}"
            with urllib.request.urlopen(url) as r:
                data = r.read()
            got = hashlib.sha256(data).hexdigest()
            if got != sha:
                sys.exit(f"{url}: sha256 {got}, expected {sha}")
            path.write_bytes(data)

    def compiler_rt(self):
        step("compiler-rt builtins")
        out = self.dir / "builtins"
        out.mkdir(parents=True, exist_ok=True)
        src = self.llvm_src / "compiler-rt/lib/builtins"
        objs = []
        for name in BUILTINS:
            obj = out / f"{name}.o"
            run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-O2",
                 "-c", str(src / f"{name}.c"), "-o", str(obj)])
            objs.append(str(obj))
        lib = out / "libclang_rt.ios.a"
        lib.unlink(missing_ok=True)
        run([str(self.tc / "bin/llvm-ar"), "rcs", str(lib), *objs])
        self.builtins = str(lib)

    def libcxx(self):
        step("libc++ and libc++abi")
        b = self.dir / "libcxx"
        if b.exists():
            shutil.rmtree(b)
        b.mkdir(parents=True)
        run([*self.cmake_common(), str(self.llvm_src / "runtimes"),
             "-DLLVM_ENABLE_RUNTIMES=libunwind;libcxx;libcxxabi",
             "-DLIBCXX_INCLUDE_TESTS=OFF", "-DLIBCXXABI_INCLUDE_TESTS=OFF",
             "-DLIBCXX_INCLUDE_BENCHMARKS=OFF", "-DLIBCXXABI_USE_LLVM_UNWINDER=OFF",
             "-DLIBCXX_ENABLE_STATIC=OFF", "-DLIBCXXABI_ENABLE_STATIC=OFF",
             "-DLIBUNWIND_ENABLE_STATIC=OFF", "-DLIBUNWIND_INCLUDE_TESTS=OFF",
             # Apple's names, which apps and libswiftCore link against.
             "-DCMAKE_INSTALL_NAME_DIR=/usr/lib", "-DCMAKE_BUILD_WITH_INSTALL_NAME_DIR=ON",
             # These checks pass wrongly when nothing is linked; Apple
             # platforms have no libgcc.
             "-DLIBCXXABI_HAS_GCC_LIB=OFF", "-DLIBCXXABI_HAS_GCC_S_LIB=OFF",
             "-DLIBCXX_HAS_GCC_LIB=OFF", "-DLIBCXX_HAS_GCC_S_LIB=OFF"], cwd=b)
        ninja = b / "build.ninja"
        text = ninja.read_text()
        # LLVM adds the ELF-only -z defs for every system it doesn't list
        # as Mach-O, iOS included.
        text = text.replace(" -Wl,-z,defs", "")
        # Apple's libc++abi is libc++abi.dylib, without the version.
        text = re.sub(r"(SONAME = libc\+\+abi)\.1\.dylib", r"\1.dylib", text)
        # ld64.lld ignores -reexported_symbols_list, so libc++ would export
        # none of libc++abi's symbols (operator new, the exception ABI, the
        # type_info classes) as Apple's does. Re-export the whole library.
        text = re.sub(r" -Wl,-reexported_symbols_list,\S+", "", text)
        text = re.sub(r"^(  LINK_LIBRARIES = .*) lib/libc\+\+abi\.1\.0\.dylib ",
                      r"\1 -Wl,-reexport_library,lib/libc++abi.1.0.dylib ", text, flags=re.M)
        ninja.write_text(text)
        # libunwind is part of libSystem on iOS: /usr/lib/system/libunwind.dylib.
        # It finds images' unwind tables with _dyld_find_unwind_sections,
        # which the SDK's libSystem stubs don't list yet; dyld binds it.
        stanza = r"(build lib/libunwind\.1\.0\.dylib:.*(?:\n  .*)*?\n  {} = )"
        text = re.sub(stanza.format("INSTALLNAME_DIR") + "/usr/lib/", r"\1/usr/lib/system/", text)
        text = re.sub(stanza.format("LINK_FLAGS"), r"\1-Wl,-U,__dyld_find_unwind_sections ", text)
        text = re.sub(r"(SONAME = libunwind)\.1\.dylib", r"\1.dylib", text)
        ninja.write_text(text)
        run(["ninja", "cxx", "cxxabi", "unwind"], cwd=b)
        lib = self.out / "usr/lib"
        lib.mkdir(parents=True, exist_ok=True)
        shutil.copy(b / "lib/libc++.1.0.dylib", lib / "libc++.1.dylib")
        shutil.copy(b / "lib/libc++abi.1.0.dylib", lib / "libc++abi.dylib")
        (lib / "system").mkdir(exist_ok=True)
        shutil.copy(b / "lib/libunwind.1.0.dylib", lib / "system/libunwind.dylib")

    def libxml2(self):
        step("libxml2")
        src = self.dir / "libxml2-src"
        if not (src / "CMakeLists.txt").exists():
            if src.exists():
                shutil.rmtree(src)
            run(["git", "clone", "--quiet", "--depth", "1", "--branch", LIBXML2_TAG,
                 "https://gitlab.gnome.org/GNOME/libxml2.git", str(src)])
        b = self.dir / "libxml2"
        if b.exists():
            shutil.rmtree(b)
        b.mkdir(parents=True)
        run([*self.cmake_common(), str(src),
             "-DBUILD_SHARED_LIBS=ON",
             # What iOS's libxml2 leaves out, or cerise doesn't provide.
             "-DLIBXML2_WITH_ICONV=OFF", "-DLIBXML2_WITH_ICU=OFF",
             "-DLIBXML2_WITH_LZMA=OFF", "-DLIBXML2_WITH_ZLIB=OFF",
             "-DLIBXML2_WITH_PYTHON=OFF", "-DLIBXML2_WITH_PROGRAMS=OFF",
             "-DLIBXML2_WITH_TESTS=OFF",
             "-DLIBXML2_WITH_FTP=OFF", "-DLIBXML2_WITH_MODULES=OFF",
             "-DCMAKE_INSTALL_NAME_DIR=/usr/lib", "-DCMAKE_BUILD_WITH_INSTALL_NAME_DIR=ON"],
            cwd=b)
        ninja = b / "build.ninja"
        text = ninja.read_text()
        # The configure checks find libdl, libdld and libm wrongly when
        # nothing is linked; on iOS they're all libSystem.
        text = re.sub(r"^(  LINK_LIBRARIES = ).*$", r"\1", text, flags=re.M)
        # Apple's install name and versions, which apps link against.
        text = re.sub(r"(SONAME = libxml2)\.2\.9\.14\.dylib", r"\1.2.dylib", text)
        text = text.replace("-current_version 2.9.14",
                            "-current_version 22.0 -compatibility_version 10.0")
        ninja.write_text(text)
        run(["ninja", "LibXml2"], cwd=b)
        lib = self.out / "usr/lib"
        lib.mkdir(parents=True, exist_ok=True)
        shutil.copy(b / "libxml2.2.9.14.dylib", lib / "libxml2.2.dylib")

    def swift_core(self):
        step("Swift runtime and standard library")
        b = self.dir / "swift-core"
        if b.exists():
            shutil.rmtree(b)
        b.mkdir(parents=True)
        # Runtimes/Core builds from copies of stdlib/'s sources, which this
        # script makes; they aren't checked in.
        run([self.cmake, "-P", str(self.swift_src / "Runtimes/Resync.cmake")])
        # iOS's libobjc packs flags around the class pointer in an object's
        # isa, so the runtime masks it to 36 bits. cerise's isa is the bare
        # class pointer, and classes live at host addresses above 2^36, so
        # mask to 47 bits as macOS does. Apps read the mask from
        # swift_isaMask, which takes this value.
        private = self.swift_src / "Runtimes/Core/runtime/Private.h"
        text = private.read_text()
        mask = "#      define SWIFT_ISA_MASK 0x0000000ffffffff8ULL"
        if mask in text:
            private.write_text(text.replace(mask, "#      define SWIFT_ISA_MASK 0x00007ffffffffff8ULL"))
        # The runtime links swiftrt, which registers images on ELF and COFF.
        # Mach-O needs nothing, so it is an empty archive here.
        empty = self.dir / "empty"
        empty.mkdir(exist_ok=True)
        (empty / "libswiftrt.a").unlink(missing_ok=True)
        run([str(self.tc / "bin/llvm-ar"), "rcs", str(empty / "libswiftrt.a")])
        common = self.cmake_common()
        common[-1] += f" -L{empty}"
        # The concurrency runtime calls libSystem SPI that the SDK's
        # headers and stubs leave out; cerise implements it and dyld binds
        # it (runtime/cerise-runtime/src/dispatch.rs, libsystem/sync.rs).
        common[-1] += "".join(f" -Wl,-U,_{name}" for name in CONCURRENCY_SPI)
        run([*common, str(self.swift_src / "Runtimes/Core"),
             f"-DCMAKE_Swift_COMPILER={self.tc / 'bin/swiftc'}",
             f"-DCMAKE_Swift_COMPILER_TARGET={TRIPLE}",
             "-DCMAKE_Swift_COMPILER_WORKS=ON", "-DBUILD_SHARED_LIBS=ON",
             "-DCMAKE_INSTALL_NAME_DIR=/usr/lib/swift", "-DCMAKE_BUILD_WITH_INSTALL_NAME_DIR=ON",
             "-DSwiftCore_ENABLE_CONCURRENCY=ON",
             # libdispatch is part of libSystem on iOS; the SDK has no
             # separate libdispatch.tbd.
             f"-Ddispatch_IMPLIB={self.sdk / 'usr/lib/libSystem.B.tbd'}",
             f"-Ddispatch_INCLUDE_DIR={self.sdk / 'usr/include'}"], cwd=b)
        # The build writes modules into these directories but doesn't make them.
        for d in ("Core/Swift.swiftmodule", "SwiftOnoneSupport/SwiftOnoneSupport.swiftmodule",
                  "Concurrency/_Concurrency.swiftmodule"):
            (b / d).mkdir(parents=True, exist_ok=True)
        # Only libswiftCore: SwiftOnoneSupport (for -Onone app builds) links
        # through swiftc, which doesn't take clang's linker flags. TODO.
        run(["ninja", "swiftCore", "swift_Concurrency"], cwd=b)
        swift = self.out / "usr/lib/swift"
        swift.mkdir(parents=True, exist_ok=True)
        for lib in b.rglob("libswift*.dylib"):
            shutil.copy(lib, swift / lib.name)

    def overlays(self):
        rd = sdk_build.resource_dir(self.tc, self.dir)
        b = self.dir / "overlays"
        b.mkdir(parents=True, exist_ok=True)
        swift = self.out / "usr/lib/swift"
        swift.mkdir(parents=True, exist_ok=True)
        for module in OVERLAYS:
            for fw in RUNTIME_FRAMEWORKS:
                if fw[0] in EARLY_FRAMEWORKS.get(module, ()):
                    self.framework(*fw)
            step(f"{module} overlay")
            files = sorted((ROOT / "swift/overlays" / module).glob("*.swift"))
            extra = ["-Xfrontend", "-disable-objc-attr-requires-foundation-module"] \
                if module == "ObjectiveC" else []
            c_objs = []
            if module == "Observation":
                # The Swift project's library (see build.py), with cerise's
                # thread-local slot in C (swift/overlays/Observation/tls.c).
                files = self.sdk_builder_observation_sources()
                extra = ["-enable-experimental-feature", "Macros",
                         "-enable-experimental-feature", "ExtensionMacros",
                         "-Xfrontend", "-disable-implicit-string-processing-module-import",
                         *sdk_build.availability_flags(self.swift_src)]
                c_obj = b / "Observation-tls.o"
                run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-O2",
                     "-c", "-o", str(c_obj), str(ROOT / "swift/overlays/Observation/tls.c")])
                c_objs.append(str(c_obj))
            extra += sdk_build.OVERLAY_FLAGS.get(module, [])
            if module in sdk_build.FORCE_LOAD:
                # Defines __swift_FORCE_LOAD_$_swift<Module>, which the SDK's
                # .tbd exports.
                extra += ["-Xfrontend", "-autolink-force-load"]
            obj = b / f"{module}.o"
            run([str(self.tc / "bin/swiftc"), "-target", TRIPLE, "-sdk", str(self.sdk),
                 "-resource-dir", str(rd), "-module-cache-path", str(b / "module-cache"),
                 "-module-name", module, "-module-link-name", f"swift{module}",
                 "-swift-version", "5", "-O", "-wmo", "-parse-as-library",
                 "-enable-library-evolution", "-runtime-compatibility-version", "none",
                 "-disable-autolinking-runtime-compatibility-dynamic-replacements",
                 "-Xfrontend", "-disable-autolinking-runtime-compatibility-concurrency",
                 *extra, "-c", "-o", str(obj), *map(str, files)])
            name = f"libswift{module}.dylib"
            run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-dynamiclib",
                 *self.link_flags.split(), "-install_name", f"/usr/lib/swift/{name}",
                 "-L", str(self.sdk / "usr/lib/swift"),
                 "-F", str(self.out / "System/Library/Frameworks"),
                 "-o", str(swift / name), str(obj), *c_objs,
                 "-lswiftCore", *OVERLAY_LINKS[module],
                 # `if #available` calls __isPlatformVersionAtLeast.
                 self.builtins])

    def string_processing(self):
        """_StringProcessing (Regex) and RegexBuilder, from the sources
        build.py makes their interfaces from. _RegexParser, which
        _StringProcessing imports internally, is built without library
        evolution, as the Swift project builds it, and linked into
        libswift_StringProcessing.dylib: apps never import it."""
        rd = sdk_build.resource_dir(self.tc, self.dir)
        src = self.dir / "string-processing-src"
        sdk_build.fetch_string_processing_src(src)
        srcs = src / "Sources"
        b = self.dir / "string-processing"
        b.mkdir(parents=True, exist_ok=True)
        swift = self.out / "usr/lib/swift"
        swift.mkdir(parents=True, exist_ok=True)
        avail = sdk_build.availability_flags(self.swift_src)
        no_implicit = ["-Xfrontend", "-disable-implicit-string-processing-module-import"]
        common = ["-target", TRIPLE, "-sdk", str(self.sdk), "-resource-dir", str(rd),
                  "-module-cache-path", str(b / "module-cache"),
                  "-swift-version", "5", "-O", "-wmo", "-parse-as-library",
                  "-runtime-compatibility-version", "none",
                  "-disable-autolinking-runtime-compatibility-dynamic-replacements",
                  "-Xfrontend", "-disable-autolinking-runtime-compatibility-concurrency",
                  *avail]

        step("_RegexParser")
        rp = b / "_RegexParser"
        rp.mkdir(exist_ok=True)
        rp_obj = b / "_RegexParser.o"
        run([str(self.tc / "bin/swiftc"), *common,
             "-module-name", "_RegexParser", "-module-link-name", "swift_RegexParser",
             "-enable-experimental-feature", "AllowRuntimeSymbolDeclarations", *no_implicit,
             "-emit-module", "-emit-module-path", str(rp / "_RegexParser.swiftmodule"),
             "-c", "-o", str(rp_obj),
             *map(str, sorted((srcs / "_RegexParser").rglob("*.swift")))])

        # _CUnicode: the Unicode property tables _StringProcessing reads,
        # in C, compiled into it as the Swift project does.
        step("_CUnicode")
        cunicode = []
        for c in sorted((srcs / "_CUnicode").glob("*.c")):
            o = b / f"_CUnicode-{c.stem}.o"
            run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-O2",
                 "-I", str(srcs / "_CUnicode/include"), "-c", "-o", str(o), str(c)])
            cunicode.append(str(o))

        for module, files, flags, objs, links in [
            ("_StringProcessing", sorted((srcs / "_StringProcessing").rglob("*.swift")),
             ["-D", "RESILIENT_LIBRARIES", *no_implicit,
              "-Xcc", f"-I{srcs / '_CUnicode/include'}",
              # _RegexParser is linked in, not loaded.
              "-Xfrontend", "-disable-autolink-library", "-Xfrontend", "swift_RegexParser"],
             [str(rp_obj), *cunicode], []),
            ("RegexBuilder", sorted((srcs / "RegexBuilder").rglob("*.swift")),
             ["-Xfrontend", "-disable-autolink-library", "-Xfrontend", "swift_RegexParser"],
             [], ["-lswift_StringProcessing"]),
        ]:
            step(f"{module}")
            obj = b / f"{module}.o"
            run([str(self.tc / "bin/swiftc"), *common, "-I", str(rp),
                 "-module-name", module, "-enable-library-evolution",
                 *flags, "-c", "-o", str(obj), *map(str, files)])
            name = f"libswift{module}.dylib"
            run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-dynamiclib",
                 *self.link_flags.split(), "-install_name", f"/usr/lib/swift/{name}",
                 "-L", str(self.sdk / "usr/lib/swift"),
                 "-o", str(swift / name), str(obj), *objs, "-lswiftCore", *links,
                 self.builtins])

    def sdk_builder_observation_sources(self):
        """Observation's sources as build.py prepares them."""
        src = self.swift_src / "stdlib/public/Observation/Sources/Observation"
        out = self.dir / "observation-src"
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

    def frameworks(self):
        # Combine and Network are built with the overlays (EARLY_FRAMEWORKS).
        early = {fw for fws in EARLY_FRAMEWORKS.values() for fw in fws}
        for framework, modules, links in RUNTIME_FRAMEWORKS:
            if framework not in early:
                self.framework(framework, modules, links)

    def framework(self, framework, modules, links):
        rd = sdk_build.resource_dir(self.tc, self.dir)
        b = self.dir / "frameworks"
        mods = b / "modules"
        mods.mkdir(parents=True, exist_ok=True)
        objs = []
        for module in modules:
            step(f"{module} framework")
            files = sorted((ROOT / "swift/frameworks" / module).glob("*.swift"))
            flags = []
            if module == "CryptoKit":
                files, flags = self.cryptokit()
                objs += self.boringssl()
            elif module == "System":
                files, flags, c_objs = self.system()
                objs += c_objs
            obj = b / f"{module}.o"
            run([str(self.tc / "bin/swiftc"), "-target", TRIPLE, "-sdk", str(self.sdk),
                 "-resource-dir", str(rd), "-module-cache-path", str(b / "module-cache"),
                 # This folder's modules (with their bodies) come before
                 # the SDK's interfaces.
                 "-I", str(mods),
                 "-module-name", module, "-swift-version", "5", "-O", "-wmo",
                 "-parse-as-library", "-enable-library-evolution",
                 "-runtime-compatibility-version", "none",
                 "-disable-autolinking-runtime-compatibility-dynamic-replacements",
                 "-Xfrontend", "-disable-autolinking-runtime-compatibility-concurrency",
                 # The modules of one library don't link each other.
                 *[a for m in modules if m != module
                   for a in ("-Xfrontend", "-disable-autolink-framework", "-Xfrontend", m)],
                 "-emit-module", "-emit-module-path", str(mods / f"{module}.swiftmodule"),
                 *flags, "-c", "-o", str(obj), *map(str, files)])
            objs.append(str(obj))
        fw = self.out / "System/Library/Frameworks" / f"{framework}.framework"
        fw.mkdir(parents=True, exist_ok=True)
        install = f"/System/Library/Frameworks/{framework}.framework/{framework}"
        run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-dynamiclib",
             *self.link_flags.split(), "-install_name", install,
             "-L", str(self.sdk / "usr/lib/swift"),
             # The frameworks built before this one, rather than their
             # SDK stubs, which have no SPI.
             "-F", str(self.out / "System/Library/Frameworks"),
             # @_originallyDefinedIn(module: "SwiftUI", iOS 18.0) makes
             # the compiler hide SwiftUICore's symbols from clients that
             # target an earlier iOS ($ld$hide$os<version>$...), when on
             # Apple's systems they were in SwiftUI. Here they are in
             # SwiftUI's library on every version, so a framework that
             # links it for an earlier version (WidgetKit) must see them,
             # as build.py's stubs already let apps do.
             "-Wl,-unexported_symbol,$ld$hide$*",
             "-o", str(fw / framework), *objs,
             "-lswiftCore", *links, self.builtins])
        if framework in SWIFT_LIBRARIES:
            self.reexporting_library(SWIFT_LIBRARIES[framework], framework, b)

    def reexporting_library(self, name, framework, b):
        """A library in /usr/lib/swift with no code of its own that
        re-exports a framework (SWIFT_LIBRARIES)."""
        step(name)
        src = b / "empty.c"
        src.write_text("")
        swift = self.out / "usr/lib/swift"
        swift.mkdir(parents=True, exist_ok=True)
        run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-dynamiclib",
             *self.link_flags.split(), "-install_name", f"/usr/lib/swift/{name}",
             "-F", str(self.out / "System/Library/Frameworks"),
             "-Wl,-reexport_framework," + framework,
             "-o", str(swift / name), str(src)])

    def cryptokit(self):
        """CryptoKit's Swift sources and flags, from swift-crypto."""
        src = swift_crypto.fetch(self.crypto_src)
        return swift_crypto.prepare(src, self.dir / "cryptokit")

    def system(self):
        """System's Swift sources and flags, from swift-system, and its C
        shims compiled."""
        src = swift_system.fetch(self.system_src)
        files, flags = swift_system.prepare(src)
        out = self.dir / "swift-system"
        out.mkdir(parents=True, exist_ok=True)
        objs = []
        for f, cflags in swift_system.c_sources(src):
            obj = out / (f.stem + ".o")
            run([self.clang(), f"--target={TRIPLE}", "-isysroot", str(self.sdk), "-O2", "-fPIC",
                 "-fvisibility=hidden", *cflags, "-c", str(f), "-o", str(obj)])
            objs.append(str(obj))
        return files, flags, objs

    def boringssl(self):
        """BoringSSL and swift-crypto's shims, compiled for CryptoKit's
        library. Returns the object files."""
        step("BoringSSL")
        src = swift_crypto.fetch(self.crypto_src)
        out = self.dir / "boringssl"
        out.mkdir(parents=True, exist_ok=True)

        def one(item):
            f, flags = item
            rel = f.relative_to(src).as_posix()
            obj = out / (re.sub(r"[^A-Za-z0-9_.]", "_", rel) + ".o")
            if not obj.exists() or obj.stat().st_mtime < f.stat().st_mtime:
                run([self.clang(f.suffix == ".cc"), f"--target={TRIPLE}", "-isysroot",
                     str(self.sdk), "-O2", "-fPIC", "-fvisibility=hidden", *flags,
                     "-c", str(f), "-o", str(obj)])
            return str(obj)

        with concurrent.futures.ThreadPoolExecutor(os.cpu_count() or 4) as pool:
            return list(pool.map(one, swift_crypto.c_sources(src)))


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--toolchain", required=True, help="the Swift toolchain's usr folder")
    p.add_argument("--ld", default="ld64.lld", help="LLVM's ld64.lld")
    p.add_argument("--cmake", default="cmake")
    p.add_argument("--swift-src", help=f"a checkout of swiftlang/swift at {SWIFT_TAG}")
    p.add_argument("--llvm-src", help=f"a checkout of llvm/llvm-project at {LLVM_TAG}")
    p.add_argument("--swift-crypto-src",
                   help=f"a checkout of apple/swift-crypto at {swift_crypto.TAG}")
    p.add_argument("--swift-system-src",
                   help=f"a checkout of apple/swift-system at {swift_system.TAG}")
    p.add_argument("--sdk", help="the iPhoneOS SDK to build against (default: sdk/iPhoneOS.sdk)")
    p.add_argument("--out", help="where to put the system root (default: build/system-root)")
    p.add_argument("--only",
                   choices=["libcxx", "libxml2", "swift", "string-processing", "overlays",
                            "frameworks", "fonts"],
                   help="build one part (the builtins are always built)")
    args = p.parse_args()
    b = Build(args)
    sparse_clone("https://github.com/llvm/llvm-project.git", LLVM_TAG, LLVM_SPARSE,
                 b.llvm_src, "libcxx/CMakeLists.txt")
    b.compiler_rt()
    if args.only in (None, "libcxx"):
        b.libcxx()
    if args.only in (None, "libxml2"):
        b.libxml2()
    if args.only in (None, "swift"):
        sparse_clone("https://github.com/swiftlang/swift.git", SWIFT_TAG, SWIFT_SPARSE,
                     b.swift_src, "Runtimes/Core/CMakeLists.txt")
        b.swift_core()
    if args.only in (None, "string-processing"):
        # Its availability macros come from the Swift sources.
        sparse_clone("https://github.com/swiftlang/swift.git", SWIFT_TAG, SWIFT_SPARSE,
                     b.swift_src, "Runtimes/Core/CMakeLists.txt")
        b.string_processing()
    if args.only in (None, "overlays"):
        b.overlays()
    if args.only in (None, "frameworks"):
        b.frameworks()
    if args.only in (None, "fonts"):
        b.fonts()
    step(f"system root: {b.out}")


if __name__ == "__main__":
    main()
