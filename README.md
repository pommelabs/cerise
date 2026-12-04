# cerise

cerise is a clean-room iOS SDK: the headers, `.tbd` link stubs and (later)
`.swiftinterface` files needed to build iOS apps without Apple's SDK. It is laid
out like Apple's `iPhoneOS.sdk`, so compilers and linkers can use it as a
sysroot directly:

```sh
clang -target arm64-apple-ios15.0 -isysroot sdk/iPhoneOS.sdk -fobjc-arc -fmodules -c main.m
clang -target arm64-apple-ios15.0 -isysroot sdk/iPhoneOS.sdk -fuse-ld=lld main.o -o Hello
```

Frameworks have module maps, so with `-fmodules` (Xcode's default) importing
UIKit links it automatically. Without modules, name frameworks on the link line
(`-framework UIKit -framework Foundation`); Foundation re-exports libobjc and
CoreFoundation, as on iOS.

There are two SDKs, as on a Mac: `sdk/iPhoneOS.sdk` for devices and
`sdk/iPhoneSimulator.sdk` for Apple's iOS Simulator (arm64 and x86_64). They
share every header; edit `iPhoneOS.sdk` and run `scripts/make-simulator-sdk.sh`
to regenerate the simulator SDK.

`platforms/` describes the two platforms the way Xcode's developer directory
does (`<Platform>.platform/Info.plist`), and each SDK has an
`SDKSettings.plist` next to its `SDKSettings.json`. Build systems that read
Xcode's layout, such as Swift Build, need these. They are generated from
`SDKSettings.json` by `scripts/make-platform-files.py`, which
`make-simulator-sdk.sh` runs.

banane, Pomme Labs' Xcode-compatible build tools, uses cerise as its SDK.
pomme, the iOS simulator, uses its runtime half in [`runtime/`](runtime): real
implementations behind these interfaces.

## Status

Just enough to build a one-screen Objective-C UIKit app that uses scenes
(required from the iOS 27 SDK; see [SDK versions](#sdk-versions)):

- a small libc subset (`FILE` is a complete struct, as on iOS, so Swift
  imports it), `TargetConditionals.h`, `Availability.h`
- clang module maps for every framework and for `Darwin` and `ObjectiveC`
- the Objective-C runtime interface (`objc/`)
- CoreFoundation, CoreGraphics geometry, Foundation and UIKit subsets
- UserNotifications, CoreMedia and CoreVideo subsets, enough for
  Flutter.framework's public headers
- `os/log.h` and `os/signpost.h` (unified logging and signposts), and a
  CoreMotion subset (the motion manager and its samples), which React Native
  libraries use
- UIKit's navigation, tab, search, sheet, split view, transition, pointer and
  trait APIs (up to iOS 27), the keychain (`Security`), `NSPredicate`, the
  core of JavaScriptCore's C API and an `AVCaptureSession` stub: what
  react-native-screens, react-native-gesture-handler, Reanimated and Expo's
  Objective-C code use
- link stubs for what Godot's prebuilt engine (`libgodot.a`, Godot 4.7)
  links against, with header subsets that declare them: Metal (the default
  device, descriptor classes, counters and error domains), OpenGLES (EAGL and
  the OpenGL ES 3.0 functions Godot calls), IOSurface, CoreText (fonts and
  descriptors), AudioToolbox and CoreAudioTypes (audio units), AVFAudio (the
  audio session and speech synthesis), CoreHaptics, GameController,
  `CAMetalLayer` and `CAEAGLLayer`, CommonCrypto digests, extended
  attributes, `getifaddrs` and the Mach clock, and SwiftUI's
  `UIViewControllerRepresentable`, `UIApplicationDelegateAdaptor` and
  `ignoresSafeArea`. Swift overlays cerise has no interface for yet
  (Metal, simd, ...) have stubs that export only their
  force-load symbol
- the Swift overlays for Dispatch (`DispatchQueue` and the rest) and os
  (`os_log`, `Logger`, `os_signpost`, `OSAllocatedUnfairLock`), and C headers
  that import into Swift as on iOS (`size_t` as `Int`, `clockid_t`,
  `qos_class_t` and `os_log_type_t` as enums, managed Core Foundation
  returns)
- what Expo's prebuilt modules and Expo Router (conformance's `hello-expo`)
  compile and link against: Photos, QuickLook, CoreServices' `UTType`
  functions, MobileCoreServices, iOS 26's Liquid Glass effects and corner
  configuration, the document picker, `AVURLAsset`, a WebKit subset
  (`WKWebView`, user scripts and script message handlers), font registration
  (`CTFontManagerRegisterFontsForURL`), `CFCGTypes.h`, where iOS 18 moved
  `CGFloat` and the geometry structs into CoreFoundation, the `kUTType`
  constants, a CoreSpotlight subset (`CSSearchableIndex` and the attribute
  set an `NSUserActivity` carries), context menus, the iOS 18 zoom
  transition, and UIKit's Swift names (enums nested in their classes, such as
  `UIControl.State` and `UIBarButtonItem.Style`, attribute keys such as
  `NSAttributedString.Key.font`, and `CGRect` members such as `width` and
  `union`)
- UniformTypeIdentifiers for Objective-C (`UTType`, its common types such
  as `UTTypeMovie`, and the document picker's `initForOpeningContentTypes:`),
  which VLC uses; Swift code keeps the overlay's `UTType` value type
- what Godot's official iOS plugins and a Sign in with Apple plugin
  (conformance's `hello-godot-plugins`) compile and link against: GameKit
  (the local player, leaderboards and scores, achievements, the Game Center
  view controller and access point), Objective-C StoreKit (product requests,
  payments, the payment queue and transactions, receipt refresh, the review
  prompt), Sign in with Apple in AuthenticationServices (the authorization
  controller, Apple ID provider, request and credential, and the button),
  AVFoundation's capture devices, discovery session and media types,
  `UIImagePickerController`, and `NSNumberFormatter`'s formatter behaviour

The surface grows as apps in `pommelabs/conformance` hit gaps.

## Runtime

`runtime/` is a Rust workspace with the frameworks an app calls while it
runs, for pomme to run iOS apps on Linux and Windows:

- `cerise-abi`: how an app's arm64 code and the runtime call each other.
- `cerise-runtime`: libSystem, libobjc, CoreFoundation, Foundation,
  CoreGraphics, UIKit and WebKit. Class objects, constant strings and method lists use the iOS arm64
  binary layout, so apps built by Xcode or banane can subclass and message
  them. UIKit draws into a display list that pomme renders.
  `WKWebView` is cerise's own API over a web engine the host provides
  (`host::web`); pomme's is WPE WebKit, built in `pommelabs/webkit`.

It implements what `pommelabs/conformance` apps need so far: today, a
scene-based Objective-C app with a window, view controller, views, labels,
and colours and images from its asset catalog (`Assets.car`, read with
banane's `assets-car` crate), in Objective-C or Swift, and a SwiftUI app
made from Xcode's template. Swift apps also need the Swift runtime, libc++,
the Swift overlays and (for SwiftUI) the SwiftUI framework as arm64 code;
see [swift/README.md](swift/README.md) for building them.
The system font is a stand-in, [Inter](https://github.com/rsms/inter) (SIL
Open Font License), because Apple's fonts cannot be used. Menlo and the
monospaced system font draw with
[DejaVu Sans Mono](https://dejavu-fonts.github.io) (Bitstream Vera
license), which Menlo is derived from.

```sh
cd runtime && cargo test
```

## SDK versions

cerise is one SDK at the current iOS version (`Version` in
`SDKSettings.json`), and supports one version back as well: today 27.2 and
26.4. There is no second copy of the headers. API carries the availability
tag of the iOS version that introduced it (`API_AVAILABLE(ios(27.0))`,
`@available(iOS 27, *)`), and `scripts/make-sdk-version.py 26.4 DIR`
writes the same SDK under the older version, for banane to register next to
the current one:

```sh
scripts/make-sdk-version.py 26.4 build/cerise-26.4
banane sdk add build/cerise-26.4/sdk/iPhoneOS.sdk
banane sdk add build/cerise-26.4/sdk/iPhoneSimulator.sdk
```

An app built with it sees `__IPHONE_OS_VERSION_MAX_ALLOWED` at 26.4, so it
takes its own iOS 26 code paths, and clang stamps it with that SDK
(`LC_BUILD_VERSION`). The runtime reads that stamp, as dyld does, and keeps
the behaviour an app built with that SDK gets on today's iOS: an app built
with the iOS 26 SDK may use the app life cycle without scenes, which the
iOS 27 SDK requires (Apple's TN3187). Each such difference is one call to
`sdk::linked_on_or_after` in `runtime/cerise-runtime/src/sdk.rs`; add one
only when a real app needs it.

When a new iOS ships, add its API with its tag, move `Version` on, and
drop the oldest version.

## Binary compatibility

Install names, symbol names, Objective-C class names and type layouts match the
iOS binary interface, because apps built against cerise must run on real
devices. Every symbol a header declares must appear in the matching `.tbd`.

## Clean-room rules

See [CONTRIBUTING.md](CONTRIBUTING.md). In short: never copy, paste, consult or
upload Apple's SDK, Xcode, Simulator runtimes or any other Apple-licensed
files. Work only from public documentation and observed public behaviour.

## Testing

`tests/smoke/run.sh` compiles and links a small UIKit app against the SDK. It
needs clang and lld. CI also runs it against the iOS 26 SDK
(`tests/smoke/run.sh build/cerise-26.4/sdk`).
