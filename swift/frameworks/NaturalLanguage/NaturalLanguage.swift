// NaturalLanguage: identifying the language of a piece of text.
//
// Written for cerise from Apple's public documentation
// (developer.apple.com/documentation/naturallanguage: NLLanguage,
// NLLanguageRecognizer). Bodies are cerise's own. The recognizer is a small
// heuristic, not a trained model: it picks a language from the Unicode
// scripts in the text, and among Latin-script languages from how many of
// each language's most common words appear. Confidences are the share of
// the evidence each language got, so they sum to 1.

import Foundation

/// A language, named by its BCP 47 code.
public struct NLLanguage: RawRepresentable, Hashable, Sendable {
  public let rawValue: String
  public init(rawValue: String) { self.rawValue = rawValue }
  public init(_ rawValue: String) { self.rawValue = rawValue }

  public static let undetermined = NLLanguage("und")
  public static let amharic = NLLanguage("am")
  public static let arabic = NLLanguage("ar")
  public static let armenian = NLLanguage("hy")
  public static let bengali = NLLanguage("bn")
  public static let bulgarian = NLLanguage("bg")
  public static let burmese = NLLanguage("my")
  public static let catalan = NLLanguage("ca")
  public static let cherokee = NLLanguage("chr")
  public static let croatian = NLLanguage("hr")
  public static let czech = NLLanguage("cs")
  public static let danish = NLLanguage("da")
  public static let dutch = NLLanguage("nl")
  public static let english = NLLanguage("en")
  public static let finnish = NLLanguage("fi")
  public static let french = NLLanguage("fr")
  public static let georgian = NLLanguage("ka")
  public static let german = NLLanguage("de")
  public static let greek = NLLanguage("el")
  public static let gujarati = NLLanguage("gu")
  public static let hebrew = NLLanguage("he")
  public static let hindi = NLLanguage("hi")
  public static let hungarian = NLLanguage("hu")
  public static let icelandic = NLLanguage("is")
  public static let indonesian = NLLanguage("id")
  public static let italian = NLLanguage("it")
  public static let japanese = NLLanguage("ja")
  public static let kannada = NLLanguage("kn")
  public static let kazakh = NLLanguage("kk")
  public static let khmer = NLLanguage("km")
  public static let korean = NLLanguage("ko")
  public static let lao = NLLanguage("lo")
  public static let malay = NLLanguage("ms")
  public static let malayalam = NLLanguage("ml")
  public static let marathi = NLLanguage("mr")
  public static let mongolian = NLLanguage("mn")
  public static let norwegian = NLLanguage("nb")
  public static let oriya = NLLanguage("or")
  public static let persian = NLLanguage("fa")
  public static let polish = NLLanguage("pl")
  public static let portuguese = NLLanguage("pt")
  public static let punjabi = NLLanguage("pa")
  public static let romanian = NLLanguage("ro")
  public static let russian = NLLanguage("ru")
  public static let simplifiedChinese = NLLanguage("zh-Hans")
  public static let sinhalese = NLLanguage("si")
  public static let slovak = NLLanguage("sk")
  public static let spanish = NLLanguage("es")
  public static let swedish = NLLanguage("sv")
  public static let tamil = NLLanguage("ta")
  public static let telugu = NLLanguage("te")
  public static let thai = NLLanguage("th")
  public static let tibetan = NLLanguage("bo")
  public static let traditionalChinese = NLLanguage("zh-Hant")
  public static let turkish = NLLanguage("tr")
  public static let ukrainian = NLLanguage("uk")
  public static let urdu = NLLanguage("ur")
  public static let vietnamese = NLLanguage("vi")
}

/// Identifies the language of text it is given.
open class NLLanguageRecognizer: NSObject {
  /// Hints: how likely each language is before any text is seen.
  open var languageHints: [NLLanguage: Double] = [:]
  /// When not empty, the only languages the recognizer may answer with.
  open var languageConstraints: [NLLanguage] = []

