// What the files in this folder, which come from swift-foundation, need from
// the rest of the overlay that the swift-5.2.5 overlay's types don't have.
//
// `Calendar.ComponentSet`, `Date.now` and `TimeZone.gmt` are
// swift-foundation's (Sources/FoundationEssentials/Calendar/Calendar.swift,
// Date.swift and TimeZone/TimeZone.swift at swift-6.4.3-RELEASE, Apache
// License 2.0 with Runtime Library Exception), cut down to what these files
// use. The rest is cerise's, and forwards to the 5.2.5 overlay's API:
// `_dateComponents(_:from:)` to `dateComponents(_:from:)`, DateComponents'
// unchecked initializer to the checked one, and `fixedOffsetFromGMT` is nil,
// so callers ask the zone for its offset at a date.
//
// This goes away when the overlay takes Calendar, DateComponents and Date
// from swift-foundation too.

extension Calendar {
    /// A set of calendar components, as bits.
    package struct ComponentSet: OptionSet {
        package let rawValue: UInt
        package init(rawValue: UInt) { self.rawValue = rawValue }

        package static let era = ComponentSet(rawValue: 1 << 0)
        package static let year = ComponentSet(rawValue: 1 << 1)
        package static let month = ComponentSet(rawValue: 1 << 2)
        package static let day = ComponentSet(rawValue: 1 << 3)
        package static let hour = ComponentSet(rawValue: 1 << 4)
        package static let minute = ComponentSet(rawValue: 1 << 5)
        package static let second = ComponentSet(rawValue: 1 << 6)
        package static let weekday = ComponentSet(rawValue: 1 << 7)
        package static let weekdayOrdinal = ComponentSet(rawValue: 1 << 8)
        package static let quarter = ComponentSet(rawValue: 1 << 9)
        package static let weekOfMonth = ComponentSet(rawValue: 1 << 10)
        package static let weekOfYear = ComponentSet(rawValue: 1 << 11)
        package static let yearForWeekOfYear = ComponentSet(rawValue: 1 << 12)
        package static let nanosecond = ComponentSet(rawValue: 1 << 13)
        package static let calendar = ComponentSet(rawValue: 1 << 14)
        package static let timeZone = ComponentSet(rawValue: 1 << 15)
        package static let dayOfYear = ComponentSet(rawValue: 1 << 18)

        package var set: Set<Component> {
            var result: Set<Component> = Set()
            if contains(.era) { result.insert(.era) }
            if contains(.year) { result.insert(.year) }
            if contains(.month) { result.insert(.month) }
            if contains(.day) { result.insert(.day) }
            if contains(.hour) { result.insert(.hour) }
            if contains(.minute) { result.insert(.minute) }
            if contains(.second) { result.insert(.second) }
            if contains(.weekday) { result.insert(.weekday) }
            if contains(.weekdayOrdinal) { result.insert(.weekdayOrdinal) }
            if contains(.quarter) { result.insert(.quarter) }
            if contains(.weekOfMonth) { result.insert(.weekOfMonth) }
            if contains(.weekOfYear) { result.insert(.weekOfYear) }
            if contains(.yearForWeekOfYear) { result.insert(.yearForWeekOfYear) }
            if contains(.nanosecond) { result.insert(.nanosecond) }
            if contains(.calendar) { result.insert(.calendar) }
            if contains(.timeZone) { result.insert(.timeZone) }
            if contains(.dayOfYear) { result.insert(.dayOfYear) }
            return result
        }
    }

    // cerise: swift-foundation's calendars take a ComponentSet directly.
    internal func _dateComponents(_ components: ComponentSet, from date: Date) -> DateComponents {
        dateComponents(components.set, from: date)
    }
}

@available(macOS 12, iOS 15, tvOS 15, watchOS 8, *)
extension Date {
    /// The current date and time.
    ///
    /// This property is equivalent to calling ``Date/init()``.
    public static var now: Date { Date() }
}

@available(macOS 13, iOS 16, tvOS 16, watchOS 9, *)
extension TimeZone {
    /// The time zone for Greenwich Mean Time.
    public static var gmt: TimeZone { TimeZone(secondsFromGMT: 0)! }

    // cerise: swift-foundation's zones know whether their offset is fixed.
    internal var fixedOffsetFromGMT: Int? { nil }
}

extension DateComponents {
    // cerise: swift-foundation's initializer that skips the Int.max checks.
    internal init(calendar: Calendar? = nil,
                  timeZone: TimeZone? = nil,
                  rawEra: Int? = nil,
                  rawYear: Int? = nil,
                  rawMonth: Int? = nil,
                  rawDay: Int? = nil,
                  rawHour: Int? = nil,
                  rawMinute: Int? = nil,
                  rawSecond: Int? = nil,
                  rawNanosecond: Int? = nil,
                  rawWeekday: Int? = nil,
                  rawWeekdayOrdinal: Int? = nil,
                  rawQuarter: Int? = nil,
                  rawWeekOfMonth: Int? = nil,
                  rawWeekOfYear: Int? = nil,
                  rawYearForWeekOfYear: Int? = nil,
                  rawDayOfYear: Int? = nil) {
        self.init(calendar: calendar, timeZone: timeZone, era: rawEra, year: rawYear,
                  month: rawMonth, day: rawDay, hour: rawHour, minute: rawMinute,
                  second: rawSecond, nanosecond: rawNanosecond, weekday: rawWeekday,
                  weekdayOrdinal: rawWeekdayOrdinal, quarter: rawQuarter,
                  weekOfMonth: rawWeekOfMonth, weekOfYear: rawWeekOfYear,
                  yearForWeekOfYear: rawYearForWeekOfYear)
        if let rawDayOfYear { self.dayOfYear = rawDayOfYear }
    }
}
