// StoreKit's Swift API (StoreKit 2): products, purchases, transactions and
// the App Store.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/storekit: Product, Product.ProductType,
// Product.PurchaseResult, Product.PurchaseOption, Product.SubscriptionInfo,
// Product.SubscriptionPeriod, Transaction, VerificationResult, AppStore,
// StoreKitError). Bodies are cerise's own. cerise has no App Store: no
// product loads, nothing can be bought, and there are no transactions.
// On iOS this Swift API is in StoreKit.framework (SWIFT_IN_FRAMEWORK in
// build.py).

@_exported import StoreKit // Clang module
import Foundation

/// An error StoreKit throws.
@available(iOS 15.0, macOS 12.0, tvOS 15.0, watchOS 8.0, *)
public enum StoreKitError: Error, Sendable {
  case unknown
  case userCancelled
  case networkError(URLError)
  case systemError(any Error)
  case notAvailableInStorefront
  case notEntitled
  @available(iOS 18.4, macOS 15.4, tvOS 18.4, watchOS 11.4, *)
  case unsupported
}

/// The result of StoreKit checking a signed value.
@available(iOS 15.0, macOS 12.0, tvOS 15.0, watchOS 8.0, *)
public enum VerificationResult<SignedType>: @unchecked Sendable {
  /// Why a value failed verification.
  public enum VerificationError: Error, Sendable {
    case revokedCertificate
    case invalidCertificateChain
    case invalidDeviceVerification
    case invalidEncoding
    case invalidSignature
    case missingRequiredProperties
  }

  case unverified(SignedType, VerificationResult<SignedType>.VerificationError)
  case verified(SignedType)

  /// The value, if it passed verification.
  public var payloadValue: SignedType {
    get throws {
      switch self {
      case .verified(let value): return value
      case .unverified(_, let error): throw error
      }
    }
  }

  /// The value, whether or not it passed verification.
  public var unsafePayloadValue: SignedType {
    switch self {
    case .verified(let value), .unverified(let value, _): return value
    }
  }
}

/// Something the App Store sells.
@available(iOS 15.0, macOS 12.0, tvOS 15.0, watchOS 8.0, *)
public struct Product: Identifiable, Hashable, Sendable, CustomStringConvertible {
  /// The kind of a product.
  public struct ProductType: RawRepresentable, Hashable, Sendable {
    public let rawValue: String
    public init(rawValue: String) { self.rawValue = rawValue }
    public static let consumable = ProductType(rawValue: "Consumable")
    public static let nonConsumable = ProductType(rawValue: "Non-Consumable")
    public static let nonRenewable = ProductType(rawValue: "Non-Renewing Subscription")
    public static let autoRenewable = ProductType(rawValue: "Auto-Renewable Subscription")
  }

  /// An option for a purchase.
  public struct PurchaseOption: Hashable, Sendable {
    internal let _name: String
    internal let _value: String
    /// The app's own identifier for the account making the purchase.
    public static func appAccountToken(_ token: UUID) -> PurchaseOption {
      PurchaseOption(_name: "appAccountToken", _value: token.uuidString)
    }
    /// How many of the product to buy.
    public static func quantity(_ quantity: Int) -> PurchaseOption {
      PurchaseOption(_name: "quantity", _value: String(quantity))
    }
    /// Purchases in the sandbox simulate Ask to Buy.
    public static func simulatesAskToBuyInSandbox(_ simulatesAskToBuy: Bool) -> PurchaseOption {
      PurchaseOption(_name: "simulatesAskToBuyInSandbox", _value: String(simulatesAskToBuy))
    }
  }

  /// How a purchase ended.
  public enum PurchaseResult: Sendable {
    /// The purchase went through, with its transaction.
    case success(VerificationResult<Transaction>)
    /// The person cancelled the purchase.
    case userCancelled
    /// The purchase waits for something, such as approval by a parent.
    case pending
  }

  /// A length of time a subscription lasts.
  public struct SubscriptionPeriod: Hashable, Sendable {
    /// The unit of a subscription period.
    public enum Unit: Hashable, Sendable {
      case day
      case week
      case month
      case year
    }
    public let unit: Unit
    public let value: Int
  }