  private var text = ""

  public override init() { super.init() }

  /// The most likely language of `string`, or nil.
  open class func dominantLanguage(for string: String) -> NLLanguage? {
    let recognizer = NLLanguageRecognizer()
    recognizer.processString(string)
    return recognizer.dominantLanguage
  }

  /// Adds text to what the recognizer has seen.
  open func processString(_ string: String) {
    text += text.isEmpty ? string : " " + string
  }

  /// Forgets the text seen so far, keeping hints and constraints.
  open func reset() { text = "" }

  /// The most likely language of the text seen so far, or nil.
  open var dominantLanguage: NLLanguage? {
    languageHypotheses(withMaximum: 1).max { $0.value < $1.value }?.key
  }

  /// Up to `maxHypotheses` languages, each with its probability.
  open func languageHypotheses(withMaximum maxHypotheses: Int) -> [NLLanguage: Double] {
    guard maxHypotheses > 0 else { return [:] }
    var scores = Self.scores(text)
    if !languageConstraints.isEmpty {
      let allowed = Set(languageConstraints)
      scores = scores.filter { allowed.contains($0.key) }
    }
    for (language, hint) in languageHints where hint > 0 {
      if let score = scores[language] { scores[language] = score * (1 + hint) }
    }
    let total = scores.values.reduce(0, +)
    guard total > 0 else { return [:] }
    let best = scores.sorted { $0.value != $1.value ? $0.value > $1.value : $0.key.rawValue < $1.key.rawValue }
    var result: [NLLanguage: Double] = [:]
    for (language, score) in best.prefix(maxHypotheses) { result[language] = score / total }
    return result
  }

  // MARK: Scoring

  /// Evidence for each language: one point per letter in a script that
  /// only it uses, and for Latin, Cyrillic and Arabic letters a share
  /// split by the common words found.
  static func scores(_ text: String) -> [NLLanguage: Double] {
    var scores: [NLLanguage: Double] = [:]
    var latin = 0.0, cyrillic = 0.0, arabic = 0.0, han = 0.0
    var kana = false
    for scalar in text.unicodeScalars {
      let v = scalar.value
      switch v {
      case 0x41...0x5A, 0x61...0x7A, 0xC0...0x24F, 0x1E00...0x1EFF: latin += 1
      case 0x370...0x3FF: scores[.greek, default: 0] += 1
      case 0x400...0x4FF: cyrillic += 1
      case 0x530...0x58F: scores[.armenian, default: 0] += 1
      case 0x590...0x5FF: scores[.hebrew, default: 0] += 1
      case 0x600...0x6FF, 0x750...0x77F: arabic += 1
      case 0x900...0x97F: scores[.hindi, default: 0] += 1
      case 0x980...0x9FF: scores[.bengali, default: 0] += 1
      case 0xA00...0xA7F: scores[.punjabi, default: 0] += 1
      case 0xA80...0xAFF: scores[.gujarati, default: 0] += 1
      case 0xB00...0xB7F: scores[.oriya, default: 0] += 1
      case 0xB80...0xBFF: scores[.tamil, default: 0] += 1
      case 0xC00...0xC7F: scores[.telugu, default: 0] += 1
      case 0xC80...0xCFF: scores[.kannada, default: 0] += 1
      case 0xD00...0xD7F: scores[.malayalam, default: 0] += 1
      case 0xD80...0xDFF: scores[.sinhalese, default: 0] += 1
      case 0xE00...0xE7F: scores[.thai, default: 0] += 1
      case 0xE80...0xEFF: scores[.lao, default: 0] += 1
      case 0xF00...0xFFF: scores[.tibetan, default: 0] += 1
      case 0x1000...0x109F: scores[.burmese, default: 0] += 1
      case 0x10A0...0x10FF: scores[.georgian, default: 0] += 1
      case 0x1100...0x11FF, 0x3130...0x318F, 0xAC00...0xD7AF: scores[.korean, default: 0] += 1
      case 0x1200...0x139F: scores[.amharic, default: 0] += 1
      case 0x13A0...0x13FF: scores[.cherokee, default: 0] += 1
      case 0x1780...0x17FF: scores[.khmer, default: 0] += 1
      case 0x1800...0x18AF: scores[.mongolian, default: 0] += 1
      case 0x3040...0x30FF:
        kana = true
        scores[.japanese, default: 0] += 1
      case 0x4E00...0x9FFF, 0x3400...0x4DBF: han += 1
      default: break
      }
    }
    if han > 0 {
      if kana {
        scores[.japanese, default: 0] += han
      } else {
        // Characters simplified Chinese changed; their presence tips it.
        let simplified = text.unicodeScalars.contains { Self.simplifiedOnly.contains($0.value) }
        scores[simplified ? .simplifiedChinese : .traditionalChinese, default: 0] += han
      }
    }
    let words = text.lowercased().split { !$0.isLetter && $0 != "'" }.map(String.init)
    func split(_ weight: Double, among table: [(NLLanguage, Set<String>)], fallback: NLLanguage) {
      guard weight > 0 else { return }
      var hits: [NLLanguage: Double] = [:]
      for word in words {
        for (language, common) in table where common.contains(word) { hits[language, default: 0] += 1 }
      }
      let total = hits.values.reduce(0, +)
      if total == 0 {
        scores[fallback, default: 0] += weight
        return
      }
      for (language, count) in hits { scores[language, default: 0] += weight * count / total }
    }
    split(latin, among: Self.latinWords, fallback: .english)
    split(cyrillic, among: Self.cyrillicWords, fallback: .russian)
    split(arabic, among: Self.arabicWords, fallback: .arabic)
    return scores
  }

