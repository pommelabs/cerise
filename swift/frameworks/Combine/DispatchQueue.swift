// DispatchQueue as a Combine scheduler.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/dispatch/dispatchqueue/schedulertimetype).
// As on iOS, Combine declares the conformance.

import Dispatch

extension DispatchQueue: Scheduler {
  /// A dispatch time, as a scheduler's time.
  public struct SchedulerTimeType: Strideable, Codable, Hashable {
    public var dispatchTime: DispatchTime

    public init(_ time: DispatchTime) { dispatchTime = time }

    public func distance(to other: SchedulerTimeType) -> Stride {
      Stride(.nanoseconds(Int(bitPattern: UInt(other.dispatchTime.uptimeNanoseconds))
        - Int(bitPattern: UInt(dispatchTime.uptimeNanoseconds))))
    }

    public func advanced(by n: Stride) -> SchedulerTimeType {
      SchedulerTimeType(dispatchTime + .nanoseconds(n.magnitude))
    }

    public init(from decoder: Decoder) throws {
      let c = try decoder.singleValueContainer()
      dispatchTime = DispatchTime(uptimeNanoseconds: try c.decode(UInt64.self))
    }

    public func encode(to encoder: Encoder) throws {
      var c = encoder.singleValueContainer()
      try c.encode(dispatchTime.uptimeNanoseconds)
    }

    public static func == (a: SchedulerTimeType, b: SchedulerTimeType) -> Bool {
      a.dispatchTime.uptimeNanoseconds == b.dispatchTime.uptimeNanoseconds
    }

    public func hash(into hasher: inout Hasher) {
      hasher.combine(dispatchTime.uptimeNanoseconds)
    }

    /// An interval between dispatch times, in nanoseconds.
    public struct Stride: SchedulerTimeIntervalConvertible, Comparable, SignedNumeric,
      ExpressibleByFloatLiteral, Hashable, Codable {
      public typealias FloatLiteralType = Double
      public typealias IntegerLiteralType = Int
      public typealias Magnitude = Int

      /// The interval in nanoseconds.
      public var magnitude: Int

      public var timeInterval: DispatchTimeInterval { .nanoseconds(magnitude) }

      public init(_ timeInterval: DispatchTimeInterval) {
        switch timeInterval {
        case .seconds(let s): magnitude = s &* 1_000_000_000
        case .milliseconds(let ms): magnitude = ms &* 1_000_000
        case .microseconds(let us): magnitude = us &* 1_000
        case .nanoseconds(let ns): magnitude = ns
        case .never: magnitude = .max
        @unknown default: magnitude = .max
        }
      }

      /// An interval in seconds.
      public init(floatLiteral value: Double) { magnitude = Int(value * 1_000_000_000) }
      /// An interval in seconds.
      public init(integerLiteral value: Int) { magnitude = value &* 1_000_000_000 }
      public init?<T: BinaryInteger>(exactly source: T) {
        guard let v = Int(exactly: source) else { return nil }
        magnitude = v &* 1_000_000_000
      }

      public static func < (lhs: Stride, rhs: Stride) -> Bool { lhs.magnitude < rhs.magnitude }
      public static func * (lhs: Stride, rhs: Stride) -> Stride {
        Stride(.nanoseconds(lhs.magnitude &* rhs.magnitude / 1_000_000_000))
      }
      public static func + (lhs: Stride, rhs: Stride) -> Stride {
        Stride(.nanoseconds(lhs.magnitude &+ rhs.magnitude))
      }
      public static func - (lhs: Stride, rhs: Stride) -> Stride {
        Stride(.nanoseconds(lhs.magnitude &- rhs.magnitude))
      }
      public static func -= (lhs: inout Stride, rhs: Stride) { lhs = lhs - rhs }
      public static func *= (lhs: inout Stride, rhs: Stride) { lhs = lhs * rhs }
      public static func += (lhs: inout Stride, rhs: Stride) { lhs = lhs + rhs }

      public static func seconds(_ s: Int) -> Stride { Stride(.seconds(s)) }
      public static func seconds(_ s: Double) -> Stride { Stride(.nanoseconds(Int(s * 1_000_000_000))) }
      public static func milliseconds(_ ms: Int) -> Stride { Stride(.milliseconds(ms)) }
      public static func microseconds(_ us: Int) -> Stride { Stride(.microseconds(us)) }
      public static func nanoseconds(_ ns: Int) -> Stride { Stride(.nanoseconds(ns)) }
    }
  }

  /// Options for scheduling work on a dispatch queue.
  public struct SchedulerOptions {
    public var qos: DispatchQoS
    public var flags: DispatchWorkItemFlags
    public var group: DispatchGroup?

    public init(qos: DispatchQoS = .unspecified, flags: DispatchWorkItemFlags = [],
                group: DispatchGroup? = nil) {
      self.qos = qos
      self.flags = flags
      self.group = group
    }
  }

  public var now: SchedulerTimeType { SchedulerTimeType(.now()) }

  public var minimumTolerance: SchedulerTimeType.Stride { SchedulerTimeType.Stride(.nanoseconds(0)) }

  public func schedule(options: SchedulerOptions?, _ action: @escaping () -> Void) {
    let o = options ?? SchedulerOptions()
    async(group: o.group, qos: o.qos, flags: o.flags, execute: action)
  }

  public func schedule(after date: SchedulerTimeType, tolerance: SchedulerTimeType.Stride,
                       options: SchedulerOptions?, _ action: @escaping () -> Void) {
    let o = options ?? SchedulerOptions()
    asyncAfter(deadline: date.dispatchTime, qos: o.qos, flags: o.flags, execute: action)
  }

  public func schedule(after date: SchedulerTimeType, interval: SchedulerTimeType.Stride,
                       tolerance: SchedulerTimeType.Stride, options: SchedulerOptions?,
                       _ action: @escaping () -> Void) -> Cancellable {
    let timer = DispatchSource.makeTimerSource(queue: self)
    timer.setEventHandler(handler: action)
    timer.schedule(deadline: date.dispatchTime, repeating: interval.timeInterval,
                   leeway: tolerance.timeInterval)
    timer.resume()
    return AnyCancellable { timer.cancel() }
  }
}
