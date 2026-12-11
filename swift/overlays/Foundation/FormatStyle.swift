// Format styles (iOS 15): values that turn a value into text, and parse
// strategies that turn text back. cerise has the protocols, the ISO 8601
// date style, number styles (built on NumberFormatter) and date and time
// styles (built on DateFormatter).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/formatstyle).

/// Turns a value into a formatted representation.
@available(iOS 15.0, *)
public protocol FormatStyle<FormatInput, FormatOutput>: Decodable, Encodable, Hashable {
  associatedtype FormatInput
  associatedtype FormatOutput
  func format(_ value: FormatInput) -> FormatOutput
  /// The style adapted to a locale.
  func locale(_ locale: Locale) -> Self
}

@available(iOS 15.0, *)
extension FormatStyle {
  public func locale(_ locale: Locale) -> Self { self }
}

/// Parses a formatted representation back into a value.
@available(iOS 15.0, *)
public protocol ParseStrategy<ParseInput, ParseOutput>: Decodable, Encodable, Hashable {
  associatedtype ParseInput
  associatedtype ParseOutput
  func parse(_ value: ParseInput) throws -> ParseOutput
}

/// A format style that can also parse what it formats.
@available(iOS 15.0, *)
public protocol ParseableFormatStyle: FormatStyle {
  associatedtype Strategy: ParseStrategy
    where Strategy.ParseInput == FormatOutput, Strategy.ParseOutput == FormatInput
  var parseStrategy: Strategy { get }
}

@available(iOS 15.0, *)
extension Date {
  /// The date formatted by `format`.
  public func formatted<F: Foundation.FormatStyle>(_ format: F) -> F.FormatOutput where F.FormatInput == Date {
    format.format(self)
  }

  /// Parses a date from `value`.
  public init<T: ParseStrategy>(_ value: T.ParseInput, strategy: T) throws where T.ParseOutput == Date {
    self = try strategy.parse(value)
  }

  /// Dates as ISO 8601 text, such as 2024-05-01T12:30:00Z.
  public struct ISO8601FormatStyle: ParseableFormatStyle, ParseStrategy, Sendable {
    public typealias FormatInput = Date
    public typealias FormatOutput = String
    public typealias ParseInput = String
    public typealias ParseOutput = Date

    /// Whether times have fractional seconds (.123).
    public var includingFractionalSeconds: Bool
    public var timeZone: TimeZone
    /// The separator between the date and the time.
    public enum TimeSeparator: String, Codable, Hashable, Sendable { case colon = ":", omitted = "" }
    public enum DateSeparator: String, Codable, Hashable, Sendable { case dash = "-", omitted = "" }
    public enum DateTimeSeparator: String, Codable, Hashable, Sendable { case standard = "'T'", space = "' '" }
    public var dateSeparator: DateSeparator
    public var dateTimeSeparator: DateTimeSeparator
    public var timeSeparator: TimeSeparator

    public init(dateSeparator: DateSeparator = .dash, dateTimeSeparator: DateTimeSeparator = .standard,
                timeSeparator: TimeSeparator = .colon, timeZoneSeparator: TimeSeparator = .omitted,
                includingFractionalSeconds: Bool = false, timeZone: TimeZone = TimeZone(secondsFromGMT: 0)!) {
      self.dateSeparator = dateSeparator
      self.dateTimeSeparator = dateTimeSeparator
      self.timeSeparator = timeSeparator
      self.includingFractionalSeconds = includingFractionalSeconds
      self.timeZone = timeZone
    }

    private var _formatter: ISO8601DateFormatter {
      let f = ISO8601DateFormatter()
      var options: ISO8601DateFormatter.Options = [.withInternetDateTime]
      if includingFractionalSeconds { options.insert(.withFractionalSeconds) }
      if dateSeparator == .dash { options.insert(.withDashSeparatorInDate) } else { options.remove(.withDashSeparatorInDate) }
      if timeSeparator == .colon { options.insert(.withColonSeparatorInTime) } else { options.remove(.withColonSeparatorInTime) }
      if dateTimeSeparator == .space { options.insert(.withSpaceBetweenDateAndTime) }
      f.formatOptions = options
      f.timeZone = timeZone
      return f
    }

