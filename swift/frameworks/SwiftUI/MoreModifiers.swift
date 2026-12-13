// More of SwiftUI's modifiers and the types they take: shape styles,
// presentation, scrolling, searching, lists, menus, toolbars, text and
// fonts, symbol effects, matched geometry, edit mode, iOS 26's concentric
// rectangle and iOS 27.1's arrangement views and hinge observation.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Expo UI's SwiftUI views and
// modifiers use them. Most modifiers return the view unchanged for now.

import Foundation
import UIKit
@_exported import CoreTransferable
@_exported import Symbols
@_exported import Observation

// MARK: - Alignment

@available(iOS 13.0, *)
extension VerticalAlignment {
  public static let firstTextBaseline = VerticalAlignment(key: 3)
  public static let lastTextBaseline = VerticalAlignment(key: 4)
}

@available(iOS 16.0, *)
extension HorizontalAlignment {
  public static let listRowSeparatorLeading = HorizontalAlignment(key: 3)
  public static let listRowSeparatorTrailing = HorizontalAlignment(key: 4)
}

@available(iOS 13.0, *)
extension Alignment {
  public static let centerFirstTextBaseline = Alignment(horizontal: .center, vertical: .firstTextBaseline)
  public static let centerLastTextBaseline = Alignment(horizontal: .center, vertical: .lastTextBaseline)
  public static let leadingFirstTextBaseline = Alignment(horizontal: .leading, vertical: .firstTextBaseline)
  public static let leadingLastTextBaseline = Alignment(horizontal: .leading, vertical: .lastTextBaseline)
  public static let trailingFirstTextBaseline = Alignment(horizontal: .trailing, vertical: .firstTextBaseline)
  public static let trailingLastTextBaseline = Alignment(horizontal: .trailing, vertical: .lastTextBaseline)
}

// MARK: - Animation

@available(iOS 13.0, *)
extension Animation {
  @_disfavoredOverload
  public static func spring(duration: TimeInterval = 0.5, bounce: Double = 0, blendDuration: Double = 0) -> Animation {
    spring(response: duration, dampingFraction: 1 - bounce, blendDuration: blendDuration)
  }

  public static func spring(blendDuration: Double) -> Animation {
    spring(response: 0.55, dampingFraction: 0.825, blendDuration: blendDuration)
  }

  public static func interpolatingSpring(
    mass: Double = 1.0, stiffness: Double, damping: Double, initialVelocity: Double = 0.0
  ) -> Animation {
    let response = 2 * Double.pi * (mass / stiffness).squareRoot()
    let fraction = damping / (2 * (stiffness * mass).squareRoot())
    return spring(response: response, dampingFraction: fraction)
  }

  public static func interpolatingSpring(
    duration: TimeInterval = 0.5, bounce: Double = 0.0, initialVelocity: Double = 0.0
  ) -> Animation {
    spring(response: duration, dampingFraction: 1 - bounce)
  }

  public static var interpolatingSpring: Animation { interpolatingSpring() }
}

// MARK: - Shape styles

/// A type-erased shape style.
@available(iOS 15.0, *)
public struct AnyShapeStyle: ShapeStyle {
  internal var _style: any ShapeStyle
  public init<S: ShapeStyle>(_ style: S) { _style = style }
}

@available(iOS 16.0, *)
extension HierarchicalShapeStyle {
  public static let quinary = HierarchicalShapeStyle(level: 4)
}

@available(iOS 15.0, *)
extension Material {
  public static var bar: Material { Material(_thickness: 2) }
}

@available(iOS 17.0, *)
extension ContainerBackgroundPlacement {
  public static var navigation: ContainerBackgroundPlacement { ContainerBackgroundPlacement(_id: 100) }
  @available(iOS 18.0, *)
  public static var navigationSplitView: ContainerBackgroundPlacement { ContainerBackgroundPlacement(_id: 101) }
}

@available(iOS 14.0, *)
extension ContainerRelativeShape: InsettableShape {
  public func inset(by amount: CGFloat) -> some InsettableShape { self }
}

// MARK: - Fonts and text

@available(iOS 14.0, *)
extension Font {
  /// A line spacing adjustment.
  public enum Leading: Hashable, Sendable {
    case standard
    case tight
    case loose
  }

  public func smallCaps() -> Font { self }
  public func lowercaseSmallCaps() -> Font { self }
  public func uppercaseSmallCaps() -> Font { self }
  public func leading(_ leading: Leading) -> Font { self }
}

@available(iOS 13.0, *)
extension Text {
  /// A predefined style used to display a date.
  public struct DateStyle: Sendable {
    internal let _id: Int
    public static let time = DateStyle(_id: 0)
    public static let date = DateStyle(_id: 1)
    public static let relative = DateStyle(_id: 2)
    public static let offset = DateStyle(_id: 3)
    public static let timer = DateStyle(_id: 4)
  }

  public init(_ date: Date, style: DateStyle) {
    let formatter = DateFormatter()
    switch style._id {
    case 0: formatter.dateStyle = .none; formatter.timeStyle = .short
    default: formatter.dateStyle = .long; formatter.timeStyle = .none
    }
    self.init(verbatim: formatter.string(from: date))
  }

  @available(iOS 16.0, *)
  public init(timerInterval: ClosedRange<Date>, pauseTime: Date? = nil, countsDown: Bool = true, showsHours: Bool = true) {
    let seconds = Int(max(0, timerInterval.upperBound.timeIntervalSince(pauseTime ?? Date())))
    self.init(verbatim: String(format: "%d:%02d", seconds / 60, seconds % 60))
  }

  public func monospacedDigit() -> Text { self }
}

@available(iOS 13.0, *)
extension View {
  @available(iOS 15.0, *)
  nonisolated public func monospacedDigit() -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func italic(_ isActive: Bool = true) -> some View { self }
  @available(iOS 26.0, *)
  nonisolated public func lineHeight(_ lineHeight: AttributedString.LineHeight?) -> some View { self }
}

/// Represents a selection of text.
@available(iOS 18.0, *)
public struct TextSelection: Hashable {
  /// The indices of a text selection.
  public enum Indices: Hashable {
    case selection(Range<String.Index>)
    case multiSelection(RangeSet<String.Index>)
  }

  public var indices: Indices
  public var affinity: TextSelectionAffinity = .automatic
  public var isInsertion: Bool {
    if case .selection(let range) = indices { return range.isEmpty }
    return false
  }

  public init(range: Range<String.Index>) { indices = .selection(range) }
  public init(insertionPoint: String.Index) { indices = .selection(insertionPoint..<insertionPoint) }
}

/// The direction of a text selection.
@available(iOS 18.0, *)
public enum TextSelectionAffinity: Hashable, Sendable {
  case automatic
  case upstream
  case downstream
}

@available(iOS 13.0, *)
extension TextField where Label == Text {
  @available(iOS 16.0, *)
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>, prompt: Text? = nil, axis: Axis) {
    self.init(title, text: text)
  }

  @available(iOS 16.0, *)
  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>, prompt: Text? = nil, axis: Axis) {
    self.init(titleKey, text: text)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>, prompt: Text?) {
    self.init(title, text: text)
  }

  @available(iOS 18.0, *)
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, text: Binding<String>, selection: Binding<TextSelection?>, prompt: Text? = nil, axis: Axis? = nil
  ) {
    self.init(title, text: text)
  }
}

@available(iOS 13.0, *)
extension SecureField where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, text: Binding<String>, prompt: Text?) {
    self.init(titleKey, text: text)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, text: Binding<String>, prompt: Text?) {
    self.init(title, text: text)
  }
}

