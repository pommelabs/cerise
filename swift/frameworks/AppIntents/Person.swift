// AppIntents: people, as intents take and return them (IntentPerson). See
// AppIntents.swift.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/appintents/intentperson).
// `Name.components(_:)` waits for Foundation's PersonNameComponents, which
// cerise's Foundation overlay doesn't have yet.

/// A person, such as a contact or a playlist's owner.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
public struct IntentPerson: Codable, Equatable, Sendable {
  /// Where the person comes from.
  public enum Identifier: Codable, Hashable, Sendable {
    /// A contact's identifier in the person's contacts.
    case contact(String)
    /// An identifier of the app's own.
    case applicationDefined(String)
    case unknown
  }

  /// The person's name.
  public enum Name: Codable, Equatable, Sendable {
    /// The name as people see it.
    case displayName(String)
    case unknown
  }

  /// One way to reach the person: an email address, a phone number or an
  /// app's own handle.
  public struct Handle: Codable, Hashable, Sendable {
    /// What a handle is for, as a contact card labels it.
    public enum Label: Codable, Hashable, Sendable {
      case home
      case homeFax
      case iPhone
      case main
      case mobile
      case other
      case pager
      case school
      case work
      case workFax
      case custom(String)
    }

    /// The handle itself.
    public enum Value: Codable, Hashable, Sendable {
      case applicationDefined(String)
      case emailAddress(String)
      case phoneNumber(String)
    }

    public var label: IntentPerson.Handle.Label
    public var value: IntentPerson.Handle.Value

    public init(_ value: IntentPerson.Handle.Value, label: IntentPerson.Handle.Label) {
      self.value = value
      self.label = label
    }

    public init(emailAddress: String, label: IntentPerson.Handle.Label) {
      self.init(.emailAddress(emailAddress), label: label)
    }

    public init(phoneNumber: String, label: IntentPerson.Handle.Label) {
      self.init(.phoneNumber(phoneNumber), label: label)
    }

    public init(applicationDefined: String, label: String?) {
      self.init(.applicationDefined(applicationDefined), label: label.map { .custom($0) } ?? .other)
    }
  }

  /// How a person parameter asks for a person.
  public enum ParameterMode: Hashable, Sendable {
    case contact
    case email
    case emailOrPhone
    case phone
  }

  public var identifier: IntentPerson.Identifier
  public var name: IntentPerson.Name
  public var handle: IntentPerson.Handle?
  public var aliases: [IntentPerson.Handle]
  public var isMe: Bool
  public var image: DisplayRepresentation.Image?

  public init(identifier: IntentPerson.Identifier, name: IntentPerson.Name, handle: IntentPerson.Handle?,
              aliases: [IntentPerson.Handle] = [], isMe: Bool = false,
              image: DisplayRepresentation.Image? = nil) {
    self.identifier = identifier
    self.name = name
    self.handle = handle
    self.aliases = aliases
    self.isMe = isMe
    self.image = image
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public init(handle: IntentPerson.Handle) {
    self.init(identifier: .unknown, name: .unknown, handle: handle)
  }

  // The image isn't encoded or compared: it is how the person looks, not
  // who they are.
  private enum CodingKeys: String, CodingKey {
    case identifier, name, handle, aliases, isMe
  }

  public init(from decoder: any Decoder) throws {
    let c = try decoder.container(keyedBy: CodingKeys.self)
    self.init(identifier: try c.decode(Identifier.self, forKey: .identifier),
              name: try c.decode(Name.self, forKey: .name),
              handle: try c.decodeIfPresent(Handle.self, forKey: .handle),
              aliases: try c.decode([Handle].self, forKey: .aliases),
              isMe: try c.decode(Bool.self, forKey: .isMe))
  }

  public func encode(to encoder: any Encoder) throws {
    var c = encoder.container(keyedBy: CodingKeys.self)
    try c.encode(identifier, forKey: .identifier)
    try c.encode(name, forKey: .name)
    try c.encodeIfPresent(handle, forKey: .handle)
    try c.encode(aliases, forKey: .aliases)
    try c.encode(isMe, forKey: .isMe)
  }

  public static func == (lhs: IntentPerson, rhs: IntentPerson) -> Bool {
    lhs.identifier == rhs.identifier && lhs.name == rhs.name && lhs.handle == rhs.handle
      && lhs.aliases == rhs.aliases && lhs.isMe == rhs.isMe
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentPerson: _IntentValue {
  public typealias ValueType = IntentPerson
  public typealias UnwrappedType = IntentPerson
  public typealias Specification = EmptyResolverSpecification<IntentPerson>
  public static var defaultResolverSpecification: EmptyResolverSpecification<IntentPerson> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentPerson: DisplayRepresentable {
  public static var typeDisplayRepresentation: TypeDisplayRepresentation {
    TypeDisplayRepresentation(name: "Person")
  }

  public var displayRepresentation: DisplayRepresentation {
    let title: String
    switch name {
    case .displayName(let n):
      title = n
    case .unknown:
      switch handle?.value {
      case .emailAddress(let s), .phoneNumber(let s), .applicationDefined(let s):
        title = s
      case nil:
        title = ""
      }
    }
    return DisplayRepresentation(title: LocalizedStringResource(stringLiteral: title), image: image)
  }
}
