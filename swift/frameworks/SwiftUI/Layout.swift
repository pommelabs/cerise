// cerise's SwiftUI runtime: layout nodes, and the UIKit views that show
// them.
//
// Layout follows SwiftUI's documented model: a parent proposes a size to
// each child (either dimension may be unspecified), the child chooses its
// own size, and the parent places it. Written for cerise.

import UIKit
@_spi(Cerise) import SwiftUICore

/// A proposed size; nil means "your ideal size".
struct _Proposal {
  var width: CGFloat?
  var height: CGFloat?

  static let unspecified = _Proposal(width: nil, height: nil)

  func inset(by i: UIEdgeInsets) -> _Proposal {
    _Proposal(width: width.map { max(0, $0 - i.left - i.right) },
              height: height.map { max(0, $0 - i.top - i.bottom) })
  }
}

/// A laid-out piece of the view tree.
@available(iOS 13.0, *)
@MainActor
class _Node {
  /// Where the node was placed, in the host view's coordinates.
  var frame = CGRect.zero

  /// The size the node chooses for `proposal`.
  func size(_ proposal: _Proposal) -> CGSize { .zero }

  /// Places the node, and its children, in `rect`.
  func place(_ rect: CGRect) { frame = rect }

  /// Adds the UIKit views that show the node to `host`.
  func render(into host: _RenderTarget) {}

  /// What the node's views describe, for accessibility.
  var children: [_Node] { [] }
}

/// Where nodes put their UIKit views: the host view, with the safe area
/// that backgrounds may extend into.
@available(iOS 13.0, *)
@MainActor
struct _RenderTarget {
  var view: UIView
  /// The host view's bounds, and its bounds inside the safe area.
  var bounds: CGRect
  var safeBounds: CGRect
}

// MARK: - Leaves

@available(iOS 13.0, *)
final class _TextNode: _Node {
  let string: String
  let font: UIFont
  let color: UIColor
  let alignment: TextAlignment
  /// Per-run colors and underlines, for an attributed `Text`.
  let attributed: NSAttributedString?
  /// Extra space between lines.
  let lineSpacing: CGFloat

  init(string: String, font: UIFont, color: UIColor, alignment: TextAlignment = .center,
       attributed: NSAttributedString? = nil, lineSpacing: CGFloat = 0) {
    self.string = string
    self.font = font
    self.color = color
    self.alignment = alignment
    self.attributed = attributed
    self.lineSpacing = lineSpacing
  }

  private func makeLabel() -> UILabel {
    let label = UILabel()
    label.text = string
    label.font = font
    label.textColor = color
    if let attributed { label.attributedText = attributed }
    label.numberOfLines = 0
    label.textAlignment = switch alignment {
    case .leading: .natural
    case .center: .center
    case .trailing: .right
    }
    if lineSpacing > 0 {
      let text = NSMutableAttributedString(attributedString: label.attributedText
        ?? NSAttributedString(string: string, attributes: [.font: font, .foregroundColor: color]))
      let paragraph = NSMutableParagraphStyle()
      paragraph.lineSpacing = lineSpacing
      paragraph.alignment = label.textAlignment
      text.addAttribute(.paragraphStyle, value: paragraph, range: NSRange(location: 0, length: text.length))
      label.attributedText = text
    }
    return label
  }

  private var measured: [String: CGSize] = [:]

  override func size(_ p: _Proposal) -> CGSize {
    let limit = CGSize(width: p.width ?? .greatestFiniteMagnitude,
                       height: .greatestFiniteMagnitude)
    let key = "\(limit.width)"
    if let s = measured[key] { return s }
    let fit = makeLabel().sizeThatFits(limit)
    let s = CGSize(width: ceil(min(fit.width, limit.width)), height: ceil(fit.height))
    measured[key] = s
    return s
  }

  override func render(into host: _RenderTarget) {
    let label = makeLabel()
    label.frame = frame
    host.view.addSubview(label)
  }
}

@available(iOS 13.0, *)
final class _ImageNode: _Node {
  let image: UIImage?
  /// Whether the image fills what it is offered (`resizable()`), rather
  /// than keeping its own size.
  let resizable: Bool
  /// The colour a template image is drawn in.
  let tint: UIColor?
  /// The gradient a template image is drawn in instead, for a
  /// `LinearGradient` foreground style: its stops and end points.
  let gradient: (stops: [(UIColor, CGFloat)], start: UnitPoint, end: UnitPoint)?

  init(image: UIImage?, resizable: Bool = false, tint: UIColor? = nil,
       gradient: (stops: [(UIColor, CGFloat)], start: UnitPoint, end: UnitPoint)? = nil) {
    self.image = image
    self.resizable = resizable
    self.tint = tint
    self.gradient = gradient
  }

  override func size(_ p: _Proposal) -> CGSize {
    let own = image?.size ?? .zero
    guard resizable else { return own }
    return CGSize(width: p.width ?? own.width, height: p.height ?? own.height)
  }

  override func render(into host: _RenderTarget) {
    let view: UIImageView
    if let gradient, let image, let filled = Self.fill(image, with: gradient) {
      view = UIImageView(image: filled)
    } else if let tint, let image {
      view = UIImageView(image: image.withRenderingMode(.alwaysTemplate))
      view.tintColor = tint
    } else {
      view = UIImageView(image: image)
    }
    view.contentMode = .scaleToFill
    view.frame = frame
    host.view.addSubview(view)
  }
}