  static let simplifiedOnly: Set<UInt32> = [
    0x4E2A, 0x8FD9, 0x4EEC, 0x6765, 0x65F6, 0x4E3A, 0x8BF4, 0x56FD, 0x5B66, 0x5BF9,
    0x53D1, 0x8FC7, 0x4E1C, 0x957F, 0x95EE, 0x5173, 0x8FD8, 0x5F00, 0x8FDB, 0x7ECF,
  ]

  static let latinWords: [(NLLanguage, Set<String>)] = [
    (.english, ["the", "and", "of", "to", "is", "in", "that", "it", "you", "was", "for", "on", "are", "with", "this", "be", "have", "not", "but", "they"]),
    (.french, ["le", "la", "les", "et", "est", "des", "une", "un", "du", "que", "pas", "pour", "dans", "qui", "sur", "avec", "ce", "il", "sont", "nous"]),
    (.german, ["der", "die", "und", "das", "ist", "nicht", "ich", "mit", "sie", "ein", "eine", "zu", "den", "es", "auf", "sich", "dem", "auch", "wir", "wie"]),
    (.spanish, ["el", "los", "las", "es", "y", "que", "del", "por", "con", "una", "para", "como", "pero", "su", "lo", "más", "está", "muy", "también", "sus"]),
    (.italian, ["il", "di", "che", "è", "per", "non", "una", "sono", "della", "con", "gli", "anche", "come", "questo", "nel", "alla", "ma", "più", "sul", "delle"]),
    (.portuguese, ["o", "os", "não", "que", "uma", "um", "do", "da", "em", "com", "para", "é", "mais", "como", "dos", "das", "mas", "foi", "ao", "também"]),
    (.dutch, ["de", "het", "een", "en", "van", "is", "niet", "dat", "op", "te", "zijn", "met", "voor", "ook", "maar", "wordt", "deze", "naar", "bij", "ik"]),
    (.swedish, ["och", "att", "det", "som", "en", "på", "är", "av", "för", "med", "till", "den", "inte", "har", "jag", "om", "ett", "var", "men", "vi"]),
    (.danish, ["og", "det", "at", "en", "til", "er", "som", "på", "de", "med", "han", "af", "for", "ikke", "der", "var", "jeg", "et", "har", "vi"]),
    (.norwegian, ["og", "det", "er", "ikke", "en", "til", "som", "på", "jeg", "har", "med", "av", "for", "var", "de", "et", "vi", "seg", "men", "kan"]),
    (.finnish, ["ja", "on", "ei", "se", "että", "hän", "oli", "ole", "kuin", "mutta", "tämä", "joka", "myös", "niin", "ovat", "jos", "mitä", "sen", "kun", "vain"]),
    (.polish, ["i", "w", "nie", "na", "się", "jest", "że", "to", "z", "do", "jak", "co", "ale", "tak", "są", "dla", "po", "od", "przez", "być"]),
    (.czech, ["a", "je", "se", "na", "v", "to", "že", "s", "z", "do", "jsou", "ale", "jako", "pro", "tak", "by", "byl", "který", "také", "není"]),
    (.turkish, ["ve", "bir", "bu", "da", "de", "için", "ile", "çok", "ne", "değil", "olarak", "daha", "gibi", "var", "ama", "en", "kadar", "sonra", "olan", "her"]),
    (.indonesian, ["yang", "dan", "di", "ini", "itu", "dengan", "untuk", "tidak", "dari", "dalam", "akan", "ada", "pada", "juga", "saya", "ke", "karena", "bisa", "atau", "mereka"]),
    (.vietnamese, ["và", "của", "là", "có", "không", "được", "các", "một", "những", "cho", "người", "này", "với", "trong", "đã", "để", "khi", "đến", "như", "từ"]),
    (.romanian, ["și", "în", "este", "nu", "că", "cu", "pe", "o", "un", "la", "din", "pentru", "sunt", "mai", "care", "dar", "fost", "ca", "lui", "acest"]),
    (.hungarian, ["a", "az", "és", "hogy", "nem", "is", "egy", "van", "meg", "de", "csak", "már", "volt", "mint", "ez", "még", "kell", "azt", "vagy", "pedig"]),
  ]

