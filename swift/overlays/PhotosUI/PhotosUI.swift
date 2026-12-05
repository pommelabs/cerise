// PhotosUI's Swift API: the items the photos picker returns.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/photokit/photospickeritem). cerise has
// no photo library, so an item's data never loads.

@_exported import PhotosUI // Clang module
import Foundation
@_exported import CoreTransferable

/// A photo or video picked with the photos picker.
@available(iOS 16.0, *)
public struct PhotosPickerItem: Equatable, Hashable, Sendable {
  /// The item's identifier in the photo library, when the picker was given
  /// a library.
  public let itemIdentifier: String?
  /// The types the item can be loaded as, most preferred first.
  public let supportedContentTypes: [UTType]

  /// An item for a photo library asset identifier.
  public init(itemIdentifier: String) {
    self.itemIdentifier = itemIdentifier
    self.supportedContentTypes = []
  }

  /// How a picked item's content is encoded.
  public enum EncodingDisambiguationPolicy: Equatable, Hashable, Sendable {
    case automatic
    case current
    case compatible
  }

  /// Loads the item as `type`; `nil` when the item has no such
  /// representation.
  @discardableResult
  public func loadTransferable<T: Transferable>(
    type: T.Type, completionHandler: @escaping @Sendable (Result<T?, any Error>) -> Void
  ) -> Progress {
    let progress = Progress(totalUnitCount: 1)
    completionHandler(.failure(CocoaError(.featureUnsupported)))
    return progress
  }

  /// Loads the item as `type`.
  public func loadTransferable<T: Transferable>(type: T.Type) async throws -> T? {
    throw CocoaError(.featureUnsupported)
  }
}
