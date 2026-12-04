// The text views of an asynchronous sequence of bytes: its lines, its
// characters and its Unicode scalars, decoded as UTF-8 (iOS 15).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/asynclinesequence).

@available(iOS 15.0, *)
public struct AsyncUnicodeScalarSequence<Base: AsyncSequence>: AsyncSequence where Base.Element == UInt8 {
  public typealias Element = Unicode.Scalar
  internal let _base: Base

  public struct AsyncIterator: AsyncIteratorProtocol {
    internal var _base: Base.AsyncIterator
    internal var _pending: [UInt8] = []

    public mutating func next() async throws -> Unicode.Scalar? {
      guard let first = try await _base.next() else { return nil }
      var bytes = [first]
      let count = first < 0x80 ? 1 : first < 0xE0 ? 2 : first < 0xF0 ? 3 : 4
      while bytes.count < count, let b = try await _base.next() { bytes.append(b) }
      var decoder = UTF8()
      var it = bytes.makeIterator()
      if case .scalarValue(let s) = decoder.decode(&it) { return s }
      return "\u{FFFD}"
    }
  }

  public func makeAsyncIterator() -> AsyncIterator { AsyncIterator(_base: _base.makeAsyncIterator()) }
}

@available(iOS 15.0, *)
public struct AsyncCharacterSequence<Base: AsyncSequence>: AsyncSequence where Base.Element == UInt8 {
  public typealias Element = Character
  internal let _base: Base

  public struct AsyncIterator: AsyncIteratorProtocol {
    internal var _scalars: AsyncUnicodeScalarSequence<Base>.AsyncIterator
    internal var _peeked: Unicode.Scalar?

    public mutating func next() async throws -> Character? {
      let start: Unicode.Scalar?
      if let p = _peeked { _peeked = nil; start = p } else { start = try await _scalars.next() }
      guard let first = start else { return nil }
      var s = String(first)
      // Join combining scalars to the character before them.
      while let n = try await _scalars.next() {
        let joined = s + String(n)
        if joined.count == 1 { s = joined } else { _peeked = n; break }
      }
      return s.first
    }
  }

  public func makeAsyncIterator() -> AsyncIterator {
    AsyncIterator(_scalars: AsyncUnicodeScalarSequence(_base: _base).makeAsyncIterator())
  }
}

@available(iOS 15.0, *)
public struct AsyncLineSequence<Base: AsyncSequence>: AsyncSequence where Base.Element == UInt8 {
  public typealias Element = String
  internal let _base: Base

  public struct AsyncIterator: AsyncIteratorProtocol {
    internal var _base: Base.AsyncIterator
    internal var _done = false

    public mutating func next() async throws -> String? {
      if _done { return nil }
      var line: [UInt8] = []
      while true {
        guard let b = try await _base.next() else {
          _done = true
          return line.isEmpty ? nil : String(decoding: line, as: UTF8.self)
        }
        if b == 0x0A {
          if line.last == 0x0D { line.removeLast() }
          return String(decoding: line, as: UTF8.self)
        }
        line.append(b)
      }
    }
  }

  public func makeAsyncIterator() -> AsyncIterator { AsyncIterator(_base: _base.makeAsyncIterator()) }
}

@available(iOS 15.0, *)
extension AsyncSequence where Element == UInt8 {
  /// The bytes as lines of UTF-8 text, without their line endings.
  public var lines: AsyncLineSequence<Self> { AsyncLineSequence(_base: self) }
  /// The bytes as characters of UTF-8 text.
  public var characters: AsyncCharacterSequence<Self> { AsyncCharacterSequence(_base: self) }
  /// The bytes as Unicode scalars of UTF-8 text.
  public var unicodeScalars: AsyncUnicodeScalarSequence<Self> { AsyncUnicodeScalarSequence(_base: self) }
}
