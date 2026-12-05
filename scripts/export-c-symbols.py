#!/usr/bin/env python3
"""Adds every function and extern variable the C headers declare to the
export lists of libSystem.B.tbd, libobjc.A.tbd and the .tbd of each
framework in sdk/iPhoneOS.sdk (CoreFoundation, CoreGraphics, Security,
Foundation, QuartzCore, UIKit, AVFoundation, ...; see FRAMEWORKS below), and every class an Objective-C framework's headers
define to that framework's objc-classes.

Usage: scripts/export-c-symbols.py <clang> [<llvm-nm>]

It asks clang for the declarations (AST dump of usr/include/_darwin.h, objc/
and the framework umbrellas), takes the address of each one in a C file, compiles that for arm64
iOS and reads the undefined symbols back, so asm labels such as
realpath$DARWIN_EXTSN come out exactly as callers will reference them.
Existing entries are kept. Run scripts/make-simulator-sdk.sh afterwards.
"""
import os
import re
import subprocess
import sys
import tempfile

clang = sys.argv[1]
nm = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(clang), "llvm-nm")
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sdk = os.path.join(root, "sdk", "iPhoneOS.sdk")
inc = os.path.join(sdk, "usr", "include")
TARGET = "arm64-apple-ios15.1"
# Declared for source compatibility but unavailable on iOS.
UNAVAILABLE = {"system"}
# Defined by the linker in every image, not exported by a library.
LINKER_DEFINED = {"__dso_handle"}

DECL = re.compile(r"^[|`]-(FunctionDecl|VarDecl) 0x[0-9a-f]+ (?:prev 0x[0-9a-f]+ )?"
                  r"<(?:[^<>]|<[^>]*>)*> (?:col:\d+|line:\d+:\d+|\S+:\d+:\d+)(?: used)?(?: referenced)? (\w+) '[^']*'(.*)$")


def declared(header, lang, base=inc):
    ast = subprocess.run([clang, "-target", TARGET, "-isysroot", sdk, "-fblocks",
                          "-fsyntax-only", "-Xclang", "-ast-dump", "-fno-color-diagnostics",
                          "-x", lang, os.path.join(base, header)],
                         capture_output=True, text=True, check=True).stdout
    names = set()
    for line in ast.splitlines():
        m = DECL.match(line)
        if not m:
            continue
        kind, name, rest = m.groups()
        if "static" in rest or "inline" in rest:
            continue
        if kind == "VarDecl" and "extern" not in rest:
            continue
        names.add(name)
    return names - UNAVAILABLE - LINKER_DEFINED


def symbols(includes, names, lang):
    names = set(names)
    for _ in range(10):
        try:
            return _symbols(includes, names, lang)
        except subprocess.CalledProcessError as e:
            bad = set(re.findall(r"'(\w+)' is unavailable", e.stderr or ""))
            if not bad:
                sys.stderr.write(e.stderr or "")
                raise
            names -= bad
    raise SystemExit("too many unavailable declarations")


def _symbols(includes, names, lang):
    with tempfile.TemporaryDirectory() as d:
        src = os.path.join(d, "refs." + ("m" if lang == "objective-c" else "c"))
        obj = os.path.join(d, "refs.o")
        lines = [f"#include <{h}>" for h in includes]
        lines.append("void *refs[] = {")
        lines += [f"  (void *)&{n}," for n in sorted(names)]
        lines.append("};")
        open(src, "w").write("\n".join(lines) + "\n")
        subprocess.run([clang, "-target", TARGET, "-isysroot", sdk, "-fblocks", "-w", "-c",
                        src, "-o", obj], check=True, capture_output=True, text=True)
        out = subprocess.run([nm, "-u", obj], capture_output=True, text=True, check=True).stdout
    return {s.strip() for s in out.split() if s.strip()}