extension _ImageNode {
  /// `image`'s shape filled with `gradient`: each pixel keeps its alpha
  /// and takes the gradient's colour where it falls between the end points.
  static func fill(_ image: UIImage,
                   with gradient: (stops: [(UIColor, CGFloat)], start: UnitPoint, end: UnitPoint)) -> UIImage? {
    guard let cg = image.cgImage, !gradient.stops.isEmpty else { return nil }
    let w = cg.width, h = cg.height
    guard w > 0, h > 0,
          let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                              space: CGColorSpaceCreateDeviceRGB(),
                              bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
    ctx.draw(cg, in: CGRect(x: 0, y: 0, width: w, height: h))
    guard let data = ctx.data else { return nil }
    let px = data.bindMemory(to: UInt8.self, capacity: w * h * 4)
    let stops: [(r: CGFloat, g: CGFloat, b: CGFloat, a: CGFloat, at: CGFloat)] = gradient.stops.map { c, at in
      var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
      c.getRed(&r, green: &g, blue: &b, alpha: &a)
      return (r, g, b, a, at)
    }.sorted { $0.at < $1.at }
    let dx = gradient.end.x - gradient.start.x, dy = gradient.end.y - gradient.start.y
    let len2 = max(dx * dx + dy * dy, 1e-9)
    for y in 0..<h {
      for x in 0..<w {
        let i = (y * w + x) * 4
        let alpha = CGFloat(px[i + 3]) / 255
        if alpha == 0 { continue }
        let u = (CGFloat(x) + 0.5) / CGFloat(w), v = (CGFloat(y) + 0.5) / CGFloat(h)
        let t = min(max(((u - gradient.start.x) * dx + (v - gradient.start.y) * dy) / len2, 0), 1)
        var lo = stops[0], hi = stops[stops.count - 1]
        for (k, s) in stops.enumerated() where s.at >= t {
          hi = s
          lo = k > 0 ? stops[k - 1] : s
          break
        }
        let span = hi.at - lo.at
        let f = span > 0 ? (t - lo.at) / span : 0
        let a = (lo.a + (hi.a - lo.a) * f) * alpha
        px[i] = UInt8(max(0, min(255, (lo.r + (hi.r - lo.r) * f) * a * 255)))
        px[i + 1] = UInt8(max(0, min(255, (lo.g + (hi.g - lo.g) * f) * a * 255)))
        px[i + 2] = UInt8(max(0, min(255, (lo.b + (hi.b - lo.b) * f) * a * 255)))
        px[i + 3] = UInt8(max(0, min(255, a * 255)))
      }
    }
    guard let out = ctx.makeImage() else { return nil }
    return UIImage(cgImage: out, scale: image.scale, orientation: .up)
  }
}

/// A stand-in for an SF Symbol: a ring in the symbol's color.
@available(iOS 13.0, *)
final class _SymbolNode: _Node {
  let name: String
  let side: CGFloat
  let color: UIColor

  init(name: String, side: CGFloat, color: UIColor) {
    self.name = name
    self.side = side
    self.color = color
  }

  override func size(_ p: _Proposal) -> CGSize { CGSize(width: side, height: side) }

  override func render(into host: _RenderTarget) {
    let view = UIView(frame: frame.insetBy(dx: 1, dy: 1))
    view.layer.cornerRadius = (side - 2) / 2
    view.layer.borderWidth = max(1.5, side / 12)
    view.layer.borderColor = color.cgColor
    view.accessibilityLabel = name
    host.view.addSubview(view)
  }
}

/// A color as a view: it fills what it is offered.
@available(iOS 13.0, *)
final class _ColorNode: _Node {
  let color: UIColor

  init(color: UIColor) { self.color = color }

  override func size(_ p: _Proposal) -> CGSize {
    CGSize(width: p.width ?? 10, height: p.height ?? 10)
  }

  override func render(into host: _RenderTarget) {
    let view = UIView(frame: frame)
    view.backgroundColor = color
    host.view.addSubview(view)
  }
}

/// A `LinearGradient` view: fills what it is offered, drawn by a
/// `CAGradientLayer`.
@available(iOS 13.0, *)
final class _GradientNode: _Node {
  let stops: [(UIColor, CGFloat)]
  let start: UnitPoint
  let end: UnitPoint

  init(stops: [(UIColor, CGFloat)], start: UnitPoint, end: UnitPoint) {
    self.stops = stops
    self.start = start
    self.end = end
  }

  override func size(_ p: _Proposal) -> CGSize {
    CGSize(width: p.width ?? 10, height: p.height ?? 10)
  }

  override func render(into host: _RenderTarget) {
    let view = UIView(frame: frame)
    let layer = CAGradientLayer()
    layer.frame = CGRect(origin: .zero, size: frame.size)
    layer.colors = stops.map { $0.0.cgColor }
    layer.locations = stops.map { NSNumber(value: Double($0.1)) }
    layer.startPoint = CGPoint(x: start.x, y: start.y)
    layer.endPoint = CGPoint(x: end.x, y: end.y)
    view.layer.addSublayer(layer)
    view.isUserInteractionEnabled = false
    host.view.addSubview(view)
  }
}

// MARK: - Containers

@available(iOS 13.0, *)
final class _StackNode: _Node {
  enum Axis { case vertical, horizontal }
  let axis: Axis
  /// 0, 1, 2: leading (top), center, trailing (bottom).
  let alignment: Int
  /// The spacing the stack was given, if any.
  let spacing: CGFloat?
  let items: [_Node]
  /// The space after each child but the last.
  let gaps: [CGFloat]

