// CryptoKit: cryptographic hash functions (SHA-2, and Insecure's MD5 and
// SHA-1).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/cryptokit). Names, labels and generic
// signatures follow the documentation and the symbols that Expo's prebuilt
// ExpoFileSystem (built with Xcode) imports. Bodies are cerise's own: they
// call CommonCrypto. See swift/README.md.

import Foundation
internal import CommonCrypto

/// A type that represents the output of a hash.
public protocol Digest: ContiguousBytes, CustomStringConvertible, Hashable, Sequence
  where Self.Element == UInt8 {
  /// The number of bytes in the digest.
  static var byteCount: Int { get }
}

extension Digest {
  public func makeIterator() -> Array<UInt8>.Iterator {
    return withUnsafeBytes { Array($0) }.makeIterator()
  }

  public var description: String {
    return "\(Self.self): " + withUnsafeBytes { bytes in
      bytes.map { b -> String in
        let s = String(b, radix: 16)
        return s.count == 1 ? "0" + s : s
      }.joined()
    }
  }
}

/// A type that performs cryptographically secure hashing.
public protocol HashFunction {
  /// The number of bytes that represents the hash function's internal
  /// state.
  static var blockByteCount: Int { get }
  /// The type of the digest returned by the hash function.
  associatedtype Digest: CryptoKit.Digest

  /// Creates a hash function.
  init()
  /// Incrementally updates the hash function with the contents of the
  /// buffer.
  mutating func update(bufferPointer: UnsafeRawBufferPointer)
  /// Finalizes the hash function and returns the computed digest.
  func finalize() -> Self.Digest
}

extension HashFunction {
  /// Computes a digest of the data.
  @inlinable public static func hash<D: DataProtocol>(data: D) -> Self.Digest {
    var h = Self()
    h.update(data: data)
    return h.finalize()
  }

  /// Incrementally updates the hash function with the given data.
  @inlinable public mutating func update<D: DataProtocol>(data: D) {
    for region in data.regions {
      region.withUnsafeBytes { update(bufferPointer: $0) }
    }
  }
}

/// The bytes of a digest, `count` of them, stored inline.
@usableFromInline internal struct _DigestBytes: Hashable {
  @usableFromInline internal var bytes: [UInt8]

  internal init(_ count: Int, _ fill: (UnsafeMutablePointer<UInt8>) -> Void) {
    bytes = [UInt8](repeating: 0, count: count)
    bytes.withUnsafeMutableBufferPointer { fill($0.baseAddress!) }
  }
}

/// Runs `update` over a raw buffer in chunks that fit a CC_LONG.
private func _chunks(_ buffer: UnsafeRawBufferPointer,
                     _ update: (UnsafeRawPointer, CC_LONG) -> Void) {
  guard var p = buffer.baseAddress else { return }
  var left = buffer.count
  while left > 0 {
    let n = min(left, Int(CC_LONG.max))
    update(p, CC_LONG(n))
    p += n
    left -= n
  }
}

/// A shared box so a hash function's copies don't share context state.
internal final class _Context<C> {
  internal var c: C
  internal init(_ c: C) { self.c = c }
}

/// The SHA-256 Digest.
public struct SHA256Digest: Digest {
  internal let storage: _DigestBytes
  public static var byteCount: Int { return 32 }
  public func withUnsafeBytes<R>(_ body: (UnsafeRawBufferPointer) throws -> R) rethrows -> R {
    return try storage.bytes.withUnsafeBytes(body)
  }
}

/// The SHA-384 Digest.
public struct SHA384Digest: Digest {
  internal let storage: _DigestBytes
  public static var byteCount: Int { return 48 }
  public func withUnsafeBytes<R>(_ body: (UnsafeRawBufferPointer) throws -> R) rethrows -> R {
    return try storage.bytes.withUnsafeBytes(body)
  }
}

/// The SHA-512 Digest.
public struct SHA512Digest: Digest {
  internal let storage: _DigestBytes
  public static var byteCount: Int { return 64 }
  public func withUnsafeBytes<R>(_ body: (UnsafeRawBufferPointer) throws -> R) rethrows -> R {
    return try storage.bytes.withUnsafeBytes(body)
  }
}

/// An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a
/// 256-bit digest.
public struct SHA256: HashFunction {
  public typealias Digest = SHA256Digest
  public static var blockByteCount: Int { return 64 }
  public static var byteCount: Int { return 32 }

  private var ctx: _Context<CC_SHA256_CTX>

  public init() {
    var c = CC_SHA256_CTX()
    CC_SHA256_Init(&c)
    ctx = _Context(c)
  }

  public mutating func update(bufferPointer: UnsafeRawBufferPointer) {
    if !isKnownUniquelyReferenced(&ctx) { ctx = _Context(ctx.c) }
    _chunks(bufferPointer) { CC_SHA256_Update(&ctx.c, $0, $1) }
  }

