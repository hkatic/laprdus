// ReadingPausesView.swift - The silences between sentences, clauses, lines and
// words, and the cadence of spelling, opened from the Settings tab.

import SwiftUI

struct ReadingPausesView: View {
    @EnvironmentObject private var settings: SettingsStore

    var body: some View {
        Form {
            pausesSection
            spellingSection
        }
        .formStyle(.grouped)
        .navigationTitle("Reading pauses")
        .inlineNavigationBarTitle()
    }

    private var pausesSection: some View {
        Section {
            pause(
                String(localized: "Pause after sentences"), $settings.sentencePause,
                explanation: String(localized: "Duration of silence after periods, exclamation marks, and question marks"),
                restoreLabel: String(localized: "Restore default pause after sentences")
            )
            pause(
                String(localized: "Pause after commas"), $settings.commaPause,
                explanation: String(localized: "Duration of silence after commas for natural breathing rhythm"),
                restoreLabel: String(localized: "Restore default pause after commas")
            )
            pause(
                String(localized: "Pause at new lines"), $settings.newlinePause,
                explanation: String(localized: "Duration of silence when moving to a new line or paragraph"),
                restoreLabel: String(localized: "Restore default pause at new lines")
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
                format: { SettingValue.milliseconds(Float(VoiceCatalog.wordPause(position: $0))) },
                explanation: String(localized: "Duration of silence between words, for slow and clear reading"),
                defaultValue: VoiceCatalog.wordPausePosition(milliseconds: SettingsSnapshot.defaultWordPause),
                restoreLabel: String(localized: "Restore default pause between words"),
                restore: { settings.wordPause = SettingsSnapshot.defaultWordPause }
            )
        } footer: {
            Text("How long Laprdus stays silent, in milliseconds.")
        }
    }

    private var spellingSection: some View {
        Section {
            SliderRow(
                title: String(localized: "Spelling speed"),
                value: SettingValue.whole($settings.spellingSpeed),
                range: 0...100,
                step: 5,
                format: SettingValue.percent,
                explanation: String(localized: "Lower values add longer pauses after each character. Characters always use the normal speech rate. 100% adds no extra pause; default 50%."),
                defaultValue: Float(SettingsSnapshot.defaultSpellingSpeed),
                restoreLabel: String(localized: "Restore default spelling speed"),
                restore: { settings.spellingSpeed = SettingsSnapshot.defaultSpellingSpeed }
            )
        } header: {
            Text("Spelling")
        } footer: {
            Text("Lower values add a longer pause after each character.")
        }
    }

    /// The slider of a pause of 0 to 2000 ms. 50 ms steps keep end-to-end
    /// VoiceOver adjustment to 40 increments instead of 200.
    private func pause(
        _ title: String,
        _ setting: Binding<Int>,
        explanation: String,
        restoreLabel: String
    ) -> some View {
        SliderRow(
            title: title,
            value: SettingValue.whole(setting),
            range: 0...2000,
            step: 50,
            format: SettingValue.milliseconds,
            explanation: explanation,
            defaultValue: Float(SettingsSnapshot.defaultPause),
            restoreLabel: restoreLabel,
            restore: { setting.wrappedValue = SettingsSnapshot.defaultPause }
        )
    }
}

#Preview {
    let model = AppModel()
    NavigationStack {
        ReadingPausesView()
    }
    .environmentObject(model.settings)
}
