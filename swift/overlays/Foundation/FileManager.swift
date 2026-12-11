// Foundation overlay: FileManager's Swift-only methods.
//
// Written for cerise from Apple's public FileManager documentation
// (developer.apple.com/documentation/foundation/filemanager/replaceitemat(_:withitemat:backupitemname:options:)).

@_exported import Foundation

extension FileManager {
  /// Replaces the item at one URL with the item at another, keeping a
  /// backup under `backupItemName` if one is given, and returns where the
  /// replaced item now is.
  @available(swift, introduced: 4)
  public func replaceItemAt(_ originalItemURL: URL, withItemAt newItemURL: URL,
                            backupItemName: String? = nil,
                            options: FileManager.ItemReplacementOptions = []) throws -> URL? {
    var resulting: NSURL?
    try replaceItem(at: originalItemURL, withItemAt: newItemURL, backupItemName: backupItemName,
                    options: options, resultingItemURL: &resulting)
    return resulting as URL?
  }
}