  /// What a subscription product offers.
  public struct SubscriptionInfo: Hashable, Sendable {
    /// The state of a subscription.
    public struct RenewalState: RawRepresentable, Hashable, Sendable {
      public let rawValue: Int
      public init(rawValue: Int) { self.rawValue = rawValue }
      public static let subscribed = RenewalState(rawValue: 1)
      public static let expired = RenewalState(rawValue: 2)
      public static let inBillingRetryPeriod = RenewalState(rawValue: 3)
      public static let inGracePeriod = RenewalState(rawValue: 4)
      public static let revoked = RenewalState(rawValue: 5)
    }

    /// The status of a subscription group.
    public struct Status: Sendable {
      public let state: RenewalState
      public let transaction: VerificationResult<Transaction>
    }

    public let subscriptionGroupID: String
    public let subscriptionPeriod: SubscriptionPeriod

    /// Whether the person can get the introductory offer.
    public var isEligibleForIntroOffer: Bool { get async { false } }

    /// The statuses of the subscription group.
    public var status: [Status] { get async throws { [] } }
  }

  public let id: String
  public let type: ProductType
  public let displayName: String
  public let description: String
  public let price: Decimal
  public let displayPrice: String
  public let isFamilyShareable: Bool
  public let subscription: SubscriptionInfo?
  /// The App Store's JSON for the product.
  public let jsonRepresentation: Data

  /// Loads products from the App Store. cerise has no App Store, so there
  /// are none.
  public static func products<Identifiers: Collection>(for identifiers: Identifiers) async throws -> [Product]
    where Identifiers.Element == String {
    []
  }

  /// Buys the product.
  public func purchase(options: Set<Product.PurchaseOption> = []) async throws -> Product.PurchaseResult {
    throw StoreKitError.notAvailableInStorefront
  }

  public static func == (lhs: Product, rhs: Product) -> Bool { lhs.id == rhs.id }
  public func hash(into hasher: inout Hasher) { hasher.combine(id) }
}

/// A purchase of a product.
@available(iOS 15.0, macOS 12.0, tvOS 15.0, watchOS 8.0, *)
public struct Transaction: Identifiable, Hashable, Sendable {
  /// A sequence of transactions.
  public struct Transactions: AsyncSequence, Sendable {
    public typealias Element = VerificationResult<Transaction>
    internal let _endless: Bool

    public struct AsyncIterator: AsyncIteratorProtocol {
      internal var _base: AsyncStream<Element>.Iterator
      public mutating func next() async -> Element? { await _base.next() }
    }

    public func makeAsyncIterator() -> AsyncIterator {
      let endless = _endless
      let stream = AsyncStream<Element> { continuation in
        // Updates go on until the task listening to them is cancelled.
        if !endless { continuation.finish() }
      }
      return AsyncIterator(_base: stream.makeAsyncIterator())
    }
  }

  public let id: UInt64
  public let originalID: UInt64
  public let productID: String
  public let productType: Product.ProductType
  public let purchaseDate: Date
  public let originalPurchaseDate: Date
  public let expirationDate: Date?
  public let revocationDate: Date?
  public let purchasedQuantity: Int
  public let appAccountToken: UUID?
  /// The App Store's JSON for the transaction.
  public let jsonRepresentation: Data

  /// Tells the App Store the app has delivered the purchase.
  public func finish() async {}

  /// Transactions that happen while the app runs, such as purchases made
  /// on another device.
  public static var updates: Transactions { Transactions(_endless: true) }
  /// The transactions that entitle the person to products now.
  public static var currentEntitlements: Transactions { Transactions(_endless: false) }
  /// Every transaction for the app.
  public static var all: Transactions { Transactions(_endless: false) }
  /// Transactions the app hasn't finished.
  public static var unfinished: Transactions { Transactions(_endless: false) }

  /// The latest transaction for a product.
  public static func latest(for productID: String) async -> VerificationResult<Transaction>? { nil }
  /// The transaction that entitles the person to a product now.
  public static func currentEntitlement(for productID: String) async -> VerificationResult<Transaction>? { nil }

  public static func == (lhs: Transaction, rhs: Transaction) -> Bool { lhs.id == rhs.id }
  public func hash(into hasher: inout Hasher) { hasher.combine(id) }
}

/// The App Store.
@available(iOS 15.0, macOS 12.0, tvOS 15.0, watchOS 8.0, *)
public enum AppStore {
  /// Whether the person can make payments. cerise has no App Store.
  public static var canMakePayments: Bool { false }

  /// Brings the app's transactions up to date with the App Store.
  public static func sync() async throws {
    throw StoreKitError.notAvailableInStorefront
  }
}
