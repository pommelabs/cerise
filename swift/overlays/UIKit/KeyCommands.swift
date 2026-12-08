// The UIKit Swift overlay: Swift-only API for key commands, trait change
// registration, reserved regions, orientations and window levels.
//
// Written for cerise from Apple's public UIKit documentation
// (UIKeyCommand.init(title:image:action:input:modifierFlags:propertyList:
// alternates:discoverabilityTitle:attributes:state:),
// UITraitChangeObservable.registerForTraitChanges(_:handler:),
// UIView.ReservedRegion, UIView.reservedRegions(kind:options:),
// UIDeviceOrientation.isLandscape and the rest, UIWindow.Level's + and -).
// Everything here only calls UIKit's own API, so it is emitted into the
// client and the overlay exports no new symbols.

import Foundation

extension UIKeyCommand {
  /// A key command; every argument but the action and input has a default.
  @available(iOS 13.0, *)
  @_alwaysEmitIntoClient
  public convenience init(
    title: String = "", image: UIImage? = nil, action: Selector, input: String,
    modifierFlags: UIKeyModifierFlags = [], propertyList: Any? = nil,
    alternates: [UICommandAlternate] = [], discoverabilityTitle: String? = nil,
    attributes: UIMenuElement.Attributes = [], state: UIMenuElement.State = .off
  ) {
    self.init(
      __title: title, image: image, action: action, input: input, modifierFlags: modifierFlags,
      propertyList: propertyList, alternates: alternates)
    self.discoverabilityTitle = discoverabilityTitle
    self.attributes = attributes
    self.state = state
  }
}

extension UICommand {
  /// A command; every argument but the action has a default.
  @_alwaysEmitIntoClient
  public convenience init(
    title: String = "", image: UIImage? = nil, action: Selector, propertyList: Any? = nil,
    alternates: [UICommandAlternate] = [], discoverabilityTitle: String? = nil,
    attributes: UIMenuElement.Attributes = [], state: UIMenuElement.State = .off
  ) {
    self.init(
      __title: title, image: image, action: action, propertyList: propertyList,
      alternates: alternates)
    self.discoverabilityTitle = discoverabilityTitle
    self.attributes = attributes
    self.state = state
  }
}

@available(iOS 17.0, *)
extension UITraitChangeObservable {
  /// Calls `handler` with the object and its previous traits whenever one
  /// of `traits` changes.
  @_alwaysEmitIntoClient
  @discardableResult
  @MainActor
  public func registerForTraitChanges<Self: UITraitEnvironment>(
    _ traits: [UITrait], handler: @escaping (Self, UITraitCollection) -> Void
  ) -> any UITraitChangeRegistration {
    return __register(forTraitChanges: traits, withHandler: { environment, previous in
      handler(environment as! Self, previous)
    })
  }
}

@available(iOS 27.1, *)
extension UIView {
  /// A part of a view that a system bar covers or divides off.
  @frozen public struct ReservedRegion: Hashable, Sendable {
    /// Whether a region covers content or divides it off.
    @frozen public struct Kind: Hashable, Sendable {
      @usableFromInline let objc: __UIViewReservedRegionKind
      @inlinable init(_ objc: __UIViewReservedRegionKind) { self.objc = objc }
      /// System bars drawn over the view's content.
      @_alwaysEmitIntoClient public static var occlusion: Kind { Kind(.occlusion()) }
      /// System bars that take space beside the view's content.
      @_alwaysEmitIntoClient public static var division: Kind { Kind(.division()) }
    }

    /// Which regions a query returns.
    @frozen public struct QueryOptions: OptionSet, Sendable {
      public let rawValue: UInt
      @_alwaysEmitIntoClient public init(rawValue: UInt) { self.rawValue = rawValue }
      /// Regions whose bars are hidden too.
      @_alwaysEmitIntoClient public static var includeInactive: QueryOptions { QueryOptions(rawValue: 1) }
    }

