"""Lists the C symbols a Swift runtime library exports, from its sources.

The Swift runtime is written in C++ and marks each exported entry point with
a macro such as SWIFT_RUNTIME_EXPORT. This scans the open-source runtime for
those declarations and prints one symbol name per line, so the names can be
added to a .tbd stub next to the Swift symbols that swiftc's -emit-tbd lists.

usage: runtime_syms.py MACRO-SET DIR...
  MACRO-SET is "core" (libswiftCore) or "concurrency" (libswift_Concurrency).
"""
import pathlib
import re
import sys

MACROS = {
    "core": r"SWIFT_RUNTIME_EXPORT|SWIFT_RUNTIME_STDLIB_API|SWIFT_RUNTIME_STDLIB_SPI"
    r"|SWIFT_RUNTIME_STDLIB_INTERNAL|SWIFT_RUNTIME_EXPORT_ATTRIBUTE"
    r"|SWIFT_EXPORT_FROM\(swiftCore\)",
    "concurrency": r"SWIFT_EXPORT_FROM\(swift_Concurrency\)",
}

NOT_NAMES = {
    "swift", "__attribute__", "alignas", "const", "struct", "extern", "__declspec",
    "noreturn", "visibility", "used", "weak", "decltype", "sizeof",
}


def scan(macro_set, roots):
    export = re.compile(r"\b(?:%s)" % MACROS[macro_set])
    out = set()
    # Entry points the Swift standard library declares with an empty
    # @_silgen_name are defined in C++ under their Swift mangled names:
    # `#define _bridgeAnythingNonVerbatimToObjectiveC MANGLE_SYM(s38...)`.
    mangled = {}
    for root in roots:
        for p in sorted(pathlib.Path(root).rglob("*")):
            if p.suffix not in (".h", ".cpp", ".mm", ".def", ".c"):
                continue
            t = p.read_text(errors="ignore")
            for name, sym in re.findall(r"#define\s+(\w+)\s*\\?\s*MANGLE_SYM\((\w+)\)", t):
                mangled[name] = "$s" + sym
            t = re.sub(r"/\*.*?\*/", " ", t, flags=re.S)
            t = re.sub(r"//[^\n]*", " ", t)
            for m in export.finditer(t):
                decl = re.split(r"[;{]", t[m.end(): m.end() + 600])[0]
                for name, _ in re.findall(r"\b([A-Za-z_][A-Za-z0-9_]*)\s*(\(|\[|=|$)", decl):
                    if name.isupper() or name.startswith("SWIFT_") or name in NOT_NAMES:
                        continue
                    if name in mangled:
                        out.add(mangled[name])
                    break
    for root in roots:
        for p in sorted(pathlib.Path(root).rglob("*")):
            if p.suffix not in (".h", ".cpp", ".mm", ".def", ".c"):
                continue
            t = p.read_text(errors="ignore")
            # Symbols defined in assembly: `.globl _swift_runtimeSupports...`.
            out.update(re.findall(r"\.globl\s+_(\w+)", t))
            t = re.sub(r"/\*.*?\*/", " ", t, flags=re.S)
            t = re.sub(r"//[^\n]*", " ", t)
            # Preprocessor lines between the macro and the declaration
            # (`#if defined(__APPLE__)` ... SWIFT_WEAK_IMPORT `#endif`).
            t = re.sub(r"^[ \t]*#[^\n]*", " ", t, flags=re.M)
            for m in export.finditer(t):
                decl = re.split(r"[;{]", t[m.end(): m.end() + 600])[0]
                for name, _ in re.findall(r"\b([A-Za-z_][A-Za-z0-9_]*)\s*(\(|\[|=|$)", decl):
                    if name.isupper() or name.startswith("SWIFT_") or name in NOT_NAMES:
                        continue
                    out.add(name)
                    break
    # Only C entry points belong in the stub; C++ helpers in namespace swift
    # are mangled and never referenced by apps.
    return sorted(n for n in out
                  if n.startswith("swift_") or n.startswith("_swift") or n.startswith("$s"))


def builtin_metadata(builtin_types_def):
    """The value witness tables ($s<T>WV) and metadata ($s<T>N) that
    stdlib/public/runtime/KnownMetadata.cpp defines for each builtin type in
    include/swift/Runtime/BuiltinTypes.def, plus the empty tuple's and the
    Any and AnyObject existentials' (Metadata.cpp). Compiled
    code references these directly (e.g. $sBOWV for AnyObject storage)."""
    t = pathlib.Path(builtin_types_def).read_text()
    syms = []
    for kind, sym in re.findall(r"^(BUILTIN_TYPE|BUILTIN_POINTER_TYPE)\((\w+),", t, re.M):
        syms += [f"$s{sym}WV", f"$s{sym}N"]
    # Metadata for (), Any and AnyObject (Metadata.cpp), and the value
    # witness table of escaping functions, `() -> ()` (KnownMetadata.cpp).
    return syms + ["$sytWV", "$sytN", "$sypN", "$syXlN", "$syycWV"]


if __name__ == "__main__":
    for name in scan(sys.argv[1], sys.argv[2:]):
        print(name)
