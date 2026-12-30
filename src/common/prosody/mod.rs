//! What a language's front end hands to the synthesizers: the phones of one
//! clause with their stress and words, and the melody drawn over them.

pub mod intonation;

use crate::formant::phones::{Ph, PhClass, Phone};
use crate::language::Language;
use crate::params::{CONCAT_SPEED_MAX, VoiceParams};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClauseKind {
    /// Falling.
    #[default]
    Statement,
    /// Comma, semicolon, colon: suspended rise.
    Continuation,
    /// Rise on the focused word.
    YesNoQuestion,
    /// High start on the question word, then falling.
    WhQuestion,
    /// Statement with a wider pitch range.
    Exclamation,
}

/// The sizes of the boundary movements a language's melody has where they
/// are not those of read Croatian ([`intonation`]). The default is the
/// model's own values, which Croatian, Serbian, Bosnian and Slovenian keep;
/// a front end sets another (Polish: `languages/pl/melody.rs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Melody {
    /// The fall after the last accent of a statement, in semitones under the
    /// level (times the voice's pitch range).
    pub statement_fall: f32,
    /// ... of an exclamation.
    pub exclamation_fall: f32,
    /// Whether a question with a question word ends going up. Where it does
    /// not, a question of two words or more ends as a statement does: the
    /// last accent falls in its syllable (with `Utterance::falling_nucleus`)
    /// and the voice comes down by `statement_fall`; a question word said
    /// alone ("Co?") keeps the rise.
    pub wh_question_rises: bool,
}

impl Melody {
    /// The values of the model, tuned on read Croatian.
    pub const SHARED: Melody = Melody { statement_fall: 4.5, exclamation_fall: 5.5, wh_question_rises: true };
}

impl Default for Melody {
    fn default() -> Self {
        Self::SHARED
    }
}

// The values are constants of the front ends, never NaN.
impl Eq for Melody {}

/// One clause as phones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Utterance {
    pub phones: Vec<Phone>,
    pub kind: ClauseKind,
    pub syllable_count: i32,
    /// Word carrying the question peak (-1: the last accented one).
    pub focus_word: i32,
    /// One letter's sound alone (spelling by sounds).
    pub isolated_sound: bool,
    /// False when the clause goes on a sentence (after a comma).
    pub sentence_initial: bool,
    /// A weak word stressed after its first syllable (Slovenian potém,
    /// sevéda) gets the accent of a content word ([`intonation`]), where the
    /// language's front end sets it.
    pub accent_weak_words: bool,
    /// A stressed long a keeps `SL_LONG_A_SHARE` of its length in the
    /// formant builder (Slovenian sets it: Srebot-Rejec 1988 measured it at
    /// 1.67 times the unstressed a, not Croatian's 1.90).
    pub short_long_a: bool,
    /// The consonants that are easily lost are said longer: a stop, *z* and *ž*
    /// over the border of two words ([`long_consonant`]) and an *h* before a
    /// consonant, and a vowel that begins a letter of an acronym begins anew (*de-en-a*;
    /// Slovenian sets it: *pod tem, z že, treh dni*; ISSUES.md I-328, I-331).
    pub clear_borders: bool,
    /// The last accent of a statement or an exclamation falls from a peak
    /// early in its syllable, inside the stressed vowel, instead of peaking
    /// in the middle of the vowel and falling after it ([`intonation`]), and
    /// a word said alone starts high. Polish sets it: Demenko, Wagner, Jilka
    /// and Möbius 2007 put the peak of a Polish falling accent before the end
    /// of a phrase in the first third of its syllable.
    pub falling_nucleus: bool,
    /// A nasal after the last vowel of a statement or an exclamation takes
    /// the lengthening of the clause's end (Polish sets it: the final n of
    /// klient, ten, moment).
    pub long_final_nasal: bool,
    /// The language whose own realization (`formant::realization`) renders
    /// the phones; `None` for the rules of `ClauseBuilder`.
    pub realized_by: Option<Language>,
    /// The sizes of the clause's boundary movements (Polish sets its own).
    pub melody: Melody,
    /// Ends at a short pause inside the clause ([`split_at_breaks`]).
    pub minor_break: bool,
    /// ... the pause between two items: [`item_break_pause_ms`].
    pub item_break: bool,
    /// Goes on after such a pause.
    pub continued: bool,
    /// The tune of the clause where the language's own melody tells more
    /// kinds apart than [`ClauseKind`] does (English: a list item, a tag
    /// question, a question with a statement's word order); the language
    /// defines the numbers, and 0 is the tune of the kind.
    pub tune: u8,
    /// Ends where only the style changes: a short pause without its silence.
    pub style_break: bool,
    /// The style its phones are spoken in (`Phone::style`).
    pub style: u16,
    /// The user has a pause between words: the front end marks where one
    /// stands (`Phone::word_pause`).
    pub word_pauses: bool,
    /// ... and its length (ms), at every rate.
    pub word_pause_ms: u32,
    /// Such a pause stands after the part too.
    pub word_pause_after: bool,
}

