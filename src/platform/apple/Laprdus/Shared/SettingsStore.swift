// SettingsStore.swift - Persisted settings, shared with the LaprdusVoices extension.
// Key names and default values are kept identical across all Laprdus platforms.

import Combine
import Foundation

enum SettingsKey {
    static let defaultVoice = "default_voice"
    static let language = "language"
    static let speed = "speed"
    static let pitch = "pitch"
    static let volume = "volume"
    static let forceSpeed = "force_speed"
    static let forcePitch = "force_pitch"
    static let forceVolume = "force_volume"
    static let volumeBoost = "volume_boost"
    static let emojiEnabled = "emoji_enabled"
    static let voiceTags = "voice_tags"
    static let inflectionLevel = "inflection_level"
    static let acceleration = "acceleration"
    static let headSize = "head_size"
    static let breathiness = "breathiness"
    static let roughness = "roughness"
    static let brightness = "brightness"
    static let bass = "bass"
    static let mid = "mid"
    static let treble = "treble"
    static let sentencePause = "sentence_pause"
    static let commaPause = "comma_pause"
    static let newlinePause = "newline_pause"
    static let wordPause = "word_pause"
    static let numberMode = "number_mode"
    static let spellingSpeed = "spelling_speed"
    static let spellingMode = "spelling_mode"
    static let userDictionariesEnabled = "user_dictionaries_enabled"
    static let settingsVersion = "settings_version"
}

/// The rate and pitch of settings that Laprdus 1.0 wrote.
///
/// 1.0 used the two for VoiceOver only when they were forced. Since 2.0 an
/// unforced one is the user's normal, which VoiceOver's rate or pitch
/// multiplies (`VoiceCatalog.requestValue()`), so a slider somebody had once
/// moved in 1.0, to no effect, would make VoiceOver faster or higher after the
/// update. An unforced one of such settings therefore reads as normal
/// (2026-12-24, I-110), the rule of `UserSettings::parse()` in the engine for
/// `settings.json`, and of `SettingsVersion` on Android: change the three
/// together.
///
/// Only what the user has changed is stored. The settings are 2.0's when they
/// have the version, which the app writes at its start since this rule exists,
/// or anything 1.0 did not know. A beta of 2.0 left no other trace, so a rate
/// or pitch that is the only thing changed in one cannot be told from 1.0's,
/// and goes back to normal once.
enum SettingsVersion {
    static let current = 2

    /// What 1.0 did not write.
    private static let laterKeys = [
        SettingsKey.settingsVersion, SettingsKey.language, SettingsKey.volumeBoost, SettingsKey.voiceTags,
        SettingsKey.inflectionLevel, SettingsKey.acceleration, SettingsKey.headSize, SettingsKey.breathiness,
        SettingsKey.roughness, SettingsKey.brightness, SettingsKey.bass, SettingsKey.mid, SettingsKey.treble,
        SettingsKey.wordPause, SettingsKey.spellingSpeed, SettingsKey.spellingMode,
    ]

    /// Whether 2.0 wrote the settings, so that their rate and pitch mean what
    /// they do now.
    static func isCurrent(_ defaults: UserDefaults) -> Bool {
        if laterKeys.contains(where: { defaults.object(forKey: $0) != nil }) { return true }
        if let voice = defaults.string(forKey: SettingsKey.defaultVoice), VoiceCatalog.isFormantVoice(voice) { return true }
        return [SettingsKey.speed, SettingsKey.pitch].contains { key in
            defaults.object(forKey: key) != nil && !(0.5...2.0).contains(defaults.float(forKey: key))
        }
    }

    /// The rate and the pitch that 1.0 stored and did not use.
    static func unusedKeys(_ defaults: UserDefaults) -> [String] {
        guard !isCurrent(defaults) else { return [] }
        return [(SettingsKey.speed, SettingsKey.forceSpeed), (SettingsKey.pitch, SettingsKey.forcePitch)]
            .filter { !defaults.bool(forKey: $0.1) }
            .map { $0.0 }
    }

