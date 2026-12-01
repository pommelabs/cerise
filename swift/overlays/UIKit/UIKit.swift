// The UIKit Swift overlay: UIApplicationMain and the static main() that @main
// calls on an app delegate.
//
// Apps compile against the .swiftinterface made from this file and link
// against the OS's libswiftUIKit.dylib, which has the real implementations of
// the non-inlinable declarations. Their bodies here are placeholders.
//
// Checked against an Xcode 27.2 build of conformance's hello-swift: @main
// compiles to an inlined call to the Swift UIApplicationMain below, with the
// class name from NSStringFromClass.

@_exported import UIKit // Clang module
import Foundation

/// Creates the application object and the application delegate and sets up
/// the event cycle.
///
/// This is the signature the OS's libswiftUIKit exports: an Xcode 27.2 build
/// of hello-swift imports
/// $s5UIKit17UIApplicationMainys5Int32VAD_SpySpys4Int8VGGSgSSSgAJtF, whose
/// argv is an optional pointer to non-optional C strings.
public func UIApplicationMain(
  _ argc: Int32,
  _ argv: UnsafeMutablePointer<UnsafeMutablePointer<Int8>>!,
  _ principalClassName: String?,
  _ delegateClassName: String?
) -> Int32 {
  fatalError("UIApplicationMain is implemented by the OS's libswiftUIKit")
}

/// Accepts `CommandLine.unsafeArgv` as is. Inlined into the caller, which
/// then calls the version above.
@_alwaysEmitIntoClient
public func UIApplicationMain(
  _ argc: Int32,
  _ argv: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>,
  _ principalClassName: String?,
  _ delegateClassName: String?
) -> Int32 {
  let cStrings = UnsafeMutableRawPointer(argv)
    .assumingMemoryBound(to: UnsafeMutablePointer<Int8>.self)
  return UIApplicationMain(argc, cStrings, principalClassName, delegateClassName)
}

extension UIApplicationDelegate {
  /// The entry point of an app whose delegate is marked `@main`.
  @_alwaysEmitIntoClient
  public static func main() {
    _ = UIApplicationMain(
      CommandLine.argc, CommandLine.unsafeArgv, nil, NSStringFromClass(self))
  }
}
