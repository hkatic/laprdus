//! The user's settings and dictionaries on desktop systems: `settings.json`,
//! `user.json`, `spelling.json`, `emoji.json` and `accents.json`, and the
//! dictionaries of single languages (`user_sl.json`, `accents_hr.json`; since
//! 2026-12-01), in `%APPDATA%\Laprdus` (Windows) or `~/.config/Laprdus`.

use crate::dictionary::{Kind, language_file};
use crate::language::Language;
use crate::markup::HostLocks;
use crate::params::{
    ACCELERATION_DEFAULT, FORMANT_SPEED_MAX, FORMANT_SPEED_MIN, FORMANT_USER_PITCH_MAX, FORMANT_USER_PITCH_MIN,
    INFLECTION_LEVEL_DEFAULT, NumberMode, PauseSettings, SPELLING_SPEED_DEFAULT, SPELLING_SPEED_MAX,
    SPELLING_SPEED_MIN, SpellingMode, VOICE_QUALITY_DEFAULT, VOLUME_BOOST_CLEAN, VoiceParams,
};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What `settings.json` holds.
#[derive(Clone, Debug, PartialEq)]
pub struct UserSettings {
    pub speed: f32,
    pub user_pitch: f32,
    pub volume: f32,
    pub volume_boost: i32,
    pub inflection_level: f32,
    pub acceleration: f32,
    pub head_size: i32,
    pub breathiness: i32,
    pub roughness: i32,
    pub brightness: i32,
    pub bass: i32,
    pub mid: i32,
    pub treble: i32,
    pub emoji_enabled: bool,
    pub voice_tags: bool,
    pub number_mode: NumberMode,
    pub pauses: PauseSettings,
    pub spelling_mode: SpellingMode,
    pub spelling_speed: i32,
    /// The voice of the command-line program (empty = Zvonko); the language
    /// is the host's choice (CLI -L). SAPI5 takes both from its token.
    pub default_voice: String,
    /// The English a host gets that asks for English without saying which
    /// (`Language::resolve`): "en-US", "en-GB" or "en-AU"; empty = the
    /// system's region, else American. Read by the command-line program and
    /// the Speech Dispatcher module; the other platforms keep the choice in
    /// their own settings.
    pub english: String,
    // The force switches: use the Laprdus value instead of the host's.
    pub force_speed: bool,
    pub force_pitch: bool,
    pub force_volume: bool,
    /// Apply the user's dictionaries during synthesis.
    pub user_dictionaries_enabled: bool,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self::from_voice_params(&VoiceParams::default())
    }
}

impl UserSettings {
    /// The language a host's tag means for this user: English without a
    /// region is the English chosen here (`voice.english`), else that of the
    /// system's region, else American ([`Language::resolve`]).
    pub fn resolve_language(&self, tag: &str) -> Option<Language> {
        Language::resolve(tag, Language::parse(&self.english), Language::system_region().as_deref())
    }

    /// The voice character pitch is not a setting: the voice definition has it.
    pub fn to_voice_params(&self) -> VoiceParams {
        let mut params = VoiceParams {
            speed: self.speed,
            pitch: 1.0,
            user_pitch: self.user_pitch,
            volume: self.volume,
            volume_boost: self.volume_boost,
            inflection_level: self.inflection_level,
            acceleration: self.acceleration,
            emoji_enabled: self.emoji_enabled,
            voice_tags: self.voice_tags,
            number_mode: self.number_mode,
            pause_settings: self.pauses,
            spelling_mode: self.spelling_mode,
            spelling_speed: self.spelling_speed,
            head_size: self.head_size,
            breathiness: self.breathiness,
            roughness: self.roughness,
            brightness: self.brightness,
            bass: self.bass,
            mid: self.mid,
            treble: self.treble,
        };
        params.clamp();
        params
    }

    /// What the force switches keep an application's SSML from changing.
    pub fn host_locks(&self) -> HostLocks {
        HostLocks { rate: self.force_speed, pitch: self.force_pitch, volume: self.force_volume, language: false }
    }

