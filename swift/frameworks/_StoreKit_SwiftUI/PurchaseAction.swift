// StoreKit's SwiftUI API: the purchase action in the environment.
// A cross-import overlay, as on iOS: Swift imports it when a file imports
// both StoreKit and SwiftUI.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/storekit/purchaseaction and
// .../swiftui/environmentvalues/purchase). Bodies are cerise's own.

@_exported import StoreKit
@_exported import SwiftUI

/// Buys a product, from a view's environment.
@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
public struct PurchaseAction: Sendable {
  internal init() {}

  /// Buys `product`.
  @MainActor
  public func callAsFunction(_ product: Product, options: Set<Product.PurchaseOption> = []) async throws
    -> Product.PurchaseResult {
    try await product.purchase(options: options)
  }
}

@available(iOS 17.0, macOS 14.0, tvOS 17.0, watchOS 10.0, *)
extension EnvironmentValues {
  /// The action that buys a product.
  public var purchase: PurchaseAction { PurchaseAction() }
}
