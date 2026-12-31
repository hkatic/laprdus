//! The settings dialog, its "Voice quality..." dialog and the Test button.
//!
//! The dialog edits `settings.json`: OK and Apply write it, and so does Test,
//! because the SAPI5 driver speaks with the saved settings.

use crate::dark_mode::Theme;
use crate::dictionary_dialog;
use crate::ids::*;
use crate::text::{self, set_texts};
use crate::win32::{self, BN_CLICKED, Dialog, Event, IDCANCEL, IDOK, Icon, Reply, VoiceToken, Window};
use laprdus::config::{UserConfig, UserSettings};
use laprdus::language::Language;
use laprdus::params::{
    ACCELERATION_MAX, ACCELERATION_MIN, FORMANT_EFFECTIVE_SPEED_MAX, FORMANT_NOMINAL_WPM, FORMANT_SPEED_MAX,
    FORMANT_SPEED_MIN, FORMANT_USER_PITCH_MAX, FORMANT_USER_PITCH_MIN, NumberMode, PauseSettings, SpellingMode,
    VOICE_QUALITY_DEFAULT, VOICE_QUALITY_MAX, VOICE_QUALITY_MIN, slider_position, slider_value,
};
use laprdus::voice;
use std::cell::{Cell, RefCell};
use std::path::Path;

const TEXTS: [(u16, u16); 30] = [
    (IDC_GROUP_VOICE, IDS_GROUP_VOICE),
    (IDC_GROUP_PAUSES, IDS_GROUP_PAUSES),
    (IDC_GROUP_OPTIONS, IDS_GROUP_OPTIONS),
    (IDC_GROUP_DICTIONARIES, IDS_GROUP_DICTIONARIES),
    (IDC_VOICE_NOTE, IDS_VOICE_NOTE),
    (IDC_SPEED_LABEL, IDS_SPEED_LABEL),
    (IDC_FORCE_SPEED, IDS_FORCE_SPEED),
    (IDC_PITCH_LABEL, IDS_PITCH_LABEL),
    (IDC_FORCE_PITCH, IDS_FORCE_PITCH),
    (IDC_VOLUME_LABEL, IDS_VOLUME_LABEL),
    (IDC_FORCE_VOLUME, IDS_FORCE_VOLUME),
    (IDC_VOLUME_BOOST_LABEL, IDS_VOLUME_BOOST),
    (IDC_VOICE_QUALITY_BUTTON, IDS_VOICE_QUALITY_BUTTON),
    (IDC_COMMA_LABEL, IDS_COMMA_LABEL),
    (IDC_SENTENCE_LABEL, IDS_SENTENCE_LABEL),
    (IDC_NEWLINE_LABEL, IDS_NEWLINE_LABEL),
    (IDC_WORD_LABEL, IDS_WORD_LABEL),
    (IDC_INFLECTION_LABEL, IDS_INFLECTION_LABEL),
    (IDC_ACCELERATION_LABEL, IDS_ACCELERATION_LABEL),
    (IDC_SPELLING_SPEED_LABEL, IDS_SPELLING_SPEED_LABEL),
    (IDC_EMOJI_CHECK, IDS_EMOJI),
    (IDC_DIGITS_CHECK, IDS_DIGITS),
    (IDC_SPELLING_SOUNDS_CHECK, IDS_SPELLING_SOUNDS),
    (IDC_VOICE_TAGS_CHECK, IDS_VOICE_TAGS),
    (IDC_USER_DICT_CHECK, IDS_USER_DICT_CHECK),
    (IDC_DICT_BUTTON, IDS_DICT_BUTTON),
    (IDC_TEST_BUTTON, IDS_TEST),
    (IDOK, IDS_OK),
    (IDCANCEL, IDS_CANCEL),
    (IDC_APPLY_BUTTON, IDS_APPLY),
];

/// How a slider's position is written next to it, and what a screen reader
/// is told it is (the maintainer's request of 2026-12-02: a percentage, never
/// the setting's own value).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    /// "50 %".
    Percent,
    /// "100 ms".
    Milliseconds,
    /// "50 % (up to 350 WPM)": the acceleration with the top rate it gives.
    TopRate,
}

