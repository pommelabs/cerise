// CoreTransferable: how a type turns into data, files or other types for
// drag and drop, sharing, the pasteboard and the photo picker, and back.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/coretransferable). A representation
// here can export and import its item; the system features that move items
// between apps use those.

import Foundation
@_exported import UniformTypeIdentifiers

/// A type that can be moved between apps and processes.
@available(iOS 16.0, *)
public protocol Transferable {
  associatedtype Representation: TransferRepresentation
  /// The ways this type can be represented, most preferred first.
  @TransferRepresentationBuilder<Self> static var transferRepresentation: Representation { get }
}

/// One way of representing a transferable item.
@available(iOS 16.0, *)
public protocol TransferRepresentation<Item>: Sendable {
  associatedtype Item: Transferable
  associatedtype Body: TransferRepresentation
  @TransferRepresentationBuilder<Item> var body: Body { get }
}

/// A representation's ability to make and read data: what cerise's
/// representations have in place of a body.
@available(iOS 16.0, *)
public protocol _CeriseTransferConverting {
  /// The representation's converters, as `[_TransferConverter<Item>]`.
  var _anyConverters: [Any] { get }
}

/// One content type an item can be written as or read from.
@available(iOS 16.0, *)
public struct _TransferConverter<Item>: @unchecked Sendable {
  public let contentType: UTType
  public let export: ((Item) async throws -> Data)?
  public let `import`: ((Data) async throws -> Item)?
}

@available(iOS 16.0, *)
extension TransferRepresentation {
  internal var _allConverters: [_TransferConverter<Item>] {
    if let c = self as? any _CeriseTransferConverting {
      return c._anyConverters.compactMap { $0 as? _TransferConverter<Item> }
    }
    if Body.self == Never.self { return [] }
    return body._allConverters.compactMap { $0 as Any as? _TransferConverter<Item> }
  }
}

@available(iOS 16.0, *)
extension Never: TransferRepresentation {
  public typealias Item = Never
  public var body: Never { return fatalError() }
}

@available(iOS 16.0, *)
extension Never: Transferable {
  public static var transferRepresentation: Never { fatalError() }
}

/// Builds a type's representations from the statements of
/// `transferRepresentation`.
@available(iOS 16.0, *)
@resultBuilder
public struct TransferRepresentationBuilder<Item: Transferable> {
  public static func buildExpression<R: TransferRepresentation>(_ r: R) -> R where R.Item == Item { r }
  public static func buildBlock<R: TransferRepresentation>(_ r: R) -> R where R.Item == Item { r }
  public static func buildBlock<each R: TransferRepresentation>(_ r: repeat each R) -> _TransferRepresentationList<Item> {
    var converters: [_TransferConverter<Item>] = []
    repeat converters.append(contentsOf: _converters(of: each r))
    return _TransferRepresentationList(_converters: converters)
  }
  public static func buildLimitedAvailability<R: TransferRepresentation>(_ r: R) -> _TransferRepresentationList<Item> where R.Item == Item {
    _TransferRepresentationList(_converters: r._allConverters)
  }
  public static func buildOptional<R: TransferRepresentation>(_ r: R?) -> _TransferRepresentationList<Item> where R.Item == Item {
    _TransferRepresentationList(_converters: r?._allConverters ?? [])
  }
  public static func buildEither<R: TransferRepresentation>(first r: R) -> _TransferRepresentationList<Item> where R.Item == Item {
    _TransferRepresentationList(_converters: r._allConverters)
  }
  public static func buildEither<R: TransferRepresentation>(second r: R) -> _TransferRepresentationList<Item> where R.Item == Item {
    _TransferRepresentationList(_converters: r._allConverters)
  }
  internal static func _converters<R: TransferRepresentation>(of r: R) -> [_TransferConverter<Item>] {
    r._allConverters.compactMap { $0 as Any as? _TransferConverter<Item> }
  }
}

