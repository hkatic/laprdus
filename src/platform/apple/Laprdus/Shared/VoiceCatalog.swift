// VoiceCatalog.swift - Voice and language lists sourced from the native engine.
//
// The language (Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish) is
// chosen separately from the voice, and a voice's languageCode is only its
// native language, spoken when nothing else was asked for. A voice speaks the
// languages it has a name in (2026-12-01): Zvonko, Stojan and Mirsad every
// language under a name of each (Stojan is Krešimir in Croatian, Zvonko
// Boštjan in Slovenian, Janusz in Polish and Mateo in Spanish), the singing
// voices every language but Spanish, Josip, Detence, Baba and Đedo Croatian,
// Serbian and Bosnian (Vlado was removed on 2026-12-01).

import Foundation

struct Voice: Identifiable, Hashable {
    let id: String
    /// Name in the native language, from the registry: "Josip", "Đedo",
    /// "Dalmacija Klapa", "Stojan". name(in:) gives it in another.
    let displayName: String
    /// The names in the languages the voice speaks, by short code ("hr" to
    /// "Krešimir"; laprdus_get_voice_name). Empty: every language, under
    /// displayName.
    var names: [String: String] = [:]
    /// Native language ("hr-HR", "sr-RS", "bs-BA", "sl-SI" or "pl-PL").
    let languageCode: String
    let gender: String
    let age: String
    let basePitch: Float
    let isPhysical: Bool
    /// Id of the voice this one is derived from; nil for josip, zvonko,
    /// stojan and mirsad.
    let baseVoiceID: String?
    /// Phoneme data file of a recorded voice; nil for the formant voices,
    /// which need none.
    let dataFilename: String?

    /// Identifier of the system voice for this voice in one language:
    /// "com.hrvojekatic.laprdus.zvonko.sr".
    func providerIdentifier(forLanguage language: Language) -> String {
        "\(VoiceCatalog.providerIdentifierPrefix)\(id).\(language.shortCode)"
    }

    /// Identifier used before 2.0, when a voice was one system voice in its
    /// native language: "com.hrvojekatic.laprdus.zvonko". Still accepted in
    /// requests from a host that kept the old identifier.
    var legacyProviderIdentifier: String { "\(VoiceCatalog.providerIdentifierPrefix)\(id)" }

    /// Synthesized by rule (Zvonko, Stojan, Mirsad and the singing presets):
    /// accepts the wider rate and pitch ranges.
    var isFormant: Bool { dataFilename == nil }

    /// Sings the text to a folk song instead of speaking it: a formant voice
    /// derived from another one.
    var isSinging: Bool { isFormant && baseVoiceID != nil }

    /// Words per minute at speed 1.0 and acceleration 1.0.
    var nominalWordsPerMinute: Float { laprdus_get_nominal_wpm(id) }

    /// Name shown in pickers: the registry's display name, the same on every
    /// platform.
    var localizedName: String { displayName }

    /// Whether the voice speaks a language.
    func speaks(_ language: Language) -> Bool {
        names.isEmpty || names[language.shortCode] != nil
    }

    /// The voice's name in a language: "Krešimir" for stojan in Croatian.
    func name(in language: Language) -> String {
        names[language.shortCode] ?? displayName
    }

    /// Secondary line: "Male, Adult, Formant voice" (localized). The language
    /// is not part of it: the list shows the voices of the language chosen
    /// in the Language setting.
    var localizedDetails: String {
        let localizedGender = gender == "Female"
            ? String(localized: "Female")
            : String(localized: "Male")
        let localizedAge: String
        switch age {
        case "Child": localizedAge = String(localized: "Child")
        case "Senior": localizedAge = String(localized: "Senior")
        default: localizedAge = String(localized: "Adult")
        }
        let kind: String
        if isSinging {
            kind = String(localized: "Singing voice")
        } else if isFormant {
            kind = String(localized: "Formant voice")
        } else {
            kind = String(localized: "Recorded voice")
        }
        return "\(localizedGender), \(localizedAge), \(kind)"
    }
}

