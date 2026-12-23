//! Markup in a text: SSML, and the voice tags written with a backquote.
//!
//! Both change how a part of a text is spoken: its rate, pitch, volume,
//! emphasis, language or voice, a pause, a word spelled. [`ssml`] and [`tags`]
//! turn a text into [`Piece`]s, each with its [`Style`]; `Engine` speaks them
//! one after another and has the user's own settings again when it is done.
//!
//! SSML needs nothing switched on: a text that is a whole `<speak>` document
//! is one ([`ssml::is_document`]), and a host that knows what its text is says
//! so ([`Markup`]). The tags are the user's choice
//! (`VoiceParams::voice_tags`), off until switched on. A text without either
//! never comes here.

pub mod passage;
pub mod ssml;
pub mod tags;

#[cfg(test)]
mod tests;

use crate::language::Language;
use crate::params::{
    FORMANT_SPEED_MAX, FORMANT_SPEED_MIN, FORMANT_USER_PITCH_MAX, FORMANT_USER_PITCH_MIN, VoiceParams, slider_value,
};
use crate::voice::Voice;

/// What a host knows about a text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Markup {
    /// Nothing: a text that is a whole `<speak>` document is SSML, any other
    /// is read as it is written.
    #[default]
    Auto,
    /// Plain text, whatever it looks like: a screen reader's text, which may
    /// be the source of a document the user is reading.
    Plain,
    /// SSML, whole or not, wrapped by the host around the user's text: a line
    /// break in it is the text's own.
    Ssml,
}

/// How a text is to be taken ([`Engine::synthesize_with`]).
///
/// [`Engine::synthesize_with`]: crate::engine::Engine::synthesize_with
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextOptions {
    pub markup: Markup,
    /// The text goes on the utterance of the call before it, which the host
    /// had to send in parts: the voice tags of that call still hold.
    pub continues: bool,
}

impl TextOptions {
    pub fn new(markup: Markup) -> Self {
        Self { markup, ..Self::default() }
    }
}

/// The values of the application's that the user's settings overrule (the
/// "Force" switches): SSML does not change them. A voice tag does, since the
/// user switched the tags on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HostLocks {
    pub rate: bool,
    pub pitch: bool,
    pub volume: bool,
    pub language: bool,
}

/// How much a word stands out, from the least to the most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Emphasis {
    /// Less than the words around it, and quicker.
    Reduced,
    /// Without an accent that stands out.
    Flat,
    #[default]
    Normal,
    Moderate,
    Strong,
    Strongest,
}

impl Emphasis {
    /// Factors of the rate, the pitch, the size of the pitch movements and
    /// the volume. An emphasized word is slower, higher and moves more; it is
    /// not louder, so that no text is louder than the user's volume.
    fn factors(self) -> [f32; 4] {
        match self {
            Self::Reduced => [1.12, 0.97, 0.6, 0.85],
            Self::Flat => [1.0, 1.0, 0.6, 1.0],
            Self::Normal => [1.0, 1.0, 1.0, 1.0],
            Self::Moderate => [0.92, 1.04, 1.3, 1.0],
            Self::Strong => [0.84, 1.08, 1.6, 1.0],
            Self::Strongest => [0.76, 1.12, 2.0, 1.0],
        }
    }
}

/// What of a text is read character by character.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spelling {
    #[default]
    None,
    /// Its letters and digits.
    LettersAndDigits,
    /// Everything.
    Characters,
}

/// The settings voice tags have given, as positions of the sliders (0-100):
/// they replace the user's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sliders {
    pub rate: Option<i32>,
    pub pitch: Option<i32>,
    pub inflection: Option<i32>,
    /// A share of the user's volume.
    pub volume: Option<i32>,
    pub head_size: Option<i32>,
    pub roughness: Option<i32>,
    pub breathiness: Option<i32>,
}

/// How a part of a text is spoken. The default is the user's own settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    // SSML's: factors of the settings.
    pub rate: f32,
    pub pitch: f32,
    /// Of the pitch movements.
    pub range: f32,
    /// 0.0 - 1.0
    pub volume: f32,
    pub emphasis: Emphasis,
    pub sliders: Sliders,
    /// `None`: the language the host chose.
    pub language: Option<Language>,
    /// `None`: the voice in use.
    pub voice: Option<&'static Voice>,
    /// Numbers digit by digit.
    pub digits: bool,
    pub spelling: Spelling,
}

impl Default for Style {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Style {
    /// The user's own settings, voice and language.
    pub const DEFAULT: Self = Self {
        rate: 1.0,
        pitch: 1.0,
        range: 1.0,
        volume: 1.0,
        emphasis: Emphasis::Normal,
        sliders: Sliders {
            rate: None,
            pitch: None,
            inflection: None,
            volume: None,
            head_size: None,
            roughness: None,
            breathiness: None,
        },
        language: None,
        voice: None,
        digits: false,
        spelling: Spelling::None,
    };

