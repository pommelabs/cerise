// The UIKit Swift overlay: the Swift initializers of UIMenu, UIAction and
// UIBarButtonItem, whose arguments all have defaults. Written from Apple's
// UIKit documentation. UIMenu.h and UIAction.h mark the class factories
// these call NS_REFINED_FOR_SWIFT.
//
// All are inlined into the app (@_alwaysEmitIntoClient), so the overlay
// dylib exports no new symbols.

@_exported import UIKit // Clang module

extension UIMenu {
  /// A menu with a title, an image, options and child elements.
  @_alwaysEmitIntoClient
  public convenience init(
    title: String = "", image: UIImage? = nil, identifier: UIMenu.Identifier? = nil,
    options: UIMenu.Options = [], children: [UIMenuElement] = []
  ) {
    self.init(__title: title, image: image, identifier: identifier, options: options, children: children)
  }

  /// A menu with a subtitle and a preferred element size (iOS 16).
  @available(iOS 16.0, *)
  @_alwaysEmitIntoClient
  public convenience init(
    title: String = "", subtitle: String? = nil, image: UIImage? = nil,
    identifier: UIMenu.Identifier? = nil, options: UIMenu.Options = [],
    preferredElementSize: UIMenu.ElementSize = .large, children: [UIMenuElement] = []
  ) {
    self.init(__title: title, image: image, identifier: identifier, options: options, children: children)
    self.subtitle = subtitle
    self.preferredElementSize = preferredElementSize
  }
}

extension UIAction {
  /// An action with a title, an image and a handler.
  @_alwaysEmitIntoClient
  public convenience init(
    title: String = "", image: UIImage? = nil, identifier: UIAction.Identifier? = nil,
    discoverabilityTitle: String? = nil, attributes: UIMenuElement.Attributes = [],
    state: UIMenuElement.State = .off, handler: @escaping UIActionHandler
  ) {
    self.init(__title: title, image: image, identifier: identifier, handler: handler)
    self.discoverabilityTitle = discoverabilityTitle
    self.attributes = attributes
    self.state = state
  }

  /// An action with a subtitle (iOS 15).
  @available(iOS 15.0, *)
  @_alwaysEmitIntoClient
  public convenience init(
    title: String = "", subtitle: String? = nil, image: UIImage? = nil,
    identifier: UIAction.Identifier? = nil, discoverabilityTitle: String? = nil,
    attributes: UIMenuElement.Attributes = [], state: UIMenuElement.State = .off,
    handler: @escaping UIActionHandler
  ) {
    self.init(__title: title, image: image, identifier: identifier, handler: handler)
    self.subtitle = subtitle
    self.discoverabilityTitle = discoverabilityTitle
    self.attributes = attributes
    self.state = state
  }
}

extension UIBarButtonItem {
  /// An item with a title, an image, a primary action and a menu (iOS 14).
  @available(iOS 14.0, *)
  @_alwaysEmitIntoClient
  public convenience init(
    title: String? = nil, image: UIImage? = nil, primaryAction: UIAction? = nil, menu: UIMenu? = nil
  ) {
    self.init(primaryAction: primaryAction, menu: menu)
    if let title = title { self.title = title }
    if let image = image { self.image = image }
  }
}

extension UIContextMenuConfiguration {
  /// Makes a context menu configuration; every part is optional.
  public convenience init(identifier: (any NSCopying)? = nil,
                          previewProvider: UIContextMenuContentPreviewProvider? = nil,
                          actionProvider: UIContextMenuActionProvider? = nil) {
    self.init(__identifier: identifier, previewProvider: previewProvider, actionProvider: actionProvider)
  }
}
