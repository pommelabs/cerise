// Views, modifiers and property wrappers document-style apps use:
// AppStorage, EditButton, TextEditor, ViewThatFits, ActionSheet, drop
// delegates, geometry effects, file importers, hover effects, help text,
// formatted text fields, and the list editing helpers on collections.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Where cerise has nothing to
// show yet (help tags, hover effects, a file picker), the modifier keeps
// the view as it is.

@_spi(Cerise) import SwiftUICore
import UIKit
import UniformTypeIdentifiers

// MARK: - AppStorage

/// A value kept in UserDefaults that updates the view when it changes.
@available(iOS 14.0, *)
@propertyWrapper
public struct AppStorage<Value>: DynamicProperty {
  internal var _box: _StateBox<Int>
  internal let key: String
  internal let store: UserDefaults
  internal let defaultValue: Value
  internal let read: (UserDefaults, String) -> Value?
  internal let write: (UserDefaults, String, Value) -> Void

  internal init(key: String, store: UserDefaults?, defaultValue: Value,
                read: @escaping (UserDefaults, String) -> Value?,
                write: @escaping (UserDefaults, String, Value) -> Void) {
    self._box = _StateBox(0)
    self.key = key
    self.store = store ?? .standard
    self.defaultValue = defaultValue
    self.read = read
    self.write = write
  }

  public var wrappedValue: Value {
    get { read(store, key) ?? defaultValue }
    nonmutating set {
      write(store, key, newValue)
      _box.set(_box.value &+ 1)
    }
  }

  public var projectedValue: Binding<Value> {
    let s = self
    return Binding(get: { s.wrappedValue }, set: { s.wrappedValue = $0 })
  }
}

@available(iOS 14.0, *)
extension AppStorage: _HostedProperty {
  static func _attach(_ pointer: UnsafeMutableRawPointer, kept: AnyObject?, host: _GraphHost) -> AnyObject {
    let storage = pointer.assumingMemoryBound(to: AppStorage<Value>.self)
    if let kept = kept as? _StateBox<Int> {
      storage.pointee._box = kept
    }
    storage.pointee._box.host = host
    return storage.pointee._box
  }
}

private func _plain<T>(_ type: T.Type) -> (UserDefaults, String) -> T? {
  { $0.object(forKey: $1) as? T }
}
private func _store<T>(_ store: UserDefaults, _ key: String, _ value: T) {
  store.set(value, forKey: key)
}

@available(iOS 14.0, *)
extension AppStorage {
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil) where Value == Bool {
    self.init(key: key, store: store, defaultValue: wrappedValue, read: _plain(Bool.self), write: _store)
  }
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil) where Value == Int {
    self.init(key: key, store: store, defaultValue: wrappedValue, read: _plain(Int.self), write: _store)
  }
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil) where Value == Double {
    self.init(key: key, store: store, defaultValue: wrappedValue, read: _plain(Double.self), write: _store)
  }
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil) where Value == String {
    self.init(key: key, store: store, defaultValue: wrappedValue, read: _plain(String.self), write: _store)
  }
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil) where Value == URL {
    self.init(key: key, store: store, defaultValue: wrappedValue, read: { $0.url(forKey: $1) },
              write: { $0.set($2, forKey: $1) })
  }
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil) where Value == Data {
    self.init(key: key, store: store, defaultValue: wrappedValue, read: _plain(Data.self), write: _store)
  }
  @available(iOS 18.0, *)
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil) where Value == Date {
    self.init(key: key, store: store, defaultValue: wrappedValue, read: _plain(Date.self), write: _store)
  }
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil)
  where Value: RawRepresentable, Value.RawValue == Int {
    self.init(key: key, store: store, defaultValue: wrappedValue,
              read: { ($0.object(forKey: $1) as? Int).flatMap(Value.init(rawValue:)) },
              write: { $0.set($2.rawValue, forKey: $1) })
  }
  public init(wrappedValue: Value, _ key: String, store: UserDefaults? = nil)
  where Value: RawRepresentable, Value.RawValue == String {
    self.init(key: key, store: store, defaultValue: wrappedValue,
              read: { ($0.object(forKey: $1) as? String).flatMap(Value.init(rawValue:)) },
              write: { $0.set($2.rawValue, forKey: $1) })
  }
}

