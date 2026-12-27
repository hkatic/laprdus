//! English text before it is split into clauses: the abbreviations whose
//! period ends no sentence, and what a clause cannot see of its neighbours.
//!
//! The engine's clause splitter ends a clause at every period before a
//! space, which is right for the languages it was written for; here "Mr.
//! Smith" and "e.g. this" would break in two. So what an abbreviation stands
//! for is written out before the splitter sees the text.

use super::accent::Accent;
use super::function;
use crate::text::Punctuation;
use crate::text::clauses::Clause;
use crate::text::marks::{LETTER_CODE_MARK, TUNE_MARK};
use std::borrow::Cow;

/// The text as English reads it: typographic apostrophes inside a word become
/// plain ASCII `'`, and Unicode hyphens (`U+2010`, `U+2011` non-breaking hyphen
/// as used by iOS/macOS "Wi‑Fi", `U+2012`, `U+2212`, or `U+2013` en-dash
/// between letters) become plain ASCII `-`.
pub(super) fn normalize(text: &str) -> Cow<'_, str> {
    if !text.contains(['\u{2019}', '\u{02BC}', '\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2212}']) {
        return Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        let inside = i > 0 && chars[i - 1].is_alphabetic() && chars.get(i + 1).is_some_and(|next| next.is_alphabetic());
        // ... and after the s of a plural possessive (the boys’ room)
        let after_s = i > 0 && matches!(chars[i - 1], 's' | 'S') && c == '\u{2019}';
        if matches!(c, '\u{2019}' | '\u{02BC}') && (inside || after_s) {
            out.push('\'');
        } else if matches!(c, '\u{2010}' | '\u{2011}' | '\u{2012}') || (matches!(c, '\u{2013}' | '\u{2212}') && inside)
        {
            out.push('-');
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// What stands before a name.
const TITLES: &[(&str, &str)] = &[
    ("mr", "Mister"),
    ("mrs", "Missus"),
    ("ms", "Miz"),
    ("dr", "Doctor"),
    ("prof", "Professor"),
    ("st", "Saint"),
    ("rev", "Reverend"),
    ("hon", "Honourable"),
    ("gen", "General"),
    ("col", "Colonel"),
    ("capt", "Captain"),
    ("lt", "Lieutenant"),
    ("sgt", "Sergeant"),
    ("gov", "Governor"),
    ("sen", "Senator"),
    ("rep", "Representative"),
    ("pres", "President"),
    ("mt", "Mount"),
    ("ft", "Fort"),
];

/// What stands after a name.
const AFTER_NAMES: &[(&str, &str)] = &[
    ("st", "Street"),
    ("rd", "Road"),
    ("ave", "Avenue"),
    ("blvd", "Boulevard"),
    ("ln", "Lane"),
    ("jr", "Junior"),
    ("sr", "Senior"),
    ("inc", "Incorporated"),
    ("ltd", "Limited"),
    ("co", "Company"),
    ("corp", "Corporation"),
    ("bros", "Brothers"),
];

/// What stands before a number.
const BEFORE_NUMBERS: &[(&str, &str)] = &[
    ("no", "number"),
    ("nos", "numbers"),
    ("fig", "figure"),
    ("vol", "volume"),
    ("ch", "chapter"),
    ("p", "page"),
    ("pp", "pages"),
    ("sec", "section"),
    ("art", "article"),
    ("ext", "extension"),
    ("jan", "January"),
    ("feb", "February"),
    ("mar", "March"),
    ("apr", "April"),
    ("jun", "June"),
    ("jul", "July"),
    ("aug", "August"),
    ("sep", "September"),
    ("sept", "September"),
    ("oct", "October"),
    ("nov", "November"),
    ("dec", "December"),
];

/// What is an abbreviation wherever it stands.
const ANYWHERE: &[(&str, &str)] = &[
    ("e.g", "for example"),
    ("i.e", "that is"),
    ("etc", "et cetera"),
    ("vs", "versus"),
    ("approx", "approximately"),
    ("dept", "department"),
    ("est", "established"),
    ("incl", "including"),
    ("min", "minutes"),
    ("max", "maximum"),
    ("tel", "telephone"),
];

fn find(table: &[(&str, &'static str)], word: &str) -> Option<&'static str> {
    let word = word.to_ascii_lowercase();
    table.iter().find(|&&(short, _)| short == word).map(|&(_, long)| long)
}

/// The text with its abbreviations written out.
pub(super) fn rewrite(text: &str) -> Cow<'_, str> {
    if !text.contains('.') && !text.contains("Dr ") && !text.contains("St ") {
        return Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(text.len() + 16);
    let mut changed = false;
    let mut i = 0;
    // The word before this one began with a capital letter
    let mut after_capital = false;
    while i < n {
        let c = chars[i];
        let at_word = c.is_alphabetic()
            && (i == 0
                || !(chars[i - 1].is_alphanumeric() || matches!(chars[i - 1], '.' | '\'' | '@' | '/' | '-' | '_')));
        if !at_word {
            out.push(c);
            if !c.is_whitespace() {
                after_capital = false;
            }
            i += 1;
            continue;
        }
        // The word: letters, and the periods inside it (e.g, U.S.A)
        let mut end = i;
        while end < n
            && (chars[end].is_alphabetic()
                || (chars[end] == '.'
                    && end + 1 < n
                    && chars[end + 1].is_alphabetic()
                    && end > i
                    && chars[end - 1].is_alphabetic()))
        {
            end += 1;
        }
        let word: String = chars[i..end].iter().collect();
        let period = chars.get(end) == Some(&'.');
        // What follows the word and its period
        let mut after = end + usize::from(period);
        let glued = chars.get(after).is_some_and(|next| !next.is_whitespace());
        while after < n && chars[after] == ' ' {
            after += 1;
        }
        let next = chars.get(after).copied();
        let next_capital = next.is_some_and(char::is_uppercase);
        let next_digit = next.is_some_and(|next| next.is_ascii_digit());
        let next_small = next.is_some_and(char::is_lowercase);
        let capital = c.is_uppercase();
        let letters_only = word.chars().all(char::is_alphabetic);

        let mut replace = |out: &mut String, words: &str, keep_period: bool| {
            out.push_str(words);
            if keep_period {
                out.push('.');
            }
            changed = true;
        };

        // Letters with periods between them: U.S.A., a.m., p.m.
        let initials = word.contains('.') && word.split('.').all(|part| part.chars().count() == 1);
        let handled = if let Some(long) = find(ANYWHERE, &word).filter(|_| period && !glued) {
            // The period ends the sentence too where a capital or nothing
            // follows
            replace(&mut out, long, !next_small && !next_digit && next != Some(',') && next != Some(')'));
            true
        } else if initials && period {
            let mut letters = String::new();
            for part in word.split('.') {
                if !letters.is_empty() {
                    letters.push(' ');
                }
                letters.push(LETTER_CODE_MARK);
                letters.push_str(part);
            }
            // a.m. and p.m. end a sentence where a capital follows; the
            // letters of a name (U.S. Army) do not
            let ends = next.is_none() || (next_capital && !capital);
            replace(&mut out, &letters, ends);
            true
        } else if letters_only
            && word.chars().count() == 1
            && capital
            && period
            && !glued
            && next_capital
            && word != "I"
        {
            // The initial of a name: J. K. Rowling, John F. Kennedy
            let mut letter = String::from(LETTER_CODE_MARK);
            letter.push_str(&word);
            replace(&mut out, &letter, false);
            true
        } else if let Some(long) = find(TITLES, &word).filter(|_| {
            letters_only && capital && next_capital && (period && !glued || matches!(word.as_str(), "Dr" | "St" | "Mt"))
        }) {
            // "St." after a name and before another capital is the street
            // (Baker St. London); before a name the saint
            let street = word.eq_ignore_ascii_case("st") && after_capital && period;
            replace(&mut out, if street { "Street" } else { long }, street);
            true
        } else if let Some(long) =
            find(AFTER_NAMES, &word).filter(|_| letters_only && capital && period && !glued && after_capital)
        {
            replace(&mut out, long, !next_small && !next_digit && next != Some(','));
            true
        } else if let Some(long) =
            find(BEFORE_NUMBERS, &word).filter(|_| letters_only && period && !glued && next_digit)
        {
            replace(&mut out, long, false);
            true
        } else {
            false
        };
        if handled {
            i = end + usize::from(period);
        } else {
            out.push_str(&word);
            i = end;
        }
        after_capital = capital;
    }
    if changed { Cow::Owned(out) } else { Cow::Borrowed(text) }
}

fn words_of(clause: &Clause) -> Vec<String> {
    let text: String = clause.text.iter().collect();
    text.split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'').to_string())
        .filter(|word| !word.is_empty())
        .collect()
}

fn mark(clause: &mut Clause, letter: char) {
    if !clause.text.contains(&TUNE_MARK) {
        clause.text.extend([' ', TUNE_MARK, letter]);
    }
}

const TAG_VERBS: &[&str] = &[
    "is",
    "isn't",
    "are",
    "aren't",
    "was",
    "wasn't",
    "were",
    "weren't",
    "do",
    "don't",
    "does",
    "doesn't",
    "did",
    "didn't",
    "have",
    "haven't",
    "has",
    "hasn't",
    "had",
    "hadn't",
    "will",
    "won't",
    "would",
    "wouldn't",
    "can",
    "can't",
    "could",
    "couldn't",
    "shall",
    "shan't",
    "should",
    "shouldn't",
    "must",
    "mustn't",
    "am",
];
const TAG_PRONOUNS: &[&str] = &["i", "you", "he", "she", "it", "we", "they", "there"];
const JOINING_WORDS: &[&str] = &["and", "but", "so", "then", "because", "which", "when", "while"];

/// Marks the clauses for what one clause does not show: the items of a list,
/// a tag and a name called after a sentence with the sentence before them,
/// and, in Australian English, a statement that goes on and holds the floor.
pub(super) fn mark_clauses(clauses: &mut [Clause], accent: Accent) {
    let count = clauses.len();
    let mut begin = 0;
    while begin < count {
        // One sentence: up to the clause that ends it
        let mut end = begin;
        while end + 1 < count && !clauses[end].end_of_sentence {
            end += 1;
        }
        mark_sentence(&mut clauses[begin..=end], accent);
        begin = end + 1;
    }
}

fn mark_sentence(clauses: &mut [Clause], accent: Accent) {
    let count = clauses.len();
    if count < 2 {
        return;
    }
    let words: Vec<Vec<String>> = clauses.iter().map(words_of).collect();
    let lower = |word: &String| word.to_lowercase();
    let last = count - 1;
    let comma = |clause: &Clause| clause.punct == Punctuation::Comma;
    let sentence_letter = match clauses[last].punct {
        Punctuation::Question => 'Q',
        Punctuation::Exclamation => 'X',
        _ => 'S',
    };

    // A tag: ..., isn't it? The sentence before it is said as a statement
    let is_tag = clauses[last].punct == Punctuation::Question
        && comma(&clauses[last - 1])
        && matches!(words[last].len(), 2 | 3)
        && TAG_VERBS.contains(&lower(&words[last][0]).as_str())
        && TAG_PRONOUNS.contains(&lower(&words[last][words[last].len() - 1]).as_str())
        && words[last - 1].len() >= 2;
    if is_tag {
        mark(&mut clauses[last], 't');
        mark(&mut clauses[last - 1], 'S');
        return;
    }

    // A name called after the sentence: Where are you going, Willy? The
    // sentence before it has the tune of the whole
    let is_name = |word: &String| {
        word.chars().next().is_some_and(char::is_uppercase)
            && word.chars().skip(1).all(char::is_lowercase)
            && word.chars().count() >= 2
            && function::find(&lower(word)).is_none()
    };
    let is_vocative = comma(&clauses[last - 1])
        && matches!(words[last].len(), 1 | 2)
        && words[last].iter().all(is_name)
        && words[last - 1].len() >= 2;
    if is_vocative {
        mark(&mut clauses[last], 'v');
        mark(&mut clauses[last - 1], sentence_letter);
        return;
    }

    // A list: items between commas with "and" or "or" before the last. The
    // first item may stand at the end of a longer clause (We need eggs,
    // milk, and bread), the others are short
    let joined = |words: &[String]| words.iter().take(4).position(|word| matches!(lower(word).as_str(), "and" | "or"));
    for end in 1..count {
        let Some(at) = joined(&words[end]) else { continue };
        // The items before the one with the conjunction
        let mut first = end;
        while first > 0 && comma(&clauses[first - 1]) && (first == end || words[first].len() <= 4) {
            first -= 1;
        }
        let items = end - first;
        let short_last = words[end].len() <= at + 5;
        let is_list = if items >= 2 {
            short_last
        } else {
            // One comma only: red, white and blue
            items == 1 && at >= 1 && words[first].len() <= 3 && short_last
        };
        if is_list {
            for clause in &mut clauses[first..end] {
                mark(clause, 'l');
            }
        }
    }

    // Australian English: a statement of some length that goes on with a
    // joining word may rise high (the "high rising tune"); never the last
    // clause of a sentence, never an item of a list
    if accent == Accent::Au && super::realization::AUSTRALIAN_RISING_STATEMENTS {
        for k in 0..last {
            let goes_on = words[k + 1].first().is_some_and(|word| JOINING_WORDS.contains(&lower(word).as_str()));
            if comma(&clauses[k]) && words[k].len() >= 5 && goes_on && clauses[last].punct != Punctuation::Question {
                mark(&mut clauses[k], 'r');
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abbreviations_are_written_out() {
        for (text, read) in [
            ("Mr. Smith met Dr. Jones.", "Mister Smith met Doctor Jones."),
            ("Dr Smith lives on Baker St. London is big.", "Doctor Smith lives on Baker Street. London is big."),
            ("St. Paul and Mt. Everest", "Saint Paul and Mount Everest"),
            ("Bring fruit, e.g. apples.", "Bring fruit, for example apples."),
            ("Apples, pears, etc. And more.", "Apples, pears, et cetera. And more."),
            ("See fig. 3 and no. 5.", "See figure 3 and number 5."),
            ("No. I said no.", "No. I said no."),
            ("on Jan. 5", "on January 5"),
            ("J. K. Rowling", "\u{FDD1}J \u{FDD1}K Rowling"),
            ("at 5 p.m. today", "at 5 \u{FDD1}p \u{FDD1}m today"),
            ("the U.S. Army", "the \u{FDD1}U \u{FDD1}S Army"),
            ("Acme Inc. makes it.", "Acme Incorporated makes it."),
            ("www.example.com and file.txt", "www.example.com and file.txt"),
            ("It is 3.5 metres.", "It is 3.5 metres."),
            ("The end. Another one.", "The end. Another one."),
        ] {
            assert_eq!(rewrite(text), read, "{text}");
        }
        assert_eq!(normalize("don’t ‘quote’ the boys’ room"), "don't ‘quote’ the boys' room");
    }
}