/// Several representations, in order of preference.
@available(iOS 16.0, *)
public struct _TransferRepresentationList<Item: Transferable>: TransferRepresentation, _CeriseTransferConverting, @unchecked Sendable {
  public let _converters: [_TransferConverter<Item>]
  public var _anyConverters: [Any] { _converters }
  public var body: Never { return fatalError() }
}

/// An item represented as data of one content type.
@available(iOS 16.0, *)
public struct DataRepresentation<Item: Transferable>: TransferRepresentation, _CeriseTransferConverting, @unchecked Sendable {
  public let _converters: [_TransferConverter<Item>]
  public var _anyConverters: [Any] { _converters }
  public var body: Never { return fatalError() }

  public init(contentType: UTType, exporting: @escaping @Sendable (Item) async throws -> Data,
              importing: @escaping @Sendable (Data) async throws -> Item) {
    _converters = [_TransferConverter(contentType: contentType, export: exporting, import: importing)]
  }
  public init(exportedContentType: UTType, exporting: @escaping @Sendable (Item) async throws -> Data) {
    _converters = [_TransferConverter(contentType: exportedContentType, export: exporting, import: nil)]
  }
  public init(importedContentType: UTType, importing: @escaping @Sendable (Data) async throws -> Item) {
    _converters = [_TransferConverter(contentType: importedContentType, export: nil, import: importing)]
  }
}

/// A file that an item is transferred as.
@available(iOS 16.0, *)
public struct SentTransferredFile: Sendable {
  public let file: URL
  public let allowAccessingOriginalFile: Bool
  public init(_ file: URL, allowAccessingOriginalFile: Bool = false) {
    self.file = file
    self.allowAccessingOriginalFile = allowAccessingOriginalFile
  }
}

/// A file that was received.
@available(iOS 16.0, *)
public struct ReceivedTransferredFile: Sendable {
  public let file: URL
  public let isOriginalFile: Bool
}

/// An item represented as a file of one content type.
@available(iOS 16.0, *)
public struct FileRepresentation<Item: Transferable>: TransferRepresentation, _CeriseTransferConverting, @unchecked Sendable {
  public let _converters: [_TransferConverter<Item>]
  public var _anyConverters: [Any] { _converters }
  public var body: Never { return fatalError() }

  public init(contentType: UTType, shouldAttemptToOpenInPlace: Bool = false,
              exporting: @escaping @Sendable (Item) async throws -> SentTransferredFile,
              importing: @escaping @Sendable (ReceivedTransferredFile) async throws -> Item) {
    _converters = [_TransferConverter(
      contentType: contentType,
      export: { try Data(contentsOf: try await exporting($0).file) },
      import: { data in
        let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try data.write(to: url)
        return try await importing(ReceivedTransferredFile(file: url, isOriginalFile: false))
      })]
  }
  public init(exportedContentType: UTType, shouldAllowToOpenInPlace: Bool = false,
              exporting: @escaping @Sendable (Item) async throws -> SentTransferredFile) {
    _converters = [_TransferConverter(contentType: exportedContentType,
                                      export: { try Data(contentsOf: try await exporting($0).file) }, import: nil)]
  }
  public init(importedContentType: UTType, shouldAttemptToOpenInPlace: Bool = false,
              importing: @escaping @Sendable (ReceivedTransferredFile) async throws -> Item) {
    self.init(contentType: importedContentType, exporting: { _ in throw CocoaError(.featureUnsupported) },
              importing: importing)
  }
}

/// An item represented by another transferable value.
@available(iOS 16.0, *)
public struct ProxyRepresentation<Item: Transferable, ProxyRepresentation: Transferable>: TransferRepresentation, _CeriseTransferConverting, @unchecked Sendable {
  public let _converters: [_TransferConverter<Item>]
  public var _anyConverters: [Any] { _converters }
  public var body: Never { return fatalError() }

