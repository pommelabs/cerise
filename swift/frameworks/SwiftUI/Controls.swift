// Controls and their styles: Toggle, Picker, TextField, SecureField, Link,
// Menu, Label, button and toggle styles, button roles, and the list,
// picker, tab view, navigation view and progress view styles.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Bodies are cerise's own.

import UIKit
@_spi(Cerise) import SwiftUICore

// MARK: - Button roles and styles

@available(iOS 15.0, *)
extension Button {
  @preconcurrency
  nonisolated public init(role: ButtonRole?, action: @escaping @MainActor () -> Void, @ViewBuilder label: () -> Label) {
    self.init(action: action, label: label)
  }
}

@available(iOS 15.0, *)
extension Button where Label == Text {
  @preconcurrency
  nonisolated public init(_ titleKey: LocalizedStringKey, role: ButtonRole?, action: @escaping @MainActor () -> Void) {
    self.init(titleKey, action: action)
  }

  @_disfavoredOverload
  @preconcurrency
  nonisolated public init<S: StringProtocol>(_ title: S, role: ButtonRole? = nil, action: @escaping @MainActor () -> Void) {
    self.init(action: action) { Text(title) }
  }
}

/// The properties of a button, for a button style.
@available(iOS 13.0, *)
public struct ButtonStyleConfiguration {
  /// A view that is the button's label.
  public struct Label: View {
    internal init() {}
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }

  public let label: ButtonStyleConfiguration.Label
  public let isPressed: Bool
  @available(iOS 15.0, *)
  public var role: ButtonRole? { nil }
}

/// A type that applies standard interaction behavior and a custom
/// appearance to all buttons within a view hierarchy.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol ButtonStyle {
  associatedtype Body: View
  typealias Configuration = ButtonStyleConfiguration
  @ViewBuilder func makeBody(configuration: Self.Configuration) -> Self.Body
}

@available(iOS 13.0, *)
extension View {
  /// Sets the style for buttons within this view to a button style with a
  /// custom appearance and standard interaction behavior.
  nonisolated public func buttonStyle<S: ButtonStyle>(_ style: S) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.buttonStyle = style; $0.prominentButtons = false })
  }
}

/// A button style that doesn't style or decorate its content while idle.
@available(iOS 13.0, *)
public struct PlainButtonStyle: PrimitiveButtonStyle, _CeriseBuiltinButtonStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Button(action: configuration.trigger) { configuration.label }
  }
}

/// A button style that doesn't apply a border.
@available(iOS 13.0, *)
public struct BorderlessButtonStyle: PrimitiveButtonStyle, _CeriseBuiltinButtonStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Button(action: configuration.trigger) { configuration.label }
  }
}

/// A button style that applies standard border artwork.
@available(iOS 15.0, *)
public struct BorderedButtonStyle: PrimitiveButtonStyle, _CeriseBuiltinButtonStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Button(action: configuration.trigger) { configuration.label }
  }
}

/// The default button style.
@available(iOS 13.0, *)
public struct DefaultButtonStyle: PrimitiveButtonStyle, _CeriseBuiltinButtonStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Button(action: configuration.trigger) { configuration.label }
  }
}

/// The styles cerise draws itself, without calling `makeBody`.
protocol _CeriseBuiltinButtonStyle {}

/// The glass styles of iOS 26, drawn over glass by `_ButtonNode`.
@available(iOS 26.0, *)
public struct GlassButtonStyle: PrimitiveButtonStyle, _CeriseBuiltinButtonStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Button(action: configuration.trigger) { configuration.label }
  }
}

@available(iOS 26.0, *)
public struct GlassProminentButtonStyle: PrimitiveButtonStyle, _CeriseBuiltinButtonStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Button(action: configuration.trigger) { configuration.label }
  }
}

@available(iOS 26.0, *)
extension PrimitiveButtonStyle where Self == GlassButtonStyle {
  @_alwaysEmitIntoClient public static var glass: GlassButtonStyle { GlassButtonStyle() }
}

@available(iOS 26.0, *)
extension PrimitiveButtonStyle where Self == GlassProminentButtonStyle {
  @_alwaysEmitIntoClient public static var glassProminent: GlassProminentButtonStyle { GlassProminentButtonStyle() }
}

@available(iOS 13.0, *)
extension PrimitiveButtonStyleConfiguration.Label: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

