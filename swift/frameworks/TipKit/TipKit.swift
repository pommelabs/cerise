// TipKit: tips that teach people about features.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/tipkit: Tip, Tips, TipOption,
// Tips.Status, Tips.ConfigurationOption, TipUIPopoverViewController,
// TipUIView, TipView). Bodies are cerise's own. Tip state lives in memory
// for the life of the process: a tip is pending until Tips.configure() is
// called, then available until it is invalidated or has been shown its
// maximum number of times.

import Foundation
// TipKit re-exports SwiftUI, as on iOS: tips name Text and Image.
@_exported import SwiftUI
import UIKit

/// TipKit's namespace.
@available(iOS 17.0, *)
public enum Tips {
  /// Whether a tip can show.
  public enum Status: Hashable, Sendable {
    case pending
    case available
    case invalidated(InvalidationReason)
  }

  /// Why a tip stopped showing.
  public struct InvalidationReason: Hashable, Sendable {
    let value: Int
    public static let actionPerformed = InvalidationReason(value: 0)
    public static let displayCountExceeded = InvalidationReason(value: 1)
    public static let tipClosed = InvalidationReason(value: 2)
  }

  /// How often tips may show.
  public struct ConfigurationOption: Sendable {
    let apply: @Sendable (inout Configuration) -> Void

    public struct DatastoreLocation: Sendable {
      let url: URL?
      public static let applicationDefault = DatastoreLocation(url: nil)
      public static func groupContainer(identifier: String) throws -> DatastoreLocation {
        DatastoreLocation(url: nil)
      }
      public static func url(_ url: URL) -> DatastoreLocation { DatastoreLocation(url: url) }
    }

    public struct DisplayFrequency: Sendable {
      let interval: TimeInterval
      public static let immediate = DisplayFrequency(interval: 0)
      public static let hourly = DisplayFrequency(interval: 3600)
      public static let daily = DisplayFrequency(interval: 86400)
      public static let weekly = DisplayFrequency(interval: 604800)
      public static let monthly = DisplayFrequency(interval: 2_592_000)
    }

    public static func datastoreLocation(_ location: DatastoreLocation) -> ConfigurationOption {
      ConfigurationOption { _ in }
    }

    public static func displayFrequency(_ frequency: DisplayFrequency) -> ConfigurationOption {
      ConfigurationOption { $0.displayInterval = frequency.interval }
    }

    public static func displayFrequency(_ interval: TimeInterval) -> ConfigurationOption {
      ConfigurationOption { $0.displayInterval = interval }
    }
  }

  struct Configuration: Sendable {
    var displayInterval: TimeInterval = 0
  }

  /// Errors from configuring TipKit.
  public struct TipKitError: Error, Sendable, CustomStringConvertible {
    let message: String
    public var description: String { message }
    public static let tipsDatastoreAlreadyConfigured = TipKitError(message: "Tips.configure() was already called.")
  }

  /// A button in a tip.
  public struct Action: Identifiable, Sendable {
    public var id: String
    public var index: Int?
    let title: String?
    let handler: @Sendable () -> Void

    public init(id: String? = nil, perform handler: @escaping @Sendable () -> Void = {}, _ label: () -> Text) {
      self.id = id ?? UUID().uuidString
      self.title = nil
      self.handler = handler
    }

    public init(id: String? = nil, title: some StringProtocol, perform handler: @escaping @Sendable () -> Void = {}) {
      self.id = id ?? UUID().uuidString
      self.title = String(title)
      self.handler = handler
    }

    public func callAsFunction() { handler() }
  }

  /// A condition a tip needs before it shows.
  public struct Rule: Sendable {
    let isSatisfied: @Sendable () -> Bool
    public init(_ isSatisfied: @escaping @Sendable () -> Bool) { self.isSatisfied = isSatisfied }
  }

  /// The most times a tip shows.
  public struct MaxDisplayCount: TipOption {
    let count: Int
    public init(_ count: Int) { self.count = count }
  }

  /// Lets a tip show however recently another tip showed.
  public struct IgnoresDisplayFrequency: TipOption {
    let ignores: Bool
    public init(_ ignores: Bool) { self.ignores = ignores }
  }