    pub fn from_voice_params(params: &VoiceParams) -> Self {
        Self {
            speed: params.speed,
            user_pitch: params.user_pitch,
            volume: params.volume,
            volume_boost: params.volume_boost,
            inflection_level: params.inflection_level,
            acceleration: params.acceleration,
            head_size: params.head_size,
            breathiness: params.breathiness,
            roughness: params.roughness,
            brightness: params.brightness,
            bass: params.bass,
            mid: params.mid,
            treble: params.treble,
            emoji_enabled: params.emoji_enabled,
            voice_tags: params.voice_tags,
            number_mode: params.number_mode,
            pauses: params.pause_settings,
            spelling_mode: params.spelling_mode,
            spelling_speed: params.spelling_speed,
            default_voice: String::new(),
            english: String::new(),
            force_speed: false,
            force_pitch: false,
            force_volume: false,
            user_dictionaries_enabled: true,
        }
    }

    /// Reads the content of a `settings.json`; `None` when it is not JSON. A
    /// key that is missing keeps its default.
    pub fn parse(json: &str) -> Option<Self> {
        let file: Value =
            serde_json::from_str(json).or_else(|_| serde_json::from_str(&without_trailing_commas(json))).ok()?;
        let at = |section: &str, key: &str| file.get(section).and_then(|section| section.get(key));
        let number =
            |section, key, default: f32| at(section, key).and_then(Value::as_f64).map_or(default, |n| n as f32);
        let flag = |section, key, default| at(section, key).and_then(Value::as_bool).unwrap_or(default);
        let text = |section, key| at(section, key).and_then(Value::as_str).unwrap_or_default();
        let quality = |key| number("speech", key, VOICE_QUALITY_DEFAULT as f32).round() as i32;
        let pause = |key, default: u32| (number("pauses", key, default as f32) as u32).min(PauseSettings::MAX_MS);

        let mut settings = Self {
            default_voice: text("voice", "default").to_owned(),
            english: Language::parse(text("voice", "english"))
                .filter(|language| language.is_english())
                .map_or_else(String::new, |language| language.code().to_owned()),
            speed: number("speech", "speed", 1.0).clamp(FORMANT_SPEED_MIN, FORMANT_SPEED_MAX),
            user_pitch: number("speech", "pitch", 1.0).clamp(FORMANT_USER_PITCH_MIN, FORMANT_USER_PITCH_MAX),
            volume: number("speech", "volume", 1.0).clamp(0.0, 1.0),
            // A position of 0-100 since 2026-12-31; a file from before has the
            // switch it was, and on is the position that sounds the same.
            volume_boost: match at("speech", "volume_boost") {
                Some(Value::Bool(true)) => VOLUME_BOOST_CLEAN,
                _ => quality("volume_boost"),
            },
            inflection_level: number("speech", "inflection_level", INFLECTION_LEVEL_DEFAULT),
            acceleration: number("speech", "acceleration", ACCELERATION_DEFAULT),
            // Voice quality (November 2026); a file without the keys keeps the voice as it is.
            head_size: quality("head_size"),
            breathiness: quality("breathiness"),
            roughness: quality("roughness"),
            brightness: quality("brightness"),
            // Bass and treble (2026-12-01), midrange (2026-12-02); a file
            // without them, 50: as it is.
            bass: quality("bass"),
            mid: quality("mid"),
            treble: quality("treble"),
            emoji_enabled: flag("speech", "emoji", false),
            voice_tags: flag("speech", "voice_tags", false),
            number_mode: if text("numbers", "mode") == "digits" {
                NumberMode::DigitByDigit
            } else {
                NumberMode::WholeNumbers
            },
            pauses: PauseSettings {
                sentence_pause_ms: pause("sentence", 100),
                comma_pause_ms: pause("comma", 100),
                newline_pause_ms: pause("newline", 100),
                spelling_pause_ms: pause("spelling", 200),
                word_pause_ms: pause("words", 0),
            },
            spelling_speed: (number("spelling", "speed", SPELLING_SPEED_DEFAULT as f32) as i32)
                .clamp(SPELLING_SPEED_MIN, SPELLING_SPEED_MAX),
            // Only an explicit "names" turns the sounds off.
            spelling_mode: if text("spelling", "mode") == "names" {
                SpellingMode::LetterNames
            } else {
                SpellingMode::LetterSounds
            },
            force_speed: flag("force", "speed", false),
            force_pitch: flag("force", "pitch", false),
            force_volume: flag("force", "volume", false),
            user_dictionaries_enabled: flag("dictionaries", "user_enabled", true),
        };

        // A file of version 1.0 (written before the inflection level existed)
        // meant something else by its speed and pitch: they were ignored
        // unless forced, while now they scale the host's rate and pitch, so
        // unforced ones go back to normal instead of changing the rate after
        // the upgrade. Its "inflection" switch controlled a different effect
        // (a pitch jump at the punctuation) and is not read: the inflection
        // level starts at its default, the natural melody. A file that only
        // leaves the inflection level out, written by hand, is none of that
        // version, and its speed and pitch count (ISSUES.md I-234).
        let is_of_version_1 = match file.get("version").and_then(Value::as_str) {
            Some(version) => version.starts_with('1'),
            None => at("speech", "inflection").is_some(),
        };
        if is_of_version_1 && at("speech", "inflection_level").is_none() {
            if !settings.force_speed {
                settings.speed = 1.0;
            }
            if !settings.force_pitch {
                settings.user_pitch = 1.0;
            }
        }
        Some(settings)
    }