  public init(exporting: @escaping @Sendable (Item) throws -> ProxyRepresentation) {
    _converters = ProxyRepresentation._selfConverters.compactMap { c in
      guard let export = c.export else { return nil }
      return _TransferConverter(contentType: c.contentType,
                                export: { try await export(try exporting($0)) }, import: nil)
    }
  }
  public init(exporting: @escaping @Sendable (Item) throws -> ProxyRepresentation,
              importing: @escaping @Sendable (ProxyRepresentation) throws -> Item) {
    _converters = ProxyRepresentation._selfConverters.map { c in
      _TransferConverter(contentType: c.contentType,
                         export: c.export.map { export in { try await export(try exporting($0)) } },
                         import: c.import.map { imp in { try importing(try await imp($0)) } })
    }
  }
}

/// An item represented as JSON.
@available(iOS 16.0, *)
public struct CodableRepresentation<Item: Transferable & Codable>: TransferRepresentation, _CeriseTransferConverting, @unchecked Sendable {
  public let _converters: [_TransferConverter<Item>]
  public var _anyConverters: [Any] { _converters }
  public var body: Never { return fatalError() }

  public init(contentType: UTType) {
    _converters = [_TransferConverter(contentType: contentType,
                                      export: { try JSONEncoder().encode($0) },
                                      import: { try JSONDecoder().decode(Item.self, from: $0) })]
  }
  public init(for itemType: Item.Type, contentType: UTType) { self.init(contentType: contentType) }
}

@available(iOS 16.0, *)
extension Transferable {
  /// The type's converters. A representation's item is the type itself
  /// (an opaque `some TransferRepresentation` hides that from the
  /// compiler, so the converters are cast).
  internal static var _selfConverters: [_TransferConverter<Self>] {
    transferRepresentation._allConverters.compactMap { $0 as Any as? _TransferConverter<Self> }
  }

  /// The content types this type can be exported as, in order of preference.
  public var exportedContentTypes: [UTType] {
    Self._selfConverters.filter { $0.export != nil }.map(\.contentType)
  }
  /// The content types this type can be imported from.
  public static var importedContentTypes: [UTType] {
    _selfConverters.filter { $0.import != nil }.map(\.contentType)
  }
  /// The item as data of `contentType`.
  public func exported(as contentType: UTType? = nil) async throws -> Data {
    let converters = Self._selfConverters
    guard let c = converters.first(where: { $0.export != nil && (contentType == nil || $0.contentType.conforms(to: contentType!)) }),
          let export = c.export else { throw CocoaError(.featureUnsupported) }
    return try await export(self)
  }
  /// Makes an item from data of `contentType`.
  public init(importing data: Data, contentType: UTType?) async throws {
    let converters = Self._selfConverters
    guard let c = converters.first(where: { $0.import != nil && (contentType == nil || contentType!.conforms(to: $0.contentType)) }),
          let imp = c.import else { throw CocoaError(.featureUnsupported) }
    self = try await imp(data)
  }
}

@available(iOS 16.0, *)
extension Data: Transferable {
  public static var transferRepresentation: DataRepresentation<Data> {
    DataRepresentation(contentType: .data, exporting: { $0 }, importing: { $0 })
  }
}

@available(iOS 16.0, *)
extension String: Transferable {
  public static var transferRepresentation: DataRepresentation<String> {
    DataRepresentation(contentType: .utf8PlainText, exporting: { Data($0.utf8) },
                       importing: { String(decoding: $0, as: UTF8.self) })
  }
}

@available(iOS 16.0, *)
extension URL: Transferable {
  public static var transferRepresentation: DataRepresentation<URL> {
    DataRepresentation(contentType: .url, exporting: { Data($0.absoluteString.utf8) },
                       importing: { data in
                         guard let url = URL(string: String(decoding: data, as: UTF8.self)) else {
                           throw CocoaError(.fileReadCorruptFile)
                         }
                         return url
                       })
  }
}