/// A specification for the appearance and interaction of a text field.
@available(iOS 13.0, *)
public protocol TextFieldStyle {}

@available(iOS 13.0, *) public struct DefaultTextFieldStyle: TextFieldStyle { public init() {} }
@available(iOS 13.0, *) public struct PlainTextFieldStyle: TextFieldStyle { public init() {} }
@available(iOS 13.0, *) public struct RoundedBorderTextFieldStyle: TextFieldStyle { public init() {} }

@available(iOS 13.0, *)
extension TextFieldStyle where Self == DefaultTextFieldStyle {
  public static var automatic: DefaultTextFieldStyle { DefaultTextFieldStyle() }
}
@available(iOS 13.0, *)
extension TextFieldStyle where Self == PlainTextFieldStyle {
  public static var plain: PlainTextFieldStyle { PlainTextFieldStyle() }
}
@available(iOS 13.0, *)
extension TextFieldStyle where Self == RoundedBorderTextFieldStyle {
  public static var roundedBorder: RoundedBorderTextFieldStyle { RoundedBorderTextFieldStyle() }
}

@available(iOS 13.0, *)
extension View {
  nonisolated public func textFieldStyle<S: TextFieldStyle>(_ style: S) -> some View { self }
}

// MARK: - Images

@available(iOS 16.0, *)
extension Image {
  public init(systemName: String, variableValue: Double?) { self.init(systemName: systemName) }
  public init(_ name: String, variableValue: Double?, bundle: Bundle? = nil) { self.init(name, bundle: bundle) }
}

// MARK: - Buttons, toggles, pickers, menus and sections with images

@available(iOS 14.0, *)
extension Button where Label == SwiftUI.Label<Text, Image> {
  nonisolated public init(
    _ titleKey: LocalizedStringKey, systemImage: String, action: @escaping @MainActor () -> Void
  ) {
    self.init(action: action) { SwiftUI.Label(titleKey, systemImage: systemImage) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, systemImage: String, action: @escaping @MainActor () -> Void
  ) {
    self.init(action: action) { SwiftUI.Label(title, systemImage: systemImage) }
  }

  @available(iOS 15.0, *)
  nonisolated public init(
    _ titleKey: LocalizedStringKey, systemImage: String, role: ButtonRole?, action: @escaping @MainActor () -> Void
  ) {
    self.init(role: role, action: action) { SwiftUI.Label(titleKey, systemImage: systemImage) }
  }

  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, systemImage: String, role: ButtonRole?, action: @escaping @MainActor () -> Void
  ) {
    self.init(role: role, action: action) { SwiftUI.Label(title, systemImage: systemImage) }
  }
}

@available(iOS 26.0, *)
extension Button where Label == EmptyView {
  /// A button with a role and the system's label for it.
  nonisolated public init(role: ButtonRole, action: @escaping @MainActor () -> Void) {
    self.init(role: role, action: action) { EmptyView() }
  }
}

@available(iOS 14.0, *)
extension Toggle where Label == SwiftUI.Label<Text, Image> {
  nonisolated public init(_ titleKey: LocalizedStringKey, systemImage: String, isOn: Binding<Bool>) {
    self.init(isOn: isOn) { SwiftUI.Label(titleKey, systemImage: systemImage) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, systemImage: String, isOn: Binding<Bool>) {
    self.init(isOn: isOn) { SwiftUI.Label(title, systemImage: systemImage) }
  }
}

@available(iOS 14.0, *)
extension Picker where Label == SwiftUI.Label<Text, Image> {
  nonisolated public init(
    _ titleKey: LocalizedStringKey, systemImage: String, selection: Binding<SelectionValue>,
    @ViewBuilder content: () -> Content
  ) {
    self.init(selection: selection, content: content) { SwiftUI.Label(titleKey, systemImage: systemImage) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, systemImage: String, selection: Binding<SelectionValue>, @ViewBuilder content: () -> Content
  ) {
    self.init(selection: selection, content: content) { SwiftUI.Label(title, systemImage: systemImage) }
  }
}

@available(iOS 15.0, *)
extension Menu where Label == SwiftUI.Label<Text, Image> {
  nonisolated public init(
    _ titleKey: LocalizedStringKey, systemImage: String, @ViewBuilder content: () -> Content
  ) {
    self.init(content: content) { SwiftUI.Label(titleKey, systemImage: systemImage) }
  }

  nonisolated public init(
    _ titleKey: LocalizedStringKey, systemImage: String, @ViewBuilder content: () -> Content,
    primaryAction: @escaping () -> Void
  ) {
    self.init(content: content, label: { SwiftUI.Label(titleKey, systemImage: systemImage) },
              primaryAction: primaryAction)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, systemImage: String, @ViewBuilder content: () -> Content
  ) {
    self.init(content: content) { SwiftUI.Label(title, systemImage: systemImage) }
  }
}

@available(iOS 15.0, *)
extension Menu where Label == Text {
  nonisolated public init(
    _ titleKey: LocalizedStringKey, @ViewBuilder content: () -> Content, primaryAction: @escaping () -> Void
  ) {
    self.init(content: content, label: { Text(titleKey) }, primaryAction: primaryAction)
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, @ViewBuilder content: () -> Content, primaryAction: @escaping () -> Void
  ) {
    self.init(content: content, label: { Text(title) }, primaryAction: primaryAction)
  }
}

@available(iOS 17.0, *)
extension Section where Parent == Text, Content: View, Footer == EmptyView {
  nonisolated public init(_ titleKey: LocalizedStringKey, isExpanded: Binding<Bool>, @ViewBuilder content: () -> Content) {
    self.init(content: content, header: { Text(titleKey) }, footer: { EmptyView() })
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, isExpanded: Binding<Bool>, @ViewBuilder content: () -> Content) {
    self.init(content: content, header: { Text(title) }, footer: { EmptyView() })
  }
}

@available(iOS 17.0, *)
extension Section where Parent: View, Content: View, Footer == EmptyView {
  nonisolated public init(
    isExpanded: Binding<Bool>, @ViewBuilder content: () -> Content, @ViewBuilder header: () -> Parent
  ) {
    self.init(content: content, header: header, footer: { EmptyView() })
  }
}

@available(iOS 14.0, *)
extension ProgressView {
  @available(iOS 16.0, *)
  nonisolated public init(
    timerInterval: ClosedRange<Date>, countsDown: Bool = true, @ViewBuilder label: () -> Label
  ) where CurrentValueLabel == EmptyView {
    let total = timerInterval.upperBound.timeIntervalSince(timerInterval.lowerBound)
    let elapsed = Date().timeIntervalSince(timerInterval.lowerBound)
    _ = (total, elapsed)
    self.init(label: label)
  }
}

// MARK: - Picker, tab view and menu styles

@available(iOS 17.0, *) public struct PalettePickerStyle: PickerStyle { public init() {} }

@available(iOS 17.0, *)
extension PickerStyle where Self == PalettePickerStyle {
  public static var palette: PalettePickerStyle { PalettePickerStyle() }
}

@available(iOS 18.0, *) public struct SidebarAdaptableTabViewStyle: TabViewStyle { public init() {} }
@available(iOS 18.0, *) public struct TabBarOnlyTabViewStyle: TabViewStyle { public init() {} }

@available(iOS 18.0, *)
extension TabViewStyle where Self == SidebarAdaptableTabViewStyle {
  public static var sidebarAdaptable: SidebarAdaptableTabViewStyle { SidebarAdaptableTabViewStyle() }
}
@available(iOS 18.0, *)
extension TabViewStyle where Self == TabBarOnlyTabViewStyle {
  public static var tabBarOnly: TabBarOnlyTabViewStyle { TabBarOnlyTabViewStyle() }
}

/// A type that applies standard interaction behavior and a custom appearance
/// to all menus within a view hierarchy.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public protocol MenuStyle {
  associatedtype Body: View
  @ViewBuilder @MainActor @preconcurrency func makeBody(configuration: Configuration) -> Body
  typealias Configuration = MenuStyleConfiguration
}

/// A menu's label and content, which a menu style lays out.
@available(iOS 14.0, *)
public struct MenuStyleConfiguration {
  /// The menu's label.
  public struct Label: View {
    internal var view: AnyView
    public var body: some View { view }
  }
  /// The menu's content.
  public struct Content: View {
    internal var view: AnyView
    public var body: some View { view }
  }
  internal var label: Label
  internal var content: Content
}

@available(iOS 14.0, *)
extension Menu where Label == MenuStyleConfiguration.Label, Content == MenuStyleConfiguration.Content {
  /// A menu with the label and content of a style's configuration.
  nonisolated public init(_ configuration: MenuStyleConfiguration) {
    self.init(content: { configuration.content }, label: { configuration.label })
  }
}

@available(iOS 14.0, *) public struct DefaultMenuStyle: MenuStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View { Menu(configuration) }
}
@available(iOS 16.0, *) public struct ButtonMenuStyle: MenuStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View { Menu(configuration) }
}

