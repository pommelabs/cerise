// The Foundation Swift overlay: URL, the value type that NSURL imports as.
//
// The API follows the public Foundation documentation and the Swift
// project's Foundation overlay (stdlib/public/Darwin/Foundation/URL.swift,
// swift-5.2.5-RELEASE), Copyright (c) 2014 - 2017 Apple Inc. and the Swift
// project authors, licensed under Apache License v2.0 with Runtime Library
// Exception. See swift/README.md.
//
// A URL holds an immutable NSURL and asks it for everything. Foundation's
// apinotes bridge NSURL to URL (SwiftBridge), so NSURL in imported
// signatures appears here and in apps as URL.

@_exported import Foundation // Clang module

public struct URL: Hashable, Equatable, CustomStringConvertible,
  CustomDebugStringConvertible
{
  public typealias ReferenceType = NSURL

  @usableFromInline
  internal var _url: NSURL

  internal init(reference: NSURL) {
    _url = reference
  }

  /// Creates a URL from a string, or nil if the string isn't a valid URL.
  public init?(string: __shared String) {
    guard !string.isEmpty, let url = NSURL(string: string) else { return nil }
    _url = url
  }

  /// Creates a URL from a string relative to another URL.
  public init?(string: __shared String, relativeTo url: __shared URL?) {
    guard !string.isEmpty,
      let u = NSURL(string: string, relativeTo: url)
    else { return nil }
    _url = u
  }

  /// Creates a file URL for a path.
  public init(fileURLWithPath path: __shared String) {
    _url = NSURL(fileURLWithPath: path)
  }

  /// Creates a file URL for a path, saying whether it names a directory.
  public init(fileURLWithPath path: __shared String, isDirectory: Bool) {
    _url = NSURL(fileURLWithPath: path, isDirectory: isDirectory)
  }

  /// Creates a file URL for a path relative to another URL.
  public init(fileURLWithPath path: __shared String, relativeTo base: __shared URL?) {
    _url = NSURL(fileURLWithPath: path, relativeTo: base)
  }

  public var absoluteString: String { _url.absoluteString ?? "" }
  public var relativeString: String { _url.relativeString }
  public var baseURL: URL? { _url.baseURL }
  public var absoluteURL: URL { _url.absoluteURL ?? self }
  public var scheme: String? { _url.scheme }
  public var host: String? { _url.host }
  public var port: Int? { _url.port?.intValue }
  public var user: String? { _url.user }
  public var password: String? { _url.password }
  public var path: String { _url.path ?? "" }
  public var relativePath: String { _url.relativePath ?? "" }
  public var fragment: String? { _url.fragment }
  public var query: String? { _url.query }
  public var isFileURL: Bool { _url.isFileURL }
  public var hasDirectoryPath: Bool { _url.hasDirectoryPath }
  public var standardized: URL { _url.standardized ?? self }
  public var pathComponents: [String] { _url.pathComponents ?? [] }
  public var lastPathComponent: String { _url.lastPathComponent ?? "" }
  public var pathExtension: String { _url.pathExtension ?? "" }

  public func appendingPathComponent(_ pathComponent: String) -> URL {
    _url.appendingPathComponent(pathComponent) ?? self
  }

  public func appendingPathComponent(_ pathComponent: String, isDirectory: Bool) -> URL {
    _url.appendingPathComponent(pathComponent, isDirectory: isDirectory) ?? self
  }

  public func appendingPathExtension(_ pathExtension: String) -> URL {
    _url.appendingPathExtension(pathExtension) ?? self
  }

  public func deletingLastPathComponent() -> URL {
    _url.deletingLastPathComponent ?? self
  }

  public func deletingPathExtension() -> URL {
    _url.deletingPathExtension ?? self
  }

  public mutating func appendPathComponent(_ pathComponent: String) {
    self = appendingPathComponent(pathComponent)
  }

  public mutating func appendPathExtension(_ pathExtension: String) {
    self = appendingPathExtension(pathExtension)
  }

  public mutating func deleteLastPathComponent() {
    self = deletingLastPathComponent()
  }

  public mutating func deletePathExtension() {
    self = deletingPathExtension()
  }

  /// Creates a file URL for a path relative to another URL, saying whether
  /// it names a directory.
  public init(fileURLWithPath path: __shared String, isDirectory: Bool, relativeTo base: __shared URL?) {
    _url = NSURL(fileURLWithPath: path, isDirectory: isDirectory, relativeTo: base)
  }

  /// The URL's data representation.
  public var dataRepresentation: Data { _url.dataRepresentation }

  public var resourceSpecifier: String { _url.resourceSpecifier ?? "" }

  /// The URL with its path standardized, if it's a file URL.
  public var standardizedFileURL: URL {
    isFileURL ? (_url.standardizingPath ?? self) : self
  }

  public mutating func standardize() {
    self = standardized
  }

  /// The URL with symbolic links in its path resolved, if it's a file URL.
  public func resolvingSymlinksInPath() -> URL {
    isFileURL ? (_url.resolvingSymlinksInPath ?? self) : self
  }

  public mutating func resolveSymlinksInPath() {
    self = resolvingSymlinksInPath()
  }

  public func withUnsafeFileSystemRepresentation<ResultType>(
    _ block: (UnsafePointer<Int8>?) throws -> ResultType
  ) rethrows -> ResultType {
    try block(_url.fileSystemRepresentation)
  }

  /// Whether the resource the URL names can be reached.
  public func checkResourceIsReachable() throws -> Bool {
    try _url.checkResourceIsReachable()
    return true
  }

  /// The values of resource properties of the file the URL names.
  public func resourceValues(forKeys keys: Set<URLResourceKey>) throws -> URLResourceValues {
    let values = try _url.resourceValues(forKeys: Array(keys))
    return URLResourceValues(keys: keys, values: values)
  }

  /// Sets resource properties of the file the URL names.
  public mutating func setResourceValues(_ values: URLResourceValues) throws {
    try _url.setResourceValues(values._values)
  }

  public func setResourceValue(_ value: AnyObject?, forKey key: URLResourceKey) throws {
    try _url.setResourceValue(value, forKey: key)
  }

  public func setResourceValues(_ keyedValues: [URLResourceKey: AnyObject]) throws {
    try _url.setResourceValues(keyedValues)
  }

  /// Starts access to a security-scoped resource, such as a document the
  /// user picked.
  public func startAccessingSecurityScopedResource() -> Bool {
    _url.startAccessingSecurityScopedResource()
  }

  public func stopAccessingSecurityScopedResource() {
    _url.stopAccessingSecurityScopedResource()
  }

  public typealias BookmarkCreationOptions = NSURL.BookmarkCreationOptions
  public typealias BookmarkResolutionOptions = NSURL.BookmarkResolutionOptions

  /// Creates a URL from bookmark data, saying whether the bookmark is stale.
  public init(
    resolvingBookmarkData data: __shared Data,
    options: BookmarkResolutionOptions = [],
    relativeTo url: __shared URL? = nil,
    bookmarkDataIsStale: inout Bool
  ) throws {
    var stale: ObjCBool = false
    let resolved = try NSURL(
      byResolvingBookmarkData: data, options: options, relativeTo: url,
      bookmarkDataIsStale: &stale)
    bookmarkDataIsStale = stale.boolValue
    _url = resolved
  }

  /// Bookmark data that locates the file this URL names.
  public func bookmarkData(
    options: BookmarkCreationOptions = [],
    includingResourceValuesForKeys keys: Set<URLResourceKey>? = nil,
    relativeTo url: URL? = nil
  ) throws -> Data {
    try _url.bookmarkData(
      options: options, includingResourceValuesForKeys: keys.map { Array($0) },
      relativeTo: url)
  }

  /// The resource values stored in bookmark data.
  public static func resourceValues(
    forKeys keys: Set<URLResourceKey>, fromBookmarkData data: Data
  ) -> URLResourceValues? {
    guard let values = NSURL.resourceValues(forKeys: Array(keys), fromBookmarkData: data)
    else { return nil }
    return URLResourceValues(keys: keys, values: values)
  }

  public var description: String { _url.description }
  public var debugDescription: String { description }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(absoluteString)
  }

  public static func == (lhs: URL, rhs: URL) -> Bool {
    lhs._url.isEqual(rhs._url)
  }
}