    /// Makes the settings 2.0's. The app does it before anything of them can
    /// be changed; the speech extension, which may run first, only reads.
    static func bringUpToDate(_ defaults: UserDefaults) {
        for key in unusedKeys(defaults) { defaults.removeObject(forKey: key) }
        if defaults.integer(forKey: SettingsKey.settingsVersion) != current {
            defaults.set(current, forKey: SettingsKey.settingsVersion)
        }
    }
}

/// Immutable snapshot of all settings, safe to pass across threads and used
/// by the speech extension (which has no UI and no observation needs).
struct SettingsSnapshot: Sendable {
    var defaultVoice = VoiceCatalog.defaultVoiceID
    /// Language spoken in the app: "hr-HR", "sr-RS", "bs-BA" or "sl-SI".
    /// The system voices take their language from the voice the host picked.
    var language = VoiceCatalog.defaultLanguageCode
    var speed: Float = 1.0
    var pitch: Float = 1.0
    var volume: Float = 1.0
    var forceSpeed = false
    var forcePitch = false
    var forceVolume = false
    /// Louder speech through a peak limiter, for noisy places and the phone's earpiece.
    var volumeBoost = false
    var emojiEnabled = false
    /// Voice tags in the text, a backquote and a short code, change the voice
    /// for the rest of an utterance.
    var voiceTags = false
    /// Size of the pitch movements, 0 (monotone) to 1, 0.5 as measured.
    var inflectionLevel: Float = SettingsSnapshot.defaultInflectionLevel
    /// Multiplier on the speech rate, 0.5 to 3.0.
    var acceleration: Float = SettingsSnapshot.defaultAcceleration
    /// Voice quality after a classic formant synthesizer's parameters, 0 to 100, 50 the
    /// voice as it is: the length of the vocal tract (every voice), the
    /// breath noise and the jitter and shimmer (formant voices), the tone.
    var headSize = SettingsSnapshot.defaultHeadSize
    var breathiness = SettingsSnapshot.defaultBreathiness
    var roughness = SettingsSnapshot.defaultRoughness
    var brightness = SettingsSnapshot.defaultBrightness
    /// Bass, midrange and treble of every voice, 0 to 100, 50 the sound as
    /// it is: a shelf below 200 Hz, a peak at 1 kHz (half of it at 500 Hz and
    /// 2 kHz) and a shelf above 4 kHz, each from -12 dB at 0 to +12 dB at 100.
    var bass = SettingsSnapshot.defaultBass
    var mid = SettingsSnapshot.defaultMid
    var treble = SettingsSnapshot.defaultTreble
    var sentencePause = SettingsSnapshot.defaultPause
    var commaPause = SettingsSnapshot.defaultPause
    var newlinePause = SettingsSnapshot.defaultPause
    /// Silence between every two written words, ms.
    var wordPause = SettingsSnapshot.defaultWordPause
    var numberMode = 0
    /// Spelling cadence, 0 to 100; lower values add longer pauses after characters.
    var spellingSpeed = SettingsSnapshot.defaultSpellingSpeed
    /// How letters are spelled: "sounds" (b, c, d; the default) or "names" (be, ce, de).
    var spellingMode = SettingsSnapshot.spellingModeSounds
    var userDictionariesEnabled = true

    static let defaultSpellingSpeed = 50
    static let spellingModeNames = "names"
    static let spellingModeSounds = "sounds"
    static let defaultInflectionLevel: Float = 0.5
    static let defaultAcceleration: Float = 1.0
    static let accelerationRange: ClosedRange<Float> = 0.5...3.0
    static let defaultHeadSize = 50
    static let defaultBreathiness = 50
    static let defaultRoughness = 50
    static let defaultBrightness = 50
    static let defaultBass = 50
    static let defaultMid = 50
    /// The sentence, comma and newline pauses, ms.
    static let defaultPause = 100
    static let defaultWordPause = 0
    static let defaultTreble = 50
    static let voiceQualityRange: ClosedRange<Int> = 0...100