    public let frame: CGRect
    public let isActive: Bool
    public let kind: Kind
    public let margins: UIEdgeInsets

    @inlinable
    init(_ region: __UIViewReservedRegion) {
      frame = region.frame
      isActive = region.isActive
      kind = Kind(region.kind)
      margins = region.margins
    }

    public static func == (a: Self, b: Self) -> Bool {
      a.frame == b.frame && a.isActive == b.isActive && a.kind == b.kind
        && a.margins.top == b.margins.top && a.margins.left == b.margins.left
        && a.margins.bottom == b.margins.bottom && a.margins.right == b.margins.right
    }

    public func hash(into hasher: inout Hasher) {
      hasher.combine(frame.origin.x)
      hasher.combine(frame.origin.y)
      hasher.combine(frame.size.width)
      hasher.combine(frame.size.height)
      hasher.combine(isActive)
      hasher.combine(kind)
    }
  }

  /// The regions of `kind` that system bars reserve in this view.
  @_alwaysEmitIntoClient
  public func reservedRegions(
    kind: ReservedRegion.Kind, options: ReservedRegion.QueryOptions = []
  ) -> [ReservedRegion] {
    return __reservedRegions(
      of: kind.objc, options: __UIViewReservedRegionQueryOptions(rawValue: options.rawValue)
    ).map(ReservedRegion.init)
  }
}

extension UIDeviceOrientation {
  @_alwaysEmitIntoClient
  public var isLandscape: Bool { self == .landscapeLeft || self == .landscapeRight }
  @_alwaysEmitIntoClient
  public var isPortrait: Bool { self == .portrait || self == .portraitUpsideDown }
  @_alwaysEmitIntoClient
  public var isFlat: Bool { self == .faceUp || self == .faceDown }
  @_alwaysEmitIntoClient
  public var isValidInterfaceOrientation: Bool { isLandscape || isPortrait }
}

extension UIInterfaceOrientation {
  @_alwaysEmitIntoClient
  public var isLandscape: Bool { self == .landscapeLeft || self == .landscapeRight }
  @_alwaysEmitIntoClient
  public var isPortrait: Bool { self == .portrait || self == .portraitUpsideDown }
}

extension UIWindow.Level {
  @_alwaysEmitIntoClient
  public static func + (lhs: UIWindow.Level, rhs: CGFloat) -> UIWindow.Level {
    UIWindow.Level(rawValue: lhs.rawValue + rhs)
  }
  @_alwaysEmitIntoClient
  public static func + (lhs: CGFloat, rhs: UIWindow.Level) -> UIWindow.Level {
    UIWindow.Level(rawValue: lhs + rhs.rawValue)
  }
  @_alwaysEmitIntoClient
  public static func - (lhs: UIWindow.Level, rhs: CGFloat) -> UIWindow.Level {
    UIWindow.Level(rawValue: lhs.rawValue - rhs)
  }
}

extension UIDragDropSession {
  /// Whether the session's items can load objects of a bridged type.
  @_alwaysEmitIntoClient
  public func canLoadObjects<T: _ObjectiveCBridgeable>(ofClass: T.Type) -> Bool
  where T._ObjectiveCType: NSItemProviderReading {
    return canLoadObjects(ofClass: T._ObjectiveCType.self)
  }
}

extension UIDropSession {
  /// Loads the session's items as objects of a bridged type such as URL.
  @_alwaysEmitIntoClient
  @discardableResult
  public func loadObjects<T: _ObjectiveCBridgeable>(
    ofClass: T.Type, completion: @escaping ([T]) -> Void
  ) -> Progress where T._ObjectiveCType: NSItemProviderReading {
    return loadObjects(ofClass: T._ObjectiveCType.self) { objects in
      completion(objects.compactMap { object in
        guard let object = object as? T._ObjectiveCType else { return nil }
        var result: T? = nil
        T._forceBridgeFromObjectiveC(object, result: &result)
        return result
      })
    }
  }
}
