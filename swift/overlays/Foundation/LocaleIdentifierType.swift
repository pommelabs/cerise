// Locale identifiers in a chosen standard (iOS 16).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/locale/identifiertype).

extension Locale {
  /// The standards a locale identifier can be written in.
  @available(iOS 16, *)
  public enum IdentifierType: Sendable {
    /// ICU's form, such as `en_US` or `zh_Hans_CN@calendar=chinese`.
    case icu
    /// IETF BCP 47, such as `en-US` or `zh-Hans-CN-u-ca-chinese`.
    case bcp47
    /// Unicode CLDR's form, such as `en_US` or `zh_Hans_CN_u_ca_chinese`.
    case cldr
  }

  /// This locale's identifier, written in the `type` standard.
  @available(iOS 16, *)
  public func identifier(_ type: IdentifierType) -> String {
    let id = identifier
    // Split off ICU keywords ("@calendar=chinese;numbers=arab").
    let parts = id.split(separator: "@", maxSplits: 1, omittingEmptySubsequences: false)
    let base = String(parts[0])
    let keywords: [(String, String)] = parts.count > 1
      ? parts[1].split(separator: ";").compactMap { kv in
          let p = kv.split(separator: "=", maxSplits: 1)
          return p.count == 2 ? (Locale.bcp47Key(String(p[0])), String(p[1])) : nil
        }
      : []
    switch type {
    case .icu:
      return id
    case .bcp47:
      var s = base.replacingOccurrences(of: "_", with: "-")
      if !keywords.isEmpty {
        s += "-u" + keywords.map { "-\($0.0)-\($0.1)" }.joined()
      }
      return s
    case .cldr:
      var s = base.replacingOccurrences(of: "-", with: "_")
      if !keywords.isEmpty {
        s += "_u" + keywords.map { "_\($0.0)_\($0.1)" }.joined()
      }
      return s
    }
  }

  /// BCP 47's short key for an ICU keyword.
  private static func bcp47Key(_ key: String) -> String {
    switch key.lowercased() {
    case "calendar": return "ca"
    case "collation": return "co"
    case "currency": return "cu"
    case "numbers": return "nu"
    case "hours": return "hc"
    case "measure": return "ms"
    default: return key.lowercased()
    }
  }
}
