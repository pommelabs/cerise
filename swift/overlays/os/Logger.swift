// The os Swift overlay: Logger (iOS 14), which takes an OSLogMessage, a
// string interpolation that the compiler turns into a format string and an
// argument buffer at compile time.
//
// Written from Apple's Logger documentation. The log methods follow the
// shape of the Swift project's test helper for the same machinery
// (stdlib/private/OSLog/OSLogTestHelper.swift, swift-6.4.3-RELEASE),
// Copyright (c) 2014 - 2020 Apple Inc. and the Swift project authors,
// licensed under Apache License v2.0 with Runtime Library Exception: they are
// emitted into the app, which calls _os_log_impl directly.

import ObjectiveC

@available(macOS 11.0, iOS 14.0, watchOS 7.0, tvOS 14.0, *)
@frozen
public struct Logger: @unchecked Sendable {
  @usableFromInline
  internal let logObject: OSLog

  /// A logger for a subsystem (usually a reverse-DNS name) and a category.
  public init(subsystem: String, category: String) {
    logObject = OSLog(subsystem: subsystem, category: category)
  }

  /// A logger that writes to an existing log.
  public init(_ logObj: OSLog) {
    logObject = logObj
  }

  /// A logger that writes to the default log.
  public init() {
    logObject = .default
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func log(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .default, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func log(level: OSLogType, _ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, level, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func trace(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .debug, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func debug(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .debug, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func info(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .info, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func notice(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .default, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func warning(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .error, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func error(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .error, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func critical(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .fault, message, dso: #dsohandle)
  }

  @_transparent
  @_alwaysEmitIntoClient
  @_optimize(none)
  public func fault(_ message: OSLogMessage) {
    _cerise_osLogInternal(logObject, .fault, message, dso: #dsohandle)
  }
}

/// Serializes the message's arguments into the buffer _os_log_impl takes.
@_transparent
@_alwaysEmitIntoClient
@_optimize(none)
@available(macOS 11.0, iOS 14.0, watchOS 7.0, tvOS 14.0, *)
public func _cerise_osLogInternal(
  _ logObject: OSLog, _ logLevel: OSLogType, _ message: OSLogMessage,
  dso: UnsafeRawPointer
) {
  // Static constants first, so that the OSLogOptimization pass folds them.
  let formatString = message.interpolation.formatString
  let preamble = message.interpolation.preamble
  let argumentCount = message.interpolation.argumentCount
  let bufferSize = message.bufferSize
  let objectCount = message.interpolation.objectArgumentCount
  let stringCount = message.interpolation.stringArgumentCount
  let uint32bufferSize = UInt32(bufferSize)
  let argumentClosures = message.interpolation.arguments.argumentClosures
  let formatStringPointer = _getGlobalStringTablePointer(formatString)

  // What runs.
  guard logObject.isEnabled(type: logLevel) else { return }
  let bufferMemory = UnsafeMutablePointer<UInt8>.allocate(capacity: bufferSize)
  // Keep the objects and strings alive until _os_log_impl returns.
  let objectArguments = createStorage(capacity: objectCount, type: NSObject.self)
  let stringArgumentOwners = createStorage(capacity: stringCount, type: Any.self)

  var currentBufferPosition = bufferMemory
  var objectArgumentsPosition = objectArguments
  var stringArgumentOwnersPosition = stringArgumentOwners
  serialize(preamble, at: &currentBufferPosition)
  serialize(argumentCount, at: &currentBufferPosition)
  argumentClosures.forEach {
    $0(&currentBufferPosition, &objectArgumentsPosition, &stringArgumentOwnersPosition)
  }

  ___os_log_impl(
    UnsafeMutableRawPointer(mutating: dso), logObject, logLevel, formatStringPointer,
    bufferMemory, uint32bufferSize)

  destroyStorage(objectArguments, count: objectCount)
  destroyStorage(stringArgumentOwners, count: stringCount)
  bufferMemory.deallocate()
}
