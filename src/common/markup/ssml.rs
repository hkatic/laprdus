//! SSML: a `<speak>` document as the pieces that are spoken one after
//! another.
//!
//! The elements and their values are those of W3C's SSML 1.1 as the screen
//! readers write them: an unsigned percentage is a multiplier (`rate="130%"`,
//! NVDA's and VoiceOver's; SSML 1.0 read it as a change), a nested `<prosody>`
//! is relative to the one around it, `<break>` is a silence, `<voice>`, `<p>`
//! and `<s>` are phrases of their own. The values are those of Apple's
//! `SSMLParser.swift`: change the two together.
//!
//! A screen reader must never fall silent, so nothing is an error. An element
//! that is not known, or not used here (`<phoneme>`, `<audio>`), has its text
//! spoken; a closing tag without its opening one is passed over (Speech
//! Dispatcher resumes a paused message in the middle); a `<` that begins no
//! tag is text. The text is read once from its beginning to its end, whatever
//! is in it.

use super::tags::{self, TagState};
use super::{Emphasis, HostLocks, LONGEST_PAUSE_MS, Piece, Spelling, Style, date_text, decode_entities};
use crate::language::Language;
use crate::voice::{self, Voice};

/// The pitch of the recorded voices as recorded (Hz), about: what a pitch in
/// hertz (`<prosody pitch="+20Hz">`) is measured against.
const RECORDED_F0: f32 = 120.0;

/// What the parser has to know besides the text.
pub struct Context<'a> {
    /// The language and the voice in use.
    pub language: Language,
    pub voice: Option<&'static Voice>,
    pub locks: HostLocks,
    /// A line break is the text's own, not the layout of the document.
    pub keep_lines: bool,
    /// What the voice tags have set, where they are switched on.
    pub tags: Option<&'a mut TagState>,
}

/// Whether a text is a whole `<speak>` document: that element from the
/// beginning to the end, after an XML declaration, comments and a document
/// type, and with nothing but comments behind it. A text that only has a
/// `<speak>` somewhere, such as a page about SSML, is none.
pub fn is_document(text: &str) -> bool {
    let mut rest = text;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}');
        let after = if let Some(comment) = rest.strip_prefix("<!--") {
            comment.split_once("-->")
        } else if rest.starts_with("<?") {
            rest.split_once("?>")
        } else if rest.starts_with("<!DOCTYPE") {
            rest.split_once('>')
        } else {
            break;
        };
        let Some((_, after)) = after else { return false };
        rest = after;
    }
    let opens =
        rest.strip_prefix("<speak").is_some_and(|after| after.starts_with(|c: char| c == '>' || c.is_whitespace()));
    let mut rest = rest.trim_end();
    while let Some(comment) = rest.strip_suffix("-->").and_then(|inside| inside.rfind("<!--")) {
        rest = rest[..comment].trim_end();
    }
    let end = rest.strip_suffix('>').map(str::trim_end);
    opens && end.is_some_and(|end| end.ends_with("</speak"))
}

/// The elements that do something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Element {
    Speak,
    Paragraph,
    Sentence,
    Voice,
    Lang,
    Prosody,
    Emphasis,
    SayAs,
    Sub,
    Break,
    /// Content that is not for the ear.
    Metadata,
    Desc,
    Lexicon,
}

impl Element {
    const COUNT: usize = Self::Lexicon as usize + 1;

    fn of(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "speak" => Self::Speak,
            "p" | "paragraph" => Self::Paragraph,
            "s" | "sentence" => Self::Sentence,
            "voice" => Self::Voice,
            "lang" => Self::Lang,
            "prosody" => Self::Prosody,
            "emphasis" => Self::Emphasis,
            "say-as" => Self::SayAs,
            "sub" => Self::Sub,
            "break" => Self::Break,
            "metadata" => Self::Metadata,
            "desc" => Self::Desc,
            "lexicon" => Self::Lexicon,
            _ => return None,
        })
    }

    /// Whether its content is a phrase of its own.
    fn is_phrase(self) -> bool {
        matches!(self, Self::Speak | Self::Paragraph | Self::Sentence | Self::Voice)
    }
}

