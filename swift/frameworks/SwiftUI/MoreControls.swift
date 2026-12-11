// More of SwiftUI's controls and containers: sliders, steppers, date and
// color pickers, gauges, grids, disclosure and control groups, labeled
// content, unavailable-content views, split navigation and tabs.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/swiftui). Expo UI's SwiftUI views
// use them. Like the rest of SwiftUI here, they store their configuration
// and don't draw yet.

import Foundation
import UIKit

// MARK: - Slider

/// A control for selecting a value from a bounded linear range of values.
@available(iOS 13.0, *)
public struct Slider<Label: View, ValueLabel: View>: View {
  internal var value: Binding<Double>
  internal var bounds: ClosedRange<Double>
  internal var step: Double?
  internal var label: Label
  internal var minimumValueLabel: ValueLabel?
  internal var maximumValueLabel: ValueLabel?
  internal var onEditingChanged: (Bool) -> Void

  internal init<V: BinaryFloatingPoint>(
    _value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride?, label: Label,
    minimumValueLabel: ValueLabel?, maximumValueLabel: ValueLabel?,
    onEditingChanged: @escaping (Bool) -> Void
  ) where V.Stride: BinaryFloatingPoint {
    self.value = Binding(get: { Double(_value.wrappedValue) }, set: { _value.wrappedValue = V($0) })
    self.bounds = Double(bounds.lowerBound)...Double(bounds.upperBound)
    self.step = step.map { Double($0) }
    self.label = label
    self.minimumValueLabel = minimumValueLabel
    self.maximumValueLabel = maximumValueLabel
    self.onEditingChanged = onEditingChanged
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Slider {
  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V> = 0...1, @ViewBuilder label: () -> Label,
    @ViewBuilder minimumValueLabel: () -> ValueLabel, @ViewBuilder maximumValueLabel: () -> ValueLabel,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: nil, label: label(), minimumValueLabel: minimumValueLabel(),
              maximumValueLabel: maximumValueLabel(), onEditingChanged: onEditingChanged)
  }

  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride = 1, @ViewBuilder label: () -> Label,
    @ViewBuilder minimumValueLabel: () -> ValueLabel, @ViewBuilder maximumValueLabel: () -> ValueLabel,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: step, label: label(), minimumValueLabel: minimumValueLabel(),
              maximumValueLabel: maximumValueLabel(), onEditingChanged: onEditingChanged)
  }
}

@available(iOS 13.0, *)
extension Slider where ValueLabel == EmptyView {
  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V> = 0...1, @ViewBuilder label: () -> Label,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: nil, label: label(), minimumValueLabel: nil,
              maximumValueLabel: nil, onEditingChanged: onEditingChanged)
  }

  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride = 1, @ViewBuilder label: () -> Label,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: step, label: label(), minimumValueLabel: nil,
              maximumValueLabel: nil, onEditingChanged: onEditingChanged)
  }
}

@available(iOS 13.0, *)
extension Slider where Label == EmptyView, ValueLabel == EmptyView {
  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V> = 0...1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: nil, label: EmptyView(), minimumValueLabel: nil,
              maximumValueLabel: nil, onEditingChanged: onEditingChanged)
  }

  nonisolated public init<V: BinaryFloatingPoint>(
    value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride = 1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) where V.Stride: BinaryFloatingPoint {
    self.init(_value: value, in: bounds, step: step, label: EmptyView(), minimumValueLabel: nil,
              maximumValueLabel: nil, onEditingChanged: onEditingChanged)
  }
}

// MARK: - Stepper

/// A control that performs increment and decrement actions.
@available(iOS 13.0, *)
public struct Stepper<Label: View>: View {
  internal var label: Label
  internal var onIncrement: (() -> Void)?
  internal var onDecrement: (() -> Void)?

  nonisolated public init(
    @ViewBuilder label: () -> Label, onIncrement: (() -> Void)?, onDecrement: (() -> Void)?,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) {
    self.label = label()
    self.onIncrement = onIncrement
    self.onDecrement = onDecrement
  }