@available(iOS 14.0, *)
extension MenuStyle where Self == DefaultMenuStyle {
  public static var automatic: DefaultMenuStyle { DefaultMenuStyle() }
}
@available(iOS 16.0, *)
extension MenuStyle where Self == ButtonMenuStyle {
  public static var button: ButtonMenuStyle { ButtonMenuStyle() }
}

/// The order in which a menu presents its content.
@available(iOS 16.0, *)
public struct MenuOrder: Equatable, Hashable, Sendable {
  internal let _id: Int
  public static let automatic = MenuOrder(_id: 0)
  public static let priority = MenuOrder(_id: 1)
  public static let fixed = MenuOrder(_id: 2)
}

/// The set of menu dismissal behavior options.
@available(iOS 16.4, *)
public struct MenuActionDismissBehavior: Equatable {
  internal let _id: Int
  public static let automatic = MenuActionDismissBehavior(_id: 0)
  public static let enabled = MenuActionDismissBehavior(_id: 1)
  public static let disabled = MenuActionDismissBehavior(_id: 2)
}

/// The size classes, like regular or small, that you can apply to controls.
@available(iOS 15.0, *)
public enum ControlSize: CaseIterable, Hashable, Sendable {
  public static var allCases: [ControlSize] {
    if #available(iOS 17.0, *) { return [.mini, .small, .regular, .large, .extraLarge] }
    return [.mini, .small, .regular, .large]
  }
  case mini
  case small
  case regular
  case large
  @available(iOS 17.0, *)
  case extraLarge
}

/// The prominence of a header or badge.
@available(iOS 15.0, *)
public enum Prominence: Hashable, Sendable {
  case standard
  case increased
}

/// A style for index views, like the page indicator of a paged tab view.
@available(iOS 14.0, *)
public protocol IndexViewStyle {}

/// An index view style that places a page index view over its view.
@available(iOS 14.0, *)
public struct PageIndexViewStyle: IndexViewStyle {
  /// The background style for a page index view.
  public struct BackgroundDisplayMode: Sendable {
    internal let _id: Int
    public static let automatic = BackgroundDisplayMode(_id: 0)
    public static let interactive = BackgroundDisplayMode(_id: 1)
    public static let always = BackgroundDisplayMode(_id: 2)
    public static let never = BackgroundDisplayMode(_id: 3)
  }

  internal var backgroundDisplayMode: BackgroundDisplayMode
  public init(backgroundDisplayMode: BackgroundDisplayMode = .automatic) {
    self.backgroundDisplayMode = backgroundDisplayMode
  }
}

@available(iOS 14.0, *)
extension IndexViewStyle where Self == PageIndexViewStyle {
  public static var page: PageIndexViewStyle { PageIndexViewStyle() }
  public static func page(backgroundDisplayMode: PageIndexViewStyle.BackgroundDisplayMode) -> PageIndexViewStyle {
    PageIndexViewStyle(backgroundDisplayMode: backgroundDisplayMode)
  }
}

/// A type that defines the behavior of how labels are displayed.
@available(iOS 14.0, *)
public protocol LabelStyle {
  /// The view that a style makes of a label.
  associatedtype Body: View
  /// The properties of a label.
  typealias Configuration = LabelStyleConfiguration
  /// Makes the view of a label.
  @ViewBuilder func makeBody(configuration: Self.Configuration) -> Self.Body
}

/// The title and icon of a label, given to a label style.
@available(iOS 14.0, *)
public struct LabelStyleConfiguration {
  /// The label's title.
  public struct Title: View {
    internal var view: AnyView
    public var body: some View { view }
  }
  /// The label's icon.
  public struct Icon: View {
    internal var view: AnyView
    public var body: some View { view }
  }
  /// The label's title.
  public var title: LabelStyleConfiguration.Title
  /// The label's icon.
  public var icon: LabelStyleConfiguration.Icon
}

@available(iOS 14.0, *) public struct DefaultLabelStyle: LabelStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    HStack { configuration.icon; configuration.title }
  }
}
@available(iOS 14.0, *) public struct IconOnlyLabelStyle: LabelStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View { configuration.icon }
}
@available(iOS 14.0, *) public struct TitleOnlyLabelStyle: LabelStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View { configuration.title }
}
@available(iOS 14.5, *) public struct TitleAndIconLabelStyle: LabelStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View {
    HStack { configuration.icon; configuration.title }
  }
}

@available(iOS 14.0, *)
extension LabelStyle where Self == DefaultLabelStyle {
  public static var automatic: DefaultLabelStyle { DefaultLabelStyle() }
}
@available(iOS 14.0, *)
extension LabelStyle where Self == IconOnlyLabelStyle {
  public static var iconOnly: IconOnlyLabelStyle { IconOnlyLabelStyle() }
}
@available(iOS 14.0, *)
extension LabelStyle where Self == TitleOnlyLabelStyle {
  public static var titleOnly: TitleOnlyLabelStyle { TitleOnlyLabelStyle() }
}
@available(iOS 14.5, *)
extension LabelStyle where Self == TitleAndIconLabelStyle {
  public static var titleAndIcon: TitleAndIconLabelStyle { TitleAndIconLabelStyle() }
}

/// The ways that a scrollable view can dismiss the keyboard.
@available(iOS 16.0, *)
public struct ScrollDismissesKeyboardMode: Sendable {
  internal let _id: Int
  public static var automatic: ScrollDismissesKeyboardMode { .init(_id: 0) }
  public static var immediately: ScrollDismissesKeyboardMode { .init(_id: 1) }
  public static var interactively: ScrollDismissesKeyboardMode { .init(_id: 2) }
  public static var never: ScrollDismissesKeyboardMode { .init(_id: 3) }
}

