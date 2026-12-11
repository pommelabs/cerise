// String.LocalizationValue, LocalizedStringResource and String(localized:).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/localizedstringresource and
// .../string/localizationvalue). Bodies are cerise's own: an interpolated
// value becomes a format specifier in the key (%lld for integers, %lf for
// doubles, %f for floats, %@ for anything else), and the localized format is
// looked up with Bundle.localizedString(forKey:value:table:) and filled in
// with String(format:locale:arguments:).

extension String {
  /// A string, or a format and its arguments, to look up in a strings table.
  public struct LocalizationValue: Hashable, Sendable, ExpressibleByStringInterpolation,
    CustomStringConvertible {
    /// An interpolated argument, kept as a value that can be formatted later.
    public enum _Argument: Hashable, Sendable {
      case int(Int64)
      case uint(UInt64)
      case double(Double)
      case float(Float)
      case object(String)

      var cVarArg: CVarArg {
        switch self {
        case .int(let value): return value
        case .uint(let value): return value
        case .double(let value): return value
        case .float(let value): return value
        case .object(let value): return value as NSString
        }
      }
    }

    /// The key: the literal text, or for an interpolated value, its format.
    internal var _key: String
    internal var _arguments: [_Argument]
    internal var _isFormat: Bool

    public init(_ value: String) {
      _key = value
      _arguments = []
      _isFormat = false
    }

    public init(stringLiteral value: String) {
      self.init(value)
    }

    public init(stringInterpolation: StringInterpolation) {
      _key = stringInterpolation._format
      _arguments = stringInterpolation._arguments
      _isFormat = true
    }

    public var description: String { _resolve(bundle: .main, table: nil, locale: .current, defaultValue: nil) }

    internal func _resolve(bundle: Bundle, table: String?, locale: Locale, defaultValue: LocalizationValue?) -> String {
      let fallback = (defaultValue ?? self)._formatted(_key: (defaultValue ?? self)._key, locale: locale)
      let format = bundle.localizedString(forKey: _key, value: fallback == _key ? nil : fallback, table: table)
      return _formatted(_key: format, locale: locale)
    }

    internal func _formatted(_key format: String, locale: Locale) -> String {
      guard _isFormat, !_arguments.isEmpty else { return format }
      return String(format: format, locale: locale, arguments: _arguments.map(\.cVarArg))
    }

    /// Builds the key and arguments of an interpolated localization value.
    public struct StringInterpolation: StringInterpolationProtocol, Sendable {
      internal var _format = ""
      internal var _arguments: [_Argument] = []

      public init(literalCapacity: Int, interpolationCount: Int) {
        _format.reserveCapacity(literalCapacity + 3 * interpolationCount)
      }

      public mutating func appendLiteral(_ literal: String) {
        _format += literal.replacingOccurrences(of: "%", with: "%%")
      }

      public mutating func appendInterpolation(_ value: Int) {
        _format += "%lld"; _arguments.append(.int(Int64(value)))
      }
      public mutating func appendInterpolation(_ value: Int32) {
        _format += "%lld"; _arguments.append(.int(Int64(value)))
      }
      public mutating func appendInterpolation(_ value: Int64) {
        _format += "%lld"; _arguments.append(.int(value))
      }
      public mutating func appendInterpolation(_ value: UInt) {
        _format += "%llu"; _arguments.append(.uint(UInt64(value)))
      }
      public mutating func appendInterpolation(_ value: UInt64) {
        _format += "%llu"; _arguments.append(.uint(value))
      }
      public mutating func appendInterpolation(_ value: Double) {
        _format += "%lf"; _arguments.append(.double(value))
      }
      public mutating func appendInterpolation(_ value: Float) {
        _format += "%f"; _arguments.append(.float(value))
      }
      public mutating func appendInterpolation(_ value: String) {
        _format += "%@"; _arguments.append(.object(value))
      }
      public mutating func appendInterpolation<T>(_ value: T) {
        _format += "%@"; _arguments.append(.object(String(describing: value)))
      }

      /// A format specifier for a value that is filled in later, such as
      /// the count in App Intents' `numericFormat`.
      @available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
      public mutating func appendInterpolation(placeholder: Placeholder) {
        switch placeholder {
        case .int: _format += "%lld"
        case .uint: _format += "%llu"
        case .float: _format += "%f"
        case .double: _format += "%lf"
        case .object: _format += "%@"
        }
      }
    }

    /// The type of a value a format specifier stands for.
    @available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
    public enum Placeholder: Hashable, Sendable {
      case int
      case uint
      case float
      case double
      case object
    }
  }

