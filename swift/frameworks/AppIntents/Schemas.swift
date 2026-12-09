// AppIntents: app schemas, the shapes Apple Intelligence and Siri know
// (`@AppEntity(schema: .audio.song)`, `@AppIntent(schema: .audio.playAudio)`,
// `@AppEnum(schema: .audio.playbackAttributes)`), and union values
// (`@UnionValue`). See AppIntents.swift.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/appintents: AppSchema,
// AppSchemaEntity, AppSchemaIntent, AppSchemaEnum, AppSchema.AudioEntity,
// AppSchema.AudioIntent, AppSchema.AudioEnum, AppEntity(schema:),
// AppIntent(schema:), AppEnum(schema:), UnionValue(), AppUnionValue and
// AppUnionValueCasesProviding). Only the audio domain (iOS 27) is here so
// far. A schema only names a shape: cerise has no assistant to look at it,
// so the schemas hold their names and do no more.
//
// The macros are expanded by banane's compiler plugin, as SwiftUI's
// `#Preview` is (`BananePreviewMacros`). The expansions add the protocol
// conformances the macros list, and wrap plain stored properties: an
// intent's in `@Parameter`, an entity's in `_AppSchemaEntityProperty`.
// Everything else a schema type needs comes from the default
// implementations below.

// MARK: - Schemas

/// A shape that the system knows, for an entity, an intent or an enum.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public struct AppSchema: Sendable {
  /// Entity, intent or enum: what a schema describes.
  public protocol Kind {}

  /// An entity schema, such as `.audio.song`.
  public struct Entity: Kind, Sendable {
    internal let _name: String
    internal init(_ name: String) { _name = name }
  }

  /// An intent schema, such as `.audio.playAudio`.
  public struct Intent: Kind, Sendable {
    internal let _name: String
    internal init(_ name: String) { _name = name }
  }

  /// An enum schema, such as `.audio.playbackAttributes`.
  public struct Enum: Kind, Sendable {
    internal let _name: String
    internal init(_ name: String) { _name = name }
  }

  internal let _name: String

  public init(_ schema: some AppSchemaEntity) {
    _name = (schema as? Entity)?._name ?? ""
  }

  public init(_ schema: some AppSchemaIntent) {
    _name = (schema as? Intent)?._name ?? ""
  }

  public init(_ schema: some AppSchemaEnum) {
    _name = (schema as? Enum)?._name ?? ""
  }

  /// The audio domain's entities: songs, albums, artists, playlists and
  /// the rest.
  @available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
  public protocol AudioEntity: Kind {}

  /// The audio domain's intents: playing audio, adding it to a playlist
  /// and the rest.
  @available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
  public protocol AudioIntent: Kind {}

  /// The audio domain's enums: playback attributes, queue positions and
  /// the rest.
  @available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
  public protocol AudioEnum: Kind {}
}

/// The entity schemas, by domain (`.audio.song`).
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AppSchemaEntity: AppSchema.Kind {}

/// The intent schemas, by domain (`.audio.playAudio`).
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AppSchemaIntent: AppSchema.Kind {}

/// The enum schemas, by domain (`.audio.playbackAttributes`).
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AppSchemaEnum: AppSchema.Kind {}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AppSchema.Entity: AppSchemaEntity {}
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AppSchema.Intent: AppSchemaIntent {}
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AppSchema.Enum: AppSchemaEnum {}

// A domain is the schema of its name, as an opaque type that shows only
// its own schemas: `.audio` gives the audio domain's `album`, not another
// domain's.

