// AttributedString: a value-type attributed string, with inline Markdown.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/attributedstring). Only
// part of the type is here: making one from a string or from Markdown,
// reading its characters, and converting to and from NSAttributedString.
// Attributes are read and set by key or through attribute scopes (see
// AttributeScopes.swift); runs and views aren't here yet. The Markdown parser is
// cerise's own and reads inline syntax only (emphasis, strong emphasis,
// code, strikethrough, links and backslash escapes); with .full it treats
// block syntax as text too.

@dynamicMemberLookup
public struct AttributedString: @unchecked Sendable, Hashable, CustomStringConvertible {
  internal var _storage: NSAttributedString

  public init() {
    _storage = NSAttributedString(string: "")
  }

  public init(_ string: String) {
    _storage = NSAttributedString(string: string)
  }

  public init(_ string: String, attributes: AttributeContainer) {
    _storage = NSAttributedString(string: string, attributes: attributes._attributes)
  }

  public init(_ nsStr: NSAttributedString) {
    _storage = nsStr.copy() as! NSAttributedString
  }

  /// The string without its attributes.
  public var characters: String { _storage.string }

  public var description: String { _storage.string }

  public static func == (lhs: Self, rhs: Self) -> Bool {
    lhs._storage.isEqual(to: rhs._storage)
  }

  public func hash(into hasher: inout Hasher) {
    hasher.combine(_storage.string)
  }

  public static func + (lhs: AttributedString, rhs: AttributedString) -> AttributedString {
    let result = NSMutableAttributedString(attributedString: lhs._storage)
    result.append(rhs._storage)
    return AttributedString(result)
  }

  public static func += (lhs: inout AttributedString, rhs: AttributedString) {
    lhs = lhs + rhs
  }

  /// Options for reading Markdown.
  public struct MarkdownParsingOptions: Hashable, Sendable {
    /// Which Markdown syntax to read.
    public enum InterpretedSyntax: Hashable, Sendable {
      case full
      case inlineOnly
      case inlineOnlyPreservingWhitespace
    }

    /// What to do with Markdown that can't be read.
    public enum FailurePolicy: Hashable, Sendable {
      case throwError
      case returnPartiallyParsedIfPossible
    }

    public var allowsExtendedAttributes: Bool
    public var interpretedSyntax: InterpretedSyntax
    public var failurePolicy: FailurePolicy
    public var languageCode: String?

    public init(allowsExtendedAttributes: Bool = false, interpretedSyntax: InterpretedSyntax = .full,
                failurePolicy: FailurePolicy = .throwError, languageCode: String? = nil) {
      self.allowsExtendedAttributes = allowsExtendedAttributes
      self.interpretedSyntax = interpretedSyntax
      self.failurePolicy = failurePolicy
      self.languageCode = languageCode
    }
  }

  /// Reads Markdown into an attributed string.
  public init(markdown: String, options: MarkdownParsingOptions = MarkdownParsingOptions(),
              baseURL: URL? = nil) throws {
    var text = markdown
    if options.interpretedSyntax == .inlineOnly {
      text = text.split(whereSeparator: \.isWhitespace).joined(separator: " ")
    }
    var parser = _InlineMarkdownParser(Array(text), baseURL: baseURL)
    let result = NSMutableAttributedString()
    parser.parse(into: result, intent: [], link: nil, until: nil)
    _storage = result
  }

  /// Reads Markdown data, in UTF-8, into an attributed string.
  public init(markdown: Data, options: MarkdownParsingOptions = MarkdownParsingOptions(),
              baseURL: URL? = nil) throws {
    try self.init(markdown: String(decoding: markdown, as: UTF8.self), options: options, baseURL: baseURL)
  }
}

extension NSAttributedString {
  /// Makes an NSAttributedString from an AttributedString.
  public convenience init(_ attrStr: AttributedString) {
    self.init(attributedString: attrStr._storage)
  }

  /// Reads Markdown into an attributed string.
  @available(iOS 15.0, *)
  public convenience init(markdown: String,
                          options: AttributedString.MarkdownParsingOptions = .init(),
                          baseURL: URL? = nil) throws {
    let parsed = try AttributedString(markdown: markdown, options: options, baseURL: baseURL)
    self.init(attributedString: parsed._storage)
  }

  /// Reads Markdown data, in UTF-8, into an attributed string.
  @available(iOS 15.0, *)
  public convenience init(markdown: Data,
                          options: AttributedString.MarkdownParsingOptions = .init(),
                          baseURL: URL? = nil) throws {
    let parsed = try AttributedString(markdown: markdown, options: options, baseURL: baseURL)
    self.init(attributedString: parsed._storage)
  }
}

/// Reads inline Markdown, character by character.
internal struct _InlineMarkdownParser {
  let chars: [Character]
  let baseURL: URL?
  var index = 0

  init(_ chars: [Character], baseURL: URL?) {
    self.chars = chars
    self.baseURL = baseURL
  }

  static let escapable: Set<Character> = Set("\\`*_{}[]()#+-.!~<>|\"'")