  @resultBuilder
  public enum OptionsBuilder {
    public static func buildExpression(_ option: some TipOption) -> [any TipOption] { [option] }
    public static func buildBlock(_ components: [any TipOption]...) -> [any TipOption] { components.flatMap { $0 } }
    public static func buildOptional(_ component: [any TipOption]?) -> [any TipOption] { component ?? [] }
    public static func buildEither(first component: [any TipOption]) -> [any TipOption] { component }
    public static func buildEither(second component: [any TipOption]) -> [any TipOption] { component }
    public static func buildArray(_ components: [[any TipOption]]) -> [any TipOption] { components.flatMap { $0 } }
  }

  @resultBuilder
  public enum RuleBuilder {
    public static func buildExpression(_ rule: Rule) -> [Rule] { [rule] }
    public static func buildBlock(_ components: [Rule]...) -> [Rule] { components.flatMap { $0 } }
    public static func buildOptional(_ component: [Rule]?) -> [Rule] { component ?? [] }
    public static func buildEither(first component: [Rule]) -> [Rule] { component }
    public static func buildEither(second component: [Rule]) -> [Rule] { component }
  }

  @resultBuilder
  public enum ActionBuilder {
    public static func buildExpression(_ action: Action) -> [Action] { [action] }
    public static func buildBlock(_ components: [Action]...) -> [Action] { components.flatMap { $0 } }
    public static func buildOptional(_ component: [Action]?) -> [Action] { component ?? [] }
    public static func buildEither(first component: [Action]) -> [Action] { component }
    public static func buildEither(second component: [Action]) -> [Action] { component }
  }

  /// Turns TipKit on. Tips stay pending until this is called.
  public static func configure(_ configuration: [ConfigurationOption] = []) throws {
    try TipStore.shared.configure(configuration)
  }

  /// Forgets every tip's state. Call it before `configure`.
  public static func resetDatastore() throws {
    TipStore.shared.reset()
  }

  public static func showAllTipsForTesting() { TipStore.shared.setTesting(.showAll) }
  public static func hideAllTipsForTesting() { TipStore.shared.setTesting(.hideAll) }
  public static func showTipsForTesting(_ tips: [any Tip.Type]) { TipStore.shared.setTesting(.none) }
  public static func hideTipsForTesting(_ tips: [any Tip.Type]) { TipStore.shared.setTesting(.none) }
}

/// A tip's display option.
@available(iOS 17.0, *)
public protocol TipOption: Sendable {}

/// A tip: a title, and optionally a message, image, actions, rules and
/// options.
@available(iOS 17.0, *)
public protocol Tip: Identifiable, Sendable where ID == String {
  var title: Text { get }
  var message: Text? { get }
  var image: Image? { get }
  @Tips.ActionBuilder var actions: [Tips.Action] { get }
  @Tips.RuleBuilder var rules: [Tips.Rule] { get }
  @Tips.OptionsBuilder var options: [any TipOption] { get }
}

@available(iOS 17.0, *)
extension Tip {
  public typealias Action = Tips.Action
  public typealias Rule = Tips.Rule
  public typealias Option = TipOption
  public typealias MaxDisplayCount = Tips.MaxDisplayCount
  public typealias IgnoresDisplayFrequency = Tips.IgnoresDisplayFrequency
  public typealias InvalidationReason = Tips.InvalidationReason
  public typealias Status = Tips.Status

  public var id: String { String(reflecting: Self.self) }
  public var message: Text? { nil }
  public var image: Image? { nil }
  public var actions: [Tips.Action] { [] }
  public var rules: [Tips.Rule] { [] }
  public var options: [any TipOption] { [] }

  /// The tip's status now.
  public var status: Tips.Status { TipStore.shared.status(of: self) }

  /// Whether the tip can show now.
  public var shouldDisplay: Bool { status == .available }

  /// The tip's status, and each change to it.
  public var statusUpdates: AsyncStream<Tips.Status> { TipStore.shared.updates(of: self) }

  /// Whether the tip can show, and each change to it.
  public var shouldDisplayUpdates: AsyncStream<Bool> {
    let statuses = statusUpdates
    return AsyncStream { continuation in
      let task = Task {
        for await status in statuses { continuation.yield(status == .available) }
        continuation.finish()
      }
      continuation.onTermination = { _ in task.cancel() }
    }
  }

  /// Stops the tip from showing.
  public func invalidate(reason: Tips.InvalidationReason) {
    TipStore.shared.invalidate(id, reason: reason)
  }