impl Unit {
    /// What an arrow key and a Page key move the slider by, as NVDA's own
    /// sliders do: 1 % and 10 %, 10 ms and 200 ms.
    fn steps(self) -> (i32, i32) {
        if self == Unit::Milliseconds { (10, 200) } else { (1, 10) }
    }
}

/// A slider of the settings dialog and the setting it edits.
struct Slider {
    slider: u16,
    value: u16,
    unit: Unit,
    range: (i32, i32),
    ticks: i32,
    get: fn(&UserSettings) -> i32,
    set: fn(&mut UserSettings, i32),
}

impl Slider {
    /// What an arrow key and a Page key move the slider by. The pause between
    /// words is heard at a few milliseconds, so it moves by 5 and 50 (the
    /// maintainer's request of 2026-12-22).
    fn steps(&self) -> (i32, i32) {
        if self.slider == IDC_WORD_SLIDER { (5, 50) } else { self.unit.steps() }
    }
}

/// A setting of 0.0-1.0 as a slider position of 0-100.
fn to_percent(value: f32) -> i32 {
    (value * 100.0).round() as i32
}

fn from_percent(position: i32) -> f32 {
    position as f32 / 100.0
}

/// A multiplier as its slider position: 50 is 1.0, 0 the lowest, 100 the
/// highest (`laprdus::params::slider_value`).
fn to_position(value: f32, (min, max): (f32, f32)) -> i32 {
    slider_position(value, min, max).round() as i32
}

fn from_position(position: i32, (min, max): (f32, f32)) -> f32 {
    slider_value(position as f32, min, max)
}

const PAUSES: (i32, i32) = (0, PauseSettings::MAX_MS as i32);
const PERCENT: (i32, i32) = (0, 100);
/// Speed and pitch have the range of the formant voices, 0.25x to 4.0x; the
/// engine narrows it for the recorded ones. There is no voice choice: SAPI5
/// programs choose the voice by token (2026-12-01).
const SPEED: (f32, f32) = (FORMANT_SPEED_MIN, FORMANT_SPEED_MAX);
const PITCH: (f32, f32) = (FORMANT_USER_PITCH_MIN, FORMANT_USER_PITCH_MAX);
const ACCELERATION: (f32, f32) = (ACCELERATION_MIN, ACCELERATION_MAX);

#[rustfmt::skip]
const SLIDERS: [Slider; 11] = [
    Slider { slider: IDC_SPEED_SLIDER, value: IDC_SPEED_VALUE, unit: Unit::Percent, range: PERCENT, ticks: 10,
             get: |s| to_position(s.speed, SPEED), set: |s, v| s.speed = from_position(v, SPEED) },
    Slider { slider: IDC_ACCELERATION_SLIDER, value: IDC_ACCELERATION_VALUE, unit: Unit::TopRate, range: PERCENT, ticks: 10,
             get: |s| to_position(s.acceleration, ACCELERATION),
             set: |s, v| s.acceleration = from_position(v, ACCELERATION) },
    Slider { slider: IDC_PITCH_SLIDER, value: IDC_PITCH_VALUE, unit: Unit::Percent, range: PERCENT, ticks: 10,
             get: |s| to_position(s.user_pitch, PITCH), set: |s, v| s.user_pitch = from_position(v, PITCH) },
    Slider { slider: IDC_INFLECTION_SLIDER, value: IDC_INFLECTION_VALUE, unit: Unit::Percent, range: PERCENT, ticks: 10,
             get: |s| to_percent(s.inflection_level), set: |s, v| s.inflection_level = from_percent(v) },
    // The volume is cut, not rounded, to its percent, as it always was
    Slider { slider: IDC_VOLUME_SLIDER, value: IDC_VOLUME_VALUE, unit: Unit::Percent, range: PERCENT, ticks: 10,
             get: |s| (s.volume * 100.0) as i32, set: |s, v| s.volume = from_percent(v) },
    Slider { slider: IDC_VOLUME_BOOST_SLIDER, value: IDC_VOLUME_BOOST_VALUE, unit: Unit::Percent, range: PERCENT, ticks: 10,
             get: |s| s.volume_boost, set: |s, v| s.volume_boost = v },
    Slider { slider: IDC_COMMA_SLIDER, value: IDC_COMMA_VALUE, unit: Unit::Milliseconds, range: PAUSES, ticks: 200,
             get: |s| s.pauses.comma_pause_ms as i32, set: |s, v| s.pauses.comma_pause_ms = v.max(0) as u32 },
    Slider { slider: IDC_SENTENCE_SLIDER, value: IDC_SENTENCE_VALUE, unit: Unit::Milliseconds, range: PAUSES, ticks: 200,
             get: |s| s.pauses.sentence_pause_ms as i32, set: |s, v| s.pauses.sentence_pause_ms = v.max(0) as u32 },
    Slider { slider: IDC_NEWLINE_SLIDER, value: IDC_NEWLINE_VALUE, unit: Unit::Milliseconds, range: PAUSES, ticks: 200,
             get: |s| s.pauses.newline_pause_ms as i32, set: |s, v| s.pauses.newline_pause_ms = v.max(0) as u32 },
    Slider { slider: IDC_WORD_SLIDER, value: IDC_WORD_VALUE, unit: Unit::Milliseconds, range: PAUSES, ticks: 200,
             get: |s| s.pauses.word_pause_ms as i32, set: |s, v| s.pauses.word_pause_ms = v.max(0) as u32 },
    Slider { slider: IDC_SPELLING_SPEED_SLIDER, value: IDC_SPELLING_SPEED_VALUE, unit: Unit::Percent, range: PERCENT, ticks: 10,
             get: |s| s.spelling_speed, set: |s, v| s.spelling_speed = v },
];