    /// The content of `settings.json` for these settings, with its help
    /// section.
    pub fn to_json(&self) -> String {
        let text = |value: &str| Value::from(value).to_string();
        let words = |digits| if digits { "\"digits\"" } else { "\"words\"" };
        let values: [(&str, String); 27] = [
            ("{user_enabled}", self.user_dictionaries_enabled.to_string()),
            ("{speed}", self.speed.to_string()),
            ("{pitch}", self.user_pitch.to_string()),
            ("{volume}", self.volume.to_string()),
            ("{volume_boost}", self.volume_boost.to_string()),
            ("{inflection_level}", self.inflection_level.to_string()),
            ("{acceleration}", self.acceleration.to_string()),
            ("{head_size}", self.head_size.to_string()),
            ("{breathiness}", self.breathiness.to_string()),
            ("{roughness}", self.roughness.to_string()),
            ("{brightness}", self.brightness.to_string()),
            ("{bass}", self.bass.to_string()),
            ("{mid}", self.mid.to_string()),
            ("{treble}", self.treble.to_string()),
            ("{emoji}", self.emoji_enabled.to_string()),
            ("{voice_tags}", self.voice_tags.to_string()),
            ("{number_mode}", words(self.number_mode == NumberMode::DigitByDigit).to_owned()),
            ("{sentence}", self.pauses.sentence_pause_ms.to_string()),
            ("{comma}", self.pauses.comma_pause_ms.to_string()),
            ("{newline}", self.pauses.newline_pause_ms.to_string()),
            ("{spelling_pause}", self.pauses.spelling_pause_ms.to_string()),
            ("{word_pause}", self.pauses.word_pause_ms.to_string()),
            ("{spelling_speed}", self.spelling_speed.to_string()),
            (
                "{spelling_mode}",
                text(if self.spelling_mode == SpellingMode::LetterSounds { "sounds" } else { "names" }),
            ),
            ("{force_speed}", self.force_speed.to_string()),
            ("{force_pitch}", self.force_pitch.to_string()),
            ("{force_volume}", self.force_volume.to_string()),
        ];
        let json = values.iter().fold(SETTINGS_TEMPLATE.to_owned(), |json, (key, value)| json.replace(key, value));
        // Last, so that nothing in a voice id is taken for a placeholder.
        json.replace("{english}", &text(&self.english)).replace("{voice}", &text(&self.default_voice))
    }
}

/// JSON without the commas a hand edit leaves before a closing brace or
/// bracket, the usual way a settings file stops being JSON (and a
/// dictionary: `dictionary::parse()`).
pub(crate) fn without_trailing_commas(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    let (mut in_string, mut escaped) = (false, false);
    for (at, c) in json.char_indices() {
        if in_string {
            in_string = escaped || c != '"';
            escaped = !escaped && c == '\\';
        } else if c == '"' {
            in_string = true;
        } else if c == ',' && json[at + 1..].trim_start().starts_with(['}', ']']) {
            continue;
        }
        out.push(c);
    }
    out
}

