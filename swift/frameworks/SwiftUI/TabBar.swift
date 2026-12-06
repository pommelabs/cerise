// cerise's SwiftUI runtime: a tab view's floating glass tab bar (iOS 26).
// Written for cerise.
//
// Sizes are measured from the iOS 27.2 Simulator on an iPhone 17 Pro
// (conformance's hello-glass): a capsule 59 points tall whose bottom is
// 22.5 points above the screen's, centred, with a darker pill behind the
// selected tab. Its items are 86 points apart; the pill is 94.67 points
// wide and 3 and 4 points inside the capsule. Content's safe area ends 84
// points above the bottom of the screen, at the top of the bar.

import UIKit
@_spi(Cerise) import SwiftUICore

/// A tab in a tab view: its label and its content.
@available(iOS 13.0, *)
struct _TabEntry {
  var label: Any
  var content: Any
}

/// Tab content that cerise can list as tabs.
@available(iOS 18.0, *)
protocol _TabEntries {
  @MainActor func _entries(_ out: inout [_TabEntry])
}

@available(iOS 18.0, *)
extension Tab: _TabEntries {
  func _entries(_ out: inout [_TabEntry]) { out.append(_TabEntry(label: label, content: content)) }
}

@available(iOS 18.0, *)
extension TupleTabContent: _TabEntries {
  func _entries(_ out: inout [_TabEntry]) {
    for child in Mirror(reflecting: value).children {
      (child.value as? any _TabEntries)?._entries(&out)
    }
  }
}

@available(iOS 18.0, *)
extension Optional: _TabEntries where Wrapped: TabContent {
  func _entries(_ out: inout [_TabEntry]) {
    if case .some(let content) = self { (content as? any _TabEntries)?._entries(&out) }
  }
}

/// A tab view's content when it is built from tabs.
@available(iOS 13.0, *)
protocol _TabViewContent {
  @MainActor func _tabs() -> [_TabEntry]
}

@available(iOS 18.0, *)
extension TabContentBuilder.Content: _TabViewContent {
  func _tabs() -> [_TabEntry] {
    var out: [_TabEntry] = []
    (content as? any _TabEntries)?._entries(&out)
    return out
  }
}

/// The selected tab's content under a glass tab bar with every tab's label.
@available(iOS 13.0, *)
@MainActor
func _tabBar(_ tabs: [_TabEntry], _ ctx: _BuildContext) -> _Node {
  let selection = ctx.host.box(ctx.path + "#selectedTab", 0)
  let selected = min(max(0, selection.value), tabs.count - 1)
  let content = _single(_buildNodes(any: tabs[selected].content, ctx.child("tab\(selected)")))
  let tint = ctx.env.tint
  let items = tabs.enumerated().map { i, tab -> _TabBarNode.Item in
    var c = ctx.child("tabItem\(i)")
    c.env.foreground = Color(i == selected ? tint : UIColor(red: 0, green: 0, blue: 0, alpha: 1))
    // A Label's icon above its title, as tab bars show them.
    if let label = tab.label as? Label<Text, Image> {
      var iconCtx = c.child("icon")
      iconCtx.env.font = .system(size: _TabBarNode.iconSize)
      var titleCtx = c.child("title")
      titleCtx.env.font = .system(size: 10, weight: .semibold)
      return _TabBarNode.Item(icon: _buildNode(label.icon, iconCtx), title: _buildNode(label.title, titleCtx))
    }
    return _TabBarNode.Item(icon: _single(_buildNodes(any: tab.label, c)), title: nil)
  }
  return _TabBarNode(content: content, items: items, selected: selected) { selection.set($0) }
}

@available(iOS 13.0, *)
final class _TabBarNode: _Node {
  struct Item {
    var icon: _Node
    var title: _Node?
  }

  static let height: CGFloat = 59
  static let bottomGap: CGFloat = 22.5
  /// From the bottom of the screen to the bottom of the content's safe area.
  static let safeBottom: CGFloat = 84
  static let pillWidth: CGFloat = 94.67
  static let itemStep: CGFloat = 86
  static let pillInset = CGSize(width: 4, height: 3)
  static let sideMargin: CGFloat = 21
  static let iconSize: CGFloat = 22
  /// From the top of the bar to the centres of an item's icon and title.
  static let iconCenter: CGFloat = 21
  static let titleCenter: CGFloat = 43.5

  let content: _Node
  let items: [Item]
  let selected: Int
  let select: (Int) -> Void
  private var bar = CGRect.zero
  private var step: CGFloat = 0
  private var pillWidth: CGFloat = 0