extension URL: _ObjectiveCBridgeable {
  @_semantics("convertToObjectiveC")
  public func _bridgeToObjectiveC() -> NSURL {
    _url
  }

  public static func _forceBridgeFromObjectiveC(
    _ source: NSURL, result: inout URL?
  ) {
    result = URL(reference: source)
  }

  public static func _conditionallyBridgeFromObjectiveC(
    _ source: NSURL, result: inout URL?
  ) -> Bool {
    result = URL(reference: source)
    return true
  }

  @_effects(readonly)
  public static func _unconditionallyBridgeFromObjectiveC(_ source: NSURL?) -> URL {
    URL(reference: source!)
  }
}

extension URL: Codable {
  private enum CodingKeys: Int, CodingKey {
    case base
    case relative
  }

  public init(from decoder: Decoder) throws {
    let container = try decoder.container(keyedBy: CodingKeys.self)
    let relative = try container.decode(String.self, forKey: .relative)
    let base = try container.decodeIfPresent(URL.self, forKey: .base)
    guard let url = URL(string: relative, relativeTo: base) else {
      throw DecodingError.dataCorrupted(DecodingError.Context(
        codingPath: decoder.codingPath, debugDescription: "Invalid URL string."))
    }
    self = url
  }

  public func encode(to encoder: Encoder) throws {
    var container = encoder.container(keyedBy: CodingKeys.self)
    try container.encode(relativeString, forKey: .relative)
    if let base = baseURL {
      try container.encode(base, forKey: .base)
    }
  }
}