/// An element that is open: how the text around it is spoken.
struct Open {
    element: Element,
    outer: Style,
    /// A date's format, and where its text begins.
    date: Option<(String, Place)>,
}

/// A place in the text that has not been handed over yet.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Place {
    run: usize,
    at: usize,
}

/// Elements nested deeper than this change nothing: no document needs it, and
/// one made to exhaust the memory gets no further.
const DEEPEST: usize = 500;

struct Parser<'c, 't> {
    context: &'c mut Context<'t>,
    out: Vec<Piece>,
    open: Vec<Open>,
    /// How many of each element are open ...
    counts: [usize; Element::COUNT],
    /// ... and how many are open beyond `DEEPEST`.
    too_deep: usize,
    style: Style,
    /// The text since the last piece, all in `run_style`.
    run: String,
    run_style: Style,
    /// How many runs have been handed over.
    runs: usize,
    phrase_ended: bool,
    /// The last piece is spoken text.
    spoke: bool,
}

/// The pieces of an SSML text.
pub fn parse(text: &str, context: &mut Context<'_>) -> Vec<Piece> {
    let mut parser = Parser {
        context,
        out: Vec::new(),
        open: Vec::new(),
        counts: [0; Element::COUNT],
        too_deep: 0,
        style: Style::default(),
        run: String::new(),
        run_style: Style::default(),
        runs: 0,
        phrase_ended: false,
        spoke: false,
    };
    parser.document(text.trim_start_matches('\u{FEFF}'));
    parser.flush();
    parser.out
}

impl Parser<'_, '_> {
    fn document(&mut self, text: &str) {
        // What is not found once is not looked for again: the time stays
        // proportional to the length of the text.
        let mut missing: Vec<String> = Vec::new();
        let mut find = |from: usize, end: &str| {
            if missing.iter().any(|known| known == end) {
                return None;
            }
            let at = text[from..].find(end).map(|at| from + at);
            if at.is_none() {
                missing.push(end.to_owned());
            }
            at
        };
        let mut at = 0;
        // The text up to here has been taken
        let mut taken = 0;
        while let Some(begin) = text[at..].find('<').map(|found| at + found) {
            let rest = &text[begin..];
            let skipped = if rest.starts_with("<!--") {
                find(begin + 4, "-->").map(|end| end + 3)
            } else if rest.starts_with("<?") {
                find(begin + 2, "?>").map(|end| end + 2)
            } else if rest.starts_with("<![CDATA[") {
                let end = find(begin + 9, "]]>");
                if let Some(end) = end {
                    self.text(&decode_entities(&text[taken..begin]));
                    self.text(&text[begin + 9..end]);
                }
                end.map(|end| {
                    taken = end + 3;
                    end + 3
                })
            } else if rest.starts_with("<!DOCTYPE") {
                find(begin, ">").map(|end| end + 1)
            } else {
                None
            };
            if let Some(end) = skipped {
                self.text(&decode_entities(text.get(taken..begin).unwrap_or_default()));
                at = end;
                taken = end;
                continue;
            }
            let Some(tag) = Tag::at(rest) else {
                at = begin + 1; // a "<" of the text
                continue;
            };
            self.text(&decode_entities(&text[taken..begin]));
            at = begin + tag.length;
            if let Some(element) = Element::of(tag.name)
                && self.element(element, &tag)
                // The content is not spoken: on behind its closing tag. One
                // that is never closed is read, so that nothing is lost.
                && let Some(end) = find(at, &format!("</{}", tag.name))
            {
                at = text[end..].find('>').map_or(text.len(), |close| end + close + 1);
            }
            taken = at;
        }
        self.text(&decode_entities(&text[taken..]));
    }