@available(iOS 14.0, *)
extension AppStorage where Value: ExpressibleByNilLiteral {
  public init(_ key: String, store: UserDefaults? = nil) where Value == Bool? {
    self.init(key: key, store: store, defaultValue: nil, read: { $0.object(forKey: $1) as? Bool },
              write: { $0.set($2, forKey: $1) })
  }
  public init(_ key: String, store: UserDefaults? = nil) where Value == Int? {
    self.init(key: key, store: store, defaultValue: nil, read: { $0.object(forKey: $1) as? Int },
              write: { $0.set($2, forKey: $1) })
  }
  public init(_ key: String, store: UserDefaults? = nil) where Value == Double? {
    self.init(key: key, store: store, defaultValue: nil, read: { $0.object(forKey: $1) as? Double },
              write: { $0.set($2, forKey: $1) })
  }
  public init(_ key: String, store: UserDefaults? = nil) where Value == String? {
    self.init(key: key, store: store, defaultValue: nil, read: { $0.object(forKey: $1) as? String },
              write: { $0.set($2, forKey: $1) })
  }
  public init(_ key: String, store: UserDefaults? = nil) where Value == URL? {
    self.init(key: key, store: store, defaultValue: nil, read: { $0.url(forKey: $1) },
              write: { $0.set($2, forKey: $1) })
  }
  public init(_ key: String, store: UserDefaults? = nil) where Value == Data? {
    self.init(key: key, store: store, defaultValue: nil, read: { $0.object(forKey: $1) as? Data },
              write: { $0.set($2, forKey: $1) })
  }
}

/// UserDefaults that `@AppStorage` uses in a view and its descendants.
@available(iOS 14.0, *)
extension View {
  nonisolated public func defaultAppStorage(_ store: UserDefaults) -> some View { self }
}

// MARK: - Views

/// A button that toggles the edit mode of the environment.
@available(iOS 13.0, *)
public struct EditButton: View {
  nonisolated public init() {}
  @Environment(\.editMode) private var editMode
  public var body: some View {
    Button(editMode?.wrappedValue.isEditing == true ? "Done" : "Edit") {
      editMode?.wrappedValue = editMode?.wrappedValue.isEditing == true ? .inactive : .active
    }
  }
}

/// A view that edits long, multiline text.
@available(iOS 14.0, *)
public struct TextEditor: View {
  internal var text: Binding<String>
  nonisolated public init(text: Binding<String>) { self.text = text }
  public var body: some View {
    TextField("", text: text)
  }
}

/// The first of its views that fits the space it's offered.
@available(iOS 16.0, *)
public struct ViewThatFits<Content: View>: View {
  internal var content: Content
  nonisolated public init(in axes: Axis.Set = [.horizontal, .vertical], @ViewBuilder content: () -> Content) {
    self.content = content()
  }
  public var body: some View {
    // cerise lays out all of them; the first is the one an app expects
    // when there is room for it.
    _VariadicFirst(content: content)
  }
}

/// The first view of a view list.
@available(iOS 13.0, *)
struct _VariadicFirst<Content: View>: View {
  var content: Content
  var body: some View {
    if let tuple = Mirror(reflecting: content).children.first.map({ $0.value }),
       let first = Mirror(reflecting: tuple).children.first?.value as? any View {
      AnyView(first)
    } else {
      content
    }
  }
}

/// An action sheet (deprecated: use `confirmationDialog`).
@available(iOS 13.0, *)
public struct ActionSheet {
  internal var title: Text
  internal var message: Text?
  internal var buttons: [Alert.Button]
  nonisolated public init(title: Text, message: Text? = nil, buttons: [ActionSheet.Button] = [.cancel()]) {
    self.title = title
    self.message = message
    self.buttons = buttons
  }
  public typealias Button = Alert.Button
}