    static func load(from defaults: UserDefaults = AppGroup.defaults) -> SettingsSnapshot {
        var snapshot = SettingsSnapshot()
        if let value = defaults.string(forKey: SettingsKey.defaultVoice) { snapshot.defaultVoice = value }
        if let value = defaults.string(forKey: SettingsKey.language) { snapshot.language = value }
        let unused = SettingsVersion.unusedKeys(defaults)
        if defaults.object(forKey: SettingsKey.speed) != nil, !unused.contains(SettingsKey.speed) {
            snapshot.speed = defaults.float(forKey: SettingsKey.speed)
        }
        if defaults.object(forKey: SettingsKey.pitch) != nil, !unused.contains(SettingsKey.pitch) {
            snapshot.pitch = defaults.float(forKey: SettingsKey.pitch)
        }
        if defaults.object(forKey: SettingsKey.volume) != nil { snapshot.volume = defaults.float(forKey: SettingsKey.volume) }
        snapshot.forceSpeed = defaults.bool(forKey: SettingsKey.forceSpeed)
        snapshot.forcePitch = defaults.bool(forKey: SettingsKey.forcePitch)
        snapshot.forceVolume = defaults.bool(forKey: SettingsKey.forceVolume)
        snapshot.volumeBoost = defaults.bool(forKey: SettingsKey.volumeBoost)
        snapshot.emojiEnabled = defaults.bool(forKey: SettingsKey.emojiEnabled)
        snapshot.voiceTags = defaults.bool(forKey: SettingsKey.voiceTags)
        if defaults.object(forKey: SettingsKey.inflectionLevel) != nil {
            snapshot.inflectionLevel = defaults.float(forKey: SettingsKey.inflectionLevel)
        }
        if defaults.object(forKey: SettingsKey.acceleration) != nil {
            snapshot.acceleration = defaults.float(forKey: SettingsKey.acceleration)
        }
        if defaults.object(forKey: SettingsKey.headSize) != nil { snapshot.headSize = defaults.integer(forKey: SettingsKey.headSize) }
        if defaults.object(forKey: SettingsKey.breathiness) != nil { snapshot.breathiness = defaults.integer(forKey: SettingsKey.breathiness) }
        if defaults.object(forKey: SettingsKey.roughness) != nil { snapshot.roughness = defaults.integer(forKey: SettingsKey.roughness) }
        if defaults.object(forKey: SettingsKey.brightness) != nil { snapshot.brightness = defaults.integer(forKey: SettingsKey.brightness) }
        if defaults.object(forKey: SettingsKey.bass) != nil { snapshot.bass = defaults.integer(forKey: SettingsKey.bass) }
        if defaults.object(forKey: SettingsKey.mid) != nil { snapshot.mid = defaults.integer(forKey: SettingsKey.mid) }
        if defaults.object(forKey: SettingsKey.treble) != nil { snapshot.treble = defaults.integer(forKey: SettingsKey.treble) }
        if defaults.object(forKey: SettingsKey.sentencePause) != nil { snapshot.sentencePause = defaults.integer(forKey: SettingsKey.sentencePause) }
        if defaults.object(forKey: SettingsKey.commaPause) != nil { snapshot.commaPause = defaults.integer(forKey: SettingsKey.commaPause) }
        if defaults.object(forKey: SettingsKey.newlinePause) != nil { snapshot.newlinePause = defaults.integer(forKey: SettingsKey.newlinePause) }
        if defaults.object(forKey: SettingsKey.wordPause) != nil { snapshot.wordPause = defaults.integer(forKey: SettingsKey.wordPause) }
        snapshot.numberMode = defaults.integer(forKey: SettingsKey.numberMode)
        if defaults.object(forKey: SettingsKey.spellingSpeed) != nil { snapshot.spellingSpeed = defaults.integer(forKey: SettingsKey.spellingSpeed) }
        if let value = defaults.string(forKey: SettingsKey.spellingMode) { snapshot.spellingMode = value }
        if defaults.object(forKey: SettingsKey.userDictionariesEnabled) != nil {
            snapshot.userDictionariesEnabled = defaults.bool(forKey: SettingsKey.userDictionariesEnabled)
        }
        snapshot.sanitize()
        return snapshot
    }