    public func format(_ value: Date) -> String { _formatter.string(from: value) }

    public func parse(_ value: String) throws -> Date {
      guard let date = _formatter.date(from: value) else {
        throw CocoaError(.formatting, userInfo: [NSDebugDescriptionErrorKey: "Can't parse \(value) as an ISO 8601 date"])
      }
      return date
    }

    public var parseStrategy: ISO8601FormatStyle { self }

    /// The style with fractional seconds.
    public func time(includingFractionalSeconds: Bool) -> ISO8601FormatStyle {
      var s = self
      s.includingFractionalSeconds = includingFractionalSeconds
      return s
    }
  }
}

@available(iOS 15.0, *)
extension FormatStyle where Self == Date.ISO8601FormatStyle {
  /// Dates as ISO 8601 text.
  public static var iso8601: Date.ISO8601FormatStyle { Date.ISO8601FormatStyle() }
}

@available(iOS 15.0, *)
extension ParseStrategy where Self == Date.ISO8601FormatStyle {
  /// Parses ISO 8601 text.
  public static var iso8601: Date.ISO8601FormatStyle { Date.ISO8601FormatStyle() }
}

// MARK: - Numbers

/// How number format styles are configured: precision and notation.
@available(iOS 15.0, *)
public enum NumberFormatStyleConfiguration {
  /// How many digits a formatted number shows.
  public struct Precision: Codable, Hashable, Sendable {
    var minFraction: Int?
    var maxFraction: Int?
    var minSignificant: Int?
    var maxSignificant: Int?

    public static func fractionLength(_ length: Int) -> Precision {
      Precision(minFraction: length, maxFraction: length)
    }
    public static func fractionLength<R: RangeExpression>(_ limits: R) -> Precision where R.Bound == Int {
      let r = limits.relative(to: 0..<Int.max)
      return Precision(minFraction: r.lowerBound, maxFraction: r.upperBound - 1)
    }
    public static func significantDigits(_ digits: Int) -> Precision {
      Precision(minSignificant: digits, maxSignificant: digits)
    }
    public static func significantDigits<R: RangeExpression>(_ limits: R) -> Precision where R.Bound == Int {
      let r = limits.relative(to: 1..<Int.max)
      return Precision(minSignificant: r.lowerBound, maxSignificant: r.upperBound - 1)
    }
  }

  /// Standard, compact (1.2K) or scientific notation.
  public struct Notation: Codable, Hashable, Sendable {
    var kind: Int
    public static var automatic: Notation { Notation(kind: 0) }
    public static var compactName: Notation { Notation(kind: 1) }
    public static var scientific: Notation { Notation(kind: 2) }
  }

  /// Whether digits are grouped (1,000).
  public struct Grouping: Codable, Hashable, Sendable {
    var on: Bool
    public static var automatic: Grouping { Grouping(on: true) }
    public static var never: Grouping { Grouping(on: false) }
  }
}

@available(iOS 15.0, *)
struct _NumberStyleSettings: Codable, Hashable, Sendable {
  var localeIdentifier: String?
  var precision: NumberFormatStyleConfiguration.Precision?
  var notation = NumberFormatStyleConfiguration.Notation.automatic
  var grouping = NumberFormatStyleConfiguration.Grouping.automatic