extension NSURL: _HasCustomAnyHashableRepresentation {
  public func _toCustomAnyHashable() -> AnyHashable? {
    AnyHashable(self as URL)
  }
}

/// Resource values of a file, as `URL.resourceValues(forKeys:)` gives them.
/// Each property is nil when its key wasn't asked for or has no value.
public struct URLResourceValues {
  internal var _values: [URLResourceKey: Any]
  internal var _keys: Set<URLResourceKey>

  public init() {
    _values = [:]
    _keys = []
  }

  internal init(keys: Set<URLResourceKey>, values: [URLResourceKey: Any]) {
    _values = values
    _keys = keys
  }

  private func _get<T>(_ key: URLResourceKey) -> T? {
    _values[key] as? T
  }

  private mutating func _set(_ key: URLResourceKey, newValue: Any?) {
    _keys.insert(key)
    _values[key] = newValue
  }

  /// Every value asked for, by key.
  public var allValues: [URLResourceKey: Any] { _values }

  public var name: String? {
    get { _get(.nameKey) }
    set { _set(.nameKey, newValue: newValue) }
  }
  public var localizedName: String? { _get(.localizedNameKey) }
  public var isRegularFile: Bool? { _get(.isRegularFileKey) }
  public var isDirectory: Bool? { _get(.isDirectoryKey) }
  public var isSymbolicLink: Bool? { _get(.isSymbolicLinkKey) }
  public var isVolume: Bool? { _get(.isVolumeKey) }
  public var isPackage: Bool? {
    get { _get(.isPackageKey) }
    set { _set(.isPackageKey, newValue: newValue) }
  }
  public var isHidden: Bool? {
    get { _get(.isHiddenKey) }
    set { _set(.isHiddenKey, newValue: newValue) }
  }
  public var hasHiddenExtension: Bool? {
    get { _get(.hasHiddenExtensionKey) }
    set { _set(.hasHiddenExtensionKey, newValue: newValue) }
  }
  public var creationDate: Date? {
    get { _get(.creationDateKey) }
    set { _set(.creationDateKey, newValue: newValue) }
  }
  public var contentAccessDate: Date? {
    get { _get(.contentAccessDateKey) }
    set { _set(.contentAccessDateKey, newValue: newValue) }
  }
  public var contentModificationDate: Date? {
    get { _get(.contentModificationDateKey) }
    set { _set(.contentModificationDateKey, newValue: newValue) }
  }
  public var attributeModificationDate: Date? { _get(.attributeModificationDateKey) }
  public var linkCount: Int? { _get(.linkCountKey) }
  public var parentDirectory: URL? { _get(.parentDirectoryURLKey) }
  public var volume: URL? { _get(.volumeURLKey) }
  public var typeIdentifier: String? { _get(.typeIdentifierKey) }
  public var localizedTypeDescription: String? { _get(.localizedTypeDescriptionKey) }
  public var preferredIOBlockSize: Int? { _get(.preferredIOBlockSizeKey) }
  public var isReadable: Bool? { _get(.isReadableKey) }
  public var isWritable: Bool? { _get(.isWritableKey) }
  public var isExecutable: Bool? { _get(.isExecutableKey) }
  public var isExcludedFromBackup: Bool? {
    get { _get(.isExcludedFromBackupKey) }
    set { _set(.isExcludedFromBackupKey, newValue: newValue) }
  }
  public var path: String? { _get(.pathKey) }
  public var canonicalPath: String? { _get(.canonicalPathKey) }
  public var documentIdentifier: Int? { _get(.documentIdentifierKey) }
  public var fileResourceIdentifier: (NSCopying & NSSecureCoding & NSObjectProtocol)? { _get(.fileResourceIdentifierKey) }
  public var addedToDirectoryDate: Date? { _get(.addedToDirectoryDateKey) }
  public var volumeLocalizedFormatDescription: String? { _get(.volumeLocalizedFormatDescriptionKey) }
  public var volumeTotalCapacity: Int? { _get(.volumeTotalCapacityKey) }
  public var volumeAvailableCapacity: Int? { _get(.volumeAvailableCapacityKey) }
  public var volumeAvailableCapacityForImportantUsage: Int64? { _get(.volumeAvailableCapacityForImportantUsageKey) }
  public var volumeAvailableCapacityForOpportunisticUsage: Int64? { _get(.volumeAvailableCapacityForOpportunisticUsageKey) }
  public var volumeResourceCount: Int? { _get(.volumeResourceCountKey) }
  public var volumeIsReadOnly: Bool? { _get(.volumeIsReadOnlyKey) }
  public var volumeIsRemovable: Bool? { _get(.volumeIsRemovableKey) }
  public var volumeIsInternal: Bool? { _get(.volumeIsInternalKey) }
  public var volumeIsLocal: Bool? { _get(.volumeIsLocalKey) }
  public var volumeUUIDString: String? { _get(.volumeUUIDStringKey) }
  public var volumeName: String? {
    get { _get(.volumeNameKey) }
    set { _set(.volumeNameKey, newValue: newValue) }
  }
  public var volumeLocalizedName: String? { _get(.volumeLocalizedNameKey) }
  public var fileSize: Int? { _get(.fileSizeKey) }
  public var fileAllocatedSize: Int? { _get(.fileAllocatedSizeKey) }
  public var totalFileSize: Int? { _get(.totalFileSizeKey) }
  public var totalFileAllocatedSize: Int? { _get(.totalFileAllocatedSizeKey) }
  public var isAliasFile: Bool? { _get(.isAliasFileKey) }
  public var volumeIdentifier: (NSCopying & NSSecureCoding & NSObjectProtocol)? { _get(.volumeIdentifierKey) }
  public var isUbiquitousItem: Bool? { _get(.isUbiquitousItemKey) }
  public var ubiquitousItemHasUnresolvedConflicts: Bool? { _get(.ubiquitousItemHasUnresolvedConflictsKey) }
  public var ubiquitousItemIsDownloading: Bool? { _get(.ubiquitousItemIsDownloadingKey) }
  public var ubiquitousItemIsUploaded: Bool? { _get(.ubiquitousItemIsUploadedKey) }
  public var ubiquitousItemIsUploading: Bool? { _get(.ubiquitousItemIsUploadingKey) }
  public var ubiquitousItemDownloadingStatus: URLUbiquitousItemDownloadingStatus? {
    (_values[.ubiquitousItemDownloadingStatusKey] as? String).map(URLUbiquitousItemDownloadingStatus.init(rawValue:))
  }
}
