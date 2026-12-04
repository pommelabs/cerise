// VisionKit: Live Text image analysis.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/visionkit/imageanalyzer and
// developer.apple.com/documentation/visionkit/imageanalysisinteraction).
// Only the image analysis part of the framework is here. Bodies are cerise's
// own. There is no text or code recognition: ImageAnalyzer.isSupported is
// false, as on devices that can't run the analysis, so apps leave Live Text
// off. See swift/README.md.

import Foundation
import CoreGraphics
import ImageIO
import UIKit

/// Finds text, machine-readable codes and subjects in images.
@available(iOS 16.0, *)
public final class ImageAnalyzer: @unchecked Sendable {
  /// The kinds of item an analysis looks for.
  public struct AnalysisTypes: OptionSet, Sendable {
    public let rawValue: UInt
    public init(rawValue: UInt) { self.rawValue = rawValue }
    public static let text = AnalysisTypes(rawValue: 1 << 0)
    public static let machineReadableCode = AnalysisTypes(rawValue: 1 << 1)
    public static let visualLookUp = AnalysisTypes(rawValue: 1 << 2)
  }

  /// What an analysis looks for, and in which languages.
  public struct Configuration: Sendable {
    public let analysisTypes: AnalysisTypes
    public var locales: [String] = []
    public init(_ types: AnalysisTypes) { analysisTypes = types }
  }

  /// The errors cerise's analyzer throws.
  enum _Unsupported: Error { case analysis }

  /// Whether this device can analyse images. Never, here.
  public final class var isSupported: Bool { false }

  /// The languages text recognition reads. None, here.
  public final class var supportedTextRecognitionLanguages: [String] { [] }

  public init() {}

  public final func analyze(_ image: UIImage, configuration: Configuration) async throws -> ImageAnalysis {
    throw _Unsupported.analysis
  }

  public final func analyze(_ image: UIImage, orientation: UIImage.Orientation, configuration: Configuration) async throws -> ImageAnalysis {
    throw _Unsupported.analysis
  }

  public final func analyze(_ cgImage: CGImage, orientation: CGImagePropertyOrientation, configuration: Configuration) async throws -> ImageAnalysis {
    throw _Unsupported.analysis
  }

  public final func analyze(imageAt url: URL, orientation: CGImagePropertyOrientation, configuration: Configuration) async throws -> ImageAnalysis {
    throw _Unsupported.analysis
  }
}

/// The result of analysing an image.
@available(iOS 16.0, *)
public final class ImageAnalysis: @unchecked Sendable {
  init() {}

  /// The text the analysis found, as one string.
  public final var transcript: String { "" }

  /// Whether the analysis found any item of the given kinds.
  public final func hasResults(for analysisTypes: ImageAnalyzer.AnalysisTypes) -> Bool { false }
}

/// The interaction that lets people select text and codes in an analysed
/// image view.
@available(iOS 16.0, *)
@MainActor
@objc public final class ImageAnalysisInteraction: NSObject, UIInteraction {
  /// The ways people can interact with an analysed image.
  public struct InteractionTypes: OptionSet, Sendable {
    public var rawValue: UInt
    public init(rawValue: UInt) { self.rawValue = rawValue }
    public static let automatic = InteractionTypes(rawValue: ~0)
    public static let automaticTextOnly = InteractionTypes(rawValue: 1 << 0 | 1 << 1)
    public static let textSelection = InteractionTypes(rawValue: 1 << 0)
    public static let dataDetectors = InteractionTypes(rawValue: 1 << 1)
    public static let imageSubject = InteractionTypes(rawValue: 1 << 2)
    public static let visualLookUp = InteractionTypes(rawValue: 1 << 3)
  }

  public override init() { super.init() }

  /// The analysis whose items the interaction offers.
  public final var analysis: ImageAnalysis?

  /// The interactions the app would like to offer.
  public final var preferredInteractionTypes: InteractionTypes = []

  /// The interactions offered now. None, without an analysis.
  public final var activeInteractionTypes: InteractionTypes { [] }

  /// The selected text. Nothing can be selected here.
  public final var selectedText: String { "" }

  /// All the text the analysis found.
  public final var text: String { analysis?.transcript ?? "" }

  /// Whether some text is selected.
  public final var hasActiveTextSelection: Bool { false }

  /// Clears the text selection.
  public final func resetTextSelection() {}

  /// Whether the analysis has text at a point in the view.
  public final func analysisHasText(at point: CGPoint) -> Bool { false }

  /// Whether there is an interactive item at a point in the view.
  public final func hasInteractiveItem(at point: CGPoint) -> Bool { false }

  /// Tells the interaction that the image's frame in the view changed.
  public final func setContentsRectNeedsUpdate() {}

  // UIInteraction.
  public private(set) weak final var view: UIView?
  public final func willMove(to view: UIView?) {}
  public final func didMove(to view: UIView?) { self.view = view }
}
