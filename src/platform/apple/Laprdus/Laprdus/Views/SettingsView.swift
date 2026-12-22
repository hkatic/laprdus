// SettingsView.swift - Settings tab: engine configuration.
//
// VoiceOver notes: every row here is meant to be a *single* stop, but for a
// slider's, which has two: the slider and the button after it that restores
// its default. Rows that pair a visual caption with a control (sliders,
// toggles) hide the caption from accessibility and put the same information
// on the control itself as label/value/hint, so flicking never lands on a
// caption, then its value, and only then on the control. This mirrors what
// the Android screen does with clearAndSetSemantics.

import SwiftUI

struct SettingsView: View {
    @EnvironmentObject private var model: AppModel
    @EnvironmentObject private var settings: SettingsStore

    /// The picker binds straight to the persisted default voice, so there is
    /// no mirrored state to keep in sync. selectVoice persists only on
    /// success; on failure nothing changes and the next render (triggered by
    /// the published errorMessage) snaps the picker back automatically.
    private var selectedVoice: Binding<String> {
        Binding(
            get: { settings.defaultVoice },
            set: { newValue in
                guard newValue != settings.defaultVoice else { return }
                Task {
                    await model.selectVoice(newValue)
                }
            }
        )
    }

    /// The language the voice list shows the voices of.
    private var spokenLanguage: Language {
        Language.language(matching: settings.language) ?? Language.croatian
    }

    /// A voice's name in the picker: its name in the language spoken, or for
    /// a saved voice that does not speak it, "Josip (in this language:
    /// Boštjan)", as on Android.
    private func pickerName(of voice: Voice) -> String {
        if voice.speaks(spokenLanguage) {
            return voice.name(in: spokenLanguage)
        }
        let standIn = VoiceCatalog.voice(withID: VoiceCatalog.defaultVoiceID)?.name(in: spokenLanguage)
            ?? VoiceCatalog.defaultVoiceID
        return String(localized: "\(voice.displayName) (in this language: \(standIn))")
    }

    /// The language picker binds to the persisted language the same way;
    /// selectLanguage persists only on success.
    private var selectedLanguage: Binding<String> {
        Binding(
            get: { settings.language },
            set: { newValue in
                guard newValue != settings.language else { return }
                Task {
                    await model.selectLanguage(newValue)
                }
            }
        )
    }

    /// Whether the selected voice is synthesized by rule (Zvonko, Stojan,
    /// Mirsad and the singing voices): those take the wider rate and pitch
    /// ranges and finer slider steps.
    private var isFormantVoice: Bool {
        VoiceCatalog.isFormantVoice(settings.defaultVoice)
    }

    /// The recorded voices stop at 0.5x and 2.0x, the formant voices go
    /// from 0.25x to 4.0x.
    private var speedPitchRange: ClosedRange<Float> {
        VoiceCatalog.speedPitchRange(forVoice: settings.defaultVoice)
    }

    var body: some View {
        Form {
            voiceSection
            speechSection
            overridesSection
            advancedSection
            pausesSection
            dictionariesSection
        }
        .formStyle(.grouped)
        .navigationTitle("Settings")
        .inlineNavigationBarTitle()
    }

    // MARK: Voice

