// The os Swift overlay: os_log(), OSLog's default logs and OSLogType's
// values.
//
// The declarations follow the Swift project's os overlay
// (stdlib/public/Darwin/os/os_log.swift, swift-5.2.5-RELEASE), Copyright (c)
// 2014 - 2017 Apple Inc. and the Swift project authors, licensed under Apache
// License v2.0 with Runtime Library Exception. See swift/README.md.
//
// The bodies are cerise's own. iOS's overlay formats the variadic
// arguments through a private libsystem_trace entry point; here os_log()
// sends the format string with no arguments.

@_exported import os // Clang module
@_exported import os.log
@_implementationOnly import _SwiftOSOverlayShims

@available(macOS 10.14, iOS 12.0, watchOS 5.0, tvOS 12.0, *)
public func os_log(
  _ type: OSLogType,
  dso: UnsafeRawPointer = #dsohandle,
  log: OSLog = .default,
  _ message: StaticString,
  _ args: CVarArg...)
{
  guard log.isEnabled(type: type) else { return }
  _cerise_os_log(dso, log, type, message)
}

@available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
public func os_log(
  _ message: StaticString,
  dso: UnsafeRawPointer? = #dsohandle,
  log: OSLog = .default,
  type: OSLogType = .default,
  _ args: CVarArg...)
{
  guard log.isEnabled(type: type) else { return }
  _cerise_os_log(dso, log, type, message)
}

/// Sends `message` with an empty argument buffer (a summary byte and an
/// argument count of zero).
internal func _cerise_os_log(
  _ dso: UnsafeRawPointer?, _ log: OSLog, _ type: OSLogType, _ message: StaticString
) {
  var buffer: (UInt8, UInt8) = (0, 0)
  message.withUTF8Buffer { utf8 in
    utf8.baseAddress!.withMemoryRebound(to: CChar.self, capacity: utf8.count) { format in
      withUnsafeMutableBytes(of: &buffer) { bytes in
        ___os_log_impl(
          UnsafeMutableRawPointer(mutating: dso ?? #dsohandle), log, type, format,
          bytes.baseAddress!.assumingMemoryBound(to: UInt8.self), 2)
      }
    }
  }
}

extension OSLogType {
  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public static let `default` = __OS_LOG_TYPE_DEFAULT

  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public static let info = __OS_LOG_TYPE_INFO

  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public static let debug = __OS_LOG_TYPE_DEBUG

  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public static let error = __OS_LOG_TYPE_ERROR

  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public static let fault = __OS_LOG_TYPE_FAULT
}

extension OSLog {
  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public static let disabled = _swift_os_log_disabled()

  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public static let `default` = _swift_os_log_default()

  @available(macOS 10.12, iOS 10.0, watchOS 3.0, tvOS 10.0, *)
  public convenience init(subsystem: String, category: String) {
    self.init(__subsystem: subsystem, category: category)
  }
}

@available(*, unavailable, renamed: "OSLogType.default")
public var OS_LOG_TYPE_DEFAULT: OSLogType {
  fatalError()
}

@available(*, unavailable, renamed: "OSLogType.info")
public var OS_LOG_TYPE_INFO: OSLogType {
  fatalError()
}

@available(*, unavailable, renamed: "OSLogType.debug")
public var OS_LOG_TYPE_DEBUG: OSLogType {
  fatalError()
}

@available(*, unavailable, renamed: "OSLogType.error")
public var OS_LOG_TYPE_ERROR: OSLogType {
  fatalError()
}

@available(*, unavailable, renamed: "OSLogType.fault")
public var OS_LOG_TYPE_FAULT: OSLogType {
  fatalError()
}

// A log object is immutable once made and safe to use from any thread.
extension OSLog: @unchecked Sendable {}
