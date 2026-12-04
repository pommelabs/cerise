// AttributeContainer: a set of text attributes.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/attributecontainer).
// cerise's container holds the attributes by their NSAttributedString keys.
// Frameworks add typed properties for their own attributes (UIKit's font and
// colors); Apple's attribute scopes and dynamic member lookup aren't here yet.

public struct AttributeContainer {
  /// The attributes, by key.
  public var _attributes: [NSAttributedString.Key: Any]

  public init() {
    _attributes = [:]
  }

  public init(_ dictionary: [NSAttributedString.Key: Any]) {
    _attributes = dictionary
  }
}
