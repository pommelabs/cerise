// The Foundation Swift overlay: FileHandle's throwing read, write and seek
// methods (iOS 13.4), over the NSError-returning methods that the header
// refines for Swift. The Objective-C methods report a nil result without an
// error as an error, where Apple's return nil. Written from Apple's FileHandle documentation.

@_exported import Foundation // Clang module

extension FileHandle {
  /// Reads the data from the current offset to the end of the file.
  public func readToEnd() throws -> Data? {
    try __readDataToEndOfFileAndReturnError()
  }

  /// Reads up to `count` bytes from the current offset.
  public func read(upToCount count: Int) throws -> Data? {
    try __readDataUp(toLength: count)
  }

  /// Writes data at the current offset.
  public func write<T: DataProtocol>(contentsOf data: T) throws {
    // writeData: also exists, so the importer keeps an `error: ()` label.
    try __write(Data(data), error: ())
  }

  /// The current offset in the file.
  public func offset() throws -> UInt64 {
    var offset: UInt64 = 0
    try __getOffset(&offset)
    return offset
  }

  /// Moves to the end of the file, and returns the new offset.
  @discardableResult
  public func seekToEnd() throws -> UInt64 {
    var offset: UInt64 = 0
    try __seek(toEndReturningOffset: &offset)
    return offset
  }
}
