// NSKeyedArchiver and NSKeyedUnarchiver's Swift API: class lists as Swift
// arrays, typed unarchiving, and Codable values inside archives.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/nskeyedunarchiver). A
// Codable value is kept in the archive as JSON data under its key.

extension NSKeyedUnarchiver {
  /// Decodes an archive whose objects are all of the given classes.
  @available(iOS 11.0, *)
  public static func unarchivedObject(ofClasses classes: [AnyClass], from data: Data) throws -> Any? {
    let set = NSSet(array: classes.map { $0 as AnyObject }) as! Set<AnyHashable>
    return try unarchivedObject(ofClasses: set, from: data)
  }

  /// Decodes an archive whose root object is a `T`.
  @available(iOS 11.0, *)
  public static func unarchivedObject<T: NSObject & NSCoding>(ofClass cls: T.Type, from data: Data) throws -> T? {
    try unarchivedObject(ofClasses: [cls], from: data) as? T
  }

  /// Decodes an archive whose root object is an array of `T`.
  @available(iOS 14.0, *)
  public static func unarchivedArrayOfObjects<T: NSObject & NSCoding>(ofClass cls: T.Type, from data: Data) throws -> [T]? {
    try unarchivedObject(ofClasses: [NSArray.self, cls], from: data) as? [T]
  }

  /// Decodes a Codable value that `encodeEncodable(_:forKey:)` stored.
  public func decodeDecodable<T: Decodable>(_ type: T.Type, forKey key: String) -> T? {
    guard let data = decodeObject(of: NSData.self, forKey: key) as Data? else { return nil }
    do {
      return try JSONDecoder().decode(type, from: data)
    } catch {
      failWithError(error)
      return nil
    }
  }

  /// Decodes a Codable value at the top level of the archive.
  public func decodeTopLevelDecodable<T: Decodable>(_ type: T.Type, forKey key: String) throws -> T? {
    guard let data = decodeObject(of: NSData.self, forKey: key) as Data? else { return nil }
    return try JSONDecoder().decode(type, from: data)
  }
}

extension NSKeyedArchiver {
  /// Stores a Codable value in the archive under `key`.
  public func encodeEncodable<T: Encodable>(_ value: T, forKey key: String) throws {
    encode(try JSONEncoder().encode(value) as NSData, forKey: key)
  }
}
