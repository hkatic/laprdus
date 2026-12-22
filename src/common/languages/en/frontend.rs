//! One clause of English text to phones: the words, how each is said in the
//! accent, what they do to one another when they meet, and which of them
//! carry the melody.

use super::accent::Accent;
use super::function::{self, Function, Kind};
use super::lexicon::{self, Use};
use super::mapping::{self, Sound};
use super::tokens::{self, Reading};
use super::{acoustics, dia, g2p, numerals, phones, words};
use crate::formant::phones::{Accent as PitchAccent, Ph, PhClass, Phone};
use crate::prosody::{ClauseKind, Utterance};
use crate::text::Punctuation;
use crate::text::frontend::UserLexicon;
use crate::text::marks::{FOCUS_MARK, ITEM_BREAK_MARK, LETTER_CODE_MARK, MINOR_BREAK_MARK, STYLE_MARK, TUNE_MARK};

/// The tunes English tells apart beyond the kinds of a clause
/// (`Utterance::tune`).
pub(super) mod tune {
    /// The tune of the clause's kind.
    pub const PLAIN: u8 = 0;
    /// A question with the word order of a statement (You finished the
    /// report?).
    pub const DECLARATIVE_QUESTION: u8 = 1;
    /// An item of a list that goes on (apples, pears, ...).
    pub const LIST_ITEM: u8 = 2;
    /// A tag after a statement (..., isn't it?).
    pub const TAG: u8 = 3;
    /// A name called after a sentence (Where are you going, Willy?).
    pub const VOCATIVE: u8 = 4;
    /// A statement that goes on and holds the floor with a rise (Australian
    /// English; `text::mark_clauses()` says where).
    pub const HIGH_RISE: u8 = 5;
    /// The fall of a statement where the clause ends at a comma (the
    /// sentence before a tag).
    pub const FALL: u8 = 6;

    /// The tune a letter after `TUNE_MARK` stands for.
    pub fn of_letter(letter: char) -> u8 {
        match letter {
            'l' => LIST_ITEM,
            't' => TAG,
            'v' => VOCATIVE,
            'r' => HIGH_RISE,
            'S' => FALL,
            _ => PLAIN,
        }
    }
}

/// How much a syllable stands out (`Phone::prominence`, on every phone of
/// the syllable).
pub(super) mod prominence {
    /// No stress.
    pub const NONE: u8 = 0;
    /// Secondary stress.
    pub const SECONDARY: u8 = 1;
    /// The stressed syllable of a word that carries no accent of the melody:
    /// a function word in its strong form, a word after the nucleus.
    pub const STRESSED: u8 = 2;
    /// ... of a word with an accent before the nucleus.
    pub const ACCENTED: u8 = 3;
    /// ... of the word that carries the nucleus, the last and main accent.
    pub const NUCLEUS: u8 = 4;
    /// ... of a nucleus the text marks as the word the sentence is about.
    pub const FOCUS: u8 = 5;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemKind {
    Word,
    /// A letter read by its name.
    Letter,
    /// The s of a plural after letters (PDFs).
    Plural,
}

/// A word of the clause on its way to phones.
#[derive(Clone, Debug)]
struct Item {
    /// In small letters.
    text: String,
    kind: ItemKind,
    /// Written with a capital first letter.
    capital: bool,
    /// One letter written on its own (the B of "A B C", the article of "a
    /// cat").
    lone: bool,
    /// A short pause stands before it; `true` for the longer one between two
    /// items.
    pause: Option<bool>,
    /// The word for a sign (@, a slash).
    sign: bool,
    /// A letter of a designation (`LETTER_CODE_MARK`: U.S., A17).
    code: bool,
    /// Written together with the item before it.
    attached: bool,
    /// The user's pause between words stands before it.
    word_pause: bool,
    /// How many changes of style (`STYLE_MARK`) stand before it.
    style: u16,
    /// Marked as the word the sentence is about.
    focus: bool,
    function: Option<&'static Function>,
    /// A function word in its strong form.
    strong: bool,
    /// Never weaken this item (symbol names such as `@`, camelCase parts).
    forced_strong: bool,
    /// Exact diaphonemic override for a context-specific token (e.g. `résumé`,
    /// hyphenated prefix `re-`).
    override_form: Option<&'static str>,
    sounds: mapping::Word,
}

impl Item {
    fn new(text: String, kind: ItemKind) -> Self {
        Self {
            text,
            kind,
            capital: false,
            lone: false,
            pause: None,
            sign: false,
            code: false,
            attached: false,
            word_pause: false,
            style: 0,
            focus: false,
            function: None,
            strong: false,
            forced_strong: false,
            override_form: None,
            sounds: mapping::Word::default(),
        }
    }

    /// Carries an accent of the melody: every word but a function word in
    /// its weak or strong form.
    fn is_content(&self) -> bool {
        self.function.is_none() && self.kind != ItemKind::Plural
    }