  func maxDisplayCount() -> Int? {
    options.compactMap { ($0 as? Tips.MaxDisplayCount)?.count }.last
  }
}

/// Where tips' state lives: in memory, for the life of the process.
@available(iOS 17.0, *)
final class TipStore: @unchecked Sendable {
  static let shared = TipStore()

  enum Testing { case none, showAll, hideAll }

  private let lock = NSLock()
  private var configured = false
  private var testing = Testing.none
  private var invalidated: [String: Tips.InvalidationReason] = [:]
  private var displayCounts: [String: Int] = [:]
  private var maxCounts: [String: Int] = [:]
  private var continuations: [String: [UUID: AsyncStream<Tips.Status>.Continuation]] = [:]

  func configure(_ options: [Tips.ConfigurationOption]) throws {
    lock.lock()
    if configured {
      lock.unlock()
      throw Tips.TipKitError.tipsDatastoreAlreadyConfigured
    }
    configured = true
    lock.unlock()
    broadcast()
  }

  func reset() {
    lock.lock()
    invalidated = [:]
    displayCounts = [:]
    lock.unlock()
    broadcast()
  }

  func setTesting(_ value: Testing) {
    lock.lock()
    testing = value
    lock.unlock()
    broadcast()
  }

  private func statusLocked(_ id: String) -> Tips.Status {
    if let reason = invalidated[id] { return .invalidated(reason) }
    switch testing {
    case .showAll: return .available
    case .hideAll: return .pending
    case .none: break
    }
    if let max = maxCounts[id], displayCounts[id, default: 0] >= max {
      return .invalidated(.displayCountExceeded)
    }
    return configured ? .available : .pending
  }

  func status(of tip: some Tip) -> Tips.Status {
    let id = tip.id
    let max = tip.maxDisplayCount()
    lock.lock()
    defer { lock.unlock() }
    if let max { maxCounts[id] = max }
    return statusLocked(id)
  }

  func updates(of tip: some Tip) -> AsyncStream<Tips.Status> {
    let id = tip.id
    let max = tip.maxDisplayCount()
    return AsyncStream { continuation in
      let token = UUID()
      lock.lock()
      if let max { maxCounts[id] = max }
      continuations[id, default: [:]][token] = continuation
      let current = statusLocked(id)
      lock.unlock()
      continuation.yield(current)
      continuation.onTermination = { [weak self] _ in
        guard let self else { return }
        self.lock.lock()
        self.continuations[id]?[token] = nil
        self.lock.unlock()
      }
    }
  }

  func invalidate(_ id: String, reason: Tips.InvalidationReason) {
    lock.lock()
    invalidated[id] = reason
    lock.unlock()
    broadcast(id)
  }

  func recordDisplay(_ id: String) {
    lock.lock()
    displayCounts[id, default: 0] += 1
    lock.unlock()
  }

  private func broadcast(_ only: String? = nil) {
    lock.lock()
    var sends: [(AsyncStream<Tips.Status>.Continuation, Tips.Status)] = []
    for (id, conts) in continuations where only == nil || only == id {
      let status = statusLocked(id)
      for c in conts.values { sends.append((c, status)) }
    }
    lock.unlock()
    for (c, status) in sends { c.yield(status) }
  }
}

// MARK: - SwiftUI

/// A tip shown inline.
@available(iOS 17.0, *)
public struct TipView<Content: Tip>: View {
  let tip: Content
  let arrowEdge: Edge?
  let action: (Tips.Action) -> Void

  public init(_ tip: Content, arrowEdge: Edge? = nil, action: @escaping (Tips.Action) -> Void = { _ in }) {
    self.tip = tip
    self.arrowEdge = arrowEdge
    self.action = action
  }

  public var body: some View {
    VStack(alignment: .leading, spacing: 4) {
      tip.title
      if let message = tip.message { message }
    }
  }
}

@available(iOS 17.0, *)
extension View {
  /// Shows a tip in a popover anchored to this view.
  public func popoverTip(_ tip: some Tip, arrowEdge: Edge = .top, action: @escaping (Tips.Action) -> Void = { _ in }) -> some View {
    self
  }

  /// Shows a tip in a popover whose arrow may point from any of `arrowEdges`.
  public func popoverTip(_ tip: some Tip, arrowEdges: Edge.Set, action: @escaping (Tips.Action) -> Void = { _ in }) -> some View {
    self
  }

