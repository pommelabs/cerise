// SwiftUI: the widget protocols. On iOS they are SwiftUI's, and WidgetKit
// extends them (main(), configurationDisplayName(_:), ...).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/widget,
// .../widgetbundle, .../widgetconfiguration, .../widgetbundlebuilder), and
// checked against the symbols an Xcode 27.2 build of VLC's
// MediaLibraryWidget extension imports. Apps on cerise have no widgets, so
// nothing here runs: a widget extension built against cerise links Apple's
// SwiftUI on a real system.

/// The configuration and content of a widget to show on the Home Screen.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public protocol Widget {
  associatedtype Body: WidgetConfiguration
  init()
  var body: Self.Body { get }
}

/// A container used to expose multiple widgets from a single widget
/// extension.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public protocol WidgetBundle {
  associatedtype Body: Widget
  init()
  @WidgetBundleBuilder var body: Self.Body { get }
}

/// A type that describes a widget's content.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public protocol WidgetConfiguration {
  associatedtype Body: WidgetConfiguration
  var body: Self.Body { get }
}

@available(iOS 14.0, *)
extension Never: WidgetConfiguration {}

/// A custom attribute that constructs a widget bundle's body.
@available(iOS 14.0, *)
@resultBuilder
public struct WidgetBundleBuilder {
  public static func buildBlock() -> some Widget { _EmptyWidget() }

  public static func buildBlock<Content: Widget>(_ content: Content) -> some Widget { content }

  public static func buildBlock<C0: Widget, C1: Widget>(_ c0: C0, _ c1: C1) -> some Widget {
    _TupleWidget((c0, c1))
  }

  public static func buildBlock<C0: Widget, C1: Widget, C2: Widget>(_ c0: C0, _ c1: C1, _ c2: C2) -> some Widget {
    _TupleWidget((c0, c1, c2))
  }

  public static func buildBlock<C0: Widget, C1: Widget, C2: Widget, C3: Widget>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3
  ) -> some Widget {
    _TupleWidget((c0, c1, c2, c3))
  }

  public static func buildBlock<C0: Widget, C1: Widget, C2: Widget, C3: Widget, C4: Widget>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4
  ) -> some Widget {
    _TupleWidget((c0, c1, c2, c3, c4))
  }

  public static func buildBlock<C0: Widget, C1: Widget, C2: Widget, C3: Widget, C4: Widget, C5: Widget>(
    _ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5
  ) -> some Widget {
    _TupleWidget((c0, c1, c2, c3, c4, c5))
  }

  /// A widget listed under `if`, such as `if #available(iOS 17, *)`.
  public static func buildOptional<W: Widget>(_ widget: W?) -> some Widget {
    _OptionalWidget(widget)
  }

  /// A widget whose type needs a later iOS than the bundle; its type is
  /// hidden so the bundle's doesn't name it.
  public static func buildLimitedAvailability(_ widget: some Widget) -> some Widget {
    _LimitedAvailabilityWidget(widget)
  }
}

/// A widget that a bundle lists under `if`.
@available(iOS 14.0, *)
internal struct _OptionalWidget<W: Widget>: Widget {
  let widget: W?
  init(_ widget: W?) { self.widget = widget }
  init() { self.widget = nil }
  var body: Never { _unimplemented("a widget bundle's body") }
}

/// A widget of a later iOS, with its type hidden.
@available(iOS 14.0, *)
internal struct _LimitedAvailabilityWidget: Widget {
  let widget: Any?
  init(_ widget: Any) { self.widget = widget }
  init() { self.widget = nil }
  var body: Never { _unimplemented("a widget bundle's body") }
}

/// The widgets of a bundle that lists several.
@available(iOS 14.0, *)
internal struct _TupleWidget<T>: Widget {
  let value: T
  init(_ value: T) { self.value = value }
  init() { _unimplemented("a widget bundle's body") }
  var body: Never { _unimplemented("a widget bundle's body") }
}

/// The body of a bundle that lists no widgets.
@available(iOS 14.0, *)
internal struct _EmptyWidget: Widget {
  init() {}
  var body: Never { _unimplemented("a widget bundle's body") }
}
