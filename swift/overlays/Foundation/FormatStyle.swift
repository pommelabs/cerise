// Format styles (iOS 15): values that turn a value into text, and parse
// strategies that turn text back. cerise has the protocols and the ISO 8601
// date style so far.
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
  public func formatted<F: FormatStyle>(_ format: F) -> F.FormatOutput where F.FormatInput == Date {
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
