//! The pieces of a text put together again into what is spoken in one go.
//!
//! A change of the rate, the pitch or the emphasis must not cut a sentence
//! into texts of their own: each would end with a falling melody, and its
//! words would lose the neighbours they are read by. Such pieces are one
//! [`Passage`], whose text has a `STYLE_MARK` wherever the style changes. Only
//! another voice, language or way of reading begins a new one.

use super::{Piece, Spelling, Style};
use crate::text::marks::STYLE_MARK;

/// A text spoken in one go.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    pub text: String,
    /// Never empty; one more than the text has marks.
    pub styles: Vec<Style>,
    /// Goes on in the middle of the phrase the passage before it began, in
    /// another voice or language.
    pub continued: bool,
    /// The next passage goes on with the phrase.
    pub unfinished: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Passage(Passage),
    /// Silence of this length (ms).
    Pause(u32),
    /// The end of a phrase: the user's comma pause.
    Boundary,
}

impl Passage {
    fn new(text: String, style: Style) -> Self {
        Self { text, styles: vec![style], continued: false, unfinished: false }
    }

    /// Appends text in a style. The mark goes to the edge of a word: a change
    /// inside one (`<prosody pitch="+50%">H</prosody>rvatska`) takes the
    /// whole word along, since its letters alone are no word, and the
    /// punctuation right after a word stays with it.
    fn append(&mut self, text: &str, style: Style) {
        if self.styles.last() == Some(&style) {
            self.text.push_str(text);
            return;
        }
        self.styles.push(style);
        let mark = format!(" {STYLE_MARK} ");
        let before = self.text.chars().next_back().filter(|c| !c.is_whitespace());
        let after = text.chars().next().filter(|c| !c.is_whitespace());
        let (Some(before), Some(after)) = (before, after) else {
            self.text.push_str(&mark);
            self.text.push_str(text);
            return;
        };
        if !after.is_alphanumeric() {
            // Behind the punctuation: Zagreb|, a grad
            let glued = text.find(char::is_whitespace).unwrap_or(text.len());
            self.text.push_str(&text[..glued]);
            self.text.push_str(&mark);
            self.text.push_str(&text[glued..]);
        } else if before.is_alphanumeric() || is_opening(before) {
            let word = self
                .text
                .rfind(char::is_whitespace)
                .map_or(0, |space| space + self.text[space..].chars().next().map_or(0, char::len_utf8));
            self.text.insert_str(word, &mark);
            self.text.push_str(text);
        } else {
            self.text.push_str(&mark);
            self.text.push_str(text);
        }
    }

    /// Whether the text ends without a punctuation mark, in the middle of a
    /// phrase.
    fn is_open(&self) -> bool {
        let last = self.text.trim_end().chars().next_back();
        last.is_some_and(|c| !matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | '…'))
            && !self.text.ends_with(['\n', '\r'])
    }
}

fn is_opening(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '"' | '„' | '«' | '»' | '‚' | '\'' | '-' | '/')
}

/// The steps of a text in pieces.
pub fn steps(pieces: Vec<Piece>) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    // White space in front of the first word of a passage
    let mut space = String::new();
    for piece in pieces {
        let (text, style) = match piece {
            Piece::Pause(ms) => {
                steps.push(Step::Pause(ms));
                space.clear();
                continue;
            }
            Piece::Boundary => {
                steps.push(Step::Boundary);
                space.clear();
                continue;
            }
            Piece::Text { text, style } => (text, style),
        };
        let blank = text.trim().is_empty();
        match steps.last_mut() {
            Some(Step::Passage(passage)) if blank => passage.text.push_str(&text),
            Some(Step::Passage(passage)) if passage.styles[passage.styles.len() - 1].goes_on(&style) => {
                passage.append(&text, style);
            }
            _ if blank => space.push_str(&text),
            before => {
                let mut passage = Passage::new(std::mem::take(&mut space) + &text, style);
                if let Some(Step::Passage(before)) = before
                    && before.styles[0].spelling == Spelling::None
                    && style.spelling == Spelling::None
                    && before.is_open()
                {
                    before.unfinished = true;
                    passage.continued = true;
                }
                steps.push(Step::Passage(passage));
            }
        }
    }
    steps
}

/// A text without its marks, and how many words stand before each of them.
///
/// The dictionaries and the number reader go by what stands next to a word
/// ("2 knjige" is *dvije*, "Google Play" one entry), so they get the text
/// without marks; [`with_marks`] puts them back.
pub fn without_marks(text: &str) -> (String, Vec<usize>) {
    let mut bare = String::with_capacity(text.len());
    let mut places = Vec::new();
    let mut words = 0;
    let mut parts = text.split(STYLE_MARK).peekable();
    while let Some(part) = parts.next() {
        // The spaces around a mark are the mark's own
        let part = if places.is_empty() && bare.is_empty() { part } else { part.strip_prefix(' ').unwrap_or(part) };
        let part = if parts.peek().is_some() { part.strip_suffix(' ').unwrap_or(part) } else { part };
        if bare.ends_with(|c: char| !c.is_whitespace()) && part.starts_with(|c: char| !c.is_whitespace()) {
            bare.push(' ');
        }
        bare.push_str(part);
        words += part.split_whitespace().count();
        if parts.peek().is_some() {
            places.push(words);
        }
    }
    (bare, places)
}

/// How far two texts may differ in one place (words).
const LONGEST_DIFFERENCE: usize = 200;

/// Puts the marks of [`without_marks`] into the text that was made of `bare`:
/// each before the word it stood before, and where that word is a part of what
/// was replaced (a telephone number), as far into what replaced it. `None`
/// where the two texts have too little in common to tell.
pub fn with_marks(prepared: &str, bare: &str, places: &[usize]) -> Option<String> {
    let old: Vec<&str> = bare.split_whitespace().collect();
    let new: Vec<&str> = prepared.split_whitespace().collect();
    let mut out = String::with_capacity(prepared.len() + 6 * places.len());
    let mut places = places.iter().copied().peekable();
    let mut taken = 0;
    let mut put = |word: Option<&&str>| {
        // The words are slices of `prepared`
        let at = word.map_or(prepared.len(), |word| word.as_ptr() as usize - prepared.as_ptr() as usize);
        out.push_str(&prepared[taken..at]);
        out.push_str(&format!(" {STYLE_MARK} "));
        taken = at;
    };
    let (mut i, mut j) = (0, 0);
    loop {
        // The same word, or what stands for one or several others
        let (from_old, from_new) =
            if i < old.len() && old.get(i) == new.get(j) { (1, 1) } else { difference(&old[i..], &new[j..])? };
        while let Some(place) = places.next_if(|&place| place < i + from_old || i == old.len()) {
            put(new.get(j + from_new * (place - i) / from_old.max(1)));
        }
        if i == old.len() {
            break;
        }
        (i, j) = (i + from_old, j + from_new);
    }
    out.push_str(&prepared[taken..]);
    Some(out)
}

/// How many words of two texts differ before they go on alike.
fn difference(old: &[&str], new: &[&str]) -> Option<(usize, usize)> {
    let alike = |a: usize, b: usize| match (old.get(a), new.get(b)) {
        (None, None) => true,
        // Two words in a row: one may be anywhere by chance
        (Some(x), Some(y)) if x == y => old.get(a + 1) == new.get(b + 1) || a + 1 == old.len() || b + 1 == new.len(),
        _ => false,
    };
    (0..=LONGEST_DIFFERENCE.min(old.len() + new.len()))
        .flat_map(|sum| (0..=sum).map(move |a| (a, sum - a)))
        .find(|&(a, b)| alike(a, b))
}