  init(content: _Node, items: [Item], selected: Int, select: @escaping (Int) -> Void) {
    self.content = content
    self.items = items
    self.selected = selected
    self.select = select
  }

  override var children: [_Node] { [content] + items.flatMap { [$0.icon] + ($0.title.map { [$0] } ?? []) } }

  override func size(_ p: _Proposal) -> CGSize {
    let s = content.size(p)
    return CGSize(width: p.width ?? s.width, height: p.height ?? s.height)
  }

  /// `safe` with its bottom at the top of the bar.
  private func safeAboveBar(_ safe: CGRect, bounds: CGRect) -> CGRect {
    let bottom = min(safe.maxY, bounds.maxY - Self.safeBottom)
    return CGRect(x: safe.minX, y: safe.minY, width: safe.width, height: max(0, bottom - safe.minY))
  }

  override func place(_ rect: CGRect) {
    frame = rect
    let bounds = _SafeArea.bounds.isEmpty ? rect : _SafeArea.bounds
    let outer = _SafeArea.safe
    _SafeArea.safe = safeAboveBar(outer, bounds: bounds)
    let bottom = min(rect.maxY, bounds.maxY - Self.safeBottom)
    content.place(CGRect(x: rect.minX, y: rect.minY, width: rect.width, height: max(0, bottom - rect.minY)))
    _SafeArea.safe = outer

    // Wide enough for every item, up to the screen's width less margins.
    let n = CGFloat(max(1, items.count))
    let inset = Self.pillInset
    let widest = bounds.width - 2 * Self.sideMargin
    step = Self.itemStep
    pillWidth = Self.pillWidth
    var width = 2 * inset.width + pillWidth + (n - 1) * step
    if width > widest {
      step = (widest - 2 * inset.width) / n
      pillWidth = step
      width = widest
    }
    bar = CGRect(x: (bounds.midX - width / 2).rounded(), y: bounds.maxY - Self.bottomGap - Self.height,
                 width: width, height: Self.height)
    for (i, item) in items.enumerated() {
      let x = slot(i).midX
      let icon = item.icon.size(_Proposal(width: step, height: nil))
      item.icon.place(CGRect(x: x - icon.width / 2, y: bar.minY + Self.iconCenter - icon.height / 2,
                             width: icon.width, height: icon.height))
      if let title = item.title {
        let s = title.size(_Proposal(width: step, height: nil))
        title.place(CGRect(x: (x - s.width / 2).rounded(), y: (bar.minY + Self.titleCenter - s.height / 2).rounded(),
                           width: s.width, height: s.height))
      }
    }
  }

  /// The pill behind item `i`, where it can be tapped.
  private func slot(_ i: Int) -> CGRect {
    let inset = Self.pillInset
    return CGRect(x: bar.minX + inset.width + CGFloat(i) * step, y: bar.minY + inset.height,
                  width: pillWidth, height: bar.height - 2 * inset.height)
  }

  override func render(into host: _RenderTarget) {
    var inner = host
    inner.safeBounds = safeAboveBar(host.safeBounds, bounds: host.bounds)
    content.render(into: inner)

    // The bar: glass over the content, with a hairline edge and a soft
    // shadow. cerise has no blur yet, so the glass is translucent white.
    let capsule = UIView(frame: bar)
    capsule.backgroundColor = UIColor(red: 1, green: 1, blue: 1, alpha: 0.55)
    capsule.layer.cornerRadius = bar.height / 2
    capsule.layer.borderWidth = 2 / 3
    capsule.layer.borderColor = UIColor(red: 0, green: 0, blue: 0, alpha: 0.12).cgColor
    capsule.layer.shadowColor = UIColor(red: 0, green: 0, blue: 0, alpha: 1).cgColor
    capsule.layer.shadowOpacity = 0.08
    capsule.layer.shadowRadius = 10
    capsule.layer.shadowOffset = .zero
    capsule.isUserInteractionEnabled = false
    host.view.addSubview(capsule)

    if items.indices.contains(selected) {
      let r = slot(selected)
      let pill = UIView(frame: r)
      pill.backgroundColor = UIColor(red: 0, green: 0, blue: 0, alpha: 0.08)
      pill.layer.cornerRadius = r.height / 2
      pill.isUserInteractionEnabled = false
      host.view.addSubview(pill)
    }

    for (i, item) in items.enumerated() {
      item.icon.render(into: host)
      item.title?.render(into: host)
      let control = _ButtonControl(frame: slot(i))
      control.accessibilityLabel = "Tab \(i + 1)"
      let select = self.select
      control.action = { select(i) }
      host.view.addSubview(control)
    }
  }
}