/// One of the languages of the engine.
struct Language: Identifiable, Hashable {
    /// BCP-47 code: "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL", "es-419". Stored in the settings.
    let code: String
    /// "hr", "sr", "bs", "sl", "pl", "es": the suffix of a system voice identifier.
    let shortCode: String
    /// "Croatian", "Serbian", "Bosnian", "Slovenian", "Polish", "Spanish".
    let englishName: String

    var id: String { code }

    /// Demo text follows the speech language, independently of the UI locale.
    var sampleText: String {
        switch shortCode {
        case "pl":
            return "Dzień dobry. Jestem Laprdus, urodziłem się w 2026 roku i miło mi, że możemy się poznać! 😁\nJak się masz? ❤\n"
        case "en_us", "en_gb", "en_au":
            return "Hello. I am Laprdus, I was born in 2026, and I am glad we can meet! 😁\nHow are you? ❤\n"
        case "sl":
            return "Dober dan. Sem Laprdus, rojen sem bil leta 2026 in veseli me, da se lahko spoznava! 😁\nKako si? ❤\n"
        case "es":
            return "¡Buenos días! Soy Laprdus, nací en 2026 y me alegra que podamos conocernos. 😁\n¿Cómo estás? ❤\n"
        case "sr":
            return "Dobar dan. Ja sam Laprdus, rođen sam 2026. godine, i drago mi je da možemo da se upoznamo! 😁\nKako si ti? ❤\n"
        default:
            return "Dobar dan. Ja sam Laprdus, rođen sam 2026. godine, i drago mi je da se možemo upoznati! 😁\nKako si ti? ❤\n"
        }
    }

    /// Name in the app's language, from the string catalog.
    var localizedName: String {
        switch shortCode {
        case "sr": return String(localized: "Serbian")
        case "bs": return String(localized: "Bosnian")
        case "sl": return String(localized: "Slovenian")
        case "pl": return String(localized: "Polish")
        case "es": return String(localized: "Spanish")
        // English is three languages, its accents; "en" is English as the
        // language of a dictionary file, which the three share
        case "en_us": return String(localized: "English (United States)")
        case "en_gb": return String(localized: "English (United Kingdom)")
        case "en_au": return String(localized: "English (Australia)")
        case "en": return String(localized: "English")
        default: return String(localized: "Croatian")
        }
    }

    /// Whether the engine can spell this language by the sounds of its
    /// letters: only a language spelled phonemically (Croatian, Serbian,
    /// Bosnian, Slovenian). Polish, Spanish and English are spelled by the letter names whatever
    /// the switch says (the maintainer's rule of 2026-12-02), so the settings
    /// do not show the switch while one of them is the language spoken. An unknown
    /// language shows it, as before.
    var spellsBySound: Bool {
        laprdus_language_spells_by_sound(shortCode) != 0
    }

    /// The code in the names of the language's dictionary files
    /// ("user_sl.json"): its short code, but for the three English accents,
    /// which share one set of files, "en" (laprdus_get_dictionary_code).
    var dictionaryCode: String {
        laprdus_get_dictionary_code(shortCode).map { String(cString: $0) } ?? shortCode
    }

    /// Whether the language is one accent of a language with several: an
    /// English. Its dictionary files are not its own alone.
    var isAccent: Bool { dictionaryCode != shortCode }

    /// The languages that have dictionary files of their own, in the
    /// engine's order: every language, with English once ("en", named
    /// "English"), since its three accents share their files.
    static let dictionaries: [Language] = {
        var languages: [Language] = []
        for language in all {
            let code = language.dictionaryCode
            guard !languages.contains(where: { $0.shortCode == code }) else { continue }
            if code == language.shortCode {
                languages.append(language)
            } else {
                // "English (United States)" without its region
                let name = language.englishName.components(separatedBy: " (").first ?? language.englishName
                languages.append(Language(code: code, shortCode: code, englishName: name))
            }
        }
        return languages
    }()

    /// The language of a dictionary file by the code in the file's name
    /// ("sl", "en"); an accent's code ("en_gb") gives the language whose
    /// files it shares. Nil for anything else.
    static func dictionary(matching code: String) -> Language? {
        if let own = dictionaries.first(where: { $0.shortCode == code }) { return own }
        guard let accent = all.first(where: { $0.shortCode == code }) else { return nil }
        return dictionaries.first { $0.shortCode == accent.dictionaryCode }
    }