@available(iOS 13.0, *)
extension View {
  /// Presents an action sheet while `isPresented` is true.
  nonisolated public func actionSheet(isPresented: Binding<Bool>, content: () -> ActionSheet) -> some View { self }
  /// Presents an action sheet for `item` while it isn't nil.
  nonisolated public func actionSheet<T: Identifiable>(item: Binding<T?>, content: (T) -> ActionSheet) -> some View {
    self
  }
}

// MARK: - Dropping

/// Whether a drop copies or moves what is dropped.
@available(iOS 13.4, *)
public enum DropOperation: Sendable {
  case cancel
  case forbidden
  case copy
  case move
}

/// What a drop delegate proposes to do with a drop.
@available(iOS 13.4, *)
public struct DropProposal: Sendable {
  public let operation: DropOperation
  public init(operation: DropOperation) { self.operation = operation }
}

/// The items being dragged over or dropped on a view.
@available(iOS 13.4, *)
@MainActor @preconcurrency
public struct DropInfo {
  internal var providers: [NSItemProvider]
  public var location: CGPoint
  nonisolated internal init(providers: [NSItemProvider], location: CGPoint) {
    self.providers = providers
    self.location = location
  }
  @available(iOS 14.0, *)
  public func hasItemsConforming(to contentTypes: [UTType]) -> Bool {
    providers.contains { p in contentTypes.contains { p.hasItemConformingToTypeIdentifier($0.identifier) } }
  }
  public func hasItemsConforming(to types: [String]) -> Bool {
    providers.contains { p in types.contains { p.hasItemConformingToTypeIdentifier($0) } }
  }
  @available(iOS 14.0, *)
  public func itemProviders(for contentTypes: [UTType]) -> [NSItemProvider] {
    providers.filter { p in contentTypes.contains { p.hasItemConformingToTypeIdentifier($0.identifier) } }
  }
  public func itemProviders(for types: [String]) -> [NSItemProvider] {
    providers.filter { p in types.contains { p.hasItemConformingToTypeIdentifier($0) } }
  }
}

/// An object that handles drops on a view.
@available(iOS 13.4, *)
@MainActor @preconcurrency
public protocol DropDelegate {
  func validateDrop(info: DropInfo) -> Bool
  func performDrop(info: DropInfo) -> Bool
  func dropEntered(info: DropInfo)
  func dropUpdated(info: DropInfo) -> DropProposal?
  func dropExited(info: DropInfo)
}

@available(iOS 13.4, *)
extension DropDelegate {
  public func validateDrop(info: DropInfo) -> Bool { true }
  public func dropEntered(info: DropInfo) {}
  public func dropUpdated(info: DropInfo) -> DropProposal? { nil }
  public func dropExited(info: DropInfo) {}
}

@available(iOS 13.4, *)
extension View {
  /// Handles drops of the given content types with `delegate`.
  @available(iOS 14.0, *)
  nonisolated public func onDrop(of supportedContentTypes: [UTType], delegate: any DropDelegate) -> some View {
    self
  }
  /// Handles drops of the given types with `delegate`.
  nonisolated public func onDrop(of supportedTypes: [String], delegate: any DropDelegate) -> some View { self }
  /// Handles drops of the given content types with `action`.
  @available(iOS 14.0, *)
  nonisolated public func onDrop(of supportedContentTypes: [UTType], isTargeted: Binding<Bool>?,
                                 perform action: @escaping ([NSItemProvider]) -> Bool) -> some View { self }
  /// Handles drops of the given content types with `action`, which gets
  /// their location.
  @available(iOS 14.0, *)
  nonisolated public func onDrop(of supportedContentTypes: [UTType], isTargeted: Binding<Bool>?,
                                 perform action: @escaping ([NSItemProvider], CGPoint) -> Bool) -> some View {
    self
  }
}