const SETTINGS_TEMPLATE: &str = r#"{
    "version": "2.0",
    "description": "LaprdusTTS user settings",

    "_help": {
        "voice.default": "Voice ID: zvonko (default), stojan, mirsad, josip, detence, baba, djedo, or a singing preset orguljas, dalmacija_klapa, trubac, harmonikas, sevdalija, sazlija, lika_velebit, solunac, sarajevo_bembasa, becarac. A voice speaks the languages it is named in (laprdus -l); the language comes from the host (SAPI5 voice token, NVDA language setting, CLI -L)",
        "voice.english": "The English spoken when a program asks for English without a region: en-US (General American), en-GB (Standard Southern British) or en-AU (General Australian). Empty: the region of the system, else en-US. Used by the command-line program (-L en) and Speech Dispatcher",
        "speech.speed": "Speech rate from 0.5 (slow) to 2.0 (fast), default 1.0; formant voices accept 0.25 to 4.0",
        "speech.pitch": "Voice pitch from 0.5 (low) to 2.0 (high), default 1.0; formant voices accept 0.25 to 4.0",
        "speech.volume": "Volume from 0.0 (silent) to 1.0 (full), default 1.0",
        "speech.volume_boost": "Louder or quieter speech: 0 (-12 dB) to 100 (the loudest, which distorts), default 50 = the level as it is; 75 is the loudest without distortion, for noisy places and a phone's earpiece (true and false of earlier versions are 75 and 50)",
        "speech.inflection_level": "Size of the pitch movements: 0.0 (monotone) to 1.0 (maximum), default 0.5",
        "speech.acceleration": "Rate multiplier from 0.5 to 3.0, default 1.0 (2.0 doubles the rate the rate slider reaches)",
        "speech.head_size": "Voice quality: length of the vocal tract, 0 (40 % longer, formants x0.71) to 100 (30 % shorter, formants x1.4), default 50 = the voice as it is",
        "speech.breathiness": "Voice quality: breath in the formant voices, 0 (a pressed, hard voice without breath) to 100 (a whisper), default 50 = the voice as it is",
        "speech.roughness": "Voice quality: jitter and shimmer of the formant voices, 0 (none, and no slow drift of the pitch: a perfectly steady voice) to 100 (eight times the voice's own), above 50 also a rasp (every second cycle shorter and weaker), default 50",
        "speech.brightness": "Voice quality: tone of the whole sound, 0 (dull, with softer s and sh) to 100 (sharp), default 50 = the voice as it is",
        "speech.bass": "Bass: the low frequencies (below 200 Hz), 0 (-12 dB) to 100 (+12 dB), default 50 = the sound as it is",
        "speech.mid": "Midrange: the middle frequencies (around 1 kHz, from 500 Hz to 2 kHz), 0 (-12 dB) to 100 (+12 dB), default 50 = the sound as it is",
        "speech.treble": "Treble: the high frequencies (above 4 kHz), 0 (-12 dB) to 100 (+12 dB), default 50 = the sound as it is",
        "speech.emoji": "Convert emoji to spoken text descriptions (true/false)",
        "speech.voice_tags": "Follow voice tags written in the text with a backquote, with codes such as vs75 (rate) and vb60 (pitch) (true/false, default false)",
        "numbers.mode": "Number reading: 'words' (twenty-three) or 'digits' (two-three)",
        "pauses.sentence": "Pause after sentences (. ! ?) in milliseconds, 0-2000",
        "pauses.comma": "Pause after commas in milliseconds, 0-2000",
        "pauses.newline": "Pause at newlines in milliseconds, 0-2000",
        "pauses.spelling": "Pause between spelled characters in milliseconds, 0-2000",
        "pauses.words": "Pause between words in milliseconds, 0-2000, default 0 (none is added)",
        "spelling.speed": "Lower values add longer pauses after each character. Characters always use the normal speech rate. 100% adds no extra pause; default 50%.",
        "spelling.mode": "How letters are spelled: 'sounds' (the sound of each letter; default) or 'names' (be, ce, de)",
        "force.speed": "Use Laprdus speed setting instead of system/SAPI5 (true/false)",
        "force.pitch": "Use Laprdus pitch setting instead of system/SAPI5 (true/false)",
        "force.volume": "Use Laprdus volume setting instead of system/SAPI5 (true/false)",
        "dictionaries.user_enabled": "Apply user dictionaries (user.json, spelling.json, emoji.json, accents.json, and those of one language: user_hr.json, accents_sl.json ...) during synthesis (true/false)"
    },

    "voice": {
        "default": {voice},
        "english": {english}
    },

    "speech": {
        "speed": {speed},
        "pitch": {pitch},
        "volume": {volume},
        "volume_boost": {volume_boost},
        "inflection_level": {inflection_level},
        "acceleration": {acceleration},
        "head_size": {head_size},
        "breathiness": {breathiness},
        "roughness": {roughness},
        "brightness": {brightness},
        "bass": {bass},
        "mid": {mid},
        "treble": {treble},
        "emoji": {emoji},
        "voice_tags": {voice_tags}
    },

    "numbers": {
        "mode": {number_mode}
    },

    "pauses": {
        "sentence": {sentence},
        "comma": {comma},
        "newline": {newline},
        "spelling": {spelling_pause},
        "words": {word_pause}
    },

    "spelling": {
        "speed": {spelling_speed},
        "mode": {spelling_mode}
    },

    "force": {
        "speed": {force_speed},
        "pitch": {force_pitch},
        "volume": {force_volume}
    },

    "dictionaries": {
        "user_enabled": {user_enabled}
    }
}
"#;

