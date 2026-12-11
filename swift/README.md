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

  These modules are compiled for the SDK's own iOS version, as Apple
  compiles them for the OS they ship in, so each API's availability is the
  iOS version it arrived in (`Duration` and `Clock` iOS 16, the newer
  executors iOS 17 and 18, and so on). An app targeting an older iOS, down
  to the SDK's minimum of 15.0, then needs `#available` checks for them, as
  with Xcode. The interfaces' `-target` reads `ios27.2` for that reason;
  their `.tbd` stubs still say iOS 15.0 is the minimum.

  `_StringProcessing` (regex literals and `Regex`) and `RegexBuilder` come
  from swift-experimental-string-processing at the same tag, as the Swift
  project builds them into the standard library. Their private dependency,
  `_RegexParser`, is compiled for the build only: `_StringProcessing`
  imports it internally, so it is not in the SDK.

  `Observation` (`@Observable`, `withObservationTracking`) is the Swift
  project's library at the same tag (stdlib/public/Observation), built with
  the overlays after `os`: its lock comes from cerise's `os.lock` module
  (Apple's SDK has it as `Darwin.os.lock`). Its thread-local slot is
  cerise's own C (swift/overlays/Observation/tls.c); its macros are the
  toolchain's ObservationMacros plugin.

  `Cxx` and `CxxStdlib` (C++ interoperability, such as `String(std.string)`)
  are built from `stdlib/public/Cxx` at the same tag. Their code is inlinable,
  so they ship as interfaces only. The `libcxxshim` module map and header they
  import go in `usr/lib/swift/iphoneos` and `usr/lib/swift/iphonesimulator`,
  where swiftc looks for them in an SDK.
- **The overlays** (`Darwin`, `ObjectiveC`, `CoreFoundation`, `CoreGraphics`, `Dispatch`, `os`, `Foundation`,
  `CoreMedia`, `UniformTypeIdentifiers`, `QuartzCore`, `UIKit`) are written here, in
  `swift/overlays/<Module>/`. Their declarations follow the overlays that the
  Swift project published as open source until Swift 5.2
  (`stdlib/public/Darwin/` at `swift-5.2.5-RELEASE`). Since then Apple has
  kept them private, but they are ABI-stable, so the old declarations still
  name the same symbols. Only declarations reach the interface. The bodies
  are cerise's own: `swift/build-runtime.py` compiles them into the overlay
  libraries pomme runs (see below). Bodies not written yet stop the app with
  a message naming the function.

  `Dispatch` is the Swift 5.2.5 overlay's source, and `os` combines it
  (`os_log()`, `os_signpost()`) with the Swift project's open-source copy of
  the `OSLogMessage` machinery (`stdlib/private/OSLog` at the pinned tag) for
  `Logger`. Their bodies call static inline helpers in a private clang module
  (`swift/overlays/<Module>/shims`), which the interfaces don't import. The
  C headers' Swift names come from the Swift project's `Dispatch.apinotes`
  and `os.apinotes`, installed next to the module maps in `usr/include`.

  `Darwin` is the 5.2.5 overlay's source (`DarwinBoolean`, `POSIXError` and
  `MachError` codes, `errno`, the tgmath functions and the rest), with
  `tgmath.swift` generated from the pinned tag. Clang imports C `Boolean` as
  `Bool` only when a `Darwin` module provides `DarwinBoolean`, as on iOS.

  `Foundation` adds the 5.2.5 overlay's value types (`Data`, `Date`,
  `Locale`, `URLRequest`, `Notification`, `UUID`, `URLComponents`,
  `URLQueryItem`, `IndexSet`, `Decimal`), `NSError`'s Swift side
  (`CocoaError`, `URLError`, `POSIXError`, `MachError`, ...), `NSRange`,
  `String.Encoding`, the number bridging (`Int` and the other numeric types
  to `NSNumber`), `JSONEncoder` and `JSONDecoder`, `PropertyListEncoder` and
  `PropertyListDecoder`, the `String` methods that
  call `NSString` (`NSStringAPI.swift`, without the linguistic tagging ones),
  `NSArray`'s and `NSDictionary`'s `Sequence` conformances, KVO's
  `observe(_:options:changeHandler:)`, and `URL`'s resource values. Its
  `CharacterSet` and `FileHandle` methods (`read(upToCount:)` and the rest)
  are cerise's, over `NSCharacterSet` and `NSFileHandle`. Its shims in
  `swift/overlays/Foundation/shims` are cerise's: the 5.2.5 overlay called
  private Foundation functions that cerise's Foundation doesn't have, so the
  shims do the same work with public API. `Locale`'s `calendar` waits for
  `Calendar`.

  `CoreFoundation` has `CGFloat` (below) and the 5.2.5 overlay's `_CFObject`,
  which the importer conforms every CF type to, so CF types are `Hashable`.
  `CoreMedia` is the 5.2.5 overlay's `CMTime` arithmetic and comparisons.
  `UniformTypeIdentifiers` is cerise's `UTType`, a value type over a table
  of the common types, written from Apple's documentation.

  `UIKit` declares `-user-module-version 9126.2`, an iOS 26 UIKit's version,
  so `#if canImport(UIKit, _version: ...)` checks work: without a version the
  check is ignored and passes, and packages such as expo-status-bar would
  compile code for iOS 27 APIs cerise doesn't have. Its `UICornerRadius` and
  `UICornerConfiguration` are value types over the Objective-C classes of the
  same names (`UIKit.apinotes`). It also has the defaulted Swift
  initializers of `UIMenu`, `UIAction` and `UIBarButtonItem`, and the zoom
  transition's `alignmentRectProvider`, all inlined into the app.

  `CoreGraphics` is mostly inlined into the app, as with Xcode, and has
  `CGColor.components`. Its library holds the geometry structs' `Equatable`
  conformances, which Expo's prebuilt
  frameworks import from `libswiftCoreGraphics`.

  `CGFloat` is the frozen struct iOS has, `CoreGraphics.CGFloat`, declared in
  the `CoreFoundation` overlay with `@_originallyDefinedIn(module:
  "CoreGraphics", iOS 14.0)` as on iOS. It is adapted from
  swift-corelibs-foundation's `CGFloat.swift` (Apache License 2.0). The Clang
  importer maps the C typedef `CGFloat` to it, so APIs that take one mangle as
  on iOS.

  Overlays are compiled with `-D CERISE_SDK_INTERFACE`. Declarations that need
  modules the runtime doesn't build yet (such as UIKit's
  `UIColor(resource:)`, which needs DeveloperToolsSupport) sit behind it, so
  they reach the interface but not `swift/build-runtime.py`'s libraries.
