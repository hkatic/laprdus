// LaprdusEngine.swift - Swift wrapper around the LaprdusTTS C API.
// All engine calls are funneled through a serial queue; the C engine itself
// is not thread-safe.

import Foundation

enum LaprdusEngineError: LocalizedError {
    case createFailed
    case resourcesMissing
    case api(String)

    var errorDescription: String? {
        switch self {
        case .createFailed: return "Failed to create the TTS engine"
        case .resourcesMissing: return "Voice data is missing from the app bundle"
        case .api(let message): return message
        }
    }
}

final class LaprdusEngine: @unchecked Sendable {

    /// Checks accent lexicon JSON (a whole file or one entry wrapped as
    /// `{"entries":[...]}`) with the engine's own parser, without loading it
    /// anywhere; the dictionary editor calls this before saving. Returns nil
    /// when every entry is accepted, otherwise the reason the first rejected
    /// entry was refused (English, from the engine).
    static func checkAccentLexicon(_ json: String) -> String? {
        var message = [CChar](repeating: 0, count: 512)
        let rejected = laprdus_check_accent_lexicon(json, 0, &message, message.count)
        guard rejected != 0 else { return nil }
        let reason = String(cString: message)
        return reason.isEmpty ? "rejected" : reason
    }

    struct AudioChunk: Sendable {
        let samples: [Int16]
        let sampleRate: Double
        let channels: Int
        /// Spelled text: the silence the engine puts after the last spelled
        /// character (the spelling pause plus the spelling speed's share of
        /// the character's duration), in seconds. It is part of `samples`
        /// when the chunk was synthesized with `finalPause`; otherwise the
        /// caller owes it to whatever it plays next. Zero for ordinary text.
        let finalPause: Double
    }

    private let handle: LaprdusHandle
    private let queue = DispatchQueue(label: "com.hrvojekatic.laprdus.engine")
    private var currentVoiceID: String?
    private var appliedDictionaryStamp: String?
    /// Language code given to setLanguage, if any. The C API keeps the
    /// chosen language itself across later voice changes; this only avoids
    /// asking it again for the same language.
    private var chosenLanguageCode: String?

    init() throws {
        guard let created = laprdus_create() else {
            throw LaprdusEngineError.createFailed
        }
        handle = created
    }

    deinit {
        laprdus_destroy(handle)
    }

    static var version: String {
        laprdus_get_version().map { String(cString: $0) } ?? "unknown"
    }

    /// The languages every voice speaks: Croatian, Serbian, Bosnian, Slovenian, Polish.
    static var languages: [Language] { Language.all }

    /// Voice of a new installation: Zvonko, for every language.
    static var defaultVoiceID: String { VoiceCatalog.defaultVoiceID }

    private var lastErrorMessage: String {
        laprdus_get_error_message(handle).map { String(cString: $0) } ?? "Unknown engine error"
    }

    var isInitialized: Bool {
        queue.sync { laprdus_is_initialized(handle) != 0 }
    }

    /// Id of the loaded voice, as the engine names it (an old id given to
    /// loadVoice comes back as the renamed voice's id).
    var currentVoice: String? {
        queue.sync { currentVoiceID }
    }

    /// Language spoken at the moment ("hr-HR", "sr-RS", "bs-BA", "sl-SI" or "pl-PL"): the one
    /// chosen with setLanguage, else the voice's native language.
    var currentLanguage: String {
        queue.sync { laprdus_get_language(handle).map { String(cString: $0) } ?? "hr-HR" }
    }

    /// Language code last given to setLanguage, nil when every voice still
    /// speaks its native language.
    var chosenLanguage: String? {
        queue.sync { chosenLanguageCode }
    }

    /// Chooses the language every voice speaks from now on, across voice
    /// changes: the engine keeps it itself after loadVoice. Any tag the
    /// engine understands is accepted ("hr", "sr-RS", "bs_BA", "sl", "pl").
    func setLanguage(_ code: String) throws {
        try queue.sync {
            guard code != chosenLanguageCode else { return }
            guard laprdus_set_language(handle, code) == LAPRDUS_OK else {
                throw LaprdusEngineError.api(lastErrorMessage)
            }
            chosenLanguageCode = code
        }
    }

    /// Loads a voice from the bundle's resources and (re)loads the bundled
    /// dictionaries, then layers the user dictionary on top.
    func loadVoice(_ voiceID: String, dictionaries state: DictionaryState) throws {
        try queue.sync {
            try performLoadVoice(voiceID, dictionaries: state)
        }
    }

    /// Reloads dictionaries when the user dictionary has changed since the last
    /// load. Editing an entry in the app must take effect in the already
    /// running speech extension, and appending alone cannot remove or amend an
    /// entry, so a changed stamp reloads the voice to reset dictionary state
    /// before re-applying the file.
    func syncDictionaries(_ state: DictionaryState) {
        queue.sync {
            guard state.stamp != appliedDictionaryStamp, let voiceID = currentVoiceID else { return }
            try? performLoadVoice(voiceID, dictionaries: state)
        }
    }

