# cerise

cerise is a clean-room iOS SDK: the headers, `.tbd` link stubs and (later)
`.swiftinterface` files needed to build iOS apps without Apple's SDK. It is laid
out like Apple's `iPhoneOS.sdk`, so compilers and linkers can use it as a
sysroot directly:

```sh
clang -target arm64-apple-ios15.0 -isysroot sdk/iPhoneOS.sdk -fobjc-arc -c main.m
ld64.lld -arch arm64 -platform_version ios 15.0 26.0 -syslibroot sdk/iPhoneOS.sdk \
  main.o -lSystem -lobjc -framework Foundation -framework UIKit
```

banane, Pomme Labs' Xcode-compatible build tools, uses cerise as its SDK. pomme,
the iOS simulator, will add a runtime half: real implementations behind these
interfaces.

## Status

Just enough to build a one-screen Objective-C UIKit app:

- a small libc subset, `TargetConditionals.h`, `Availability.h`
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