def update(tbd, new, key="symbols"):
    text = open(tbd).read()
    exports = text.index("exports:")
    m = re.compile(r"(\n    " + key + r":\s+\[)(.*?)(\])", re.S).search(text, exports)
    if not m:
        sym = re.compile(r"\n    symbols:\s+\[.*?\]", re.S).search(text, exports)
        pad = " " * (17 - len(key) - 1)
        text = text[:sym.end()] + f"\n    {key}:{pad}[ ]" + text[sym.end():]
        open(tbd, "w").write(text)
        return update(tbd, new, key)
    old = {s.strip().strip("'") for s in m.group(2).replace("\n", " ").split(",") if s.strip()}
    syms = sorted(old | new)
    lines, cur = [], ""
    for s in syms:
        s = f"'{s}'" if "$" in s else s
        if cur and len(cur) + len(s) + 2 > 76:
            lines.append(cur.rstrip())
            cur = ""
        cur += s + ", "
    lines.append(cur.rstrip().rstrip(","))
    body = (" " + ("\n" + " " * 23).join(lines) + " ")
    text = text[:m.start(2)] + body + text[m.end(2):]
    open(tbd, "w").write(text)
    return len(syms) - len(old)


def objc_classes(headers):
    """Classes the headers define (@interface Name : Super, not categories)."""
    names = set()
    for d in headers:
        for f in sorted(os.listdir(d)):
            if f.endswith(".h"):
                text = open(os.path.join(d, f)).read()
                # Also after macros on the same line, but not in a #define.
                text = re.sub(r"^#\s*define.*$", "", text, flags=re.M)
                names |= set(re.findall(r"(?:^|\s)@interface\s+(\w+)\s*(?::|<|$)", text, re.M))
                # UITrait.h declares most trait classes through one macro.
                names |= set(re.findall(r"^CERISE_TRAIT\((\w+)\)", text, re.M))
    return names


# Exported for the Swift runtime and other system code that declares them
# itself, so no header names them.
LIBSYSTEM_EXTRA = {"___progname", "__Unwind_Resume", "__availability_version_check",
                   "__dyld_is_objc_constant", "_os_system_version_get_current_version",
                   "_pthread_key_init_np", "___assert_rtn", "___cxa_atexit",
                   "__tlv_bootstrap", "___ulock_wait", "___ulock_wake",
                   "__Unwind_DeleteException", "__Unwind_GetIP",
                   "__Unwind_GetLanguageSpecificData", "__Unwind_GetRegionStart",
                   "__Unwind_RaiseException", "__Unwind_SetGR", "__Unwind_SetIP"}
# Referenced by code compiled against Apple's headers, whose inline functions
# and macros call these where cerise's headers call the plain functions:
# _FORTIFY_SOURCE checks, <ctype.h>'s rune table lookups, FD_SET's bounds
# check, the $DARWIN_EXTSN variants of fopen and select, thread-local
# destructors, and the compiler-rt helpers libSystem re-exports.
LIBSYSTEM_EXTRA |= {"___memcpy_chk", "___memmove_chk", "___memset_chk", "___strcat_chk",
                    "___strcpy_chk", "___strncpy_chk", "___strncat_chk", "___snprintf_chk",
                    "___sprintf_chk", "___vsnprintf_chk", "___maskrune", "___tolower",
                    "___toupper", "___darwin_check_fd_set_overflow",
                    "_fopen$DARWIN_EXTSN", "_select$DARWIN_EXTSN", "__tlv_atexit",
                    "___chkstk_darwin", "___udivti3", "___umodti3", "___divti3", "___modti3"}
# Called by code clang generates rather than by name: atomic struct
# properties, and the personality and catch-all type of @try/@catch.
LIBOBJC_EXTRA = {"__objc_rootAutorelease", "_objc_readClassPair", "_objc_copyStruct",
                 "_objc_copyCppObjectAtomic", "___objc_personality_v0", "_OBJC_EHTYPE_id"}
# arm64 retain and release entry points that take the object in a register
# other than x0, which Xcode's clang calls to save moves, and the autorelease
# pool functions its @autoreleasepool lowering calls.
LIBOBJC_EXTRA |= {f"_objc_{op}_x{r}" for op in ("retain", "release")
                  for r in list(range(1, 16)) + list(range(19, 29))}
