//! English, in three reference accents: General American (en-US),
//! contemporary Standard Southern British (en-GB) and General Australian
//! (en-AU). They are reference accents, not claims about how everybody in a
//! country speaks.
//!
//! Everything English is here and nothing of it comes from the other
//! languages of the engine: the lexicon and what each accent makes of it
//! (`lexicon`, `dia`, `mapping`, `function`), the words of a clause and what
//! they do to one another (`tokens`, `frontend`), the reading of numbers and
//! abbreviations (`numerals`, `reading`, `text`), the names of letters and
//! signs (`words`), the phones and their acoustic values (`phones`,
//! `acoustics`), and the durations, segments and melody (`realization`).
//! The three accents share what the sources show to be English-wide and
//! differ in `mapping`, `acoustics`, `frontend::connect()` and the melody.
//!
//! `docs/english.md` names the source of every rule and value;
//! `.claude/rules/english.md` is the short guide for working on it.

mod accent;
mod acoustics;
mod dia;
mod frontend;
mod function;
mod g2p;
mod lexicon;
mod mapping;
mod numerals;
pub(crate) mod phones;
mod reading;
mod realization;
mod rules;
#[cfg(test)]
mod tests;
mod text;
mod tokens;
mod words;

pub use rules::{AU, English, GB, US};

use crate::language::Language;

/// The sounds of a text in an accent, a clause a line: the words with their
/// stress and syllables in the IPA (`frontend::trace()`). For the example
/// program `english_phones` and the verification tables.
pub fn phones_of(text: &str, language: Language) -> Option<String> {
    let accent = accent::Accent::of(language)?;
    let rules = crate::languages::rules(language);
    let text = rules.normalize(text);
    let text = rules.rewrite_text(&text);
    let text = rules.numbers().read_text(&text, false).unwrap_or_else(|| text.to_string());
    let chars: Vec<char> = text.chars().collect();
    let mut clauses = crate::text::clauses::split_clauses(&chars);
    rules.mark_clauses(&mut clauses);
    let lines: Vec<String> = clauses
        .iter()
        .map(|clause| frontend::trace(&frontend::process(&clause.text, clause.punct, accent, false, None), accent))
        .filter(|line| !line.is_empty())
        .collect();
    Some(lines.join(" ‖ "))
}

/// The number of words in the lexicon.
pub fn lexicon_len() -> usize {
    lexicon::len()
}

/// An entry of the user's accent lexicon for English: the word in small
/// letters and how it is said, in the notation of `dia.rs`, written
/// `word=form` ("tomato=t@m'Ato"). The form needs a stressed vowel.
pub(crate) fn user_entry(entry: &str) -> Result<(String, String), &'static str> {
    let (word, form) = entry.split_once('=').ok_or("an English entry is written word=pronunciation")?;
    let word = word.trim().to_lowercase();
    let form = form.trim();
    if word.is_empty() || !word.chars().all(|c| c.is_alphabetic() || c == '\'') {
        return Err("the word of an English entry is letters alone");
    }
    if !dia::is_form(form) {
        return Err("the pronunciation has a sign the notation does not know");
    }
    if !form.bytes().any(dia::is_vowel) {
        return Err("the pronunciation has no vowel");
    }
    if !form.contains(dia::PRIMARY as char) {
        return Err("the pronunciation has no stress: ' before the stressed vowel");
    }
    Ok((word, form.to_string()))
}

/// The form the letter-to-sound rules alone give a word of small letters, in
/// the notation of `dia.rs`: what `tools/english/g2p.py` compares its own
/// reading with. `None` for a word the rules cannot read.
pub fn rule_form(word: &str) -> Option<String> {
    g2p::read(word)
}

/// How many letter-to-sound rules the table has.
pub fn rules_len() -> usize {
    g2p::len()
}

/// A form of the lexicon as an accent says the word alone, before anything
/// its neighbours do to it: the sounds in the accent's own symbols, `ˈ` and
/// `ˌ` before a stressed vowel, a syllabic consonant with its mark, `(ɹ)`
/// after a word whose r is said only before a vowel.
fn spoken(form: &str, accent: accent::Accent) -> String {
    let word = mapping::sounds(&dia::parse(form), accent);
    let mut out = String::new();
    for sound in &word.sounds {
        match sound.stress {
            1 => out.push('ˈ'),
            2 => out.push('ˌ'),
            _ => {}
        }
        if sound.ph.is_vowel() {
            out.push_str(acoustics::vowel(sound.ph, accent).ipa);
        } else {
            out.push_str(phones::name(sound.ph));
            if sound.syllabic {
                out.push('\u{329}');
            }
        }
    }
    if word.linking_r {
        out.push_str("(ɹ)");
    }
    out
}

/// The forms the lexicon has for a word in an accent, each as `spoken()`
/// writes it. Empty for a word that is not in the lexicon. For
/// `english_phones --forms` and `tools/english/wiktionary.py`, which lays
/// them beside a dictionary's.
pub fn forms_of(word: &str, language: Language) -> Vec<String> {
    let Some(accent) = accent::Accent::of(language) else {
        return Vec::new();
    };
    lexicon::lookup(word)
        .map(|entry| entry.forms(accent).map(|(form, _)| spoken(form, accent)).collect())
        .unwrap_or_default()
}

/// A form in the lexicon's notation (`dia.rs`) as an accent says it
/// (`spoken()`), or nothing where it is no form. For `english_phones --map`.
pub fn map_form(form: &str, language: Language) -> Option<String> {
    let accent = accent::Accent::of(language)?;
    dia::is_form(form).then(|| spoken(form, accent))
}

/// The entry of a word as the table has it: the standing of its form in the
/// three accents (a letter each, `tools/english/lexicon.py`) and its forms.
/// For `english_phones --forms`.
pub fn entry_of(word: &str) -> Option<String> {
    lexicon::lookup(word).map(|entry| entry.text())
}

/// How the pronunciation of a word, given in small letters, is known in an
/// accent: for the reports and the verification tables, which keep what two
/// sources agree on apart from what one has and from what is predicted.
///
/// - `function`: a function word, from the hand-written table;
/// - `verified`, `confirmed`, `single`, `derived`: in the lexicon, with the
///   standing `tools/english/lexicon.py` gave it for the accent (two sources
///   agree; one source and the accents' correspondences; one source; made
///   from another accent's form by rule);
/// - `ending`: a word of the lexicon with a regular ending;
/// - `compound`: two words of the lexicon written as one;
/// - `rules`: read by the letter-to-sound rules, a prediction;
/// - `spelled`: letter by letter.
pub fn standing_of(word: &str, language: Language) -> Option<&'static str> {
    use frontend::Known;
    let accent = accent::Accent::of(language)?;
    if function::find(word).is_some() {
        return Some("function");
    }
    let parts = tokens::split_token(word, &frontend::known, false);
    if parts.len() != 1 || parts[0].reading != tokens::Reading::Word {
        return Some("spelled");
    }
    Some(match frontend::pronounce_known(word, accent, None, None, false) {
        Some((_, Known::Listed)) => match lexicon::lookup(word).map(|entry| entry.tier(accent)) {
            Some(lexicon::Tier::Verified) => "verified",
            Some(lexicon::Tier::Confirmed) => "confirmed",
            Some(lexicon::Tier::Single) => "single",
            _ => "derived",
        },
        Some((_, Known::Derived)) => "ending",
        Some((_, Known::Compound)) => "compound",
        Some((_, Known::Predicted)) => "rules",
        None => "spelled",
    })
}
