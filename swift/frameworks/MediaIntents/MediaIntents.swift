// MediaIntents: what Siri passes an app when someone asks it to find and
// play audio or video (iOS 27).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/mediaintents: AudioSearch,
// AudioSearch.Criteria, VideoSearch). Apps also use the framework's
// presence to tell the iOS 27 SDK apart (`canImport(MediaIntents)`, as VLC
// for iOS does). Both are App Intents values, so an intent value query
// can take one (`IntentValueQuery.values(for:)`); cerise has no Siri to
// deliver a search. Apple's IntentValueConvertible conformance is left
// out, as cerise's AppIntents doesn't have that protocol yet.

import Foundation
import AppIntents

/// Results and metadata for a person's audio search and playback request.
@available(iOS 27.0, *)
public struct AudioSearch: Hashable, Codable, Sendable {
  /// What the person asked for.
  public enum Criteria: Hashable, Codable, Sendable {
    /// The person's natural-language search query.
    case searchQuery(String)
    /// A vague request, or none at all ("Play something").
    case unspecified
    /// URLs of matching audio content.
    case url([URL])
  }

  /// The search criteria for the audio request.
  public var criteria: Criteria

  /// Creates an audio search with a person's search criteria.
  public init(criteria: Criteria) {
    self.criteria = criteria
  }

  /// Creates an audio search with criteria and the Spotlight results that
  /// match them.
  public init(criteria: Criteria, spotlightSearchResults: [Never]) {
    self.criteria = criteria
  }
}

/// Results and metadata for a person's video search and playback request.
@available(iOS 27.0, *)
public struct VideoSearch: Hashable, Codable, Sendable {
  /// What the person asked for.
  public enum Criteria: Hashable, Codable, Sendable {
    /// The person's natural-language search query.
    case searchQuery(String)
    /// A vague request, or none at all ("Play something").
    case unspecified
    /// URLs of matching video content.
    case url([URL])
  }

  /// The search criteria for the video request.
  public var criteria: Criteria

  /// Creates a video search with a person's search criteria.
  public init(criteria: Criteria) {
    self.criteria = criteria
  }
}

// MARK: - App Intents

@available(iOS 27.0, *)
extension AudioSearch: _IntentValue, PersistentlyIdentifiable, DisplayRepresentable {
  public typealias ValueType = AudioSearch
  public typealias UnwrappedType = AudioSearch
  public typealias Specification = EmptyResolverSpecification<AudioSearch>
  public static let defaultResolverSpecification = EmptyResolverSpecification<AudioSearch>()

  public static var typeDisplayRepresentation: TypeDisplayRepresentation {
    TypeDisplayRepresentation(name: "Audio Search")
  }

  public var displayRepresentation: DisplayRepresentation {
    DisplayRepresentation(title: LocalizedStringResource(stringLiteral: criteria._title))
  }
}

@available(iOS 27.0, *)
extension VideoSearch: _IntentValue, PersistentlyIdentifiable, DisplayRepresentable {
  public typealias ValueType = VideoSearch
  public typealias UnwrappedType = VideoSearch
  public typealias Specification = EmptyResolverSpecification<VideoSearch>
  public static let defaultResolverSpecification = EmptyResolverSpecification<VideoSearch>()

  public static var typeDisplayRepresentation: TypeDisplayRepresentation {
    TypeDisplayRepresentation(name: "Video Search")
  }

  public var displayRepresentation: DisplayRepresentation {
    DisplayRepresentation(title: LocalizedStringResource(stringLiteral: criteria._title))
  }
}

@available(iOS 27.0, *)
extension AudioSearch.Criteria {
  internal var _title: String {
    switch self {
    case .searchQuery(let query): return query
    case .unspecified: return ""
    case .url(let urls): return urls.map(\.absoluteString).joined(separator: ", ")
    }
  }
}

@available(iOS 27.0, *)
extension VideoSearch.Criteria {
  internal var _title: String {
    switch self {
    case .searchQuery(let query): return query
    case .unspecified: return ""
    case .url(let urls): return urls.map(\.absoluteString).joined(separator: ", ")
    }
  }
}