// MARK: - Geometry effects

/// A 3D projective transform of a view's coordinates.
@available(iOS 13.0, *)
public struct ProjectionTransform: Equatable, Sendable {
  public var m11: CGFloat = 1, m12: CGFloat = 0, m13: CGFloat = 0
  public var m21: CGFloat = 0, m22: CGFloat = 1, m23: CGFloat = 0
  public var m31: CGFloat = 0, m32: CGFloat = 0, m33: CGFloat = 1

  public init() {}
  public init(_ m: CGAffineTransform) {
    m11 = m.a; m12 = m.b
    m21 = m.c; m22 = m.d
    m31 = m.tx; m32 = m.ty
  }
  public init(_ m: CATransform3D) {
    m11 = m.m11; m12 = m.m12; m13 = m.m14
    m21 = m.m21; m22 = m.m22; m23 = m.m24
    m31 = m.m41; m32 = m.m42; m33 = m.m44
  }

  public var isIdentity: Bool { self == ProjectionTransform() }
  public var isAffine: Bool { m13 == 0 && m23 == 0 && m33 == 1 }

  public func concatenating(_ rhs: ProjectionTransform) -> ProjectionTransform {
    var r = ProjectionTransform()
    r.m11 = m11 * rhs.m11 + m12 * rhs.m21 + m13 * rhs.m31
    r.m12 = m11 * rhs.m12 + m12 * rhs.m22 + m13 * rhs.m32
    r.m13 = m11 * rhs.m13 + m12 * rhs.m23 + m13 * rhs.m33
    r.m21 = m21 * rhs.m11 + m22 * rhs.m21 + m23 * rhs.m31
    r.m22 = m21 * rhs.m12 + m22 * rhs.m22 + m23 * rhs.m32
    r.m23 = m21 * rhs.m13 + m22 * rhs.m23 + m23 * rhs.m33
    r.m31 = m31 * rhs.m11 + m32 * rhs.m21 + m33 * rhs.m31
    r.m32 = m31 * rhs.m12 + m32 * rhs.m22 + m33 * rhs.m32
    r.m33 = m31 * rhs.m13 + m32 * rhs.m23 + m33 * rhs.m33
    return r
  }
}

/// An effect that changes a view's geometry with a projection transform,
/// which can be animated.
@available(iOS 13.0, *)
@MainActor @preconcurrency
public protocol GeometryEffect: Animatable, ViewModifier where Self.Body == Never {
  nonisolated func effectValue(size: CGSize) -> ProjectionTransform
}

@available(iOS 13.0, *)
extension GeometryEffect {
  public func body(content: Content) -> Never { _unimplemented() }
}

// MARK: - Modifiers

/// How a view responds when a pointer hovers over it.
@available(iOS 13.4, *)
public struct HoverEffect: Sendable {
  internal var raw: Int
  public static let automatic = HoverEffect(raw: 0)
  public static let highlight = HoverEffect(raw: 1)
  public static let lift = HoverEffect(raw: 2)
}

@available(iOS 13.0, *)
extension View {
  /// Help text, which a pointer hovering over the view shows.
  @available(iOS 14.0, *)
  nonisolated public func help(_ textKey: LocalizedStringKey) -> some View { self }
  @available(iOS 14.0, *)
  nonisolated public func help(_ text: Text) -> some View { self }
  @available(iOS 14.0, *)
  @_disfavoredOverload
  nonisolated public func help<S: StringProtocol>(_ text: S) -> some View { self }

  /// How the view responds when a pointer hovers over it.
  @available(iOS 13.4, *)
  nonisolated public func hoverEffect(_ effect: HoverEffect = .automatic) -> some View { self }
  /// How the view responds when a pointer hovers over it, if enabled.
  @available(iOS 17.0, *)
  nonisolated public func hoverEffect(_ effect: HoverEffect = .automatic, isEnabled: Bool = true) -> some View { self }
  /// Calls `action` when a pointer enters or leaves the view.
  @available(iOS 13.4, *)
  nonisolated public func onHover(perform action: @escaping (Bool) -> Void) -> some View { self }