  /// The tip's background.
  public func tipBackground(_ style: some ShapeStyle) -> some View { self }

  /// The size of tips' images.
  public func tipImageSize(_ size: CGSize) -> some View { self }

  /// The corner radius of tips.
  public func tipCornerRadius(_ cornerRadius: CGFloat, antialiased: Bool = true) -> some View { self }
}

// MARK: - UIKit

/// A tip's title or message as plain text. `Text` keeps its characters in
/// `_storage`: a verbatim string, or a box holding an attributed string's
/// characters as `string`.
@available(iOS 17.0, *)
func tipPlainText(_ text: Text?) -> String {
  guard let text else { return "" }
  for child in Mirror(reflecting: text).children where child.label == "_storage" {
    for case let (_, value) in Mirror(reflecting: child.value).children {
      if let s = value as? String { return s }
      for inner in Mirror(reflecting: value).children where inner.label == "string" {
        if let s = inner.value as? String { return s }
      }
    }
  }
  return ""
}

/// Keeps a tip's popover a popover on iPhone, where popovers otherwise
/// adapt to sheets (as tips do in the iOS 27.2 Simulator), and tells the
/// app's delegate when the person dismisses it.
@available(iOS 17.0, *)
@MainActor
final class TipPopoverAdapter: NSObject, UIPopoverPresentationControllerDelegate {
  weak var controller: TipUIPopoverViewController?

  func adaptivePresentationStyle(for controller: UIPresentationController) -> UIModalPresentationStyle {
    .none
  }

  func adaptivePresentationStyle(
    for controller: UIPresentationController, traitCollection: UITraitCollection
  ) -> UIModalPresentationStyle {
    .none
  }

  func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
    controller?.presentationDelegate?.presentationControllerDidDismiss?(presentationController)
  }
}

/// A view controller that shows a tip in a popover.
@available(iOS 17.0, *)
@MainActor
open class TipUIPopoverViewController: UIViewController {
  private let tipView: TipUIView
  // The popover controller holds its delegate weakly.
  private let adapter = TipPopoverAdapter()
  public var imageSize: CGSize {
    get { tipView.imageSize }
    set { tipView.imageSize = newValue }
  }
  public var presentationDelegate: (any UIPopoverPresentationControllerDelegate)?

  public init(_ tip: some Tip, sourceItem: any UIPopoverPresentationControllerSourceItem, actionHandler: @escaping (Tips.Action) -> Void = { _ in }) {
    tipView = TipUIView(tip, actionHandler: actionHandler)
    super.init(nibName: nil, bundle: nil)
    modalPresentationStyle = .popover
    adapter.controller = self
    popoverPresentationController?.sourceItem = sourceItem
    popoverPresentationController?.delegate = adapter
    TipStore.shared.recordDisplay(tip.id)
  }

  @available(*, unavailable)
  public required init?(coder: NSCoder) {
    fatalError("init(coder:) has not been implemented")
  }

  open override func loadView() {
    view = tipView
  }

  open override func viewDidLoad() {
    super.viewDidLoad()
    // As wide as the screen allows inside the popover's 10pt margins, as
    // tall as the tip's text at that width.
    let width = UIScreen.main.bounds.width - 20
    let fitted = tipView.systemLayoutSizeFitting(
      CGSize(width: width, height: UIView.layoutFittingCompressedSize.height),
      withHorizontalFittingPriority: .required,
      verticalFittingPriority: .fittingSizeLevel
    )
    preferredContentSize = CGSize(width: width, height: fitted.height)
  }
}

/// A tip's close button: a grey circle with an ×.
@available(iOS 17.0, *)
@MainActor
final class TipCloseButton: UIControl {
  static let size: CGFloat = 26
  private let cross = CAShapeLayer()