  init(axis: Axis, alignment: Int, spacing: CGFloat?, children: [_Node]) {
    self.axis = axis
    self.alignment = alignment
    self.spacing = spacing
    self.items = children
    // Without a spacing, the stack picks one for each pair of neighbors:
    // Apple's default between most views on iPhone is 8, but a spacer
    // (even one given a frame or padding) asks for none, so a
    // `Spacer().frame(height: 20)` makes a gap of exactly 20.
    let spacers = children.map { _spacer(in: $0) }
    self.gaps = children.indices.dropLast().map { i in
      if let spacing { return spacing }
      return spacers[i] != nil || spacers[i + 1] != nil ? 0 : 8
    }
    super.init()
    // Spacers grow, and dividers lie across, along the stack's axis.
    for (c, spacer) in zip(children, spacers) {
      spacer?.axis = axis
      (c as? _DividerNode)?.axis = axis
    }
  }

  override var children: [_Node] { items }

  private var totalGap: CGFloat { gaps.reduce(0, +) }

  private func main(_ s: CGSize) -> CGFloat { axis == .vertical ? s.height : s.width }
  private func cross(_ s: CGSize) -> CGFloat { axis == .vertical ? s.width : s.height }
  private func proposal(main m: CGFloat?, cross c: CGFloat?) -> _Proposal {
    axis == .vertical ? _Proposal(width: c, height: m) : _Proposal(width: m, height: c)
  }

  /// The children's sizes for `p`: as SwiftUI does, the least flexible
  /// children are offered their share of the space first, and the rest is
  /// shared among the others.
  private func sizes(_ p: _Proposal) -> [CGSize] {
    let pm = axis == .vertical ? p.height : p.width
    let pc = axis == .vertical ? p.width : p.height
    guard let available = pm else {
      return items.map { $0.size(proposal(main: nil, cross: pc)) }
    }
    let flexibility = items.map { item -> CGFloat in
      let lo = main(item.size(proposal(main: 0, cross: pc)))
      let hi = main(item.size(proposal(main: .infinity, cross: pc)))
      return hi - lo
    }
    var remaining = available - totalGap
    var result = Array(repeating: CGSize.zero, count: items.count)
    let order = items.indices.sorted { flexibility[$0] < flexibility[$1] }
    for (n, i) in order.enumerated() {
      let share = max(0, remaining) / CGFloat(order.count - n)
      let s = items[i].size(proposal(main: share, cross: pc))
      result[i] = s
      remaining -= main(s)
    }
    return result
  }

  override func size(_ p: _Proposal) -> CGSize {
    let s = sizes(p)
    let m = s.map(main).reduce(0, +) + totalGap
    let c = s.map(cross).max() ?? 0
    return axis == .vertical ? CGSize(width: c, height: m) : CGSize(width: m, height: c)
  }

  override func place(_ rect: CGRect) {
    frame = rect
    let s = sizes(_Proposal(width: rect.width, height: rect.height))
    var offset: CGFloat = 0
    for (i, (item, size)) in zip(items, s).enumerated() {
      let crossSpace = axis == .vertical ? rect.width : rect.height
      let c = cross(size)
      let crossOffset: CGFloat = switch alignment {
      case 0: 0
      case 2: crossSpace - c
      default: ((crossSpace - c) / 2).rounded()
      }
      let origin = axis == .vertical
        ? CGPoint(x: rect.minX + crossOffset, y: rect.minY + offset)
        : CGPoint(x: rect.minX + offset, y: rect.minY + crossOffset)
      item.place(CGRect(origin: origin, size: size))
      offset += main(size) + (i < gaps.count ? gaps[i] : 0)
    }
  }

  override func render(into host: _RenderTarget) {
    for item in items { item.render(into: host) }
  }
}

/// The spacer `node` is, looking through the frames and padding around it.
@available(iOS 13.0, *)
func _spacer(in node: _Node) -> _SpacerNode? {
  switch node {
  case let spacer as _SpacerNode: spacer
  case let padded as _PaddingNode: _spacer(in: padded.child)
  case let framed as _FrameNode: _spacer(in: framed.child)
  default: nil
  }
}

@available(iOS 13.0, *)
final class _PaddingNode: _Node {
  let insets: UIEdgeInsets
  let child: _Node

  init(insets: UIEdgeInsets, child: _Node) {
    self.insets = insets
    self.child = child
  }

  override var children: [_Node] { [child] }

  override func size(_ p: _Proposal) -> CGSize {
    let s = child.size(p.inset(by: insets))
    return CGSize(width: s.width + insets.left + insets.right,
                  height: s.height + insets.top + insets.bottom)
  }

  override func place(_ rect: CGRect) {
    frame = rect
    child.place(_inset(rect, insets))
  }

  override func render(into host: _RenderTarget) { child.render(into: host) }
}

/// `fixedSize(horizontal:vertical:)`: the content at its ideal size on
/// the fixed axes, whatever it's offered.
@available(iOS 13.0, *)
final class _FixedSizeNode: _Node {
  let horizontal: Bool
  let vertical: Bool
  let child: _Node

  init(horizontal: Bool, vertical: Bool, child: _Node) {
    self.horizontal = horizontal
    self.vertical = vertical
    self.child = child
  }

  override var children: [_Node] { [child] }

