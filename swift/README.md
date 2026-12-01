# Swift in cerise

iOS has shipped the Swift standard library and the Swift overlays (small Swift
libraries that sit on top of Foundation, UIKit and other frameworks) in
`/usr/lib/swift` since iOS 12.2. Apps link against them and never embed them.
So, as with the Objective-C frameworks, the SDK only has to describe them:

| In `sdk/*/usr/lib/swift/` | What it is |
| --- | --- |
| `<Module>.swiftmodule/<target>.swiftinterface` | The module's public interface, which `swiftc` imports |
| `<Module>.swiftmodule/<target>.private.swiftinterface` | The same, plus SPI |
| `libswift<Module>.tbd` | Link stub for the OS library: install name and exported symbols |

`<target>` is `arm64-apple-ios` in `iPhoneOS.sdk`, and
`arm64-apple-ios-simulator` and `x86_64-apple-ios-simulator` in
`iPhoneSimulator.sdk`.

## Where it comes from

`swift/build.py` makes everything in `usr/lib/swift`. Its outputs are checked
in, so people who build apps never need to run it.

- **The standard library** (`Swift`, `SwiftOnoneSupport`, `_Concurrency`) is
  built from the open-source Swift project's sources
  (github.com/swiftlang/swift, Apache License 2.0 with Runtime Library
  Exception) at the pinned tag, `swift-6.4.3-RELEASE`. Apple builds the
  library on iOS from these sources too. The `.tbd` stubs combine the Swift
  symbols that `swiftc -emit-tbd` lists with the runtime's C entry points
  (`swift_retain`, `swift_allocObject`, ...), which `swift/tools/runtime_syms.py`
  reads from the runtime's sources.
- **The overlays** (`ObjectiveC`, `CoreGraphics`, `Foundation`, `UIKit`) are written here, in
  `swift/overlays/<Module>/`. Their declarations follow the overlays that the
  Swift project published as open source until Swift 5.2
  (`stdlib/public/Darwin/` at `swift-5.2.5-RELEASE`). Since then Apple has
  kept them private, but they are ABI-stable, so the old declarations still
  name the same symbols. Only declarations reach the interface. The bodies
  are cerise's own: `swift/build-runtime.py` compiles them into the overlay
  libraries pomme runs (see below). Bodies not written yet stop the app with
  a message naming the function.

  `CoreGraphics` is client-only: everything in it is inlined into the app, so
  it has no `.tbd` and apps don't link a library for it, as with Xcode.
- **API notes** next to the framework headers (`Foundation.apinotes`,
  `CoreGraphics.apinotes`) tell the importer how to present C and
  Objective-C declarations in Swift: `NSString` as `String`, `NSBundle` as
  `Bundle`, `CGRectGetWidth` as `CGRect.width`. They are written for cerise.

  For anything newer than Swift 5.2, check the declaration against an Xcode
  build of a conformance app that uses it. `dyld_info -imports` on the built
  binary shows which library each imported symbol comes from (see
  `apps/hello-swift/reference/` in conformance). This is a black-box look at
  our own app, not at the SDK. Never read Apple's `.swiftinterface` files.

## The compiler version must match

A `.swiftinterface` records the compiler that wrote it, and other compilers
may not accept it. Use Swift 6.4.3 for both `swift/build.py` and app builds.
banane checks this.

## Rebuilding

```sh
scripts/make-simulator-sdk.sh            # first, if you changed headers
swift/build.py --toolchain ~/swift-6.4.3-RELEASE-ubuntu24.04/usr
```

The toolchain is the Swift 6.4.3 release for Linux from swift.org. Without
`--swift-src`, the script fetches the Swift sources it needs (a sparse clone,
about 50 MB) into `build/swift-src`. A full build takes a few minutes.

## Running Swift apps: the system root

Apps link the Swift libraries from `/usr/lib/swift` on the device, so to run
one, pomme needs those libraries as arm64 code. `swift/build-runtime.py`
builds them, against `sdk/iPhoneOS.sdk`, into `build/system-root`, a folder
laid out like the device's root file system:

| In `build/system-root/` | Built from |
| --- | --- |
| `usr/lib/swift/libswiftCore.dylib` | The Swift runtime and standard library (`Runtimes/Core` at the pinned tag) |
| `usr/lib/swift/libswift{ObjectiveC,Foundation,UIKit}.dylib` | The overlays in `swift/overlays/`, with their bodies |
| `usr/lib/libc++.1.dylib`, `usr/lib/libc++abi.dylib` | libc++ and libc++abi from LLVM (`llvmorg-21.1.8`) |

```sh
swift/build-runtime.py --toolchain ~/swift-6.4.3-RELEASE-ubuntu24.04/usr \
    --ld /usr/lib/llvm-18/bin/ld64.lld
POMME_SYSTEM_ROOT=build/system-root pomme run HelloSwift.ipa
```

It also needs CMake 3.29 or newer and Ninja, and fetches the Swift and LLVM
sources it needs (sparse clones) into `build/runtime/`. A full build takes
about ten minutes. These libraries call into libSystem and libobjc, which
cerise implements as host code (`runtime/cerise-runtime/src/libsystem/`).

## Not here yet

- `libswiftSwiftOnoneSupport.dylib`, which apps built with `-Onone` (Debug)
  link, isn't in the system root yet, and neither is `_Concurrency`.

- The overlays cover what conformance apps use so far: `ObjCBool`,
  `Selector`, `NSObject`'s `Equatable` and `Hashable` conformances,
  String/Array/Dictionary/Set bridging, and `UIApplicationMain`/`@main`. In
  particular, `CGFloat` is still a `typealias` for `Double`, not Apple's
  `CoreGraphics.CGFloat` struct. That works in source, but any overlay API
  that takes a `CGFloat` would have the wrong symbol name.
- No `Darwin`, `Dispatch`, `CoreFoundation` or `CoreGraphics` overlays, and no
  `_StringProcessing` (regex literals).
- No back-deployment libraries (`libswiftCompatibility56.a` and others),
  which the Swift driver links for deployment targets before iOS 15.4. Builds
  must pass `-runtime-compatibility-version none` for now, so apps run on
  newer iOS only. These libraries are open source
  (`stdlib/toolchain/Compatibility*`) and could be built here.