    /// Appends text, spoken in the style that holds now.
    fn text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        // Text in another style than the text before it is a piece of its
        // own; an element that changes nothing leaves the sentence whole.
        if self.style != self.run_style {
            self.flush();
            self.run_style = self.style;
        }
        if self.context.keep_lines {
            self.run.push_str(text);
            return;
        }
        for c in text.chars() {
            if !matches!(c, '\n' | '\r' | '\t' | ' ') {
                self.run.push(c);
            } else if !self.run.ends_with(' ') {
                self.run.push(' ');
            }
        }
    }

    /// Hands the text over as pieces.
    fn flush(&mut self) {
        let run = std::mem::take(&mut self.run);
        self.runs += 1;
        if run.trim().is_empty() {
            // White space alone only keeps two words apart
            if self.spoke && !self.phrase_ended && !run.is_empty() {
                self.out.push(Piece::Text { text: " ".into(), style: self.run_style });
            }
            return;
        }
        let before = self.out.len();
        match self.context.tags.as_deref_mut() {
            // What is to be spelled has no tags; those before it still hold
            Some(state) if self.run_style.spelling != Spelling::None => {
                tags::push_text(&run, state, &self.run_style, &mut self.out);
            }
            Some(state) => tags::expand(&run, state, &self.run_style, &mut self.out),
            None => self.out.push(Piece::Text { text: run, style: self.run_style }),
        }
        let Some(first) = self.out.get(before) else { return };
        if self.phrase_ended && self.spoke && matches!(first, Piece::Text { .. }) {
            self.out.insert(before, Piece::Boundary);
        }
        self.phrase_ended = false;
        // (behind a tag there may be nothing but a space)
        let spoken = |piece: &Piece| match piece {
            Piece::Text { text, .. } => (!text.trim().is_empty()).then_some(true),
            Piece::Pause(_) | Piece::Boundary => Some(false),
        };
        self.spoke = self.out[before..].iter().rev().find_map(spoken).unwrap_or(self.spoke);
    }

    /// Carries out a tag of an element; true when its content is not to be
    /// spoken.
    fn element(&mut self, element: Element, tag: &Tag<'_>) -> bool {
        if element == Element::Break {
            if !tag.closing {
                self.flush();
                self.out.push(Piece::Pause(break_length(tag)));
                self.spoke = false;
            }
            return false;
        }
        if element.is_phrase() {
            self.flush();
            self.phrase_ended = true;
        }
        if tag.closing {
            self.close(element);
            return false;
        }
        if tag.empty {
            if element == Element::Sub {
                self.text(&tag.attribute("alias").unwrap_or_default());
            }
            return false;
        }
        match element {
            Element::Metadata | Element::Desc | Element::Lexicon => return true,
            Element::Sub => {
                let alias = tag.attribute("alias").filter(|alias| !alias.trim().is_empty());
                self.text(alias.as_deref().unwrap_or_default());
                return alias.is_some();
            }
            _ => {}
        }
        if self.open.len() >= DEEPEST {
            self.too_deep += 1;
            return false;
        }
        let mut date = None;
        if element == Element::SayAs {
            date = self.say_as(tag);
        }
        self.open.push(Open { element, outer: self.style, date });
        self.counts[element as usize] += 1;
        match element {
            Element::Prosody => self.prosody(tag),
            Element::Voice => self.voice(tag),
            Element::Emphasis => {
                self.style.emphasis = match tag.attribute("level").as_deref().map(str::trim) {
                    Some("strong") => Emphasis::Strong,
                    Some("reduced") => Emphasis::Reduced,
                    Some("none") => Emphasis::Flat,
                    _ => Emphasis::Moderate,
                };
            }
            Element::SayAs => {
                match interpretation(tag).as_str() {
                    "characters" | "character" | "spell-out" | "spell" | "verbatim" | "letters" => {
                        self.style.spelling = Spelling::Characters;
                    }
                    "digits" | "digit" | "number:digits" | "number_digit" => self.style.digits = true,
                    _ => {}
                };
            }
            Element::Speak | Element::Paragraph | Element::Sentence | Element::Lang => self.language(tag),
            _ => {}
        }
        false
    }

    /// The end of an element: the style around it holds again. One that was
    /// not opened changes nothing.
    fn close(&mut self, element: Element) {
        if self.too_deep > 0 {
            self.too_deep -= 1;
            return;
        }
        if self.counts[element as usize] == 0 {
            return;
        }
        // Whatever is still open inside it ends with it
        while let Some(open) = self.open.pop() {
            self.counts[open.element as usize] -= 1;
            self.style = open.outer;
            if let Some((format, place)) = open.date
                && place.run == self.runs
                && let Some(date) = self.run.get(place.at..).and_then(|text| date_text(text, &format))
            {
                self.run.truncate(place.at);
                self.run.push_str(&date);
            }
            if open.element == element {
                break;
            }
        }
    }

    /// The format of a date, and where its text begins.
    fn say_as(&mut self, tag: &Tag<'_>) -> Option<(String, Place)> {
        let interpretation = interpretation(tag);
        let (kind, detail) = interpretation.split_once([':', '_']).unwrap_or((&interpretation, ""));
        if kind != "date" {
            return None;
        }
        let format = tag.attribute("format").unwrap_or_else(|| detail.to_owned());
        // The text has to begin a run of its own style
        if self.style != self.run_style {
            self.flush();
            self.run_style = self.style;
        }
        Some((format, Place { run: self.runs, at: self.run.len() }))
    }

    fn prosody(&mut self, tag: &Tag<'_>) {
        let locks = self.context.locks;
        let base_f0 = self.base_f0();
        let style = &mut self.style;
        if let Some(rate) = tag.attribute("rate").filter(|_| !locks.rate) {
            style.rate = clamp(style.rate * rate_multiplier(&rate));
        }
        if let Some(pitch) = tag.attribute("pitch").filter(|_| !locks.pitch) {
            style.pitch = clamp(pitch_factor(&pitch, base_f0, style.pitch));
        }
        if let Some(range) = tag.attribute("range") {
            style.range = (style.range * range_multiplier(&range)).clamp(0.0, 4.0);
        }
        if let Some(volume) = tag.attribute("volume").filter(|_| !locks.volume) {
            style.volume = volume_level(&volume, style.volume);
        }
    }

    /// The pitch of the voice that speaks here (Hz), which one given in hertz
    /// is measured against.
    fn base_f0(&self) -> f32 {
        let language = self.style.language.unwrap_or(self.context.language);
        self.style.voice.or(self.context.voice).map_or(RECORDED_F0, |voice| {
            let voice = if voice.speaks(language) { voice } else { voice::stand_in(language) };
            voice.speaker().map_or(RECORDED_F0 * voice.base_pitch, |speaker| speaker.base_f0)
        })
    }

    /// `xml:lang`: a language that Laprdus does not speak keeps the one that
    /// holds, and so does English without a region where English is spoken.
    /// NVDA writes its own language on `<speak>`.
    fn language(&mut self, tag: &Tag<'_>) {
        let now = self.style.language.unwrap_or(self.context.language);
        if let Some(language) =
            tag.attribute("xml:lang").and_then(|code| Language::resolve(code.trim(), Some(now), None))
        {
            self.speak(language);
        }
    }

    fn speak(&mut self, language: Language) {
        if !self.context.locks.language {
            self.style.language = Some(language);
        }
    }

    /// `<voice>`: by its name, or else the first that has the gender and the
    /// age asked for. A voice that is not one of ours changes nothing. The
    /// `languages` it has to speak name the language too, where nothing else
    /// does: the first of them that Laprdus speaks.
    fn voice(&mut self, tag: &Tag<'_>) {
        let named = tag.attribute("name").and_then(|name| voice::by_names(&name));
        let wanted = tag.attribute("languages").unwrap_or_default();
        // (each with the accent it may have: "sr:hr")
        let mut wanted =
            wanted.split_whitespace().filter_map(|code| Language::parse(code.split(':').next().unwrap_or(code)));
        if let Some(language) = named.and_then(|(_, language)| language).or_else(|| wanted.next()) {
            self.speak(language);
        }
        self.language(tag);
        let language = self.style.language.unwrap_or(self.context.language);
        let now = self.style.voice.or(self.context.voice);
        let wanted = named.map(|(voice, _)| voice).or_else(|| {
            let (gender, age) = (tag.attribute("gender"), tag.attribute("age"));
            voice::described(language, now?, gender.as_deref(), age.as_deref())
        });
        self.style.voice = wanted.or(self.style.voice);
    }
}