  /// Appends text to `out` until the closing delimiter, which it consumes,
  /// or the end. Returns whether the delimiter was found.
  @discardableResult
  mutating func parse(into out: NSMutableAttributedString, intent: InlinePresentationIntent, link: URL?,
                      until closer: [Character]?) -> Bool {
    var pending = ""
    func flush(_ out: NSMutableAttributedString) {
      guard !pending.isEmpty else { return }
      var attributes: [NSAttributedString.Key: Any] = [:]
      if !intent.isEmpty { attributes[.inlinePresentationIntent] = NSNumber(value: intent.rawValue) }
      if let link { attributes[NSAttributedString.Key("NSLink")] = link }
      out.append(NSAttributedString(string: pending, attributes: attributes))
      pending = ""
    }
    while index < chars.count {
      if let closer, matches(closer, at: index) {
        flush(out)
        index += closer.count
        return true
      }
      let c = chars[index]
      if c == "\\", index + 1 < chars.count, Self.escapable.contains(chars[index + 1]) {
        pending.append(chars[index + 1])
        index += 2
        continue
      }
      if c == "`" {
        let run = runLength(of: "`", at: index)
        let delimiter = Array(repeating: Character("`"), count: run)
        if let end = find(delimiter, from: index + run) {
          flush(out)
          var code = String(chars[(index + run)..<end])
          if code.count > 2, code.hasPrefix(" "), code.hasSuffix(" ") { code = String(code.dropFirst().dropLast()) }
          var attributes: [NSAttributedString.Key: Any] = [
            .inlinePresentationIntent: NSNumber(value: intent.union(.code).rawValue)]
          if let link { attributes[NSAttributedString.Key("NSLink")] = link }
          out.append(NSAttributedString(string: code, attributes: attributes))
          index = end + run
          continue
        }
      }
      if c == "[", let (labelEnd, url, end) = linkAt(index) {
        flush(out)
        var inner = _InlineMarkdownParser(Array(chars[(index + 1)..<labelEnd]), baseURL: baseURL)
        inner.parse(into: out, intent: intent, link: url ?? link, until: nil)
        index = end
        continue
      }
      if c == "*" || c == "_" || c == "~" {
        let run = runLength(of: c, at: index)
        let use = c == "~" ? (run >= 2 ? 2 : 0) : min(run, 2)
        let delimiter = Array(repeating: c, count: use)
        let opensWord = index + run < chars.count && !chars[index + run].isWhitespace
        if use > 0, opensWord, find(delimiter, from: index + use, closing: true) != nil {
          flush(out)
          index += use
          let added: InlinePresentationIntent = c == "~" ? .strikethrough : (use == 2 ? .stronglyEmphasized : .emphasized)
          parse(into: out, intent: intent.union(added), link: link, until: delimiter)
          continue
        }
      }
      if c == "\n" {
        let hardBreak = pending.hasSuffix("  ")
        if hardBreak { pending.removeLast(2) }
        flush(out)
        let breakIntent: InlinePresentationIntent = hardBreak ? .lineBreak : .softBreak
        out.append(NSAttributedString(string: "\n", attributes: [
          .inlinePresentationIntent: NSNumber(value: intent.union(breakIntent).rawValue)]))
        index += 1
        continue
      }
      pending.append(c)
      index += 1
    }
    flush(out)
    return false
  }

  func matches(_ delimiter: [Character], at position: Int) -> Bool {
    guard position + delimiter.count <= chars.count else { return false }
    guard Array(chars[position..<(position + delimiter.count)]) == delimiter else { return false }
    // A closing emphasis delimiter follows text, not whitespace.
    return position == 0 || !chars[position - 1].isWhitespace
  }

  func runLength(of c: Character, at position: Int) -> Int {
    var end = position
    while end < chars.count && chars[end] == c { end += 1 }
    return end - position
  }

  func find(_ delimiter: [Character], from start: Int, closing: Bool = false) -> Int? {
    var position = start
    while position + delimiter.count <= chars.count {
      if chars[position] == "\\" { position += 2; continue }
      if Array(chars[position..<(position + delimiter.count)]) == delimiter,
         !closing || !chars[position - 1].isWhitespace {
        return position
      }
      position += 1
    }
    return nil
  }

  /// A link at `position`: [label](destination). Returns where the label
  /// ends, the URL, and where the link ends.
  func linkAt(_ position: Int) -> (Int, URL?, Int)? {
    var depth = 0
    var labelEnd: Int?
    var i = position
    while i < chars.count {
      if chars[i] == "\\" { i += 2; continue }
      if chars[i] == "[" { depth += 1 }
      if chars[i] == "]" { depth -= 1; if depth == 0 { labelEnd = i; break } }
      i += 1
    }
    guard let labelEnd, labelEnd + 1 < chars.count, chars[labelEnd + 1] == "(" else { return nil }
    guard let close = chars[(labelEnd + 2)...].firstIndex(of: ")") else { return nil }
    var destination = String(chars[(labelEnd + 2)..<close]).trimmingCharacters(in: .whitespaces)
    if let space = destination.firstIndex(of: " ") { destination = String(destination[..<space]) }
    if destination.hasPrefix("<"), destination.hasSuffix(">") { destination = String(destination.dropFirst().dropLast()) }
    return (labelEnd, URL(string: destination, relativeTo: baseURL), close + 1)
  }
}
