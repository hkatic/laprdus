// DictionaryStore.swift - User dictionary persistence.
// The JSON file format is identical across all Laprdus platforms, so
// dictionary files are interchangeable between them. Every dictionary has a
// file for every language and may have one for each language next to it
// (user.json and user_sl.json, accents_hr.json; since 2026-12-01).

import Foundation

struct DictionaryEntry: Identifiable, Hashable {
    var id = UUID()
    /// The text to match; for the accent lexicon, the entry itself.
    var grapheme = ""
    var phoneme = ""
    var caseSensitive = false
    var wholeWord = true
    var comment = ""
    /// Accent lexicon only: the entry (kept in `grapheme`, with `phoneme`
    /// empty) is a "verb" (`ur'e:d=i<p`, `dijel:i`) rather than a "word"
    /// (`kontr'o:l*`, `sign'a:l|a|u|om`).
    var isVerb = false
    /// Accent lexicon only: "hr", "sr", "bs", "sl", "pl" or "es" limits the entry to one
    /// language; "" is every language.
    var language = ""
}

enum DictionaryType: String, CaseIterable, Identifiable {
    case main
    case spelling
    case emoji
    /// The accent lexicon of the formant voices: word stress, length and
    /// tone in the notation of the engine's built-in lexicon. Its entries
    /// are words or verbs, not replacements, and the engine parses the
    /// file itself.
    case accents

    var id: String { rawValue }

    /// File names are shared across all Laprdus platforms: the file for
    /// every language.
    var fileName: String {
        switch self {
        case .main: return "user.json"
        case .spelling: return "spelling.json"
        case .emoji: return "emoji.json"
        case .accents: return DictionaryStore.accentLexiconFileName
        }
    }

    /// The file of one language, named after the file for every language
    /// with the language's short code ("user_sl.json", "spelling_hr.json",
    /// "accents_bs.json"), as the engine names it; nil is the file for every
    /// language.
    func fileName(for language: Language?) -> String {
        let name: String = fileName
        guard let language else { return name }
        // English's three accents share one set of files ("user_en.json")
        let code = language.dictionaryCode
        guard let dot = name.lastIndex(of: ".") else { return "\(name)_\(code)" }
        return "\(name[..<dot])_\(code)\(name[dot...])"
    }

    /// The keys of an entry's two texts, what is matched and what is said for
    /// it, in the order the engine tries them: `Kind::entry_keys()` in
    /// src/common/dictionary/mod.rs, change the two together. The manual shows
    /// the spelling dictionary with `character` and `pronunciation`, the
    /// editors of every platform save `grapheme` and `phoneme`.
    var entryKeys: (matched: [String], replacement: [String]) {
        switch self {
        case .main: return (["grapheme"], ["phoneme"])
        case .spelling: return (["character", "grapheme"], ["pronunciation", "phoneme"])
        case .emoji: return (["emoji", "grapheme"], ["text", "phoneme"])
        case .accents: return ([], [])
        }
    }
}

/// A dictionary file that is there and cannot be read. It is not written
/// either, or what the user has in it would be lost.
struct UnreadableDictionaryError: LocalizedError {
    let fileName: String

    var errorDescription: String? {
        String(localized:
            "The dictionary file \(fileName) cannot be read. It cannot be edited here and stays as it is.")
    }
}

final class DictionaryStore: @unchecked Sendable {
    /// The accent lexicon of the formant voices (word stress, length and
    /// tone in the notation of the built-in lexicon). The engine parses it
    /// itself; it sits next to the dictionaries under the same name on every
    /// platform.
    static let accentLexiconFileName = "accents.json"

    private let directory: URL
    private let queue = DispatchQueue(label: "com.hrvojekatic.laprdus.dictionaries")

    init(directory: URL = AppGroup.dictionariesDirectory) {
        self.directory = directory
    }

    /// The languages a dictionary has a file for: every language (nil),
    /// then each of the engine's languages (English once: its three accents
    /// share their files).
    static var languages: [Language?] {
        var result: [Language?] = [nil]
        for language in Language.dictionaries {
            result.append(language)
        }
        return result
    }