  /// Shows a document picker for importing files.
  @available(iOS 14.0, *)
  nonisolated public func fileImporter(isPresented: Binding<Bool>, allowedContentTypes: [UTType],
                                       onCompletion: @escaping (Result<URL, any Error>) -> Void) -> some View {
    self
  }
  /// Shows a document picker for importing one or more files.
  @available(iOS 14.0, *)
  nonisolated public func fileImporter(isPresented: Binding<Bool>, allowedContentTypes: [UTType],
                                       allowsMultipleSelection: Bool,
                                       onCompletion: @escaping (Result<[URL], any Error>) -> Void) -> some View {
    self
  }
  /// Shows a document picker for exporting a file.
  @available(iOS 14.0, *)
  nonisolated public func fileMover(isPresented: Binding<Bool>, file: URL?,
                                    onCompletion: @escaping (Result<URL, any Error>) -> Void) -> some View {
    self
  }

  /// Gives the view's gestures priority over the system's on `edges`.
  @available(iOS 16.0, *)
  nonisolated public func defersSystemGestures(on edges: Edge.Set) -> some View { self }
  /// Whether the home indicator and other system overlays show.
  @available(iOS 16.0, *)
  nonisolated public func persistentSystemOverlays(_ visibility: Visibility) -> some View { self }
}

// MARK: - Bindings and collections

@available(iOS 13.0, *)
extension Binding {
  /// A binding that animates the changes it makes.
  public func animation(_ animation: Animation? = .default) -> Binding<Value> {
    let base = self
    return Binding(get: { base.wrappedValue }, set: { new in
      withAnimation(animation) { base.wrappedValue = new }
    })
  }

  /// A binding that makes its changes in `transaction`.
  public func transaction(_ transaction: Transaction) -> Binding<Value> { self }
}

@available(iOS 13.0, *)
extension Binding: Sequence where Value: MutableCollection {
  public typealias Element = Binding<Value.Element>
  public typealias Iterator = IndexingIterator<Binding<Value>>
  public typealias SubSequence = Slice<Binding<Value>>
}

@available(iOS 13.0, *)
extension Binding: Collection where Value: MutableCollection {
  public typealias Index = Value.Index
  public typealias Indices = Value.Indices
  public var startIndex: Value.Index { wrappedValue.startIndex }
  public var endIndex: Value.Index { wrappedValue.endIndex }
  public var indices: Value.Indices { wrappedValue.indices }
  public func index(after i: Value.Index) -> Value.Index { wrappedValue.index(after: i) }
  public func formIndex(after i: inout Value.Index) { wrappedValue.formIndex(after: &i) }
  public subscript(position: Value.Index) -> Binding<Value.Element> {
    let base = self
    return Binding<Value.Element>(get: { base.wrappedValue[position] },
                                  set: { base.wrappedValue[position] = $0 })
  }
}

@available(iOS 13.0, *)
extension Binding: BidirectionalCollection where Value: BidirectionalCollection, Value: MutableCollection {
  public func index(before i: Value.Index) -> Value.Index { wrappedValue.index(before: i) }
  public func formIndex(before i: inout Value.Index) { wrappedValue.formIndex(before: &i) }
}

@available(iOS 13.0, *)
extension Binding: RandomAccessCollection where Value: RandomAccessCollection, Value: MutableCollection {}

@available(iOS 13.0, *)
extension ForEach where Content: View {
  /// Views for each element of a bound collection, with a binding to the
  /// element.
  @available(iOS 15.0, *)
  nonisolated public init<C: MutableCollection & RandomAccessCollection, Elem: View>(
    _ data: Binding<C>, @ViewBuilder content: @escaping (Binding<C.Element>) -> Elem
  ) where Data == LazyMapSequence<C.Indices, (C.Index, ID)>, ID == C.Element.ID,
          Content == _BindingForEachContent<C, Elem>, C.Element: Identifiable, C.Index: Hashable {
    let elements = data.wrappedValue
    let mapped = elements.indices.lazy.map { ($0, elements[$0].id) }
    self.init(_data: mapped, content: { pair in
      _BindingForEachContent(content: content(Binding(get: { data.wrappedValue[pair.0] },
                                                      set: { data.wrappedValue[pair.0] = $0 })))
    })
  }

