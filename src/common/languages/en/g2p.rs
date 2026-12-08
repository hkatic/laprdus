//! How a word that is in no dictionary is read: the letter-to-sound rules of
//! `tables/rules.txt`.
//!
//! The table is not written by hand. `tools/english/g2p.py` learns it from
//! the lexicon: the letters of every word are laid against its sounds, and
//! for every letter in its surroundings (up to three letters before and five
//! after, `#` at the ends of the word) the sound it spells most often is
//! kept, where that is something else than the narrower surroundings say. A
//! line is `before|letter|after`, a tab and the sounds, in the notation of
//! `dia.rs` with the stress on the vowel.
//!
//! What the rules are worth is measured on words they were not made from
//! (`tools/english/reports/g2p.json`, `docs/english.md`): a word read this
//! way is a prediction, never a known pronunciation, and the lexicon, the
//! endings and the compounds are all asked first.

use super::dia;
use std::collections::HashMap;
use std::sync::OnceLock;

static TABLE: &str = include_str!("tables/rules.txt");

/// (letters before, letters after), the widest first: the order
/// `tools/english/g2p.py` made the rules for, each inside the one before.
const LEVELS: [(usize, usize); 9] = [(3, 5), (3, 4), (2, 4), (2, 3), (1, 3), (1, 2), (1, 1), (0, 1), (0, 0)];

/// The weak vowels, which carry no stress where the word has another vowel.
const WEAK: [u8; 2] = *b"@y";

fn rules() -> &'static HashMap<&'static str, &'static str> {
    static RULES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    RULES.get_or_init(|| TABLE.lines().filter_map(|line| line.split_once('\t')).collect())
}

/// How many rules the table has.
pub(super) fn len() -> usize {
    rules().len()
}

/// The form of a word of small letters a to z by the rules; `None` for a
/// word with another character or without a vowel letter (it is spelled),
/// and where the rules give it no vowel.
pub(super) fn read(word: &str) -> Option<String> {
    let letters = word.as_bytes();
    if letters.is_empty() || !letters.iter().all(u8::is_ascii_lowercase) {
        return None;
    }
    if !letters.iter().any(|letter| b"aeiouy".contains(letter)) {
        return None;
    }
    let rules = rules();
    let mut form = String::new();
    // Where the sounds of each letter begin in the form
    let mut starts = Vec::with_capacity(letters.len() + 1);
    let mut key = String::with_capacity(16);
    for i in 0..letters.len() {
        starts.push(form.len());
        for (before, after) in LEVELS {
            key.clear();
            // The letters before, with # for the start of the word
            if before > 0 {
                if i < before {
                    key.push('#');
                    key.push_str(&word[..i]);
                } else {
                    key.push_str(&word[i - before..i]);
                }
            }
            key.push('|');
            key.push(letters[i] as char);
            key.push('|');
            // The letters after, with # for the end
            if after > 0 {
                let rest = &word[i + 1..];
                if rest.len() < after {
                    key.push_str(rest);
                    key.push('#');
                } else {
                    key.push_str(&rest[..after]);
                }
            }
            if let Some(sounds) = rules.get(key.as_str()) {
                form.push_str(sounds);
                break;
            }
        }
    }
    starts.push(form.len());
    // The ending -ing carries no stress where the word has a vowel before it
    // (the rules stress it where they read every vowel before it as weak)
    let mut ending = false;
    for suffix in ["ing", "ings"] {
        if !word.ends_with(suffix) {
            continue;
        }
        let at = letters.len() - suffix.len();
        if form[..starts[at]].bytes().any(dia::is_vowel) {
            let unmarked: String = form[starts[at]..starts[at + 1]]
                .chars()
                .filter(|&c| c != dia::PRIMARY as char && c != dia::SECONDARY as char)
                .collect();
            form.replace_range(starts[at]..starts[at + 1], &unmarked);
            ending = true;
        }
    }
    one_stress(&form, ending)
}

/// The form with exactly one main stress: the last of several stays and the
/// others become secondary; where there is none, the first secondary stress,
/// else the first vowel that is not weak, else the first vowel. With `ending`
/// the last vowel is an ending's and is not chosen. `None` for a form without
/// a vowel.
fn one_stress(form: &str, ending: bool) -> Option<String> {
    let mut sounds: Vec<(u8, u8)> = Vec::with_capacity(form.len()); // (mark or 0, symbol)
    let mut mark = 0;
    for symbol in form.bytes() {
        if symbol == dia::PRIMARY || symbol == dia::SECONDARY {
            mark = symbol;
        } else {
            sounds.push((if dia::is_vowel(symbol) { mark } else { 0 }, symbol));
            mark = 0;
        }
    }
    let vowels: Vec<usize> = (0..sounds.len()).filter(|&i| dia::is_vowel(sounds[i].1)).collect();
    let main: Vec<usize> = vowels.iter().copied().filter(|&i| sounds[i].0 == dia::PRIMARY).collect();
    if let Some((_, earlier)) = main.split_last() {
        for &i in earlier {
            sounds[i].0 = dia::SECONDARY;
        }
    } else {
        let stem = if ending && vowels.len() > 1 { &vowels[..vowels.len() - 1] } else { &vowels[..] };
        let second = stem.iter().copied().find(|&i| sounds[i].0 == dia::SECONDARY);
        let full = stem.iter().copied().find(|&i| !WEAK.contains(&sounds[i].1));
        let stressed = second.or(full).or(stem.first().copied())?;
        sounds[stressed].0 = dia::PRIMARY;
    }
    let mut out = String::with_capacity(form.len() + 1);
    for (mark, symbol) in sounds {
        if mark != 0 {
            out.push(mark as char);
        }
        out.push(symbol as char);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_in_no_dictionary_is_read_by_the_rules() {
        assert!(len() > 10_000);
        // Every form is in the notation, has a vowel and exactly one main stress
        for word in ["blorfing", "zyntax", "quibbleton", "a", "strengths", "vexillology", "y", "eee", "oo"] {
            let form = read(word).unwrap_or_else(|| panic!("{word}"));
            assert!(dia::is_form(&form), "{word}: {form}");
            assert_eq!(form.bytes().filter(|&symbol| symbol == dia::PRIMARY).count(), 1, "{word}: {form}");
        }
        // Nothing to say: no vowel letter, another character, nothing at all
        for word in ["bcd", "nvd", "html", "", "caf\u{e9}", "Word", "don't", "a1"] {
            assert_eq!(read(word), None, "{word}");
        }
    }

    #[test]
    fn a_form_gets_one_main_stress() {
        for (form, one) in [
            ("k'at", "k'at"),
            ("kat", "k'at"),
            ("'Inf@rm'eS@n", "%Inf@rm'eS@n"),
            ("%Inf@rmeS@n", "'Inf@rmeS@n"),
            ("@baUt", "@b'aUt"),
            ("@y", "'@y"),
            ("str", ""),
        ] {
            assert_eq!(one_stress(form, false).unwrap_or_default(), one, "{form}");
        }
        // An ending's vowel is not the one chosen
        assert_eq!(one_stress("bl@rfIN", true).as_deref(), Some("bl'@rfIN"));
        assert_eq!(one_stress("sIN", true).as_deref(), Some("s'IN"));
        {}
    }
}
