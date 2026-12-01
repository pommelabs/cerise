// The UIKit Swift overlay: UIApplicationMain and the static main() that @main
// calls on an app delegate.
//
// Apps compile against the .swiftinterface made from this file
// (swift/build.py) and run with the libswiftUIKit.dylib built from it
// (swift/build-runtime.py).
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
  _UIApplicationMain(
    argc, UnsafeMutableRawPointer(argv),
    principalClassName?._bridgeToObjectiveC(),
    delegateClassName?._bridgeToObjectiveC())
}

/// UIKit's C entry point. Its arguments are all register-sized, so the
/// Swift and C calling conventions agree.
@_silgen_name("UIApplicationMain")
internal func _UIApplicationMain(
  _ argc: Int32,
  _ argv: UnsafeMutableRawPointer?,
  _ principalClassName: NSString?,
  _ delegateClassName: NSString?
) -> Int32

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