/// A check box of the settings dialog and the setting it edits.
struct Check {
    id: u16,
    get: fn(&UserSettings) -> bool,
    set: fn(&mut UserSettings, bool),
}

#[rustfmt::skip]
const CHECKS: [Check; 8] = [
    Check { id: IDC_FORCE_SPEED, get: |s| s.force_speed, set: |s, on| s.force_speed = on },
    Check { id: IDC_FORCE_PITCH, get: |s| s.force_pitch, set: |s, on| s.force_pitch = on },
    Check { id: IDC_FORCE_VOLUME, get: |s| s.force_volume, set: |s, on| s.force_volume = on },
    Check { id: IDC_SPELLING_SOUNDS_CHECK, get: |s| s.spelling_mode == SpellingMode::LetterSounds,
            set: |s, on| s.spelling_mode = if on { SpellingMode::LetterSounds } else { SpellingMode::LetterNames } },
    Check { id: IDC_EMOJI_CHECK, get: |s| s.emoji_enabled, set: |s, on| s.emoji_enabled = on },
    Check { id: IDC_DIGITS_CHECK, get: |s| s.number_mode == NumberMode::DigitByDigit,
            set: |s, on| s.number_mode = if on { NumberMode::DigitByDigit } else { NumberMode::WholeNumbers } },
    Check { id: IDC_VOICE_TAGS_CHECK, get: |s| s.voice_tags, set: |s, on| s.voice_tags = on },
    Check { id: IDC_USER_DICT_CHECK, get: |s| s.user_dictionaries_enabled, set: |s, on| s.user_dictionaries_enabled = on },
];

/// The words per minute the top of a screen reader's rate slider reaches with
/// the reference formant voice: the slider's 2.0x scales the Laprdus rate
/// (the Laprdus rate alone when it is forced), the acceleration multiplies
/// that, up to the fastest rate.
fn top_wpm(speed: f32, forced: bool, acceleration: f32) -> i32 {
    let rate = if forced { speed } else { (2.0 * speed).min(FORMANT_SPEED_MAX) };
    let top = (rate * acceleration).min(FORMANT_EFFECTIVE_SPEED_MAX);
    (FORMANT_NOMINAL_WPM * top).round() as i32
}

/// Whether the switch of letter sounds is shown: not under an interface in a
/// language spelled by the letter names whatever the switch says (Polish;
/// the maintainer's rule of 2026-12-02), whose Test button speaks that
/// language. The hidden switch keeps the value it was loaded with, which
/// `collect()` saves unchanged, for the SAPI5 voices of the other languages.
fn letter_sounds_shown(speech_language: &str) -> bool {
    Language::parse(speech_language).is_none_or(Language::spells_by_sound)
}