  private func proposal(_ p: _Proposal) -> _Proposal {
    _Proposal(width: horizontal ? nil : p.width, height: vertical ? nil : p.height)
  }

  override func size(_ p: _Proposal) -> CGSize { child.size(proposal(p)) }

  override func place(_ rect: CGRect) {
    frame = rect
    let s = child.size(proposal(_Proposal(width: rect.width, height: rect.height)))
    child.place(CGRect(x: rect.midX - s.width / 2, y: rect.midY - s.height / 2,
                       width: s.width, height: s.height))
  }

  override func render(into host: _RenderTarget) { child.render(into: host) }
}

/// Reports the size its content is placed at.
@available(iOS 13.0, *)
final class _GeometryNode: _Node {
  let child: _Node
  let placed: (CGSize) -> Void

  init(child: _Node, placed: @escaping (CGSize) -> Void) {
    self.child = child
    self.placed = placed
  }

  override var children: [_Node] { [child] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }

  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
    placed(rect.size)
  }

  override func render(into host: _RenderTarget) { child.render(into: host) }
}

@available(iOS 13.0, *)
final class _FrameNode: _Node {
  typealias Limits = (min: CGFloat?, ideal: CGFloat?, max: CGFloat?)
  let width: Limits
  let height: Limits
  /// `frame(width:height:)`, whose sizes are exact, rather than limits.
  let fixed: Bool
  let alignment: Alignment
  let child: _Node

  init(width: Limits, height: Limits, fixed: Bool, alignment: Alignment, child: _Node) {
    self.width = width
    self.height = height
    self.fixed = fixed
    self.alignment = alignment
    self.child = child
  }

  override var children: [_Node] { [child] }

  /// What the frame offers its child in one dimension.
  private func offer(_ p: CGFloat?, _ l: Limits) -> CGFloat? {
    if fixed { return l.ideal ?? p }
    guard let p else { return l.ideal }
    var v = p
    if let mx = l.max { v = min(v, mx) }
    if let mn = l.min { v = max(v, mn) }
    return v
  }

  /// The frame's size in one dimension, given its child's.
  private func dimension(_ p: CGFloat?, _ l: Limits, _ child: CGFloat) -> CGFloat {
    if fixed { return l.ideal ?? child }
    if l.min == nil && l.max == nil { return child }
    // Without a minimum the frame is at least as small as its child (or its
    // maximum); without a maximum, at least as large.
    let lower = l.min ?? Swift.min(child, l.max ?? child)
    let upper = l.max ?? Swift.max(child, l.min ?? child)
    let wanted = p ?? l.ideal ?? child
    return Swift.min(upper, Swift.max(lower, wanted))
  }

  override func size(_ p: _Proposal) -> CGSize {
    let c = child.size(_Proposal(width: offer(p.width, width), height: offer(p.height, height)))
    return CGSize(width: dimension(p.width, width, c.width),
                  height: dimension(p.height, height, c.height))
  }

  override func place(_ rect: CGRect) {
    frame = rect
    let c = child.size(_Proposal(width: offer(rect.width, width), height: offer(rect.height, height)))
    child.place(_align(c, in: rect, alignment))
  }

  override func render(into host: _RenderTarget) { child.render(into: host) }
}

/// `rect` less `insets`.
func _inset(_ rect: CGRect, _ insets: UIEdgeInsets) -> CGRect {
  CGRect(x: rect.minX + insets.left, y: rect.minY + insets.top,
         width: max(0, rect.width - insets.left - insets.right),
         height: max(0, rect.height - insets.top - insets.bottom))
}

/// Where a child of size `size` goes in `rect` with `alignment`.
@available(iOS 13.0, *)
func _align(_ size: CGSize, in rect: CGRect, _ alignment: Alignment) -> CGRect {
  let x: CGFloat = switch alignment.horizontal.key {
  case 0: rect.minX
  case 2: rect.maxX - size.width
  default: (rect.minX + (rect.width - size.width) / 2).rounded()
  }
  let y: CGFloat = switch alignment.vertical.key {
  case 0: rect.minY
  case 2: rect.maxY - size.height
  default: (rect.minY + (rect.height - size.height) / 2).rounded()
  }
  return CGRect(origin: CGPoint(x: x, y: y), size: size)
}

@available(iOS 13.0, *)
final class _BackgroundNode: _Node {
  let color: UIColor
  let ignoredEdges: Edge.Set
  let child: _Node

  init(color: UIColor, ignoredEdges: Edge.Set, child: _Node) {
    self.color = color
    self.ignoredEdges = ignoredEdges
    self.child = child
  }

  override var children: [_Node] { [child] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
  }

  override func render(into host: _RenderTarget) {
    let view = UIView(frame: _extend(frame, into: host, edges: ignoredEdges))
    view.backgroundColor = color
    host.view.addSubview(view)
    child.render(into: host)
  }
}

/// The host's bounds and safe area while a tree is placed, so a
/// `GeometryReader` can tell how far the safe area reaches into it. A
/// navigation bar moves the top of the safe area down to its bottom.
@available(iOS 13.0, *)
@MainActor
enum _SafeArea {
  static var bounds: CGRect = .zero
  static var safe: CGRect = .zero