/// The configuration directory and the settings read from it.
#[derive(Clone, Debug, Default)]
pub struct UserConfig {
    dir: Option<PathBuf>,
    pub settings: UserSettings,
}

impl UserConfig {
    pub const SETTINGS: &'static str = "settings.json";
    pub const DICTIONARY: &'static str = "user.json";
    pub const SPELLING: &'static str = "spelling.json";
    pub const EMOJI: &'static str = "emoji.json";
    pub const ACCENTS: &'static str = "accents.json";
    /// The settings and the dictionaries for every language; each
    /// dictionary may also have files of single languages
    /// ([`dictionary_files`](Self::dictionary_files)).
    pub const FILES: [&'static str; 5] = [Self::SETTINGS, Self::DICTIONARY, Self::SPELLING, Self::EMOJI, Self::ACCENTS];

    /// The names of every dictionary file the engine reads from the
    /// configuration directory: each kind for every language and for each
    /// language (`user.json`, `user_hr.json` ... `accents_sl.json`).
    pub fn dictionary_files() -> Vec<String> {
        Kind::ALL
            .into_iter()
            .flat_map(|kind| {
                std::iter::once(None)
                    .chain(Language::DICTIONARIES.map(Some))
                    .map(move |language| language_file(kind.user_file(), language))
            })
            .collect()
    }

    /// `settings.json` and every dictionary file, in the order of
    /// [`modified_times`](Self::modified_times).
    pub fn files() -> Vec<String> {
        std::iter::once(Self::SETTINGS.to_owned()).chain(Self::dictionary_files()).collect()
    }

    pub fn new() -> Self {
        Self { dir: Self::directory(), settings: UserSettings::default() }
    }

    /// The configuration of another directory than the system's.
    pub fn in_directory(dir: impl Into<PathBuf>) -> Self {
        Self { dir: Some(dir.into()), settings: UserSettings::default() }
    }

    /// When each of [`files`](Self::files) was last changed; `None` for one
    /// that is not there. A host compares them to see that the user changed
    /// the settings or a dictionary, or added or removed one.
    pub fn modified_times(&self) -> Vec<Option<SystemTime>> {
        Self::files()
            .iter()
            .map(|name| {
                let path = self.path(name)?;
                std::fs::metadata(path).and_then(|file| file.modified()).ok()
            })
            .collect()
    }

    /// The configuration directory of the system: `%APPDATA%\Laprdus` on
    /// Windows, else `$XDG_CONFIG_HOME/Laprdus` or `~/.config/Laprdus`.
    pub fn directory() -> Option<PathBuf> {
        let variable = |name| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
        let base = if cfg!(windows) {
            variable("APPDATA")
        } else {
            variable("XDG_CONFIG_HOME").or_else(|| Some(std::env::home_dir()?.join(".config")))
        };
        Some(base?.join("Laprdus"))
    }

    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// The path of a file in the configuration directory.
    pub fn path(&self, file_name: &str) -> Option<PathBuf> {
        Some(self.dir.as_ref()?.join(file_name))
    }

    pub fn exists(&self, file_name: &str) -> bool {
        self.path(file_name).is_some_and(|path| path.exists())
    }

    fn ensure_directory(&self) -> Option<&Path> {
        self.dir.as_deref().filter(|dir| std::fs::create_dir_all(dir).is_ok())
    }

    /// Reads `settings.json`, writing one with the defaults when there is
    /// none. Without a usable directory the defaults stay. False only when
    /// a default file could not be written.
    ///
    /// **A file that is there is never written by a reading** (I-68): one
    /// that cannot be read (saved as UTF-16, locked by another program), one
    /// that is empty and one that is not a JSON object keep their content,
    /// and the defaults are used. Until 2026-12-15, as in version 1.0, each
    /// of those was written over with the defaults: the user's settings were
    /// gone, and a reading at the moment another program had emptied the
    /// file to write it anew wrote the defaults into that program's file.
    /// Text that is not UTF-8 costs the characters that are not (a file
    /// saved in a Windows code page keeps every setting: their names and
    /// values are ASCII).
    pub fn load_settings(&mut self) -> bool {
        let Some(path) = self.ensure_directory().map(|dir| dir.join(Self::SETTINGS)) else { return true };
        self.settings = UserSettings::default();
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return self.save_settings(),
            Err(_) => return true,
        };
        let content = String::from_utf8_lossy(&bytes);
        let content = content.trim_start_matches('\u{FEFF}');
        if content.trim_start().starts_with('{') {
            // A file that only looks like JSON: the defaults.
            self.settings = UserSettings::parse(content).unwrap_or_default();
        }
        true
    }

