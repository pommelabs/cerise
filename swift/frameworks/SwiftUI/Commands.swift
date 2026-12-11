// Menu commands, keyboard shortcuts and the scene environment: Commands,
// CommandGroup, KeyEquivalent, KeyboardShortcut, ScenePhase, OpenURLAction
// and OpenWindowAction.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui/commands and
// .../keyboardshortcut). iPhone apps have no menu bar: commands are kept
// for the API, and a keyboard shortcut on a button is accepted and has no
// effect yet.

import UIKit

// MARK: - Commands

/// Menu bar commands a scene adds, such as menu items for the app's
/// actions.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public protocol Commands {
  associatedtype Body: Commands
  @CommandsBuilder @MainActor @preconcurrency var body: Body { get }
}

@available(iOS 14.0, *)
extension Never: Commands {}

/// Builds commands from the statements of a closure.
@available(iOS 14.0, *)
@resultBuilder
public struct CommandsBuilder {
  public static func buildExpression<Content: Commands>(_ content: Content) -> Content { content }
  public static func buildBlock() -> EmptyCommands { EmptyCommands() }
  public static func buildBlock<C: Commands>(_ content: C) -> C { content }
  public static func buildBlock<each C: Commands>(_ content: repeat each C) -> _TupleCommands<(repeat each C)> {
    _TupleCommands(value: (repeat each content))
  }
  public static func buildOptional<C: Commands>(_ content: C?) -> _OptionalCommands<C> {
    _OptionalCommands(content: content)
  }
  public static func buildEither<T: Commands, F: Commands>(first: T) -> _ConditionalCommands<T, F> {
    _ConditionalCommands(first: first, second: nil)
  }
  public static func buildEither<T: Commands, F: Commands>(second: F) -> _ConditionalCommands<T, F> {
    _ConditionalCommands(first: nil, second: second)
  }
  public static func buildLimitedAvailability<C: Commands>(_ content: C) -> _OptionalCommands<C> {
    _OptionalCommands(content: content)
  }
}

/// No commands.
@available(iOS 14.0, *)
public struct EmptyCommands: Commands {
  nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// Several commands, from a commands builder.
@available(iOS 14.0, *)
public struct _TupleCommands<T>: Commands {
  internal var value: T
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// Commands that may be absent, from `if` in a commands builder.
@available(iOS 14.0, *)
public struct _OptionalCommands<C: Commands>: Commands {
  internal var content: C?
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// One of two commands, from `if`-`else` in a commands builder.
@available(iOS 14.0, *)
public struct _ConditionalCommands<T: Commands, F: Commands>: Commands {
  internal var first: T?
  internal var second: F?
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// Where a group of commands goes among the standard ones.
@available(iOS 14.0, *)
public struct CommandGroupPlacement: Sendable {
  internal var name: String
  public static let appInfo = CommandGroupPlacement(name: "appInfo")
  public static let appSettings = CommandGroupPlacement(name: "appSettings")
  public static let systemServices = CommandGroupPlacement(name: "systemServices")
  public static let appVisibility = CommandGroupPlacement(name: "appVisibility")
  public static let appTermination = CommandGroupPlacement(name: "appTermination")
  public static let newItem = CommandGroupPlacement(name: "newItem")
  public static let saveItem = CommandGroupPlacement(name: "saveItem")
  public static let importExport = CommandGroupPlacement(name: "importExport")
  public static let printItem = CommandGroupPlacement(name: "printItem")
  public static let undoRedo = CommandGroupPlacement(name: "undoRedo")
  public static let pasteboard = CommandGroupPlacement(name: "pasteboard")
  public static let textEditing = CommandGroupPlacement(name: "textEditing")
  public static let textFormatting = CommandGroupPlacement(name: "textFormatting")
  public static let toolbar = CommandGroupPlacement(name: "toolbar")
  public static let sidebar = CommandGroupPlacement(name: "sidebar")
  public static let windowSize = CommandGroupPlacement(name: "windowSize")
  public static let windowList = CommandGroupPlacement(name: "windowList")
  public static let singleWindowList = CommandGroupPlacement(name: "singleWindowList")
  public static let windowArrangement = CommandGroupPlacement(name: "windowArrangement")
  public static let help = CommandGroupPlacement(name: "help")
}

/// Menu items that go before, after, or in place of a standard group.
@available(iOS 14.0, *)
public struct CommandGroup<Content: View>: Commands {
  internal var placement: CommandGroupPlacement
  internal var content: Content