/// The spacing between sections in a list.
@available(iOS 17.0, *)
public struct ListSectionSpacing: Sendable {
  internal let _value: CGFloat?
  public static let `default` = ListSectionSpacing(_value: nil)
  public static let compact = ListSectionSpacing(_value: 8)
  public static func custom(_ spacing: CGFloat) -> ListSectionSpacing { ListSectionSpacing(_value: spacing) }
}

/// A type that defines the placement of the search field.
@available(iOS 15.0, *)
public struct SearchFieldPlacement: Sendable {
  internal let _id: Int
  public static let automatic = SearchFieldPlacement(_id: 0)
  public static let toolbar = SearchFieldPlacement(_id: 1)
  public static let sidebar = SearchFieldPlacement(_id: 2)
  public static let navigationBarDrawer = SearchFieldPlacement(_id: 3)
  @available(iOS 26.0, *)
  public static let toolbarPrincipal = SearchFieldPlacement(_id: 4)

  /// When the navigation bar drawer shows the search field.
  public struct NavigationBarDrawerDisplayMode: Sendable {
    internal let _id: Int
    public static let automatic = NavigationBarDrawerDisplayMode(_id: 0)
    public static let always = NavigationBarDrawerDisplayMode(_id: 1)
  }

  public static func navigationBarDrawer(displayMode: NavigationBarDrawerDisplayMode) -> SearchFieldPlacement {
    SearchFieldPlacement(_id: 3)
  }
}

/// The behavior of a search field in a toolbar.
@available(iOS 26.0, *)
public struct SearchToolbarBehavior: Sendable {
  internal let _id: Int
  public static var automatic: SearchToolbarBehavior { .init(_id: 0) }
  public static var minimize: SearchToolbarBehavior { .init(_id: 1) }
}

/// A type that defines the display mode of a toolbar title.
@available(iOS 17.0, *)
public struct ToolbarTitleDisplayMode: Sendable {
  internal let _id: Int
  public static var automatic: ToolbarTitleDisplayMode { .init(_id: 0) }
  public static var large: ToolbarTitleDisplayMode { .init(_id: 1) }
  public static var inlineLarge: ToolbarTitleDisplayMode { .init(_id: 2) }
  public static var inline: ToolbarTitleDisplayMode { .init(_id: 3) }
}

/// The visibility priority of a toolbar item.
@available(iOS 26.0, *)
public struct ToolbarItemVisibilityPriority: Hashable, Sendable {
  internal let _value: Double
  public static let low = ToolbarItemVisibilityPriority(_value: -1)
  public static let automatic = ToolbarItemVisibilityPriority(_value: 0)
  public static let high = ToolbarItemVisibilityPriority(_value: 1)
}

@available(iOS 14.0, *)
extension ToolbarItemPlacement {
  @available(iOS 16.0, *)
  public static let secondaryAction = ToolbarItemPlacement(_id: 12)
  @available(iOS 26.0, *)
  public static let largeTitle = ToolbarItemPlacement(_id: 13)
  @available(iOS 26.0, *)
  public static let topBarPinnedTrailing = ToolbarItemPlacement(_id: 14)
}

// MARK: - Content shapes and container shapes

/// A kind for the content shape of a view.
@available(iOS 15.0, *)
public struct ContentShapeKinds: OptionSet, Sendable {
  public let rawValue: Int
  public init(rawValue: Int) { self.rawValue = rawValue }
  public static let interaction = ContentShapeKinds(rawValue: 1 << 0)
  public static let dragPreview = ContentShapeKinds(rawValue: 1 << 1)
  public static let contextMenuPreview = ContentShapeKinds(rawValue: 1 << 2)
  public static let hoverEffect = ContentShapeKinds(rawValue: 1 << 3)
  @available(iOS 17.0, *)
  public static let accessibility = ContentShapeKinds(rawValue: 1 << 4)
}

@available(iOS 15.0, *)
extension View {
  nonisolated public func contentShape<S: Shape>(_ kind: ContentShapeKinds, _ shape: S, eoFill: Bool = false)
    -> some View { self }
  nonisolated public func containerShape<T: InsettableShape>(_ shape: T) -> some View { self }
}

// MARK: - iOS 26: concentric rectangles

@available(iOS 26.0, *)
extension Edge {
  /// A corner of a rectangle.
  public enum Corner: Hashable, Sendable {
    case topLeading
    case topTrailing
    case bottomLeading
    case bottomTrailing

    /// How a corner of a concentric rectangle is rounded.
    public struct Style: Hashable, Sendable {
      internal let _radius: CGFloat?
      internal let _minimum: CGFloat?
      internal let _concentric: Bool

      public static func fixed(_ radius: CGFloat) -> Style {
        Style(_radius: radius, _minimum: nil, _concentric: false)
      }
      public static var concentric: Style { concentric(minimum: nil) }
      public static func concentric(minimum: Style? = nil) -> Style {
        Style(_radius: nil, _minimum: minimum?._radius, _concentric: true)
      }
    }
  }
}

/// A rectangle whose corners are concentric with its container's.
@available(iOS 26.0, *)
public struct ConcentricRectangle: Shape {
  internal var corners: [Edge.Corner.Style]

  public init(
    topLeadingCorner: Edge.Corner.Style = .concentric, topTrailingCorner: Edge.Corner.Style = .concentric,
    bottomLeadingCorner: Edge.Corner.Style = .concentric, bottomTrailingCorner: Edge.Corner.Style = .concentric
  ) {
    corners = [topLeadingCorner, topTrailingCorner, bottomLeadingCorner, bottomTrailingCorner]
  }

  public init(corners: Edge.Corner.Style = .concentric, isUniform: Bool = false) {
    self.corners = [corners, corners, corners, corners]
  }