    fn begins_with_vowel(&self) -> bool {
        self.sounds.sounds.first().is_some_and(|sound| sound.ph.is_vowel())
    }
}

/// Whether a word is one the tokenizer may trust to be a word: the lexicon
/// has it, or has it without a regular ending, or has its two parts
/// (touchscreen, which no run of consonants would let pass as a word).
pub(super) fn known(word: &str) -> bool {
    lexicon::lookup(word).is_some()
        || function::find(word).is_some()
        || derived(word, Accent::Us).is_some()
        || compound(word, Accent::Us).is_some()
}

/// The words of a clause as written, and the tune `text::mark_clauses()`
/// wrote after them.
fn tokenize(text: &[char], accent: Accent) -> (Vec<Item>, Option<char>) {
    // Capitals throughout (a heading, a button): two or more words in
    // capitals and none in small letters
    let mut capitals = 0;
    let mut small = false;
    for token in text.split(|c| c.is_whitespace()) {
        let letters = token.iter().filter(|c| c.is_alphabetic()).count();
        if token.iter().any(|c| c.is_lowercase()) {
            small = true;
        } else if letters >= 2 {
            capitals += 1;
        }
    }
    let caps_context = capitals >= 2 && !small;

    let mut items: Vec<Item> = Vec::new();
    let mut pause: Option<bool> = None;
    let mut focus = false;
    let mut marked_tune = None;
    let mut style = 0u16;
    let mut finished = 0;
    let mut i = 0;
    let push = |items: &mut Vec<Item>, mut item: Item, pause: &mut Option<bool>, focus: &mut bool| {
        item.pause = pause.take();
        item.focus = std::mem::take(focus);
        items.push(item);
    };
    while i < text.len() {
        finish_token(&mut items, &mut finished, style);
        let c = text[i];
        match c {
            STYLE_MARK => {
                style = style.saturating_add(1);
                i += 1;
                continue;
            }
            MINOR_BREAK_MARK => {
                pause = Some(pause.unwrap_or(false));
                i += 1;
                continue;
            }
            ITEM_BREAK_MARK => {
                pause = Some(true);
                i += 1;
                continue;
            }
            FOCUS_MARK => {
                focus = true;
                i += 1;
                continue;
            }
            TUNE_MARK => {
                marked_tune = text.get(i + 1).copied();
                i += 2;
                continue;
            }
            LETTER_CODE_MARK => {
                if let Some(letter) = text.get(i + 1).copied().and_then(words::base_letter) {
                    let item = Item { code: true, ..Item::new(letter.to_string(), ItemKind::Letter) };
                    push(&mut items, item, &mut pause, &mut focus);
                    i += 2;
                } else {
                    i += 1;
                }
                continue;
            }
            c if c.is_whitespace() => {
                i += 1;
                continue;
            }
            _ => {}
        }
        let begin = i;
        while i < text.len()
            && !text[i].is_whitespace()
            && !matches!(
                text[i],
                MINOR_BREAK_MARK | ITEM_BREAK_MARK | FOCUS_MARK | LETTER_CODE_MARK | TUNE_MARK | STYLE_MARK
            )
        {
            i += 1;
        }
        let token: String = text[begin..i].iter().collect();
        let token = token
            .replace(['\u{2019}', '\u{02BC}'], "'")
            .replace(['\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2212}', '\u{00AD}'], "-")
            .replace(['\u{200B}', '\u{2060}', '\u{FEFF}'], "");
        // Trim surrounding non-alphanumeric punctuation to check whole-token
        // compounds (Wi-Fi, WiFi, sci-fi, hi-fi, YouTube, WhatsApp, résumé)
        // that would be mispronounced if split on hyphens or camelCase.
        let core_start = token.find(|c: char| c.is_alphanumeric()).unwrap_or(token.len());
        let core_end = token
            .rfind(|c: char| c.is_alphanumeric())
            .map_or(core_start, |p| p + token[p..].chars().next().map_or(0, char::len_utf8));
        let core = &token[core_start..core_end];
        let core_lower = core.to_lowercase();
        let whole_override: Option<(&str, Option<&'static str>)> = match core_lower.as_str() {
            "wi-fi" | "wifi" => Some(("wifi", None)),
            "wi-fi's" | "wifi's" | "wi-fis" | "wifis" => Some(("wifis", Some("w'Yf%Yz"))),
            "sci-fi" | "scifi" => Some(("scifi", None)),
            "sci-fi's" | "scifi's" => Some(("scifis", Some("s'Yf%Yz"))),
            "hi-fi" | "hifi" => Some(("hifi", None)),
            "hi-fi's" | "hifi's" => Some(("hifis", Some("h'Yf%Yz"))),
            "youtube" => Some(("youtube", None)),
            "whatsapp" => Some(("whatsapp", None)),
            "postgresql" => Some(("postgresql", Some("p'ostgr%Eskj%u'El"))),
            "résumé" | "resumé" | "résume" => Some(("resume", Some("r'Ez@m%e"))),
            "résumés" | "resumés" => Some(("resumes", Some("r'Ez@m%ez"))),
            _ => None,
        };
        if let Some((word, form)) = whole_override {
            let mut item = Item::new(word.to_string(), ItemKind::Word);
            item.capital = core.chars().next().is_some_and(char::is_uppercase);
            item.override_form = form;
            push(&mut items, item, &mut pause, &mut focus);
            continue;
        }
        let parts = tokens::split_token(&token, &known, caps_context);
        let count = parts.len();
        let has_hyphen = parts.iter().any(|p| p.reading == Reading::Separator && p.text.contains('-'));
        for (k, part) in parts.iter().enumerate() {
            match part.reading {
                Reading::Word => {
                    let word = part.text.trim_matches('\'').to_lowercase();
                    if word.is_empty() {
                        continue;
                    }
                    // A capital A that does not begin the clause is the
                    // letter (vitamin A, plan A), a small one the article
                    let lone_capital_a = part.text == "A" && count == 1 && !items.is_empty();
                    let mut item = Item::new(word, if lone_capital_a { ItemKind::Letter } else { ItemKind::Word });
                    item.capital = part.text.chars().next().is_some_and(char::is_uppercase);
                    item.lone = count == 1 && part.text.chars().count() == 1;
                    // Inside a camelCase token without hyphens (MySQL, OneDrive),
                    // or as the trailing particle of a hyphenated compound
                    // (sign-in, check-in, built-in, add-on), do not reduce parts
                    // as weak function words.
                    let after_hyphen = k >= 2
                        && parts[k - 1].reading == Reading::Separator
                        && parts[k - 1].text == "-"
                        && parts[k - 2].reading == Reading::Word;
                    if (count > 1 && !has_hyphen) || after_hyphen {
                        item.forced_strong = true;
                    }
                    // Hyphenated prefixes (re-enter, re-open, de-duplicate,
                    // bi-weekly, tri-state, co-op): keep their prefix vowel
                    // instead of homographs like musical note "re" (/reɪ/).
                    let before_hyphen =
                        parts.get(k + 1).is_some_and(|next| next.reading == Reading::Separator && next.text == "-")
                            && parts.get(k + 2).is_some_and(|after| after.reading == Reading::Word);
                    if before_hyphen {
                        item.override_form = match item.text.as_str() {
                            "re" => Some("r'i"),
                            "de" => Some("d'i"),
                            "bi" => Some("b'Y"),
                            "tri" => Some("tr'Y"),
                            "co" => Some("k'o"),
                            _ => None,
                        };
                    }
                    push(&mut items, item, &mut pause, &mut focus);
                }
                Reading::Letters => {
                    let lone = count == 1 && part.text.chars().count() == 1;
                    for letter in part.text.chars() {
                        // A letter of another alphabet has no English name
                        if let Some(base) = words::base_letter(letter) {
                            let mut item = Item::new(base.to_string(), ItemKind::Letter);
                            item.capital = letter.is_uppercase();
                            item.lone = lone;
                            push(&mut items, item, &mut pause, &mut focus);
                        }
                    }
                }
                Reading::Plural => push(&mut items, Item::new("s".into(), ItemKind::Plural), &mut pause, &mut focus),
                Reading::Digits => {
                    // Digits inside a token (HTML5, IPv6, MP3): one or two as
                    // a number, more one by one
                    let digits = part.text;
                    let words = if digits.len() <= 2 && !(digits.len() == 2 && digits.starts_with('0')) {
                        numerals::cardinal(digits, accent)
                    } else {
                        numerals::by_digit(digits)
                    };
                    for word in words.split(' ') {
                        push(&mut items, Item::new(word.to_string(), ItemKind::Word), &mut pause, &mut focus);
                    }
                }
                Reading::Separator => {
                    let inside = k > 0 && k + 1 < count;
                    for sign in part.text.chars() {
                        // A period, a colon and a slash are read only between
                        // the parts of a token (index.html, and/or); a hyphen
                        // and an underscore are never read
                        let named = match sign {
                            '.' | ':' | '/' | '\u{2024}' if !inside => None,
                            '_' | '-' | '\'' => None,
                            sign => words::symbol_name(sign, accent),
                        };
                        for word in named.into_iter().flat_map(|name| name.split(' ')) {
                            let mut item = Item::new(word.to_string(), ItemKind::Word);
                            item.forced_strong = true;
                            item.sign = true;
                            push(&mut items, item, &mut pause, &mut focus);
                        }
                    }
                }
            }
        }
    }
    finish_token(&mut items, &mut finished, style);
    merge_compounds(&mut items);
    letter_runs(&mut items);
    (items, marked_tune)
}

/// What the items made of one token share: their style, and that they are
/// written together, but for the words of a sign between them.
fn finish_token(items: &mut [Item], finished: &mut usize, style: u16) {
    let first = std::mem::replace(finished, items.len());
    for k in first..items.len() {
        items[k].style = style;
        items[k].attached = k > first && !items[k].sign && !items[k - 1].sign;
    }
}

/// Puts the user's pause between the words: not inside what is written
/// together, nor between the letters of a designation and its number.
fn pause_between_words(items: &mut [Item]) {
    for i in 1..items.len() {
        let (before, item) = (&items[i - 1], &items[i]);
        let designation = before.code && (item.code || numerals::is_number_word(&item.text));
        items[i].word_pause = !item.attached && !designation && item.kind != ItemKind::Plural;
    }
}

/// Merge two-word forms created when a screen reader (e.g. VoiceOver) strips a
/// hyphen into a space ("Wi Fi", "sci fi", "hi fi"), keeping proper compound
/// stress and pronunciation.
fn merge_compounds(items: &mut Vec<Item>) {
    let mut i = 0;
    while i + 1 < items.len() {
        let joined =
            items[i].kind == ItemKind::Word && items[i + 1].kind == ItemKind::Word && items[i + 1].pause.is_none();
        if joined {
            let merged: Option<(&str, Option<&'static str>)> =
                match (items[i].text.as_str(), items[i + 1].text.as_str()) {
                    ("wi", "fi") => Some(("wifi", None)),
                    ("wi", "fi's" | "fis") => Some(("wifis", Some("w'Yf%Yz"))),
                    ("sci", "fi") => Some(("scifi", None)),
                    ("hi", "fi") => Some(("hifi", None)),
                    _ => None,
                };
            if let Some((word, form)) = merged {
                items[i].text = word.to_string();
                items[i].override_form = form;
                items[i].focus |= items[i + 1].focus;
                items.remove(i + 1);
                continue;
            }
        }
        i += 1;
    }
}

/// Letters written one by one are all letters: the A of "A B C" is no
/// article and the I of "B V I" no pronoun. Three or more lone letters in a
/// row are, where one of them can only be a letter; of two, an a before a
/// letter in the same case ("a b", "A B": but "a B" is a grade with its
/// article, and "plan B I think" keeps its pronoun).
fn letter_runs(items: &mut [Item]) {
    let mut begin = 0;
    while begin < items.len() {
        if !items[begin].lone {
            begin += 1;
            continue;
        }
        let mut end = begin + 1;
        while end < items.len() && items[end].lone && items[end].pause.is_none() {
            end += 1;
        }
        let run = &mut items[begin..end];
        let letters = run.iter().filter(|item| item.kind == ItemKind::Letter).count();
        let all = match run.len() {
            1 => false,
            2 => {
                run[0].text == "a"
                    && run[1].kind == ItemKind::Letter
                    && run[1].text != "a"
                    && run[0].capital == run[1].capital
            }
            _ => letters > 0,
        };
        if all {
            for item in run {
                item.kind = ItemKind::Letter;
            }
        }
        begin = end;
    }
}

/// The sound a plural s, a possessive 's or a third person s has after a
/// sound: [ɪz] after a sibilant, [s] after another voiceless sound, [z]
/// elsewhere.
fn s_ending(last: u8) -> &'static str {
    match last {
        b's' | b'z' | b'S' | b'Z' | b'c' | b'J' => "Iz",
        b'p' | b't' | b'k' | b'f' | b'T' => "s",
        _ => "z",
    }
}

/// ... and the past -ed: [ɪd] after t and d, [t] after another voiceless
/// sound, [d] elsewhere.
fn ed_ending(last: u8) -> &'static str {
    match last {
        b't' | b'd' => "Id",
        b'p' | b'k' | b'f' | b'T' | b's' | b'S' | b'c' => "t",
        _ => "d",
    }
}

