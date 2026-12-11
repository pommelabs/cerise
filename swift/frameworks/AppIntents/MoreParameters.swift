// AppIntents: Bool and Int parameters. See AppIntents.swift and
// Parameters.swift.
//
// Shapes follow Apple's public documentation (developer.apple.com/
// documentation/appintents/intentparameter: init(title:description:
// default:displayName:requestValueDialog:inputConnectionBehavior:),
// init(title:description:default:controlStyle:inclusiveRange:
// requestValueDialog:inputConnectionBehavior:), Bool.IntentDisplayName,
// IntentParameter.IntegerControlStyle).

import Foundation

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Bool {
  /// What the Shortcuts app calls a Bool parameter's two values.
  public struct IntentDisplayName: Sendable {
    internal let _true: LocalizedStringResource
    internal let _false: LocalizedStringResource
    public init(true: LocalizedStringResource, false: LocalizedStringResource) {
      self._true = `true`
      self._false = `false`
    }
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter where Value.ValueType == Bool {
  public convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
                          default defaultValue: _const Value.UnwrappedType? = nil,
                          displayName: Bool.IntentDisplayName? = nil,
                          requestValueDialog: IntentDialog? = nil,
                          inputConnectionBehavior: _const InputConnectionBehavior = .default) {
    self.init(_title: title, _description: description, _defaultValue: defaultValue,
              _dialog: requestValueDialog)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter {
  /// How an Int parameter is edited.
  public enum IntegerControlStyle: Sendable {
    case field
    case slider
    case stepper
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension IntentParameter where Value.ValueType == Int {
  public convenience init(title: LocalizedStringResource, description: LocalizedStringResource? = nil,
                          default defaultValue: _const Value.UnwrappedType? = nil,
                          controlStyle: _const IntentParameter<Value>.IntegerControlStyle = .stepper,
                          inclusiveRange: _const IntentParameter<Value>.InclusiveRange<Value.ValueType>? = nil,
                          requestValueDialog: IntentDialog? = nil,
                          inputConnectionBehavior: _const InputConnectionBehavior = .default) {
    self.init(_title: title, _description: description, _defaultValue: defaultValue,
              _dialog: requestValueDialog)
  }
}

/// A list parameter: it stands for the values it holds.
@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension Array: _IntentValue where Element: _IntentValue {
  public typealias ValueType = Element.ValueType
  public typealias UnwrappedType = Self
  public typealias Specification = EmptyResolverSpecification<Self>
  public static var defaultResolverSpecification: EmptyResolverSpecification<Self> { .init() }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType: AppEnum {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType == Int {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType == Double {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType == Date {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }
}

@available(iOS 16.0, macOS 13.0, tvOS 16.0, watchOS 9.0, *)
extension EntityProperty where Value.ValueType == URL {
  public convenience init(title: LocalizedStringResource) {
    self.init(_title: title)
  }

  @available(iOS 18.0, macOS 15.0, tvOS 18.0, watchOS 11.0, *)
  public convenience init() {
    self.init(_title: nil)
  }
}