LIBOBJC_EXTRA |= {"__objc_autoreleasePoolPush", "__objc_autoreleasePoolPop"}
# The empty-collection singletons clang references for @[] and @{}: older
# clangs name the object, Xcode 27.2's clang names the struct behind it.
FOUNDATION_EXTRA = {"___NSArray0__", "___NSDictionary0__", "___NSArray0__struct",
                    "___NSDictionary0__struct"}
# Auto Layout's constraint class and the function behind
# NSDictionaryOfVariableBindings, declared in UIKit's NSLayoutConstraint.h,
# which Xcode 27.2's linker binds to Foundation (a probe linked against the
# iOS 27.2 simulator SDK), and which iOS's UIKit doesn't export.
FOUNDATION_EXTRA |= {"__NSDictionaryOfVariableBindings"}
FOUNDATION_CLASSES = {"NSLayoutConstraint"}

c = symbols(["_darwin.h"], declared("_darwin.h", "c"), "c")
c |= symbols(["dispatch/dispatch.h"], declared("dispatch/dispatch.h", "c") - declared("_darwin.h", "c"), "c")
# libcommonCrypto is part of libSystem.
c |= symbols(["CommonCrypto/CommonCrypto.h"], declared("CommonCrypto/CommonCrypto.h", "c") - declared("_darwin.h", "c"), "c")
objc_names = declared("objc/runtime.h", "objective-c") | declared("objc/message.h", "objective-c")
objc_names |= declared("objc/objc-sync.h", "objective-c") | declared("objc/objc-exception.h", "objective-c")
objc = symbols(["objc/runtime.h", "objc/message.h", "objc/objc-sync.h", "objc/objc-exception.h"], objc_names, "objective-c") | LIBOBJC_EXTRA
fw = os.path.join(sdk, "System", "Library", "Frameworks")
cf_names = declared("CoreFoundation.framework/Headers/CoreFoundation.h", "c", fw) - declared("_darwin.h", "c")
cf = symbols(["CoreFoundation/CoreFoundation.h"], cf_names, "c")
# kCFBooleanTrue's storage, which code built against Apple's headers can
# reference directly.
cf |= {"___kCFBooleanTrue", "___kCFBooleanFalse"}
c |= LIBSYSTEM_EXTRA
# What libSystem exports, frameworks don't: their headers include libc's
# (SCNetworkReachability.h includes <sys/socket.h>), and an app's imports
# bind to the first library that exports a name.
cf -= c
lib = os.path.join(sdk, "usr", "lib")
print(f"libSystem: +{update(os.path.join(lib, 'libSystem.B.tbd'), c)}")
# The Objective-C classes behind os_log_t and the dispatch object types
# (OS_OBJECT_DECL_CLASS and DISPATCH_DECL in os/ and dispatch/), which
# Swift code references by class.
LIBSYSTEM_CLASSES = {"OS_object", "OS_os_log", "OS_dispatch_object", "OS_dispatch_queue",
                     "OS_dispatch_queue_global", "OS_dispatch_queue_serial",
                     "OS_dispatch_queue_main", "OS_dispatch_queue_concurrent",
                     "OS_dispatch_queue_attr", "OS_dispatch_group", "OS_dispatch_semaphore",
                     "OS_dispatch_source", "OS_dispatch_data", "OS_dispatch_io"}
print(f"libSystem: +{update(os.path.join(lib, 'libSystem.B.tbd'), LIBSYSTEM_CLASSES, 'objc-classes')} classes")
print(f"libobjc: +{update(os.path.join(lib, 'libobjc.A.tbd'), objc)}")
print(f"CoreFoundation: +{update(os.path.join(fw, 'CoreFoundation.framework', 'CoreFoundation.tbd'), cf)}")
# The classes of the constant collection and number literals that Xcode's
# clang emits for @[...], @{...} and @(...) with constant contents.
CF_CLASSES = {"NSConstantArray", "NSConstantDictionary", "NSConstantIntegerNumber",
              "NSConstantFloatNumber", "NSConstantDoubleNumber"}
