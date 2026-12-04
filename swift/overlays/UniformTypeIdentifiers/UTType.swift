// UniformTypeIdentifiers: UTType, a type of data such as an image or a
// folder.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/uniformtypeidentifiers). Names, labels
// and generic signatures follow the documentation and the symbols that
// Expo's prebuilt ExpoFileSystem (built with Xcode) imports. Bodies are
// cerise's own: a table of the system's common types. See swift/README.md.

@_exported import UniformTypeIdentifiers // Clang module, which re-exports Foundation
import Foundation

/// A class of tags, such as filename extensions or MIME types, that
/// identify a type.
public struct UTTagClass: RawRepresentable, Hashable, Sendable, Codable,
  CustomStringConvertible {
  public let rawValue: String

  public init(rawValue: String) {
    self.rawValue = rawValue
  }

  public var description: String { return rawValue }

  /// The tag class for filename extensions.
  public static let filenameExtension = UTTagClass(rawValue: "public.filename-extension")
  /// The tag class for MIME types.
  public static let mimeType = UTTagClass(rawValue: "public.mime-type")
}

/// A structure that represents a type of data to load, send, or receive.
public struct UTType: Hashable, Sendable, Codable, CustomStringConvertible,
  CustomDebugStringConvertible {
  /// The string that represents the type.
  public let identifier: String
  private let parents: [String]
  private let tagTable: [UTTagClass: [String]]
  /// A Boolean value that indicates whether the system generated the type.
  public let isDynamic: Bool

  private init(_ identifier: String, _ parents: [String], _ tags: [UTTagClass: [String]],
               dynamic: Bool = false) {
    self.identifier = identifier
    self.parents = parents
    self.tagTable = tags
    self.isDynamic = dynamic
  }

  /// Creates a type based on an identifier, if the system knows it.
  public init?(_ identifier: String) {
    guard let t = _UTTypeRegistry.types[identifier.lowercased()] else { return nil }
    self = t
  }

  /// Creates a type your app imports, by identifier.
  public init(importedAs identifier: String, conformingTo parentType: UTType? = nil) {
    self = UTType(identifier) ?? UTType(identifier, [(parentType ?? .data).identifier], [:])
  }

  /// Creates a type your app owns, by identifier.
  public init(exportedAs identifier: String, conformingTo parentType: UTType? = nil) {
    self = UTType(identifier) ?? UTType(identifier, [(parentType ?? .data).identifier], [:])
  }

  /// Creates a type that represents the specified tag and tag class and
  /// conforms to an existing type.
  public init?(tag: String, tagClass: UTTagClass, conformingTo supertype: UTType?) {
    let lower = tag.lowercased()
    let candidates = _UTTypeRegistry.all.filter {
      $0.tagTable[tagClass]?.contains(lower) ?? false
    }
    if let found = candidates.first(where: { supertype == nil || $0.conforms(to: supertype!) }) {
      self = found
      return
    }
    // Like iOS, an unknown tag gets a dynamic type.
    let parent = supertype ?? .data
    let encoded = tag.utf8.map { String($0, radix: 16) }.joined()
    self = UTType("dyn.cerise-\(tagClass.rawValue)-\(encoded)", [parent.identifier],
                  [tagClass: [lower]], dynamic: true)
  }

  /// Creates a type that represents the specified filename extension and
  /// conforms to an existing type.
  public init?(filenameExtension: String, conformingTo supertype: UTType = .data) {
    self.init(tag: filenameExtension, tagClass: .filenameExtension, conformingTo: supertype)
  }

  /// Creates a type that represents the specified MIME type and conforms to
  /// an existing type.
  public init?(mimeType: String, conformingTo supertype: UTType = .data) {
    self.init(tag: mimeType, tagClass: .mimeType, conformingTo: supertype)
  }

  /// The tag specification dictionary of the type.
  public var tags: [UTTagClass: [String]] { return tagTable }

  /// The preferred filename extension for the type.
  public var preferredFilenameExtension: String? {
    return tagTable[.filenameExtension]?.first
  }

  /// The preferred MIME type for the type.
  public var preferredMIMEType: String? {
    return tagTable[.mimeType]?.first
  }

  /// A localized string that describes the type.
  public var localizedDescription: String? { return nil }

  /// A Boolean value that indicates whether the system declares the type.
  public var isDeclared: Bool { return !isDynamic }

  /// A Boolean value that indicates whether the type is in the public
  /// domain.
  public var isPublic: Bool { return identifier.hasPrefix("public.") }

  /// The set of types the type directly or indirectly conforms to.
  public var supertypes: Set<UTType> {
    var out = Set<UTType>()
    var work = parents
    while let id = work.popLast() {
      guard let t = UTType(id), out.insert(t).inserted else { continue }
      work += t.parents
    }
    return out
  }

  /// Returns a Boolean value that indicates whether a type conforms to the
  /// type you specify.
  public func conforms(to type: UTType) -> Bool {
    return self == type || supertypes.contains(type)
  }

  /// Returns a Boolean value that indicates whether a type is higher in a
  /// hierarchy than the type you specify.
  public func isSupertype(of type: UTType) -> Bool {
    return type != self && type.conforms(to: self)
  }

  /// Returns a Boolean value that indicates whether a type is lower in a
  /// hierarchy than the type you specify.
  public func isSubtype(of type: UTType) -> Bool {
    return type != self && conforms(to: type)
  }

  public var description: String { return identifier }
  public var debugDescription: String { return identifier }

  public static func == (lhs: UTType, rhs: UTType) -> Bool {
    return lhs.identifier.lowercased() == rhs.identifier.lowercased()
  }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(identifier.lowercased())
  }

  public init(from decoder: Decoder) throws {
    let id = try decoder.singleValueContainer().decode(String.self)
    self = UTType(id) ?? UTType(id, ["public.data"], [:])
  }

  public func encode(to encoder: Encoder) throws {
    var c = encoder.singleValueContainer()
    try c.encode(identifier)
  }

  fileprivate static func declare(_ identifier: String, _ parents: [String],
                                  ext: [String] = [], mime: [String] = []) -> UTType {
    var tags: [UTTagClass: [String]] = [:]
    if !ext.isEmpty { tags[.filenameExtension] = ext }
    if !mime.isEmpty { tags[.mimeType] = mime }
    return UTType(identifier, parents, tags)
  }
}