/// The SAPI5 token the Test button speaks through. The tokens are one per
/// voice and language ("Laprdus Zvonko - Croatian", "Laprdus Krešimir -
/// Croatian" ...): the default voice's of the wanted language, else any
/// Laprdus token of that language, else any Laprdus token.
fn test_token(tokens: &[VoiceToken], language: &str) -> Option<usize> {
    let ours = |token: &VoiceToken| token.id.contains("Laprdus");
    let speaks = |token: &VoiceToken| token.language.as_deref().is_some_and(|code| code.eq_ignore_ascii_case(language));
    let default = |token: &VoiceToken| token.voice_id.as_deref() == Some(voice::DEFAULT_VOICE_ID);
    tokens
        .iter()
        .position(|token| ours(token) && speaks(token) && default(token))
        .or_else(|| tokens.iter().position(|token| ours(token) && speaks(token)))
        .or_else(|| tokens.iter().position(ours))
}

/// The settings in the file, the default ones without a file or with an empty one;
/// `None` for a file whose settings are not known: one that another program holds,
/// that is saved as UTF-16, or that a slip keeps from being JSON.
///
/// The engine takes the default settings then and leaves the file as it is. So did this
/// dialog until 2026-12-29, and OK, Apply and Test wrote them over it without a word
/// (ISSUES.md I-289).
fn read_settings(path: &Path) -> Option<UserSettings> {
    let content = match std::fs::read(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(UserSettings::default()),
        Err(_) => return None,
    };
    let content = String::from_utf8_lossy(&content);
    match content.trim_start_matches('\u{FEFF}').trim() {
        "" => Some(UserSettings::default()),
        json if json.starts_with('{') => UserSettings::parse(json),
        _ => None,
    }
}

/// Shows the settings dialog; true when it was closed with OK.
pub fn run(speech_language: &'static str) -> bool {
    let mut config = UserConfig::new();
    config.load_settings();
    let settings = config.path(UserConfig::SETTINGS).map_or(Some(UserSettings::default()), |path| read_settings(&path));
    let readable = settings.is_some();
    config.settings = settings.unwrap_or_default();
    let dialog = Settings { config: RefCell::new(config), readable, theme: Theme::of_windows(), speech_language };
    win32::run_dialog(IDD_CONFIG_DIALOG, None, &dialog) == IDOK as isize
}

struct Settings {
    config: RefCell<UserConfig>,
    /// Whether the settings are the user's: false for a file that [`read_settings`]
    /// cannot read, whose user is told what OK does.
    readable: bool,
    theme: Theme,
    /// The language of the SAPI5 token the Test button speaks through.
    speech_language: &'static str,
}

impl Settings {
    fn init(&self, dialog: Window) {
        dialog.set_text(&win32::string(IDS_APP_TITLE));
        set_texts(dialog, &TEXTS);
        for slider in &SLIDERS {
            let control = dialog.item(slider.slider);
            control.set_slider_range(slider.range.0, slider.range.1);
            control.set_slider_ticks(slider.ticks);
            let (line, page) = slider.steps();
            control.set_slider_steps(line, page);
        }

        let settings = self.config.borrow().settings.clone();
        for slider in &SLIDERS {
            dialog.item(slider.slider).set_slider((slider.get)(&settings));
        }
        for check in &CHECKS {
            dialog.set_checked(check.id, (check.get)(&settings));
        }
        dialog.item(IDC_SPELLING_SOUNDS_CHECK).show(letter_sounds_shown(self.speech_language));
        for slider in &SLIDERS {
            self.show_value(dialog, slider);
        }

        self.theme.show(dialog);
        dialog.center_on_parent();
        if !self.readable {
            let text = win32::string(IDS_ERROR_SETTINGS_READ);
            win32::message_box(dialog, &text, &win32::string(IDS_ERROR_TITLE), Icon::Warning);
        }
    }