    /// The file of a dictionary for one language, or for every language
    /// (nil).
    func fileURL(for type: DictionaryType, language: Language? = nil) -> URL {
        directory.appendingPathComponent(type.fileName(for: language))
    }

    var accentLexiconURL: URL {
        fileURL(for: .accents)
    }

    /// A missing file yields an empty list. An accent lexicon entry with
    /// neither a word nor a verb is dropped; in the file of one language an
    /// entry without a language is of that language, as the engine reads it.
    /// Throws for a file that cannot be read.
    func load(_ type: DictionaryType, language fileLanguage: Language? = nil) throws -> [DictionaryEntry] {
        try queue.sync {
            let entries = try Self.entries(in: fileURL(for: type, language: fileLanguage))
            if type == .accents {
                // A hand-written entry with both a word and a verb, which the
                // engine rejects, is listed as a word and a verb, so that
                // saving keeps both halves (as two entries the engine accepts)
                return entries.flatMap { raw -> [DictionaryEntry] in
                    let comment = raw["comment"] as? String ?? ""
                    var language = raw["language"] as? String ?? ""
                    if language.isEmpty, let fileLanguage {
                        language = fileLanguage.dictionaryCode
                    }
                    var result: [DictionaryEntry] = []
                    if let word = raw["word"] as? String, !word.isEmpty {
                        result.append(DictionaryEntry(grapheme: word, comment: comment, language: language))
                    }
                    if let verb = raw["verb"] as? String, !verb.isEmpty {
                        result.append(DictionaryEntry(grapheme: verb, comment: comment, isVerb: true, language: language))
                    }
                    return result
                }
            }
            let keys = type.entryKeys
            return entries.compactMap { raw in
                guard let grapheme = Self.text(of: raw, keys.matched) else { return nil }
                return DictionaryEntry(
                    grapheme: grapheme,
                    phoneme: Self.text(of: raw, keys.replacement) ?? "",
                    caseSensitive: raw["caseSensitive"] as? Bool ?? false,
                    wholeWord: raw["wholeWord"] as? Bool ?? true,
                    comment: raw["comment"] as? String ?? ""
                )
            }
        }
    }

    /// The entry objects of a dictionary file; none where there is no file yet.
    ///
    /// On the Mac the files can be edited by hand, and copied from Windows or
    /// Linux. The engine forgives comments and a comma behind the last entry,
    /// which JSON5 has and JSON does not, and it passes over an element that is
    /// no object. Until 2026-12-29 (ISSUES.md I-294) the editor listed nothing
    /// of such a file, and the next save left the one new entry in it.
    private static func entries(in url: URL) throws -> [[String: Any]] {
        guard FileManager.default.fileExists(atPath: url.path) else { return [] }
        let unreadable = UnreadableDictionaryError(fileName: url.lastPathComponent)
        guard let data = try? Data(contentsOf: url) else { throw unreadable }
        // An empty file, or one of blanks and line breaks, has nothing to lose
        guard data.contains(where: { !" \t\r\n".utf8.contains($0) }) else { return [] }
        guard let root = (try? JSONSerialization.jsonObject(with: data))
            ?? (try? JSONSerialization.jsonObject(with: data, options: .json5Allowed))
        else { throw unreadable }
        let entries = (root as? [String: Any])?["entries"] as? [Any] ?? []
        return entries.compactMap { $0 as? [String: Any] }
    }

    /// The first of `keys` that holds a text in an entry.
    private static func text(of entry: [String: Any], _ keys: [String]) -> String? {
        for key in keys {
            if let text = entry[key] as? String, !text.isEmpty { return text }
        }
        return nil
    }