extension PrimitiveButtonStyleConfiguration.Label: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildContent(ctx) }
}

/// A button drawn by a primitive button style's body.
@MainActor
func _primitiveStyledButtonNodes<L: View>(_ style: any PrimitiveButtonStyle, label: L,
                                          action: @escaping () -> Void, _ ctx: _BuildContext) -> [_Node] {
  let body = style.makeBody(configuration: PrimitiveButtonStyleConfiguration(role: nil, trigger: action))
  var c = ctx.child("primitive-style")
  c.env.primitiveButtonStyle = nil
  c.contents.append { _buildNodes(label, $0.child("label")) }
  return _buildNodes(any: body, c)
}

@available(iOS 13.0, *)
extension PrimitiveButtonStyle where Self == PlainButtonStyle {
  @_alwaysEmitIntoClient public static var plain: PlainButtonStyle { PlainButtonStyle() }
}

@available(iOS 13.0, *)
extension PrimitiveButtonStyle where Self == BorderlessButtonStyle {
  @_alwaysEmitIntoClient public static var borderless: BorderlessButtonStyle { BorderlessButtonStyle() }
}

@available(iOS 15.0, *)
extension PrimitiveButtonStyle where Self == BorderedButtonStyle {
  @_alwaysEmitIntoClient public static var bordered: BorderedButtonStyle { BorderedButtonStyle() }
}

@available(iOS 13.0, *)
extension PrimitiveButtonStyle where Self == DefaultButtonStyle {
  @_alwaysEmitIntoClient public static var automatic: DefaultButtonStyle { DefaultButtonStyle() }
}

// MARK: - Toggle

/// A control that toggles between on and off states.
@available(iOS 13.0, *)
public struct Toggle<Label: View>: View {
  internal var isOn: Binding<Bool>
  internal var label: Label

  nonisolated public init(isOn: Binding<Bool>, @ViewBuilder label: () -> Label) {
    self.isOn = isOn
    self.label = label()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Toggle where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, isOn: Binding<Bool>) {
    self.isOn = isOn
    self.label = Text(titleKey)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, isOn: Binding<Bool>) {
    self.isOn = isOn
    self.label = Text(title)
  }
}

/// The properties of a toggle, for a toggle style.
@available(iOS 13.0, *)
public struct ToggleStyleConfiguration {
  /// A view that is the toggle's label.
  public struct Label: View {
    internal init() {}
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }

  public let label: ToggleStyleConfiguration.Label
  @Binding public var isOn: Bool
  @available(iOS 16.0, *)
  public var isMixed: Bool { false }
}

/// The appearance and behavior of a toggle.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol ToggleStyle {
  associatedtype Body: View
  typealias Configuration = ToggleStyleConfiguration
  @ViewBuilder func makeBody(configuration: Self.Configuration) -> Self.Body
}

/// A toggle style that displays a leading label and a trailing switch.
@available(iOS 13.0, *)
public struct SwitchToggleStyle: ToggleStyle {
  internal var tint: Color?
  nonisolated public init() {}
  nonisolated public init(tint: Color) { self.tint = tint }
  public func makeBody(configuration: Configuration) -> some View {
    Toggle(isOn: configuration.$isOn) { configuration.label }
  }
}

/// The default toggle style.
@available(iOS 13.0, *)
public struct DefaultToggleStyle: ToggleStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Toggle(isOn: configuration.$isOn) { configuration.label }
  }
}

/// A toggle style that displays as a button.
@available(iOS 15.0, *)
public struct ButtonToggleStyle: ToggleStyle {
  nonisolated public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    Button { configuration.isOn.toggle() } label: { configuration.label }
  }
}

@available(iOS 13.0, *)
extension ToggleStyle where Self == SwitchToggleStyle {
  @_alwaysEmitIntoClient public static var `switch`: SwitchToggleStyle { SwitchToggleStyle() }
}

@available(iOS 13.0, *)
extension ToggleStyle where Self == DefaultToggleStyle {
  @_alwaysEmitIntoClient public static var automatic: DefaultToggleStyle { DefaultToggleStyle() }
}

@available(iOS 15.0, *)
extension ToggleStyle where Self == ButtonToggleStyle {
  @_alwaysEmitIntoClient public static var button: ButtonToggleStyle { ButtonToggleStyle() }
}