  nonisolated public init(before group: CommandGroupPlacement, @ViewBuilder addition: () -> Content) {
    placement = group
    content = addition()
  }
  nonisolated public init(after group: CommandGroupPlacement, @ViewBuilder addition: () -> Content) {
    placement = group
    content = addition()
  }
  nonisolated public init(replacing group: CommandGroupPlacement, @ViewBuilder addition: () -> Content) {
    placement = group
    content = addition()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A top-level menu of commands.
@available(iOS 14.0, *)
public struct CommandMenu<Content: View>: Commands {
  internal var content: Content
  nonisolated public init(_ nameKey: LocalizedStringKey, @ViewBuilder content: () -> Content) {
    self.content = content()
  }
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ name: S, @ViewBuilder content: () -> Content) {
    self.content = content()
  }
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The standard commands for showing and hiding a sidebar.
@available(iOS 14.0, *)
public struct SidebarCommands: Commands {
  nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The standard commands for a window's toolbar.
@available(iOS 14.0, *)
public struct ToolbarCommands: Commands {
  nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The standard text editing commands.
@available(iOS 14.0, *)
public struct TextEditingCommands: Commands {
  nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The standard text formatting commands.
@available(iOS 14.0, *)
public struct TextFormattingCommands: Commands {
  nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// The standard commands for an inspector.
@available(iOS 17.0, *)
public struct InspectorCommands: Commands {
  nonisolated public init() {}
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension Scene {
  /// Adds commands to the scene's menus.
  nonisolated public func commands<Content: Commands>(@CommandsBuilder content: () -> Content) -> some Scene {
    self
  }
}

// MARK: - Keyboard shortcuts

/// Keys held while another is pressed.
@available(iOS 13.0, *)
@frozen
public struct EventModifiers: OptionSet, Hashable, Sendable {
  public let rawValue: Int
  public init(rawValue: Int) { self.rawValue = rawValue }
  public static let capsLock = EventModifiers(rawValue: 1 << 0)
  public static let shift = EventModifiers(rawValue: 1 << 1)
  public static let control = EventModifiers(rawValue: 1 << 2)
  public static let option = EventModifiers(rawValue: 1 << 3)
  public static let command = EventModifiers(rawValue: 1 << 4)
  public static let numericPad = EventModifiers(rawValue: 1 << 5)
  public static let all: EventModifiers = [.capsLock, .shift, .control, .option, .command, .numericPad]
}

/// A key a keyboard shortcut uses.
@available(iOS 14.0, *)
public struct KeyEquivalent: Hashable, Sendable, ExpressibleByExtendedGraphemeClusterLiteral {
  public var character: Character
  public init(_ character: Character) { self.character = character }
  public init(extendedGraphemeClusterLiteral: Character) { self.character = extendedGraphemeClusterLiteral }

  public static let upArrow = KeyEquivalent("\u{F700}")
  public static let downArrow = KeyEquivalent("\u{F701}")
  public static let leftArrow = KeyEquivalent("\u{F702}")
  public static let rightArrow = KeyEquivalent("\u{F703}")
  public static let escape = KeyEquivalent("\u{1B}")
  public static let delete = KeyEquivalent("\u{8}")
  public static let deleteForward = KeyEquivalent("\u{F728}")
  public static let home = KeyEquivalent("\u{F729}")
  public static let end = KeyEquivalent("\u{F72B}")
  public static let pageUp = KeyEquivalent("\u{F72C}")
  public static let pageDown = KeyEquivalent("\u{F72D}")
  public static let clear = KeyEquivalent("\u{F739}")
  public static let tab = KeyEquivalent("\t")
  public static let space = KeyEquivalent(" ")
  public static let `return` = KeyEquivalent("\r")
}

/// A key and the modifiers held with it.
@available(iOS 14.0, *)
public struct KeyboardShortcut: Hashable, Sendable {
  /// Where a shortcut applies when several views have the same one.
  public struct Localization: Hashable, Sendable {
    internal var raw: Int
    public static let automatic = Localization(raw: 0)
    public static let withoutMirroring = Localization(raw: 1)
    public static let custom = Localization(raw: 2)
  }

  public var key: KeyEquivalent
  public var modifiers: EventModifiers
  public var localization: Localization

  public init(_ key: KeyEquivalent, modifiers: EventModifiers = .command) {
    self.key = key
    self.modifiers = modifiers
    self.localization = .automatic
  }
  public init(_ key: KeyEquivalent, modifiers: EventModifiers = .command, localization: Localization) {
    self.key = key
    self.modifiers = modifiers
    self.localization = localization
  }

  /// Return, for a view's default action.
  public static let defaultAction = KeyboardShortcut(.return, modifiers: [])
  /// Escape, for cancelling.
  public static let cancelAction = KeyboardShortcut(.escape, modifiers: [])
}

@available(iOS 14.0, *)
extension View {
  /// Gives a button or toggle a keyboard shortcut.
  nonisolated public func keyboardShortcut(_ key: KeyEquivalent, modifiers: EventModifiers = .command) -> some View {
    self
  }
  /// Gives a button or toggle a keyboard shortcut.
  nonisolated public func keyboardShortcut(_ shortcut: KeyboardShortcut) -> some View { self }
  /// Gives a button or toggle a keyboard shortcut, or removes it with nil.
  @available(iOS 15.4, *)
  nonisolated public func keyboardShortcut(_ shortcut: KeyboardShortcut?) -> some View { self }
  /// Gives a button or toggle a keyboard shortcut.
  @available(iOS 15.0, *)
  nonisolated public func keyboardShortcut(_ key: KeyEquivalent, modifiers: EventModifiers = .command,
                                           localization: KeyboardShortcut.Localization) -> some View { self }
}

// MARK: - The scene environment

/// Whether a scene is in the foreground and active.
@available(iOS 14.0, *)
public enum ScenePhase: Comparable, Hashable, Sendable {
  case background
  case inactive
  case active
}

/// Opens a URL: in the app if the app handles it, otherwise in the system.
@available(iOS 14.0, *)
@MainActor @preconcurrency
public struct OpenURLAction {
  /// What the handler of a URL did with it.
  public struct Result: Sendable {
    internal var kind: Int
    internal var url: URL?
    public static let handled = Result(kind: 0)
    public static let discarded = Result(kind: 1)
    public static let systemAction = Result(kind: 2)
    public static func systemAction(_ url: URL) -> Result { Result(kind: 2, url: url) }
  }

  internal var handler: ((URL) -> Result)?

  /// An action that calls `handler` with each URL.
  @available(iOS 15.0, *)
  nonisolated public init(handler: @escaping (URL) -> Result) { self.handler = handler }
  nonisolated internal init() { self.handler = nil }

  /// Opens `url`.
  public func callAsFunction(_ url: URL) {
    callAsFunction(url) { _ in }
  }

  /// Opens `url`, then calls `completion` with whether it was opened.
  public func callAsFunction(_ url: URL, completion: @escaping (_ accepted: Bool) -> Void) {
    let result = handler?(url) ?? .systemAction
    switch result.kind {
    case 0: completion(true)
    case 1: completion(false)
    default:
      UIApplication.shared.open(result.url ?? url, options: [:], completionHandler: completion)
    }
  }
}

/// Opens a window of one of the app's window groups.
@available(iOS 16.0, *)
@MainActor @preconcurrency
public struct OpenWindowAction {
  nonisolated internal init() {}
  /// Opens a window of the group with the identifier `id`.
  public func callAsFunction(id: String) {}
  /// Opens a window of the group that presents `value`'s type, for `value`.
  public func callAsFunction<D: Decodable & Encodable & Hashable>(value: D) {}
  /// Opens a window of the group with the identifier `id`, for `value`.
  public func callAsFunction<D: Decodable & Encodable & Hashable>(id: String, value: D) {}
}

/// Dismisses a window.
@available(iOS 17.0, *)
@MainActor @preconcurrency
public struct DismissWindowAction {
  nonisolated internal init() {}
  public func callAsFunction() {}
  public func callAsFunction(id: String) {}
  public func callAsFunction<D: Decodable & Encodable & Hashable>(value: D) {}
  public func callAsFunction<D: Decodable & Encodable & Hashable>(id: String, value: D) {}
}

private struct _OpenURLKey: EnvironmentKey {
  static var defaultValue: OpenURLAction { OpenURLAction() }
}

private struct _ScenePhaseKey: EnvironmentKey {
  static var defaultValue: ScenePhase {
    MainActor.assumeIsolated {
      switch UIApplication.shared.applicationState {
      case .active: .active
      case .inactive: .inactive
      default: .background
      }
    }
  }
}

@available(iOS 14.0, *)
extension EnvironmentValues {
  /// Opens URLs.
  public var openURL: OpenURLAction {
    get { self[_OpenURLKey.self] }
    set { self[_OpenURLKey.self] = newValue }
  }
  /// Whether the scene is active, inactive or in the background.
  public var scenePhase: ScenePhase {
    get { self[_ScenePhaseKey.self] }
    set { self[_ScenePhaseKey.self] = newValue }
  }
  /// Opens windows.
  @available(iOS 16.0, *)
  public var openWindow: OpenWindowAction { OpenWindowAction() }
  /// Dismisses windows.
  @available(iOS 17.0, *)
  public var dismissWindow: DismissWindowAction { DismissWindowAction() }
  /// Whether the app can show more than one window.
  @available(iOS 16.0, *)
  public var supportsMultipleWindows: Bool {
    MainActor.assumeIsolated { UIApplication.shared.supportsMultipleScenes }
  }
}

@available(iOS 14.0, *)
extension View {
  /// Opens URLs with `handler` for the view and its descendants.
  @available(iOS 15.0, *)
  nonisolated public func environment(_ keyPath: WritableKeyPath<EnvironmentValues, OpenURLAction>,
                                      _ value: OpenURLAction) -> some View {
    transformEnvironment(keyPath) { $0 = value }
  }

  /// Calls `action` with the URLs the app is asked to open.
  nonisolated public func onOpenURL(perform action: @escaping (URL) -> Void) -> some View { self }
}

@available(iOS 14.0, *)
extension WindowGroup {
  /// A window group with an identifier, for opening its windows.
  nonisolated public init(id: String, @ViewBuilder content: () -> Content) {
    self.init(content: content)
  }
  /// A window group with a title.
  nonisolated public init(_ title: Text, @ViewBuilder content: () -> Content) {
    self.init(content: content)
  }
  /// A window group with a title and an identifier.
  nonisolated public init(_ title: Text, id: String, @ViewBuilder content: () -> Content) {
    self.init(content: content)
  }
  /// A window group with a title.
  nonisolated public init(_ titleKey: LocalizedStringKey, @ViewBuilder content: () -> Content) {
    self.init(content: content)
  }
  /// A window group with a title and an identifier.
  nonisolated public init(_ titleKey: LocalizedStringKey, id: String, @ViewBuilder content: () -> Content) {
    self.init(content: content)
  }
}