/// The types the system declares, by identifier.
private enum _UTTypeRegistry {
  static let all: [UTType] = [
    .declare("public.item", []),
    .declare("public.content", []),
    .declare("public.composite-content", ["public.content"]),
    .declare("public.data", ["public.item"]),
    .declare("public.directory", ["public.item"]),
    .declare("public.folder", ["public.directory"]),
    .declare("public.volume", ["public.folder"]),
    .declare("com.apple.package", ["public.directory"]),
    .declare("com.apple.bundle", ["public.directory"]),
    .declare("com.apple.application", []),
    .declare("com.apple.application-bundle",
             ["com.apple.application", "com.apple.bundle", "com.apple.package"], ext: ["app"]),
    .declare("public.symlink", ["public.item"]),
    .declare("com.apple.alias-file", ["public.data"]),
    .declare("public.url", ["public.data"]),
    .declare("public.file-url", ["public.url"]),
    .declare("public.text", ["public.data", "public.content"]),
    .declare("public.plain-text", ["public.text"], ext: ["txt", "text"], mime: ["text/plain"]),
    .declare("public.utf8-plain-text", ["public.plain-text"]),
    .declare("public.utf16-plain-text", ["public.plain-text"]),
    .declare("public.rtf", ["public.text"], ext: ["rtf"], mime: ["text/rtf"]),
    .declare("public.html", ["public.text"], ext: ["html", "htm"], mime: ["text/html"]),
    .declare("public.xml", ["public.text"], ext: ["xml"], mime: ["application/xml", "text/xml"]),
    .declare("public.source-code", ["public.plain-text"]),
    .declare("public.script", ["public.source-code"]),
    .declare("com.netscape.javascript-source", ["public.script"], ext: ["js", "mjs"],
             mime: ["text/javascript", "application/javascript"]),
    .declare("public.shell-script", ["public.script"], ext: ["sh", "command"]),
    .declare("public.swift-source", ["public.source-code"], ext: ["swift"]),
    .declare("public.json", ["public.text"], ext: ["json"], mime: ["application/json"]),
    .declare("public.comma-separated-values-text", ["public.text"], ext: ["csv"],
             mime: ["text/csv"]),
    .declare("public.yaml", ["public.text"], ext: ["yaml", "yml"], mime: ["application/x-yaml"]),
    .declare("com.apple.property-list", ["public.data"], ext: ["plist"]),
    .declare("public.image", ["public.data", "public.content"]),
    .declare("public.png", ["public.image"], ext: ["png"], mime: ["image/png"]),
    .declare("public.jpeg", ["public.image"], ext: ["jpeg", "jpg", "jpe"], mime: ["image/jpeg"]),
    .declare("com.compuserve.gif", ["public.image"], ext: ["gif"], mime: ["image/gif"]),
    .declare("public.tiff", ["public.image"], ext: ["tiff", "tif"], mime: ["image/tiff"]),
    .declare("public.heic", ["public.heif-standard"], ext: ["heic"], mime: ["image/heic"]),
    .declare("public.heif-standard", ["public.image"], ext: ["heif"], mime: ["image/heif"]),
    .declare("org.webmproject.webp", ["public.image"], ext: ["webp"], mime: ["image/webp"]),
    .declare("com.microsoft.bmp", ["public.image"], ext: ["bmp"], mime: ["image/bmp"]),
    .declare("com.microsoft.ico", ["public.image"], ext: ["ico"], mime: ["image/x-icon"]),
    .declare("public.svg-image", ["public.image", "public.xml"], ext: ["svg"],
             mime: ["image/svg+xml"]),
    .declare("public.audiovisual-content", ["public.data", "public.content"]),
    .declare("public.movie", ["public.audiovisual-content"]),
    .declare("public.video", ["public.movie"]),
    .declare("public.audio", ["public.audiovisual-content"]),
    .declare("public.mpeg-4", ["public.movie"], ext: ["mp4", "mpg4"], mime: ["video/mp4"]),
    .declare("com.apple.quicktime-movie", ["public.movie"], ext: ["mov", "qt"],
             mime: ["video/quicktime"]),
    .declare("public.mpeg", ["public.movie"], ext: ["mpeg", "mpg"], mime: ["video/mpeg"]),
    .declare("public.avi", ["public.movie"], ext: ["avi"], mime: ["video/avi", "video/x-msvideo"]),
    .declare("public.mp3", ["public.audio"], ext: ["mp3"], mime: ["audio/mpeg"]),
    .declare("public.mpeg-4-audio", ["public.audio"], ext: ["m4a"], mime: ["audio/mp4"]),
    .declare("com.microsoft.waveform-audio", ["public.audio"], ext: ["wav", "wave"],
             mime: ["audio/wav", "audio/x-wav"]),
    .declare("public.aiff-audio", ["public.audio"], ext: ["aiff", "aif"], mime: ["audio/aiff"]),
    .declare("com.adobe.pdf", ["public.data", "public.composite-content"], ext: ["pdf"],
             mime: ["application/pdf"]),
    .declare("public.archive", ["public.data"]),
    .declare("public.zip-archive", ["public.archive"], ext: ["zip"], mime: ["application/zip"]),
    .declare("org.gnu.gnu-zip-archive", ["public.archive"], ext: ["gz"],
             mime: ["application/gzip"]),
    .declare("public.tar-archive", ["public.archive"], ext: ["tar"], mime: ["application/x-tar"]),
    .declare("public.font", ["public.data", "public.content"]),
    .declare("public.truetype-ttf-font", ["public.font"], ext: ["ttf"], mime: ["font/ttf"]),
    .declare("public.opentype-font", ["public.font"], ext: ["otf"], mime: ["font/otf"]),
    .declare("public.executable", ["public.item"]),
    .declare("public.unix-executable", ["public.data", "public.executable"]),
    .declare("public.log", ["public.plain-text"], ext: ["log"]),
    .declare("public.vcard", ["public.text"], ext: ["vcf", "vcard"], mime: ["text/vcard"]),
    .declare("public.calendar-event", ["public.item"]),
    .declare("public.database", ["public.data"]),
    .declare("public.spreadsheet", ["public.content"]),
    .declare("public.presentation", ["public.composite-content"]),
  ]