  /// The insets of the safe area for a view at `rect`: on each edge it
  /// touches, the distance from the safe area's edge to the host's.
  static func insets(of rect: CGRect) -> EdgeInsets {
    guard !bounds.isEmpty else { return EdgeInsets() }
    return EdgeInsets(
      top: rect.minY <= safe.minY + 0.5 ? max(0, safe.minY - bounds.minY) : 0,
      leading: rect.minX <= safe.minX + 0.5 ? max(0, safe.minX - bounds.minX) : 0,
      bottom: rect.maxY >= safe.maxY - 0.5 ? max(0, bounds.maxY - safe.maxY) : 0,
      trailing: rect.maxX >= safe.maxX - 0.5 ? max(0, bounds.maxX - safe.maxX) : 0)
  }
}

/// `rect` extended into the safe area on the `edges` where it touches it.
@available(iOS 13.0, *)
@MainActor
func _extend(_ rect: CGRect, into host: _RenderTarget, edges: Edge.Set) -> CGRect {
  let safe = host.safeBounds, full = host.bounds
  // A frame laid out to a safe area edge at a fraction of a point (below
  // a 69.33pt bar) can come out rounded a little short of it.
  let slack: CGFloat = 0.5
  var r = rect
  if edges.contains(.top) && r.minY <= safe.minY + slack {
    r.size.height += r.minY - full.minY
    r.origin.y = full.minY
  }
  if edges.contains(.leading) && r.minX <= safe.minX + slack {
    r.size.width += r.minX - full.minX
    r.origin.x = full.minX
  }
  if edges.contains(.bottom) && r.maxY >= safe.maxY - slack { r.size.height = full.maxY - r.minY }
  if edges.contains(.trailing) && r.maxX >= safe.maxX - slack { r.size.width = full.maxX - r.minX }
  return r
}

/// `ignoresSafeArea(_:edges:)`: the content is laid out in the safe area
/// and then extended into it.
@available(iOS 13.0, *)
final class _SafeAreaIgnoringNode: _Node {
  let edges: Edge.Set
  let child: _Node

  init(edges: Edge.Set, child: _Node) {
    self.edges = edges
    self.child = child
  }

  override var children: [_Node] { [child] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
  }

  override func render(into host: _RenderTarget) {
    let extended = _extend(frame, into: host, edges: edges)
    if extended != frame { child.place(extended) }
    child.render(into: host)
  }
}

/// A `GeometryEffect`: its content where it would be, moved by the
/// effect's translation. Scaling, rotation and perspective aren't drawn.
@available(iOS 13.0, *)
final class _GeometryEffectNode: _Node {
  let child: _Node
  let effect: (CGSize) -> ProjectionTransform

  init(child: _Node, effect: @escaping (CGSize) -> ProjectionTransform) {
    self.child = child
    self.effect = effect
  }

  override var children: [_Node] { [child] }

  override func size(_ p: _Proposal) -> CGSize { child.size(p) }

  override func place(_ rect: CGRect) {
    frame = rect
    let t = effect(rect.size)
    child.place(rect.offsetBy(dx: t.m31, dy: t.m32))
  }

  override func render(into host: _RenderTarget) { child.render(into: host) }
}

@available(iOS 13.0, *)
final class _HiddenNode: _Node {
  let child: _Node
  init(child: _Node) { self.child = child }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
}

@available(iOS 13.0, *)
final class _OverlayNode: _Node {
  let child: _Node
  let overlay: _Node
  let alignment: Alignment

  init(child: _Node, overlay: _Node, alignment: Alignment) {
    self.child = child
    self.overlay = overlay
    self.alignment = alignment
  }

  override var children: [_Node] { [child, overlay] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
    let s = overlay.size(_Proposal(width: rect.width, height: rect.height))
    overlay.place(_align(s, in: rect, alignment))
  }

  override func render(into host: _RenderTarget) {
    child.render(into: host)
    overlay.render(into: host)
  }
}

/// A ZStack: its children overlaid, each aligned in the stack's frame,
/// which is as large as the largest child.
@available(iOS 13.0, *)
final class _ZStackNode: _Node {
  let alignment: Alignment
  let items: [_Node]

  init(alignment: Alignment, children: [_Node]) {
    self.alignment = alignment
    self.items = children
  }

  override var children: [_Node] { items }

  override func size(_ p: _Proposal) -> CGSize {
    let sizes = items.map { $0.size(p) }
    return CGSize(width: sizes.map(\.width).max() ?? 0, height: sizes.map(\.height).max() ?? 0)
  }

  override func place(_ rect: CGRect) {
    frame = rect
    for item in items {
      let s = item.size(_Proposal(width: rect.width, height: rect.height))
      item.place(_align(s, in: rect, alignment))
    }
  }

  override func render(into host: _RenderTarget) {
    for item in items { item.render(into: host) }
  }
}

/// A view drawn behind another, in the other's frame.
@available(iOS 13.0, *)
final class _UnderlayNode: _Node {
  let child: _Node
  let underlay: _Node
  let alignment: Alignment

  init(child: _Node, underlay: _Node, alignment: Alignment) {
    self.child = child
    self.underlay = underlay
    self.alignment = alignment
  }

  override var children: [_Node] { [underlay, child] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
    let s = underlay.size(_Proposal(width: rect.width, height: rect.height))
    underlay.place(_align(s, in: rect, alignment))
  }

  override func render(into host: _RenderTarget) {
    underlay.render(into: host)
    child.render(into: host)
  }
}

/// A shape: it fills what it is offered with a color.
@available(iOS 13.0, *)
final class _ShapeNode: _Node {
  let path: (CGRect) -> CGPath
  let color: UIColor

