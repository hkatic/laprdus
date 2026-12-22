//! Voice tags: a backquote and a short code in the text itself, after the
//! annotations of IBM Text-to-Speech and Eloquence (`` `vs75 `` the rate,
//! `` `vb60 `` the pitch). The names are theirs, the numbers are positions of
//! the Laprdus sliders, 0-100 with 50 as the normal (the maintainer's decision
//! of 2026-12-22).
//!
//! | Tag | Sets |
//! |-----|------|
//! | `` `vsN `` `` `vbN `` `` `vfN `` | the rate, the pitch, the inflection |
//! | `` `vhN `` `` `vrN `` `` `vyN `` | the head size, the roughness, the breathiness |
//! | `` `vvN `` | the volume, as a share of the user's |
//! | `` `v1 `` ... `` `v8 `` | the voice ([`voice_of`]); 0 and 6 the user's own |
//! | `` `pN `` | a pause of N ms |
//! | `` `ts0 `` `` `ts1 `` `` `ts2 `` | reading, spelling letters and digits, spelling everything |
//! | `` `lhr `` `` `lsr `` `` `lbs `` `` `lsl `` | the language |
//! | `` `00 `` `` `0 `` ... `` `4 `` | the emphasis of the next word |
//!
//! `` `vg ``, `` `ty ``, `` `da `` and `` `pp `` are Eloquence's for what
//! Laprdus has no setting of; they are passed over.
//!
//! What a tag sets holds to the end of the utterance. IBM's engine keeps it
//! for good, so that one web page could change the voice until the next
//! restart. Everything that is not a tag stays text.

use super::{Emphasis, LONGEST_PAUSE_MS, Piece, Sliders, Spelling, Style};
use crate::language::Language;
use crate::voice::{self, Voice};

/// What a tag begins with.
pub const BACKQUOTE: char = '`';

/// Stands for the backquote of a tag that came through NVDA, which takes a
/// backquote out of every text before a synthesizer sees it: the add-on's
/// speech filter writes the tags with this one (`_speechFilter.py`). No
/// symbol table of NVDA's four languages of ours knows it, and Unicode
/// normalization leaves it alone.
pub const CARRIED_BACKQUOTE: char = '\u{2035}';

/// The voice of a voice tag: Eloquence's child, older woman and older man
/// where it has them. `None` for the user's own voice.
fn voice_of(number: u8) -> Option<&'static Voice> {
    let id = match number {
        1 => "zvonko",
        2 => "stojan",
        3 => "detence",
        4 => "mirsad",
        5 => "josip",
        7 => "baba",
        8 => "djedo",
        _ => return None,
    };
    voice::find(id)
}

/// What the tags so far have set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TagState {
    sliders: Sliders,
    /// `Some(None)`: the user's own voice, inside another one SSML has set.
    voice: Option<Option<&'static Voice>>,
    language: Option<Language>,
    spelling: Spelling,
    /// Of the next word.
    emphasis: Option<Emphasis>,
}

