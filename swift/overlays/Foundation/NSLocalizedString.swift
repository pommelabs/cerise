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
