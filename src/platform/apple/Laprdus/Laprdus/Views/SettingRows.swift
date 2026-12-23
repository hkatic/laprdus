// SettingRows.swift - The rows of the settings screens, and the values they show.
//
// VoiceOver notes: every row here is meant to be a *single* stop, but for a
// slider's, which has two: the slider and the button after it that restores
// its default. A row that pairs a visual caption with a control hides the
// caption from accessibility and puts the same information on the control
// itself as label/value/hint, so flicking never lands on a caption, then its
// value, and only then on the control. This mirrors what the Android screen
// does with clearAndSetSemantics.
//
// What a setting does is the control's hint and is not written under it: as
// text of its own, two or three lines in every row, it was space that a finger
// found empty, and it made the Settings tab five screens long. Each section
// has one short note for the eye instead (I-83).

import SwiftUI

/// One slider row, laid out the way each platform's Form expects. A macOS
/// grouped Form owns a label column, so the title goes there and the slider
/// and its value share the control column; trying to span the full width there
/// just strands the slider on the right, away from its title. iOS has no such
/// column, so the title and value sit above the slider — and stack vertically
/// at accessibility text sizes, where side by side would squeeze both into
/// narrow wrapped columns.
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
    @ViewBuilder var slider: SliderView
    @ViewBuilder var restoreButton: RestoreView

    var body: some View {
        #if os(macOS)
        LabeledContent {
            HStack(spacing: 8) {
                slider
                valueText
                restoreButton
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
}

/// `step` makes the announced value match the stored one exactly — without it
/// VoiceOver adjusts by 10% of the range and lands on values the format string
/// rounds away.
struct SliderRow: View {
    let title: String
    @Binding var value: Float
    let range: ClosedRange<Float>
    let step: Float
    let format: (Float) -> String
    /// What the setting does: the slider's hint.
    var explanation: String?
    /// The default in the slider's own units (50 for the 1.0 of a scale):
    /// the restore button is dimmed while the slider shows it.
    let defaultValue: Float
    let restoreLabel: String
    /// Writes the stored default itself, exactly.
    let restore: () -> Void

    private var canRestore: Bool {
        abs(value - defaultValue) >= step / 2
    }

    /// What the slider writes, on a whole step whatever the system hands over
    /// (iOS 26.0 was reported to leave the step out).
    private var onStep: Binding<Float> {
        Binding(
            get: { value },
            set: { value = range.lowerBound + ((($0 - range.lowerBound) / step).rounded() * step) }
        )
    }

    var body: some View {
        SliderRowLayout(title: title, value: format(value)) {
            Slider(value: onStep, in: range, step: step)
                .accessibilityLabel(title)
                .accessibilityValue(format(value))
                .explained(explanation ?? "")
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
            // On iOS the help would be the button's hint, and VoiceOver would
            // say its name twice.
            #if os(macOS)
            .help(restoreLabel)
            #endif
        }
    }
}

/// The explanation is the toggle's hint, so VoiceOver announces "Title, switch
/// button, on" and only then, after its usual pause, the explanation.
struct ToggleRow: View {
    let title: String
    let explanation: String
    @Binding var isOn: Bool

    var body: some View {
        Toggle(title, isOn: $isOn)
            .explained(explanation)
    }
}

private extension View {
    /// What a setting does: the hint of its control, and on the Mac the text
    /// shown while the pointer rests on it.
    func explained(_ explanation: String) -> some View {
        #if os(macOS)
        accessibilityHint(explanation)
            .help(explanation)
        #else
        accessibilityHint(explanation)
        #endif
    }
}

/// How the settings screens turn stored settings into slider values and texts.
enum SettingValue {
    /// A multiplier setting (rate, pitch, acceleration) as the position of
    /// its slider, 0-100 %, 50 % its normal 1.0 (`VoiceCatalog.sliderValue`):
    /// the slider shows and VoiceOver says a percentage, never "1.5x" (the
    /// maintainer's request of 2026-12-02). A position the slider sets is
    /// written as its multiplier; one left alone keeps the setting as it is.
    static func scale(_ setting: Binding<Float>, _ range: ClosedRange<Float>) -> Binding<Float> {
        Binding(
            get: { VoiceCatalog.sliderPosition(value: setting.wrappedValue, range: range) },
            set: { setting.wrappedValue = VoiceCatalog.sliderValue(position: $0, range: range) }
        )
    }

    /// A setting in whole numbers (0 to 100, milliseconds) as a slider value.
    static func whole(_ setting: Binding<Int>) -> Binding<Float> {
        Binding(
            get: { Float(setting.wrappedValue) },
            set: { setting.wrappedValue = Int($0.rounded()) }
        )
    }

    /// "50%", or "50 %" in Croatian and Slovenian (CLDR), as Android and the
    /// Windows Configurator write it.
    static func percent(_ value: Float) -> String {
        let whole = Int(value.rounded())
        return String(localized: "\(whole)%", comment: "A slider's value in percent")
    }

    /// "100 ms".
    static func milliseconds(_ value: Float) -> String {
        let whole = Int(value.rounded())
        return String(localized: "\(whole) ms")
    }
}