  /// Looks up a localized string by a key that is also its default value.
  public init(localized keyAndValue: String.LocalizationValue, table: String? = nil,
              bundle: Bundle? = nil, locale: Locale = .current, comment: StaticString? = nil) {
    self = keyAndValue._resolve(bundle: bundle ?? .main, table: table, locale: locale, defaultValue: nil)
  }

  /// Looks up a localized string by key, with a default value.
  public init(localized key: StaticString, defaultValue: String.LocalizationValue, table: String? = nil,
              bundle: Bundle? = nil, locale: Locale = .current, comment: StaticString? = nil) {
    // The key is literal text: build it as a String first, as `"\(key)"`
    // in a LocalizationValue context would make it a format argument.
    let literal: String = "\(key)"
    self = String.LocalizationValue(literal)
      ._resolve(bundle: bundle ?? .main, table: table, locale: locale, defaultValue: defaultValue)
  }

  /// Resolves a localized string resource.
  public init(localized resource: LocalizedStringResource) {
    self = resource._resolved
  }
}

/// A reference to a localizable string, resolved when it's shown.
public struct LocalizedStringResource: Hashable, @unchecked Sendable, ExpressibleByStringInterpolation,
  CustomStringConvertible {
  /// Where to find the strings table.
  public enum BundleDescription: Hashable, @unchecked Sendable {
    case main
    case forClass(AnyClass)
    case atURL(URL)

    var bundle: Bundle {
      switch self {
      case .main: return .main
      case .forClass(let cls): return Bundle(for: cls)
      case .atURL(let url): return Bundle(url: url) ?? .main
      }
    }

    public static func == (lhs: Self, rhs: Self) -> Bool {
      switch (lhs, rhs) {
      case (.main, .main): return true
      case (.forClass(let a), .forClass(let b)): return ObjectIdentifier(a) == ObjectIdentifier(b)
      case (.atURL(let a), .atURL(let b)): return a == b
      default: return false
      }
    }

    public func hash(into hasher: inout Hasher) {
      switch self {
      case .main: hasher.combine(0)
      case .forClass(let cls): hasher.combine(ObjectIdentifier(cls))
      case .atURL(let url): hasher.combine(url)
      }
    }
  }

  public typealias StringInterpolation = String.LocalizationValue.StringInterpolation

  /// The key to look up.
  public var key: String
  /// The value to show when the key isn't found.
  public var defaultValue: String.LocalizationValue
  /// The strings table to look in; nil means Localizable.
  public var table: String?
  /// The locale to format arguments with.
  public var locale: Locale
  /// The bundle that holds the table.
  public var bundle: BundleDescription
  internal var _value: String.LocalizationValue

  public init(_ keyAndValue: String.LocalizationValue, table: String? = nil, locale: Locale = .current,
              bundle: BundleDescription = .main, comment: StaticString? = nil) {
    key = keyAndValue._key
    defaultValue = keyAndValue
    self.table = table
    self.locale = locale
    self.bundle = bundle
    _value = keyAndValue
  }

  public init(_ key: StaticString, defaultValue: String.LocalizationValue, table: String? = nil,
              locale: Locale = .current, bundle: BundleDescription = .main, comment: StaticString? = nil) {
    self.key = "\(key)"
    self.defaultValue = defaultValue
    self.table = table
    self.locale = locale
    self.bundle = bundle
    _value = String.LocalizationValue("\(key)")
  }

  public init(stringLiteral value: String) {
    self.init(String.LocalizationValue(value))
  }

  public init(stringInterpolation: StringInterpolation) {
    self.init(String.LocalizationValue(stringInterpolation: stringInterpolation))
  }

  internal var _resolved: String {
    _value._resolve(bundle: bundle.bundle, table: table, locale: locale, defaultValue: defaultValue)
  }

  public var description: String { _resolved }

  public static func == (lhs: Self, rhs: Self) -> Bool {
    lhs.key == rhs.key && lhs.defaultValue == rhs.defaultValue && lhs.table == rhs.table
      && lhs.bundle == rhs.bundle && lhs._value == rhs._value
  }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(key)
    hasher.combine(table)
    hasher.combine(_value)
  }
}

/// A type that can describe itself with a localized string resource.
public protocol CustomLocalizedStringResourceConvertible {
  var localizedStringResource: LocalizedStringResource { get }
}