- **Swift-only frameworks** (`Combine`, `DeveloperToolsSupport`,
  `SwiftUICore`, `SwiftUI`, `_QuickLook_SwiftUI`, `Network`, `AppIntents`, `MediaIntents`, `ActivityKit`, `WidgetKit`, `TipKit`, `VisionKit`, `ExtensionFoundation`) are written here, in `swift/frameworks/<Module>/`, from Apple's
  public documentation. `CryptoKit` is built from
  [swift-crypto](https://github.com/apple/swift-crypto) (Apache 2.0), the
  open-source implementation of its API, with BoringSSL in its library; see
  `swift/swift_crypto.py`. `System` (FilePath, FileDescriptor, Errno,
  FilePermissions) is built from
  [swift-system](https://github.com/apple/swift-system) (Apache 2.0), the
  open-source version of the module, unchanged but for leaving out IORing
  (Linux only) and `Mach` (which needs a `Darwin.Mach` submodule cerise
  lacks); see `swift/swift_system.py`. They go in `System/Library/Frameworks/<Module>.framework`
  like Apple's, with a `.tbd` and `Modules/<Module>.swiftmodule`. A Swift
  module in a framework autolinks `-framework <Module>`, so these have no
  `-module-link-name`.

  SwiftUI re-exports SwiftUICore, as on iOS 18 and later. The protocols that
  must be resilient across modules (`View`, `App`, `Scene`, `ShapeStyle` and
  others) live in SwiftUICore with `@_originallyDefinedIn(module: "SwiftUI",
  iOS 18.0)`, so their symbols carry SwiftUI's name, and `SwiftUI.tbd`
  exports them. `SwiftUICore.tbd` exports nothing: it is only there for the
  autolink, and the linker drops it because nothing uses it. Apps built with
  Xcode load SwiftUI and DeveloperToolsSupport only.

  `Combine` has the publishers, subscribers, subjects and operators Expo's
  modules use, `ObservableObject` and `@Published`; Foundation re-exports it
  in the interface, as on iOS. `CryptoKit` has swift-crypto's whole API:
  digests, HMAC, HKDF, AES-GCM, ChaChaPoly, the NIST curves, Curve25519,
  HPKE and the rest. Its `SecureEnclave` is cerise's
  (`swift/frameworks/CryptoKit/`): cerise has no enclave, so
  `SecureEnclave.isAvailable` is false and its keys are ordinary P-256 keys.
  `ActivityKit` has Live Activities' API; cerise can't show one, so
  `Activity.request` throws `.unsupported`. `WidgetKit` also has static and
  SiriKit-intent configurations and the Live Activity and Dynamic Island
  configurations widget extensions declare. `_QuickLook_SwiftUI` has the
  `quickLookPreview` modifiers. `VisionKit` has the image analysis API
  expo-image uses (`ImageAnalyzer`, `ImageAnalysisInteraction`); analysis
  is never supported, so `ImageAnalyzer.isSupported` is false. `TipKit`
  keeps tips' state in memory: a tip is pending until `Tips.configure()`,
  then available until it is invalidated or shown its maximum number of
  times; `TipUIPopoverViewController` shows the title and message.
  `AppIntents` also has the app schema macros (`@AppEntity(schema:)`,
  `@AppIntent(schema:)`, `@AppEnum(schema:)`, with the audio domain's
  schemas so far) and `@UnionValue`, which banane's compiler plugin
  expands, as it does `#Preview`: they add the conformances the macros
  list, and `@AppIntent(schema:)` makes the intent's stored properties
  parameters. `MediaIntents` has iOS 27's `AudioSearch` and `VideoSearch`,
  which an `IntentValueQuery` takes; cerise has no Siri to send one.

  SwiftUI covers Xcode's app template so far (conformance's
  `apps/hello-swiftui`). Its `#Preview` macro is
  `#externalMacro(module: "BananePreviewMacros", type: "PreviewMacro")`,
  which banane provides as a compiler plugin. Declarations are resilient and
  not inlinable, so apps import functions where Apple's inlinable bodies
  would be inlined; the symbols an app imports are otherwise the same as an
  Xcode build's (see `apps/hello-swiftui/reference/` in conformance).
- **API notes** next to the framework headers (`Foundation.apinotes`,
  `CoreGraphics.apinotes`, `UIKit.apinotes`) tell the importer how to present C and
  Objective-C declarations in Swift: `NSString` as `String`, `NSBundle` as
  `Bundle`, `CGRectGetWidth` as `CGRect.width`. They are written for cerise.

  A name that makes a declaration a member of a type (`CGRect.width`,
  `UIViewController.Transition.ZoomOptions`) only resolves when the type is
  declared earlier in the same module. So `CGGeometry.h` redeclares the
  `CFCGTypes.h` typedefs, and a header declares an outer class before the
  classes nested in it.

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
| `usr/lib/swift/libswift_Concurrency.dylib` | The concurrency runtime (`Runtimes/Core/Concurrency`), on libdispatch's executors. Xcode's app template (default main-actor isolation) links it. It calls a few private libSystem functions (`dispatch_async_swift_job`, vouchers, `os_unfair_recursive_lock`), which cerise implements as host code and dyld binds |
| `usr/lib/swift/libswift{ObjectiveC,Foundation,UIKit}.dylib` | The overlays in `swift/overlays/`, with their bodies |
| `System/Library/Frameworks/{SwiftUI,DeveloperToolsSupport,Network,WidgetKit,ActivityKit,TipKit,AppIntents,MediaIntents,Combine,CryptoKit,System,VisionKit,ExtensionFoundation}.framework` | The Swift-only frameworks in `swift/frameworks/`, with their bodies. SwiftUI's library holds SwiftUICore too |
| `usr/lib/libc++.1.dylib`, `usr/lib/libc++abi.dylib` | libc++ and libc++abi from LLVM (`llvmorg-21.1.8`) |
| `System/Library/Fonts/NotoSans{SC,TC,HK,JP,KR}-VF.otf` | Noto Sans CJK variable fonts (SIL OFL 1.1, `notofonts/noto-cjk` at `Sans2.004`, checked by SHA-256), standing in for PingFang, Hiragino and Apple SD Gothic Neo, about 52 MB. Core Text falls back to them for Chinese, Japanese and Korean, picking by language as iOS does, with every weight from Thin to Black and slanted italics. They are fetched rather than built |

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
  link, isn't in the system root yet, and neither are `_StringProcessing`
  and `RegexBuilder`.

- The overlays cover what conformance apps use so far: `ObjCBool`,
  `Selector`, `NSObject`'s `Equatable` and `Hashable` conformances,
  String/Array/Dictionary/Set/AnyHashable bridging, Foundation's value types
  listed above, `CGFloat`, and `UIApplicationMain`/`@main`. Not yet:
  `Calendar`, `TimeZone`, `IndexPath`, Combine's
  `TopLevelEncoder` conformances and the rest of the 5.2.5 Foundation overlay.
- SwiftUI's runtime (`swift/frameworks/SwiftUI/{Graph,Layout,Hosting}.swift`)
  covers Xcode's app template: `App` and `WindowGroup`, `VStack`, `Text`,
  `Image` (asset catalog images; SF Symbols draw a stand-in ring, as they
  are Apple's), `Color`, `Button` with the `.borderedProminent` style,
  padding, frames, backgrounds, `@State` and re-rendering. It evaluates the
  whole view tree again on every update and shows it as UIKit views. Other
  views and modifiers stop the app with a message. `_QuickLook_SwiftUI` is
  an interface only.
- No back-deployment libraries (`libswiftCompatibility56.a` and others),
  which the Swift driver links for deployment targets before iOS 15.4. Builds
  must pass `-runtime-compatibility-version none` for now, so apps run on
  newer iOS only. These libraries are open source
  (`stdlib/toolchain/Compatibility*`) and could be built here.