    /// Stored defaults are external input (the suite is shared and a plist can
    /// be corrupted); out-of-range or non-finite values would break the
    /// settings sliders even though the engine clamps its own parameters.
    private mutating func sanitize() {
        // A voice saved under its pre-2.0 id ("djed", "pjevac") is the
        // renamed voice, not a reason to fall back to the default.
        defaultVoice = VoiceCatalog.canonicalVoiceID(defaultVoice)
        if VoiceCatalog.voice(withID: defaultVoice) == nil {
            defaultVoice = VoiceCatalog.defaultVoiceID
        }
        language = Language.language(matching: language)?.code ?? VoiceCatalog.defaultLanguageCode
        // The recorded voices stop at 0.5x and 2.0x, the formant voices go
        // from 0.25x to 4.0x.
        let range = VoiceCatalog.speedPitchRange(forVoice: defaultVoice)
        speed = speed.clamped(to: range, fallback: 1.0)
        pitch = pitch.clamped(to: range, fallback: 1.0)
        volume = volume.clamped(to: 0.0...1.0, fallback: 1.0)
        inflectionLevel = inflectionLevel.clamped(to: 0.0...1.0, fallback: SettingsSnapshot.defaultInflectionLevel)
        acceleration = acceleration.clamped(to: SettingsSnapshot.accelerationRange, fallback: SettingsSnapshot.defaultAcceleration)
        headSize = min(max(headSize, 0), 100)
        breathiness = min(max(breathiness, 0), 100)
        roughness = min(max(roughness, 0), 100)
        brightness = min(max(brightness, 0), 100)
        bass = min(max(bass, 0), 100)
        mid = min(max(mid, 0), 100)
        treble = min(max(treble, 0), 100)
        sentencePause = min(max(sentencePause, 0), 2000)
        commaPause = min(max(commaPause, 0), 2000)
        newlinePause = min(max(newlinePause, 0), 2000)
        wordPause = min(max(wordPause, 0), 2000)
        numberMode = numberMode == 1 ? 1 : 0
        spellingSpeed = min(max(spellingSpeed, 0), 100)
        if spellingMode != SettingsSnapshot.spellingModeSounds { spellingMode = SettingsSnapshot.spellingModeNames }
    }
}

private extension Float {
    func clamped(to range: ClosedRange<Float>, fallback: Float) -> Float {
        guard isFinite else { return fallback }
        return min(max(self, range.lowerBound), range.upperBound)
    }
}

/// Observable settings model used by the SwiftUI app. Every property change
/// is persisted immediately to the shared defaults suite.
final class SettingsStore: ObservableObject {
    private let defaults: UserDefaults