@available(iOS 13.0, *)
extension View {
  /// Sets the style for toggles in a view hierarchy.
  nonisolated public func toggleStyle<S: ToggleStyle>(_ style: S) -> some View {
    let custom = !(style is SwitchToggleStyle || style is DefaultToggleStyle)
    return modifier(_CeriseEnvironmentModifier { $0.toggleStyle = custom ? style : nil })
  }
}

// MARK: - Picker, text fields, links, menus and labels

/// A control for selecting from a set of mutually exclusive values.
@available(iOS 13.0, *)
public struct Picker<Label: View, SelectionValue: Hashable, Content: View>: View {
  internal var label: Label
  internal var selection: Binding<SelectionValue>
  internal var content: Content

  nonisolated public init(selection: Binding<SelectionValue>, @ViewBuilder content: () -> Content,
              @ViewBuilder label: () -> Label) {
    self.selection = selection
    self.content = content()
    self.label = label()
  }

  nonisolated public init(selection: Binding<SelectionValue>, label: Label, @ViewBuilder content: () -> Content) {
    self.selection = selection
    self.content = content()
    self.label = label
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Picker where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, selection: Binding<SelectionValue>,
              @ViewBuilder content: () -> Content) {
    self.selection = selection
    self.content = content()
    self.label = Text(titleKey)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, selection: Binding<SelectionValue>,
                                 @ViewBuilder content: () -> Content) {
    self.selection = selection
    self.content = content()
    self.label = Text(title)
  }
}

/// A control that displays an editable text interface.
@available(iOS 13.0, *)
public struct TextField<Label: View>: View {
  internal var text: Binding<String>
  internal var placeholder: String
  internal var secure = false
  internal var label: Label

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension TextField where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>) {
    self.text = text
    self.label = Text(titleKey)
    self.placeholder = Text(titleKey)._string
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>) {
    self.text = text
    self.label = Text(title)
    self.placeholder = String(title)
  }

  @available(iOS 15.0, *)
  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>, prompt: Text?) {
    self.init(titleKey, text: text)
  }

  @available(iOS 16.0, *)
  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>, axis: Axis) {
    self.init(titleKey, text: text)
  }

  @available(iOS 16.0, *)
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>, axis: Axis) {
    self.init(title, text: text)
  }

  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>,
              onEditingChanged: @escaping (Bool) -> Void, onCommit: @escaping () -> Void = {}) {
    self.init(titleKey, text: text)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>,
                                 onEditingChanged: @escaping (Bool) -> Void,
                                 onCommit: @escaping () -> Void = {}) {
    self.init(title, text: text)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>, onCommit: @escaping () -> Void) {
    self.init(title, text: text)
  }

  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>, onCommit: @escaping () -> Void) {
    self.init(titleKey, text: text)
  }
}

@available(iOS 15.0, *)
extension TextField {
  nonisolated public init(text: Binding<String>, prompt: Text? = nil, @ViewBuilder label: () -> Label) {
    self.text = text
    self.label = label()
    self.placeholder = prompt?._string ?? ""
  }
}

/// A control into which people securely enter private text.
@available(iOS 13.0, *)
public struct SecureField<Label: View>: View {
  internal var field: TextField<Label>

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension SecureField where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>) {
    field = TextField(titleKey, text: text)
    field.secure = true
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>) {
    field = TextField(title, text: text)
    field.secure = true
  }
}

/// A control for navigating to a URL.
@available(iOS 14.0, *)
public struct Link<Label: View>: View {
  internal var destination: URL
  internal var label: Label

  nonisolated public init(destination: URL, @ViewBuilder label: () -> Label) {
    self.destination = destination
    self.label = label()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension Link where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, destination: URL) {
    self.destination = destination
    self.label = Text(titleKey)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, destination: URL) {
    self.destination = destination
    self.label = Text(title)
  }
}

/// A control for presenting a menu of actions.
@available(iOS 14.0, *)
public struct Menu<Label: View, Content: View>: View {
  internal var label: Label
  internal var content: Content

  nonisolated public init(@ViewBuilder content: () -> Content, @ViewBuilder label: () -> Label) {
    self.content = content()
    self.label = label()
  }