    /// Must be called on `queue`.
    private func performLoadVoice(_ voiceID: String, dictionaries state: DictionaryState) throws {
        let bundle = Bundle(for: LaprdusEngine.self)
        guard let resourcePath = bundle.resourceURL?.path else {
            throw LaprdusEngineError.resourcesMissing
        }
        guard laprdus_set_voice(handle, voiceID, resourcePath) == LAPRDUS_OK else {
            throw LaprdusEngineError.api(lastErrorMessage)
        }
        // The engine accepts the ids of renamed voices and reports the
        // current one; the chosen language, if any, is kept by it.
        currentVoiceID = laprdus_get_current_voice(handle).map { String(cString: $0) } ?? voiceID
        // set_voice may reinitialize the engine and drop dictionary state,
        // so the bundled dictionaries are reloaded after every switch.
        if let path = bundle.path(forResource: "internal", ofType: "json") {
            _ = laprdus_load_dictionary(handle, path)
        }
        if let path = bundle.path(forResource: "spelling", ofType: "json") {
            _ = laprdus_load_spelling_dictionary(handle, path)
        }
        if let path = bundle.path(forResource: "emoji", ofType: "json") {
            _ = laprdus_load_emoji_dictionary(handle, path)
        }
        if let url = state.urls[.main] {
            _ = laprdus_append_dictionary(handle, url.path)
        }
        if let url = state.urls[.spelling] {
            _ = laprdus_append_spelling_dictionary(handle, url.path)
        }
        if let url = state.urls[.emoji] {
            _ = laprdus_append_emoji_dictionary(handle, url.path)
        }
        // The accent lexicon of the formant voices replaces the previous one;
        // without the file (or with user dictionaries off) it is removed.
        if let url = state.accentLexiconURL {
            _ = laprdus_load_accent_lexicon(handle, url.path)
        } else {
            laprdus_clear_accent_lexicon(handle)
        }
        appliedDictionaryStamp = state.stamp
    }

    /// Applies persisted settings. The user pitch slider maps to
    /// laprdus_set_user_pitch — the voice-character pitch
    /// channel is managed by laprdus_set_voice via the registry's base_pitch.
    func apply(_ settings: SettingsSnapshot) {
        queue.sync {
            _ = laprdus_set_speed(handle, settings.speed)
            _ = laprdus_set_user_pitch(handle, settings.pitch)
            _ = laprdus_set_volume(handle, settings.volume)
            _ = laprdus_set_volume_boost(handle, settings.volumeBoost ? 1 : 0)
            _ = laprdus_set_emoji_enabled(handle, settings.emojiEnabled ? 1 : 0)
            _ = laprdus_set_inflection_level(handle, settings.inflectionLevel)
            _ = laprdus_set_acceleration(handle, settings.acceleration)
            _ = laprdus_set_head_size(handle, Int32(max(0, min(settings.headSize, 100))))
            _ = laprdus_set_breathiness(handle, Int32(max(0, min(settings.breathiness, 100))))
            _ = laprdus_set_roughness(handle, Int32(max(0, min(settings.roughness, 100))))
            _ = laprdus_set_brightness(handle, Int32(max(0, min(settings.brightness, 100))))
            _ = laprdus_set_sentence_pause(handle, UInt32(max(0, min(settings.sentencePause, 2000))))
            _ = laprdus_set_comma_pause(handle, UInt32(max(0, min(settings.commaPause, 2000))))
            _ = laprdus_set_newline_pause(handle, UInt32(max(0, min(settings.newlinePause, 2000))))
            _ = laprdus_set_number_mode(handle, settings.numberMode == 1 ? LAPRDUS_NUMBER_MODE_DIGIT : LAPRDUS_NUMBER_MODE_WHOLE)
            _ = laprdus_set_spelling_speed(handle, Int32(max(0, min(settings.spellingSpeed, 100))))
            _ = laprdus_set_spelling_mode(handle, settings.spellingMode == SettingsSnapshot.spellingModeSounds
                                          ? LAPRDUS_SPELLING_LETTER_SOUNDS : LAPRDUS_SPELLING_LETTER_NAMES)
        }
    }

    /// Per-request overrides used by the speech extension after resolving the
    /// host's requested rate/pitch against the "force" settings.
    func setTransientParameters(speed: Float, userPitch: Float, volume: Float) {
        queue.sync {
            _ = laprdus_set_speed(handle, speed)
            _ = laprdus_set_user_pitch(handle, userPitch)
            _ = laprdus_set_volume(handle, volume)
        }
    }

    /// Synthesizes text, or spells it character by character when `spelled`.
    /// A spelled chunk ends with the silence that keeps spelled characters
    /// apart unless `finalPause` is false; `AudioChunk.finalPause` reports
    /// its length either way, so a caller that places the next sound itself
    /// can add it only where nothing else separates the two.
    func synthesize(_ text: String, spelled: Bool = false, finalPause: Bool = true) throws -> AudioChunk {
        try queue.sync {
            var samples: UnsafeMutablePointer<Int16>? = nil
            var format = LaprdusAudioFormat()
            var finalPauseMs: UInt32 = 0
            let count = spelled
                ? laprdus_synthesize_spelled_ex(handle, text, finalPause ? 1 : 0, &finalPauseMs, &samples, &format)
                : laprdus_synthesize(handle, text, &samples, &format)
            guard count >= 0, let buffer = samples else {
                throw LaprdusEngineError.api(lastErrorMessage)
            }
            defer { laprdus_free_buffer(buffer) }
            let array = Array(UnsafeBufferPointer(start: buffer, count: Int(count)))
            return AudioChunk(
                samples: array,
                sampleRate: Double(format.sample_rate),
                channels: Int(max(format.channels, 1)),
                finalPause: Double(finalPauseMs) / 1000
            )
        }
    }

    /// Deliberately bypasses the serial queue, so it never waits for a
    /// synthesis that is running on it. The engine does not interrupt that
    /// synthesis yet; callers must discard its result themselves.
    func cancel() {
        laprdus_cancel(handle)
    }
}