    /// Writes `settings.json` ([`write_file`]).
    pub fn save_settings(&self) -> bool {
        self.ensure_directory()
            .is_some_and(|dir| write_file(&dir.join(Self::SETTINGS), &self.settings.to_json()).is_ok())
    }
}

/// Writes a file of the configuration directory so that a program that reads
/// it meanwhile finds the old content or the new: the text goes into a file
/// next to it, which then takes its name.
///
/// Until 2026-12-24 (I-112) the file was emptied and written anew, and a voice
/// that read it in between spoke with the default settings, or without the
/// user's dictionary.
///
/// A file that cannot be replaced so is written in place as before: one that
/// another program holds open (on Windows that forbids the renaming, not the
/// writing) for longer than a tenth of a second, and one in a folder where no
/// file can be made.
pub fn write_file(path: &Path, content: &str) -> std::io::Result<()> {
    // A link stays a link: what it leads to is written
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let access = std::fs::metadata(&target).ok().map(|file| file.permissions());
    // A renaming would replace a file that may not be written to
    if access.as_ref().is_some_and(|access| access.readonly()) {
        return std::fs::write(&target, content);
    }
    let mut name = target.file_name().unwrap_or_default().to_owned();
    // (no .json at the end: the NVDA driver watches those)
    name.push(format!(".{}.tmp", std::process::id()));
    let temporary = target.with_file_name(name);
    let written = std::fs::write(&temporary, content)
        .and_then(|()| access.map_or(Ok(()), |access| std::fs::set_permissions(&temporary, access)))
        .and_then(|()| {
            // Whoever reads it now is soon done
            let mut renamed = std::fs::rename(&temporary, &target);
            for _ in 0..10 {
                if renamed.is_ok() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
                renamed = std::fs::rename(&temporary, &target);
            }
            renamed
        });
    written.or_else(|_| {
        let _ = std::fs::remove_file(&temporary);
        std::fs::write(&target, content)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With the tags on, a screen reader carries out a tag in the text it
    /// reads: the comments of the file must name them without the backquote.
    #[test]
    fn the_comments_of_the_file_hold_no_voice_tag() {
        assert!(!crate::markup::tags::has_tag(&UserSettings::default().to_json()));
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let settings = UserSettings {
            default_voice: "djedo".into(),
            english: "en-AU".into(),
            speed: 1.5,
            user_pitch: 0.75,
            volume_boost: 80,
            voice_tags: true,
            head_size: 70,
            bass: 20,
            mid: 35,
            treble: 85,
            number_mode: NumberMode::DigitByDigit,
            spelling_mode: SpellingMode::LetterNames,
            spelling_speed: 20,
            force_pitch: true,
            user_dictionaries_enabled: false,
            pauses: PauseSettings {
                sentence_pause_ms: 250,
                comma_pause_ms: 40,
                newline_pause_ms: 0,
                spelling_pause_ms: 300,
                word_pause_ms: 80,
            },
            ..UserSettings::default()
        };
        assert_eq!(UserSettings::parse(&settings.to_json()), Some(settings));
        assert_eq!(UserSettings::parse(&UserSettings::default().to_json()), Some(UserSettings::default()));
    }

    /// Until 2026-12-31 the volume boost was a switch.
    #[test]
    fn the_volume_boost_is_read_as_a_position_or_as_the_switch_it_was() {
        for (value, expected) in
            [("true", 75), ("false", 50), ("0", 0), ("62", 62), ("62.4", 62), ("\"true\"", 50), ("null", 50)]
        {
            let json =
                format!(r#"{{"version": "2.0", "speech": {{"inflection_level": 0.5, "volume_boost": {value}}}}}"#);
            assert_eq!(UserSettings::parse(&json).expect("JSON").volume_boost, expected, "{value}");
        }
        assert_eq!(UserSettings::parse("{}").expect("JSON").volume_boost, 50);
        let config = UserSettings { volume_boost: 30, ..UserSettings::default() };
        assert!(config.to_json().contains("\"volume_boost\": 30,"));
    }

    #[test]
    fn a_file_of_version_1_keeps_the_hosts_rate() {
        let old = r#"{"version": "1.0", "speech": {"speed": 1.8, "pitch": 1.3, "inflection": false},
                      "pauses": {"comma": 5000,}, "force": {"speed": true}, }"#;
        let settings = UserSettings::parse(old).unwrap();
        assert_eq!(
            (settings.speed, settings.user_pitch, settings.inflection_level),
            (1.8, 1.0, INFLECTION_LEVEL_DEFAULT)
        );
        assert_eq!(settings.pauses.comma_pause_ms, 2000);
        assert_eq!(UserSettings::parse("no json"), None);
        // One without a version that has the old switch is of that version too
        let old = UserSettings::parse(r#"{"speech": {"speed": 1.8, "inflection": true}}"#).unwrap();
        assert_eq!(old.speed, 1.0);
    }

    /// A file of this version that leaves the inflection level out, as one written by hand
    /// does, keeps its speed and pitch (I-234).
    #[test]
    fn a_file_without_the_inflection_level_keeps_its_speed() {
        for file in [
            r#"{"version": "2.0", "speech": {"speed": 1.8, "pitch": 1.3}}"#,
            r#"{"speech": {"speed": 1.8, "pitch": 1.3}}"#,
        ] {
            let settings = UserSettings::parse(file).unwrap();
            assert_eq!((settings.speed, settings.user_pitch), (1.8, 1.3), "{file}");
        }
    }

    /// Whoever reads the file while it is saved finds the old settings or the
    /// new, never an empty file (I-112), and nothing is left beside it.
    #[test]
    fn a_reading_during_a_save_finds_whole_settings() {
        let dir = std::env::temp_dir().join(format!("laprdus-config-saved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut config = UserConfig::in_directory(&dir);
        config.settings.speed = 1.5;
        assert!(config.save_settings());
        let path = dir.join(UserConfig::SETTINGS);

        let done = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|scope| {
            let reader = scope.spawn(|| {
                let mut torn = 0;
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    // (a file that is being replaced may refuse to be opened)
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        torn += usize::from(UserSettings::parse(&text).is_none_or(|settings| settings.speed < 1.5));
                    }
                }
                torn
            });
            for step in 0..300 {
                config.settings.speed = 1.5 + step as f32 / 1000.0;
                assert!(config.save_settings());
            }
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            assert_eq!(reader.join().expect("the reader"), 0);
        });
        let names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|file| file.unwrap().file_name()).collect();
        assert_eq!(names, [UserConfig::SETTINGS]);

        // A file that may not be written to is left as it is
        let access = |readonly| {
            let mut access = std::fs::metadata(&path).unwrap().permissions();
            access.set_readonly(readonly);
            std::fs::set_permissions(&path, access).unwrap();
        };
        let before = std::fs::read(&path).unwrap();
        access(true);
        config.settings.speed = 3.0;
        let saved = config.save_settings();
        access(false);
        // (an administrator of a Unix system writes to any file)
        assert_eq!(std::fs::read(&path).unwrap() != before, saved);
        assert!(!saved || cfg!(unix));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A reading writes `settings.json` only when there is none (I-68).
    /// Until 2026-12-15 a file that could not be read as UTF-8, an empty one
    /// and one that was no JSON object were written over with the defaults.
    #[test]
    fn a_settings_file_that_is_there_is_never_written_by_a_reading() {
        let dir = std::env::temp_dir().join(format!("laprdus-config-kept-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a configuration directory");
        let path = dir.join(UserConfig::SETTINGS);
        let load = |bytes: &[u8]| {
            std::fs::write(&path, bytes).expect("settings.json");
            let mut config = UserConfig::in_directory(&dir);
            assert!(config.load_settings());
            assert!(std::fs::read(&path).expect("settings.json") == bytes, "the file is as it was");
            config.settings
        };

        // Saved in a Windows code page (š of Windows-1250 is the byte 9A,
        // which is no UTF-8): the settings are read
        let mut ansi = br#"{"description": "moje postavke, na"#.to_vec();
        ansi.push(0x9A);
        ansi.extend_from_slice(br#"e", "speech": {"speed": 1.5, "inflection_level": 0.5}, "force": {"pitch": true}}"#);
        let settings = load(&ansi);
        assert_eq!((settings.speed, settings.force_pitch), (1.5, true));
        // With a byte order mark, as Windows editors write it
        let settings = load("\u{FEFF}{\"force\": {\"volume\": true}}".as_bytes());
        assert!(settings.force_volume);

        // UTF-16, Notepad's "Unicode": not read, and kept
        let utf16: Vec<u8> =
            "\u{FEFF}{\"force\": {\"speed\": true}}".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(load(&utf16), UserSettings::default());
        // Empty (as while another program writes it anew), no object, and
        // one that only looks like JSON
        for content in ["", " \r\n", "[]", "postavke", r#"{"speech": {"speed": 1.5"#] {
            assert_eq!(load(content.as_bytes()), UserSettings::default(), "{content}");
        }

        // A file that cannot be opened (an administrator opens every file)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let content = r#"{"force": {"speed": true}}"#;
            std::fs::write(&path, content).expect("settings.json");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).expect("no access");
            let mut config = UserConfig::in_directory(&dir);
            if std::fs::read(&path).is_err() {
                assert!(config.load_settings());
                assert_eq!(config.settings, UserSettings::default());
            }
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("access");
            assert_eq!(std::fs::read_to_string(&path).expect("settings.json"), content);
        }

        // No file: one with the defaults is written, as before
        std::fs::remove_file(&path).expect("settings.json removed");
        let mut config = UserConfig::in_directory(&dir);
        assert!(config.load_settings());
        assert_eq!(config.settings, UserSettings::default());
        assert_eq!(std::fs::read_to_string(&path).expect("settings.json"), UserSettings::default().to_json());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
