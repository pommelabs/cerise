// cerise: the parts of INPlayMediaIntent's Swift API added in iOS 13,
// written for cerise in the style of INPlayMediaIntent.swift: the
// initializer that takes a queue location, speed and media search, and
// playbackSpeed as Double?.

@_exported import Intents
import Foundation

#if os(iOS) || os(watchOS)
@available(iOS 13.0, watchOS 6.0, *)
extension INPlayMediaIntent {
  @nonobjc
  public convenience init(
      mediaItems: [INMediaItem]? = nil,
      mediaContainer: INMediaItem? = nil,
      playShuffled: Bool? = nil,
      playbackRepeatMode: INPlaybackRepeatMode = .unknown,
      resumePlayback: Bool? = nil,
      playbackQueueLocation: INPlaybackQueueLocation = .unknown,
      playbackSpeed: Double? = nil,
      mediaSearch: INMediaSearch? = nil
  ) {
    self.init(__mediaItems: mediaItems,
      mediaContainer: mediaContainer,
      playShuffled: playShuffled.map { NSNumber(value: $0) },
      playbackRepeatMode: playbackRepeatMode,
      resumePlayback: resumePlayback.map { NSNumber(value: $0) },
      playbackQueueLocation: playbackQueueLocation,
      playbackSpeed: playbackSpeed.map { NSNumber(value: $0) },
      mediaSearch: mediaSearch)
  }

  @nonobjc
  public final var playbackSpeed: Double? {
    return __playbackSpeed?.doubleValue
  }
}
#endif
