// SecureEnclave: P-256 keys held by the device's Secure Enclave.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/cryptokit/secureenclave). swift-crypto
// leaves this API out, because only Apple hardware has an enclave. cerise
// has none either: `isAvailable` is false, as on a Simulator, and the keys are
// ordinary P-256 keys in memory, so code that creates one still works.

import Foundation
import LocalAuthentication
import Security

@available(iOS 13.0, *)
public enum SecureEnclave {
  /// Whether the device has a Secure Enclave. cerise has none.
  public static var isAvailable: Bool { false }

  public enum P256 {
    public enum Signing {
      /// A P-256 signing key.
      public struct PrivateKey {
        let key: CryptoKit.P256.Signing.PrivateKey

        public init(compactRepresentable: Bool = true,
                    accessControl: SecAccessControl = SecAccessControlCreateWithFlags(
                      nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, [], nil)!,
                    authenticationContext: LAContext? = nil) throws {
          key = CryptoKit.P256.Signing.PrivateKey(compactRepresentable: compactRepresentable)
        }

        public init(dataRepresentation: Data, authenticationContext: LAContext? = nil) throws {
          key = try CryptoKit.P256.Signing.PrivateKey(rawRepresentation: dataRepresentation)
        }

        public var publicKey: CryptoKit.P256.Signing.PublicKey { key.publicKey }

        /// The key's data, which only this device can turn back into a key.
        public var dataRepresentation: Data { key.rawRepresentation }

        public func signature<D: Digest>(for digest: D) throws
          -> CryptoKit.P256.Signing.ECDSASignature
        {
          try key.signature(for: digest)
        }

        public func signature<D: DataProtocol>(for data: D) throws
          -> CryptoKit.P256.Signing.ECDSASignature
        {
          try key.signature(for: data)
        }
      }
    }

    public enum KeyAgreement {
      /// A P-256 key-agreement key.
      public struct PrivateKey {
        let key: CryptoKit.P256.KeyAgreement.PrivateKey

        public init(compactRepresentable: Bool = true,
                    accessControl: SecAccessControl = SecAccessControlCreateWithFlags(
                      nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, [], nil)!,
                    authenticationContext: LAContext? = nil) throws {
          key = CryptoKit.P256.KeyAgreement.PrivateKey(compactRepresentable: compactRepresentable)
        }

        public init(dataRepresentation: Data, authenticationContext: LAContext? = nil) throws {
          key = try CryptoKit.P256.KeyAgreement.PrivateKey(rawRepresentation: dataRepresentation)
        }

        public var publicKey: CryptoKit.P256.KeyAgreement.PublicKey { key.publicKey }

        public var dataRepresentation: Data { key.rawRepresentation }

        public func sharedSecretFromKeyAgreement(
          with publicKeyShare: CryptoKit.P256.KeyAgreement.PublicKey
        ) throws -> SharedSecret {
          try key.sharedSecretFromKeyAgreement(with: publicKeyShare)
        }
      }
    }
  }

}