    private var voiceSection: some View {
        Section("Voice") {
            // The voices of the chosen language, under their names in it, and
            // the saved voice where it does not speak it (with the voice that
            // speaks for it), so that the picker shows the choice
            Picker(selection: selectedVoice) {
                ForEach(VoiceCatalog.pickerVoices(for: spokenLanguage, saved: settings.defaultVoice)) { voice in
                    VStack(alignment: .leading) {
                        Text(pickerName(of: voice))
                        Text(voice.localizedDetails)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel("\(pickerName(of: voice)), \(voice.localizedDetails)")
                    .tag(voice.id)
                }
            } label: {
                Text("Voice")
            }
            .accessibilityHint(Text("Select voice for speech synthesis"))

            // The language is chosen here, separately from the voice; a
            // voice that does not speak it gives way to the default voice.
            Picker(selection: selectedLanguage) {
                ForEach(Language.all) { language in
                    Text(language.localizedName)
                        .tag(language.code)
                }
            } label: {
                Text("Language")
            }
            .accessibilityHint(Text("Select the language spoken by the voices"))

            // Voice selection errors must be visible on this tab; the Main
            // tab's error area is not on screen while Settings is active.
            if let error = model.errorMessage {
                Text("Error: \(error)")
                    .font(.callout)
                    .foregroundStyle(.red)
                    .accessibilityAddTraits(.updatesFrequently)
            }
        }
    }

    // MARK: Speech

    private var speechSection: some View {
        Section("Speech") {
            SliderRow(
                title: String(localized: "Speech rate"),
                value: scale($settings.speed, speedPitchRange),
                range: 0...100,
                step: 5,
                format: percent,
                defaultValue: VoiceCatalog.sliderPosition(value: 1.0, range: speedPitchRange),
                restoreLabel: String(localized: "Restore default speech rate"),
                restore: { settings.speed = 1.0 }
            )
            SliderRow(
                title: String(localized: "Acceleration"),
                value: scale($settings.acceleration, SettingsSnapshot.accelerationRange),
                range: 0...100,
                step: 5,
                format: formatAcceleration,
                subtitle: String(localized: "Multiplies the speech rate, so the top of the rate range reaches a higher or lower rate"),
                defaultValue: VoiceCatalog.sliderPosition(value: SettingsSnapshot.defaultAcceleration, range: SettingsSnapshot.accelerationRange),
                restoreLabel: String(localized: "Restore default acceleration"),
                restore: { settings.acceleration = SettingsSnapshot.defaultAcceleration }
            )
            SliderRow(
                title: String(localized: "Speech pitch"),
                value: scale($settings.pitch, speedPitchRange),
                range: 0...100,
                step: 5,
                format: percent,
                defaultValue: VoiceCatalog.sliderPosition(value: 1.0, range: speedPitchRange),
                restoreLabel: String(localized: "Restore default speech pitch"),
                restore: { settings.pitch = 1.0 }
            )
            SliderRow(
                title: String(localized: "Inflection"),
                value: $settings.inflectionLevel,
                range: 0.0...1.0,
                step: 0.05,
                format: { percent($0 * 100) },
                subtitle: String(localized: "Size of the pitch movements: 0% is a monotone, 50% the natural movements, 100% the maximum"),
                defaultValue: SettingsSnapshot.defaultInflectionLevel,
                restoreLabel: String(localized: "Restore default inflection"),
                restore: { settings.inflectionLevel = SettingsSnapshot.defaultInflectionLevel }
            )
            SliderRow(
                title: String(localized: "Speech volume"),
                value: $settings.volume,
                range: 0.0...1.0,
                step: 0.05,
                format: { percent($0 * 100) },
                defaultValue: 1.0,
                restoreLabel: String(localized: "Restore default speech volume"),
                restore: { settings.volume = 1.0 }
            )
            SliderRow(
                title: String(localized: "Head size"),
                value: Binding(
                    get: { Float(settings.headSize) },
                    set: { settings.headSize = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "Length of the vocal tract: 0% much longer (lower formants, a giant), 50% the voice as it is, 100% much shorter (higher formants, a child)"),
                defaultValue: Float(SettingsSnapshot.defaultHeadSize),
                restoreLabel: String(localized: "Restore default head size"),
                restore: { settings.headSize = SettingsSnapshot.defaultHeadSize }
            )
            SliderRow(
                title: String(localized: "Breathiness"),
                value: Binding(
                    get: { Float(settings.breathiness) },
                    set: { settings.breathiness = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "Breath in the voice: 0% a pressed, hard voice, 50% the voice as it is, 100% a whisper (formant voices)"),
                defaultValue: Float(SettingsSnapshot.defaultBreathiness),
                restoreLabel: String(localized: "Restore default breathiness"),
                restore: { settings.breathiness = SettingsSnapshot.defaultBreathiness }
            )
            SliderRow(
                title: String(localized: "Roughness"),
                value: Binding(
                    get: { Float(settings.roughness) },
                    set: { settings.roughness = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "Roughness of the voice: 0% perfectly steady, 50% the voice as it is, above 50% a rasp that grows up to 100% (formant voices)"),
                defaultValue: Float(SettingsSnapshot.defaultRoughness),
                restoreLabel: String(localized: "Restore default roughness"),
                restore: { settings.roughness = SettingsSnapshot.defaultRoughness }
            )
            SliderRow(
                title: String(localized: "Brightness"),
                value: Binding(
                    get: { Float(settings.brightness) },
                    set: { settings.brightness = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "Tone of the voice: 0% dull, 50% the voice as it is, 100% sharp; lower values also soften sounds such as s and š"),
                defaultValue: Float(SettingsSnapshot.defaultBrightness),
                restoreLabel: String(localized: "Restore default brightness"),
                restore: { settings.brightness = SettingsSnapshot.defaultBrightness }
            )
            SliderRow(
                title: String(localized: "Bass"),
                value: Binding(
                    get: { Float(settings.bass) },
                    set: { settings.bass = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "Low tones, below 200 Hz: 0% 12 dB weaker, 50% the sound as it is, 100% 12 dB stronger"),
                defaultValue: Float(SettingsSnapshot.defaultBass),
                restoreLabel: String(localized: "Restore default bass"),
                restore: { settings.bass = SettingsSnapshot.defaultBass }
            )
            SliderRow(
                title: String(localized: "Midrange"),
                value: Binding(
                    get: { Float(settings.mid) },
                    set: { settings.mid = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "Middle tones, around 1 kHz (500 Hz to 2 kHz): 0% 12 dB weaker, 50% the sound as it is, 100% 12 dB stronger"),
                defaultValue: Float(SettingsSnapshot.defaultMid),
                restoreLabel: String(localized: "Restore default midrange"),
                restore: { settings.mid = SettingsSnapshot.defaultMid }
            )
            SliderRow(
                title: String(localized: "Treble"),
                value: Binding(
                    get: { Float(settings.treble) },
                    set: { settings.treble = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "High tones, above 4 kHz: 0% 12 dB weaker, 50% the sound as it is, 100% 12 dB stronger"),
                defaultValue: Float(SettingsSnapshot.defaultTreble),
                restoreLabel: String(localized: "Restore default treble"),
                restore: { settings.treble = SettingsSnapshot.defaultTreble }
            )
        }
    }

    /// A multiplier setting (rate, pitch, acceleration) as the position of
    /// its slider, 0-100 %, 50 % its normal 1.0 (`VoiceCatalog.sliderValue`):
    /// the slider shows and VoiceOver says a percentage, never "1.5x" (the
    /// maintainer's request of 2026-12-02). A position the slider sets is
    /// written as its multiplier; one left alone keeps the setting as it is.
    private func scale(_ setting: Binding<Float>, _ range: ClosedRange<Float>) -> Binding<Float> {
        Binding(
            get: { VoiceCatalog.sliderPosition(value: setting.wrappedValue, range: range) },
            set: { setting.wrappedValue = VoiceCatalog.sliderValue(position: $0, range: range) }
        )
    }

    /// "50%", or "50 %" in Croatian and Slovenian (CLDR), as Android and the
    /// Windows Configurator write it.
    private func percent(_ value: Float) -> String {
        let whole = Int(value.rounded())
        return String(localized: "\(whole)%", comment: "A slider's value in percent")
    }

    /// "50% (up to 350 WPM)": the acceleration's position and the rate the
    /// top of an app's rate range (2.0x, which scales the Laprdus rate; the
    /// Laprdus rate alone when it is forced) then reaches with the selected
    /// voice, up to the fastest rate the voice renders.
    private func formatAcceleration(_ position: Float) -> String {
        let value = VoiceCatalog.sliderValue(position: position, range: SettingsSnapshot.accelerationRange)
        let nominal = VoiceCatalog.voice(withID: settings.defaultVoice)?.nominalWordsPerMinute ?? 0
        let rate = settings.forceSpeed
            ? settings.speed
            : min(max(2.0 * settings.speed, speedPitchRange.lowerBound), speedPitchRange.upperBound)
        let fastest: Float = isFormantVoice ? 8.0 : 4.0
        let top = Int((nominal * min(rate * value, fastest)).rounded())
        return String(localized: "\(percent(position)) (up to \(top) WPM)")
    }

    // MARK: Application overrides

    private var overridesSection: some View {
        Section("Application Overrides") {
            ToggleRow(
                title: String(localized: "Force Laprdus speech rate"),
                subtitle: String(localized: "Ignore the rate the application asks for. Otherwise the application's rate speeds up or slows down the Laprdus rate"),
                isOn: $settings.forceSpeed
            )
            ToggleRow(
                title: String(localized: "Force Laprdus speech pitch"),
                subtitle: String(localized: "Ignore the pitch the application asks for. Otherwise the application's pitch raises or lowers the Laprdus pitch"),
                isOn: $settings.forcePitch
            )
            ToggleRow(
                title: String(localized: "Force Laprdus speech volume"),
                subtitle: String(localized: "Use Laprdus volume settings instead of application settings"),
                isOn: $settings.forceVolume
            )
            ToggleRow(
                title: String(localized: "Boost speech volume"),
                subtitle: String(localized: "Louder speech for noisy places and the phone's earpiece. Much louder; the strongest peaks are rounded off so the sound never breaks up"),
                isOn: $settings.volumeBoost
            )
        }
    }

    // MARK: Advanced

    private var advancedSection: some View {
        Section("Advanced") {
            ToggleRow(
                title: String(localized: "Enable emoji reading"),
                subtitle: String(localized: "Convert emojis to their text descriptions"),
                isOn: $settings.emojiEnabled
            )
            // No example of a tag here: a screen reader that speaks with
            // Laprdus would follow it instead of reading it.
            ToggleRow(
                title: String(localized: "Backquote voice tags"),
                subtitle: String(localized: "A backquote and a short code in the text change the rate, the pitch or the voice"),
                isOn: $settings.voiceTags
            )
            ToggleRow(
                title: String(localized: "Digit-by-digit numbers"),
                subtitle: String(localized: "Read numbers as individual digits (123 → one two three)"),
                isOn: Binding(
                    get: { settings.numberMode == 1 },
                    set: { settings.numberMode = $0 ? 1 : 0 }
                )
            )
            // Polish is spelled by the letter names whatever the switch says
            // (the maintainer's rule of 2026-12-02): the switch is not shown
            // while it is the language spoken; its value stays for the others
            if spokenLanguage.spellsBySound {
                ToggleRow(
                    title: String(localized: "Spell letters by their sounds"),
                    subtitle: String(localized: "Off: letter names (be, ce, de). On: the letters' sounds (b, c, d), when spelling and typing"),
                    isOn: Binding(
                        get: { settings.spellingMode == SettingsSnapshot.spellingModeSounds },
                        set: { settings.spellingMode = $0 ? SettingsSnapshot.spellingModeSounds : SettingsSnapshot.spellingModeNames }
                    )
                )
            }
        }
    }

    // MARK: Reading pauses

    private var pausesSection: some View {
        Section("Reading Pauses") {
            SliderRow(
                title: String(localized: "Pause after sentences"),
                value: milliseconds($settings.sentencePause),
                range: 0...2000,
                // 50 ms steps keep end-to-end VoiceOver adjustment to 40
                // increments instead of 200.
                step: 50,
                format: formatMilliseconds,
                subtitle: String(localized: "Duration of silence after periods, exclamation marks, and question marks"),
                defaultValue: Float(SettingsSnapshot.defaultPause),
                restoreLabel: String(localized: "Restore default pause after sentences"),
                restore: { settings.sentencePause = SettingsSnapshot.defaultPause }
            )
            SliderRow(
                title: String(localized: "Pause after commas"),
                value: milliseconds($settings.commaPause),
                range: 0...2000,
                // 50 ms steps keep end-to-end VoiceOver adjustment to 40
                // increments instead of 200.
                step: 50,
                format: formatMilliseconds,
                subtitle: String(localized: "Duration of silence after commas for natural breathing rhythm"),
                defaultValue: Float(SettingsSnapshot.defaultPause),
                restoreLabel: String(localized: "Restore default pause after commas"),
                restore: { settings.commaPause = SettingsSnapshot.defaultPause }
            )
            SliderRow(
                title: String(localized: "Pause at new lines"),
                value: milliseconds($settings.newlinePause),
                range: 0...2000,
                // 50 ms steps keep end-to-end VoiceOver adjustment to 40
                // increments instead of 200.
                step: 50,
                format: formatMilliseconds,
                subtitle: String(localized: "Duration of silence when moving to a new line or paragraph"),
                defaultValue: Float(SettingsSnapshot.defaultPause),
                restoreLabel: String(localized: "Restore default pause at new lines"),
                restore: { settings.newlinePause = SettingsSnapshot.defaultPause }
            )
            SliderRow(
                title: String(localized: "Pause between words"),
                value: Binding(
                    get: { VoiceCatalog.wordPausePosition(milliseconds: settings.wordPause) },
                    set: { settings.wordPause = VoiceCatalog.wordPause(position: $0) }
                ),
                // Its own scale: 5 ms a step for the short pauses, 50 ms for
                // the long.
                range: VoiceCatalog.wordPausePositions,
                step: 1,
                format: { formatMilliseconds(Float(VoiceCatalog.wordPause(position: $0))) },
                subtitle: String(localized: "Duration of silence between words, for slow and clear reading"),
                defaultValue: VoiceCatalog.wordPausePosition(milliseconds: SettingsSnapshot.defaultWordPause),
                restoreLabel: String(localized: "Restore default pause between words"),
                restore: { settings.wordPause = SettingsSnapshot.defaultWordPause }
            )
            SliderRow(
                title: String(localized: "Spelling speed"),
                value: Binding(
                    get: { Float(settings.spellingSpeed) },
                    set: { settings.spellingSpeed = Int($0.rounded()) }
                ),
                range: 0.0...100.0,
                step: 5,
                format: percent,
                subtitle: String(localized: "Lower values add longer pauses after each character. Characters always use the normal speech rate. 100% adds no extra pause; default 50%."),
                defaultValue: Float(SettingsSnapshot.defaultSpellingSpeed),
                restoreLabel: String(localized: "Restore default spelling speed"),
                restore: { settings.spellingSpeed = SettingsSnapshot.defaultSpellingSpeed }
            )
        }
    }

    /// A pause in whole milliseconds as a slider value.
    private func milliseconds(_ setting: Binding<Int>) -> Binding<Float> {
        Binding(
            get: { Float(setting.wrappedValue) },
            set: { setting.wrappedValue = Int($0.rounded()) }
        )
    }

    /// "100 ms".
    private func formatMilliseconds(_ value: Float) -> String {
        let whole = Int(value.rounded())
        return String(localized: "\(whole) ms")
    }

    // MARK: Dictionaries

    private var dictionariesSection: some View {
        Section("Dictionaries") {
            ToggleRow(
                title: String(localized: "Apply user dictionaries"),
                subtitle: String(localized: "Use custom word pronunciations from user dictionaries"),
                isOn: $settings.userDictionariesEnabled
            )
        }
    }
}

// MARK: - Row components

/// One slider row, laid out the way each platform's Form expects. A macOS
/// grouped Form owns a label column, so the title goes there and the slider,
/// its value and any description share the control column; trying to span the
/// full width there just strands the slider on the right, away from its title.
/// iOS has no such column, so the title and value sit above the slider — and
/// stack vertically at accessibility text sizes, where side by side would
/// squeeze both into narrow wrapped columns.
///
/// The visible title and value are always hidden from VoiceOver: the slider
/// itself carries both. The row has two stops: the slider, then the button
/// right after it that restores the default (the maintainer's request of
/// 2026-12-02, I-16; until then the buttons were listed at the end of the
/// section, away from their sliders).
private struct SliderRowLayout<SliderView: View, RestoreView: View>: View {
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    let title: String
    let value: String
    var subtitle: String?
    @ViewBuilder var slider: SliderView
    @ViewBuilder var restoreButton: RestoreView

    var body: some View {
        #if os(macOS)
        LabeledContent {
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 8) {
                    slider
                    valueText
                    restoreButton
                }
                subtitleText
            }
        } label: {
            Text(title)
                .accessibilityHidden(true)
        }
        #else
        VStack(alignment: .leading, spacing: 4) {
            caption
            HStack(spacing: 8) {
                slider
                restoreButton
            }
            subtitleText
        }
        #endif
    }

    private var caption: some View {
        Group {
            if dynamicTypeSize.isAccessibilitySize {
                VStack(alignment: .leading, spacing: 2) {
                    Text(title)
                    valueText
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            } else {
                HStack {
                    Text(title)
                    Spacer()
                    valueText
                }
            }
        }
        .accessibilityHidden(true)
    }

    private var valueText: some View {
        Text(value)
            .foregroundStyle(.secondary)
            .monospacedDigit()
            .accessibilityHidden(true)
    }

    @ViewBuilder
    private var subtitleText: some View {
        if let subtitle {
            Text(subtitle)
                .font(.footnote)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityHidden(true)
        }
    }
}

/// `step` makes the announced value match the stored one exactly — without it
/// VoiceOver adjusts by 10% of the range and lands on values the format string
/// rounds away.
private struct SliderRow: View {
    let title: String
    @Binding var value: Float
    let range: ClosedRange<Float>
    let step: Float
    let format: (Float) -> String
    var subtitle: String? = nil
    /// The default in the slider's own units (50 for the 1.0 of a scale):
    /// the restore button is dimmed while the slider shows it.
    let defaultValue: Float
    let restoreLabel: String
    /// Writes the stored default itself, exactly.
    let restore: () -> Void

    private var canRestore: Bool {
        abs(value - defaultValue) >= step / 2
    }

    var body: some View {
        SliderRowLayout(title: title, value: format(value), subtitle: subtitle) {
            Slider(value: $value, in: range, step: step)
                .accessibilityLabel(title)
                .accessibilityValue(format(value))
                .accessibilityHint(subtitle ?? "")
                // The same as the button after the slider, without leaving it.
                .accessibilityAction(named: Text(restoreLabel), restore)
        } restoreButton: {
            // VoiceOver: "Restore default speech rate, button", "dimmed" at
            // the default.
            Button(action: restore) {
                Label(restoreLabel, systemImage: "arrow.counterclockwise")
                    .labelStyle(.iconOnly)
            }
            // In an iOS Form a button of the default style takes the taps of
            // the whole row, the slider's included.
            .buttonStyle(.borderless)
            .disabled(!canRestore)
            .help(restoreLabel)
        }
    }
}

/// The subtitle is hidden and re-attached as the toggle's hint, so VoiceOver
/// announces "Title, switch button, on" and only then, after its usual pause,
/// the explanation — instead of reading the whole paragraph up front.
private struct ToggleRow: View {
    let title: String
    let subtitle: String
    @Binding var isOn: Bool

    var body: some View {
        Toggle(isOn: $isOn) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                Text(subtitle)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    // Without this the switch squeezes the subtitle into a
                    // single truncated line.
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityHidden(true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityLabel(title)
        .accessibilityHint(subtitle)
    }
}

#Preview {
    let model = AppModel()
    NavigationStack {
        SettingsView()
    }
    .environmentObject(model)
    .environmentObject(model.settings)
}