fn last_sound(form: &str) -> u8 {
    form.bytes().rev().find(|&c| c != dia::PRIMARY && c != dia::SECONDARY).unwrap_or(0)
}

/// The form of a word the lexicon has, for an accent and a use.
fn listed(word: &str, accent: Accent, wanted: Option<Use>) -> Option<String> {
    lexicon::lookup(word).and_then(|entry| entry.form(accent, wanted)).map(str::to_string)
}

/// A word the lexicon does not have, as a word it has with an ending: the
/// regular endings of English, each with the sound the stem's last sound
/// gives it.
fn derived(word: &str, accent: Accent) -> Option<String> {
    let stem_of = |stem: &str| listed(stem, accent, None);
    let with = |stem: Option<String>, ending: &dyn Fn(u8) -> &'static str| {
        stem.map(|form| {
            let ending = ending(last_sound(&form));
            format!("{form}{ending}")
        })
    };
    // The stems an ending may stand on: as written, with a silent e
    // restored, with a doubled consonant single, with y for i
    let stems = |base: &str| -> Vec<String> {
        let mut stems = vec![base.to_string(), format!("{base}e")];
        let bytes = base.as_bytes();
        if bytes.len() >= 2 && bytes[bytes.len() - 1] == bytes[bytes.len() - 2] {
            stems.push(base[..base.len() - 1].to_string());
        }
        if let Some(stem) = base.strip_suffix('i') {
            stems.push(format!("{stem}y"));
        }
        stems
    };
    let first = |base: &str| stems(base).iter().find_map(|stem| stem_of(stem));

    if let Some(base) = word.strip_suffix("'s").or_else(|| word.strip_suffix("s'")) {
        let stem = stem_of(base).or_else(|| derived(base, accent));
        return with(stem, &s_ending);
    }
    if let Some(base) = word.strip_suffix("ies") {
        if let Some(form) = stem_of(&format!("{base}y")) {
            return Some(format!("{form}z"));
        }
    }
    if let Some(base) = word.strip_suffix("es") {
        if let Some(form) = stem_of(base) {
            return with(Some(form), &s_ending);
        }
    }
    if let Some(base) = word.strip_suffix('s') {
        if !base.ends_with('s') {
            if let Some(form) = stem_of(base) {
                return with(Some(form), &s_ending);
            }
        }
    }
    if let Some(base) = word.strip_suffix("ed") {
        if let Some(form) = first(base) {
            return with(Some(form), &ed_ending);
        }
    }
    if let Some(base) = word.strip_suffix("ing") {
        if let Some(form) = first(base) {
            return Some(format!("{form}IN"));
        }
    }
    for (suffix, sound) in [
        ("ly", "ly"),
        ("ness", "n@s"),
        ("less", "l@s"),
        ("ful", "f@l"),
        ("ment", "m@nt"),
        ("er", "@r"),
        ("est", "Ist"),
        ("ers", "@rz"),
        ("ings", "INz"),
    ] {
        if let Some(base) = word.strip_suffix(suffix) {
            if base.len() >= 3 {
                if let Some(form) = first(base) {
                    return Some(format!("{form}{sound}"));
                }
            }
        }
    }
    None
}

