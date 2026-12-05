// URLSession's async API (iOS 15).
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/foundation/urlsession). Each method
// runs the completion-handler task of the same kind and cancels it when the
// calling task is cancelled.

private final class _TaskBox: @unchecked Sendable {
  var task: URLSessionTask?
}

@available(iOS 15.0, *)
extension URLSession {
  private func _run<T>(
    _ delegate: URLSessionTaskDelegate?,
    _ make: (@escaping @Sendable (T?, URLResponse?, Error?) -> Void) -> URLSessionTask
  ) async throws -> (T, URLResponse) {
    let box = _TaskBox()
    return try await withTaskCancellationHandler {
      try await withCheckedThrowingContinuation { (k: CheckedContinuation<(T, URLResponse), Error>) in
        let task = make { value, response, error in
          if let value, let response {
            k.resume(returning: (value, response))
          } else {
            k.resume(throwing: error ?? URLError(.unknown))
          }
        }
        if let delegate { task.delegate = delegate }
        box.task = task
        task.resume()
      }
    } onCancel: {
      box.task?.cancel()
    }
  }

  /// Downloads the contents of a URL based on the specified URL request.
  public func data(for request: URLRequest, delegate: URLSessionTaskDelegate? = nil)
    async throws -> (Data, URLResponse) {
    try await _run(delegate) { dataTask(with: request, completionHandler: $0) }
  }

  /// Retrieves the contents of a URL.
  public func data(from url: URL, delegate: URLSessionTaskDelegate? = nil)
    async throws -> (Data, URLResponse) {
    try await _run(delegate) { dataTask(with: url, completionHandler: $0) }
  }

  /// Downloads the contents of a URL based on the specified URL request.
  // Disfavoured so that an app's own data(from:) on URLSession, which
  // Apple's SDK lets shadow this one, isn't ambiguous with it.
  @_disfavoredOverload
  public func data(for request: URLRequest) async throws -> (Data, URLResponse) {
    try await _run(nil) { dataTask(with: request, completionHandler: $0) }
  }

  /// Retrieves the contents of a URL.
  // Disfavoured so that an app's own data(from:) on URLSession, which
  // Apple's SDK lets shadow this one, isn't ambiguous with it.
  @_disfavoredOverload
  public func data(from url: URL) async throws -> (Data, URLResponse) {
    try await _run(nil) { dataTask(with: url, completionHandler: $0) }
  }

  /// Retrieves the contents of a URL based on the specified URL request,
  /// as a sequence of bytes. (cerise delivers the bytes once the whole body
  /// has loaded, rather than as they arrive.)
  public func bytes(for request: URLRequest, delegate: URLSessionTaskDelegate? = nil)
    async throws -> (AsyncBytes, URLResponse) {
    let (data, response) = try await _run(delegate) { dataTask(with: request, completionHandler: $0) }
    return (AsyncBytes(data), response)
  }

  /// Retrieves the contents of a URL as a sequence of bytes.
  public func bytes(from url: URL, delegate: URLSessionTaskDelegate? = nil)
    async throws -> (AsyncBytes, URLResponse) {
    try await bytes(for: URLRequest(url: url), delegate: delegate)
  }

  /// The bytes of a response body, as an asynchronous sequence.
  public struct AsyncBytes: AsyncSequence, Sendable {
    public typealias Element = UInt8
    internal let _data: Data
    internal init(_ data: Data) { _data = data }

    /// The task the bytes come from.
    public var task: URLSessionDataTask { fatalError("cerise: AsyncBytes.task is not available") }

    public struct AsyncIterator: AsyncIteratorProtocol {
      internal var _base: Data.Iterator
      public mutating func next() async throws -> UInt8? { _base.next() }
    }

    public func makeAsyncIterator() -> AsyncIterator { AsyncIterator(_base: _data.makeIterator()) }
  }

  /// Uploads data to a URL based on the specified URL request.
  public func upload(for request: URLRequest, from bodyData: Data,
                     delegate: URLSessionTaskDelegate? = nil) async throws -> (Data, URLResponse) {
    try await _run(delegate) { uploadTask(with: request, from: bodyData, completionHandler: $0) }
  }

  /// Uploads a file to a URL based on the specified URL request.
  public func upload(for request: URLRequest, fromFile fileURL: URL,
                     delegate: URLSessionTaskDelegate? = nil) async throws -> (Data, URLResponse) {
    try await _run(delegate) { uploadTask(with: request, fromFile: fileURL, completionHandler: $0) }
  }

  /// Downloads a file based on the specified URL request, to a file the
  /// caller then owns.
  public func download(for request: URLRequest, delegate: URLSessionTaskDelegate? = nil)
    async throws -> (URL, URLResponse) {
    try await _run(delegate) { done in
      downloadTask(with: request) { location, response, error in
        done(location.flatMap(_keepDownload), response, error)
      }
    }
  }

  /// Downloads a file from a URL, to a file the caller then owns.
  public func download(from url: URL, delegate: URLSessionTaskDelegate? = nil)
    async throws -> (URL, URLResponse) {
    try await _run(delegate) { done in
      downloadTask(with: url) { location, response, error in
        done(location.flatMap(_keepDownload), response, error)
      }
    }
  }
}

/// Moves a downloaded file out of the place the completion handler's
/// caller deletes it from.
private func _keepDownload(_ location: URL) -> URL? {
  let kept = FileManager.default.temporaryDirectory
    .appendingPathComponent("CFNetworkDownload_" + UUID().uuidString + ".tmp")
  do {
    try FileManager.default.moveItem(at: location, to: kept)
    return kept
  } catch {
    return location
  }
}