  public func path(in rect: CGRect) -> Path {
    let radius = corners.compactMap { $0._radius ?? $0._minimum }.max() ?? 0
    return RoundedRectangle(cornerRadius: radius).path(in: rect)
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - Presentation

/// Strategies for adapting a presentation to a different size class.
@available(iOS 16.4, *)
public struct PresentationAdaptation: Sendable {
  internal let _id: Int
  public static var automatic: PresentationAdaptation { .init(_id: 0) }
  public static var none: PresentationAdaptation { .init(_id: 1) }
  public static var popover: PresentationAdaptation { .init(_id: 2) }
  public static var sheet: PresentationAdaptation { .init(_id: 3) }
  public static var fullScreenCover: PresentationAdaptation { .init(_id: 4) }
}

/// The kinds of interaction available to views behind a presentation.
@available(iOS 16.4, *)
public struct PresentationBackgroundInteraction: Sendable {
  internal let _id: Int
  internal let _detent: PresentationDetent?
  public static var automatic: PresentationBackgroundInteraction { .init(_id: 0, _detent: nil) }
  public static var enabled: PresentationBackgroundInteraction { .init(_id: 1, _detent: nil) }
  public static func enabled(upThrough detent: PresentationDetent) -> PresentationBackgroundInteraction {
    .init(_id: 1, _detent: detent)
  }
  public static var disabled: PresentationBackgroundInteraction { .init(_id: 2, _detent: nil) }
}

/// A type that defines the size of the presentation content and how the
/// presentation size adjusts to its content's size changing.
@available(iOS 18.0, *)
public protocol PresentationSizing {}

/// The presentation sizing behaviors.
@available(iOS 18.0, *)
public struct _PresentationSizing: PresentationSizing {
  internal let _id: Int
  internal var _fittedHorizontal = false
  internal var _fittedVertical = false
}

@available(iOS 18.0, *)
public typealias AutomaticPresentationSizing = _PresentationSizing
@available(iOS 18.0, *)
public typealias FittedPresentationSizing = _PresentationSizing
@available(iOS 18.0, *)
public typealias FormPresentationSizing = _PresentationSizing
@available(iOS 18.0, *)
public typealias PagePresentationSizing = _PresentationSizing

@available(iOS 18.0, *)
extension PresentationSizing where Self == _PresentationSizing {
  public static var automatic: _PresentationSizing { _PresentationSizing(_id: 0) }
  public static var fitted: _PresentationSizing { _PresentationSizing(_id: 1) }
  public static var form: _PresentationSizing { _PresentationSizing(_id: 2) }
  public static var page: _PresentationSizing { _PresentationSizing(_id: 3) }
}

@available(iOS 18.0, *)
extension PresentationSizing {
  public func fitted(horizontal: Bool, vertical: Bool) -> some PresentationSizing {
    var s = (self as? _PresentationSizing) ?? _PresentationSizing(_id: 0)
    s._fittedHorizontal = horizontal
    s._fittedVertical = vertical
    return s
  }
  public func sticky(horizontal: Bool = false, vertical: Bool = false) -> some PresentationSizing { self }
}

@available(iOS 13.0, *)
extension View {
  @available(iOS 16.0, *)
  nonisolated public func presentationDetents(_ detents: Set<PresentationDetent>, selection: Binding<PresentationDetent>)
    -> some View { self }
  @available(iOS 16.4, *)
  nonisolated public func presentationCornerRadius(_ cornerRadius: CGFloat?) -> some View { self }
  @available(iOS 16.4, *)
  nonisolated public func presentationBackgroundInteraction(_ interaction: PresentationBackgroundInteraction)
    -> some View { self }
  @available(iOS 16.4, *)
  nonisolated public func presentationCompactAdaptation(_ adaptation: PresentationAdaptation) -> some View { self }
  @available(iOS 16.4, *)
  nonisolated public func presentationCompactAdaptation(
    horizontal horizontalAdaptation: PresentationAdaptation, vertical verticalAdaptation: PresentationAdaptation
  ) -> some View { self }
  @available(iOS 16.4, *)
  nonisolated public func presentationBackground<S: ShapeStyle>(_ style: S) -> some View { self }
  @available(iOS 16.4, *)
  nonisolated public func presentationBackground<V: View>(
    alignment: Alignment = .center, @ViewBuilder content: () -> V
  ) -> some View { self }
  @available(iOS 18.0, *)
  nonisolated public func presentationSizing<S: PresentationSizing>(_ sizing: S) -> some View { self }

  // Available from iOS 13, as Apple's documentation lists it, though it
  // came with iOS 18's SDK: apps built for older iOS pass an optional edge.
  nonisolated public func popover<Content: View>(
    isPresented: Binding<Bool>, attachmentAnchor: PopoverAttachmentAnchor = .rect(.bounds),
    arrowEdge: Edge? = nil, @ViewBuilder content: @escaping () -> Content
  ) -> some View { self }

  @available(iOS 15.0, *)
  nonisolated public func confirmationDialog<A: View, M: View>(
    _ titleKey: LocalizedStringKey, isPresented: Binding<Bool>, titleVisibility: Visibility = .automatic,
    @ViewBuilder actions: () -> A, @ViewBuilder message: () -> M
  ) -> some View { self }

  @available(iOS 15.0, *)
  nonisolated public func confirmationDialog<A: View, T>(
    _ titleKey: LocalizedStringKey, isPresented: Binding<Bool>, titleVisibility: Visibility = .automatic,
    presenting data: T?, @ViewBuilder actions: (T) -> A
  ) -> some View { self }

  @available(iOS 15.0, *)
  nonisolated public func confirmationDialog<A: View, M: View, T>(
    _ titleKey: LocalizedStringKey, isPresented: Binding<Bool>, titleVisibility: Visibility = .automatic,
    presenting data: T?, @ViewBuilder actions: (T) -> A, @ViewBuilder message: (T) -> M
  ) -> some View { self }

  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public func confirmationDialog<S: StringProtocol, A: View, T>(
    _ title: S, isPresented: Binding<Bool>, titleVisibility: Visibility = .automatic,
    presenting data: T?, @ViewBuilder actions: (T) -> A
  ) -> some View { self }

  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public func confirmationDialog<S: StringProtocol, A: View, M: View, T>(
    _ title: S, isPresented: Binding<Bool>, titleVisibility: Visibility = .automatic,
    presenting data: T?, @ViewBuilder actions: (T) -> A, @ViewBuilder message: (T) -> M
  ) -> some View { self }

  @available(iOS 15.0, *)
  nonisolated public func alert<A: View, T>(
    _ titleKey: LocalizedStringKey, isPresented: Binding<Bool>, presenting data: T?,
    @ViewBuilder actions: (T) -> A
  ) -> some View { self }

  @available(iOS 15.0, *)
  nonisolated public func alert<A: View, M: View, T>(
    _ titleKey: LocalizedStringKey, isPresented: Binding<Bool>, presenting data: T?,
    @ViewBuilder actions: (T) -> A, @ViewBuilder message: (T) -> M
  ) -> some View { self }

  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public func confirmationDialog<S: StringProtocol, A: View>(
    _ title: S, isPresented: Binding<Bool>, titleVisibility: Visibility = .automatic, @ViewBuilder actions: () -> A
  ) -> some View { self }

  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public func confirmationDialog<S: StringProtocol, A: View, M: View>(
    _ title: S, isPresented: Binding<Bool>, titleVisibility: Visibility = .automatic,
    @ViewBuilder actions: () -> A, @ViewBuilder message: () -> M
  ) -> some View { self }

  @available(iOS 16.0, *)
  nonisolated public func contextMenu<M: View, P: View>(
    @ViewBuilder menuItems: () -> M, @ViewBuilder preview: () -> P
  ) -> some View { self }
}

// MARK: - Scrolling

/// A type that defines the semantic role of a view's scroll anchor.
@available(iOS 18.0, *)
public struct ScrollAnchorRole: Hashable, Sendable {
  internal let _id: Int
  public static var initialOffset: ScrollAnchorRole { .init(_id: 0) }
  public static var sizeChanges: ScrollAnchorRole { .init(_id: 1) }
  public static var alignment: ScrollAnchorRole { .init(_id: 2) }
}

/// A type that defines the geometry of a scroll view.
@available(iOS 18.0, *)
public struct ScrollGeometry: Equatable, Sendable {
  public var contentOffset: CGPoint
  public var contentSize: CGSize
  public var contentInsets: EdgeInsets
  public var containerSize: CGSize
  public var visibleRect: CGRect { CGRect(origin: contentOffset, size: containerSize) }
  public var bounds: CGRect { CGRect(origin: contentOffset, size: containerSize) }

  public init(contentOffset: CGPoint, contentSize: CGSize, contentInsets: EdgeInsets, containerSize: CGSize) {
    self.contentOffset = contentOffset
    self.contentSize = contentSize
    self.contentInsets = contentInsets
    self.containerSize = containerSize
  }
}

/// A type that describes the state of a scroll gesture of a scrollable view.
@available(iOS 18.0, *)
public enum ScrollPhase: Equatable, Sendable {
  case idle
  case tracking
  case interacting
  case decelerating
  case animating

  public var isScrolling: Bool { self != .idle }
}

/// A type that provides you with more content when the phase of a scroll
/// view changes.
@available(iOS 18.0, *)
public struct ScrollPhaseChangeContext {
  public var geometry: ScrollGeometry
  public var velocity: CGVector?
}

/// A type that defines the scroll behavior of a scrollable view.
@available(iOS 17.0, *)
public protocol ScrollTargetBehavior {}

@available(iOS 17.0, *) public struct ViewAlignedScrollTargetBehavior: ScrollTargetBehavior { public init() {} }
@available(iOS 17.0, *) public struct PagingScrollTargetBehavior: ScrollTargetBehavior { public init() {} }

@available(iOS 17.0, *)
extension ScrollTargetBehavior where Self == ViewAlignedScrollTargetBehavior {
  public static var viewAligned: ViewAlignedScrollTargetBehavior { ViewAlignedScrollTargetBehavior() }
}
@available(iOS 17.0, *)
extension ScrollTargetBehavior where Self == PagingScrollTargetBehavior {
  public static var paging: PagingScrollTargetBehavior { PagingScrollTargetBehavior() }
}

@available(iOS 13.0, *)
extension View {
  @available(iOS 17.0, *)
  nonisolated public func defaultScrollAnchor(_ anchor: UnitPoint?) -> some View { self }
  @available(iOS 18.0, *)
  nonisolated public func defaultScrollAnchor(_ anchor: UnitPoint?, for role: ScrollAnchorRole) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func scrollPosition<ID: Hashable>(id: Binding<ID?>, anchor: UnitPoint? = nil) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func scrollTargetBehavior<B: ScrollTargetBehavior>(_ behavior: B) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func scrollTargetLayout(isEnabled: Bool = true) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func scrollClipDisabled(_ disabled: Bool = true) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func scrollDismissesKeyboard(_ mode: ScrollDismissesKeyboardMode) -> some View { self }
  @available(iOS 18.0, *)
  nonisolated public func onScrollGeometryChange<T: Equatable>(
    for type: T.Type, of transform: @escaping (ScrollGeometry) -> T,
    action: @escaping (_ oldValue: T, _ newValue: T) -> Void
  ) -> some View { self }
  @available(iOS 18.0, *)
  nonisolated public func onScrollPhaseChange(
    _ action: @escaping (_ oldPhase: ScrollPhase, _ newPhase: ScrollPhase) -> Void
  ) -> some View { self }
  @available(iOS 18.0, *)
  nonisolated public func onScrollPhaseChange(
    _ action: @escaping (_ oldPhase: ScrollPhase, _ newPhase: ScrollPhase, _ context: ScrollPhaseChangeContext) -> Void
  ) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func refreshable(action: @escaping @Sendable () async -> Void) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func containerRelativeFrame(_ axes: Axis.Set, alignment: Alignment = .center) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func containerRelativeFrame(
    _ axes: Axis.Set, count: Int, span: Int = 1, spacing: CGFloat, alignment: Alignment = .center
  ) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func containerRelativeFrame(
    _ axes: Axis.Set, alignment: Alignment = .center,
    _ length: @escaping (CGFloat, Axis) -> CGFloat
  ) -> some View { self }
}

// MARK: - Searching

@available(iOS 15.0, *)
extension View {
  nonisolated public func searchable(
    text: Binding<String>, placement: SearchFieldPlacement = .automatic, prompt: Text? = nil
  ) -> some View { self }
  nonisolated public func searchable(
    text: Binding<String>, placement: SearchFieldPlacement = .automatic, prompt: LocalizedStringKey
  ) -> some View { self }
  @_disfavoredOverload
  nonisolated public func searchable<S: StringProtocol>(
    text: Binding<String>, placement: SearchFieldPlacement = .automatic, prompt: S
  ) -> some View { self }
  @available(iOS 26.0, *)
  nonisolated public func searchToolbarBehavior(_ behavior: SearchToolbarBehavior) -> some View { self }
}

// MARK: - Lists, grids, menus, badges and toolbars

/// An indication whether a view is currently presented by another view.
@available(iOS 13.0, *)
public enum EditMode: Hashable, Sendable {
  case inactive
  case transient
  case active

  public var isEditing: Bool { self != .inactive }
}

private struct _EditModeKey: EnvironmentKey {
  static var defaultValue: Binding<EditMode>? { nil }
}

@available(iOS 13.0, *)
extension EnvironmentValues {
  public var editMode: Binding<EditMode>? {
    get { self[_EditModeKey.self] }
    set { self[_EditModeKey.self] = newValue }
  }
}

/// A view's edge that a swipe action appears on.
@available(iOS 13.0, *)
extension View {
  @available(iOS 15.0, *)
  nonisolated public func swipeActions<T: View>(
    edge: HorizontalEdge = .trailing, allowsFullSwipe: Bool = true, @ViewBuilder content: () -> T
  ) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func moveDisabled(_ isDisabled: Bool) -> some View { self }
  @available(iOS 16.0, *)
  nonisolated public func deleteDisabled(_ isDisabled: Bool) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func listRowSpacing(_ spacing: CGFloat?) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func listSectionSpacing(_ spacing: ListSectionSpacing) -> some View { self }
  @available(iOS 26.0, *)
  nonisolated public func listSectionMargins(_ edges: Edge.Set = .all, _ length: CGFloat?) -> some View { self }
  @available(iOS 26.0, *)
  nonisolated public func sectionIndexLabel(_ label: Text?) -> some View { self }
  @available(iOS 26.0, *)
  @_disfavoredOverload
  nonisolated public func sectionIndexLabel<S: StringProtocol>(_ label: S?) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func headerProminence(_ prominence: Prominence) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func badge(_ count: Int) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func badge(_ label: Text?) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func badge(_ key: LocalizedStringKey?) -> some View { self }
  @available(iOS 15.0, *)
  @_disfavoredOverload
  nonisolated public func badge<S: StringProtocol>(_ label: S?) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func badgeProminence(_ prominence: BadgeProminence) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func controlSize(_ controlSize: ControlSize) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.controlSize = controlSize })
  }
  @available(iOS 16.0, *)
  nonisolated public func menuOrder(_ order: MenuOrder) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func menuIndicator(_ visibility: Visibility) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func menuStyle<S: MenuStyle>(_ style: S) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.menuStyle = style })
  }
  @available(iOS 16.4, *)
  nonisolated public func menuActionDismissBehavior(_ behavior: MenuActionDismissBehavior) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func indexViewStyle<S: IndexViewStyle>(_ style: S) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func labelStyle<S: LabelStyle>(_ style: S) -> some View {
    modifier(_CeriseEnvironmentModifier { $0.labelStyle = style })
  }

  /// The external events, such as URLs to open, that this view's scene
  /// prefers and allows. cerise has one scene, which takes them all.
  @available(iOS 14.0, *)
  nonisolated public func handlesExternalEvents(preferring: Set<String>, allowing: Set<String>) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func toolbarTitleDisplayMode(_ mode: ToolbarTitleDisplayMode) -> some View { self }
  nonisolated public func tabItem<V: View>(@ViewBuilder _ label: () -> V) -> some View { self }
  @available(iOS 15.0, *)
  nonisolated public func privacySensitive(_ sensitive: Bool = true) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func invalidatableContent(_ invalidatable: Bool = true) -> some View { self }
  @available(iOS 17.0, *)
  nonisolated public func geometryGroup() -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func accessibilityInputLabels(_ inputLabels: [Text]) -> some View { self }
  @available(iOS 18.0, *)
  nonisolated public func accessibilityLabel<V: View>(@ViewBuilder content: (PlaceholderContentView<Self>) -> V)
    -> some View { self }
}