impl Utterance {
    /// The phone before phone `i` in one breath with it: none at the start
    /// and across a pause between words, where a sound begins as it does at
    /// the start of a clause.
    pub fn before(&self, i: usize) -> Option<&Phone> {
        let paused = self.phones.get(i).is_some_and(|phone| phone.word_pause);
        i.checked_sub(1).filter(|_| !paused).and_then(|i| self.phones.get(i))
    }

    /// The phone after phone `i` in one breath with it: none at the end and
    /// across a pause between words, where a sound ends as at the end of a
    /// clause.
    pub fn after(&self, i: usize) -> Option<&Phone> {
        self.phones.get(i + 1).filter(|phone| !phone.word_pause)
    }
}

impl Default for Utterance {
    fn default() -> Self {
        Self {
            phones: Vec::new(),
            kind: ClauseKind::Statement,
            syllable_count: 0,
            focus_word: -1,
            isolated_sound: false,
            sentence_initial: true,
            accent_weak_words: false,
            short_long_a: false,
            clear_borders: false,
            falling_nucleus: false,
            long_final_nasal: false,
            realized_by: None,
            melody: Melody::SHARED,
            minor_break: false,
            item_break: false,
            continued: false,
            tune: 0,
            style_break: false,
            style: 0,
            word_pauses: false,
            word_pause_ms: 0,
            word_pause_after: false,
        }
    }
}

/// How one clause is delivered: what the engine tells a synthesizer besides
/// the text.
#[derive(Clone, Copy, Debug)]
pub struct Delivery<'a> {
    /// The settings of every style of the text, in their order; a text
    /// without markup has one.
    pub styles: &'a [VoiceParams],
    /// The style the clause begins in: the changes of style in the clauses
    /// before it.
    pub first_style: usize,
    /// False when the clause goes on a sentence (the clause before it ended
    /// with a comma, semicolon or colon).
    pub sentence_initial: bool,
    /// The clause goes on in the middle of a phrase another voice or language
    /// began.
    pub continued: bool,
    /// Another voice or language goes on with the phrase after the clause.
    pub unfinished: bool,
    /// The user's comma pause (ms), which the short pauses inside a clause
    /// are made of.
    pub comma_pause_ms: u32,
    /// The user's pause between words (ms), 0 for none.
    pub word_pause_ms: u32,
}

