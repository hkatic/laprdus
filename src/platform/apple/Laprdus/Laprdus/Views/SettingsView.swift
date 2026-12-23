// SettingsView.swift - Settings tab: the voice, its rate, pitch and volume, and
// the switches. What is seldom changed is on two screens of its own, opened
// from the Speech section: MoreVoiceSettingsView and ReadingPausesView (the
// maintainer's decision of 2026-12-23; until then every setting was on this
// one, five screens long). The rows are in SettingRows.swift.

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
                value: SettingValue.scale($settings.speed, speedPitchRange),
                range: 0...100,
                step: 5,
                format: SettingValue.percent,
                defaultValue: VoiceCatalog.sliderPosition(value: 1.0, range: speedPitchRange),
                restoreLabel: String(localized: "Restore default speech rate"),
                restore: { settings.speed = 1.0 }
            )
            SliderRow(
                title: String(localized: "Speech pitch"),
                value: SettingValue.scale($settings.pitch, speedPitchRange),
                range: 0...100,
                step: 5,
                format: SettingValue.percent,
                defaultValue: VoiceCatalog.sliderPosition(value: 1.0, range: speedPitchRange),
                restoreLabel: String(localized: "Restore default speech pitch"),
                restore: { settings.pitch = 1.0 }
            )
            SliderRow(
                title: String(localized: "Speech volume"),
                value: $settings.volume,
                range: 0.0...1.0,
                step: 0.05,
                format: { SettingValue.percent($0 * 100) },
                defaultValue: 1.0,
                restoreLabel: String(localized: "Restore default speech volume"),
                restore: { settings.volume = 1.0 }
            )
            // The hint says what is behind the row: a setting that is not on
            // this screen has to be found from it.
            NavigationLink("More voice settings") {
                MoreVoiceSettingsView()
            }
            .accessibilityHint(Text("Acceleration, inflection, volume boost, voice quality, bass, midrange and treble"))
            NavigationLink("Reading pauses") {
                ReadingPausesView()
            }
            .accessibilityHint(Text("Pauses after sentences, commas and new lines, the pause between words and the spelling speed"))
        }
    }

    // MARK: Application overrides

    private var overridesSection: some View {
        Section {
            ToggleRow(
                title: String(localized: "Force Laprdus speech rate"),
                explanation: String(localized: "Ignore the rate the application asks for. Otherwise the application's rate speeds up or slows down the Laprdus rate"),
                isOn: $settings.forceSpeed
            )
            ToggleRow(
                title: String(localized: "Force Laprdus speech pitch"),
                explanation: String(localized: "Ignore the pitch the application asks for. Otherwise the application's pitch raises or lowers the Laprdus pitch"),
                isOn: $settings.forcePitch
            )
            ToggleRow(
                title: String(localized: "Force Laprdus speech volume"),
                explanation: String(localized: "Use Laprdus volume settings instead of application settings"),
                isOn: $settings.forceVolume
            )
        } header: {
            Text("Application Overrides")
        } footer: {
            Text("When on, Laprdus keeps its own rate, pitch or volume, whatever the app asks for.")
        }
    }

    // MARK: Advanced

    private var advancedSection: some View {
        Section {
            ToggleRow(
                title: String(localized: "Enable emoji reading"),
                explanation: String(localized: "Convert emojis to their text descriptions"),
                isOn: $settings.emojiEnabled
            )
            // No example of a tag here: a screen reader that speaks with
            // Laprdus would follow it instead of reading it.
            ToggleRow(
                title: String(localized: "Backquote voice tags"),
                explanation: String(localized: "A backquote and a short code in the text change the rate, the pitch or the voice"),
                isOn: $settings.voiceTags
            )
            ToggleRow(
                title: String(localized: "Digit-by-digit numbers"),
                explanation: String(localized: "Read numbers as individual digits (123 → one two three)"),
                isOn: Binding(
                    get: { settings.numberMode == 1 },
                    set: { settings.numberMode = $0 ? 1 : 0 }
                )
            )
            // A language spelled by the letter names whatever the switch says
            // (Polish, English; the maintainer's rule of 2026-12-02): the switch is
            // not shown while it is spoken; its value stays for the others
            if spokenLanguage.spellsBySound {
                ToggleRow(
                    title: String(localized: "Spell letters by their sounds"),
                    explanation: String(localized: "Off: letter names (be, ce, de). On: the letters' sounds (b, c, d), when spelling and typing"),
                    isOn: Binding(
                        get: { settings.spellingMode == SettingsSnapshot.spellingModeSounds },
                        set: { settings.spellingMode = $0 ? SettingsSnapshot.spellingModeSounds : SettingsSnapshot.spellingModeNames }
                    )
                )
            }
        } header: {
            Text("Advanced")
        } footer: {
            Text("Voice tags are short codes in a text that change its rate, pitch or voice. Digit by digit, 123 is read as one two three.")
        }
    }

    // MARK: Dictionaries

    private var dictionariesSection: some View {
        Section {
            ToggleRow(
                title: String(localized: "Apply user dictionaries"),
                explanation: String(localized: "Use custom word pronunciations from user dictionaries"),
                isOn: $settings.userDictionariesEnabled
            )
        } header: {
            Text("Dictionaries")
        } footer: {
            Text("You edit your own entries in the Dictionaries tab.")
        }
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