  nonisolated public init(@ViewBuilder content: () -> Content, @ViewBuilder label: () -> Label,
              primaryAction: @escaping () -> Void) {
    self.content = content()
    self.label = label()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension Menu where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, @ViewBuilder content: () -> Content) {
    self.content = content()
    self.label = Text(titleKey)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, @ViewBuilder content: () -> Content) {
    self.content = content()
    self.label = Text(title)
  }
}

/// A standard label for user interface items, consisting of an icon with
/// a title.
@available(iOS 14.0, *)
public struct Label<Title: View, Icon: View>: View {
  internal var title: Title
  internal var icon: Icon

  nonisolated public init(@ViewBuilder title: () -> Title, @ViewBuilder icon: () -> Icon) {
    self.title = title()
    self.icon = icon()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension Label where Title == Text, Icon == Image {
  nonisolated public init(_ titleKey: LocalizedStringKey, image name: String) {
    self.title = Text(titleKey)
    self.icon = Image(name)
  }

  nonisolated public init(_ titleKey: LocalizedStringKey, systemImage name: String) {
    self.title = Text(titleKey)
    self.icon = Image(systemName: name)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, image name: String) {
    self.title = Text(title)
    self.icon = Image(name)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, systemImage name: String) {
    self.title = Text(title)
    self.icon = Image(systemName: name)
  }
}

// MARK: - Container styles

/// A protocol that describes the behavior and appearance of a list.
@available(iOS 13.0, *)
public protocol ListStyle {}

@available(iOS 13.0, *) public struct DefaultListStyle: ListStyle { public init() {} }
@available(iOS 13.0, *) public struct PlainListStyle: ListStyle { public init() {} }
@available(iOS 13.0, *) public struct GroupedListStyle: ListStyle { public init() {} }
@available(iOS 14.0, *) public struct InsetListStyle: ListStyle { public init() {} }
@available(iOS 14.0, *) public struct InsetGroupedListStyle: ListStyle { public init() {} }
@available(iOS 14.0, *) public struct SidebarListStyle: ListStyle { public init() {} }

@available(iOS 13.0, *)
extension ListStyle where Self == DefaultListStyle {
  @_alwaysEmitIntoClient public static var automatic: DefaultListStyle { DefaultListStyle() }
}
@available(iOS 13.0, *)
extension ListStyle where Self == PlainListStyle {
  @_alwaysEmitIntoClient public static var plain: PlainListStyle { PlainListStyle() }
}
@available(iOS 13.0, *)
extension ListStyle where Self == GroupedListStyle {
  @_alwaysEmitIntoClient public static var grouped: GroupedListStyle { GroupedListStyle() }
}
@available(iOS 14.0, *)
extension ListStyle where Self == InsetListStyle {
  @_alwaysEmitIntoClient public static var inset: InsetListStyle { InsetListStyle() }
}
@available(iOS 14.0, *)
extension ListStyle where Self == InsetGroupedListStyle {
  @_alwaysEmitIntoClient public static var insetGrouped: InsetGroupedListStyle { InsetGroupedListStyle() }
}
@available(iOS 14.0, *)
extension ListStyle where Self == SidebarListStyle {
  @_alwaysEmitIntoClient public static var sidebar: SidebarListStyle { SidebarListStyle() }
}

/// A type that specifies the appearance and interaction of all pickers
/// within a view hierarchy.
@available(iOS 13.0, *)
public protocol PickerStyle {}

@available(iOS 13.0, *) public struct DefaultPickerStyle: PickerStyle { public init() {} }
@available(iOS 13.0, *) public struct SegmentedPickerStyle: PickerStyle { public init() {} }
@available(iOS 13.0, *) public struct WheelPickerStyle: PickerStyle { public init() {} }
@available(iOS 14.0, *) public struct MenuPickerStyle: PickerStyle { public init() {} }
@available(iOS 14.0, *) public struct InlinePickerStyle: PickerStyle { public init() {} }
@available(iOS 16.0, *) public struct NavigationLinkPickerStyle: PickerStyle { public init() {} }

@available(iOS 13.0, *)
extension PickerStyle where Self == DefaultPickerStyle {
  @_alwaysEmitIntoClient public static var automatic: DefaultPickerStyle { DefaultPickerStyle() }
}
@available(iOS 13.0, *)
extension PickerStyle where Self == SegmentedPickerStyle {
  @_alwaysEmitIntoClient public static var segmented: SegmentedPickerStyle { SegmentedPickerStyle() }
}
@available(iOS 13.0, *)
extension PickerStyle where Self == WheelPickerStyle {
  @_alwaysEmitIntoClient public static var wheel: WheelPickerStyle { WheelPickerStyle() }
}
@available(iOS 14.0, *)
extension PickerStyle where Self == MenuPickerStyle {
  @_alwaysEmitIntoClient public static var menu: MenuPickerStyle { MenuPickerStyle() }
}
@available(iOS 14.0, *)
extension PickerStyle where Self == InlinePickerStyle {
  @_alwaysEmitIntoClient public static var inline: InlinePickerStyle { InlinePickerStyle() }
}
@available(iOS 16.0, *)
extension PickerStyle where Self == NavigationLinkPickerStyle {
  @_alwaysEmitIntoClient public static var navigationLink: NavigationLinkPickerStyle { NavigationLinkPickerStyle() }
}

/// A specification for the appearance and interaction of a tab view.
@available(iOS 14.0, *)
public protocol TabViewStyle {}

/// The default tab view style.
@available(iOS 14.0, *)
public struct DefaultTabViewStyle: TabViewStyle { public init() {} }

/// A tab view style that implements a paged scrolling tab view.
@available(iOS 14.0, *)
public struct PageTabViewStyle: TabViewStyle {
  /// When the page index is shown.
  public struct IndexDisplayMode: Sendable {
    internal let _id: Int
    public static let automatic = IndexDisplayMode(_id: 0)
    public static let always = IndexDisplayMode(_id: 1)
    public static let never = IndexDisplayMode(_id: 2)
  }
  nonisolated public init(indexDisplayMode: IndexDisplayMode = .automatic) {}
}

@available(iOS 14.0, *)
extension TabViewStyle where Self == DefaultTabViewStyle {
  @_alwaysEmitIntoClient public static var automatic: DefaultTabViewStyle { DefaultTabViewStyle() }
}
@available(iOS 14.0, *)
extension TabViewStyle where Self == PageTabViewStyle {
  @_alwaysEmitIntoClient public static var page: PageTabViewStyle { PageTabViewStyle() }
  @_alwaysEmitIntoClient
  public static func page(indexDisplayMode: PageTabViewStyle.IndexDisplayMode) -> PageTabViewStyle {
    PageTabViewStyle(indexDisplayMode: indexDisplayMode)
  }
}

/// A specification for the appearance and interaction of a navigation
/// view.
@available(iOS 13.0, *)
public protocol NavigationViewStyle {}

@available(iOS 13.0, *) public struct DefaultNavigationViewStyle: NavigationViewStyle { public init() {} }
@available(iOS 13.0, *) public struct StackNavigationViewStyle: NavigationViewStyle { public init() {} }

@available(iOS 13.0, *)
extension NavigationViewStyle where Self == DefaultNavigationViewStyle {
  @_alwaysEmitIntoClient public static var automatic: DefaultNavigationViewStyle { DefaultNavigationViewStyle() }
}
@available(iOS 13.0, *)
extension NavigationViewStyle where Self == StackNavigationViewStyle {
  @_alwaysEmitIntoClient public static var stack: StackNavigationViewStyle { StackNavigationViewStyle() }
}

/// A type that applies standard interaction behavior to all progress
/// views within a view hierarchy.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public protocol ProgressViewStyle {
  associatedtype Body: View
  typealias Configuration = ProgressViewStyleConfiguration
  @ViewBuilder func makeBody(configuration: Self.Configuration) -> Self.Body
}

/// The properties of a progress view, for a progress view style.
@available(iOS 14.0, *)
public struct ProgressViewStyleConfiguration {
  /// A view that describes the task the progress view shows.
  public struct Label: View {
    internal init() {}
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }

  /// A view that describes the progress made so far.
  public struct CurrentValueLabel: View {
    internal init() {}
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }

  /// How much of the task is done, from 0 to 1, or nil when that isn't
  /// known.
  public let fractionCompleted: Double?
  public var label: ProgressViewStyleConfiguration.Label? { nil }
  public var currentValueLabel: ProgressViewStyleConfiguration.CurrentValueLabel? { nil }
}

@available(iOS 14.0, *)
extension ProgressView where Label == ProgressViewStyleConfiguration.Label,
  CurrentValueLabel == ProgressViewStyleConfiguration.CurrentValueLabel {
  /// A progress view with a style's configuration, for building a style on
  /// top of another.
  nonisolated public init(_ configuration: ProgressViewStyleConfiguration) {
    self.fractionCompleted = configuration.fractionCompleted
  }
}

@available(iOS 14.0, *) public struct DefaultProgressViewStyle: ProgressViewStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View { ProgressView(configuration) }
}
@available(iOS 14.0, *) public struct LinearProgressViewStyle: ProgressViewStyle {
  nonisolated public init() {}
  nonisolated public init(tint: Color) {}
  public func makeBody(configuration: Configuration) -> some View { ProgressView(configuration) }
}
@available(iOS 14.0, *) public struct CircularProgressViewStyle: ProgressViewStyle {
  nonisolated public init() {}
  nonisolated public init(tint: Color) {}
  public func makeBody(configuration: Configuration) -> some View { ProgressView(configuration) }
}