/// The prominence of a badge.
@available(iOS 17.0, *)
public struct BadgeProminence: Hashable, Sendable {
  internal let _id: Int
  public static let decreased = BadgeProminence(_id: 0)
  public static let standard = BadgeProminence(_id: 1)
  public static let increased = BadgeProminence(_id: 2)
}

// MARK: - Matched geometry

/// A dynamic property type that allows access to a namespace defined by the
/// persistent identity of the object containing the property.
@available(iOS 14.0, *)
@propertyWrapper
public struct Namespace: DynamicProperty, Sendable {
  /// A namespace's identity.
  public struct ID: Hashable, Sendable {
    internal let _id: Int
  }

  nonisolated(unsafe) private static var _next = 0
  internal let _id: ID

  public init() {
    Namespace._next += 1
    _id = ID(_id: Namespace._next)
  }

  public var wrappedValue: Namespace.ID { _id }
}

/// The properties a matched geometry effect copies.
@available(iOS 14.0, *)
public struct MatchedGeometryProperties: OptionSet, Sendable {
  public let rawValue: UInt32
  public init(rawValue: UInt32) { self.rawValue = rawValue }
  public static let position = MatchedGeometryProperties(rawValue: 1 << 0)
  public static let size = MatchedGeometryProperties(rawValue: 1 << 1)
  public static let frame: MatchedGeometryProperties = [.position, .size]
}