    /// The languages in the engine's order: Croatian, Serbian, Bosnian,
    /// Slovenian, Polish, Spanish, and English in its three accents.
    static let all: [Language] = {
        var languages: [Language] = []
        for index in 0..<laprdus_get_language_count() {
            var info = LaprdusLanguageInfo()
            guard laprdus_get_language_info(index, &info) == LAPRDUS_OK else { continue }
            languages.append(Language(
                code: info.code.map { String(cString: $0) } ?? "hr-HR",
                shortCode: info.short_code.map { String(cString: $0) } ?? "hr",
                englishName: info.english_name.map { String(cString: $0) } ?? "Croatian"
            ))
        }
        return languages
    }()

    /// Croatian: the language of a new installation when the device prefers
    /// none of them.
    static var croatian: Language {
        all.first ?? Language(code: "hr-HR", shortCode: "hr", englishName: "Croatian")
    }

    /// The language a tag names: its code, its short code, or any tag that
    /// starts with the short code ("hr_HR", "sr-Latn-RS", "bs-Latn"), in
    /// any case. Nil for anything else. An English is named with its accent
    /// ("en-GB", "en_gb"): English alone is no language here, and
    /// [spoken(for:chosenEnglish:region:)] says which it is for the user.
    static func language(matching tag: String) -> Language? {
        let lowered = tag.lowercased().replacingOccurrences(of: "_", with: "-")
        if let exact = all.first(where: { $0.code.lowercased() == lowered }) { return exact }
        return all.first { language in
            let short = language.shortCode.lowercased()
            return lowered == short || lowered.hasPrefix(short + "-")
        }
    }

    /// The language a tag of the system means for the user, by the engine's
    /// rule (laprdus_resolve_language): English with a region is that
    /// region's accent, or the reference accent nearest to it ("en-NZ" is
    /// Australian); English alone is `chosenEnglish`, the English the user
    /// chose, when it is one; else the accent of `region`, the region of the
    /// device, when that is the United States, the United Kingdom or
    /// Australia; else American. Every other tag is the language it names.
    /// Nil for a language Laprdus does not speak.
    static func spoken(for tag: String, chosenEnglish: String? = nil, region: String? = nil) -> Language? {
        guard let code = laprdus_resolve_language(tag, chosenEnglish, region) else { return nil }
        let resolved = String(cString: code)
        return all.first { $0.code == resolved }
    }

    /// The region of the device ("AU"), which chooses the accent of English
    /// written without one.
    static var deviceRegion: String? {
        Locale.current.region?.identifier
    }

    /// Language of a new installation: the first of the user's preferred
    /// languages that Laprdus speaks, Croatian otherwise.
    static var defaultCode: String {
        defaultCode(preferred: Locale.preferredLanguages, region: deviceRegion)
    }

    /// The first of `preferred` that Laprdus speaks, Croatian otherwise; an
    /// English among them is the accent of its region, of the device's
    /// region, or American.
    static func defaultCode(preferred: [String], region: String?) -> String {
        for tag in preferred {
            if let language = spoken(for: tag, region: region) { return language.code }
        }
        return croatian.code
    }
}

/// One system voice: a voice in one language.
struct ProviderVoice: Hashable {
    let voice: Voice
    let language: Language

    var identifier: String { voice.providerIdentifier(forLanguage: language) }
}

enum VoiceCatalog {
    static let providerIdentifierPrefix = "com.hrvojekatic.laprdus."

    /// All voices exposed by the native registry, in registry order.
    static let all: [Voice] = {
        var voices: [Voice] = []
        for index in 0..<laprdus_get_voice_count() {
            var info = LaprdusVoiceInfo()
            guard laprdus_get_voice_info(index, &info) == LAPRDUS_OK else { continue }
            let id = info.id.map { String(cString: $0) } ?? ""
            var names: [String: String] = [:]
            for language in Language.all {
                if let name = laprdus_get_voice_name(id, language.shortCode) {
                    names[language.shortCode] = String(cString: name)
                }
            }
            voices.append(Voice(
                id: id,
                displayName: info.display_name.map { String(cString: $0) } ?? "",
                names: names,
                languageCode: info.language_code.map { String(cString: $0) } ?? "hr-HR",
                gender: info.gender.map { String(cString: $0) } ?? "Male",
                age: info.age.map { String(cString: $0) } ?? "Adult",
                basePitch: info.base_pitch,
                isPhysical: info.base_voice_id == nil,
                baseVoiceID: info.base_voice_id.map { String(cString: $0) },
                dataFilename: info.data_filename.map { String(cString: $0) }
            ))
        }
        return voices
    }()