/// The use of a word that is said differently as a noun and as a verb, by
/// the word before it. The words are few and the cue is the commonest one:
/// *to* and the helping verbs stand before a verb, the articles and their
/// like before a noun or adjective.
fn use_after(previous: Option<&str>, word: &str, next: Option<&str>, past_clause: bool) -> Option<Use> {
    let before_verb = [
        "to",
        "will",
        "would",
        "can",
        "could",
        "should",
        "must",
        "may",
        "might",
        "shall",
        "don't",
        "doesn't",
        "didn't",
        "won't",
        "can't",
        "couldn't",
        "wouldn't",
        "shouldn't",
        "let's",
        "i",
        "you",
        "we",
        "they",
        "who",
        "not",
        "please",
        "i'll",
        "you'll",
        "we'll",
        "they'll",
        "he'll",
        "she'll",
        "it'll",
        "cannot",
    ];
    let before_noun = [
        "a", "an", "the", "my", "your", "his", "her", "its", "our", "their", "this", "that", "these", "those", "no",
        "some", "any", "each", "every", "of", "in", "on", "for", "with", "by", "new", "old", "first", "last", "world",
        "daily", "common", "general", "public", "personal", "private", "heavy", "wide", "full", "good", "best",
        "single", "dual", "fair", "free", "regular", "normal", "proper", "safe", "easy",
    ];
    let after_have =
        ["have", "has", "had", "having", "was", "were", "been", "be", "is", "are", "i've", "you've", "we've"];
    if word == "read" {
        // The past form after have and be, and in a clause that names a past
        // time (I read it yesterday); not after to and the helping verbs
        return match previous {
            Some(previous) if after_have.contains(&previous) => Some(Use::Past),
            Some(previous)
                if before_verb.contains(&previous) && !matches!(previous, "i" | "you" | "we" | "they" | "who") =>
            {
                None
            }
            _ if past_clause => Some(Use::Past),
            _ => None,
        };
    }
    // The metal, by what is made of it or said of it (a lead pipe, lead
    // poisoning, lead-free); every other lead is the verb and its noun
    if word == "lead" {
        let of_lead = [
            "pipe",
            "pipes",
            "paint",
            "poisoning",
            "pencil",
            "pencils",
            "shot",
            "crystal",
            "acid",
            "free",
            "weight",
            "weights",
            "content",
            "exposure",
            "battery",
            "batteries",
            "ore",
            "mine",
            "mines",
            "dust",
            "level",
            "levels",
        ];
        if next.is_some_and(|next| of_lead.contains(&next)) {
            return Some(Use::Other);
        }
        // and what something is made of or likened to, where no noun follows
        // for lead to describe (made of lead, as heavy as lead; not the role
        // of lead singer). Not measured on a corpus: provisional
        let stuff = matches!(previous, Some("of" | "as" | "molten" | "contains" | "contain" | "containing"));
        let alone = next.is_none_or(|next| function::find(next).is_some());
        return (stuff && alone).then_some(Use::Other);
    }
    match previous {
        // The first word of a clause before an article or a pronoun is a
        // command: Record the meeting. Present your ticket.
        None => next.filter(|next| function::begins_noun_phrase(next)).map(|_| Use::Verb),
        Some(previous) if before_verb.contains(&previous) => Some(Use::Verb),
        Some(previous) if before_noun.contains(&previous) => Some(Use::Noun),
        _ => None,
    }
}

/// How a word's form is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Known {
    /// The lexicon has the word.
    Listed,
    /// A word of the lexicon with a regular ending.
    Derived,
    /// Two words of the lexicon written as one.
    Compound,
    /// Read by the letter-to-sound rules: a prediction.
    Predicted,
}

/// The form of a word that is no function word, and how it is known: the
/// lexicon, a word of the lexicon with an ending, two of its words written
/// as one, and last the letter-to-sound rules. `None` for a word even the
/// rules cannot read (no vowel letter): it is spelled.
pub(super) fn pronounce_known(
    word: &str,
    accent: Accent,
    previous: Option<&str>,
    next: Option<&str>,
    past_clause: bool,
) -> Option<(String, Known)> {
    if let Some(entry) = lexicon::lookup(word) {
        let wanted = if entry.is_heteronym(accent) {
            // The adjective where the entry has one and the word before
            // tells it (I am content, it is invalid, a very minute detail)
            let describing = [
                "am", "is", "are", "was", "were", "be", "been", "very", "so", "quite", "too", "more", "most", "feel",
                "feels", "felt", "seem", "seems", "seemed",
            ];
            if previous.is_some_and(|previous| describing.contains(&previous)) && entry.has_use(accent, Use::Adjective)
            {
                Some(Use::Adjective)
            } else {
                // After an article a word that has no noun's form is the
                // adjective before its noun (a live show, a close friend)
                use_after(previous, word, next, past_clause).map(|wanted| {
                    if wanted == Use::Noun && !entry.has_use(accent, Use::Noun) && entry.has_use(accent, Use::Adjective)
                    {
                        Use::Adjective
                    } else {
                        wanted
                    }
                })
            }
        } else {
            None
        };
        return entry.form(accent, wanted).map(|form| (form.to_string(), Known::Listed));
    }
    if let Some(form) = derived(word, accent) {
        return Some((form, Known::Derived));
    }
    if let Some(form) = compound(word, accent) {
        return Some((form, Known::Compound));
    }
    let folded = fold(word);
    if folded != word {
        if let Some(entry) = lexicon::lookup(&folded) {
            return entry.form(accent, None).map(|form| (form.to_string(), Known::Listed));
        }
        if let Some(form) = derived(&folded, accent) {
            return Some((form, Known::Derived));
        }
        if let Some(form) = compound(&folded, accent) {
            return Some((form, Known::Compound));
        }
    }
    g2p::read(&folded).map(|form| (form, Known::Predicted))
}

