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

The device SDK also builds for 32-bit iPhones and iPods (armv7, iOS 10 and
earlier): its headers have the 32-bit sizes (`CGFloat` is `float`,
`NSInteger` is `int`, `BOOL` is `signed char`) and its stubs list armv7 with
the symbols only 32-bit code uses (`objc_msgSend_stret`, SjLj unwinding,
compiler-rt's division helpers). LLVM's ld64.lld cannot link 32-bit ARM;
banane links armv7 with ld64 from
[cctools-port](https://github.com/tpoechtrager/cctools-port). Classes, methods
and properties newer than iPhone OS 3.1 carry the version Apple's documentation
gives (`scripts/doc-availability.py`), so classes are weak-linked and clang
warns about newer calls without an `@available` check (for APIs before
iOS 11, with `-Wunguarded-availability`). So do the C functions and
constants Apple documents: a constant newer than the device's iOS that isn't
weak-linked would stop the app from launching.

The first iPhones and iPods (armv6: the original iPhone, iPhone 3G and the
first two iPod touches, iPhone OS 3.1 to iOS 4.2) share the 32-bit headers
and stubs: every stub that lists armv7 lists armv6 too, and the device
SDK's minimum deployment target is 3.1. `usr/lib/libgcc_s.1.tbd` is an
empty stub for the library clang links before iOS 5.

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
(required from iOS 27):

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
- what conformance's `rn-primitives-nativewind` (Expo SDK 58, with
  expo-image and react-native-svg) adds: Photos' image requests, Symbols'
  effects (`.bounce`, `.pulse` and the rest) and `UIImageView`'s symbol
  effect methods, VisionKit's image analysis types, Core Graphics' Swift
  names for `CGImage`, `CGFont`, `CGDataProvider`, `CGColorSpace` and
  bitmap contexts, `CTFontManagerError`'s codes, and the Foundation Swift
  names for base64 options and background URL sessions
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
- what Firefox for iOS (conformance's `firefox-ios`) adds: NaturalLanguage's
  `NLLanguageRecognizer`, written in Swift as a small script and common-word
  heuristic rather than a trained model, Safari's `SSReadingList`, vImage's
  tent blur and matrix multiply, `CFSocket`, and Bonjour service
  registration in CFNetwork (`CFNetService`), and the Swift names and
  overlays its UIKit code expects: notification names, key commands and
  menu identifiers, reserved regions and vertical bars, table view drag and
  drop, number and date format styles, and UserNotifications and ImageIO
  arriving with UIKit as they do on Apple's SDK; then camera capture and
  QR code metadata in AVFoundation, Wallet passes, SKAdNetwork, cellular
  data restrictions, Spotlight people, photo creation requests, preview
  traits, `presentationMode` and diffable reordering, and the ad
  attribution frameworks it links: AdServices (`AAAttribution`), AdSupport
  (`ASIdentifierManager`) and iAd (`ADClient`)
- what VLC for iOS (conformance's `vlc-ios`) needs to launch: Objective-C
  UTType and its common types, `UITabBarController` with iOS 26's floating
  glass tab bar and bottom accessory, `UICollectionViewController`,
  `UIPageControl`, CF notification centers, `tsearch`, thread
  cancellation state, file system dispatch sources (made, never fired),
  property list files as arrays and dictionaries, and the classes and
  constants of the audio session, Media Player, PassKit payments,
  VideoToolbox and Core Video keys it binds at load
- what VLC for iOS's iOS 27 code adds: MediaIntents (`AudioSearch`,
  `VideoSearch`), whose presence VLC checks for the iOS 27 SDK; App
  Intents' audio schemas, union values, `IntentValueQuery` and
  `IntentPerson`; and UIKit's scene accessories
  (`registerSceneAccessory(_:)`), which cerise never shows, having no
  external display

Headers record when each API arrived on iOS (`API_AVAILABLE(ios(...))`
becomes a clang availability attribute), so an app's `@available` overrides
and `#available` checks behave as they do against Apple's SDK.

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
made from Xcode's template. It also runs conformance's
`rn-primitives-nativewind`, an Expo Router app on React Native's new
architecture, to its first screen: react-native-screens' native stack runs
on cerise's `UINavigationController` and child view controllers. Auto
Layout constraints, bar appearances and bar button items are stored but not
laid out or drawn, and animations jump to their end state. Swift apps also need the Swift runtime, libc++,
the Swift overlays and (for SwiftUI) the SwiftUI framework as arm64 code;
see [swift/README.md](swift/README.md) for building them.
The system font is a stand-in, [Inter](https://github.com/rsms/inter) (SIL
Open Font License), because Apple's fonts cannot be used. Menlo and the
monospaced system font draw with
[DejaVu Sans Mono](https://dejavu-fonts.github.io) (Bitstream Vera
license), which Menlo is derived from.

MapKit's `MKMapView` draws the world from vector tiles in the
[OpenMapTiles](https://openmaptiles.org) schema, with cerise's own style.
By default they come from [OpenFreeMap](https://openfreemap.org) (free, no
key; the map shows its attribution), downloaded at most four at a time and
kept in the host's temporary folder. The `CERISE_MAP_TILES` setting picks
another source: a folder of `{z}/{x}/{y}.pbf` files (read without the
network, as tests use), a URL template with `{z}`, `{x}` and `{y}`, a
TileJSON URL, or `off`. Satellite and hybrid maps draw imagery from EOX's
[Sentinel-2 cloudless](https://cloudless.eox.at) mosaic (free with no key,
for non-commercial use under CC BY-NC-SA 4.0, credited on the map);
`CERISE_MAP_IMAGERY` names another (a folder of `{z}/{x}/{y}.jpg` or `.png`
files, a URL template, or `off`). Maps pan with a drag and zoom with a
pinch or a double tap; annotations get the delegate's views or pins, with
callouts, and overlays (polylines, polygons and circles) are drawn with
their renderers' or overlay views' colours. `CLGeocoder`,
`MKReverseGeocoder` and `MKLocalSearch` ask
[Nominatim](https://nominatim.org) (`CERISE_GEOCODER`: another Nominatim,
a Photon server, or `off`), and `MKDirections` asks
[OSRM](https://project-osrm.org)'s public servers (`CERISE_ROUTER`: another
OSRM server, or `off`), one request a second as those services ask. Core
Location has no location unless the `CERISE_LOCATION` setting gives one
(`latitude,longitude`, as the Simulator's custom location does); then the
app is authorized while in use and updates report that place.

```sh
cd runtime && cargo test
```

## Binary compatibility

Install names, symbol names, Objective-C class names and type layouts match the
iOS binary interface, because apps built against cerise must run on real
devices. Every symbol a header declares must appear in the matching `.tbd`.

A few headers of open-source libraries iOS ships are used as their projects
publish them, with their licence notices: `sqlite3.h` ([SQLite](https://sqlite.org),
public domain), `zlib.h` and `zconf.h` ([zlib](https://zlib.net) 1.3.1, zlib
licence) and `dns_sd.h` ([mDNSResponder](https://github.com/apple-oss-distributions/mDNSResponder),
BSD 3-clause).

## Clean-room rules

See [CONTRIBUTING.md](CONTRIBUTING.md). In short: never copy, paste, consult or
upload Apple's SDK, Xcode, Simulator runtimes or any other Apple-licensed
files. Work only from public documentation and observed public behaviour.

## Testing

`tests/smoke/run.sh` compiles and links a small UIKit app against the SDK. It
needs clang and lld.
`tests/armv7/run.sh` compiles an iOS 10-era app (and the smoke test's app)
for armv7 and checks that every symbol they use is in the armv7 stubs, and
compiles the app for armv6. It
needs clang, llvm-nm and PyYAML.