@available(iOS 14.0, *)
extension View {
  nonisolated public func matchedGeometryEffect<ID: Hashable>(
    id: ID, in namespace: Namespace.ID, properties: MatchedGeometryProperties = .frame,
    anchor: UnitPoint = .center, isSource: Bool = true
  ) -> some View { self }
}

// MARK: - Symbol effects

@available(iOS 17.0, *)
extension View {
  nonisolated public func symbolEffect<T: SymbolEffect & IndefiniteSymbolEffect>(
    _ effect: T, options: SymbolEffectOptions = .default, isActive: Bool = true
  ) -> some View { self }
  nonisolated public func symbolEffect<T: SymbolEffect & DiscreteSymbolEffect, U: Equatable>(
    _ effect: T, options: SymbolEffectOptions = .default, value: U
  ) -> some View { self }
  nonisolated public func symbolEffectsRemoved(_ isEnabled: Bool = true) -> some View { self }
}

@available(iOS 17.0, *)
extension ContentTransition {
  public static func symbolEffect<T: SymbolEffect & ContentTransitionSymbolEffect>(
    _ effect: T, options: SymbolEffectOptions = .default
  ) -> ContentTransition { ContentTransition(_id: 4) }
  public static var symbolEffect: ContentTransition { ContentTransition(_id: 4) }
}

// MARK: - Sharing

/// A representation of a type to display in a share preview.
@available(iOS 16.0, *)
public struct SharePreview<Image: Transferable, Icon: Transferable> {
  internal var title: Text
  internal var image: Image?
  internal var icon: Icon?

  public init(_ title: Text, image: Image, icon: Icon) {
    self.title = title
    self.image = image
    self.icon = icon
  }
}

@available(iOS 16.0, *)
extension SharePreview where Image == Never, Icon == Never {
  public init(_ title: Text) { self.title = title }
  @_disfavoredOverload
  public init<S: StringProtocol>(_ title: S) { self.title = Text(title) }
}

@available(iOS 16.0, *)
extension SharePreview where Icon == Never {
  public init(_ title: Text, image: Image) {
    self.title = title
    self.image = image
  }
  @_disfavoredOverload
  public init<S: StringProtocol>(_ title: S, image: Image) {
    self.title = Text(title)
    self.image = image
  }
}

@available(iOS 16.0, *)
extension SwiftUI.Image: Transferable {
  public static var transferRepresentation: DataRepresentation<SwiftUI.Image> {
    DataRepresentation(exportedContentType: .png) { (_: SwiftUI.Image) in Data() }
  }
}

/// A view that controls a sharing presentation.
@available(iOS 16.0, *)
public struct ShareLink<Data: RandomAccessCollection, PreviewImage: Transferable, PreviewIcon: Transferable, Label: View>: View
where Data.Element: Transferable {
  internal var items: Data
  internal var subject: Text?
  internal var message: Text?
  internal var label: Label

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 16.0, *)
extension ShareLink {
  nonisolated public init<I: Transferable>(
    item: I, subject: Text? = nil, message: Text? = nil, preview: SharePreview<PreviewImage, PreviewIcon>,
    @ViewBuilder label: () -> Label
  ) where Data == CollectionOfOne<I> {
    self.items = CollectionOfOne(item)
    self.subject = subject
    self.message = message
    self.label = label()
  }
}

@available(iOS 16.0, *)
extension ShareLink where PreviewImage == Never, PreviewIcon == Never {
  nonisolated public init<I: Transferable>(
    item: I, subject: Text? = nil, message: Text? = nil, @ViewBuilder label: () -> Label
  ) where Data == CollectionOfOne<I> {
    self.items = CollectionOfOne(item)
    self.subject = subject
    self.message = message
    self.label = label()
  }

  nonisolated public init(
    item: URL, subject: Text? = nil, message: Text? = nil, @ViewBuilder label: () -> Label
  ) where Data == CollectionOfOne<URL> {
    self.items = CollectionOfOne(item)
    self.subject = subject
    self.message = message
    self.label = label()
  }
}

@available(iOS 16.0, *)
extension ShareLink where PreviewImage == Never, PreviewIcon == Never, Label == DefaultShareLinkLabel {
  nonisolated public init<I: Transferable>(item: I, subject: Text? = nil, message: Text? = nil)
  where Data == CollectionOfOne<I> {
    self.init(item: item, subject: subject, message: message) { DefaultShareLinkLabel() }
  }

  nonisolated public init(item: URL, subject: Text? = nil, message: Text? = nil)
  where Data == CollectionOfOne<URL> {
    self.init(item: item, subject: subject, message: message) { DefaultShareLinkLabel() }
  }
}

@available(iOS 16.0, *)
extension ShareLink where Label == DefaultShareLinkLabel {
  nonisolated public init<I: Transferable>(
    item: I, subject: Text? = nil, message: Text? = nil, preview: SharePreview<PreviewImage, PreviewIcon>
  ) where Data == CollectionOfOne<I> {
    self.init(item: item, subject: subject, message: message, preview: preview) { DefaultShareLinkLabel() }
  }
}

/// The default label used for a share link.
@available(iOS 16.0, *)
public struct DefaultShareLinkLabel: View {
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

// MARK: - iOS 27.1: arrangement views

/// A view that arranges a primary view and a secondary view.
@available(iOS 27.1, *)
public struct ArrangementView<Primary: View, Secondary: View>: View {
  internal var primary: Primary
  internal var secondary: Secondary