fn pronounce(
    word: &str,
    accent: Accent,
    previous: Option<&str>,
    next: Option<&str>,
    past_clause: bool,
) -> Option<String> {
    pronounce_known(word, accent, previous, next, past_clause).map(|(form, _)| form)
}

/// Whether a clause names a past time: yesterday, ago, last night, last
/// week. It tells the past of *read*, which is written as its present.
fn names_past_time(items: &[Item]) -> bool {
    items.iter().enumerate().any(|(i, item)| match item.text.as_str() {
        "yesterday" | "ago" => true,
        "last" => items.get(i + 1).is_some_and(|next| {
            matches!(
                next.text.as_str(),
                "night"
                    | "week"
                    | "month"
                    | "year"
                    | "time"
                    | "summer"
                    | "winter"
                    | "spring"
                    | "autumn"
                    | "fall"
                    | "monday"
                    | "tuesday"
                    | "wednesday"
                    | "thursday"
                    | "friday"
                    | "saturday"
                    | "sunday"
            )
        }),
        _ => false,
    })
}

/// A word for the letter-to-sound rules: its letters without their marks
/// (café, naïve), an apostrophe left out.
fn fold(word: &str) -> String {
    word.chars().filter(|&c| c != '\'').map(|c| words::base_letter(c).unwrap_or(c)).collect()
}

/// A word the lexicon does not have, as two words it has, written as one
/// (touchscreen, voiceover): the parts of at least three letters each, the
/// split with the longest first part, the second part with a regular ending
/// too. The main stress is the first part's, as in most English compounds
/// written as one word; the second part's becomes secondary.
fn compound(word: &str, accent: Accent) -> Option<String> {
    if !word.is_ascii() || word.len() < 6 {
        return None;
    }
    (3..=word.len() - 3).rev().find_map(|at| {
        let (first, second) = word.split_at(at);
        // (a function word is no part of a compound: "thereat", "fortune")
        if function::find(first).is_some() || function::find(second).is_some() {
            return None;
        }
        let first = listed(first, accent, None)?;
        let second = listed(second, accent, None).or_else(|| derived(second, accent))?;
        Some(format!("{first}{}", second.replace(dia::PRIMARY as char, &(dia::SECONDARY as char).to_string())))
    })
}

/// Whether a function word is said in its strong form.
fn is_strong(items: &[Item], i: usize, entry: &Function) -> bool {
    let item = &items[i];
    let next = items.get(i + 1).filter(|next| next.pause.is_none());
    let next_word = next.map(|next| next.text.as_str());
    // Alone, the word is named, not used
    if items.len() == 1 || item.focus || item.forced_strong {
        return true;
    }
    let last = next.is_none();
    // Main-predicate copula ("How are you?", "Where are they?", "Who is she?",
    // "How was it?") or clause-opening inverted auxiliary ("Are you ready?",
    // "Is it working?"): keep the full clear vowel so "are" never vanishes.
    let no_content_after =
        items[i + 1..].iter().all(|later| later.pause.is_none() && function::find(&later.text).is_some());
    let opens_question = i == 0 && next_word.is_some_and(function::is_subject);
    match (entry.word, entry.kind) {
        ("that", _) => !(i > 0 && next_word.is_some_and(function::is_subject)),
        ("there", _) => !next_word.is_some_and(function::follows_existential_there),
        ("have" | "has" | "had", _) => last || opens_question || next_word.is_some_and(function::begins_noun_phrase),
        ("are" | "am" | "was" | "were", _) => last || no_content_after || opens_question,
        // A preposition or a helping verb with nothing after it is stranded:
        // What are you looking at? Yes, I can.
        (_, Kind::Preposition | Kind::Auxiliary) => last,
        _ => false,
    }
}

/// The sounds of every item in the accent.
fn read_items(items: &mut [Item], accent: Accent, user: Option<&UserLexicon>) {
    // The user's own way of saying a word comes before everything else
    let bit = crate::text::frontend::user_lexicon::language_bit(accent.language());
    let users = |word: &str| -> Option<String> {
        let entries = user?.english.get(word)?;
        entries.iter().rev().find(|(languages, _)| languages & bit != 0).map(|(_, form)| form.clone())
    };
    let past_clause = names_past_time(items);
    // From the last word to the first: the, to and and are said by the
    // sound the next word begins with
    for i in (0..items.len()).rev() {
        let previous = i.checked_sub(1).map(|p| items[p].text.clone());
        let next = items.get(i + 1).map(|next| next.text.clone());
        let next_vowel = items.get(i + 1).is_some_and(|next| next.pause.is_none() && next.begins_with_vowel());
        let item = &items[i];
        let form: String = match item.kind {
            ItemKind::Letter => {
                words::letter_form(item.text.chars().next().unwrap_or('a'), accent).unwrap_or("").to_string()
            }
            ItemKind::Plural => String::new(),
            ItemKind::Word => {
                if let Some(override_form) = item.override_form {
                    override_form.to_string()
                } else {
                    match function::find(&item.text).filter(|_| users(&item.text).is_none()) {
                        Some(entry) => {
                            let strong = is_strong(items, i, entry);
                            let form = if strong {
                                entry
                                    .strong
                                    .split('|')
                                    .find_map(|form| match form.split_once(':') {
                                        Some((tags, form)) => tags.as_bytes().contains(&accent.tag()).then_some(form),
                                        None => Some(form),
                                    })
                                    .unwrap_or(entry.weak)
                            } else if next_vowel && !entry.weak_before_vowel.is_empty() {
                                entry.weak_before_vowel
                            } else {
                                entry.weak
                            };
                            items[i].function = Some(entry);
                            items[i].strong = strong;
                            form.to_string()
                        }
                        None => match users(&item.text).or_else(|| {
                            pronounce(&item.text, accent, previous.as_deref(), next.as_deref(), past_clause)
                        }) {
                            Some(form) => form,
                            // A word nothing knows: its letters by name. (The rules
                            // for unseen words come in their place.)
                            None => {
                                let mut form = String::new();
                                for letter in item.text.chars().filter_map(words::base_letter) {
                                    form.push_str(words::letter_form(letter, accent).unwrap_or(""));
                                }
                                form
                            }
                        },
                    }
                }
            }
        };
        items[i].sounds = mapping::sounds(&dia::parse(&form), accent);
    }
    // The s of a plural joins the letters before it
    for i in 1..items.len() {
        if items[i].kind == ItemKind::Plural {
            let ending = match items[i - 1].sounds.sounds.last().map(|sound| sound.ph) {
                Some(Ph::EnS | Ph::EnZ | Ph::EnSh | Ph::EnZh | Ph::EnCh | Ph::EnJh) => "Iz",
                Some(Ph::EnP | Ph::EnT | Ph::EnK | Ph::EnF | Ph::EnTh) => "s",
                _ => "z",
            };
            let mut ending = mapping::sounds(&dia::parse(ending), accent).sounds;
            items[i - 1].sounds.sounds.append(&mut ending);
            items[i - 1].sounds.linking_r = false;
        }
    }
}

