// AppModel.swift - App-wide state: engine lifecycle, playback, settings.

import Combine
import Foundation

@MainActor
final class AppModel: ObservableObject {
    let settings = SettingsStore()
    let dictionaries = DictionaryStore()

    @Published private(set) var isLoading = true
    @Published private(set) var isInitialized = false
    @Published private(set) var isPlaying = false
    @Published var errorMessage: String?

    private var engine: LaprdusEngine?
    private let player = AudioPlayer()
    private var playbackTask: Task<Void, Never>?

    /// Loads the engine, the persisted default voice and the persisted
    /// language. Called once at launch.
    func initialize() async {
        guard engine == nil else { return }
        do {
            let engine = try LaprdusEngine()
            self.engine = engine
            let voiceID = settings.defaultVoice
            let language = settings.language
            let state = dictionaryState
            try await runOnEngineQueue {
                try engine.loadVoice(voiceID, dictionaries: state)
                try engine.setLanguage(language)
            }
            isInitialized = true
        } catch {
            errorMessage = String(localized: "Error starting TTS engine")
        }
        isLoading = false
    }

    func speak(_ text: String) {
        guard !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        guard let engine else { return }
        stop()
        isPlaying = true
        errorMessage = nil
        playbackTask = Task {
            // A cancelled task may resume after a newer speak() has already
            // set isPlaying back to true; stop() resets the flag itself, so
            // only a task that ran to completion may clear it here.
            defer {
                if !Task.isCancelled {
                    isPlaying = false
                }
            }
            do {
                let state = dictionaryState
                if !engine.isInitialized {
                    let voiceID = settings.defaultVoice
                    try await runOnEngineQueue { try engine.loadVoice(voiceID, dictionaries: state) }
                }
                let snapshot = settings.snapshot
                let chunk = try await runOnEngineQueue {
                    // Picks up dictionary entries edited since the last speak.
                    engine.syncDictionaries(state)
                    // The voice and the language come from the settings.
                    try engine.setLanguage(snapshot.language)
                    engine.apply(snapshot)
                    return try engine.synthesize(text)
                }
                guard !Task.isCancelled else { return }
                try await player.play(chunk)
            } catch is CancellationError {
                // stopped by the user
            } catch {
                if !Task.isCancelled {
                    errorMessage = String(localized: "Error during speech synthesis")
                }
            }
        }
    }

    func stop() {
        playbackTask?.cancel()
        playbackTask = nil
        engine?.cancel()
        player.stop()
        isPlaying = false
    }

    /// Switches the language; persists the choice only on success. A voice
    /// that does not speak it (Josip, Slovenian) gives way to the default
    /// voice.
    func selectLanguage(_ code: String) async {
        guard let engine else { return }
        do {
            try await runOnEngineQueue { try engine.setLanguage(code) }
            settings.language = code
        } catch {
            errorMessage = String(localized: "Error selecting language")
            return
        }
        if let language = Language.language(matching: code),
           let voice = VoiceCatalog.voice(withID: settings.defaultVoice),
           !voice.speaks(language) {
            await selectVoice(VoiceCatalog.defaultVoiceID)
        }
    }

    /// Switches the active voice; persists the choice only on success. The
    /// chosen language stays: the engine keeps it across voice changes, and
    /// it is applied again here in case nothing chose one yet.
    func selectVoice(_ voiceID: String) async {
        guard let engine else { return }
        do {
            let state = dictionaryState
            let language = settings.language
            try await runOnEngineQueue {
                try engine.loadVoice(voiceID, dictionaries: state)
                try engine.setLanguage(language)
            }
            settings.defaultVoice = voiceID
            // A recorded voice cannot use the wider rate and pitch of the
            // formant voices: pull the values back into its range.
            let range = VoiceCatalog.speedPitchRange(forVoice: voiceID)
            settings.speed = min(max(settings.speed, range.lowerBound), range.upperBound)
            settings.pitch = min(max(settings.pitch, range.lowerBound), range.upperBound)
        } catch {
            errorMessage = String(localized: "Error selecting voice")
        }
    }

    /// User dictionaries apply to the in-app preview as well as to the
    /// system speech extension.
    private var dictionaryState: DictionaryState {
        dictionaries.dictionaryState(userDictionariesEnabled: settings.userDictionariesEnabled)
    }

    /// Runs blocking engine work off the main actor.
    private func runOnEngineQueue<T: Sendable>(_ work: @escaping @Sendable () throws -> T) async throws -> T {
        try await Task.detached(priority: .userInitiated) {
            try work()
        }.value
    }
}
