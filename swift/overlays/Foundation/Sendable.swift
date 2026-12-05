// The Foundation Swift overlay: Sendable conformances of the value types,
// as Swift 6 code expects (an Expo module captures a Data and a URLRequest
// in a closure it sends to a DispatchQueue).
//
// Each type holds an immutable reference or copies its storage on write, so
// it is safe to send. Sendable is a marker protocol: these conformances add
// no symbols to the library.

extension Data: @unchecked Sendable {}
extension URLRequest: @unchecked Sendable {}
extension URL: @unchecked Sendable {}
extension Date: @unchecked Sendable {}
extension UUID: @unchecked Sendable {}
extension Locale: @unchecked Sendable {}
extension IndexSet: @unchecked Sendable {}
extension CharacterSet: @unchecked Sendable {}
extension URLComponents: @unchecked Sendable {}
extension URLQueryItem: @unchecked Sendable {}

// Types that Apple's SDK marks Sendable: locks are made to be shared between
// threads, and bundles and formatters are documented as thread-safe.
extension NSLock: @unchecked Sendable {}
extension NSRecursiveLock: @unchecked Sendable {}
extension NSCondition: @unchecked Sendable {}
extension NSConditionLock: @unchecked Sendable {}
extension Bundle: @unchecked Sendable {}
extension Formatter: @unchecked Sendable {}
extension URLProtectionSpace: @unchecked Sendable {}
extension URLCredential: @unchecked Sendable {}

// Apple's SDK marks KVO observation tokens Sendable, so apps invalidate them
// from a nonisolated deinit.
extension NSKeyValueObservation: @unchecked Sendable {}
