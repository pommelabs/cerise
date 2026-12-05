// Speech's Swift API (iOS 26): SpeechAnalyzer, the modules it runs
// (SpeechTranscriber) and the asset inventory that installs their models.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/speech/speechanalyzer). cerise has no
// speech models: transcription is never available, no locale is supported,
// and a module's results end without any.

@_exported import Speech // Clang module
import Foundation
import AVFAudio

/// A module that analyzes audio for a SpeechAnalyzer.
@available(iOS 26.0, *)
public protocol SpeechModule: AnyObject, Sendable {
  /// The audio formats the module can analyze, best first.
  var availableCompatibleAudioFormats: [AVAudioFormat] { get async }
}

/// A module whose analysis depends on the language spoken.
@available(iOS 26.0, *)
public protocol LocaleDependentSpeechModule: SpeechModule {
  /// The locales the module can be used with on this device.
  static var supportedLocales: [Locale] { get async }
  /// The locales whose models are installed.
  static var installedLocales: [Locale] { get async }
  /// The supported locale that matches `locale`, if there is one.
  static func supportedLocale(equivalentTo locale: Locale) async -> Locale?
  /// The locales this instance was made for.
  var selectedLocales: [Locale] { get }
}

/// A result a module produced.
@available(iOS 26.0, *)
public protocol SpeechModuleResult {
  /// Whether this result will not change any more.
  var isFinal: Bool { get }
}

/// Transcribes speech to text.
@available(iOS 26.0, *)
public final class SpeechTranscriber: LocaleDependentSpeechModule, @unchecked Sendable {
  /// Options that change the text produced.
  public enum TranscriptionOption: Hashable, Sendable {
    case etiquetteReplacements
  }

  /// Options that change when and how results are reported.
  public enum ReportingOption: Hashable, Sendable {
    case volatileResults
    case alternativeTranscriptions
    case frequentFinalization
    case fastResults
  }

  /// Attributes to add to the text of results.
  public enum ResultAttributeOption: Hashable, Sendable {
    case audioTimeRange
    case transcriptionConfidence
  }

  /// Ready-made sets of options.
  public enum Preset: Sendable {
    case transcription
    case transcriptionWithAlternatives
    case timeIndexedTranscriptionWithAlternatives
    case progressiveTranscription
    case timeIndexedProgressiveTranscription
  }

  /// A piece of transcribed text.
  public struct Result: SpeechModuleResult, Sendable, CustomStringConvertible {
    /// The most likely transcription.
    public let text: AttributedString
    /// Other possible transcriptions, most likely first.
    public let alternatives: [AttributedString]
    public let isFinal: Bool
    public var description: String { String(text.characters) }
  }

  /// Whether transcription can run on this device. Always false in cerise.
  public static var isAvailable: Bool { false }

  public static var supportedLocales: [Locale] { get async { [] } }
  public static var installedLocales: [Locale] { get async { [] } }
  public static func supportedLocale(equivalentTo locale: Locale) async -> Locale? { nil }

  public let selectedLocales: [Locale]
  public let transcriptionOptions: Set<TranscriptionOption>
  public let reportingOptions: Set<ReportingOption>
  public let attributeOptions: Set<ResultAttributeOption>

  public init(locale: Locale, transcriptionOptions: Set<TranscriptionOption>,
              reportingOptions: Set<ReportingOption>,
              attributeOptions: Set<ResultAttributeOption>) {
    self.selectedLocales = [locale]
    self.transcriptionOptions = transcriptionOptions
    self.reportingOptions = reportingOptions
    self.attributeOptions = attributeOptions
  }

  public convenience init(locale: Locale, preset: Preset) {
    self.init(locale: locale, transcriptionOptions: [], reportingOptions: [], attributeOptions: [])
  }

  public var availableCompatibleAudioFormats: [AVAudioFormat] { get async { [] } }

  /// The transcriber's results, in order. In cerise there are none.
  public var results: AsyncThrowingStream<Result, any Error> {
    AsyncThrowingStream { $0.finish() }
  }
}

/// Audio for a SpeechAnalyzer to analyze.
@available(iOS 26.0, *)
public struct AnalyzerInput: @unchecked Sendable {
  public let buffer: AVAudioPCMBuffer

  public init(buffer: AVAudioPCMBuffer) {
    self.buffer = buffer
  }
}

/// Errors a SpeechAnalyzer and its modules report.
@available(iOS 26.0, *)
public struct SpeechAnalyzerError: Error, Sendable, CustomStringConvertible {
  public var description: String { "Speech analysis isn't available on this device." }
}

/// Runs speech modules over audio.
@available(iOS 26.0, *)
public final actor SpeechAnalyzer {
  /// Settings for an analyzer.
  public struct Options: Sendable {
    public enum ModelRetention: Sendable {
      case whileInUse
      case lingering
      case processLifetime
    }

    public var priority: TaskPriority
    public var modelRetention: ModelRetention

    public init(priority: TaskPriority, modelRetention: ModelRetention) {
      self.priority = priority
      self.modelRetention = modelRetention
    }
  }

  public nonisolated let modules: [any SpeechModule]
  public nonisolated let options: Options?

  public init(modules: [any SpeechModule], options: Options? = nil) {
    self.modules = modules
    self.options = options
  }

  /// The best audio format all the modules accept, or nil when there is
  /// none (always, in cerise).
  public static func bestAvailableAudioFormat(compatibleWith modules: [any SpeechModule]) async
    -> AVAudioFormat?
  {
    nil
  }

  /// Loads the modules' models before audio arrives.
  public func prepareToAnalyze(in audioFormat: AVAudioFormat?) async throws {
    throw SpeechAnalyzerError()
  }

  /// Starts analyzing audio from `inputSequence`.
  public func start<InputSequence: AsyncSequence & Sendable>(inputSequence: InputSequence)
    async throws where InputSequence.Element == AnalyzerInput
  {
    throw SpeechAnalyzerError()
  }

  /// Analyzes `inputSequence` until it ends.
  public func analyzeSequence<InputSequence: AsyncSequence & Sendable>(
    _ inputSequence: InputSequence
  ) async throws -> Double? where InputSequence.Element == AnalyzerInput {
    throw SpeechAnalyzerError()
  }

  /// Finishes the analysis of the audio given so far, then stops.
  public func finalizeAndFinishThroughEndOfInput() async throws {}

  /// Stops at once, dropping audio not yet analyzed.
  public func cancelAndFinishNow() async {}
}

/// The speech models installed on the device.
@available(iOS 26.0, *)
public enum AssetInventory {
  /// Whether the models for some modules are installed.
  public enum Status: Comparable, Sendable {
    case unsupported
    case supported
    case downloading
    case installed
  }

  /// The status of the models `modules` need. Always unsupported in cerise.
  public static func status(forModules modules: [any SpeechModule]) async -> Status {
    .unsupported
  }

  /// A request that installs the models `modules` need, or nil when there
  /// is nothing to install.
  public static func assetInstallationRequest(supporting modules: [any SpeechModule]) async throws
    -> AssetInstallationRequest?
  {
    nil
  }
}

/// Downloads and installs speech models.
@available(iOS 26.0, *)
public final class AssetInstallationRequest: @unchecked Sendable {
  public let progress: Progress

  init() {
    progress = Progress(totalUnitCount: 0)
  }

  public func downloadAndInstall() async throws {
    throw SpeechAnalyzerError()
  }
}
