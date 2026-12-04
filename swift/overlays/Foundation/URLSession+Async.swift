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