  func format(_ value: Double) -> String {
    var value = value
    var suffix = ""
    if notation.kind == 1 {
      // Compact names: the largest of thousand, million, billion and
      // trillion that the value reaches, with one fraction digit at most.
      for (limit, name) in [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")] where abs(value) >= limit {
        value /= limit
        suffix = name
        break
      }
    }
    let formatter = NumberFormatter()
    formatter.locale = localeIdentifier.map { Locale(identifier: $0) } ?? Locale.autoupdatingCurrent
    formatter.numberStyle = notation.kind == 2 ? .scientific : .decimal
    formatter.usesGroupingSeparator = grouping.on
    if let p = precision {
      if let n = p.minFraction { formatter.minimumFractionDigits = n }
      if let n = p.maxFraction { formatter.maximumFractionDigits = n }
      if let n = p.maxSignificant, n > 0 {
        // Significant digits, as fraction digits for the value's magnitude.
        var whole = 1
        var magnitude = abs(value)
        while magnitude >= 10 {
          magnitude /= 10
          whole += 1
        }
        formatter.maximumFractionDigits = max(0, n - whole)
        if let m = p.minSignificant { formatter.minimumFractionDigits = max(0, m - whole) }
      }
    } else if !suffix.isEmpty {
      formatter.maximumFractionDigits = abs(value) < 10 ? 1 : 0
    } else {
      formatter.maximumFractionDigits = 6
    }
    return (formatter.string(from: NSNumber(value: value)) ?? String(value)) + suffix
  }
}

/// Formats integers as text.
@available(iOS 15.0, *)
public struct IntegerFormatStyle<Value: BinaryInteger>: FormatStyle, Sendable {
  public typealias FormatInput = Value
  public typealias FormatOutput = String
  var settings = _NumberStyleSettings()

  public init(locale: Locale = .autoupdatingCurrent) {
    settings.localeIdentifier = locale.identifier
  }
  public func format(_ value: Value) -> String { settings.format(Double(value)) }
  public func locale(_ locale: Locale) -> Self {
    var s = self
    s.settings.localeIdentifier = locale.identifier
    return s
  }
  public func precision(_ p: NumberFormatStyleConfiguration.Precision) -> Self {
    var s = self
    s.settings.precision = p
    return s
  }
  public func notation(_ n: NumberFormatStyleConfiguration.Notation) -> Self {
    var s = self
    s.settings.notation = n
    return s
  }
  public func grouping(_ g: NumberFormatStyleConfiguration.Grouping) -> Self {
    var s = self
    s.settings.grouping = g
    return s
  }
}

/// Formats floating-point numbers as text.
@available(iOS 15.0, *)
public struct FloatingPointFormatStyle<Value: BinaryFloatingPoint>: FormatStyle, Sendable {
  public typealias FormatInput = Value
  public typealias FormatOutput = String
  var settings = _NumberStyleSettings()

  public init(locale: Locale = .autoupdatingCurrent) {
    settings.localeIdentifier = locale.identifier
  }
  public func format(_ value: Value) -> String { settings.format(Double(value)) }
  public func locale(_ locale: Locale) -> Self {
    var s = self
    s.settings.localeIdentifier = locale.identifier
    return s
  }
  public func precision(_ p: NumberFormatStyleConfiguration.Precision) -> Self {
    var s = self
    s.settings.precision = p
    return s
  }
  public func notation(_ n: NumberFormatStyleConfiguration.Notation) -> Self {
    var s = self
    s.settings.notation = n
    return s
  }
  public func grouping(_ g: NumberFormatStyleConfiguration.Grouping) -> Self {
    var s = self
    s.settings.grouping = g
    return s
  }
}

@available(iOS 15.0, *)
extension FormatStyle where Self == IntegerFormatStyle<Int> {
  public static var number: IntegerFormatStyle<Int> { IntegerFormatStyle() }
}

@available(iOS 15.0, *)
extension FormatStyle where Self == FloatingPointFormatStyle<Double> {
  public static var number: FloatingPointFormatStyle<Double> { FloatingPointFormatStyle() }
}

