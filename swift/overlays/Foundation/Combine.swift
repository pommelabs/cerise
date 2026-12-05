// Foundation makes a few of Combine's declarations visible, as on iOS: code
// that imports Foundation, or a module that re-exports it such as SwiftUI,
// can use ObservableObject, @Published and AnyCancellable without importing
// Combine, and Xcode-built interfaces name `Foundation.ObservableObject`.
//
// The rest of Combine needs `import Combine`: on iOS, `import Foundation`
// alone doesn't make Combine's `Deferred` or `Just` visible, and apps
// (Firefox) declare types with those names. A scoped `@_exported import`
// would say this, but a textual interface prints it as an import of all of
// Combine, so these are type aliases instead.
// Foundation's publishers and schedulers are in Publishers.swift.
import Combine

public typealias ObservableObject = Combine.ObservableObject
public typealias Published<Value> = Combine.Published<Value>
public typealias AnyCancellable = Combine.AnyCancellable
public typealias Cancellable = Combine.Cancellable