/// What the words do to one another and to their own t and d: the r that
/// links, the tap, the glottal stop. `docs/english.md`, "Connected speech",
/// has the source of every rule.
fn connect(items: &mut [Item], accent: Accent) {
    let count = items.len();
    for i in 0..count {
        let next_joined = i + 1 < count
            && items[i + 1].pause.is_none()
            && !items[i + 1].word_pause
            && items[i + 1].kind != ItemKind::Plural;
        let next_first = if next_joined { items[i + 1].sounds.sounds.first().copied() } else { None };
        let next_stressed = next_joined && first_syllable_is_stressed(&items[i + 1]);

        // The linking r of British and Australian English: far away, better
        // off. (No r is put where the spelling has none: law and order.)
        if items[i].sounds.linking_r && next_first.is_some_and(|next| next.ph.is_vowel()) {
            items[i].sounds.sounds.push(Sound { ph: Ph::EnR, stress: 0, syllabic: false });
            items[i].sounds.linking_r = false;
        }

        let sounds = &mut items[i].sounds.sounds;
        let len = sounds.len();
        for k in 1..len {
            if !matches!(sounds[k].ph, Ph::EnT | Ph::EnD) {
                continue;
            }
            let before = sounds[k - 1];
            let after = if k + 1 < len { Some(sounds[k + 1]) } else { None };
            let last = k + 1 == len;
            let after_vowel = before.ph.is_vowel();
            let after_r = before.ph == Ph::EnR;
            let voiceless = sounds[k].ph == Ph::EnT;

            // t before a syllabic n is the glottal stop in all three accents
            // (button, cotton; Roach 2004, Cox and Palethorpe 2007,
            // Merriam-Webster's guide)
            if voiceless && (after_vowel || after_r) && after.is_some_and(|after| after.syllabic && after.ph == Ph::EnN)
            {
                sounds[k].ph = Ph::EnGlottal;
                continue;
            }

            // The tap of General American and Australian English: t and d
            // after a vowel (or r) and before a vowel without stress or a
            // syllabic l (water, ladder, bottle), and at the end of a word
            // before a word that begins with a vowel (get a, ride on): any
            // vowel in Australian English (Cox and Palethorpe 2007: "get
            // out"), one without stress in American, where the sources read
            // do not settle the stressed one
            if accent != Accent::Gb && (after_vowel || after_r) {
                // (the last vowel of tomato, potato, photo is not reduced and
                // not stressed: the dictionary's secondary stress on a
                // word's last GOAT right after the stressed syllable does
                // not keep the tap away)
                let final_goat = k + 2 == len
                    && after.is_some_and(|after| after.ph == Ph::EnGoat && after.stress == 2)
                    && before.stress == 1;
                let inside = final_goat
                    || after.is_some_and(|after| {
                        after.ph.is_vowel() && after.stress == 0 || after.syllabic && after.ph == Ph::EnL
                    });
                let across = last
                    && next_first.is_some_and(|next| next.ph.is_vowel() && (accent == Accent::Au || !next_stressed));
                if inside || across {
                    sounds[k].ph = Ph::EnFlap;
                    continue;
                }
            }

            // Glottal reinforcement before syllabic n is handled above; in clear
            // speech synthesis (Eloquence, DECtalk, eSpeak), keeping alveolar /t/
            // before other consonants preserves diction and intelligibility across
            // all three accents instead of dropping /t/ into silent gaps.
        }
    }
}

/// The -teen numbers are stressed on -teen "in most cases", and on their
/// first syllable when the next word is stressed near its first syllable:
/// *ˌfourˈteen*, *ˌfourˈteen eˈleven*, but *ˈfourteen ˈpeople*, *ˈnineteen
/// ˈninety* (Wiktionary, "thirteen" to "nineteen": General American,
/// Received Pronunciation, UK and US; `tools/english/accents.tsv`). The -teen
/// keeps its full vowel and its t (/ˈθɝt.tin/), so this runs after the tap.
/// A word stressed near its first syllable is taken as one whose first
/// syllable has the main stress; a function word in its weak form, a pause
/// or the end of the clause leave the number as it is.
fn shift_teen(items: &mut [Item]) {
    const TEENS: [&str; 7] = ["thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    for i in 0..items.len().saturating_sub(1) {
        let next = &items[i + 1];
        let next_main_first = next.pause.is_none()
            && next.kind == ItemKind::Word
            && !(next.function.is_some() && !next.strong)
            && next.sounds.sounds.iter().find(|sound| sound.is_nucleus()).is_some_and(|sound| sound.stress == 1);
        if items[i].kind != ItemKind::Word || !TEENS.contains(&items[i].text.as_str()) || !next_main_first {
            continue;
        }
        let mut nuclei = items[i].sounds.sounds.iter_mut().filter(|sound| sound.is_nucleus());
        if let Some(first) = nuclei.next() {
            first.stress = 1;
        }
        for later in nuclei {
            later.stress = 0;
        }
    }
}

/// Whether the first syllable of a word is stressed.
fn first_syllable_is_stressed(item: &Item) -> bool {
    !(item.function.is_some() && !item.strong)
        && item.sounds.sounds.iter().find(|sound| sound.is_nucleus()).is_some_and(|sound| sound.stress != 0)
}