    @Published var defaultVoice: String { didSet { defaults.set(defaultVoice, forKey: SettingsKey.defaultVoice) } }
    @Published var language: String { didSet { defaults.set(language, forKey: SettingsKey.language) } }
    @Published var speed: Float { didSet { defaults.set(speed, forKey: SettingsKey.speed) } }
    @Published var pitch: Float { didSet { defaults.set(pitch, forKey: SettingsKey.pitch) } }
    @Published var volume: Float { didSet { defaults.set(volume, forKey: SettingsKey.volume) } }
    @Published var forceSpeed: Bool { didSet { defaults.set(forceSpeed, forKey: SettingsKey.forceSpeed) } }
    @Published var forcePitch: Bool { didSet { defaults.set(forcePitch, forKey: SettingsKey.forcePitch) } }
    @Published var forceVolume: Bool { didSet { defaults.set(forceVolume, forKey: SettingsKey.forceVolume) } }
    @Published var volumeBoost: Bool { didSet { defaults.set(volumeBoost, forKey: SettingsKey.volumeBoost) } }
    @Published var emojiEnabled: Bool { didSet { defaults.set(emojiEnabled, forKey: SettingsKey.emojiEnabled) } }
    @Published var voiceTags: Bool { didSet { defaults.set(voiceTags, forKey: SettingsKey.voiceTags) } }
    @Published var inflectionLevel: Float { didSet { defaults.set(inflectionLevel, forKey: SettingsKey.inflectionLevel) } }
    @Published var acceleration: Float { didSet { defaults.set(acceleration, forKey: SettingsKey.acceleration) } }
    @Published var headSize: Int { didSet { defaults.set(headSize, forKey: SettingsKey.headSize) } }
    @Published var breathiness: Int { didSet { defaults.set(breathiness, forKey: SettingsKey.breathiness) } }
    @Published var roughness: Int { didSet { defaults.set(roughness, forKey: SettingsKey.roughness) } }
    @Published var brightness: Int { didSet { defaults.set(brightness, forKey: SettingsKey.brightness) } }
    @Published var bass: Int { didSet { defaults.set(bass, forKey: SettingsKey.bass) } }
    @Published var mid: Int { didSet { defaults.set(mid, forKey: SettingsKey.mid) } }
    @Published var treble: Int { didSet { defaults.set(treble, forKey: SettingsKey.treble) } }
    @Published var sentencePause: Int { didSet { defaults.set(sentencePause, forKey: SettingsKey.sentencePause) } }
    @Published var commaPause: Int { didSet { defaults.set(commaPause, forKey: SettingsKey.commaPause) } }
    @Published var newlinePause: Int { didSet { defaults.set(newlinePause, forKey: SettingsKey.newlinePause) } }
    @Published var wordPause: Int { didSet { defaults.set(wordPause, forKey: SettingsKey.wordPause) } }
    @Published var numberMode: Int { didSet { defaults.set(numberMode, forKey: SettingsKey.numberMode) } }
    @Published var spellingSpeed: Int { didSet { defaults.set(spellingSpeed, forKey: SettingsKey.spellingSpeed) } }
    @Published var spellingMode: String { didSet { defaults.set(spellingMode, forKey: SettingsKey.spellingMode) } }
    @Published var userDictionariesEnabled: Bool { didSet { defaults.set(userDictionariesEnabled, forKey: SettingsKey.userDictionariesEnabled) } }

    init(defaults: UserDefaults = AppGroup.defaults) {
        self.defaults = defaults
        SettingsVersion.bringUpToDate(defaults)
        let snapshot = SettingsSnapshot.load(from: defaults)
        defaultVoice = snapshot.defaultVoice
        language = snapshot.language
        speed = snapshot.speed
        pitch = snapshot.pitch
        volume = snapshot.volume
        forceSpeed = snapshot.forceSpeed
        forcePitch = snapshot.forcePitch
        forceVolume = snapshot.forceVolume
        volumeBoost = snapshot.volumeBoost
        emojiEnabled = snapshot.emojiEnabled
        voiceTags = snapshot.voiceTags
        inflectionLevel = snapshot.inflectionLevel
        acceleration = snapshot.acceleration
        headSize = snapshot.headSize
        breathiness = snapshot.breathiness
        roughness = snapshot.roughness
        brightness = snapshot.brightness
        bass = snapshot.bass
        mid = snapshot.mid
        treble = snapshot.treble
        sentencePause = snapshot.sentencePause
        commaPause = snapshot.commaPause
        newlinePause = snapshot.newlinePause
        wordPause = snapshot.wordPause
        numberMode = snapshot.numberMode
        spellingSpeed = snapshot.spellingSpeed
        spellingMode = snapshot.spellingMode
        userDictionariesEnabled = snapshot.userDictionariesEnabled
    }

    var snapshot: SettingsSnapshot {
        SettingsSnapshot(
            defaultVoice: defaultVoice,
            language: language,
            speed: speed,
            pitch: pitch,
            volume: volume,
            forceSpeed: forceSpeed,
            forcePitch: forcePitch,
            forceVolume: forceVolume,
            volumeBoost: volumeBoost,
            emojiEnabled: emojiEnabled,
            voiceTags: voiceTags,
            inflectionLevel: inflectionLevel,
            acceleration: acceleration,
            headSize: headSize,
            breathiness: breathiness,
            roughness: roughness,
            brightness: brightness,
            bass: bass,
            mid: mid,
            treble: treble,
            sentencePause: sentencePause,
            commaPause: commaPause,
            newlinePause: newlinePause,
            wordPause: wordPause,
            numberMode: numberMode,
            spellingSpeed: spellingSpeed,
            spellingMode: spellingMode,
            userDictionariesEnabled: userDictionariesEnabled
        )
    }
}
