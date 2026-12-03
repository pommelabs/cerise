// cerise: NSCoder's typed decoding methods. Swift sees
// decodeObject(of:forKey:) as generic over the decoded class, as Apple
// documents it; the Objective-C methods are refined for Swift
// (NSCoder.h) and called here.

@_exported import Foundation // Clang module
@_implementationOnly import _SwiftFoundationOverlayShims

extension NSCoder {
  public func decodeObject<DecodedObjectType>(
    of cls: DecodedObjectType.Type, forKey key: String
  ) -> DecodedObjectType?
  where DecodedObjectType: NSCoding, DecodedObjectType: NSObject {
    return __decodeObject(of: cls, forKey: key) as? DecodedObjectType
  }

  @nonobjc
  public func decodeObject(of classes: [AnyClass]?, forKey key: String) -> Any? {
    return __NSCoderDecodeObjectOfClassesForKey(self, classes.map { NSSet(array: $0) }, key)
  }
}