print(f"CoreFoundation: +{update(os.path.join(fw, 'CoreFoundation.framework', 'CoreFoundation.tbd'), CF_CLASSES, 'objc-classes')} classes")
# The exception type that @catch (NSException *e) and Swift's ObjC
# exception handling refer to (_OBJC_EHTYPE_$_NSException), which iOS's
# CoreFoundation exports.
print(f"CoreFoundation: +{update(os.path.join(fw, 'CoreFoundation.framework', 'CoreFoundation.tbd'), {'NSException'}, 'objc-eh-types')} eh-types")

# Frameworks above CoreFoundation, in dependency order: (name, language).
# Each exports what its umbrella declares minus everything below it.
# A framework comes after the frameworks its headers include, or their
# symbols would be counted as its own.
FRAMEWORKS = [("CoreGraphics", "c"), ("ImageIO", "c"), ("Accelerate", "c"), ("CFNetwork", "c"), ("IOSurface", "c"),
              ("CoreServices", "c"), ("CoreVideo", "c"), ("CoreMedia", "c"),
              ("CoreText", "c"), ("AudioToolbox", "c"), ("Security", "c"), ("Foundation", "objective-c"),
              ("Metal", "objective-c"), ("OpenGLES", "objective-c"), ("QuartzCore", "objective-c"),
              ("Symbols", "objective-c"), ("CoreImage", "objective-c"), ("UIKit", "objective-c"), ("AVFAudio", "objective-c"), ("AVFoundation", "objective-c"),
              ("CoreHaptics", "objective-c"), ("GameController", "objective-c"), ("JavaScriptCore", "c"),
              ("Photos", "objective-c"), ("QuickLook", "objective-c"), ("WebKit", "objective-c"), ("CoreSpotlight", "objective-c"),
              ("SystemConfiguration", "c"),
              ("SafariServices", "objective-c"), ("MessageUI", "objective-c"),
              ("LocalAuthentication", "objective-c"), ("DeviceCheck", "objective-c"),
              ("CoreTelephony", "objective-c"), ("CoreLocation", "objective-c"), ("BackgroundTasks", "objective-c"),
              ("WatchConnectivity", "objective-c"), ("AuthenticationServices", "objective-c"),
              ("MediaPlayer", "objective-c"), ("CarPlay", "objective-c"), ("Contacts", "objective-c"),
              ("PassKit", "objective-c"), ("PhotosUI", "objective-c"), ("Intents", "objective-c"),
              ("AVKit", "objective-c"), ("GameKit", "objective-c"), ("StoreKit", "objective-c"),
              ("AdServices", "objective-c"), ("AdSupport", "objective-c"), ("iAd", "objective-c")]
# Declared in CGGeometry.h but called through same-named macros there, so
# the header scan never sees a reference; code built against Apple's
# headers (and Swift, which can't see the macros) calls the functions.
# CGAffineTransformMake is the same: Swift calls it as
# CGAffineTransform(_:_:_:_:_:_:).
COREGRAPHICS_EXTRA = {"_CGPointEqualToPoint", "_CGSizeEqualToSize", "_CGAffineTransformMake"}
below = (declared("CoreFoundation.framework/Headers/CoreFoundation.h", "objective-c", fw)
         | declared("dispatch/dispatch.h", "objective-c") | objc_names)
for name, lang in FRAMEWORKS:
    umbrella = f"{name}.framework/Headers/{name}.h"
    if not os.path.exists(os.path.join(fw, umbrella)):
        continue
    names = declared(umbrella, "objective-c", fw)
    syms = symbols([f"{name}/{name}.h"], names - below, "objective-c") - c
    if name == "Foundation":
        syms |= FOUNDATION_EXTRA
    else:
        syms -= FOUNDATION_EXTRA
    if name == "CoreGraphics":
        syms |= COREGRAPHICS_EXTRA
    below |= names
    tbd = os.path.join(fw, f"{name}.framework", f"{name}.tbd")
    line = f"{name}: +{update(tbd, syms)} symbols"
    if lang == "objective-c":
        classes = objc_classes([os.path.join(fw, name + '.framework', 'Headers')])
        classes = classes | FOUNDATION_CLASSES if name == "Foundation" else classes - FOUNDATION_CLASSES
        line += f", +{update(tbd, classes, 'objc-classes')} classes"
    print(line)
