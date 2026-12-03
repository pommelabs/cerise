// The UIKit Swift overlay: UIDocumentPickerViewController's UTType
// initializers.
//
// The Objective-C initForOpeningContentTypes: initializers take the
// Objective-C UTType class, which Swift sees as __UTType; UTType is the
// Swift struct in swift/overlays/UniformTypeIdentifiers, which doesn't
// bridge to it yet. These give Swift code the same initializers, written
// from Apple's
// UIDocumentPickerViewController documentation, over the identifier-based
// initializer. Inlined into the app, so the dylib exports nothing new.

@_exported import UIKit // Clang module
import UniformTypeIdentifiers

extension UIDocumentPickerViewController {
  /// A picker that opens documents of the given types; with `asCopy`, the
  /// app gets copies of the documents.
  @_alwaysEmitIntoClient
  public convenience init(forOpeningContentTypes contentTypes: [UTType], asCopy: Bool) {
    self.init(documentTypes: contentTypes.map { $0.identifier }, in: asCopy ? .import : .open)
  }

  /// A picker that opens documents of the given types in place.
  @_alwaysEmitIntoClient
  public convenience init(forOpeningContentTypes contentTypes: [UTType]) {
    self.init(forOpeningContentTypes: contentTypes, asCopy: false)
  }
}