    /// The voice with this id, or with an id it was known by before 2.0.
    static func voice(withID id: String) -> Voice? {
        let canonical = canonicalVoiceID(id)
        return all.first { $0.id == canonical }
    }

    /// The voices of a language, in registry order.
    static func voices(for language: Language) -> [Voice] {
        all.filter { $0.speaks(language) }
    }

    /// The voices a voice picker shows for a language: those that speak it,
    /// in registry order, and the saved voice (an old id too) also where it
    /// does not, so that the picker shows the choice. An earlier version may
    /// have saved Josip with Slovenian, which Zvonko speaks for him.
    static func pickerVoices(for language: Language, saved: String) -> [Voice] {
        let savedID = canonicalVoiceID(saved)
        return all.filter { $0.speaks(language) || $0.id == savedID }
    }

    /// Ids renamed in 2.0. Saved settings and old system voice identifiers
    /// still carry the old ones.
    static let renamedVoiceIDs: [String: String] = [
        // Vlado was removed on 2026-12-01: a saved Vlado is Josip
        "vlado": "josip",
        "djed": "djedo",
        "dijete": "detence",
        "baka": "baba",
        "klapa": "dalmacija_klapa",
        "pjevac": "lika_velebit",
        "pevac": "solunac",
        "solist": "sarajevo_bembasa",
    ]

    /// The current id of a voice: an old id is mapped to the renamed voice,
    /// any other id is returned unchanged.
    static func canonicalVoiceID(_ id: String) -> String {
        renamedVoiceIDs[id] ?? id
    }

    static func isFormantVoice(_ id: String) -> Bool { voice(withID: id)?.isFormant ?? false }
    static func isSingingVoice(_ id: String) -> Bool { voice(withID: id)?.isSinging ?? false }

    /// Speed and pitch range of the recorded voices.
    static let recordedSpeedPitchRange: ClosedRange<Float> = 0.5...2.0
    /// Speed and pitch range of the formant voices.
    static let formantSpeedPitchRange: ClosedRange<Float> = 0.25...4.0

    /// Speed and pitch range of a voice.
    static func speedPitchRange(forVoice id: String) -> ClosedRange<Float> {
        isFormantVoice(id) ? formantSpeedPitchRange : recordedSpeedPitchRange
    }

    /// The slider of a multiplier setting (rate, pitch, acceleration) as a
    /// position of 0-100 %: 50 is 1.0, 0 the bottom of the range and 100 its
    /// top, each half geometric, so that equal steps are equal ratios
    /// (0.25-4.0: x1.149 a step of 5 %). The settings stay multipliers. The
    /// engine's `laprdus::params::slider_value()` and Android's
    /// `SettingFormat.value()`: change the three together (the maintainer's
    /// request of 2026-12-02: every slider shows and says a percentage).
    static func sliderValue(position: Float, range: ClosedRange<Float>) -> Float {
        let p = position.isFinite ? min(max(position, 0), 100) : 50
        let value = p < 50
            ? powf(range.lowerBound, (50 - p) / 50)
            : powf(range.upperBound, (p - 50) / 50)
        return min(max(value, range.lowerBound), range.upperBound)
    }

    /// The slider position (0-100) of a multiplier: `sliderValue`'s inverse.
    static func sliderPosition(value: Float, range: ClosedRange<Float>) -> Float {
        guard value.isFinite else { return 50 }
        let v = min(max(value, range.lowerBound), range.upperBound)
        let p = v < 1
            ? 50 - 50 * logf(v) / logf(range.lowerBound)
            : 50 + 50 * logf(v) / logf(range.upperBound)
        return min(max(p, 0), 100)
    }

