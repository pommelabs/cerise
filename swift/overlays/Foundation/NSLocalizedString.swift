// NSLocalizedString for Swift.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/nslocalizedstring(_:tablename:bundle:value:comment:)).
// In Objective-C it is a macro, which Swift can't import.

/// The localized version of a string from the table in the bundle.
public func NSLocalizedString(
  _ key: String,
  tableName: String? = nil,
  bundle: Bundle = Bundle.main,
  value: String = "",
  comment: String
) -> String {
  return bundle.localizedString(forKey: key, value: value, table: tableName)
}

// Foundation makes the Darwin module's Swift API (such as tgmath's Float
// overloads of round, pow and log) visible to code that imports it, as on
// iOS.
@_exported import Darwin

// From Apple's public documentation of NSLocking.withLock(_:).
extension NSLocking {
  /// Runs the closure while holding the lock. Emitted into the client: iOS's
  /// Foundation exports no symbol for it.
  @_alwaysEmitIntoClient
  public func withLock<R>(_ body: () throws -> R) rethrows -> R {
    self.lock()
    defer { self.unlock() }
    return try body()
  }
}