  nonisolated public init(@ViewBuilder primary: () -> Primary, @ViewBuilder secondary: () -> Secondary) {
    self.primary = primary()
    self.secondary = secondary()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The properties of an arrangement view.
@available(iOS 27.1, *)
public struct ArrangementViewStyleConfiguration {
  public struct Primary: View {
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }
  public struct Secondary: View {
    public typealias Body = Never
    public var body: Never { _unimplemented() }
  }
  public var primary: Primary { Primary() }
  public var secondary: Secondary { Secondary() }
}

/// A type that specifies the appearance and interaction of arrangement views.
@available(iOS 27.1, *)
@MainActor @preconcurrency
public protocol ArrangementViewStyle {
  associatedtype Body: View
  typealias Configuration = ArrangementViewStyleConfiguration
  @ViewBuilder func makeBody(configuration: Configuration) -> Body
}

@available(iOS 27.1, *)
public struct AutomaticArrangementViewStyle: ArrangementViewStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View { configuration.primary }
}

@available(iOS 27.1, *)
public struct OverlayArrangementViewStyle: ArrangementViewStyle {
  internal var _axes: Axis.Set = [.horizontal, .vertical]
  public init() {}
  public func axes(_ axes: Axis.Set) -> OverlayArrangementViewStyle {
    var copy = self
    copy._axes = axes
    return copy
  }
  public func makeBody(configuration: Configuration) -> some View { configuration.primary }
}

@available(iOS 27.1, *)
public struct SplitArrangementViewStyle: ArrangementViewStyle {
  internal var _axes: Axis.Set = [.horizontal, .vertical]
  public init() {}
  public func axes(_ axes: Axis.Set) -> SplitArrangementViewStyle {
    var copy = self
    copy._axes = axes
    return copy
  }
  public func makeBody(configuration: Configuration) -> some View { configuration.primary }
}

@available(iOS 27.1, *)
extension ArrangementViewStyle where Self == AutomaticArrangementViewStyle {
  public static var automatic: AutomaticArrangementViewStyle { AutomaticArrangementViewStyle() }
}
@available(iOS 27.1, *)
extension ArrangementViewStyle where Self == OverlayArrangementViewStyle {
  public static var overlay: OverlayArrangementViewStyle { OverlayArrangementViewStyle() }
}
@available(iOS 27.1, *)
extension ArrangementViewStyle where Self == SplitArrangementViewStyle {
  public static var split: SplitArrangementViewStyle { SplitArrangementViewStyle() }
}

@available(iOS 27.1, *)
extension View {
  nonisolated public func arrangementViewStyle<S: ArrangementViewStyle>(_ style: S) -> some View { self }
  nonisolated public func overlayArrangementEdge(_ edge: HorizontalEdge?) -> some View { self }
  nonisolated public func overlayArrangementEdge(_ edge: VerticalEdge?) -> some View { self }
  nonisolated public func splitArrangementLayoutRatio(_ ratio: CGFloat?) -> some View { self }
  nonisolated public func splitArrangementLayoutRatio(
    minHorizontal: CGFloat? = nil, idealHorizontal: CGFloat? = nil, maxHorizontal: CGFloat? = nil,
    minVertical: CGFloat? = nil, idealVertical: CGFloat? = nil, maxVertical: CGFloat? = nil
  ) -> some View { self }
  nonisolated public func splitArrangementLayoutSize(
    minWidth: CGFloat? = nil, idealWidth: CGFloat? = nil, maxWidth: CGFloat? = nil,
    minHeight: CGFloat? = nil, idealHeight: CGFloat? = nil, maxHeight: CGFloat? = nil
  ) -> some View { self }
  nonisolated public func splitArrangementFixedLayoutSize(horizontal: Bool, vertical: Bool) -> some View { self }
}

// MARK: - iOS 27.1: hinges

/// A type encapsulating the state of a single hinge.
@available(iOS 27.1, *)
public struct DeviceHinge: Hashable, Sendable {
  /// The status of a hinge.
  public struct Status: Hashable, Sendable {
    internal let _id: Int
    public static var closed: Status { Status(_id: 0) }
    public static var partiallyOpen: Status { Status(_id: 1) }
    public static var fullyOpen: Status { Status(_id: 2) }
  }

  public var angle: Angle
  public var status: Status
}

/// A type describing the context of hinges on the device.
@available(iOS 27.1, *)
public struct DeviceHingeContext: Hashable, Sendable {
  /// The current hinge of the device; nil when it has none, as here.
  public var hinge: DeviceHinge? { nil }
}

@available(iOS 27.1, *)
extension View {
  nonisolated public func onHingeChange(
    isEnabled: Bool = true, _ action: @escaping (DeviceHingeContext, DeviceHingeContext) -> Void
  ) -> some View { self }
}

// MARK: - Environment, coordinate spaces, container backgrounds, glass IDs

@available(iOS 13.0, *)
private struct _CalendarKey: EnvironmentKey {
  static var defaultValue: Calendar { .current }
}

@available(iOS 13.0, *)
private struct _TimeZoneKey: EnvironmentKey {
  static var defaultValue: TimeZone { .current }
}

@available(iOS 13.0, *)
extension EnvironmentValues {
  /// The current calendar that views should use when handling dates.
  public var calendar: Calendar {
    get { self[_CalendarKey.self] }
    set { self[_CalendarKey.self] = newValue }
  }

  /// The current time zone that views should use when handling dates.
  public var timeZone: TimeZone {
    get { self[_TimeZoneKey.self] }
    set { self[_TimeZoneKey.self] = newValue }
  }
}

/// A named coordinate space.
@available(iOS 17.0, *)
public struct NamedCoordinateSpace: CoordinateSpaceProtocol, Equatable {
  internal let name: AnyHashable
  public var coordinateSpace: CoordinateSpace { .named(name) }
}

@available(iOS 17.0, *)
extension CoordinateSpaceProtocol where Self == NamedCoordinateSpace {
  /// A named coordinate space for the given name.
  public static func named(_ name: some Hashable) -> NamedCoordinateSpace {
    NamedCoordinateSpace(name: AnyHashable(name))
  }
}

@available(iOS 13.0, *)
extension View {
  /// Assigns a name to the view's coordinate space, so other code can
  /// operate on dimensions like points and sizes relative to the named space.
  @available(iOS, introduced: 13.0, deprecated: 100000.0, message: "use coordinateSpace(_:) instead")
  nonisolated public func coordinateSpace<T: Hashable>(name: T) -> some View { self }

  /// Assigns a name to the view's coordinate space.
  @available(iOS 17.0, *)
  nonisolated public func coordinateSpace(_ name: NamedCoordinateSpace) -> some View { self }

  /// Sets the container background of the enclosing container using a
  /// shape style.
  @available(iOS 17.0, *)
  nonisolated public func containerBackground<S: ShapeStyle>(_ style: S, for container: ContainerBackgroundPlacement) -> some View {
    self
  }

  /// Associates an identity value to Liquid Glass effects defined within
  /// this view.
  @available(iOS 26.0, *)
  nonisolated public func glassEffectID(_ id: (some Hashable & Sendable)?, in namespace: Namespace.ID) -> some View {
    self
  }
}

@available(iOS 27.0, *)
extension ToolbarContent {
  /// Sets the priority with which the system keeps this item visible when
  /// space is limited.
  nonisolated public func visibilityPriority(_ priority: ToolbarItemVisibilityPriority) -> some ToolbarContent { self }
}

@available(iOS 13.0, *)
extension Text {
  /// Applies a strikethrough with a pattern to the text.
  @available(iOS 16.0, *)
  public func strikethrough(_ isActive: Bool = true, pattern: Text.LineStyle.Pattern, color: Color? = nil) -> Text { self }
}

@available(iOS 14.0, *)
extension ProgressView where CurrentValueLabel == EmptyView {
  /// A bar filled to `value` out of `total`, with a label.
  nonisolated public init<V: BinaryFloatingPoint>(value: V?, total: V = 1.0, @ViewBuilder label: () -> Label) {
    self.init(label: label)
    self.fractionCompleted = value.map { Double($0 / total) }
  }
}