    /// The slider of the pause between words. The pause is heard at a few
    /// milliseconds, so the slider is fine at the bottom: 5 ms a step up to
    /// 200 ms, 50 ms from there to 2000 (the maintainer's request of
    /// 2026-12-22). It moves in positions, a step each: 76 VoiceOver swipes
    /// from end to end, where 5 ms all the way would be 400.
    static let wordPausePositions: ClosedRange<Float> = 0...76

    /// The pause between words, in milliseconds, at a slider position.
    /// Android's `SettingFormat.wordPause()`: change the two together.
    static func wordPause(position: Float) -> Int {
        guard position.isFinite else { return 0 }
        let p = min(max(position, wordPausePositions.lowerBound), wordPausePositions.upperBound)
        return Int((p <= 40 ? p * 5 : 200 + (p - 40) * 50).rounded())
    }

    /// The slider position of a pause between words: `wordPause`'s inverse. A
    /// pause between two steps lies between two positions, so it is shown as
    /// it is.
    static func wordPausePosition(milliseconds: Int) -> Float {
        let pause = Float(milliseconds)
        let p = pause <= 200 ? pause / 5 : 40 + (pause - 200) / 50
        return min(max(p, wordPausePositions.lowerBound), wordPausePositions.upperBound)
    }

    /// Rate or pitch of a request from the system (VoiceOver, Spoken
    /// Content): the host asks relative to its normal (1.0), and the user's
    /// own Laprdus setting is that normal, so the two multiply. A forced
    /// setting ignores the host. The result stays in the voice's range.
    static func requestValue(setting: Float, requested: Float, forced: Bool, voice id: String) -> Float {
        let value = forced ? setting : setting * requested
        guard value.isFinite else { return 1.0 }
        let range = speedPitchRange(forVoice: id)
        return min(max(value, range.lowerBound), range.upperBound)
    }

    /// Voice of a new installation: Zvonko, for every language.
    static var defaultVoiceID: String {
        laprdus_get_default_voice().map { String(cString: $0) } ?? "zvonko"
    }

    /// Default voice for a language: the same for all of them. Kept for
    /// callers that choose a voice from a language tag.
    static func defaultVoiceID(forLanguage tag: String) -> String {
        defaultVoiceID
    }

    /// Language of a new installation, as a code ("hr-HR").
    static var defaultLanguageCode: String { Language.defaultCode }

    // MARK: System voices

    /// The system voices: every voice in every language it speaks, grouped
    /// by language (the voices of Croatian, then of Serbian, Bosnian,
    /// Slovenian, Polish and Spanish, then of the three Englishes): 89, the
    /// recorded voices not in Slovenian, Polish, Spanish and English, the
    /// singing ones not in Spanish and English; in English Michael, John and
    /// Chris alone.
    static let providerVoices: [ProviderVoice] = {
        Language.all.flatMap { language in
            voices(for: language).map { ProviderVoice(voice: $0, language: language) }
        }
    }()

    /// The voice and language a system voice identifier names. A 2.0
    /// identifier carries both ("com.hrvojekatic.laprdus.zvonko.sr"); one
    /// from before 2.0 names the voice alone, which then speaks its native
    /// language; an old voice id in either is mapped to the renamed voice.
    /// A voice in a language it does not speak ("...josip.sl", which a host
    /// may have kept from before 2026-12-01) is the default voice in that
    /// language. Nil for an identifier that is not one of ours.
    static func providerVoice(forIdentifier identifier: String) -> ProviderVoice? {
        guard identifier.hasPrefix(providerIdentifierPrefix) else { return nil }
        let rest = identifier.dropFirst(providerIdentifierPrefix.count)
        if let dot = rest.lastIndex(of: "."),
           let language = Language.language(matching: String(rest[rest.index(after: dot)...])),
           let voice = voice(withID: String(rest[..<dot])) {
            if !voice.speaks(language), let standIn = self.voice(withID: defaultVoiceID) {
                return ProviderVoice(voice: standIn, language: language)
            }
            return ProviderVoice(voice: voice, language: language)
        }
        if let voice = voice(withID: String(rest)),
           let language = Language.language(matching: voice.languageCode) {
            return ProviderVoice(voice: voice, language: language)
        }
        return nil
    }
}