    /// The settings a part in this style is spoken with, from the user's.
    /// The default style leaves them exactly as they are.
    pub fn apply(&self, params: &VoiceParams) -> VoiceParams {
        if *self == Self::DEFAULT {
            return *params;
        }
        let mut params = *params;
        let set = &self.sliders;
        if let Some(rate) = set.rate {
            params.speed = slider_value(rate as f32, FORMANT_SPEED_MIN, FORMANT_SPEED_MAX);
        }
        if let Some(pitch) = set.pitch {
            params.user_pitch = slider_value(pitch as f32, FORMANT_USER_PITCH_MIN, FORMANT_USER_PITCH_MAX);
        }
        if let Some(inflection) = set.inflection {
            params.inflection_level = inflection as f32 / 100.0;
        }
        if let Some(volume) = set.volume {
            params.volume *= volume as f32 / 100.0;
        }
        for (value, slider) in [
            (&mut params.head_size, set.head_size),
            (&mut params.roughness, set.roughness),
            (&mut params.breathiness, set.breathiness),
        ] {
            *value = slider.unwrap_or(*value);
        }
        let [rate, pitch, range, volume] = self.emphasis.factors();
        params.speed *= self.rate * rate;
        params.user_pitch *= self.pitch * pitch;
        params.inflection_level *= self.range * range;
        params.volume *= self.volume * volume;
        params.clamp();
        params
    }

    /// Whether a text goes on in this style without a new start: the same
    /// voice, language and way of reading. Everything else may change inside
    /// a sentence; what is spelled has no sentence, so there nothing may.
    pub fn goes_on(&self, other: &Self) -> bool {
        self.voice == other.voice
            && self.language == other.language
            && self.digits == other.digits
            && self.spelling == other.spelling
            && (self.spelling == Spelling::None || self == other)
    }
}

/// A part of a text with markup, in the order it is heard.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text {
        text: String,
        style: Style,
    },
    /// Silence of this length (ms).
    Pause(u32),
    /// Two texts that are phrases of their own follow each other, with no
    /// pause between them in the markup.
    Boundary,
}

/// The longest pause one element or tag may ask for (ms).
pub const LONGEST_PAUSE_MS: u32 = 10_000;

/// Text with its character references read, in one pass: the five named ones
/// of XML and the numeric ones (`&#269;`, `&#x161;`). Anything else is left as
/// it is written, and `&amp;lt;` is `&lt;`. Apple's `SSMLParser` reads them
/// the same way.
pub fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match entity(rest) {
            Some((character, length)) => {
                out.push(character);
                rest = &rest[length..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The character of the reference `text` begins with, and its length.
fn entity(text: &str) -> Option<(char, usize)> {
    let end = text.char_indices().take(12).find(|&(_, c)| c == ';')?.0;
    let character = match &text[1..end] {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        name => {
            let number = name.strip_prefix('#')?;
            let value = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(value).filter(|&c| c != '\0')?
        }
    };
    Some((character, end + 1))
}

/// A date written in the order `format` gives (`mdy`, `dmy`, `ymd`, `dm`,
/// `md`, `my`, `ym`; `yyyymmdd` too) as the engine's languages write it, day,
/// month, year with periods, which the number reader reads as a date. A period
/// after the year is only there where the text has one: before a capital
/// letter it would end the sentence. `None` for a text that is not such a
/// date: it is read as it is written. So is every text when the format names
/// a part twice with another between them (`ymy`, `dmd`), which is no order:
/// until 2026-12-23 the first of the two was taken, and `ymy` cut eight
/// digits as ten, a panic that cost the whole utterance.
pub fn date_text(text: &str, format: &str) -> Option<String> {
    let mut order: Vec<char> = format.chars().map(|c| c.to_ascii_lowercase()).filter(|c| "dmy".contains(*c)).collect();
    order.dedup();
    if (1..order.len()).any(|at| order[..at].contains(&order[at])) {
        return None;
    }
    if text.chars().any(char::is_alphabetic) {
        return None; // a month by its name
    }
    let mut fields: Vec<&str> = text.split(|c: char| !c.is_ascii_digit()).filter(|field| !field.is_empty()).collect();
    if let [whole] = fields[..]
        && whole.len() == 8
        && order.len() == 3
    {
        // 20261225, 25122026: three different parts are eight digits
        let mut rest = whole;
        fields.clear();
        for part in &order {
            let (field, after) = rest.split_at_checked(if *part == 'y' { 4 } else { 2 })?;
            fields.push(field);
            rest = after;
        }
    }
    if fields.len() != order.len() {
        return None;
    }
    let field = |wanted: char| {
        let field = fields[order.iter().position(|&c| c == wanted)?];
        field.parse::<u32>().ok().filter(|_| field.len() <= 4)
    };
    match (field('d'), field('m'), field('y')) {
        (Some(d @ 1..=31), Some(m @ 1..=12), Some(y)) => {
            Some(format!("{d}.{m}.{y}{}", if text.trim_end().ends_with('.') { "." } else { "" }))
        }
        (Some(d @ 1..=31), Some(m @ 1..=12), None) => Some(format!("{d}.{m}.")),
        (None, Some(m @ 1..=12), Some(y)) => Some(format!("{m}/{y}")),
        _ => None,
    }
}
