// Tab and TabContent (iOS 18): the value-based TabView API.

import Foundation
@_spi(Cerise) import SwiftUICore

/// A type that provides content for programmatically selectable tabs in a
/// tab view.
@available(iOS 18.0, *)
@MainActor @preconcurrency
public protocol TabContent<TabValue> {
  associatedtype TabValue: Hashable
  associatedtype Body: TabContent
  var body: Body { get }
}

@available(iOS 18.0, *)
extension Never: TabContent {
  public typealias TabValue = Never
}

/// Tab content that is empty.
@available(iOS 18.0, *)
public struct _EmptyTabContent<TabValue: Hashable>: TabContent {
  public var body: Never { _unimplemented() }
}

/// Two or more pieces of tab content in a builder block.
@available(iOS 18.0, *)
public struct TupleTabContent<TabValue: Hashable, Value>: TabContent {
  internal var value: Value
  public var body: Never { _unimplemented() }
}

/// Tab content picked by a builder conditional.
@available(iOS 18.0, *)
public struct _ConditionalTabContent<TabValue: Hashable, TrueContent, FalseContent>: TabContent {
  internal var isTrue: Bool
  public var body: Never { _unimplemented() }
}

/// A result builder that constructs tabs for a tab view.
@available(iOS 18.0, *)
@resultBuilder
public struct TabContentBuilder<TabValue: Hashable> {
  /// The tab view content a builder produces.
  public struct Content<C: TabContent>: View where C.TabValue == TabValue {
    internal var content: C
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }

  public static func buildExpression<C: TabContent>(_ content: C) -> C where C.TabValue == TabValue { content }
  public static func buildBlock() -> _EmptyTabContent<TabValue> { _EmptyTabContent() }
  public static func buildBlock<C: TabContent>(_ content: C) -> C where C.TabValue == TabValue { content }
  public static func buildBlock<each C: TabContent>(_ content: repeat each C) -> TupleTabContent<TabValue, (repeat each C)> {
    TupleTabContent(value: (repeat each content))
  }
  public static func buildIf<C: TabContent>(_ content: C?) -> C? where C.TabValue == TabValue { content }
  public static func buildEither<T: TabContent, F: TabContent>(first: T) -> _ConditionalTabContent<TabValue, T, F> {
    _ConditionalTabContent(isTrue: true)
  }
  public static func buildEither<T: TabContent, F: TabContent>(second: F) -> _ConditionalTabContent<TabValue, T, F> {
    _ConditionalTabContent(isTrue: false)
  }
}

@available(iOS 18.0, *)
extension Optional: TabContent where Wrapped: TabContent {
  public typealias TabValue = Wrapped.TabValue
  public var body: Never { _unimplemented() }
}

/// The content and behavior of a tab in a tab view.
@available(iOS 18.0, *)
public struct Tab<Value: Hashable, Content: View, Label: View>: TabContent {
  public typealias TabValue = Value
  internal var value: Value?
  internal var content: Content
  internal var label: Label

  public var body: Never { _unimplemented() }
}

@available(iOS 18.0, *)
extension Tab where Label == SwiftUI.Label<Text, Image> {
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, systemImage: String, value: Value,
                                             @ViewBuilder content: () -> Content) {
    self.value = value
    self.content = content()
    self.label = SwiftUI.Label(title, systemImage: systemImage)
  }

  nonisolated public init(_ titleKey: LocalizedStringKey, systemImage: String, value: Value,
                          @ViewBuilder content: () -> Content) {
    self.value = value
    self.content = content()
    self.label = SwiftUI.Label(titleKey, systemImage: systemImage)
  }

  nonisolated public init(_ titleKey: LocalizedStringKey, image: String, value: Value,
                          @ViewBuilder content: () -> Content) {
    self.value = value
    self.content = content()
    self.label = SwiftUI.Label(titleKey, image: image)
  }
}

@available(iOS 18.0, *)
extension Tab {
  nonisolated public init(value: Value, @ViewBuilder content: () -> Content, @ViewBuilder label: () -> Label) {
    self.value = value
    self.content = content()
    self.label = label()
  }
}

@available(iOS 18.0, *)
extension Tab where Value == Never, Label == SwiftUI.Label<Text, Image> {
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, systemImage: String, @ViewBuilder content: () -> Content) {
    self.value = nil
    self.content = content()
    self.label = SwiftUI.Label(title, systemImage: systemImage)
  }
}

@available(iOS 18.0, *)
extension ForEach: TabContent where Content: TabContent {
  public typealias TabValue = Content.TabValue
  public var body: Never { _unimplemented() }

  nonisolated public init<V: Hashable>(_ data: Data, id: KeyPath<Data.Element, ID>,
                                       @TabContentBuilder<V> content: @escaping (Data.Element) -> Content)
    where Content.TabValue == V {
    self.init(_data: data, content: content)
  }

  nonisolated public init<V: Hashable>(_ data: Data,
                                       @TabContentBuilder<V> content: @escaping (Data.Element) -> Content)
    where ID == Data.Element.ID, Data.Element: Identifiable, Content.TabValue == V {
    self.init(_data: data, content: content)
  }
}

@available(iOS 18.0, *)
extension TabContent {
  nonisolated public func badge(_ count: Int) -> some TabContent<TabValue> { self }
  nonisolated public func badge(_ label: Text?) -> some TabContent<TabValue> { self }
  nonisolated public func badge(_ key: LocalizedStringKey?) -> some TabContent<TabValue> { self }
  nonisolated public func customizationID(_ id: String) -> some TabContent<TabValue> { self }
  nonisolated public func hidden(_ hidden: Bool = true) -> some TabContent<TabValue> { self }
  nonisolated public func disabled(_ disabled: Bool) -> some TabContent<TabValue> { self }
}

@available(iOS 18.0, *)
extension TabView {
  nonisolated public init<C: TabContent>(selection: Binding<SelectionValue>,
                                         @TabContentBuilder<SelectionValue> content: () -> C)
    where Content == TabContentBuilder<SelectionValue>.Content<C> {
    self.content = TabContentBuilder<SelectionValue>.Content(content: content())
  }

  nonisolated public init<C: TabContent>(@TabContentBuilder<Never> content: () -> C)
    where SelectionValue == Never, Content == TabContentBuilder<Never>.Content<C> {
    self.content = TabContentBuilder<Never>.Content(content: content())
  }
}