    /// Writes the file of a dictionary for one language, or for every
    /// language (nil). Throws, and writes nothing, where there is a file that
    /// cannot be read.
    func save(_ entries: [DictionaryEntry], type: DictionaryType, language: Language? = nil) throws {
        try queue.sync {
            _ = try Self.entries(in: fileURL(for: type, language: language))
            var serialized: [[String: Any]] = []
            for entry in entries {
                if type == .accents {
                    serialized.append(Self.accentObject(entry))
                    continue
                }
                var raw: [String: Any] = [
                    "grapheme": entry.grapheme,
                    "phoneme": entry.phoneme,
                    "caseSensitive": entry.caseSensitive,
                    "wholeWord": entry.wholeWord,
                ]
                if !entry.comment.isEmpty {
                    raw["comment"] = entry.comment
                }
                serialized.append(raw)
            }
            let root: [String: Any] = ["version": "1.0", "entries": serialized]
            let data = try JSONSerialization.data(withJSONObject: root, options: [.prettyPrinted, .sortedKeys])
            try data.write(to: fileURL(for: type, language: language), options: .atomic)
        }
    }

    /// One accent lexicon entry as the engine reads it.
    static func accentObject(_ entry: DictionaryEntry) -> [String: Any] {
        var raw: [String: Any] = [entry.isVerb ? "verb" : "word": entry.grapheme]
        if !entry.language.isEmpty {
            raw["language"] = entry.language
        }
        if !entry.comment.isEmpty {
            raw["comment"] = entry.comment
        }
        return raw
    }

    /// A one-entry accent lexicon, for the engine's check before an entry
    /// is saved (`LaprdusEngine.checkAccentLexicon`).
    static func accentLexicon(of entry: DictionaryEntry) -> String {
        let root: [String: Any] = ["entries": [accentObject(entry)]]
        guard let data = try? JSONSerialization.data(withJSONObject: root),
              let json = String(data: data, encoding: .utf8) else {
            return "{\"entries\":[]}"
        }
        return json
    }

    /// Current state of the user dictionaries, used to detect edits made in
    /// the app while the engine (in particular the long-lived speech
    /// extension) already has an older copy loaded. The stamp covers the
    /// file of every type for every language and for each language, so a
    /// file that changes, appears or disappears changes it.
    func dictionaryState(userDictionariesEnabled: Bool) -> DictionaryState {
        guard userDictionariesEnabled else { return .bundledOnly }
        var urls: [DictionaryType: URL] = [:]
        var accentLexiconURL: URL?
        var stamps: [String] = []
        for type in DictionaryType.allCases {
            for language in Self.languages {
                let url = fileURL(for: type, language: language)
                guard let attributes = try? FileManager.default.attributesOfItem(atPath: url.path) else {
                    continue
                }
                let modified = (attributes[.modificationDate] as? Date)?.timeIntervalSince1970 ?? 0
                let size = (attributes[.size] as? Int) ?? 0
                stamps.append("\(url.lastPathComponent)-\(modified)-\(size)")
                guard language == nil else { continue }
                if type == .accents {
                    accentLexiconURL = url
                } else {
                    urls[type] = url
                }
            }
        }
        return DictionaryState(directory: directory, urls: urls, accentLexiconURL: accentLexiconURL,
                               stamp: stamps.isEmpty ? "absent" : stamps.joined(separator: ","))
    }
}

/// The user dictionaries as the engine should see them, plus a stamp that
/// changes whenever one of the files does. Comparing stamps is what lets the
/// engine reload dictionaries only when they actually changed.
struct DictionaryState: Equatable, Sendable {
    /// The directory the engine reads the user's dictionaries from: every
    /// type, for every language and for each language
    /// (`laprdus_load_user_dictionaries`). Nil when the user switched them
    /// off.
    let directory: URL?
    /// The user dictionary files for every language that exist on disk
    /// (never `.accents`, which is `accentLexiconURL`); the files of single
    /// languages are only in the stamp.
    let urls: [DictionaryType: URL]
    /// The user's accent lexicon for every language, if the file exists.
    let accentLexiconURL: URL?
    let stamp: String

    init(directory: URL? = nil, urls: [DictionaryType: URL] = [:], accentLexiconURL: URL? = nil, stamp: String) {
        self.directory = directory
        self.urls = urls
        self.accentLexiconURL = accentLexiconURL
        self.stamp = stamp
    }

    var userDictionaryURL: URL? { urls[.main] }

    /// Bundled dictionaries only, with no user dictionary layered on top.
    static let bundledOnly = DictionaryState(urls: [:], stamp: "disabled")
}