/// A tag as it is written: `<name attribute="value">`, `</name>`, `<name/>`.
struct Tag<'a> {
    name: &'a str,
    /// What stands between the name and the end.
    attributes: &'a str,
    closing: bool,
    empty: bool,
    /// Its length in bytes with the brackets.
    length: usize,
}

impl<'a> Tag<'a> {
    /// The tag `text` begins with. `None` where the `<` is one of the text:
    /// no name after it (5 < 6), or no `>` before the next `<`.
    fn at(text: &'a str) -> Option<Self> {
        let closing = text.starts_with("</");
        let begin = if closing { 2 } else { 1 };
        if !text[begin..].starts_with(|c: char| c.is_alphabetic() || c == '_') {
            return None;
        }
        // The end is a ">" outside the quotes of a value; where the quotes do
        // not match, the first one
        let mut quote = None;
        let mut first = None;
        let mut end = None;
        for (at, c) in text.char_indices().skip(1) {
            match c {
                '<' => break,
                '>' if quote.is_none() => {
                    end = Some(at);
                    break;
                }
                '>' => first = first.or(Some(at)),
                '"' | '\'' if quote.is_none() => quote = Some(c),
                _ if quote == Some(c) => quote = None,
                _ => {}
            }
        }
        let end = end.or(first)?;
        let body = &text[begin..end];
        let empty = body.ends_with('/');
        let body = body.strip_suffix('/').unwrap_or(body);
        let name =
            body.find(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))).unwrap_or(body.len());
        let (name, attributes) = body.split_at(name);
        Some(Self { name, attributes, closing, empty, length: end + 1 })
    }

    /// The value of an attribute, its character references read.
    fn attribute(&self, wanted: &str) -> Option<String> {
        let mut rest = self.attributes;
        loop {
            rest = rest.trim_start();
            let name = rest.find(|c: char| c.is_whitespace() || matches!(c, '=' | '"' | '\'')).unwrap_or(rest.len());
            let (name, after) = rest.split_at(name);
            let Some(value) = after.trim_start().strip_prefix('=').map(str::trim_start) else {
                // A name without a value, or a stray quote
                rest = if name.is_empty() { &after[after.chars().next()?.len_utf8()..] } else { after };
                continue;
            };
            let (value, after) = match value.chars().next()? {
                quote @ ('"' | '\'') => value[1..].split_once(quote).unwrap_or((&value[1..], "")),
                _ => value.split_at(value.find(char::is_whitespace).unwrap_or(value.len())),
            };
            if name.eq_ignore_ascii_case(wanted) {
                return Some(decode_entities(value));
            }
            rest = after;
        }
    }
}