@available(iOS 14.0, *)
extension ProgressViewStyle where Self == DefaultProgressViewStyle {
  @_alwaysEmitIntoClient public static var automatic: DefaultProgressViewStyle { DefaultProgressViewStyle() }
}
@available(iOS 14.0, *)
extension ProgressViewStyle where Self == LinearProgressViewStyle {
  @_alwaysEmitIntoClient public static var linear: LinearProgressViewStyle { LinearProgressViewStyle() }
}
@available(iOS 14.0, *)
extension ProgressViewStyle where Self == CircularProgressViewStyle {
  @_alwaysEmitIntoClient public static var circular: CircularProgressViewStyle { CircularProgressViewStyle() }
}

@available(iOS 13.0, *)
extension View {
  /// Sets the style for lists within this view.
  nonisolated public func listStyle<S: ListStyle>(_ style: S) -> some View { self }
  /// Sets the style for pickers within this view.
  nonisolated public func pickerStyle<S: PickerStyle>(_ style: S) -> some View { self }
  /// Sets the style for the tab view within the current environment.
  @available(iOS 14.0, *)
  nonisolated public func tabViewStyle<S: TabViewStyle>(_ style: S) -> some View { self }
  /// Sets the style for navigation views within this view.
  nonisolated public func navigationViewStyle<S: NavigationViewStyle>(_ style: S) -> some View { self }
  /// Sets the style for progress views in this view.
  @available(iOS 14.0, *)
  nonisolated public func progressViewStyle<S: ProgressViewStyle>(_ style: S) -> some View { self }
}

// MARK: - Building

@available(iOS 13.0, *)
extension ButtonStyleConfiguration.Label: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildContent(ctx) }
}

@available(iOS 13.0, *)
extension ToggleStyleConfiguration.Label: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildContent(ctx) }
}

/// The nodes of a button's label drawn with a custom button style.
@available(iOS 13.0, *)
@MainActor
func _styledButtonNodes<L: View>(_ style: any ButtonStyle, label: L, action: @escaping () -> Void,
                                 _ ctx: _BuildContext) -> [_Node] {
  let body = style.makeBody(configuration: ButtonStyleConfiguration(label: .init(), isPressed: false))
  var c = ctx.child("style")
  c.env.buttonStyle = nil
  c.contents.append { _buildNodes(label, $0.child("label")) }
  return [_ButtonNode(label: _single(_buildNodes(any: body, c)), action: action, prominent: nil)]
}

/// A switch, which sets a binding.
@available(iOS 13.0, *)
final class _SwitchNode: _Node {
  let isOn: Binding<Bool>
  let tint: UIColor

  init(isOn: Binding<Bool>, tint: UIColor) {
    self.isOn = isOn
    self.tint = tint
  }

  // UISwitch's size on iPhone.
  override func size(_ p: _Proposal) -> CGSize { CGSize(width: 51, height: 31) }

  override func render(into host: _RenderTarget) {
    let control = _SwitchControl(frame: frame)
    control.isOn = isOn.wrappedValue
    control.onTintColor = tint
    let binding = isOn
    control.changed = { binding.wrappedValue = $0 }
    host.view.addSubview(control)
  }
}

@available(iOS 13.0, *)
final class _SwitchControl: UISwitch {
  var changed: ((Bool) -> Void)?

