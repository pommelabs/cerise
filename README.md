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

banane, Pomme Labs' Xcode-compatible build tools, uses cerise as its SDK. pomme,
the iOS simulator, will add a runtime half: real implementations behind these
interfaces.

## Status

Just enough to build a one-screen Objective-C UIKit app that uses scenes
(required from iOS 27):

- a small libc subset, `TargetConditionals.h`, `Availability.h`
- clang module maps for every framework and for `Darwin` and `ObjectiveC`
- the Objective-C runtime interface (`objc/`)
- CoreFoundation, CoreGraphics geometry, Foundation and UIKit subsets

The surface grows as apps in `pommelabs/conformance` hit gaps.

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
needs clang and lld.