  /// Views for each element of a bound collection, identified by `id`,
  /// with a binding to the element.
  @available(iOS 15.0, *)
  nonisolated public init<C: MutableCollection & RandomAccessCollection, Elem: View>(
    _ data: Binding<C>, id: KeyPath<C.Element, ID>, @ViewBuilder content: @escaping (Binding<C.Element>) -> Elem
  ) where Data == LazyMapSequence<C.Indices, (C.Index, ID)>, Content == _BindingForEachContent<C, Elem>,
          C.Index: Hashable {
    let elements = data.wrappedValue
    let mapped = elements.indices.lazy.map { ($0, elements[$0][keyPath: id]) }
    self.init(_data: mapped, content: { pair in
      _BindingForEachContent(content: content(Binding(get: { data.wrappedValue[pair.0] },
                                                      set: { data.wrappedValue[pair.0] = $0 })))
    })
  }
}

/// The content of a `ForEach` over a binding.
@available(iOS 13.0, *)
public struct _BindingForEachContent<C: MutableCollection, Elem: View>: View {
  internal var content: Elem
  public var body: Elem { content }
}

@available(iOS 13.0, *)
extension MutableCollection {
  /// Moves the elements at `source` to before `destination`, as a list's
  /// move action asks.
  public mutating func move(fromOffsets source: IndexSet, toOffset destination: Int) {
    var elements = Array(self)
    let moving = source.map { elements[$0] }
    let before = source.filter { $0 < destination }.count
    for i in source.reversed() { elements.remove(at: i) }
    elements.insert(contentsOf: moving, at: destination - before)
    for (i, e) in zip(indices, elements) { self[i] = e }
  }
}

@available(iOS 13.0, *)
extension RangeReplaceableCollection where Self: MutableCollection {
  /// Removes the elements at `offsets`, as a list's delete action asks.
  public mutating func remove(atOffsets offsets: IndexSet) {
    for offset in offsets.reversed() {
      remove(at: index(startIndex, offsetBy: offset))
    }
  }
}

// MARK: - Controls

@available(iOS 15.0, *)
extension TextField where Label == Text {
  /// A text field that edits a value through a format style.
  nonisolated public init<F: ParseableFormatStyle>(_ titleKey: LocalizedStringKey, value: Binding<F.FormatInput>,
                                                   format: F, prompt: Text? = nil)
  where F.FormatOutput == String {
    self.init(titleKey, text: Binding(get: { format.format(value.wrappedValue) },
                                      set: { if let v = try? format.parseStrategy.parse($0) { value.wrappedValue = v } }))
  }
  /// A text field that edits an optional value through a format style.
  nonisolated public init<F: ParseableFormatStyle>(_ titleKey: LocalizedStringKey, value: Binding<F.FormatInput?>,
                                                   format: F, prompt: Text? = nil)
  where F.FormatOutput == String {
    self.init(titleKey, text: Binding(get: { value.wrappedValue.map(format.format) ?? "" },
                                      set: { value.wrappedValue = try? format.parseStrategy.parse($0) }))
  }
  /// A text field that edits a value through a format style.
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol, F: ParseableFormatStyle>(_ title: S, value: Binding<F.FormatInput>,
                                                                      format: F, prompt: Text? = nil)
  where F.FormatOutput == String {
    self.init(title, text: Binding(get: { format.format(value.wrappedValue) },
                                   set: { if let v = try? format.parseStrategy.parse($0) { value.wrappedValue = v } }))
  }
  /// A text field that edits an optional value through a format style.
  @_disfavoredOverload
  nonisolated public init<S: StringProtocol, F: ParseableFormatStyle>(_ title: S, value: Binding<F.FormatInput?>,
                                                                      format: F, prompt: Text? = nil)
  where F.FormatOutput == String {
    self.init(title, text: Binding(get: { value.wrappedValue.map(format.format) ?? "" },
                                   set: { value.wrappedValue = try? format.parseStrategy.parse($0) }))
  }
  /// A text field that edits a value through a formatter.
  nonisolated public init<V>(_ titleKey: LocalizedStringKey, value: Binding<V>, formatter: Formatter,
                             prompt: Text? = nil) {
    self.init(titleKey, text: Binding(get: { formatter.string(for: value.wrappedValue) ?? "" },
                                      set: { s in
                                        var obj: AnyObject?
                                        if formatter.getObjectValue(&obj, for: s, errorDescription: nil),
                                           let v = obj as? V { value.wrappedValue = v }
                                      }))
  }
}

