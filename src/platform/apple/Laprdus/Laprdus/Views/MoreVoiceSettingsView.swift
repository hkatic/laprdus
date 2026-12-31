// MoreVoiceSettingsView.swift - The voice settings few people change, opened
// from the Settings tab. It holds what "More voice settings" holds on Android:
// acceleration, inflection, the volume boost, the voice quality, and bass,
// midrange and treble.

import SwiftUI

struct MoreVoiceSettingsView: View {
    @EnvironmentObject private var settings: SettingsStore

    var body: some View {
        Form {
            speechSection
            qualitySection
            toneSection
        }
        .formStyle(.grouped)
        .navigationTitle("More voice settings")
        .inlineNavigationBarTitle()
    }

    // MARK: Speech

    private var speechSection: some View {
        Section {
            SliderRow(
                title: String(localized: "Acceleration"),
                value: SettingValue.scale($settings.acceleration, SettingsSnapshot.accelerationRange),
                range: 0...100,
                step: 5,
                format: formatAcceleration,
                explanation: String(localized: "Multiplies the speech rate, so the top of the rate range reaches a higher or lower rate"),
                defaultValue: VoiceCatalog.sliderPosition(value: SettingsSnapshot.defaultAcceleration, range: SettingsSnapshot.accelerationRange),
                restoreLabel: String(localized: "Restore default acceleration"),
                restore: { settings.acceleration = SettingsSnapshot.defaultAcceleration }
            )
            SliderRow(
                title: String(localized: "Inflection"),
                value: $settings.inflectionLevel,
                range: 0.0...1.0,
                step: 0.05,
                format: { SettingValue.percent($0 * 100) },
                explanation: String(localized: "Size of the pitch movements: 0% is a monotone, 50% the natural movements, 100% the maximum"),
                defaultValue: SettingsSnapshot.defaultInflectionLevel,
                restoreLabel: String(localized: "Restore default inflection"),
                restore: { settings.inflectionLevel = SettingsSnapshot.defaultInflectionLevel }
            )
            level(
                String(localized: "Volume boost"), $settings.volumeBoost, default: SettingsSnapshot.defaultVolumeBoost,
                explanation: String(localized: "Louder or quieter speech: 0% quieter, 50% the level as it is, 75% louder and still clean, 100% the loudest, with distortion"),
                restoreLabel: String(localized: "Restore default volume boost")
            )
        } header: {
            Text("Speech")
        } footer: {
            Text(String(localized: "Acceleration multiplies the speech rate. Inflection at 0% is a monotone. The volume boost at 50% leaves the level as it is; above 75% the sound distorts."))
        }
    }

    /// "50% (up to 350 WPM)": the acceleration's position and the rate the
    /// top of an app's rate range (2.0x, which scales the Laprdus rate; the
    /// Laprdus rate alone when it is forced) then reaches with the selected
    /// voice, up to the fastest rate the voice renders.
    private func formatAcceleration(_ position: Float) -> String {
        let value = VoiceCatalog.sliderValue(position: position, range: SettingsSnapshot.accelerationRange)
        let nominal = VoiceCatalog.voice(withID: settings.defaultVoice)?.nominalWordsPerMinute ?? 0
        let range = VoiceCatalog.speedPitchRange(forVoice: settings.defaultVoice)
        let rate = settings.forceSpeed
            ? settings.speed
            : min(max(2.0 * settings.speed, range.lowerBound), range.upperBound)
        let fastest: Float = VoiceCatalog.isFormantVoice(settings.defaultVoice) ? 8.0 : 4.0
        let top = Int((nominal * min(rate * value, fastest)).rounded())
        return String(localized: "\(SettingValue.percent(position)) (up to \(top) WPM)")
    }

    // MARK: Voice quality

    private var qualitySection: some View {
        Section {
            level(
                String(localized: "Head size"), $settings.headSize, default: SettingsSnapshot.defaultHeadSize,
                explanation: String(localized: "Length of the vocal tract: 0% much longer (lower formants, a giant), 50% the voice as it is, 100% much shorter (higher formants, a child)"),
                restoreLabel: String(localized: "Restore default head size")
            )
            level(
                String(localized: "Breathiness"), $settings.breathiness, default: SettingsSnapshot.defaultBreathiness,
                explanation: String(localized: "Breath in the voice: 0% a pressed, hard voice, 50% the voice as it is, 100% a whisper (formant voices)"),
                restoreLabel: String(localized: "Restore default breathiness")
            )
            level(
                String(localized: "Roughness"), $settings.roughness, default: SettingsSnapshot.defaultRoughness,
                explanation: String(localized: "Roughness of the voice: 0% perfectly steady, 50% the voice as it is, above 50% a rasp that grows up to 100% (formant voices)"),
                restoreLabel: String(localized: "Restore default roughness")
            )
            level(
                String(localized: "Brightness"), $settings.brightness, default: SettingsSnapshot.defaultBrightness,
                explanation: String(localized: "Tone of the voice: 0% dull, 50% the voice as it is, 100% sharp; lower values also soften sounds such as s and š"),
                restoreLabel: String(localized: "Restore default brightness")
            )
        } header: {
            Text("Voice Quality")
        } footer: {
            Text(String(localized: "50% is the voice as it is. Breathiness and roughness change the formant voices only."))
        }
    }

    // MARK: Bass, midrange and treble

    private var toneSection: some View {
        Section {
            level(
                String(localized: "Bass"), $settings.bass, default: SettingsSnapshot.defaultBass,
                explanation: String(localized: "Low tones, below 200 Hz: 0% 12 dB weaker, 50% the sound as it is, 100% 12 dB stronger"),
                restoreLabel: String(localized: "Restore default bass")
            )
            level(
                String(localized: "Midrange"), $settings.mid, default: SettingsSnapshot.defaultMid,
                explanation: String(localized: "Middle tones, around 1 kHz (500 Hz to 2 kHz): 0% 12 dB weaker, 50% the sound as it is, 100% 12 dB stronger"),
                restoreLabel: String(localized: "Restore default midrange")
            )
            level(
                String(localized: "Treble"), $settings.treble, default: SettingsSnapshot.defaultTreble,
                explanation: String(localized: "High tones, above 4 kHz: 0% 12 dB weaker, 50% the sound as it is, 100% 12 dB stronger"),
                restoreLabel: String(localized: "Restore default treble")
            )
        } header: {
            Text("Bass, Midrange and Treble")
        } footer: {
            Text(String(localized: "50% is the sound as it is, 0% is 12 dB weaker and 100% is 12 dB stronger."))
        }
    }

    /// The slider of a setting of 0 to 100, in steps of 5.
    private func level(
        _ title: String,
        _ setting: Binding<Int>,
        default defaultValue: Int,
        explanation: String,
        restoreLabel: String
    ) -> some View {
        SliderRow(
            title: title,
            value: SettingValue.whole(setting),
            range: 0...100,
            step: 5,
            format: SettingValue.percent,
            explanation: explanation,
            defaultValue: Float(defaultValue),
            restoreLabel: restoreLabel,
            restore: { setting.wrappedValue = defaultValue }
        )
    }
}

#Preview {
    let model = AppModel()
    NavigationStack {
        MoreVoiceSettingsView()
    }
    .environmentObject(model.settings)
}