  init(path: @escaping (CGRect) -> CGPath, color: UIColor) {
    self.path = path
    self.color = color
  }

  override func size(_ p: _Proposal) -> CGSize {
    CGSize(width: p.width ?? 10, height: p.height ?? 10)
  }

  override func render(into host: _RenderTarget) {
    let view = UIView(frame: frame)
    let layer = CAShapeLayer()
    layer.path = path(CGRect(origin: .zero, size: frame.size))
    layer.fillColor = color.cgColor
    view.layer.addSublayer(layer)
    host.view.addSubview(view)
  }
}

/// A view drawn with an opacity, a clipping shape or both.
@available(iOS 13.0, *)
final class _LayerNode: _Node {
  let alpha: CGFloat
  let clip: ((CGRect) -> CGPath)?
  let child: _Node

  init(alpha: CGFloat, clip: ((CGRect) -> CGPath)?, child: _Node) {
    self.alpha = alpha
    self.clip = clip
    self.child = child
  }

  override var children: [_Node] { [child] }
  override func size(_ p: _Proposal) -> CGSize { child.size(p) }
  override func place(_ rect: CGRect) {
    frame = rect
    child.place(rect)
  }

  override func render(into host: _RenderTarget) {
    // The child's views go in a container that covers the host view, so
    // their frames stay in the host's coordinates.
    let container = UIView(frame: host.view.bounds)
    container.alpha = alpha
    if let clip {
      let mask = CAShapeLayer()
      let local = frame.offsetBy(dx: -host.view.bounds.minX, dy: -host.view.bounds.minY)
      let shape = CGMutablePath()
      let move = CGAffineTransform(a: 1, b: 0, c: 0, d: 1, tx: local.minX, ty: local.minY)
      shape.addPath(clip(CGRect(origin: .zero, size: frame.size)), transform: move)
      mask.path = shape
      container.layer.mask = mask
    }
    host.view.addSubview(container)
    var inner = host
    inner.view = container
    child.render(into: inner)
  }
}

/// A view kept at an aspect ratio: its own, or the one given.
@available(iOS 13.0, *)
final class _AspectRatioNode: _Node {
  let ratio: CGFloat?
  let fill: Bool
  let child: _Node

  init(ratio: CGFloat?, fill: Bool, child: _Node) {
    self.ratio = ratio
    self.fill = fill
    self.child = child
  }

  override var children: [_Node] { [child] }

  private func fitted(_ p: _Proposal) -> _Proposal {
    let ideal = child.size(.unspecified)
    let r = ratio ?? (ideal.height > 0 ? ideal.width / ideal.height : 1)
    guard r > 0 else { return p }
    switch (p.width, p.height) {
    case let (w?, h?):
      let byWidth = CGSize(width: w, height: w / r)
      let byHeight = CGSize(width: h * r, height: h)
      let useWidth = fill ? byWidth.height >= h : byWidth.height <= h
      let s = useWidth ? byWidth : byHeight
      return _Proposal(width: s.width, height: s.height)
    case let (w?, nil): return _Proposal(width: w, height: w / r)
    case let (nil, h?): return _Proposal(width: h * r, height: h)
    case (nil, nil): return _Proposal(width: ideal.width, height: ideal.width / r)
    }
  }

  override func size(_ p: _Proposal) -> CGSize { child.size(fitted(p)) }
  override func place(_ rect: CGRect) {
    frame = rect
    let s = child.size(fitted(_Proposal(width: rect.width, height: rect.height)))
    child.place(_align(s, in: rect, .center))
  }
  override func render(into host: _RenderTarget) { child.render(into: host) }
}

// MARK: - Buttons

@available(iOS 13.0, *)
final class _ButtonNode: _Node {
  let label: _Node
  let action: () -> Void
  /// The fill of a `.borderedProminent` button; nil for a plain one.
  let prominent: UIColor?
  /// How a `.glass` or `.glassProminent` button is drawn.
  struct Glass {
    /// The prominent style's tint; nil for `.glass`.
    var tint: UIColor?
    /// `controlSize(.large)` or larger.
    var large: Bool
    var shape: ButtonBorderShape.Kind
  }
  let glass: Glass?

  init(label: _Node, action: @escaping () -> Void, prominent: UIColor?, glass: Glass? = nil) {
    self.label = label
    self.action = action
    self.prominent = prominent
    self.glass = glass
  }

  override var children: [_Node] { [label] }

  /// A large glass button's height and a large circular one's side,
  /// measured from the iOS 26 Simulator.
  static let largeGlassHeight: CGFloat = 50.33
  static let largeGlassCircle: CGFloat = 46.67

  /// A bordered button's label sits in a capsule, 7 points from its top
  /// and bottom and 14 from its sides, as Apple's does on iPhone. A large
  /// glass button's is 20 points from its sides.
  private var insets: UIEdgeInsets {
    if let glass {
      return glass.large ? UIEdgeInsets(top: 0, left: 20, bottom: 0, right: 20)
        : UIEdgeInsets(top: 7, left: 14, bottom: 7, right: 14)
    }
    return prominent == nil ? .zero : UIEdgeInsets(top: 7, left: 14, bottom: 7, right: 14)
  }

