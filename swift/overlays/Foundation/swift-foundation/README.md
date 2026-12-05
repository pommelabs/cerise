# From swift-foundation

These files are Apple's own Swift Foundation code, from
[swift-foundation](https://github.com/swiftlang/swift-foundation) at
`swift-6.4.3-RELEASE` (commit `5fa10afe2b806f979c8a888e8bdeef0b321bf33c`),
under the Apache License 2.0 with Runtime Library Exception
(`sdk/licences/swift-foundation.txt`). Since iOS 17, Apple builds iOS's
Foundation from this project, so this is the code apps run on a device.

They are compiled into the Foundation overlay with the flags in
`swift/build.py` (`OVERLAY_FLAGS`), as Apple builds them into Foundation:
`FOUNDATION_FRAMEWORK`, the Builtin module and package access.

| File | From `Sources/FoundationEssentials/` |
| --- | --- |
| `FormatStyle.swift`, `ParseStrategy.swift`, `ParseableFormatStyle.swift` | `Formatting/` |
| `Date+ISO8601FormatStyle.swift`, `DateComponents+ISO8601FormatStyle.swift` | `Formatting/` |
| `FormatParsingUtilities.swift`, `BinaryInteger+NumericStringRepresentation.swift` | `Formatting/` |
| `Date+FormatStyle.swift` | `Calendar/` |
| `BufferView.swift`, `BufferViewIndex.swift`, `BufferViewIterator.swift` | `JSON/` |
| `OutputBuffer.swift` | `OutputBuffer.swift` |

`Data`'s span accessors (`bytes`, `span`, `mutableBytes`, `mutableSpan`)
are swift-foundation's too, in `../Data.swift`, from `Data/Data.swift` and
`Data/Representations/Data+LegacyRepresentation.swift`.

## Changes

Lines cerise changed are marked `// cerise:`.

- The Regex conformances of the two ISO 8601 styles are behind
  `#if CERISE_SDK_INTERFACE`: they reach the SDK's interface, but the
  runtime has no `_StringProcessing` library yet.

`Adapters.swift` is not from swift-foundation. It gives these files what
the rest of the overlay (the swift-5.2.5 overlay's `Calendar`,
`DateComponents`, `TimeZone` and `Date`) doesn't have: `Calendar.ComponentSet`,
`Date.now` and `TimeZone.gmt` cut down from swift-foundation, and small
forwarders to the 5.2.5 API. It goes away when those types come from
swift-foundation too.

## Updating

Copy the files again from the new tag, keep the changes above, and update
the tag and commit here and in `swift/README.md`.