  public func finalize() -> SHA256Digest {
    var c = ctx.c
    return SHA256Digest(storage: _DigestBytes(32) { CC_SHA256_Final($0, &c) })
  }
}

/// An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a
/// 384-bit digest.
public struct SHA384: HashFunction {
  public typealias Digest = SHA384Digest
  public static var blockByteCount: Int { return 128 }
  public static var byteCount: Int { return 48 }

  private var ctx: _Context<CC_SHA512_CTX>

  public init() {
    var c = CC_SHA512_CTX()
    CC_SHA384_Init(&c)
    ctx = _Context(c)
  }

  public mutating func update(bufferPointer: UnsafeRawBufferPointer) {
    if !isKnownUniquelyReferenced(&ctx) { ctx = _Context(ctx.c) }
    _chunks(bufferPointer) { CC_SHA384_Update(&ctx.c, $0, $1) }
  }

  public func finalize() -> SHA384Digest {
    var c = ctx.c
    return SHA384Digest(storage: _DigestBytes(48) { CC_SHA384_Final($0, &c) })
  }
}

/// An implementation of Secure Hashing Algorithm 2 (SHA-2) hashing with a
/// 512-bit digest.
public struct SHA512: HashFunction {
  public typealias Digest = SHA512Digest
  public static var blockByteCount: Int { return 128 }
  public static var byteCount: Int { return 64 }

  private var ctx: _Context<CC_SHA512_CTX>

  public init() {
    var c = CC_SHA512_CTX()
    CC_SHA512_Init(&c)
    ctx = _Context(c)
  }

  public mutating func update(bufferPointer: UnsafeRawBufferPointer) {
    if !isKnownUniquelyReferenced(&ctx) { ctx = _Context(ctx.c) }
    _chunks(bufferPointer) { CC_SHA512_Update(&ctx.c, $0, $1) }
  }

  public func finalize() -> SHA512Digest {
    var c = ctx.c
    return SHA512Digest(storage: _DigestBytes(64) { CC_SHA512_Final($0, &c) })
  }
}

/// A container for older, cryptographically insecure algorithms.
public enum Insecure {}

extension Insecure {
  /// The MD5 digest type.
  public struct MD5Digest: CryptoKit.Digest {
    internal let storage: _DigestBytes
    public static var byteCount: Int { return 16 }
    public func withUnsafeBytes<R>(_ body: (UnsafeRawBufferPointer) throws -> R) rethrows -> R {
      return try storage.bytes.withUnsafeBytes(body)
    }
  }

  /// The SHA-1 digest type.
  public struct SHA1Digest: CryptoKit.Digest {
    internal let storage: _DigestBytes
    public static var byteCount: Int { return 20 }
    public func withUnsafeBytes<R>(_ body: (UnsafeRawBufferPointer) throws -> R) rethrows -> R {
      return try storage.bytes.withUnsafeBytes(body)
    }
  }

  /// An implementation of MD5 hashing.
  public struct MD5: HashFunction {
    public typealias Digest = Insecure.MD5Digest
    public static var blockByteCount: Int { return 64 }
    public static var byteCount: Int { return 16 }

    private var ctx: _Context<CC_MD5_CTX>

    public init() {
      var c = CC_MD5_CTX()
      CC_MD5_Init(&c)
      ctx = _Context(c)
    }

    public mutating func update(bufferPointer: UnsafeRawBufferPointer) {
      if !isKnownUniquelyReferenced(&ctx) { ctx = _Context(ctx.c) }
      _chunks(bufferPointer) { CC_MD5_Update(&ctx.c, $0, $1) }
    }

    public func finalize() -> Insecure.MD5Digest {
      var c = ctx.c
      return MD5Digest(storage: _DigestBytes(16) { CC_MD5_Final($0, &c) })
    }
  }

  /// An implementation of SHA-1 hashing.
  public struct SHA1: HashFunction {
    public typealias Digest = Insecure.SHA1Digest
    public static var blockByteCount: Int { return 64 }
    public static var byteCount: Int { return 20 }

    private var ctx: _Context<CC_SHA1_CTX>

    public init() {
      var c = CC_SHA1_CTX()
      CC_SHA1_Init(&c)
      ctx = _Context(c)
    }

    public mutating func update(bufferPointer: UnsafeRawBufferPointer) {
      if !isKnownUniquelyReferenced(&ctx) { ctx = _Context(ctx.c) }
      _chunks(bufferPointer) { CC_SHA1_Update(&ctx.c, $0, $1) }
    }

    public func finalize() -> Insecure.SHA1Digest {
      var c = ctx.c
      return SHA1Digest(storage: _DigestBytes(20) { CC_SHA1_Final($0, &c) })
    }
  }
}
