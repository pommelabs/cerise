// MediaIntents: what Siri passes an app when someone asks it to find and
// play audio or video (iOS 27).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/mediaintents: AudioSearch,
// AudioSearch.Criteria, VideoSearch). Apps also use the framework's
// presence to tell the iOS 27 SDK apart (`canImport(MediaIntents)`, as VLC
// for iOS does). The App Intents conformances Apple lists
// (IntentValueConvertible and the display protocols) are left out: cerise
// has no Siri to deliver a search.

import Foundation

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