@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppSchema.Entity: AppSchema.AudioEntity {}
@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppSchema.Intent: AppSchema.AudioIntent {}
@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppSchema.Enum: AppSchema.AudioEnum {}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AppSchemaEntity where Self == AppSchema.Entity {
  @available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
  public static var audio: some AppSchema.AudioEntity { AppSchema.Entity("audio") }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AppSchemaIntent where Self == AppSchema.Intent {
  @available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
  public static var audio: some AppSchema.AudioIntent { AppSchema.Intent("audio") }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AppSchemaEnum where Self == AppSchema.Enum {
  @available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
  public static var audio: some AppSchema.AudioEnum { AppSchema.Enum("audio") }
}

@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppSchema.AudioEntity {
  public var album: some AppSchemaEntity { AppSchema.Entity("audio.album") }
  public var algorithmicRadioStation: some AppSchemaEntity { AppSchema.Entity("audio.algorithmicRadioStation") }
  public var ambientSound: some AppSchemaEntity { AppSchema.Entity("audio.ambientSound") }
  public var artist: some AppSchemaEntity { AppSchema.Entity("audio.artist") }
  public var audiobook: some AppSchemaEntity { AppSchema.Entity("audio.audiobook") }
  public var classicalMusicRecording: some AppSchemaEntity { AppSchema.Entity("audio.classicalMusicRecording") }
  public var liveRadioStation: some AppSchemaEntity { AppSchema.Entity("audio.liveRadioStation") }
  public var newsBrief: some AppSchemaEntity { AppSchema.Entity("audio.newsBrief") }
  public var newsProvider: some AppSchemaEntity { AppSchema.Entity("audio.newsProvider") }
  public var playlist: some AppSchemaEntity { AppSchema.Entity("audio.playlist") }
  public var podcastCollection: some AppSchemaEntity { AppSchema.Entity("audio.podcastCollection") }
  public var podcastEpisode: some AppSchemaEntity { AppSchema.Entity("audio.podcastEpisode") }
  public var podcastShow: some AppSchemaEntity { AppSchema.Entity("audio.podcastShow") }
  public var radioShow: some AppSchemaEntity { AppSchema.Entity("audio.radioShow") }
  public var radioShowEpisode: some AppSchemaEntity { AppSchema.Entity("audio.radioShowEpisode") }
  public var song: some AppSchemaEntity { AppSchema.Entity("audio.song") }
  public var songCollection: some AppSchemaEntity { AppSchema.Entity("audio.songCollection") }
  public var warmupAudioQueueResult: some AppSchemaEntity { AppSchema.Entity("audio.warmupAudioQueueResult") }
}

@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppSchema.AudioIntent {
  public var addToLibrary: some AppSchemaIntent { AppSchema.Intent("audio.addToLibrary") }
  public var addToPlaylist: some AppSchemaIntent { AppSchema.Intent("audio.addToPlaylist") }
  public var createStation: some AppSchemaIntent { AppSchema.Intent("audio.createStation") }
  public var playAudio: some AppSchemaIntent { AppSchema.Intent("audio.playAudio") }
  public var recognizeAudio: some AppSchemaIntent { AppSchema.Intent("audio.recognizeAudio") }
  public var updateAudioAffinity: some AppSchemaIntent { AppSchema.Intent("audio.updateAudioAffinity") }
  public var warmupAudioQueue: some AppSchemaIntent { AppSchema.Intent("audio.warmupAudioQueue") }
}

@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppSchema.AudioEnum {
  public var activity: some AppSchemaEnum { AppSchema.Enum("audio.activity") }
  public var affinityState: some AppSchemaEnum { AppSchema.Enum("audio.affinityState") }
  public var appViewIdentifier: some AppSchemaEnum { AppSchema.Enum("audio.appViewIdentifier") }
  public var invocationSource: some AppSchemaEnum { AppSchema.Enum("audio.invocationSource") }
  public var playbackAttributes: some AppSchemaEnum { AppSchema.Enum("audio.playbackAttributes") }
  public var queueInsertionLocation: some AppSchemaEnum { AppSchema.Enum("audio.queueInsertionLocation") }
}

// MARK: - Schema types

/// An entity that the assistant can work with.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AssistantEntity: AppEntity {}

/// An entity that has an app schema's shape.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AssistantSchemaEntity: AssistantEntity {
  /// Whether only the assistant, not Shortcuts, sees the entity.
  static var isAssistantOnly: Bool { get }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AssistantSchemaEntity {
  public static var isAssistantOnly: Bool { false }
  /// The schema names the type, so the app need not.
  public static var typeDisplayRepresentation: TypeDisplayRepresentation {
    TypeDisplayRepresentation(name: LocalizedStringResource(stringLiteral: String(describing: Self.self)))
  }
}

/// An intent that the assistant can run.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AssistantIntent: AppIntent {}

/// An intent that has an app schema's shape.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AssistantSchemaIntent: AssistantIntent {
  /// Whether only the assistant, not Shortcuts, sees the intent.
  static var isAssistantOnly: Bool { get }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AssistantSchemaIntent {
  public static var isAssistantOnly: Bool { false }
  /// The schema names the intent, so the app need not.
  public static var title: LocalizedStringResource {
    LocalizedStringResource(stringLiteral: String(describing: Self.self))
  }
}

/// An enum that the assistant can work with.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AssistantEnum: AppEnum {}

/// An enum that has an app schema's shape.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
public protocol AssistantSchemaEnum: AssistantEnum {
  /// Whether only the assistant, not Shortcuts, sees the enum.
  static var isAssistantOnly: Bool { get }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension AssistantSchemaEnum {
  public static var isAssistantOnly: Bool { false }
  /// The schema names the type, so the app need not.
  public static var typeDisplayRepresentation: TypeDisplayRepresentation {
    TypeDisplayRepresentation(name: LocalizedStringResource(stringLiteral: String(describing: Self.self)))
  }
}

// MARK: - Macros

/// Makes a struct an app entity with a schema's shape.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
@attached(memberAttribute)
@attached(extension, conformances: AppEntity, AssistantSchemaEntity, names: named(__appSchemaEntity))
public macro AppEntity<T>(schema: T) =
  #externalMacro(module: "BananePreviewMacros", type: "AppEntityMacro") where T: AppSchemaEntity

/// Makes a struct an app intent with a schema's shape. Its stored
/// properties become the intent's parameters.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
@attached(memberAttribute)
@attached(extension, conformances: AppIntent, AssistantSchemaIntent, OpenIntent, AudioPlaybackIntent,
          LiveActivityIntent, names: named(__appSchemaIntent))
public macro AppIntent<T>(schema: T) =
  #externalMacro(module: "BananePreviewMacros", type: "AppIntentMacro") where T: AppSchemaIntent

/// Makes an enum an app enum with a schema's shape.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
@attached(extension, conformances: AppEnum, AssistantSchemaEnum, names: named(__appSchemaEnum))
public macro AppEnum<T>(schema: T) =
  #externalMacro(module: "BananePreviewMacros", type: "AppEnumMacro") where T: AppSchemaEnum

/// Makes an enum whose cases each hold one value a value of any of those
/// types, such as a song or an album.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
@attached(extension, conformances: _IntentValueRepresentable, AppUnionValue, names: arbitrary)
public macro UnionValue() = #externalMacro(module: "BananePreviewMacros", type: "UnionValueMacro")

/// The storage `@AppEntity(schema:)` gives an entity's plain stored
/// properties, cerise's own: each starts without a value, so that the
/// entity's initializer can set them in any order, after or before its
/// `@Property` ones. Unlike EntityProperty, it takes any type, as an
/// entity's other entities' conformances may not be known yet when the
/// macro is expanded.
@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
@propertyWrapper
public struct _AppSchemaEntityProperty<Value> {
  internal var _value: Value?

  public init() {}

  public var wrappedValue: Value {
    get {
      if let value = _value { return value }
      if let none = Optional<Any>.none as? Value { return none }
      fatalError("AppIntents: an entity property has no value")
    }
    set { _value = newValue }
  }
}

@available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
extension _AppSchemaEntityProperty: Sendable where Value: Sendable {}

// MARK: - Union values

/// A value that is one of several types, one per case (`@UnionValue`).
@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
public protocol AppUnionValue: TypeDisplayRepresentable {
  /// The cases, without their values.
  associatedtype Cases: AppUnionValueCasesProviding
  static var caseDisplayRepresentations: [Self.Cases: DisplayRepresentation] { get }
}

@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppUnionValue {
  public static var typeDisplayRepresentation: TypeDisplayRepresentation {
    TypeDisplayRepresentation(name: LocalizedStringResource(stringLiteral: String(describing: Self.self)))
  }

  public static var caseDisplayRepresentations: [Self.Cases: DisplayRepresentation] {
    Self.Cases.caseDisplayRepresentations
  }
}

// A union value stands for itself and arrives as it is.
@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppUnionValue where Self: _IntentValueRepresentable {
  public typealias ValueType = Self
  public typealias UnwrappedType = Self
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

/// The cases of a union value, as an enum without values. `@UnionValue`
/// makes one, named `Cases`.
@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
public protocol AppUnionValueCasesProviding: AppEnum {
  associatedtype UnionValue: AppUnionValue
}

@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppUnionValueCasesProviding {
  public static var typeDisplayRepresentation: TypeDisplayRepresentation {
    UnionValue.typeDisplayRepresentation
  }
}

@available(iOS 27.0, macOS 27.0, tvOS 27.0, watchOS 27.0, *)
extension AppUnionValueCasesProviding where Self.RawValue == String {
  /// Each case shows as its name.
  public static var caseDisplayRepresentations: [Self: DisplayRepresentation] {
    Dictionary(uniqueKeysWithValues: allCases.map {
      ($0, DisplayRepresentation(title: LocalizedStringResource(stringLiteral: $0.rawValue)))
    })
  }
}