  static let types: [String: UTType] = Dictionary(
    all.map { ($0.identifier.lowercased(), $0) }, uniquingKeysWith: { a, _ in a })
}

extension UTType {
  private static func system(_ identifier: String) -> UTType {
    return UTType(identifier)!
  }

  public static var item: UTType { system("public.item") }
  public static var content: UTType { system("public.content") }
  public static var compositeContent: UTType { system("public.composite-content") }
  public static var data: UTType { system("public.data") }
  public static var directory: UTType { system("public.directory") }
  public static var folder: UTType { system("public.folder") }
  public static var volume: UTType { system("public.volume") }
  public static var package: UTType { system("com.apple.package") }
  public static var bundle: UTType { system("com.apple.bundle") }
  public static var application: UTType { system("com.apple.application") }
  public static var applicationBundle: UTType { system("com.apple.application-bundle") }
  public static var symbolicLink: UTType { system("public.symlink") }
  public static var aliasFile: UTType { system("com.apple.alias-file") }
  public static var url: UTType { system("public.url") }
  public static var fileURL: UTType { system("public.file-url") }
  public static var text: UTType { system("public.text") }
  public static var plainText: UTType { system("public.plain-text") }
  public static var utf8PlainText: UTType { system("public.utf8-plain-text") }
  public static var utf16PlainText: UTType { system("public.utf16-plain-text") }
  public static var rtf: UTType { system("public.rtf") }
  public static var html: UTType { system("public.html") }
  public static var xml: UTType { system("public.xml") }
  public static var sourceCode: UTType { system("public.source-code") }
  public static var script: UTType { system("public.script") }
  public static var javaScript: UTType { system("com.netscape.javascript-source") }
  public static var shellScript: UTType { system("public.shell-script") }
  public static var swiftSource: UTType { system("public.swift-source") }
  public static var json: UTType { system("public.json") }
  public static var commaSeparatedText: UTType { system("public.comma-separated-values-text") }
  public static var yaml: UTType { system("public.yaml") }
  public static var propertyList: UTType { system("com.apple.property-list") }
  public static var image: UTType { system("public.image") }
  public static var png: UTType { system("public.png") }
  public static var jpeg: UTType { system("public.jpeg") }
  public static var gif: UTType { system("com.compuserve.gif") }
  public static var tiff: UTType { system("public.tiff") }
  public static var heic: UTType { system("public.heic") }
  public static var heif: UTType { system("public.heif-standard") }
  public static var webP: UTType { system("org.webmproject.webp") }
  public static var bmp: UTType { system("com.microsoft.bmp") }
  public static var ico: UTType { system("com.microsoft.ico") }
  public static var svg: UTType { system("public.svg-image") }
  public static var audiovisualContent: UTType { system("public.audiovisual-content") }
  public static var movie: UTType { system("public.movie") }
  public static var video: UTType { system("public.video") }
  public static var audio: UTType { system("public.audio") }
  public static var mpeg4Movie: UTType { system("public.mpeg-4") }
  public static var quickTimeMovie: UTType { system("com.apple.quicktime-movie") }
  public static var mpeg: UTType { system("public.mpeg") }
  public static var avi: UTType { system("public.avi") }
  public static var mp3: UTType { system("public.mp3") }
  public static var mpeg4Audio: UTType { system("public.mpeg-4-audio") }
  public static var wav: UTType { system("com.microsoft.waveform-audio") }
  public static var aiff: UTType { system("public.aiff-audio") }
  public static var pdf: UTType { system("com.adobe.pdf") }
  public static var archive: UTType { system("public.archive") }
  public static var zip: UTType { system("public.zip-archive") }
  public static var gzip: UTType { system("org.gnu.gnu-zip-archive") }
  public static var font: UTType { system("public.font") }
  public static var executable: UTType { system("public.executable") }
  public static var unixExecutable: UTType { system("public.unix-executable") }
  public static var log: UTType { system("public.log") }
  public static var vCard: UTType { system("public.vcard") }
  public static var calendarEvent: UTType { system("public.calendar-event") }
  public static var database: UTType { system("public.database") }
  public static var spreadsheet: UTType { system("public.spreadsheet") }
  public static var presentation: UTType { system("public.presentation") }
}