impl Delivery<'_> {
    /// The settings a part of the clause is spoken with.
    pub fn params(&self, style: u16) -> VoiceParams {
        let last = self.styles.len().saturating_sub(1);
        self.styles.get((self.first_style + usize::from(style)).min(last)).copied().unwrap_or_default()
    }

    /// The parts of the clause ([`split_at_breaks`]), told what the clause's
    /// neighbours are.
    pub fn parts(&self, utt: &Utterance, first: bool, last: bool) -> Vec<Utterance> {
        let mut parts = split_at_breaks(utt);
        for part in &mut parts {
            part.word_pause_ms = self.word_pause_ms;
        }
        if self.continued
            && first
            && let Some(part) = parts.first_mut()
        {
            part.continued = true;
        }
        if self.unfinished
            && last
            && let Some(part) = parts.last_mut()
        {
            part.minor_break = true;
            if part.kind == ClauseKind::Statement {
                part.kind = ClauseKind::Continuation;
            }
        }
        parts
    }

    /// The silence after a part that another part follows (ms). A short pause
    /// inside a clause (between the hours and minutes of 12:30, the parts of
    /// 10.11.2026.) is half of the user's comma pause and shrinks with the
    /// speech rate; the melody goes on over it. The recorded voices stop at
    /// 4x. The pause between a cell's contents and its address is the whole
    /// comma pause at every rate. Two words never stand closer than the
    /// user's pause between words.
    pub fn pause_after(&self, part: &Utterance, params: &VoiceParams, recorded: bool) -> u32 {
        let between_words = if part.word_pause_after { self.word_pause_ms } else { 0 };
        between_words.max(if part.style_break {
            0
        } else if part.item_break {
            item_break_pause_ms(self.comma_pause_ms)
        } else {
            let speed = params.effective_speed();
            minor_break_pause_ms(self.comma_pause_ms, if recorded { speed.min(CONCAT_SPEED_MAX) } else { speed })
        })
    }
}

// A part that ends at a short pause: the share of a comma's boundary movement
// (a smaller fall after the last accent, a rise of about one semitone instead
// of two and a half) and the lengthening of its last syllable (1.30 before a
// comma, 1.40 at the end of a sentence).
pub const MINOR_BREAK_MOVEMENT: f32 = 0.45;
pub const MINOR_BREAK_STRETCH: f32 = 1.15;

/// Two identical consonants over the border of a preposition, which are one long one (s
/// seznama, pod tim: ISSUES.md I-315), as a share of a single one: what two equal ones in a
/// row have together by the rules for durations, the second 0.60 of the first.
const LONG_CONSONANT: f32 = 1.60;

/// The same in Slovenian for the stops and for z and ž, whose length is all that is left of the
/// preposition: the tester heard the d of *pod tem* and the z of *z že* as lost at 1.60, and
/// *s seznama* as right (ISSUES.md I-328). A stop is a little shorter again since 2026-12-30: at
/// 2.05 it was 130 ms of silence, which was heard as neither fluent nor loud; the d is now
/// heard by its voice (`Phone::voiced_onset`).
const LONG_SLOVENIAN_CONSONANT: f32 = 2.05;
const LONG_SLOVENIAN_STOP: f32 = 1.85;

/// How much longer a long consonant is than a single one.
pub fn long_consonant(ph: Ph, clear_borders: bool) -> f32 {
    if clear_borders && ph.class() == PhClass::Stop {
        LONG_SLOVENIAN_STOP
    } else if clear_borders && matches!(ph, Ph::Z | Ph::Zh) {
        LONG_SLOVENIAN_CONSONANT
    } else {
        LONG_CONSONANT
    }
}

/// The silence before a vowel that is the name of a letter, behind a word (ms at rate 1, and
/// the least): the closed glottis such a vowel begins with. Without it *Plan A* was heard as
/// *plaana* (the maintainer, 2026-12-29; ISSUES.md I-327).
pub const LETTER_GAP_MS: f32 = 45.0;
pub const LETTER_GAP_MIN_MS: f32 = 18.0;
/// The same inside a Slovenian acronym, whose letters are one word: de-en-a.
pub const LETTER_APART_MS: f32 = 26.0;
pub const LETTER_APART_MIN_MS: f32 = 12.0;
/// The length of a vowel and of a consonant in the name of such a letter, before the last,
/// which alone has the stress. As long as any unstressed ones, *de* and *en* of DNA were too
/// short to be made out (the tester, 2026-12-30; ISSUES.md I-331). A stressed vowel has 1.90.
pub const LETTER_NAME_VOWEL: f32 = 1.50;
pub const LETTER_NAME_CONSONANT: f32 = 1.25;

/// The silence of a short pause as a share of the user's comma pause. It was
/// the whole comma pause at first and 65 % of it next; the listener found the
/// cases better and the pauses still too long both times (November 2026).
pub const MINOR_BREAK_PAUSE_PERCENT: u32 = 50;