/// The consonants a syllable of English may begin with.
fn is_onset(cluster: &[Ph]) -> bool {
    use Ph::{
        EnB as B, EnD as D, EnF as F, EnG as G, EnH as H, EnJ as J, EnK as K, EnL as L, EnM as M, EnN as N, EnP as P,
        EnR as R, EnS as S, EnSh as Sh, EnT as T, EnTh as Th, EnV as V, EnW as W,
    };
    match cluster {
        [] => true,
        [one] => !matches!(one, Ph::EnNg | Ph::EnGlottal),
        [first, second] => match second {
            L => matches!(first, P | B | K | G | F | S),
            R => matches!(first, P | B | T | D | K | G | F | Th | Sh),
            W => matches!(first, T | D | K | G | Th | S),
            J => matches!(first, P | B | T | D | K | G | F | V | M | N | H | L | S | Th),
            P | T | K | M | N | F => *first == S,
            _ => false,
        },
        [first, second, third] => {
            *first == S
                && matches!(second, P | T | K)
                && is_onset(&[*second, *third])
                && !matches!((second, third), (T, L))
        }
        _ => false,
    }
}

/// The syllable of every sound of a word, counted from 0: each consonant
/// between two vowels goes with the vowel after it as far as the consonants
/// may begin a syllable, and a tap or glottal stop made of a t at the end of
/// a syllable stays where it was.
fn syllables(sounds: &[Sound]) -> Vec<usize> {
    let nuclei: Vec<usize> = (0..sounds.len()).filter(|&k| sounds[k].is_nucleus()).collect();
    let mut of = vec![0; sounds.len()];
    for (n, &nucleus) in nuclei.iter().enumerate() {
        of[nucleus] = n;
        let begin = if n == 0 { 0 } else { nuclei[n - 1] + 1 };
        // The longest run of consonants before the nucleus that may begin a
        // syllable
        let mut onset = nucleus;
        if n == 0 {
            onset = 0;
        } else {
            while onset > begin {
                let cluster: Vec<Ph> = sounds[onset - 1..nucleus].iter().map(|sound| sound.ph).collect();
                if !is_onset(&cluster) {
                    break;
                }
                onset -= 1;
            }
        }
        for slot in &mut of[begin..onset] {
            *slot = n.saturating_sub(1);
        }
        for slot in &mut of[onset..nucleus] {
            *slot = n;
        }
    }
    if let Some(&last) = nuclei.last() {
        for slot in &mut of[last + 1..] {
            *slot = nuclei.len() - 1;
        }
    }
    of
}

const WH_WORDS: &[&str] = &["who", "what", "when", "where", "why", "how", "which", "whose", "whom"];
const QUESTION_OPENERS: &[&str] = &[
    "do",
    "does",
    "did",
    "is",
    "are",
    "was",
    "were",
    "am",
    "have",
    "has",
    "had",
    "can",
    "could",
    "will",
    "would",
    "shall",
    "should",
    "may",
    "might",
    "must",
    "isn't",
    "aren't",
    "wasn't",
    "weren't",
    "don't",
    "doesn't",
    "didn't",
    "haven't",
    "hasn't",
    "hadn't",
    "can't",
    "couldn't",
    "won't",
    "wouldn't",
    "shouldn't",
];

/// The kind of the clause and its tune.
fn clause_kind(items: &[Item], punct: Punctuation) -> (ClauseKind, u8) {
    let first = items.first().map(|item| item.text.as_str());
    match punct {
        Punctuation::Question => {
            if items.iter().take(2).any(|item| WH_WORDS.contains(&item.text.as_str())) {
                (ClauseKind::WhQuestion, tune::PLAIN)
            } else if first.is_some_and(|first| QUESTION_OPENERS.contains(&first)) {
                (ClauseKind::YesNoQuestion, tune::PLAIN)
            } else {
                (ClauseKind::YesNoQuestion, tune::DECLARATIVE_QUESTION)
            }
        }
        Punctuation::Exclamation => (ClauseKind::Exclamation, tune::PLAIN),
        Punctuation::Comma | Punctuation::Semicolon | Punctuation::Colon => (ClauseKind::Continuation, tune::PLAIN),
        // Trailing off is no fall to the end: the pitch stays where a comma leaves it
        Punctuation::Ellipsis => (ClauseKind::Continuation, tune::PLAIN),
        Punctuation::Period | Punctuation::None | Punctuation::Newline => (ClauseKind::Statement, tune::PLAIN),
    }
}

/// Words that stand for a noun already named and do not take the main
/// accent (the red one). A choice of this implementation until the rules of
/// the handbooks are read (`docs/english.md`, "Where the main accent falls").
fn avoids_nucleus(item: &Item) -> bool {
    matches!(item.text.as_str(), "one" | "ones") && item.kind == ItemKind::Word
}

/// The word that carries the nucleus: the one marked as the focus (of a
/// marked stretch of several words its last word that is no function word,
/// as in a clause without a mark), else the last word that is not a function
/// word, else the last word said in its strong form, else the last word.
fn nucleus_of(items: &[Item]) -> Option<usize> {
    let spoken = |item: &Item| !item.sounds.sounds.is_empty() && item.kind != ItemKind::Plural;
    let content = |item: &Item| item.is_content() && spoken(item);
    if let Some(first) = items.iter().position(|item| item.focus) {
        let marked = items[first..].iter().take_while(|item| item.focus).count();
        let last = items[first..first + marked].iter().rposition(content);
        return Some(first + last.unwrap_or(0));
    }
    let Some(last) = items.iter().rposition(content) else {
        return items.iter().rposition(|item| item.strong && spoken(item)).or_else(|| items.iter().rposition(spoken));
    };
    if avoids_nucleus(&items[last]) {
        if let Some(before) = items[..last].iter().rposition(content) {
            return Some(before);
        }
    }
    Some(last)
}