    /// Writes a slider's position next to it, and gives the same text to a
    /// screen reader as the slider's value.
    fn show_value(&self, dialog: Window, slider: &Slider) {
        let control = dialog.item(slider.slider);
        let position = control.slider();
        let value = match slider.unit {
            Unit::Percent => text::percent(position),
            Unit::Milliseconds => format!("{position} ms"),
            Unit::TopRate => return self.show_top_rate(dialog),
        };
        dialog.item(slider.value).set_text(&value);
        control.set_accessible_value(&value);
    }

    /// "50 % (up to 350 WPM)" next to the acceleration; it depends on the
    /// rate and on whether the rate is forced.
    fn show_top_rate(&self, dialog: Window) {
        let control = dialog.item(IDC_ACCELERATION_SLIDER);
        let acceleration = control.slider();
        let speed = from_position(dialog.item(IDC_SPEED_SLIDER).slider(), SPEED);
        let wpm = top_wpm(speed, dialog.checked(IDC_FORCE_SPEED), from_position(acceleration, ACCELERATION));
        let format = win32::string(IDS_VALUE_WPM);
        let format = if format.is_empty() { "%d%% (up to %d WPM)" } else { &format };
        let value = text::printf(format, &[acceleration, wpm]);
        dialog.item(IDC_ACCELERATION_VALUE).set_text(&value);
        control.set_accessible_value(&value);
    }

    /// Takes the settings from the controls. The four voice quality values
    /// have no controls here: they stay as the voice quality dialog left them,
    /// and the saved voice (`voice.default`, the command-line program's) as
    /// it was.
    fn collect(&self, dialog: Window) {
        let mut settings = self.config.borrow().settings.clone();
        for slider in &SLIDERS {
            // A slider left where the setting put it keeps the setting as it
            // is: 1.15 is the position 55, which is 1.1487
            let position = dialog.item(slider.slider).slider();
            if (slider.get)(&settings) != position {
                (slider.set)(&mut settings, position);
            }
        }
        for check in &CHECKS {
            (check.set)(&mut settings, dialog.checked(check.id));
        }
        self.config.borrow_mut().settings = settings;
    }

    /// Writes the settings of the controls; false, once the user knows, when they could
    /// not be written.
    fn save(&self, dialog: Window) -> bool {
        self.collect(dialog);
        let saved = self.config.borrow().save_settings();
        if !saved {
            let text = win32::string(IDS_ERROR_SETTINGS_WRITE);
            win32::message_box(dialog, &text, &win32::string(IDS_ERROR_TITLE), Icon::Error);
        }
        saved
    }

    /// Saves the settings, which the SAPI5 driver reads when it notices the
    /// file changed, and speaks the test text through the token of the
    /// configurator's own language.
    fn test(&self, dialog: Window) {
        if self.save(dialog) {
            win32::speak(&win32::string(IDS_TEST_TEXT), &|tokens| test_token(tokens, self.speech_language));
        }
    }

    /// The pending edits are collected first so that OK, which collects them
    /// again, keeps what the voice quality dialog changed.
    fn voice_quality(&self, dialog: Window) {
        self.collect(dialog);
        let mut settings = self.config.borrow().settings.clone();
        let values = QUALITY.each_ref().map(|quality| *(quality.field)(&mut settings));
        if let Some(values) = edit_voice_quality(dialog, values) {
            let mut config = self.config.borrow_mut();
            for (quality, value) in QUALITY.iter().zip(values) {
                *(quality.field)(&mut config.settings) = value;
            }
        }
    }
}