/// The silence of a short pause inside a clause: half of the user's comma
/// pause at the normal rate (50 ms at the default 100), and shorter by the
/// square root of the rate when speech is faster, as the formant transitions
/// are: 35 ms at 2x, 29 ms at 3x. A clause pause is a length the user sets and
/// keeps at every rate, but this one stands inside a phrase, and at a screen
/// reader's rate a fixed one was as long as a syllable.
pub fn minor_break_pause_ms(comma_pause_ms: u32, speed: f32) -> u32 {
    let ms = comma_pause_ms as f32 * MINOR_BREAK_PAUSE_PERCENT as f32 / 100.0;
    (if speed > 1.0 { ms / speed.sqrt() } else { ms }).round() as u32
}

/// The silence between two items said in one breath (a cell's contents and
/// its address): the user's comma pause as it is, at every rate, like the
/// pause of a comma. The melody still goes on over it.
pub fn item_break_pause_ms(comma_pause_ms: u32) -> u32 {
    comma_pause_ms
}

/// The parts of a clause between its short pauses (`Phone::break_before`, from
/// the marks the number converter leaves: the colon of a clock time, the
/// periods of a numeric date, the longer pause before a spreadsheet cell's
/// address).
///
/// The front end reads the clause whole, so every word keeps its context; the
/// synthesizers render the parts one after another with a silence between
/// them. A part before a pause is a continuation that only suspends the
/// melody (`minor_break`), a part after one does not start the sentence again
/// (`continued`), and the last part keeps the clause's own kind. An utterance
/// without a pause comes back as its only part, an empty one as no part.
///
/// A change of style (`Phone::style`: another rate, pitch or emphasis for a
/// part of the sentence) divides the clause the same way, without a silence
/// (`style_break`): the parts are rendered with settings of their own, and
/// the melody goes on over the change.
pub fn split_at_breaks(utt: &Utterance) -> Vec<Utterance> {
    let n = utt.phones.len();
    let mut parts = Vec::new();
    let mut begin = 0;
    for i in 1..=n {
        if i < n && !utt.phones[i].break_before && utt.phones[i].style == utt.phones[i - 1].style {
            continue;
        }
        let style = utt.phones[begin].style;
        if begin == 0 && i == n {
            parts.push(Utterance { style, ..utt.clone() });
            break;
        }
        // Words and syllables are counted from the start of the part.
        let first_word = utt.phones[begin].word;
        let last_word = i32::from(utt.phones[i - 1].word);
        let syllables = || utt.phones[begin..i].iter().map(|phone| phone.syllable).filter(|&s| s >= 0);
        let first_syllable = syllables().min();
        let mut phones = utt.phones[begin..i].to_vec();
        for phone in &mut phones {
            phone.word -= first_word;
            if phone.syllable >= 0 {
                phone.syllable -= first_syllable.unwrap_or(0);
            }
            phone.break_before = false;
            phone.item_break = false;
        }
        // The pause before the part is the caller's (`Delivery::pause_after`)
        phones[0].word_pause = false;
        parts.push(Utterance {
            phones,
            kind: if i == n { utt.kind } else { ClauseKind::Continuation },
            syllable_count: first_syllable.map_or(0, |first| i32::from(syllables().max().unwrap_or(first) - first) + 1),
            focus_word: if (i32::from(first_word)..=last_word).contains(&utt.focus_word) {
                utt.focus_word - i32::from(first_word)
            } else {
                -1
            },
            isolated_sound: false,
            sentence_initial: utt.sentence_initial && begin == 0,
            accent_weak_words: utt.accent_weak_words,
            short_long_a: utt.short_long_a,
            clear_borders: utt.clear_borders,
            falling_nucleus: utt.falling_nucleus,
            long_final_nasal: utt.long_final_nasal,
            realized_by: utt.realized_by,
            melody: utt.melody,
            minor_break: i < n,
            item_break: i < n && utt.phones[i].item_break,
            continued: begin > 0,
            // The tune belongs to the end of the clause
            tune: if i == n { utt.tune } else { 0 },
            style_break: i < n && !utt.phones[i].break_before,
            style,
            word_pauses: utt.word_pauses,
            word_pause_ms: utt.word_pause_ms,
            word_pause_after: i < n && utt.phones[i].word_pause,
        });
        begin = i;
    }
    parts
}
