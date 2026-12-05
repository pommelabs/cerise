"""CryptoKit, built from swift-crypto.

swift-crypto (github.com/apple/swift-crypto, Apache 2.0) is the open-source
implementation of CryptoKit's API, over BoringSSL. cerise builds its Crypto
and CryptoBoringWrapper modules as one module named CryptoKit, the way iOS
has it, with BoringSSL compiled into the framework's library.

The sources are changed only as far as being one library-evolution module
named CryptoKit needs:

- `import CryptoBoringWrapper` goes (it is the same module now), and the
  wrapper's public declarations and all package declarations become
  internal, so they stay out of CryptoKit's interfaces.
- References qualified as `Crypto.X` become `CryptoKit.X`.
- `@inlinable` and `@usableFromInline` go. swift-crypto isn't built with
  library evolution, and its inlinable code assigns the stored properties
  of resilient structs and calls BoringSSL, which an interface can't
  expose. Without them every body stays in the library.
- Crypto's copy of `initializeWithRandomBytes(count:)` (Util/BoringSSL/
  RNG_boring.swift) goes: CryptoBoringWrapper has the same one.

build.py builds the SDK interface from the result and build-runtime.py the
library, with BoringSSL.
"""
import pathlib
import re
import subprocess

TAG = "3.15.1"
URL = "https://github.com/apple/swift-crypto.git"
# What SwiftPM defines for these targets on Apple platforms when asked to
# build the API itself rather than re-export the system's CryptoKit.
DEFINES = ["CRYPTO_IN_SWIFTPM", "CRYPTO_IN_SWIFTPM_FORCE_BUILD_API"]
MODULES = ["Crypto", "CryptoBoringWrapper"]
DROP = {("Crypto", "Util/BoringSSL/RNG_boring.swift")}
# SwiftPM's CCryptoBoringSSL target leaves these out (they need <netdb.h>,
# and nothing uses them).
EXCLUDE_C = {"crypto/bio/connect.cc", "crypto/bio/socket_helper.cc", "crypto/bio/socket.cc"}

_DECL = (r"(?=(?:enum|struct|final class|class|func|static|var|let|init|typealias|protocol|"
         r"extension|mutating|consuming|borrowing|convenience|subscript|required|override|"
         r"nonisolated|final|indirect)\b)")
_PACKAGE = re.compile(r"\bpackage " + _DECL)
_WRAPPER_PUBLIC = re.compile(r"\b(?:public|package) " + _DECL)


def fetch(dest):
    dest = pathlib.Path(dest)
    if (dest / "Sources/Crypto").exists():
        return dest
    dest.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["git", "clone", "--quiet", "--depth", "1", "--branch", TAG, URL, str(dest)],
                   check=True)
    return dest


def prepare(src, out):
    """Writes the CryptoKit module's sources and the module maps its
    imports need into `out`. Returns (Swift files, swiftc flags)."""
    src, out = pathlib.Path(src), pathlib.Path(out)
    swift = out / "swift"
    swift.mkdir(parents=True, exist_ok=True)
    for old in swift.glob("*.swift"):
        old.unlink()
    files = []
    for mod in MODULES:
        root = src / "Sources" / mod
        for f in sorted(root.rglob("*.swift")):
            rel = f.relative_to(root).as_posix()
            if (mod, rel) in DROP:
                continue
            t = f.read_text()
            t = re.sub(r"(?m)^import CryptoBoringWrapper\s*$", "", t)
            t = re.sub(r"\bCrypto\.(?=[A-Z])", "CryptoKit.", t)
            t = re.sub(r"@(?:inlinable|usableFromInline) ?", "", t)
            t = _PACKAGE.sub("", t)
            if mod == "CryptoBoringWrapper":
                t = _WRAPPER_PUBLIC.sub("", t)
            name = f"{mod}_{rel}".replace("/", "_").replace(" ", "_")
            (swift / name).write_text(t)
            files.append(swift / name)
    # CryptoKit API swift-crypto doesn't have (it is Apple-only), written
    # for cerise.
    for f in sorted((pathlib.Path(__file__).parent / "frameworks/CryptoKit").glob("*.swift")):
        files.append(f)
    inc = src / "Sources/CCryptoBoringSSL/include"
    (out / "module.modulemap").write_text(
        "module CCryptoBoringSSL {\n"
        f'  umbrella header "{inc / "CCryptoBoringSSL.h"}"\n'
        "  export *\n}\n")
    flags = [*[a for d in DEFINES for a in ("-D", d)],
             "-Xcc", f"-fmodule-map-file={out / 'module.modulemap'}",
             "-Xcc", "-fmodule-map-file="
             f"{src / 'Sources/CCryptoBoringSSLShims/include/module.modulemap'}",
             "-I", str(inc)]
    return files, flags


def c_sources(src):
    """BoringSSL's and the shims' C, C++ and assembly files, with the flags
    each needs: [(file, [flags])]."""
    src = pathlib.Path(src)
    ssl = src / "Sources/CCryptoBoringSSL"
    inc = ["-I", str(ssl / "include")]
    out = []
    for f in sorted(ssl.rglob("*")):
        rel = f.relative_to(ssl).as_posix()
        if rel in EXCLUDE_C:
            continue
        if f.suffix == ".cc":
            out.append((f, [*inc, "-std=c++17"]))
        elif f.suffix == ".S":
            out.append((f, inc))
        elif f.suffix == ".c":
            out.append((f, inc))
    shims = src / "Sources/CCryptoBoringSSLShims"
    out.append((shims / "shims.c", [*inc, "-I", str(shims / "include")]))
    return out