  override func size(_ p: _Proposal) -> CGSize {
    let i = insets
    let s = label.size(p.inset(by: i))
    guard let glass else {
      return CGSize(width: s.width + i.left + i.right, height: s.height + i.top + i.bottom)
    }
    var size = CGSize(width: s.width + i.left + i.right, height: s.height + i.top + i.bottom)
    if glass.large { size.height = max(s.height, Self.largeGlassHeight) }
    if glass.shape == .circle {
      let side = glass.large ? Self.largeGlassCircle : max(s.width, s.height) + i.top + i.bottom
      size = CGSize(width: side, height: side)
    }
    return size
  }

  override func place(_ rect: CGRect) {
    frame = rect
    // A button given more room than its label, such as a bar button's
    // whole glass circle, keeps its label's size, centred.
    // A circular glass button's label is centred in the whole circle.
    let inner = glass?.shape == .circle ? rect : _inset(rect, insets)
    let s = label.size(_Proposal(width: inner.width, height: inner.height))
    label.place(_align(CGSize(width: min(s.width, inner.width), height: min(s.height, inner.height)),
                       in: inner, .center))
  }

  override func render(into host: _RenderTarget) {
    if let glass {
      let radius: CGFloat = switch glass.shape {
      case .roundedRectangle(let r): r ?? 12
      default: frame.height / 2
      }
      if let tint = glass.tint {
        // A prominent glass button shows its tint solid: Firefox's VPN
        // sheet's Violet50 (118,78,221) button reads (116,76,220) in the
        // iOS 27.2 Simulator.
        let fill = UIView(frame: frame)
        fill.backgroundColor = tint
        fill.layer.cornerRadius = radius
        fill.isUserInteractionEnabled = false
        host.view.addSubview(fill)
      } else {
        host.view.addSubview(_glassView(frame, cornerRadius: radius))
      }
    }
    let control = _ButtonControl(frame: frame)
    control.action = action
    if let prominent {
      control.backgroundColor = prominent
      control.layer.cornerRadius = frame.height / 2
    }
    host.view.addSubview(control)
    // The label's views go in the control, so that touches on them reach
    // it; their frames are in the host's coordinates, so shift them.
    let inner = _RenderTarget(view: control, bounds: host.bounds, safeBounds: host.safeBounds)
    label.place(label.frame.offsetBy(dx: -frame.minX, dy: -frame.minY))
    label.render(into: inner)
    for sub in control.subviews { sub.isUserInteractionEnabled = false }
  }
}

/// The UIKit control behind a SwiftUI button.
@available(iOS 13.0, *)
@objc(_CeriseSwiftUIButton)
final class _ButtonControl: UIControl {
  var action: (() -> Void)?

  override init(frame: CGRect) {
    super.init(frame: frame)
    addTarget(self, action: #selector(tapped), for: .touchUpInside)
  }

  required init?(coder: NSCoder) { fatalError("init(coder:) is not supported") }

  @objc func tapped() {
    action?()
    _GraphHost.flushAll()
  }
}

// MARK: - Navigation bars

/// A navigation view: its root below the bar, which shows the toolbar's
/// items as glass circles at its sides, 15.33 points from its top and
/// 14.67 from its sides, 8 points apart.
@available(iOS 13.0, *)
final class _NavigationNode: _Node {
  /// Measured in the iOS 27.2 Simulator (iPhone 16 Pro): Firefox's VPN
  /// sheet, a `NavigationView` with only a toolbar item, starts its
  /// scrolling content 69.33pt below the sheet's top edge, where its
  /// 24pt top padding puts the hero image (370.33pt on screen, the sheet's
  /// edge at 273pt and the image's own 4pt inset).
  static let barHeight: CGFloat = 69.33
  static let itemTop: CGFloat = 15.33
  static let itemSide: CGFloat = 14.67
  static let itemSpacing: CGFloat = 8

  /// A bottom toolbar's items: 48-point glass circles whose bottoms are
  /// 28 points above the screen's, 27.67 points from its sides (measured
  /// in the iOS 27.2 Simulator, iPhone 17 Pro).
  static let bottomGap: CGFloat = 28
  static let bottomSide: CGFloat = 27.67

  let content: _Node
  let leading: [_Node]
  let trailing: [_Node]
  let bottomLeading: [_Node]
  let bottomTrailing: [_Node]

  init(content: _Node, leading: [_Node], trailing: [_Node],
       bottomLeading: [_Node] = [], bottomTrailing: [_Node] = []) {
    self.content = content
    self.leading = leading
    self.trailing = trailing
    self.bottomLeading = bottomLeading
    self.bottomTrailing = bottomTrailing
  }

  override var children: [_Node] { [content] + leading + trailing + bottomLeading + bottomTrailing }

  override func size(_ p: _Proposal) -> CGSize {
    let bar = Self.barHeight
    let s = content.size(_Proposal(width: p.width, height: p.height.map { max(0, $0 - bar) }))
    return CGSize(width: p.width ?? s.width, height: p.height ?? (s.height + bar))
  }

  /// The safe area of what the bar sits over: below the bar, when the bar
  /// is at the top of the safe area.
  private func safeBelowBar(_ safe: CGRect) -> CGRect {
    guard frame.minY <= safe.minY + 0.5 else { return safe }
    let top = frame.minY + Self.barHeight
    return CGRect(x: safe.minX, y: top, width: safe.width, height: max(0, safe.maxY - top))
  }

