//===----------------------------------------------------------------------===//
//
// This source file is part of the Swift.org open source project
//
// Copyright (c) 2014 - 2017 Apple Inc. and the Swift project authors
// Licensed under Apache License v2.0 with Runtime Library Exception
//
// See https://swift.org/LICENSE.txt for license information
// See https://swift.org/CONTRIBUTORS.txt for the list of Swift project authors
//
//===----------------------------------------------------------------------===//
//
// NSString's variadic format initialisers, as in the Swift project's
// Foundation overlay (stdlib/public/Darwin/Foundation/NSString.swift).
//
//===----------------------------------------------------------------------===//

extension NSString {
  public convenience init(format: __shared NSString, _ args: CVarArg...) {
    // withVaList can't be used: 'self' can't be captured by a closure
    // before it is initialized.
    let va_args = getVaList(args)
    self.init(format: format as String, arguments: va_args)
  }

  public convenience init(
    format: __shared NSString, locale: Locale?, _ args: CVarArg...
  ) {
    let va_args = getVaList(args)
    self.init(format: format as String, locale: locale, arguments: va_args)
  }

  public class func localizedStringWithFormat(
    _ format: NSString, _ args: CVarArg...
  ) -> Self {
    return withVaList(args) {
      self.init(format: format as String, locale: Locale.current, arguments: $0)
    }
  }

  public func appendingFormat(_ format: NSString, _ args: CVarArg...) -> NSString {
    return withVaList(args) {
      self.appending(NSString(format: format as String, arguments: $0) as String) as NSString
    }
  }
}

extension NSMutableString {
  public func appendFormat(_ format: NSString, _ args: CVarArg...) {
    return withVaList(args) {
      self.append(NSString(format: format as String, arguments: $0) as String)
    }
  }
}

// As in the Swift project's Foundation overlay
// (stdlib/public/Darwin/Foundation/String.swift): an NSString in an
// AnyHashable is a String, so a dictionary bridged from Objective-C with
// NSString keys finds them by Swift String keys (a notification's
// userInfo looked up with UIResponder.keyboardFrameEndUserInfoKey).
extension NSString : _HasCustomAnyHashableRepresentation {
  // Must be @nonobjc to prevent infinite recursion trying to bridge
  // AnyHashable to NSObject.
  @nonobjc
  public func _toCustomAnyHashable() -> AnyHashable? {
    // Consistently use Swift equality and hashing semantics for all strings.
    return AnyHashable(self as String)
  }
}
