// A locale's language, region and script as values (iOS 16).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/locale/language,
// .../locale/region, .../locale/languagecode, .../locale/script).

extension Locale {
  /// A language code, such as `en` or `zh`.
  @available(iOS 16, *)
  public struct LanguageCode: Hashable, Codable, Sendable, ExpressibleByStringLiteral,
    CustomDebugStringConvertible
  {
    public let identifier: String
    public init(_ identifier: String) { self.identifier = identifier }
    public init(stringLiteral value: String) { self.init(value) }
    /// Whether this is a two- or three-letter ISO 639 code.
    public var isISOLanguage: Bool {
      (2...3).contains(identifier.count) && identifier.allSatisfy { $0.isASCII && $0.isLetter }
    }
    public var debugDescription: String { identifier }
    public static var unavailable: LanguageCode { LanguageCode("und") }
  }

  /// A region code, such as `US` or `419`.
  @available(iOS 16, *)
  public struct Region: Hashable, Codable, Sendable, ExpressibleByStringLiteral,
    CustomDebugStringConvertible
  {
    public let identifier: String
    public init(_ identifier: String) { self.identifier = identifier }
    public init(stringLiteral value: String) { self.init(value) }
    /// Whether this is an ISO 3166 two-letter or UN M.49 three-digit code.
    public var isISORegion: Bool {
      (identifier.count == 2 && identifier.allSatisfy { $0.isASCII && $0.isLetter })
        || (identifier.count == 3 && identifier.allSatisfy { $0.isASCII && $0.isNumber })
    }
    public var debugDescription: String { identifier }
    public static var unknown: Region { Region("ZZ") }
  }

  /// A script code, such as `Latn` or `Hans`.
  @available(iOS 16, *)
  public struct Script: Hashable, Codable, Sendable, ExpressibleByStringLiteral,
    CustomDebugStringConvertible
  {
    public let identifier: String
    public init(_ identifier: String) { self.identifier = identifier }
    public init(stringLiteral value: String) { self.init(value) }
    public var isISOScript: Bool {
      identifier.count == 4 && identifier.allSatisfy { $0.isASCII && $0.isLetter }
    }
    public var debugDescription: String { identifier }
    public static var unknown: Script { Script("Zzzz") }
  }

  /// A language with its script and region, such as `zh-Hans-CN`.
  @available(iOS 16, *)
  public struct Language: Hashable, Codable, Sendable {
    public let languageCode: LanguageCode?
    public let script: Script?
    public let region: Region?

    public init(languageCode: LanguageCode? = nil, script: Script? = nil, region: Region? = nil) {
      self.languageCode = languageCode
      self.script = script
      self.region = region
    }

    /// Parses an ICU or BCP 47 identifier such as `en_US` or `zh-Hans-CN`.
    public init(identifier: String) {
      let base = identifier.split(separator: "@", maxSplits: 1).first.map(String.init) ?? ""
      var parts = base.split(whereSeparator: { $0 == "_" || $0 == "-" }).map(String.init)
      let language = parts.isEmpty ? nil : LanguageCode(parts.removeFirst().lowercased())
      var script: Script? = nil
      if let first = parts.first, first.count == 4, first.allSatisfy({ $0.isLetter }) {
        script = Script(first.prefix(1).uppercased() + first.dropFirst().lowercased())
        parts.removeFirst()
      }
      var region: Region? = nil
      if let first = parts.first, first.count == 2 || first.count == 3 {
        region = Region(first.uppercased())
      }
      self.init(languageCode: language, script: script, region: region)
    }

    public init(components: Components) {
      self.init(languageCode: components.languageCode, script: components.script,
                region: components.region)
    }

    /// The language's parts, for building a `Language`.
    public struct Components: Hashable, Codable, Sendable {
      public var languageCode: LanguageCode?
      public var script: Script?
      public var region: Region?
      public init(languageCode: LanguageCode? = nil, script: Script? = nil,
                  region: Region? = nil) {
        self.languageCode = languageCode
        self.script = script
        self.region = region
      }
      public init(identifier: String) {
        let l = Language(identifier: identifier)
        self.init(languageCode: l.languageCode, script: l.script, region: l.region)
      }
    }

    public var components: Components {
      Components(languageCode: languageCode, script: script, region: region)
    }

    /// The identifier with only the parts that are present, in BCP 47 form.
    public var minimalIdentifier: String {
      [languageCode?.identifier, script?.identifier, region?.identifier]
        .compactMap { $0 }.joined(separator: "-")
    }

    /// Without likely-subtag data, the same as `minimalIdentifier`.
    public var maximalIdentifier: String { minimalIdentifier }

    /// The language without its region, or `nil` when there is nothing to
    /// drop.
    public var parent: Language? {
      region == nil ? nil : Language(languageCode: languageCode, script: script)
    }

    public func hasCommonParent(with language: Language) -> Bool {
      languageCode == language.languageCode
    }

    public func isEquivalent(to language: Language) -> Bool {
      self == language
    }
  }

  /// The locale's language, script and region.
  @available(iOS 16, *)
  public var language: Language {
    Language(languageCode: languageCode.map { LanguageCode($0) },
             script: scriptCode.map { Script($0) },
             region: regionCode.map { Region($0) })
  }

  /// The locale's region, or `nil` when it has none.
  @available(iOS 16, *)
  public var region: Region? { regionCode.map { Region($0) } }

  /// The locale's script, or `nil` when it has none.
  @available(iOS 16, *)
  public var script: Script? { scriptCode.map { Script($0) } }
}
