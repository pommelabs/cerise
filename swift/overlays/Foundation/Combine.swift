// Foundation re-exports Combine, as on iOS: code that imports Foundation, or
// a module that re-exports it such as SwiftUI, can use ObservableObject
// and AnyCancellable without importing Combine, and Xcode-built interfaces
// name `Foundation.ObservableObject`. Foundation's publishers and
// schedulers are in Publishers.swift.
@_exported import Combine
