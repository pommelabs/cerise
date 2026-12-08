// NSItemProvider's Swift API for bridged value types: URL, String and the
// rest load and register through their Objective-C classes.
//
// Written for cerise from Apple's public documentation
// (NSItemProvider.canLoadObject(ofClass:), loadObject(ofClass:completionHandler:),
// registerObject(ofClass:visibility:loadHandler:)).

extension NSItemProvider {
  /// Whether the provider can load an object of a bridged type such as URL.
  @available(iOS 11.0, *)
  @_alwaysEmitIntoClient
  public func canLoadObject<T: _ObjectiveCBridgeable>(ofClass: T.Type) -> Bool
  where T._ObjectiveCType: NSItemProviderReading {
    return canLoadObject(ofClass: T._ObjectiveCType.self)
  }

  /// Loads an object of a bridged type such as URL.
  @available(iOS 11.0, *)
  @_alwaysEmitIntoClient
  @discardableResult
  public func loadObject<T: _ObjectiveCBridgeable>(
    ofClass: T.Type, completionHandler: @escaping @Sendable (T?, Error?) -> Void
  ) -> Progress where T._ObjectiveCType: NSItemProviderReading {
    return loadObject(ofClass: T._ObjectiveCType.self) { object, error in
      var result: T? = nil
      if let object = object as? T._ObjectiveCType {
        T._forceBridgeFromObjectiveC(object, result: &result)
      }
      completionHandler(result, error)
    }
  }
}
