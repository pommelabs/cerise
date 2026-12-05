// WebKit's Swift API: the WKWebView methods that take a Result-based
// completion handler or are async, over the Objective-C methods that
// WKWebView.h refines for Swift.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/webkit/wkwebview).

@_exported import WebKit // Clang module
// On iOS, WebKit's headers import Network (for the data store's proxy
// configurations), so `import WebKit` makes Network's Swift API visible too.
@_exported import Network
import Foundation
import ObjectiveC

private func _result<T>(_ value: T?, _ error: Error?) -> Result<T, Error> {
  if let error { return .failure(error) }
  if let value { return .success(value) }
  return .failure(NSError(domain: WKErrorDomain, code: WKError.Code.unknown.rawValue))
}

@available(iOS 14.0, *)
extension WKWebView {
  /// Runs a script as the body of an async JavaScript function, with
  /// `arguments` as its parameters, and passes on what it returns.
  @preconcurrency
  public func callAsyncJavaScript(_ functionBody: String, arguments: [String: Any] = [:],
                                  in frame: WKFrameInfo? = nil, in contentWorld: WKContentWorld,
                                  completionHandler: (@MainActor (Result<Any, Error>) -> Void)? = nil) {
    __callAsyncJavaScript(functionBody, arguments: arguments, inFrame: frame, in: contentWorld) { value, error in
      completionHandler?(_result(value ?? NSNull(), error))
    }
  }

  /// Runs a script as the body of an async JavaScript function.
  public func callAsyncJavaScript(_ functionBody: String, arguments: [String: Any] = [:],
                                  in frame: WKFrameInfo? = nil,
                                  contentWorld: WKContentWorld) async throws -> Any? {
    try await withCheckedThrowingContinuation { k in
      __callAsyncJavaScript(functionBody, arguments: arguments, inFrame: frame, in: contentWorld) { value, error in
        if let error { k.resume(throwing: error) } else { k.resume(returning: value) }
      }
    }
  }

  /// Evaluates a script in a frame and a content world.
  @preconcurrency
  public func evaluateJavaScript(_ javaScript: String, in frame: WKFrameInfo? = nil,
                                 in contentWorld: WKContentWorld,
                                 completionHandler: (@MainActor (Result<Any, Error>) -> Void)? = nil) {
    __evaluateJavaScript(javaScript, inFrame: frame, in: contentWorld) { value, error in
      completionHandler?(_result(value ?? NSNull(), error))
    }
  }

  /// Evaluates a script in a frame and a content world.
  public func evaluateJavaScript(_ javaScript: String, in frame: WKFrameInfo? = nil,
                                 contentWorld: WKContentWorld) async throws -> Any? {
    try await withCheckedThrowingContinuation { k in
      __evaluateJavaScript(javaScript, inFrame: frame, in: contentWorld) { value, error in
        if let error { k.resume(throwing: error) } else { k.resume(returning: value) }
      }
    }
  }

  /// Makes a PDF of the web view's contents.
  @preconcurrency
  public func createPDF(configuration: WKPDFConfiguration = .init(),
                        completionHandler: @MainActor @escaping (Result<Data, Error>) -> Void) {
    __createPDF(with: configuration) { data, error in completionHandler(_result(data, error)) }
  }

  /// Makes a PDF of the web view's contents.
  public func pdf(configuration: WKPDFConfiguration = .init()) async throws -> Data {
    try await withCheckedThrowingContinuation { k in
      __createPDF(with: configuration) { data, error in k.resume(with: _result(data, error)) }
    }
  }

  /// Makes a web archive of the web view's contents.
  @preconcurrency
  public func createWebArchiveData(completionHandler: @MainActor @escaping (Result<Data, Error>) -> Void) {
    __createWebArchiveData { data, error in completionHandler(_result(data, error)) }
  }

  /// Makes a web archive of the web view's contents.
  public func webArchiveData() async throws -> Data {
    try await withCheckedThrowingContinuation { k in
      __createWebArchiveData { data, error in k.resume(with: _result(data, error)) }
    }
  }

  /// Searches the page for a string.
  @preconcurrency
  public func find(_ string: String, configuration: WKFindConfiguration = .init(),
                   completionHandler: @MainActor @escaping (WKFindResult) -> Void) {
    __find(string, with: configuration, completionHandler: completionHandler)
  }

  /// Searches the page for a string.
  public func find(_ string: String, configuration: WKFindConfiguration = .init()) async -> WKFindResult {
    await withCheckedContinuation { k in
      __find(string, with: configuration) { k.resume(returning: $0) }
    }
  }
}

@available(iOS 17.0, *)
private final class _ProxyConfigurationsBox {
  let value: [ProxyConfiguration]
  init(_ value: [ProxyConfiguration]) { self.value = value }
}

private nonisolated(unsafe) var _dataStoreProxyConfigurationsKey: UInt8 = 0

extension WKWebsiteDataStore {
  /// The proxies that web views using this data store load through.
  @available(iOS 17.0, *)
  public var proxyConfigurations: [ProxyConfiguration] {
    get {
      let box = objc_getAssociatedObject(self, &_dataStoreProxyConfigurationsKey) as? _ProxyConfigurationsBox
      return box?.value ?? []
    }
    set {
      objc_setAssociatedObject(self, &_dataStoreProxyConfigurationsKey, _ProxyConfigurationsBox(newValue),
                               .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
    }
  }
}