  override init(frame: CGRect) {
    super.init(frame: frame)
    addTarget(self, action: #selector(valueChanged), for: .valueChanged)
  }

  required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

  @objc func valueChanged() {
    changed?(isOn)
    _GraphHost.flushAll()
  }
}

/// A text field, which sets a binding.
@available(iOS 13.0, *)
final class _TextFieldNode: _Node {
  let text: Binding<String>
  let placeholder: String
  let secure: Bool
  let font: UIFont
  let color: UIColor

  init(text: Binding<String>, placeholder: String, secure: Bool, font: UIFont, color: UIColor) {
    self.text = text
    self.placeholder = placeholder
    self.secure = secure
    self.font = font
    self.color = color
  }

  override func size(_ p: _Proposal) -> CGSize {
    CGSize(width: p.width ?? 100, height: ceil(font.lineHeight) + 8)
  }

  override func render(into host: _RenderTarget) {
    let field = _TextFieldControl(frame: frame)
    field.text = text.wrappedValue
    field.placeholder = placeholder
    field.isSecureTextEntry = secure
    field.font = font
    field.textColor = color
    let binding = text
    field.changed = { binding.wrappedValue = $0 }
    host.view.addSubview(field)
  }
}

@available(iOS 13.0, *)
final class _TextFieldControl: UITextField {
  var changed: ((String) -> Void)?

  override init(frame: CGRect) {
    super.init(frame: frame)
    addTarget(self, action: #selector(editingChanged), for: .editingChanged)
  }

  required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

  @objc func editingChanged() {
    changed?(text ?? "")
  }
}

@available(iOS 13.0, *)
extension Toggle: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    if let style = ctx.env.toggleStyle {
      let body = style.makeBody(configuration: ToggleStyleConfiguration(label: .init(), isOn: isOn))
      var c = ctx.child("style")
      c.env.toggleStyle = nil
      let label = self.label
      c.contents.append { _buildNodes(label, $0.child("label")) }
      return _buildNodes(any: body, c)
    }
    let label = _buildNodes(self.label, ctx.child("label"))
    let row: [_Node] = label + [_SpacerNode(minLength: 8), _SwitchNode(isOn: isOn, tint: UIColor.systemGreen)]
    return [_StackNode(axis: .horizontal, alignment: 1, spacing: nil, children: row)]
  }
}

@available(iOS 13.0, *)
extension Picker: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _buildNodes(label, ctx.child("label")) }
}

@available(iOS 13.0, *)
extension TextField: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    [_TextFieldNode(text: text, placeholder: placeholder, secure: secure, font: ctx.env.uiFont,
                    color: ctx.env.foregroundColor)]
  }
}

@available(iOS 13.0, *)
extension SecureField: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { field._nodes(ctx) }
}

@available(iOS 14.0, *)
extension Link: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    let url = destination
    return Button(action: { UIApplication.shared.open(url) }, label: { label })._nodes(ctx)
  }
}

/// Menu styles that draw the menu as a button.
protocol _ButtonLikeMenuStyle {}

@available(iOS 16.0, *)
extension ButtonMenuStyle: _ButtonLikeMenuStyle {}
@available(iOS 14.0, *)
extension BorderlessButtonMenuStyle: _ButtonLikeMenuStyle {}

@available(iOS 14.0, *)
extension Menu: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    switch ctx.env.menuStyle {
    case is _ButtonLikeMenuStyle:
      // Drawn as a button, so the button style in the environment applies.
      var c = ctx.child("button")
      c.env.menuStyle = nil
      return _buildNodes(Button(action: {}, label: { label }), c)
    case let style? where !(style is DefaultMenuStyle):
      let configuration = MenuStyleConfiguration(
        label: .init(view: AnyView(label)), content: .init(view: AnyView(content)))
      var c = ctx.child("style")
      c.env.menuStyle = nil
      return _buildNodes(any: style.makeBody(configuration: configuration), c)
    default:
      return _buildNodes(label, ctx.child("label"))
    }
  }
}

@available(iOS 14.0, *)
extension Label: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] {
    if let style = ctx.env.labelStyle {
      let configuration = LabelStyleConfiguration(
        title: .init(view: AnyView(title)), icon: .init(view: AnyView(icon)))
      var c = ctx.child("style")
      c.env.labelStyle = nil
      return _buildNodes(any: style.makeBody(configuration: configuration), c)
    }
    return [_StackNode(axis: .horizontal, alignment: 1, spacing: nil,
                children: _buildNodes(icon, ctx.child("icon")) + _buildNodes(title, ctx.child("title")))]
  }
}
