// Foundation re-exports Combine, as on iOS: code that imports Foundation, or
// a module that re-exports it such as SwiftUI, can use ObservableObject
// and AnyCancellable without importing Combine, and Xcode-built interfaces
// name `Foundation.ObservableObject`.
//
// Only the interface re-exports it: the runtime doesn't build Combine yet
// (see swift/README.md).
#if CERISE_SDK_INTERFACE
@_exported import Combine
#endif