  override init(frame: CGRect) {
    super.init(frame: frame)
    backgroundColor = UIColor { traits in
      traits.userInterfaceStyle == .dark
        ? UIColor(white: 1, alpha: 0.14)
        : UIColor(red: 120 / 255, green: 120 / 255, blue: 128 / 255, alpha: 0.2)
    }
    layer.cornerRadius = Self.size / 2
    let path = UIBezierPath()
    let (c, r) = (Self.size / 2, CGFloat(4.5))
    path.move(to: CGPoint(x: c - r, y: c - r))
    path.addLine(to: CGPoint(x: c + r, y: c + r))
    path.move(to: CGPoint(x: c + r, y: c - r))
    path.addLine(to: CGPoint(x: c - r, y: c + r))
    cross.path = path.cgPath
    cross.lineWidth = 2.3
    cross.lineCap = .round
    cross.fillColor = nil
    cross.strokeColor = UIColor.systemGray.cgColor
    layer.addSublayer(cross)
    accessibilityLabel = "Close"
    accessibilityTraits = .button
  }

  @available(*, unavailable)
  required init?(coder: NSCoder) {
    fatalError("init(coder:) has not been implemented")
  }

  override var intrinsicContentSize: CGSize { CGSize(width: Self.size, height: Self.size) }
}

/// A view that shows a tip: its title and message, with a close button.
@available(iOS 17.0, *)
@MainActor
open class TipUIView: UIView {
  private let titleLabel = UILabel()
  private let messageLabel = UILabel()
  private let closeButton = TipCloseButton()
  public var imageSize: CGSize = CGSize(width: 32, height: 32)
  public var cornerRadius: CGFloat = 13
  let actionHandler: (Tips.Action) -> Void
  private let tipID: String

  public init(_ tip: some Tip, arrowEdge: Edge? = nil, actionHandler: @escaping (Tips.Action) -> Void = { _ in }) {
    self.actionHandler = actionHandler
    self.tipID = tip.id
    super.init(frame: .zero)
    titleLabel.font = .preferredFont(forTextStyle: .headline)
    titleLabel.textColor = .label
    titleLabel.numberOfLines = 0
    titleLabel.text = tipPlainText(tip.title)
    messageLabel.font = .preferredFont(forTextStyle: .subheadline)
    messageLabel.textColor = .secondaryLabel
    messageLabel.numberOfLines = 0
    // SwiftUI's line height for the subheadline style: lines 20pt apart.
    let paragraph = NSMutableParagraphStyle()
    paragraph.lineSpacing = 2
    messageLabel.attributedText = NSAttributedString(
      string: tipPlainText(tip.message),
      attributes: [
        .font: UIFont.preferredFont(forTextStyle: .subheadline),
        .foregroundColor: UIColor.secondaryLabel,
        .paragraphStyle: paragraph,
      ]
    )
    messageLabel.isHidden = tip.message == nil
    for v in [titleLabel, messageLabel, closeButton] as [UIView] {
      v.translatesAutoresizingMaskIntoConstraints = false
      addSubview(v)
    }
    closeButton.addTarget(self, action: #selector(closeTapped), for: .touchUpInside)
    // Measured in the iOS 27.2 Simulator (Firefox's Google Lens tip): the
    // text 22pt in from the leading edge, the title 17.33pt from the top
    // and beside the close button, the message 5pt below it, running to
    // 22pt from the trailing edge and the bottom; the close button 14pt
    // from the top and trailing edges.
    let message = tip.message == nil ? titleLabel : messageLabel
    var constraints = [
      titleLabel.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 22),
      titleLabel.trailingAnchor.constraint(lessThanOrEqualTo: closeButton.leadingAnchor, constant: -8),
      titleLabel.topAnchor.constraint(equalTo: topAnchor, constant: 17.33),
      message.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -22.67),
      closeButton.topAnchor.constraint(equalTo: topAnchor, constant: 14),
      closeButton.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -14),
      closeButton.widthAnchor.constraint(equalToConstant: TipCloseButton.size),
      closeButton.heightAnchor.constraint(equalToConstant: TipCloseButton.size),
    ]
    if tip.message != nil {
      constraints += [
        messageLabel.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 22),
        messageLabel.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -22),
        messageLabel.topAnchor.constraint(equalTo: titleLabel.bottomAnchor, constant: 5),
      ]
    }
    NSLayoutConstraint.activate(constraints)
  }

  @available(*, unavailable)
  public required init?(coder: NSCoder) {
    fatalError("init(coder:) has not been implemented")
  }

  /// Closing a tip invalidates it; the app dismisses it when its status
  /// changes, as TipKit's popovers expect.
  @objc private func closeTapped() {
    TipStore.shared.invalidate(tipID, reason: .tipClosed)
  }
}
