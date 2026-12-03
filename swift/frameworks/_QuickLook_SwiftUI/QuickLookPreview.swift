// _QuickLook_SwiftUI: SwiftUI's Quick Look modifier.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/view/quicklookpreview(_:)).
// Bodies are cerise's own: there is no Quick Look preview yet, so the
// modifiers leave the view as it is. See swift/README.md.

import Foundation
import SwiftUI

extension View {
  /// Presents a Quick Look preview of the URL, while it is non-nil.
  public func quickLookPreview(_ item: Binding<URL?>) -> some View {
    return self
  }

  /// Presents a Quick Look preview of the URLs, starting with the selected
  /// one, while it is non-nil.
  public func quickLookPreview<Items: RandomAccessCollection>(
    _ selection: Binding<Items.Element?>, in items: Items
  ) -> some View where Items.Element == URL {
    return self
  }
}