@available(iOS 13.0, *)
extension Slider where ValueLabel == EmptyView {
  /// A slider that reports when editing starts and ends (deprecated:
  /// the label comes before `onEditingChanged` now).
  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride = 1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }, @ViewBuilder label: () -> Label
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: step, label: label(), minimumValueLabel: nil,
              maximumValueLabel: nil, onEditingChanged: onEditingChanged)
  }
  /// A slider that reports when editing starts and ends (deprecated:
  /// the label comes before `onEditingChanged` now).
  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V> = 0...1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }, @ViewBuilder label: () -> Label
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: nil, label: label(), minimumValueLabel: nil,
              maximumValueLabel: nil, onEditingChanged: onEditingChanged)
  }
}

@available(iOS 13.0, *)
extension NavigationLink {
  /// A link that's active while `selection` is `tag` (deprecated: use a
  /// NavigationStack's path).
  nonisolated public init<V: Hashable>(destination: Destination, tag: V, selection: Binding<V?>,
                                       @ViewBuilder label: () -> Label) {
    self.init(destination: destination, label: label)
  }
  /// A link that's active while `selection` is `tag`.
  nonisolated public init<V: Hashable>(tag: V, selection: Binding<V?>, @ViewBuilder destination: () -> Destination,
                                       @ViewBuilder label: () -> Label) {
    self.init(destination: destination(), label: label)
  }
}

/// A menu style that shows its label as a borderless button.
@available(iOS 14.0, *)
public struct BorderlessButtonMenuStyle: MenuStyle {
  public init() {}
  public func makeBody(configuration: Configuration) -> some View { Menu(configuration) }
}

@available(iOS 14.0, *)
extension MenuStyle where Self == BorderlessButtonMenuStyle {
  public static var borderlessButton: BorderlessButtonMenuStyle { BorderlessButtonMenuStyle() }
}

@available(iOS 14.0, *)
extension Color {
  /// The color as a Core Graphics color, when it is one cerise can
  /// resolve without an environment.
  public var cgColor: CGColor? { UIColor(self).cgColor }
}

@available(iOS 13.0, *)
extension Shape {
  /// A shape draws itself filled with the foreground style.
  public var body: _ShapeView<Self, _ShapeForegroundStyle> { _ShapeView(shape: self, style: _ShapeForegroundStyle()) }
}

/// The foreground style that a shape fills itself with by default. It is
/// ForegroundStyle, which iOS 15 made public, for shapes on earlier
/// versions.
@available(iOS 13.0, *)
public struct _ShapeForegroundStyle: ShapeStyle {
  nonisolated public init() {}
}

@available(iOS 13.0, *)
extension _ShapeForegroundStyle: _ResolvableStyle {
  func _resolve(_ env: _Environment) -> UIColor { env.foregroundColor }
}

@available(iOS 14.0, *)
extension Text {
  /// Text showing an image inline. cerise doesn't draw images in text
  /// yet: the text is empty.
  nonisolated public init(_ image: Image) {
    self.init(verbatim: "")
  }
}