impl TagState {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The style of a text under these tags, `style` being that of the markup
    /// around it.
    fn style(&self, style: &Style) -> Style {
        Style {
            sliders: self.sliders,
            voice: self.voice.unwrap_or(style.voice),
            language: self.language.or(style.language),
            spelling: if self.spelling == Spelling::None { style.spelling } else { self.spelling },
            ..*style
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag {
    Rate(i32),
    Pitch(i32),
    Inflection(i32),
    Volume(i32),
    HeadSize(i32),
    Roughness(i32),
    Breathiness(i32),
    Voice(u8),
    Pause(u32),
    Spelling(Spelling),
    Language(Language),
    Emphasis(Emphasis),
    Skipped,
}

fn is_backquote(c: char) -> bool {
    matches!(c, BACKQUOTE | CARRIED_BACKQUOTE)
}

/// The code of a tag that `text` begins with, and its length in bytes with the
/// backquote, whatever comes after it.
fn code_at(text: &str) -> Option<(Tag, usize)> {
    let quote = text.chars().next().filter(|&c| is_backquote(c))?;
    let body = &text[quote.len_utf8()..];
    let code = body.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(body.len());
    let (code, after) = body.split_at(code);
    let letters = code.find(|c: char| !c.is_ascii_lowercase()).unwrap_or(code.len());
    let (name, digits) = code.split_at(letters);
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // A number of any length: one over the top is the top
    let number = digits.bytes().fold(0u32, |n, b| n.saturating_mul(10).saturating_add(u32::from(b - b'0')));
    let slider = number.min(100) as i32;
    let tag = match (name, digits.len()) {
        ("vs", 1..) => Tag::Rate(slider),
        ("vb", 1..) => Tag::Pitch(slider),
        ("vf", 1..) => Tag::Inflection(slider),
        ("vv", 1..) => Tag::Volume(slider),
        ("vh", 1..) => Tag::HeadSize(slider),
        ("vr", 1..) => Tag::Roughness(slider),
        ("vy", 1..) => Tag::Breathiness(slider),
        ("v", 1) if number <= 8 => Tag::Voice(number as u8),
        ("p", 1..) => Tag::Pause(number.min(LONGEST_PAUSE_MS)),
        ("ts", 1) => match number {
            0 => Tag::Spelling(Spelling::None),
            1 => Tag::Spelling(Spelling::LettersAndDigits),
            2 | 3 => Tag::Spelling(Spelling::Characters),
            _ => return None,
        },
        ("lhr", 0) => Tag::Language(Language::Croatian),
        ("lsr", 0) => Tag::Language(Language::Serbian),
        ("lbs", 0) => Tag::Language(Language::Bosnian),
        ("lsl", 0) => Tag::Language(Language::Slovenian),
        ("", _) => Tag::Emphasis(match digits {
            "00" => Emphasis::Reduced,
            "0" => Emphasis::Flat,
            "1" => Emphasis::Normal,
            "2" => Emphasis::Moderate,
            "3" => Emphasis::Strong,
            "4" => Emphasis::Strongest,
            _ => return None,
        }),
        ("vg" | "ty" | "da" | "pp", 1) if number <= 1 => Tag::Skipped,
        _ => return None,
    };
    Some((tag, text.len() - after.len()))
}

/// The tag `text` begins with, and its length in bytes: a code that ends where
/// a word would, or at another tag. (Only the code of that one is looked at:
/// asking whether it is a tag in its turn would go through a whole row of them,
/// and once more for each.)
fn tag_at(text: &str) -> Option<(Tag, usize)> {
    let (tag, length) = code_at(text)?;
    let after = &text[length..];
    let mut rest = after.chars();
    let ends = match rest.next() {
        None => true,
        // A backquote that begins no tag ends a piece of code (`p1`), which
        // is text.
        Some(c) if is_backquote(c) => code_at(after).is_some(),
        // 50.5, l1.0
        Some('.' | ',') => !rest.next().is_some_and(char::is_alphanumeric),
        Some('_') => false,
        Some(c) => !c.is_alphanumeric(),
    };
    ends.then_some((tag, length))
}

/// Whether a tag may stand after this character: white space or something
/// that opens.
fn may_precede(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | '[' | '{' | '"' | '„' | '“' | '«' | '»' | '‚' | '‘' | '\'')
}

/// The next tag of a text from byte `from` on: where it begins, what it is
/// and where it ends. `from` is the start of the text or the end of a tag.
fn next_tag(text: &str, from: usize) -> Option<(usize, Tag, usize)> {
    let mut before = None;
    for (at, c) in text[from..].char_indices() {
        if is_backquote(c)
            && before.is_none_or(may_precede)
            && let Some((tag, length)) = tag_at(&text[from + at..])
        {
            return Some((from + at, tag, from + at + length));
        }
        before = Some(c);
    }
    None
}

/// Whether a text has a voice tag.
pub fn has_tag(text: &str) -> bool {
    next_tag(text, 0).is_some()
}

/// Appends a text in the style the tags have set, its first word with the
/// emphasis that waits for one.
pub(super) fn push_text(text: &str, state: &mut TagState, style: &Style, out: &mut Vec<Piece>) {
    if text.is_empty() {
        return;
    }
    let mut piece = |text: &str, style: Style| {
        if !text.is_empty() {
            out.push(Piece::Text { text: text.to_owned(), style });
        }
    };
    let plain = state.style(style);
    let word = text.find(char::is_alphanumeric).filter(|_| state.emphasis.is_some());
    let Some(word) = word else { return piece(text, plain) };
    let end = text[word..].find(char::is_whitespace).map_or(text.len(), |length| word + length);
    let emphasis = state.emphasis.take().unwrap_or_default();
    piece(&text[..end], Style { emphasis, ..plain });
    piece(&text[end..], plain);
}

/// The pieces of a text with voice tags; `style` is that of the markup around
/// it. `state` has what the tags before the text have set, and afterwards
/// what holds behind it.
pub fn expand(text: &str, state: &mut TagState, style: &Style, out: &mut Vec<Piece>) {
    let mut at = 0;
    while let Some((begin, tag, end)) = next_tag(text, at) {
        push_text(&text[at..begin], state, style, out);
        at = end;
        let sliders = &mut state.sliders;
        match tag {
            Tag::Rate(value) => sliders.rate = Some(value),
            Tag::Pitch(value) => sliders.pitch = Some(value),
            Tag::Inflection(value) => sliders.inflection = Some(value),
            Tag::Volume(value) => sliders.volume = Some(value),
            Tag::HeadSize(value) => sliders.head_size = Some(value),
            Tag::Roughness(value) => sliders.roughness = Some(value),
            Tag::Breathiness(value) => sliders.breathiness = Some(value),
            // A voice comes with its own settings
            Tag::Voice(number) => {
                state.voice = Some(voice_of(number));
                state.sliders = Sliders::default();
            }
            Tag::Pause(ms) => out.push(Piece::Pause(ms)),
            Tag::Spelling(spelling) => state.spelling = spelling,
            Tag::Language(language) => state.language = Some(language),
            Tag::Emphasis(emphasis) => state.emphasis = Some(emphasis),
            Tag::Skipped => {}
        }
    }
    push_text(&text[at..], state, style, out);
}