impl Dialog for Settings {
    fn event(&self, dialog: Window, event: Event) -> Reply {
        match event {
            Event::Init => self.init(dialog),
            Event::Command { id: IDOK, .. } => {
                if self.save(dialog) {
                    dialog.end(IDOK);
                }
            }
            Event::Command { id: IDCANCEL, .. } | Event::Close => dialog.end(IDCANCEL),
            Event::Command { id: IDC_APPLY_BUTTON, .. } => {
                self.save(dialog);
            }
            Event::Command { id: IDC_TEST_BUTTON, .. } => self.test(dialog),
            Event::Command { id: IDC_DICT_BUTTON, .. } => dictionary_dialog::run(dialog),
            Event::Command { id: IDC_VOICE_QUALITY_BUTTON, .. } => self.voice_quality(dialog),
            Event::Command { id: IDC_FORCE_SPEED, code: BN_CLICKED } => self.show_top_rate(dialog),
            Event::Command { id, .. } if CHECKS.iter().any(|check| check.id == id) => {}
            Event::Scroll { id } => {
                if let Some(slider) = SLIDERS.iter().find(|slider| slider.slider == id) {
                    self.show_value(dialog, slider);
                    if id == IDC_SPEED_SLIDER {
                        self.show_top_rate(dialog);
                    }
                }
            }
            Event::Color { of, dc } => return self.theme.color(of, dc),
            Event::SettingChange => {
                self.theme.follow(dialog);
            }
            _ => return Reply::Unhandled,
        }
        Reply::Handled
    }
}

// --- the voice quality dialog ---
//
// Head size, breathiness, roughness and brightness, and bass, midrange and
// treble (2026-12-01, the midrange 2026-12-02): 0-100 each, 50 = the voice as
// it is. A dialog of its own because the settings dialog is already as tall as
// a screen. OK hands the sliders back, Cancel nothing.

struct Quality {
    label: u16,
    slider: u16,
    value: u16,
    string: u16,
    field: fn(&mut UserSettings) -> &mut i32,
}

#[rustfmt::skip]
const QUALITY: [Quality; 7] = [
    Quality { label: IDC_HEAD_SIZE_LABEL, slider: IDC_HEAD_SIZE_SLIDER, value: IDC_HEAD_SIZE_VALUE,
              string: IDS_HEAD_SIZE_LABEL, field: |s| &mut s.head_size },
    Quality { label: IDC_BREATHINESS_LABEL, slider: IDC_BREATHINESS_SLIDER, value: IDC_BREATHINESS_VALUE,
              string: IDS_BREATHINESS_LABEL, field: |s| &mut s.breathiness },
    Quality { label: IDC_ROUGHNESS_LABEL, slider: IDC_ROUGHNESS_SLIDER, value: IDC_ROUGHNESS_VALUE,
              string: IDS_ROUGHNESS_LABEL, field: |s| &mut s.roughness },
    Quality { label: IDC_BRIGHTNESS_LABEL, slider: IDC_BRIGHTNESS_SLIDER, value: IDC_BRIGHTNESS_VALUE,
              string: IDS_BRIGHTNESS_LABEL, field: |s| &mut s.brightness },
    Quality { label: IDC_BASS_LABEL, slider: IDC_BASS_SLIDER, value: IDC_BASS_VALUE,
              string: IDS_BASS_LABEL, field: |s| &mut s.bass },
    Quality { label: IDC_MID_LABEL, slider: IDC_MID_SLIDER, value: IDC_MID_VALUE,
              string: IDS_MID_LABEL, field: |s| &mut s.mid },
    Quality { label: IDC_TREBLE_LABEL, slider: IDC_TREBLE_SLIDER, value: IDC_TREBLE_VALUE,
              string: IDS_TREBLE_LABEL, field: |s| &mut s.treble },
];

/// Opens the voice quality dialog on the values in the order of `QUALITY`;
/// the edited values when the user pressed OK.
fn edit_voice_quality(parent: Window, values: [i32; 7]) -> Option<[i32; 7]> {
    let dialog = VoiceQuality { values: Cell::new(values), theme: Theme::of_windows() };
    (win32::run_dialog(IDD_VOICE_QUALITY_DIALOG, Some(parent), &dialog) == IDOK as isize).then(|| dialog.values.get())
}

struct VoiceQuality {
    values: Cell<[i32; 7]>,
    theme: Theme,
}

impl VoiceQuality {
    fn show_values(dialog: Window) {
        for quality in &QUALITY {
            let slider = dialog.item(quality.slider);
            let value = text::percent(slider.slider());
            dialog.item(quality.value).set_text(&value);
            slider.set_accessible_value(&value);
        }
    }
}