@available(iOS 15.0, *)
extension BinaryInteger {
  /// The integer as text in the current locale.
  public func formatted() -> String { IntegerFormatStyle<Self>().format(self) }
  /// The integer formatted by `format`.
  public func formatted<S: FormatStyle>(_ format: S) -> S.FormatOutput where S.FormatInput == Self {
    format.format(self)
  }
}

@available(iOS 15.0, *)
extension BinaryFloatingPoint {
  /// The number as text in the current locale.
  public func formatted() -> String { FloatingPointFormatStyle<Self>().format(self) }
  /// The number formatted by `format`.
  public func formatted<S: FormatStyle>(_ format: S) -> S.FormatOutput where S.FormatInput == Self {
    format.format(self)
  }
}

// MARK: - Dates

@available(iOS 15.0, *)
extension Date {
  /// Formats dates with date and time styles, as DateFormatter does.
  public struct FormatStyle: Foundation.FormatStyle, Sendable {
    public typealias FormatInput = Date
    public typealias FormatOutput = String

    /// How much of the date to show.
    public struct DateStyle: Codable, Hashable, Sendable {
      var raw: UInt
      public static let omitted = DateStyle(raw: 0)
      public static let numeric = DateStyle(raw: 1)
      public static let abbreviated = DateStyle(raw: 2)
      public static let long = DateStyle(raw: 3)
      public static let complete = DateStyle(raw: 4)
    }

    /// How much of the time to show.
    public struct TimeStyle: Codable, Hashable, Sendable {
      var raw: UInt
      public static let omitted = TimeStyle(raw: 0)
      public static let shortened = TimeStyle(raw: 1)
      public static let standard = TimeStyle(raw: 2)
      public static let complete = TimeStyle(raw: 4)
    }

    var date: DateStyle?
    var time: TimeStyle?
    var localeIdentifier: String?
    var timeZoneIdentifier: String?
    /// The fields asked for with year(), month() and the rest, as a
    /// date format template (a skeleton): field letter to pattern.
    var fields: [String: String] = [:]

    public init(
      date: DateStyle? = nil, time: TimeStyle? = nil, locale: Locale = .autoupdatingCurrent,
      timeZone: TimeZone = .autoupdatingCurrent
    ) {
      self.date = date
      self.time = time
      self.localeIdentifier = locale.identifier
      self.timeZoneIdentifier = timeZone.identifier
    }

    public func format(_ value: Date) -> String {
      let formatter = DateFormatter()
      if let id = localeIdentifier { formatter.locale = Locale(identifier: id) }
      if let id = timeZoneIdentifier, let zone = TimeZone(identifier: id) { formatter.timeZone = zone }
      if !fields.isEmpty {
        let order = ["G", "y", "M", "E", "d", "j", "m", "s"]
        formatter.setLocalizedDateFormatFromTemplate(order.compactMap { fields[$0] }.joined())
        return formatter.string(from: value)
      }
      let d = date ?? (time == nil ? .numeric : .omitted)
      let t = time ?? (date == nil ? .shortened : .omitted)
      formatter.dateStyle = DateFormatter.Style(rawValue: d.raw) ?? .none
      formatter.timeStyle = DateFormatter.Style(rawValue: t.raw) ?? .none
      return formatter.string(from: value)
    }

    public func locale(_ locale: Locale) -> Self {
      var s = self
      s.localeIdentifier = locale.identifier
      return s
    }

    private func adding(_ field: String, _ pattern: String) -> Self {
      var s = self
      s.fields[field] = pattern
      return s
    }