/// The words that carry an accent of the melody: the nucleus and the words
/// before it that are no function words, but not one whose stressed syllable
/// stands directly before the stressed syllable of the next accent (big RED
/// house is said BIG red HOUSE). The last is a choice of this implementation:
/// the sources read count 2.1 accents in a phrase (GKC05) and do not say
/// which words lose theirs.
fn accented(items: &[Item], nucleus: Option<usize>) -> Vec<bool> {
    let mut accented = vec![false; items.len()];
    let Some(nucleus) = nucleus else { return accented };
    accented[nucleus] = true;
    // Whether the word's stress is on its last syllable, and the next word's
    // on its first
    let stress_last = |item: &Item| {
        item.sounds.sounds.iter().rfind(|sound| sound.is_nucleus()).is_some_and(|sound| sound.stress == 1)
    };
    let stress_first =
        |item: &Item| item.sounds.sounds.iter().find(|sound| sound.is_nucleus()).is_some_and(|sound| sound.stress == 1);
    let mut next_accent = nucleus;
    for i in (0..nucleus).rev() {
        let item = &items[i];
        if !item.is_content() || item.sounds.sounds.is_empty() {
            continue;
        }
        // Only drop a clashing accent when an earlier content word already
        // anchors the phrase ("big RED house" -> "BIG red HOUSE"). In a
        // two-word phrase or exclamation ("Good morning!", "Great job!"),
        // stripping the first word's accent leaves the opening dead-flat.
        let has_prior_content =
            items[..i].iter().any(|earlier| earlier.is_content() && !earlier.sounds.sounds.is_empty());
        let clash = has_prior_content
            && next_accent == i + 1
            && stress_last(item)
            && stress_first(&items[next_accent])
            && items[i + 1].pause.is_none();
        if !clash {
            accented[i] = true;
            next_accent = i;
        }
    }
    accented
}

/// The phones of the items.
fn build(items: &[Item], accent: Accent) -> Utterance {
    let nucleus = nucleus_of(items);
    let accented = accented(items, nucleus);
    let mut phones: Vec<Phone> = Vec::new();
    let mut syllable_base = 0usize;
    let mut word = 0u16;
    for (index, item) in items.iter().enumerate() {
        let sounds = &item.sounds.sounds;
        if sounds.is_empty() || item.kind == ItemKind::Plural {
            continue;
        }
        let syllable_of = syllables(sounds);
        let count = sounds.iter().filter(|sound| sound.is_nucleus()).count();
        // How much the word's stressed syllable stands out
        let weak = item.function.is_some() && !item.strong && Some(index) != nucleus;
        let top = if weak {
            prominence::NONE
        } else if Some(index) == nucleus {
            if item.focus { prominence::FOCUS } else { prominence::NUCLEUS }
        } else if accented[index] {
            prominence::ACCENTED
        } else {
            prominence::STRESSED
        };
        // A word without a primary stress in its form (a weak form said
        // strong, a word of the lexicon written without one) has it on its
        // first syllable
        let has_primary = sounds.iter().any(|sound| sound.stress == 1);
        let first_nucleus = sounds.iter().position(|sound| sound.is_nucleus());
        let level_of = |k: usize| -> u8 {
            // of the nucleus of the syllable sound k belongs to
            let syllable = syllable_of[k];
            let nucleus = (0..sounds.len()).find(|&n| sounds[n].is_nucleus() && syllable_of[n] == syllable);
            match nucleus.map(|n| (n, sounds[n].stress)) {
                _ if weak => prominence::NONE,
                Some((_, 1)) => top,
                Some((n, _)) if !has_primary && Some(n) == first_nucleus && top != prominence::NONE => top,
                Some((_, 2)) => prominence::SECONDARY,
                _ => prominence::NONE,
            }
        };
        for (k, sound) in sounds.iter().enumerate() {
            let level = level_of(k);
            let is_nucleus = sound.is_nucleus();
            phones.push(Phone {
                ph: sound.ph,
                nucleus: is_nucleus,
                stressed: is_nucleus && level >= prominence::SECONDARY,
                word_start: k == 0,
                break_before: k == 0 && item.pause.is_some() && !phones.is_empty(),
                item_break: k == 0 && item.pause == Some(true) && !phones.is_empty(),
                word_pause: k == 0 && item.word_pause && !phones.is_empty(),
                style: item.style,
                accent: if is_nucleus && level >= prominence::ACCENTED {
                    PitchAccent::Neutral
                } else {
                    PitchAccent::None
                },
                prominence: level,
                word,
                syllable: i16::try_from(syllable_base + syllable_of[k]).unwrap_or(i16::MAX),
                word_syllables: u8::try_from(count.max(1)).unwrap_or(u8::MAX),
                ..Phone::default()
            });
        }
        syllable_base += count.max(1);
        word = word.saturating_add(1);
    }
    Utterance {
        phones,
        syllable_count: i32::try_from(syllable_base).unwrap_or(i32::MAX),
        realized_by: Some(accent.language()),
        ..Utterance::default()
    }
}

/// One clause of text.
pub(super) fn process(
    text: &[char],
    punct: Punctuation,
    accent: Accent,
    word_pauses: bool,
    user: Option<&UserLexicon>,
) -> Utterance {
    let (mut items, marked) = tokenize(text, accent);
    read_items(&mut items, accent, user);
    if word_pauses {
        pause_between_words(&mut items);
    }
    connect(&mut items, accent);
    shift_teen(&mut items);
    // A clause before a name called after it has the tune of its sentence
    let punct = match marked {
        Some('Q') => Punctuation::Question,
        Some('X') => Punctuation::Exclamation,
        _ => punct,
    };
    let (kind, tune) = clause_kind(&items, punct);
    let mut utterance = build(&items, accent);
    utterance.kind = kind;
    utterance.word_pauses = word_pauses;
    utterance.tune = match marked.map(tune::of_letter) {
        Some(marked) if marked != tune::PLAIN => marked,
        _ => tune,
    };
    utterance
}

/// An utterance as a line of text, for the tests and
/// `examples/english_phones.rs`: the sounds of each word with `ˈ` and `ˌ`
/// before a stressed syllable and `.` between syllables, words apart by a
/// space, a pause as `|`. A vowel is written with the symbol of its accent.
pub(super) fn trace(utterance: &Utterance, accent: Accent) -> String {
    let mut out = String::new();
    let mut syllable = -1;
    for (k, phone) in utterance.phones.iter().enumerate() {
        if phone.word_start && k > 0 {
            out.push_str(if phone.break_before { " | " } else { " " });
        }
        if phone.syllable != syllable {
            let level = utterance.phones[k..]
                .iter()
                .take_while(|other| other.syllable == phone.syllable)
                .map(|other| other.prominence)
                .max()
                .unwrap_or(0);
            if !phone.word_start {
                out.push('.');
            }
            match level {
                prominence::NONE => {}
                prominence::SECONDARY => out.push('ˌ'),
                _ => out.push('ˈ'),
            }
            syllable = phone.syllable;
        }
        if phone.ph.class() == PhClass::Vowel {
            out.push_str(acoustics::vowel(phone.ph, accent).ipa);
        } else {
            out.push_str(phones::name(phone.ph));
            if phone.nucleus {
                out.push('\u{329}');
            }
        }
    }
    out
}