fn interpretation(tag: &Tag<'_>) -> String {
    tag.attribute("interpret-as").unwrap_or_default().trim().to_ascii_lowercase()
}

/// The widest range any voice takes; the engine narrows it for the recorded
/// voices.
fn clamp(value: f32) -> f32 {
    value.clamp(0.25, 4.0)
}

/// A number as SSML writes it; no "nan" and no "inf".
fn number(text: &str) -> Option<f32> {
    let digits = text.trim();
    let written = digits.chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e'));
    digits.parse::<f32>().ok().filter(|value| written && value.is_finite())
}

fn is_signed(text: &str) -> bool {
    text.starts_with(['+', '-'])
}

/// "50%" → 0.5, "+10%" → 1.1, "1.5" → 1.5. "+10" is no value of SSML's; it is
/// taken for "+10%", as the volume's is, and not for ten times the rate.
fn multiplier(value: &str) -> f32 {
    let percent = value.strip_suffix('%');
    let factor = number(percent.unwrap_or(value)).map(|n| match n {
        n if is_signed(value) => 1.0 + n / 100.0,
        n if percent.is_some() => n / 100.0,
        n => n,
    });
    factor.map_or(1.0, clamp)
}

fn rate_multiplier(value: &str) -> f32 {
    match value.trim().to_ascii_lowercase().as_str() {
        "x-slow" => 0.5,
        "slow" => 0.75,
        "medium" | "default" => 1.0,
        "fast" => 1.5,
        "x-fast" => 2.0,
        value => multiplier(value),
    }
}