  override func place(_ rect: CGRect) {
    frame = rect
    let bar = Self.barHeight
    let outer = _SafeArea.safe
    _SafeArea.safe = safeBelowBar(outer)
    // The root is centred below the bar, as a window centres its root.
    let area = CGRect(x: rect.minX, y: rect.minY + bar, width: rect.width, height: max(0, rect.height - bar))
    let fit = content.size(_Proposal(width: area.width, height: area.height))
    content.place(_align(CGSize(width: min(fit.width, area.width), height: min(fit.height, area.height)),
                         in: area, .center))
    _SafeArea.safe = outer
    // Under the status bar, a bar's items start at the top of the safe
    // area (measured in the iOS 27.2 Simulator, iPhone 17 Pro); in a sheet,
    // which has no status bar, they start lower.
    let underStatusBar = !_SafeArea.bounds.isEmpty && rect.minY > _SafeArea.bounds.minY + 0.5
    let itemTop = underStatusBar ? 0 : Self.itemTop
    var x = rect.minX + Self.itemSide
    for item in leading {
      let s = item.size(_Proposal(width: nil, height: nil))
      item.place(CGRect(x: x, y: rect.minY + itemTop, width: s.width, height: s.height))
      x += s.width + Self.itemSpacing
    }
    var right = rect.maxX - Self.itemSide
    for item in trailing.reversed() {
      let s = item.size(_Proposal(width: nil, height: nil))
      right -= s.width
      item.place(CGRect(x: right, y: rect.minY + itemTop, width: s.width, height: s.height))
      right -= Self.itemSpacing
    }
    // The bottom toolbar sits at the bottom of the screen, over whatever
    // is there (a tab bar's content area ends above it).
    let screen = _SafeArea.bounds.isEmpty ? rect : _SafeArea.bounds
    let bottom = screen.maxY - Self.bottomGap
    x = screen.minX + Self.bottomSide
    for item in bottomLeading {
      let s = item.size(_Proposal(width: nil, height: nil))
      item.place(CGRect(x: x, y: bottom - s.height, width: s.width, height: s.height))
      x += s.width + Self.itemSpacing
    }
    right = screen.maxX - Self.bottomSide
    for item in bottomTrailing.reversed() {
      let s = item.size(_Proposal(width: nil, height: nil))
      right -= s.width
      item.place(CGRect(x: right, y: bottom - s.height, width: s.width, height: s.height))
      right -= Self.itemSpacing
    }
  }

  override func render(into host: _RenderTarget) {
    // Content that ignores the safe area reaches up under the bar.
    var inner = host
    inner.safeBounds = safeBelowBar(host.safeBounds)
    content.render(into: inner)
    for item in leading + trailing + bottomLeading + bottomTrailing { item.render(into: host) }
  }
}

/// A toolbar item: its view centred in a 44-point glass circle, white
/// with a hairline edge, as iOS 26 draws bar buttons.
@available(iOS 13.0, *)
final class _GlassCircleNode: _Node {
  static let side: CGFloat = 44
  /// A bottom toolbar's circles are larger.
  static let bottomSide: CGFloat = 48
  let child: _Node
  let side: CGFloat

  init(child: _Node, side: CGFloat = _GlassCircleNode.side) {
    self.child = child
    self.side = side
  }

  override var children: [_Node] { [child] }

  override func size(_ p: _Proposal) -> CGSize {
    let s = child.size(_Proposal(width: nil, height: side))
    return CGSize(width: max(side, s.width + 24), height: side)
  }

  override func place(_ rect: CGRect) {
    frame = rect
    // A button takes the whole circle, so a tap anywhere in it counts.
    if child is _ButtonNode {
      child.place(rect)
      return
    }
    let s = child.size(_Proposal(width: rect.width, height: rect.height))
    child.place(CGRect(x: rect.midX - s.width / 2, y: rect.midY - s.height / 2,
                       width: s.width, height: s.height))
  }

  override func render(into host: _RenderTarget) {
    host.view.addSubview(_glassCapsule(frame))
    child.render(into: host)
  }
}

/// A bar button's glass capsule, as iOS 26 draws bar buttons.
@available(iOS 13.0, *)
@MainActor
func _glassCapsule(_ frame: CGRect) -> UIView {
  _glassView(frame, cornerRadius: frame.height / 2)
}

/// A toolbar group's items side by side in one 44-point glass capsule,
/// each in a slot 49.67 points wide (measured in the iOS 27.2 Simulator:
/// two buttons make a capsule 99.33 points wide).
@available(iOS 13.0, *)
final class _GlassGroupNode: _Node {
  static let slot: CGFloat = 49.67
  let items: [_Node]

  init(items: [_Node]) { self.items = items }

  override var children: [_Node] { items }

  private func slotWidth(_ item: _Node) -> CGFloat {
    max(Self.slot, item.size(_Proposal(width: nil, height: _GlassCircleNode.side)).width + 24)
  }

  override func size(_ p: _Proposal) -> CGSize {
    CGSize(width: items.map(slotWidth).reduce(0, +), height: _GlassCircleNode.side)
  }

  override func place(_ rect: CGRect) {
    frame = rect
    var x = rect.minX
    for item in items {
      let w = slotWidth(item)
      if item is _ButtonNode {
        item.place(CGRect(x: x, y: rect.minY, width: w, height: rect.height))
      } else {
        let s = item.size(_Proposal(width: w, height: rect.height))
        item.place(CGRect(x: x + (w - s.width) / 2, y: rect.midY - s.height / 2, width: s.width, height: s.height))
      }
      x += w
    }
  }

  override func render(into host: _RenderTarget) {
    host.view.addSubview(_glassCapsule(frame))
    for item in items { item.render(into: host) }
  }
}
