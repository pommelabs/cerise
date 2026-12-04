// URL API added in iOS 16 (swift-foundation's URL): percent-encoding
// choices for the components, path appending with a directory hint, and
// the well-known directories. Written for cerise from Apple's documentation
// for URL; the bodies use URLComponents and FileManager.

@_exported import Foundation // Clang module

@available(iOS 16.0, *)
extension URL {
  public enum DirectoryHint: Sendable {
    case isDirectory
    case notDirectory
    case checkFileSystem
    case inferFromPath
  }

  private var _components: URLComponents? {
    URLComponents(url: self, resolvingAgainstBaseURL: true)
  }

  public func path(percentEncoded: Bool = true) -> String {
    guard let c = _components else { return "" }
    return percentEncoded ? c.percentEncodedPath : c.path
  }

  public func host(percentEncoded: Bool = true) -> String? {
    guard let c = _components else { return nil }
    return percentEncoded ? c.percentEncodedHost : c.host
  }

  public func user(percentEncoded: Bool = true) -> String? {
    guard let c = _components else { return nil }
    return percentEncoded ? c.percentEncodedUser : c.user
  }

  public func password(percentEncoded: Bool = true) -> String? {
    guard let c = _components else { return nil }
    return percentEncoded ? c.percentEncodedPassword : c.password
  }

  public func query(percentEncoded: Bool = true) -> String? {
    guard let c = _components else { return nil }
    return percentEncoded ? c.percentEncodedQuery : c.query
  }

  public func fragment(percentEncoded: Bool = true) -> String? {
    guard let c = _components else { return nil }
    return percentEncoded ? c.percentEncodedFragment : c.fragment
  }

  private func _isDirectory(_ path: String, _ hint: DirectoryHint) -> Bool {
    switch hint {
    case .isDirectory: return true
    case .notDirectory: return false
    case .inferFromPath: return path.hasSuffix("/")
    case .checkFileSystem:
      guard isFileURL else { return path.hasSuffix("/") }
      var isDir: ObjCBool = false
      let full = self.path + "/" + path
      return FileManager.default.fileExists(atPath: full, isDirectory: &isDir) && isDir.boolValue
    }
  }

  public init(filePath path: String, directoryHint: DirectoryHint = .inferFromPath, relativeTo base: URL? = nil) {
    let isDir: Bool
    switch directoryHint {
    case .isDirectory: isDir = true
    case .notDirectory: isDir = false
    case .inferFromPath: isDir = path.hasSuffix("/")
    case .checkFileSystem:
      var d: ObjCBool = false
      isDir = FileManager.default.fileExists(atPath: path, isDirectory: &d) && d.boolValue
    }
    self.init(fileURLWithPath: path, isDirectory: isDir, relativeTo: base)
  }

  public func appending<S: StringProtocol>(path: S, directoryHint: DirectoryHint = .inferFromPath) -> URL {
    var result = self
    for part in String(path).split(separator: "/", omittingEmptySubsequences: true) {
      result = result.appendingPathComponent(String(part))
    }
    if _isDirectory(String(path), directoryHint), !result.path.hasSuffix("/") {
      result = result.appendingPathComponent("", isDirectory: true)
    }
    return result
  }

  public func appending<S: StringProtocol>(component: S, directoryHint: DirectoryHint = .inferFromPath) -> URL {
    let c = String(component)
    return appendingPathComponent(c, isDirectory: _isDirectory(c, directoryHint))
  }

  public func appending(queryItems: [URLQueryItem]) -> URL {
    guard var c = _components else { return self }
    c.queryItems = (c.queryItems ?? []) + queryItems
    return c.url(relativeTo: nil) ?? self
  }

  public mutating func append<S: StringProtocol>(path: S, directoryHint: DirectoryHint = .inferFromPath) {
    self = appending(path: path, directoryHint: directoryHint)
  }

  public mutating func append<S: StringProtocol>(component: S, directoryHint: DirectoryHint = .inferFromPath) {
    self = appending(component: component, directoryHint: directoryHint)
  }

  public mutating func append(queryItems: [URLQueryItem]) {
    self = appending(queryItems: queryItems)
  }

  private static func _directory(_ d: FileManager.SearchPathDirectory) -> URL {
    FileManager.default.urls(for: d, in: .userDomainMask).first
      ?? URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
  }

  public static var documentsDirectory: URL { _directory(.documentDirectory) }
  public static var cachesDirectory: URL { _directory(.cachesDirectory) }
  public static var libraryDirectory: URL { _directory(.libraryDirectory) }
  public static var applicationSupportDirectory: URL { _directory(.applicationSupportDirectory) }
  public static var temporaryDirectory: URL {
    URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
  }
  public static var homeDirectory: URL {
    URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
  }
}