    /// Adds the era.
    public func era(_ format: Symbol.Era = .abbreviated) -> Self { adding("G", format.pattern) }
    /// Adds the year.
    public func year(_ format: Symbol.Year = .defaultDigits) -> Self { adding("y", format.pattern) }
    /// Adds the month.
    public func month(_ format: Symbol.Month = .abbreviated) -> Self { adding("M", format.pattern) }
    /// Adds the day of the month.
    public func day(_ format: Symbol.Day = .defaultDigits) -> Self { adding("d", format.pattern) }
    /// Adds the day of the week.
    public func weekday(_ format: Symbol.Weekday = .abbreviated) -> Self { adding("E", format.pattern) }
    /// Adds the hour.
    public func hour(_ format: Symbol.Hour = .defaultDigits(amPM: .abbreviated)) -> Self {
      adding("j", format.pattern)
    }
    /// Adds the minute.
    public func minute(_ format: Symbol.Minute = .defaultDigits) -> Self { adding("m", format.pattern) }
    /// Adds the second.
    public func second(_ format: Symbol.Second = .defaultDigits) -> Self { adding("s", format.pattern) }

    /// The ways each field of a date can be shown.
    public struct Symbol: Hashable, Sendable {
      public struct Era: Hashable, Sendable {
        let pattern: String
        public static let abbreviated = Era(pattern: "G")
        public static let wide = Era(pattern: "GGGG")
        public static let narrow = Era(pattern: "GGGGG")
      }
      public struct Year: Hashable, Sendable {
        let pattern: String
        public static let defaultDigits = Year(pattern: "y")
        public static let twoDigits = Year(pattern: "yy")
        public static func padded(_ length: Int) -> Year {
          Year(pattern: String(repeating: "y", count: max(1, min(length, 10))))
        }
      }
      public struct Month: Hashable, Sendable {
        let pattern: String
        public static let defaultDigits = Month(pattern: "M")
        public static let twoDigits = Month(pattern: "MM")
        public static let abbreviated = Month(pattern: "MMM")
        public static let wide = Month(pattern: "MMMM")
        public static let narrow = Month(pattern: "MMMMM")
      }
      public struct Day: Hashable, Sendable {
        let pattern: String
        public static let defaultDigits = Day(pattern: "d")
        public static let twoDigits = Day(pattern: "dd")
      }
      public struct Weekday: Hashable, Sendable {
        let pattern: String
        public static let abbreviated = Weekday(pattern: "E")
        public static let wide = Weekday(pattern: "EEEE")
        public static let narrow = Weekday(pattern: "EEEEE")
        public static let short = Weekday(pattern: "EEEEEE")
      }
      public struct Hour: Hashable, Sendable {
        let pattern: String
        /// Whether and how an hour on a 12-hour clock shows AM or PM.
        public struct AMPMStyle: Hashable, Sendable {
          let omitted: Bool
          public static let omitted = AMPMStyle(omitted: true)
          public static let narrow = AMPMStyle(omitted: false)
          public static let abbreviated = AMPMStyle(omitted: false)
          public static let wide = AMPMStyle(omitted: false)
        }
        public static func defaultDigits(amPM: AMPMStyle) -> Hour {
          Hour(pattern: amPM.omitted ? "J" : "j")
        }
        public static func twoDigits(amPM: AMPMStyle) -> Hour {
          Hour(pattern: amPM.omitted ? "JJ" : "jj")
        }
      }
      public struct Minute: Hashable, Sendable {
        let pattern: String
        public static let defaultDigits = Minute(pattern: "m")
        public static let twoDigits = Minute(pattern: "mm")
      }
      public struct Second: Hashable, Sendable {
        let pattern: String
        public static let defaultDigits = Second(pattern: "s")
        public static let twoDigits = Second(pattern: "ss")
      }
    }
  }

  /// The date as text with the given date and time styles.
  public func formatted(date: FormatStyle.DateStyle, time: FormatStyle.TimeStyle) -> String {
    FormatStyle(date: date, time: time).format(self)
  }

  /// The date and time as text, numeric date and shortened time.
  public func formatted() -> String {
    FormatStyle(date: .numeric, time: .shortened).format(self)
  }
}

@available(iOS 15.0, *)
extension Foundation.FormatStyle where Self == Date.FormatStyle {
  public static var dateTime: Date.FormatStyle { Date.FormatStyle() }
}