impl Dialog for VoiceQuality {
    fn event(&self, dialog: Window, event: Event) -> Reply {
        match event {
            Event::Init => {
                dialog.set_text(&win32::string(IDS_VOICE_QUALITY_TITLE));
                set_texts(
                    dialog,
                    &[
                        (IDC_VOICE_QUALITY_HELP, IDS_VOICE_QUALITY_HELP),
                        (IDC_VOICE_QUALITY_RESTORE, IDS_VOICE_QUALITY_RESTORE),
                        (IDOK, IDS_OK),
                        (IDCANCEL, IDS_CANCEL),
                    ],
                );
                for (quality, value) in QUALITY.iter().zip(self.values.get()) {
                    set_texts(dialog, &[(quality.label, quality.string)]);
                    let slider = dialog.item(quality.slider);
                    slider.set_slider_range(VOICE_QUALITY_MIN, VOICE_QUALITY_MAX);
                    slider.set_slider_ticks(10);
                    let (line, page) = Unit::Percent.steps();
                    slider.set_slider_steps(line, page);
                    slider.set_slider(value.clamp(VOICE_QUALITY_MIN, VOICE_QUALITY_MAX));
                }
                Self::show_values(dialog);
                self.theme.show(dialog);
                dialog.center_on_parent();
            }
            Event::Command { id: IDOK, .. } => {
                self.values.set(QUALITY.each_ref().map(|quality| dialog.item(quality.slider).slider()));
                dialog.end(IDOK);
            }
            Event::Command { id: IDCANCEL, .. } | Event::Close => dialog.end(IDCANCEL),
            // Every slider back to 50, the voice as it is
            Event::Command { id: IDC_VOICE_QUALITY_RESTORE, .. } => {
                for quality in &QUALITY {
                    dialog.item(quality.slider).set_slider(VOICE_QUALITY_DEFAULT);
                }
                Self::show_values(dialog);
            }
            Event::Scroll { .. } => Self::show_values(dialog),
            Event::Color { of, dc } => return self.theme.color(of, dc),
            Event::SettingChange => {
                self.theme.follow(dialog);
            }
            _ => return Reply::Unhandled,
        }
        Reply::Handled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(id: &str, language: Option<&str>, voice: Option<&str>) -> VoiceToken {
        VoiceToken { id: id.into(), language: language.map(Into::into), voice_id: voice.map(Into::into) }
    }

    #[test]
    fn the_test_button_speaks_through_zvonkos_token_of_its_language() {
        let tokens = [
            token("HKLM\\...\\Tokens\\Other", Some("sr"), None),
            token("HKLM\\...\\Tokens\\Laprdus_101_hr_josip", Some("hr"), Some("josip")),
            token("HKLM\\...\\Tokens\\Laprdus_100_hr_zvonko", Some("hr"), Some("zvonko")),
            token("HKLM\\...\\Tokens\\Laprdus_206_sr_stojan", Some("SR"), Some("stojan")),
            token("HKLM\\...\\Tokens\\LaprdusOld", None, None),
            token("HKLM\\...\\Tokens\\Laprdus_507_pl_stojan", Some("pl"), Some("stojan")),
            token("HKLM\\...\\Tokens\\Laprdus_500_pl_zvonko", Some("pl"), Some("zvonko")),
        ];
        assert_eq!(test_token(&tokens, "hr"), Some(2));
        assert_eq!(test_token(&tokens, "sr"), Some(3)); // a Laprdus token of the language
        assert_eq!(test_token(&tokens, "pl"), Some(6)); // Zvonko (Janusz) in Polish
        assert_eq!(test_token(&tokens, "sl"), Some(1)); // any Laprdus token
        assert_eq!(test_token(&tokens[..1], "sr"), None); // SAPI's default voice
    }

    /// Settings that cannot be read are told from the default ones, which OK would write
    /// over them (ISSUES.md I-289).
    #[test]
    fn a_file_with_a_slip_is_not_taken_for_the_defaults() {
        let directory = std::env::temp_dir().join(format!("laprdus-settings-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(UserConfig::SETTINGS);
        assert_eq!(read_settings(&path), Some(UserSettings::default())); // no settings yet
        let read = |content: &[u8]| {
            std::fs::write(&path, content).unwrap();
            read_settings(&path)
        };
        let settings = UserSettings { speed: 1.5, ..UserSettings::default() };
        assert_eq!(read(settings.to_json().as_bytes()), Some(settings.clone()));
        assert_eq!(read(b" \r\n"), Some(UserSettings::default()));
        // As the engine reads it: a byte order mark, a comma too many, a č of Windows-1250
        let json = "\u{FEFF}{\"version\": \"2.0\", \"speech\": {\"speed\": 1.5,},}";
        assert_eq!(read(json.as_bytes()), Some(settings.clone()));
        let lines = [&b"{\"version\": \"2.0\", \"note\": \"\xE8\", "[..], b"\"speech\": {\"speed\": 1.5}}"];
        assert_eq!(read(&lines.concat()), Some(settings));
        // A colon that is missing, UTF-16, and what is no settings at all
        assert_eq!(read(b"{\"version\": \"2.0\", \"speech\" {\"speed\": 1.5}}"), None);
        assert_eq!(read(&json.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>()), None);
        assert_eq!(read(b"[]"), None);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(read_settings(&directory), None); // it is there, and cannot be read
        std::fs::remove_dir(&directory).unwrap();
    }

    #[test]
    fn the_switch_of_letter_sounds_is_hidden_under_a_polish_interface() {
        for language in ["hr", "bs", "sr", "sl"] {
            assert!(letter_sounds_shown(language), "{language}");
        }
        assert!(!letter_sounds_shown("pl"));
    }

    #[test]
    fn the_top_rate_follows_rate_force_and_acceleration() {
        assert_eq!(top_wpm(1.0, false, 1.0), 350); // the host's 2.0x
        assert_eq!(top_wpm(1.0, true, 1.0), 175); // the Laprdus rate alone
        assert_eq!(top_wpm(1.0, false, 1.5), 525);
        assert_eq!(top_wpm(3.0, false, 1.0), 700); // the host's slider stops at 4.0x
        assert_eq!(top_wpm(4.0, true, 3.0), 1400); // the fastest rate, 8.0x
    }

    #[test]
    fn sliders_and_settings_agree() {
        let mut settings = UserSettings { speed: 1.5, volume: 0.29, ..UserSettings::default() };
        // Rate, pitch and acceleration: 50 is 1.0, 0 and 100 the ends
        assert_eq!((SLIDERS[0].get)(&settings), 65);
        assert_eq!((SLIDERS[1].get)(&settings), 50);
        assert_eq!((SLIDERS[2].get)(&settings), 50);
        assert_eq!((SLIDERS[4].get)(&settings), (0.29f32 * 100.0) as i32);
        assert_eq!((SLIDERS[5].get)(&settings), 50); // the volume boost: the level as it is
        let positions = [75, 100, 0, 0, 80, 90, 2000, 0, 150, 250, 20];
        assert_eq!(positions.len(), SLIDERS.len());
        for (slider, position) in SLIDERS.iter().zip(positions) {
            (slider.set)(&mut settings, position);
            assert_eq!((slider.get)(&settings), position);
        }
        assert!((settings.speed - 2.0).abs() < 1e-5, "{}", settings.speed);
        assert_eq!((settings.acceleration, settings.user_pitch), (3.0, 0.25));
        assert_eq!((settings.volume, settings.volume_boost), (0.8, 90));
        assert_eq!((settings.pauses.newline_pause_ms, settings.pauses.word_pause_ms), (150, 250));
        // 1 % and 10 %, 10 ms and 200 ms, the pause between words finer
        let steps: Vec<_> = SLIDERS.iter().filter(|s| s.unit == Unit::Milliseconds).map(Slider::steps).collect();
        assert_eq!(steps, [(10, 200), (10, 200), (10, 200), (5, 50)]);
        assert_eq!(SLIDERS[0].steps(), (1, 10));
        for check in &CHECKS {
            for on in [true, false] {
                (check.set)(&mut settings, on);
                assert_eq!((check.get)(&settings), on);
            }
        }
        assert_eq!(settings.spelling_mode, SpellingMode::LetterNames);
        assert_eq!(settings.number_mode, NumberMode::WholeNumbers);
    }
}
