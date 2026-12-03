// The os Swift overlay: os_signpost() and OSSignpostID.
//
// The declarations follow the Swift project's os overlay
// (stdlib/public/Darwin/os/os_signpost.swift, swift-5.2.5-RELEASE), Copyright
// (c) 2014 - 2017 Apple Inc. and the Swift project authors, licensed under
// Apache License v2.0 with Runtime Library Exception. See swift/README.md.
// As with os_log(), the arguments aren't sent.

@_exported import os // Clang module
@_exported import os.signpost
@_implementationOnly import _SwiftOSOverlayShims
import os.log

@available(macOS 10.14, iOS 12.0, watchOS 5.0, tvOS 12.0, *)
public func os_signpost(
  _ type: OSSignpostType,
  dso: UnsafeRawPointer = #dsohandle,
  log: OSLog,
  name: StaticString,
  signpostID: OSSignpostID = .exclusive
) {
  let hasValidID = signpostID != .invalid && signpostID != .null
  guard log.signpostsEnabled && hasValidID else { return }
  _cerise_os_signpost(dso, log, type, name, signpostID, "")
}

@available(macOS 10.14, iOS 12.0, watchOS 5.0, tvOS 12.0, *)
public func os_signpost(
  _ type: OSSignpostType,
  dso: UnsafeRawPointer = #dsohandle,
  log: OSLog,
  name: StaticString,
  signpostID: OSSignpostID = .exclusive,
  _ format: StaticString,
  _ arguments: CVarArg...
) {
  let hasValidID = signpostID != .invalid && signpostID != .null
  guard log.signpostsEnabled && hasValidID else { return }
  _cerise_os_signpost(dso, log, type, name, signpostID, format)
}

/// Emits a signpost with its name and format string and an empty argument
/// buffer, like _cerise_os_log.
internal func _cerise_os_signpost(
  _ dso: UnsafeRawPointer, _ log: OSLog, _ type: OSSignpostType, _ name: StaticString,
  _ id: OSSignpostID, _ format: StaticString
) {
  var buffer: (UInt8, UInt8) = (0, 0)
  name.withUTF8Buffer { nameUTF8 in
    nameUTF8.baseAddress!.withMemoryRebound(to: CChar.self, capacity: nameUTF8.count) { name in
      format.withUTF8Buffer { formatUTF8 in
        formatUTF8.baseAddress!.withMemoryRebound(to: CChar.self, capacity: formatUTF8.count) {
          format in
          withUnsafeMutableBytes(of: &buffer) { bytes in
            ___os_signpost_emit_with_name_impl(
              UnsafeMutableRawPointer(mutating: dso), log, type, id.rawValue, name, format,
              bytes.baseAddress!.assumingMemoryBound(to: UInt8.self), 2)
          }
        }
      }
    }
  }
}

@available(macOS 10.14, iOS 12.0, watchOS 5.0, tvOS 12.0, *)
extension OSSignpostType {
  public static let event = __OS_SIGNPOST_EVENT
  public static let begin = __OS_SIGNPOST_INTERVAL_BEGIN
  public static let end = __OS_SIGNPOST_INTERVAL_END
}

@available(macOS 10.14, iOS 12.0, watchOS 5.0, tvOS 12.0, *)
public struct OSSignpostID {
  public let rawValue: os_signpost_id_t

  public static let exclusive = OSSignpostID(_swift_os_signpost_id_exclusive())
  public static let invalid = OSSignpostID(_swift_os_signpost_id_invalid())
  public static let null = OSSignpostID(_swift_os_signpost_id_null())

  public init(log: OSLog) {
    self.rawValue = __os_signpost_id_generate(log)
  }

  public init(log: OSLog, object: AnyObject) {
    self.rawValue = __os_signpost_id_make_with_pointer(log,
        UnsafeRawPointer(Unmanaged.passUnretained(object).toOpaque()))
  }

  public init(_ value: UInt64) {
    self.rawValue = value
  }
}

@available(macOS 10.14, iOS 12.0, watchOS 5.0, tvOS 12.0, *)
extension OSSignpostID : Comparable {
  public static func < (a: OSSignpostID, b: OSSignpostID) -> Bool {
    return a.rawValue < b.rawValue
  }

  public static func == (a: OSSignpostID, b: OSSignpostID) -> Bool {
    return a.rawValue == b.rawValue
  }
}

@available(macOS 10.14, iOS 12.0, watchOS 5.0, tvOS 12.0, *)
extension OSLog {
  public struct Category {
    public let rawValue: String
    public static let pointsOfInterest =
        Category(string: String(cString: _swift_os_signpost_points_of_interest()))
    private init(string: String) {
      self.rawValue = string
    }
  }

  public convenience init(subsystem: String, category: Category) {
    self.init(__subsystem: subsystem, category: category.rawValue)
  }

  public var signpostsEnabled: Bool {
    return __os_signpost_enabled(self)
  }
}