  nonisolated public init<V: Strideable>(
    value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride = 1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }, @ViewBuilder label: () -> Label
  ) {
    self.label = label()
    self.onIncrement = {
      let next = value.wrappedValue.advanced(by: step)
      value.wrappedValue = min(next, bounds.upperBound)
    }
    self.onDecrement = {
      let next = value.wrappedValue.advanced(by: -step)
      value.wrappedValue = max(next, bounds.lowerBound)
    }
  }

  nonisolated public init<V: Strideable>(
    value: Binding<V>, step: V.Stride = 1, onEditingChanged: @escaping (Bool) -> Void = { _ in },
    @ViewBuilder label: () -> Label
  ) {
    self.label = label()
    self.onIncrement = { value.wrappedValue = value.wrappedValue.advanced(by: step) }
    self.onDecrement = { value.wrappedValue = value.wrappedValue.advanced(by: -step) }
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension Stepper where Label == Text {
  nonisolated public init<V: Strideable>(
    _ titleKey: LocalizedStringKey, value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride = 1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) {
    self.init(value: value, in: bounds, step: step, onEditingChanged: onEditingChanged) { Text(titleKey) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol, V: Strideable>(
    _ title: S, value: Binding<V>, in bounds: ClosedRange<V>, step: V.Stride = 1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) {
    self.init(value: value, in: bounds, step: step, onEditingChanged: onEditingChanged) { Text(title) }
  }

  nonisolated public init<V: Strideable>(
    _ titleKey: LocalizedStringKey, value: Binding<V>, step: V.Stride = 1,
    onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) {
    self.init(value: value, step: step, onEditingChanged: onEditingChanged) { Text(titleKey) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol, V: Strideable>(
    _ title: S, value: Binding<V>, step: V.Stride = 1, onEditingChanged: @escaping (Bool) -> Void = { _ in }
  ) {
    self.init(value: value, step: step, onEditingChanged: onEditingChanged) { Text(title) }
  }
}

// MARK: - DatePicker

@available(iOS 13.0, *)
/// The components of a date that a date picker shows.
public struct DatePickerComponents: OptionSet, Sendable {
  public let rawValue: UInt
  public init(rawValue: UInt) { self.rawValue = rawValue }
  public static let hourAndMinute = DatePickerComponents(rawValue: 1 << 0)
  public static let date = DatePickerComponents(rawValue: 1 << 1)
  @available(iOS, unavailable)
  public static let hourMinuteAndSecond = DatePickerComponents(rawValue: 1 << 2)
}

/// A control for selecting an absolute date.
@available(iOS 13.0, *)
public struct DatePicker<Label: View>: View {
  /// The components of a date that a date picker shows.
  public typealias Components = DatePickerComponents

  internal var selection: Binding<Date>
  internal var range: (Date?, Date?)
  internal var components: Components
  internal var label: Label

  internal init(_selection: Binding<Date>, range: (Date?, Date?), components: Components, label: Label) {
    self.selection = _selection
    self.range = range
    self.components = components
    self.label = label
  }

  nonisolated public init(
    selection: Binding<Date>, displayedComponents: Components = [.hourAndMinute, .date],
    @ViewBuilder label: () -> Label
  ) {
    self.init(_selection: selection, range: (nil, nil), components: displayedComponents, label: label())
  }

  nonisolated public init(
    selection: Binding<Date>, in range: ClosedRange<Date>,
    displayedComponents: Components = [.hourAndMinute, .date], @ViewBuilder label: () -> Label
  ) {
    self.init(_selection: selection, range: (range.lowerBound, range.upperBound),
              components: displayedComponents, label: label())
  }

  nonisolated public init(
    selection: Binding<Date>, in range: PartialRangeFrom<Date>,
    displayedComponents: Components = [.hourAndMinute, .date], @ViewBuilder label: () -> Label
  ) {
    self.init(_selection: selection, range: (range.lowerBound, nil), components: displayedComponents,
              label: label())
  }

  nonisolated public init(
    selection: Binding<Date>, in range: PartialRangeThrough<Date>,
    displayedComponents: Components = [.hourAndMinute, .date], @ViewBuilder label: () -> Label
  ) {
    self.init(_selection: selection, range: (nil, range.upperBound), components: displayedComponents,
              label: label())
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 13.0, *)
extension DatePicker where Label == Text {
  nonisolated public init(
    _ titleKey: LocalizedStringKey, selection: Binding<Date>,
    displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, displayedComponents: displayedComponents) { Text(titleKey) }
  }

  nonisolated public init(
    _ titleKey: LocalizedStringKey, selection: Binding<Date>, in range: ClosedRange<Date>,
    displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, in: range, displayedComponents: displayedComponents) { Text(titleKey) }
  }

  nonisolated public init(
    _ titleKey: LocalizedStringKey, selection: Binding<Date>, in range: PartialRangeFrom<Date>,
    displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, in: range, displayedComponents: displayedComponents) { Text(titleKey) }
  }

  nonisolated public init(
    _ titleKey: LocalizedStringKey, selection: Binding<Date>, in range: PartialRangeThrough<Date>,
    displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, in: range, displayedComponents: displayedComponents) { Text(titleKey) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, selection: Binding<Date>, displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, displayedComponents: displayedComponents) { Text(title) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, selection: Binding<Date>, in range: ClosedRange<Date>,
    displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, in: range, displayedComponents: displayedComponents) { Text(title) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, selection: Binding<Date>, in range: PartialRangeFrom<Date>,
    displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, in: range, displayedComponents: displayedComponents) { Text(title) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ title: S, selection: Binding<Date>, in range: PartialRangeThrough<Date>,
    displayedComponents: Components = [.hourAndMinute, .date]
  ) {
    self.init(selection: selection, in: range, displayedComponents: displayedComponents) { Text(title) }
  }
}


/// A type that specifies the appearance and interaction of all date pickers
/// within a view hierarchy.
@available(iOS 13.0, *)
public protocol DatePickerStyle {}

@available(iOS 13.0, *) public struct DefaultDatePickerStyle: DatePickerStyle { public init() {} }
@available(iOS 14.0, *) public struct CompactDatePickerStyle: DatePickerStyle { public init() {} }
@available(iOS 14.0, *) public struct GraphicalDatePickerStyle: DatePickerStyle { public init() {} }
@available(iOS 13.0, *) public struct WheelDatePickerStyle: DatePickerStyle { public init() {} }

@available(iOS 13.0, *)
extension DatePickerStyle where Self == DefaultDatePickerStyle {
  public static var automatic: DefaultDatePickerStyle { DefaultDatePickerStyle() }
}
@available(iOS 14.0, *)
extension DatePickerStyle where Self == CompactDatePickerStyle {
  public static var compact: CompactDatePickerStyle { CompactDatePickerStyle() }
}
@available(iOS 14.0, *)
extension DatePickerStyle where Self == GraphicalDatePickerStyle {
  public static var graphical: GraphicalDatePickerStyle { GraphicalDatePickerStyle() }
}
@available(iOS 13.0, *)
extension DatePickerStyle where Self == WheelDatePickerStyle {
  public static var wheel: WheelDatePickerStyle { WheelDatePickerStyle() }
}

@available(iOS 13.0, *)
extension View {
  nonisolated public func datePickerStyle<S: DatePickerStyle>(_ style: S) -> some View { self }
}

// MARK: - ColorPicker

/// A control used to select a color from the system color picker UI.
@available(iOS 14.0, *)
public struct ColorPicker<Label: View>: View {
  internal var selection: Binding<Color>
  internal var supportsOpacity: Bool
  internal var label: Label

  nonisolated public init(selection: Binding<Color>, supportsOpacity: Bool = true, @ViewBuilder label: () -> Label) {
    self.selection = selection
    self.supportsOpacity = supportsOpacity
    self.label = label()
  }

  nonisolated public init(selection: Binding<CGColor>, supportsOpacity: Bool = true, @ViewBuilder label: () -> Label) {
    self.selection = Binding(get: { Color(UIColor(cgColor: selection.wrappedValue)) },
                             set: { _ in })
    self.supportsOpacity = supportsOpacity
    self.label = label()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension ColorPicker where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, selection: Binding<Color>, supportsOpacity: Bool = true) {
    self.init(selection: selection, supportsOpacity: supportsOpacity) { Text(titleKey) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, selection: Binding<Color>, supportsOpacity: Bool = true) {
    self.init(selection: selection, supportsOpacity: supportsOpacity) { Text(title) }
  }
}

// MARK: - Gauge

/// A view that shows a value within a range.
@available(iOS 16.0, *)
public struct Gauge<Label: View, CurrentValueLabel: View, BoundsLabel: View, MarkedValueLabels: View>: View {
  internal var value: Double
  internal var bounds: ClosedRange<Double>
  internal var label: Label
  internal var currentValueLabel: CurrentValueLabel?
  internal var minimumValueLabel: BoundsLabel?
  internal var maximumValueLabel: BoundsLabel?

  internal init<V: BinaryFloatingPoint>(
    _value: V, in bounds: ClosedRange<V>, label: Label, currentValueLabel: CurrentValueLabel?,
    minimumValueLabel: BoundsLabel?, maximumValueLabel: BoundsLabel?
  ) {
    self.value = Double(_value)
    self.bounds = Double(bounds.lowerBound)...Double(bounds.upperBound)
    self.label = label
    self.currentValueLabel = currentValueLabel
    self.minimumValueLabel = minimumValueLabel
    self.maximumValueLabel = maximumValueLabel
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 16.0, *)
extension Gauge where MarkedValueLabels == EmptyView {
  nonisolated public init<V: BinaryFloatingPoint>(
    value: V, in bounds: ClosedRange<V> = 0...1, @ViewBuilder label: () -> Label,
    @ViewBuilder currentValueLabel: () -> CurrentValueLabel,
    @ViewBuilder minimumValueLabel: () -> BoundsLabel, @ViewBuilder maximumValueLabel: () -> BoundsLabel
  ) {
    self.init(_value: value, in: bounds, label: label(), currentValueLabel: currentValueLabel(),
              minimumValueLabel: minimumValueLabel(), maximumValueLabel: maximumValueLabel())
  }
}

@available(iOS 16.0, *)
extension Gauge where BoundsLabel == EmptyView, MarkedValueLabels == EmptyView {
  nonisolated public init<V: BinaryFloatingPoint>(
    value: V, in bounds: ClosedRange<V> = 0...1, @ViewBuilder label: () -> Label,
    @ViewBuilder currentValueLabel: () -> CurrentValueLabel
  ) {
    self.init(_value: value, in: bounds, label: label(), currentValueLabel: currentValueLabel(),
              minimumValueLabel: nil, maximumValueLabel: nil)
  }
}

@available(iOS 16.0, *)
extension Gauge where CurrentValueLabel == EmptyView, BoundsLabel == EmptyView, MarkedValueLabels == EmptyView {
  nonisolated public init<V: BinaryFloatingPoint>(
    value: V, in bounds: ClosedRange<V> = 0...1, @ViewBuilder label: () -> Label
  ) {
    self.init(_value: value, in: bounds, label: label(), currentValueLabel: nil, minimumValueLabel: nil,
              maximumValueLabel: nil)
  }
}

/// Defines the implementation of all gauge instances within a view hierarchy.
@available(iOS 16.0, *)
public protocol GaugeStyle {}

@available(iOS 16.0, *) public struct DefaultGaugeStyle: GaugeStyle { public init() {} }
@available(iOS 16.0, *) public struct LinearCapacityGaugeStyle: GaugeStyle { public init() {} }
@available(iOS 16.0, *) public struct AccessoryLinearGaugeStyle: GaugeStyle { public init() {} }
@available(iOS 16.0, *) public struct AccessoryLinearCapacityGaugeStyle: GaugeStyle { public init() {} }
@available(iOS 16.0, *) public struct AccessoryCircularGaugeStyle: GaugeStyle { public init() {} }
@available(iOS 16.0, *) public struct AccessoryCircularCapacityGaugeStyle: GaugeStyle { public init() {} }

@available(iOS 16.0, *)
extension GaugeStyle where Self == DefaultGaugeStyle {
  public static var automatic: DefaultGaugeStyle { DefaultGaugeStyle() }
}
@available(iOS 16.0, *)
extension GaugeStyle where Self == LinearCapacityGaugeStyle {
  public static var linearCapacity: LinearCapacityGaugeStyle { LinearCapacityGaugeStyle() }
}
@available(iOS 16.0, *)
extension GaugeStyle where Self == AccessoryLinearGaugeStyle {
  public static var accessoryLinear: AccessoryLinearGaugeStyle { AccessoryLinearGaugeStyle() }
}
@available(iOS 16.0, *)
extension GaugeStyle where Self == AccessoryLinearCapacityGaugeStyle {
  public static var accessoryLinearCapacity: AccessoryLinearCapacityGaugeStyle {
    AccessoryLinearCapacityGaugeStyle()
  }
}
@available(iOS 16.0, *)
extension GaugeStyle where Self == AccessoryCircularGaugeStyle {
  public static var accessoryCircular: AccessoryCircularGaugeStyle { AccessoryCircularGaugeStyle() }
}
@available(iOS 16.0, *)
extension GaugeStyle where Self == AccessoryCircularCapacityGaugeStyle {
  public static var accessoryCircularCapacity: AccessoryCircularCapacityGaugeStyle {
    AccessoryCircularCapacityGaugeStyle()
  }
}

@available(iOS 16.0, *)
extension View {
  nonisolated public func gaugeStyle<S: GaugeStyle>(_ style: S) -> some View { self }
}

// MARK: - Grid

/// A container view that arranges other views in a two dimensional layout.
@available(iOS 16.0, *)
public struct Grid<Content: View>: View {
  internal var alignment: Alignment
  internal var horizontalSpacing: CGFloat?
  internal var verticalSpacing: CGFloat?
  internal var content: Content

  nonisolated public init(
    alignment: Alignment = .center, horizontalSpacing: CGFloat? = nil, verticalSpacing: CGFloat? = nil,
    @ViewBuilder content: () -> Content
  ) {
    self.alignment = alignment
    self.horizontalSpacing = horizontalSpacing
    self.verticalSpacing = verticalSpacing
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// A horizontal row in a two dimensional grid container.
@available(iOS 16.0, *)
public struct GridRow<Content: View>: View {
  internal var alignment: VerticalAlignment?
  internal var content: Content

  nonisolated public init(alignment: VerticalAlignment? = nil, @ViewBuilder content: () -> Content) {
    self.alignment = alignment
    self.content = content()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 16.0, *)
extension View {
  nonisolated public func gridCellColumns(_ count: Int) -> some View { self }
  nonisolated public func gridCellAnchor(_ anchor: UnitPoint) -> some View { self }
  nonisolated public func gridCellUnsizedAxes(_ axes: Axis.Set) -> some View { self }
  nonisolated public func gridColumnAlignment(_ guide: HorizontalAlignment) -> some View { self }
}

// MARK: - Disclosure and control groups

/// A view that shows or hides another content view, based on the state of a
/// disclosure control.
@available(iOS 14.0, *)
public struct DisclosureGroup<Label: View, Content: View>: View {
  internal var isExpanded: Binding<Bool>?
  internal var label: Label
  internal var content: Content

  nonisolated public init(@ViewBuilder content: @escaping () -> Content, @ViewBuilder label: () -> Label) {
    self.isExpanded = nil
    self.content = content()
    self.label = label()
  }

  nonisolated public init(
    isExpanded: Binding<Bool>, @ViewBuilder content: @escaping () -> Content, @ViewBuilder label: () -> Label
  ) {
    self.isExpanded = isExpanded
    self.content = content()
    self.label = label()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 14.0, *)
extension DisclosureGroup where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, @ViewBuilder content: @escaping () -> Content) {
    self.init(content: content) { Text(titleKey) }
  }

  nonisolated public init(
    _ titleKey: LocalizedStringKey, isExpanded: Binding<Bool>, @ViewBuilder content: @escaping () -> Content
  ) {
    self.init(isExpanded: isExpanded, content: content) { Text(titleKey) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ label: S, @ViewBuilder content: @escaping () -> Content) {
    self.init(content: content) { Text(label) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(
    _ label: S, isExpanded: Binding<Bool>, @ViewBuilder content: @escaping () -> Content
  ) {
    self.init(isExpanded: isExpanded, content: content) { Text(label) }
  }
}

/// A container view that displays semantically-related controls in a
/// visually-appropriate manner for the context.
@available(iOS 15.0, *)
public struct ControlGroup<Content: View>: View {
  internal var content: AnyView

  nonisolated public init(@ViewBuilder content: () -> Content) {
    self.content = AnyView(content())
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 16.0, *)
extension ControlGroup {
  nonisolated public init<C: View, L: View>(@ViewBuilder content: () -> C, @ViewBuilder label: () -> L)
  where Content == LabeledControlGroupContent<C, L> {
    self.content = AnyView(LabeledControlGroupContent(content: content(), label: label()))
  }

  nonisolated public init<C: View>(_ titleKey: LocalizedStringKey, @ViewBuilder content: () -> C)
  where Content == LabeledControlGroupContent<C, Text> {
    self.init(content: content) { Text(titleKey) }
  }

  @_disfavoredOverload
  nonisolated public init<C: View, S: StringProtocol>(_ title: S, @ViewBuilder content: () -> C)
  where Content == LabeledControlGroupContent<C, Text> {
    self.init(content: content) { Text(title) }
  }

  nonisolated public init<C: View>(
    _ titleKey: LocalizedStringKey, systemImage: String, @ViewBuilder content: () -> C
  ) where Content == LabeledControlGroupContent<C, Label<Text, Image>> {
    self.init(content: content) { Label(titleKey, systemImage: systemImage) }
  }

  @_disfavoredOverload
  nonisolated public init<C: View, S: StringProtocol>(
    _ title: S, systemImage: String, @ViewBuilder content: () -> C
  ) where Content == LabeledControlGroupContent<C, Label<Text, Image>> {
    self.init(content: content) { Label(title, systemImage: systemImage) }
  }
}

/// A control group's content and its label.
@available(iOS 16.0, *)
public struct LabeledControlGroupContent<Content: View, Label: View>: View {
  internal var content: Content
  internal var label: Label
  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

/// Defines the implementation of all control groups within a view hierarchy.
@available(iOS 15.0, *)
public protocol ControlGroupStyle {}

@available(iOS 15.0, *) public struct AutomaticControlGroupStyle: ControlGroupStyle { public init() {} }
@available(iOS 15.0, *) public struct NavigationControlGroupStyle: ControlGroupStyle { public init() {} }
@available(iOS 16.4, *) public struct CompactMenuControlGroupStyle: ControlGroupStyle { public init() {} }
@available(iOS 16.4, *) public struct PaletteControlGroupStyle: ControlGroupStyle { public init() {} }
@available(iOS 16.4, *) public struct MenuControlGroupStyle: ControlGroupStyle { public init() {} }

@available(iOS 15.0, *)
extension ControlGroupStyle where Self == AutomaticControlGroupStyle {
  public static var automatic: AutomaticControlGroupStyle { AutomaticControlGroupStyle() }
}
@available(iOS 15.0, *)
extension ControlGroupStyle where Self == NavigationControlGroupStyle {
  public static var navigation: NavigationControlGroupStyle { NavigationControlGroupStyle() }
}
@available(iOS 16.4, *)
extension ControlGroupStyle where Self == CompactMenuControlGroupStyle {
  public static var compactMenu: CompactMenuControlGroupStyle { CompactMenuControlGroupStyle() }
}
@available(iOS 16.4, *)
extension ControlGroupStyle where Self == PaletteControlGroupStyle {
  public static var palette: PaletteControlGroupStyle { PaletteControlGroupStyle() }
}
@available(iOS 16.4, *)
extension ControlGroupStyle where Self == MenuControlGroupStyle {
  public static var menu: MenuControlGroupStyle { MenuControlGroupStyle() }
}

@available(iOS 15.0, *)
extension View {
  nonisolated public func controlGroupStyle<S: ControlGroupStyle>(_ style: S) -> some View { self }
}

// MARK: - LabeledContent

/// A container for attaching a label to a value-bearing view.
@available(iOS 16.0, *)
public struct LabeledContent<Label: View, Content: View>: View {
  internal var label: Label
  internal var content: Content

  nonisolated public init(@ViewBuilder content: () -> Content, @ViewBuilder label: () -> Label) {
    self.content = content()
    self.label = label()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 16.0, *)
extension LabeledContent where Label == Text {
  nonisolated public init(_ titleKey: LocalizedStringKey, @ViewBuilder content: () -> Content) {
    self.init(content: content) { Text(titleKey) }
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, @ViewBuilder content: () -> Content) {
    self.init(content: content) { Text(title) }
  }
}

@available(iOS 16.0, *)
extension LabeledContent where Label == Text, Content == Text {
  @_disfavoredOverload
  nonisolated public init<S1: StringProtocol, S2: StringProtocol>(_ title: S1, value: S2) {
    self.init(content: { Text(value) }) { Text(title) }
  }
}

// MARK: - ContentUnavailableView

/// An interface, consisting of a label and additional content, that you
/// display when the content of your app is unavailable to users.
@available(iOS 17.0, *)
public struct ContentUnavailableView<Label: View, Description: View, Actions: View>: View {
  internal var label: Label
  internal var description: Description
  internal var actions: Actions

  nonisolated public init(
    @ViewBuilder label: () -> Label, @ViewBuilder description: () -> Description = { EmptyView() },
    @ViewBuilder actions: () -> Actions = { EmptyView() }
  ) {
    self.label = label()
    self.description = description()
    self.actions = actions()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 17.0, *)
extension ContentUnavailableView where Label == SwiftUI.Label<Text, Image>, Description == Text?, Actions == EmptyView {
  nonisolated public init(_ title: LocalizedStringKey, systemImage name: String, description: Text? = nil) {
    self.init(label: { SwiftUI.Label(title, systemImage: name) }, description: { description })
  }

  @_disfavoredOverload
  nonisolated public init<S: StringProtocol>(_ title: S, systemImage name: String, description: Text? = nil) {
    self.init(label: { SwiftUI.Label(title, systemImage: name) }, description: { description })
  }
}

// MARK: - NavigationSplitView

/// The visibility of the leading columns in a navigation split view.
@available(iOS 16.0, *)
public struct NavigationSplitViewVisibility: Equatable, Codable, Sendable {
  internal let _id: Int
  public static var detailOnly: NavigationSplitViewVisibility { .init(_id: 0) }
  public static var doubleColumn: NavigationSplitViewVisibility { .init(_id: 1) }
  public static var all: NavigationSplitViewVisibility { .init(_id: 2) }
  public static var automatic: NavigationSplitViewVisibility { .init(_id: 3) }
}

/// A view that represents a column in a navigation split view.
@available(iOS 17.0, *)
public struct NavigationSplitViewColumn: Hashable, Sendable {
  internal let _id: Int
  public static var sidebar: NavigationSplitViewColumn { .init(_id: 0) }
  public static var content: NavigationSplitViewColumn { .init(_id: 1) }
  public static var detail: NavigationSplitViewColumn { .init(_id: 2) }
}

/// A view that presents views in two or three columns, where selections in
/// leading columns control presentations in subsequent columns.
@available(iOS 16.0, *)
public struct NavigationSplitView<Sidebar: View, Content: View, Detail: View>: View {
  internal var columnVisibility: Binding<NavigationSplitViewVisibility>?
  internal var preferredCompactColumn: Any?
  internal var sidebar: Sidebar
  internal var content: Content
  internal var detail: Detail

  nonisolated public init(
    @ViewBuilder sidebar: () -> Sidebar, @ViewBuilder content: () -> Content, @ViewBuilder detail: () -> Detail
  ) {
    self.sidebar = sidebar()
    self.content = content()
    self.detail = detail()
  }

  nonisolated public init(
    columnVisibility: Binding<NavigationSplitViewVisibility>, @ViewBuilder sidebar: () -> Sidebar,
    @ViewBuilder content: () -> Content, @ViewBuilder detail: () -> Detail
  ) {
    self.columnVisibility = columnVisibility
    self.sidebar = sidebar()
    self.content = content()
    self.detail = detail()
  }

  @available(iOS 17.0, *)
  nonisolated public init(
    columnVisibility: Binding<NavigationSplitViewVisibility>,
    preferredCompactColumn: Binding<NavigationSplitViewColumn>, @ViewBuilder sidebar: () -> Sidebar,
    @ViewBuilder content: () -> Content, @ViewBuilder detail: () -> Detail
  ) {
    self.columnVisibility = columnVisibility
    self.preferredCompactColumn = preferredCompactColumn
    self.sidebar = sidebar()
    self.content = content()
    self.detail = detail()
  }

  public typealias Body = Never
  public var body: Never { _unimplemented() }
}

@available(iOS 16.0, *)
extension NavigationSplitView where Content == EmptyView {
  nonisolated public init(@ViewBuilder sidebar: () -> Sidebar, @ViewBuilder detail: () -> Detail) {
    self.init(sidebar: sidebar, content: { EmptyView() }, detail: detail)
  }

  nonisolated public init(
    columnVisibility: Binding<NavigationSplitViewVisibility>, @ViewBuilder sidebar: () -> Sidebar,
    @ViewBuilder detail: () -> Detail
  ) {
    self.init(columnVisibility: columnVisibility, sidebar: sidebar, content: { EmptyView() }, detail: detail)
  }

  @available(iOS 17.0, *)
  nonisolated public init(
    columnVisibility: Binding<NavigationSplitViewVisibility>,
    preferredCompactColumn: Binding<NavigationSplitViewColumn>, @ViewBuilder sidebar: () -> Sidebar,
    @ViewBuilder detail: () -> Detail
  ) {
    self.init(columnVisibility: columnVisibility, preferredCompactColumn: preferredCompactColumn,
              sidebar: sidebar, content: { EmptyView() }, detail: detail)
  }
}

/// A type that specifies the appearance and interaction of navigation split
/// views within a view hierarchy.
@available(iOS 16.0, *)
public protocol NavigationSplitViewStyle {}

@available(iOS 16.0, *) public struct AutomaticNavigationSplitViewStyle: NavigationSplitViewStyle { public init() {} }
@available(iOS 16.0, *) public struct BalancedNavigationSplitViewStyle: NavigationSplitViewStyle { public init() {} }
@available(iOS 16.0, *) public struct ProminentDetailNavigationSplitViewStyle: NavigationSplitViewStyle { public init() {} }

@available(iOS 16.0, *)
extension NavigationSplitViewStyle where Self == AutomaticNavigationSplitViewStyle {
  public static var automatic: AutomaticNavigationSplitViewStyle { AutomaticNavigationSplitViewStyle() }
}
@available(iOS 16.0, *)
extension NavigationSplitViewStyle where Self == BalancedNavigationSplitViewStyle {
  public static var balanced: BalancedNavigationSplitViewStyle { BalancedNavigationSplitViewStyle() }
}
@available(iOS 16.0, *)
extension NavigationSplitViewStyle where Self == ProminentDetailNavigationSplitViewStyle {
  public static var prominentDetail: ProminentDetailNavigationSplitViewStyle {
    ProminentDetailNavigationSplitViewStyle()
  }
}

@available(iOS 16.0, *)
extension View {
  nonisolated public func navigationSplitViewStyle<S: NavigationSplitViewStyle>(_ style: S) -> some View { self }
  nonisolated public func navigationSplitViewColumnWidth(_ width: CGFloat) -> some View { self }
  nonisolated public func navigationSplitViewColumnWidth(min: CGFloat? = nil, ideal: CGFloat, max: CGFloat? = nil)
    -> some View { self }
}

/// On iPhone, a split view collapses to a navigation stack that starts on
/// its sidebar, as UIKit's split view controller does in compact width.
@available(iOS 16.0, *)
extension NavigationSplitView: _PrimitiveView {
  func _nodes(_ ctx: _BuildContext) -> [_Node] { _navigationNodes(sidebar, ctx.child("sidebar")) }
}
