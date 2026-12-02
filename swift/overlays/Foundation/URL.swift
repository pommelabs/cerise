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
  public init?(string: String) {
    guard !string.isEmpty, let url = NSURL(string: string) else { return nil }
    _url = url
  }

  /// Creates a URL from a string relative to another URL.
  public init?(string: String, relativeTo url: URL?) {
    guard !string.isEmpty,
      let u = NSURL(string: string, relativeTo: url)
    else { return nil }
    _url = u
  }

  /// Creates a file URL for a path.
  public init(fileURLWithPath path: String) {
    _url = NSURL(fileURLWithPath: path)
  }

  /// Creates a file URL for a path, saying whether it names a directory.
  public init(fileURLWithPath path: String, isDirectory: Bool) {
    _url = NSURL(fileURLWithPath: path, isDirectory: isDirectory)
  }

  /// Creates a file URL for a path relative to another URL.
  public init(fileURLWithPath path: String, relativeTo base: URL?) {
    _url = NSURL(fileURLWithPath: path, relativeTo: base)
  }

  public var absoluteString: String { _url.absoluteString ?? "" }
  public var relativeString: String { _url.relativeString }
  public var baseURL: URL? { _url.base }
  public var absoluteURL: URL { _url.absolute ?? self }
  public var scheme: String? { _url.scheme }
  public var host: String? { _url.host }
  public var port: Int? { _url.port.map { $0.intValue }.map(Int.init) }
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