/// The pitch asked for, as a factor of the voice's own, with `outer` that of
/// the text around it. Besides the names and percentages, semitones ("+2st")
/// and hertz: a change ("+20Hz") or the pitch itself ("180Hz"), which
/// replaces the one around it.
fn pitch_factor(value: &str, base_f0: f32, outer: f32) -> f32 {
    let factor = match value.trim().to_ascii_lowercase().as_str() {
        "x-low" => 0.5,
        "low" => 0.75,
        "medium" | "default" => 1.0,
        "high" => 1.5,
        "x-high" => 2.0,
        value => {
            if let Some(semitones) = value.strip_suffix("st") {
                return outer * number(semitones).map_or(1.0, |n| (n / 12.0).exp2());
            }
            if let Some(hertz) = value.strip_suffix("hz") {
                let base = if is_signed(value) { outer } else { 0.0 };
                return number(hertz).map_or(outer, |n| base + n / base_f0);
            }
            multiplier(value)
        }
    };
    outer * factor
}

/// The size of the pitch movements. A range in hertz or semitones is one of
/// the voice's own, which Laprdus does not measure so: it changes nothing.
fn range_multiplier(value: &str) -> f32 {
    match value.trim().to_ascii_lowercase().as_str() {
        "x-low" => 0.25,
        "low" => 0.5,
        "medium" | "default" => 1.0,
        "high" => 1.5,
        "x-high" => 2.0,
        value => match value.strip_suffix('%').and_then(number) {
            Some(n) if is_signed(value) => (1.0 + n / 100.0).max(0.0),
            Some(n) => (n / 100.0).max(0.0),
            None => 1.0,
        },
    }
}

/// The volume asked for, 0 to 1, with 1 the full level. An absolute value
/// replaces the one around it ("50%", "50" and "0.5" are all half the full
/// level), a relative one ("+6dB", "-50%") changes it.
fn volume_level(value: &str, outer: f32) -> f32 {
    let value = value.trim().to_ascii_lowercase();
    let level = match value.as_str() {
        "silent" => Some(0.0),
        "x-soft" => Some(0.2),
        "soft" => Some(0.4),
        "medium" => Some(0.7),
        "loud" => Some(0.9),
        "x-loud" | "default" => Some(1.0),
        value => {
            if let Some(decibels) = value.strip_suffix("db") {
                number(decibels).map(|n| outer * 10f32.powf(n / 20.0))
            } else if let Some(percent) = value.strip_suffix('%') {
                number(percent).map(|n| if is_signed(value) { outer * (1.0 + n / 100.0) } else { n / 100.0 })
            } else {
                // A bare signed number is a change on the scale of 0 to 100
                number(value).map(|n| match n {
                    n if is_signed(value) => outer + n / 100.0,
                    n if n > 1.0 => n / 100.0,
                    n => n,
                })
            }
        }
    };
    level.map_or(outer, |level| level.clamp(0.0, 1.0))
}

/// The length of a `<break>` (ms): its `time` ("500ms", "1.5s"), or the scale
/// of its `strength`. A bare one is a medium one.
fn break_length(tag: &Tag<'_>) -> u32 {
    if let Some(time) = tag.attribute("time") {
        let time = time.trim().to_ascii_lowercase();
        let ms = match time.strip_suffix("ms") {
            Some(ms) => number(ms),
            None => time.strip_suffix('s').and_then(number).map(|seconds| seconds * 1000.0),
        };
        if let Some(ms) = ms {
            return ms.clamp(0.0, LONGEST_PAUSE_MS as f32).round() as u32;
        }
    }
    match tag.attribute("strength").unwrap_or_default().trim().to_ascii_lowercase().as_str() {
        "none" => 0,
        "x-weak" => 50,
        "weak" => 100,
        "strong" => 500,
        "x-strong" => 1000,
        _ => 250,
    }
}