  static let cyrillicWords: [(NLLanguage, Set<String>)] = [
    (.russian, ["и", "в", "не", "на", "что", "я", "с", "он", "как", "это", "по", "но", "из", "его", "все", "она", "так", "был", "для", "мы"]),
    (.ukrainian, ["і", "в", "не", "на", "що", "я", "з", "він", "як", "це", "та", "але", "до", "його", "вона", "так", "був", "для", "ми", "є"]),
    (.bulgarian, ["и", "в", "не", "на", "че", "аз", "с", "той", "как", "това", "по", "но", "от", "за", "се", "да", "са", "тя", "ще", "е"]),
    (.kazakh, ["және", "бұл", "мен", "үшін", "бар", "болып", "бір", "деп", "оның", "қазақ", "да", "де", "сол", "еді", "жоқ", "ол", "біз", "сіз", "қалай", "емес"]),
  ]

  static let arabicWords: [(NLLanguage, Set<String>)] = [
    (.arabic, ["في", "من", "على", "إلى", "أن", "هذا", "التي", "الذي", "عن", "مع", "هذه", "كان", "لا", "ما", "هو", "قد", "كل", "بين", "ذلك", "أو"]),
    (.persian, ["و", "در", "به", "از", "که", "این", "را", "با", "است", "آن", "برای", "می", "یک", "هم", "تا", "شد", "بود", "کرد", "ما", "نیز"]),
    (.urdu, ["کے", "میں", "کی", "ہے", "اور", "کو", "سے", "نے", "کا", "یہ", "پر", "ہیں", "کہ", "تھا", "بھی", "ایک", "وہ", "لیے", "کر", "گیا"]),
  ]
}
