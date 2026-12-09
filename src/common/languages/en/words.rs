//! The names of the letters, digits and signs of English, and what the
//! shared parts of the engine ask of a language.
//!
//! The letter names are those of CMUdict's entries for the letters, with the
//! one difference between the accents: z is *zee* in American English and
//! *zed* in British and Australian English (Britfone has the word; the
//! dictionaries' entries are named in `docs/english.md`, "Letters"). h is
//! *aitch* in all three: the *haitch* some Australians and younger British
//! speakers say is not the reference (Wells's poll: 84 % prefer aitch).

use super::accent::Accent;
use crate::text::frontend::{Alphabet, LanguageWords};
use crate::text::marks::LETTER_CODE_MARK;

/// The name of a letter in the notation of `dia.rs`.
pub(super) fn letter_form(letter: char, accent: Accent) -> Option<&'static str> {
    Some(match letter.to_ascii_lowercase() {
        'a' => "'e",
        'b' => "b'i",
        'c' => "s'i",
        'd' => "d'i",
        'e' => "'i",
        'f' => "'Ef",
        'g' => "J'i",
        'h' => "'ec",
        'i' => "'Y",
        'j' => "J'e",
        'k' => "k'e",
        'l' => "'El",
        'm' => "'Em",
        'n' => "'En",
        'o' => "'o",
        'p' => "p'i",
        'q' => "kj'u",
        'r' => "'Ar",
        's' => "'Es",
        't' => "t'i",
        'u' => "j'u",
        'v' => "v'i",
        'w' => "d'Vb@lj%u",
        'x' => "'Eks",
        'y' => "w'Y",
        'z' if accent == Accent::Us => "z'i",
        'z' => "z'Ed",
        _ => return None,
    })
}

/// A letter as the text that names it: the mark that says "this letter is
/// read by its name" and the letter, so that a lone *a* is the letter and
/// not the article.
const NAMED_LETTERS: [&str; 26] = [
    "\u{FDD1}a",
    "\u{FDD1}b",
    "\u{FDD1}c",
    "\u{FDD1}d",
    "\u{FDD1}e",
    "\u{FDD1}f",
    "\u{FDD1}g",
    "\u{FDD1}h",
    "\u{FDD1}i",
    "\u{FDD1}j",
    "\u{FDD1}k",
    "\u{FDD1}l",
    "\u{FDD1}m",
    "\u{FDD1}n",
    "\u{FDD1}o",
    "\u{FDD1}p",
    "\u{FDD1}q",
    "\u{FDD1}r",
    "\u{FDD1}s",
    "\u{FDD1}t",
    "\u{FDD1}u",
    "\u{FDD1}v",
    "\u{FDD1}w",
    "\u{FDD1}x",
    "\u{FDD1}y",
    "\u{FDD1}z",
];
const _: () = assert!(LETTER_CODE_MARK == '\u{FDD1}');

/// The base letter of a letter with a mark (é, ñ, ç), which English names by
/// the letter alone.
pub(super) fn base_letter(c: char) -> Option<char> {
    let c = c.to_lowercase().next().unwrap_or(c);
    Some(match c {
        'a'..='z' => c,
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' | 'ĉ' => 'c',
        'ď' | 'đ' | 'ð' => 'd',
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
        'ğ' | 'ĝ' => 'g',
        'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ı' => 'i',
        'ł' | 'ľ' => 'l',
        'ñ' | 'ń' | 'ň' => 'n',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ő' => 'o',
        'ř' => 'r',
        'ś' | 'š' | 'ş' | 'ß' => 's',
        'ť' | 'ţ' => 't',
        'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ž' | 'ż' => 'z',
        _ => return None,
    })
}

/// A letter as the text that names it.
fn named_letter(c: char) -> Option<&'static str> {
    let base = base_letter(c)?;
    Some(NAMED_LETTERS[(base as u8 - b'a') as usize])
}

/// The names of the signs when they are spelled: American, then British and
/// Australian where they call a sign something else (empty: the same).
const SIGN_NAMES: &[(char, &str, &str)] = &[
    (' ', "space", ""),
    ('\u{A0}', "space", ""),
    ('\t', "tab", ""),
    ('\n', "new line", ""),
    ('\r', "return", ""),
    ('0', "zero", ""),
    ('1', "one", ""),
    ('2', "two", ""),
    ('3', "three", ""),
    ('4', "four", ""),
    ('5', "five", ""),
    ('6', "six", ""),
    ('7', "seven", ""),
    ('8', "eight", ""),
    ('9', "nine", ""),
    ('.', "period", "full stop"),
    ('\u{2024}', "point", ""),
    (',', "comma", ""),
    (';', "semicolon", ""),
    (':', "colon", ""),
    ('…', "ellipsis", ""),
    ('?', "question mark", ""),
    ('!', "exclamation point", "exclamation mark"),
    ('(', "left parenthesis", "left bracket"),
    (')', "right parenthesis", "right bracket"),
    ('[', "left bracket", "left square bracket"),
    (']', "right bracket", "right square bracket"),
    ('{', "left brace", ""),
    ('}', "right brace", ""),
    ('"', "quote", ""),
    ('“', "left quote", ""),
    ('”', "right quote", ""),
    ('‘', "left single quote", ""),
    ('’', "apostrophe", ""),
    ('\'', "apostrophe", ""),
    ('-', "hyphen", ""),
    ('\u{2011}', "hyphen", ""),
    ('–', "en dash", ""),
    ('—', "em dash", ""),
    ('_', "underscore", ""),
    ('/', "slash", ""),
    ('\\', "backslash", ""),
    ('|', "vertical bar", ""),
    ('@', "at", ""),
    ('#', "number sign", "hash"),
    ('%', "percent", "per cent"),
    ('&', "ampersand", ""),
    ('*', "asterisk", ""),
    ('+', "plus", ""),
    ('−', "minus", ""),
    ('=', "equals", ""),
    ('<', "less than", ""),
    ('>', "greater than", ""),
    ('~', "tilde", ""),
    ('^', "caret", ""),
    ('`', "backtick", ""),
    ('°', "degree", ""),
    ('$', "dollar", ""),
    ('€', "euro", ""),
    ('£', "pound", ""),
    ('¥', "yen", ""),
    ('¢', "cent", ""),
    ('§', "section", ""),
    ('©', "copyright", ""),
    ('®', "registered", ""),
    ('™', "trademark", ""),
    ('×', "times", ""),
    ('÷', "divided by", ""),
    ('±', "plus or minus", ""),
    ('•', "bullet", ""),
];

/// The name of a letter, digit or sign that is spelled.
pub(super) fn spelled_name(character: &str, accent: Accent) -> Option<&'static str> {
    let mut chars = character.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    if let Some(&(_, american, other)) = SIGN_NAMES.iter().find(|&&(sign, _, _)| sign == c) {
        return Some(if accent == Accent::Us || other.is_empty() { american } else { other });
    }
    named_letter(c)
}

/// The signs read by name inside running text; any other is silent.
pub(super) fn symbol_name(c: char, accent: Accent) -> Option<&'static str> {
    Some(match c {
        '@' => "at",
        '&' => "and",
        '%' if accent == Accent::Us => "percent",
        '%' => "per cent",
        '+' => "plus",
        '=' => "equals",
        '#' if accent == Accent::Us => "number",
        '#' => "hash",
        '×' => "times",
        '÷' => "divided by",
        '±' => "plus or minus",
        '<' => "less than",
        '>' => "greater than",
        '°' => "degrees",
        '€' => "euros",
        '$' => "dollars",
        '£' => "pounds",
        '¥' => "yen",
        '©' => "copyright",
        '®' => "registered",
        '™' => "trademark",
        '§' => "section",
        '\\' => "backslash",
        '_' => "underscore",
        '*' => "asterisk",
        '~' => "tilde",
        '^' => "caret",
        '|' => "vertical bar",
        '.' | '\u{2024}' => "dot",
        ':' => "colon",
        '/' => "slash",
        _ => return None,
    })
}

/// The letters of English as the shared tokenizer and the spelling see them.
/// English is spelled by the names of its letters alone, so no letter has a
/// sound to be spelled by.
static ALPHABET: Alphabet = Alphabet {
    letters: &[],
    vowels: &['a', 'e', 'i', 'o', 'u', 'y'],
    foreign: &[],
    syllabic_r: false,
    consonant: |_| crate::formant::phones::Ph::Sil,
};

/// English for the parts of the engine the languages share. The English
/// front end does its own tokenizing, so only the names matter here.
pub(super) struct Words {
    pub accent: Accent,
}

pub(super) static US: Words = Words { accent: Accent::Us };
pub(super) static GB: Words = Words { accent: Accent::Gb };
pub(super) static AU: Words = Words { accent: Accent::Au };

impl LanguageWords for Words {
    fn symbol_name(&self, c: char) -> Option<&'static str> {
        symbol_name(c, self.accent)
    }

    fn letter_name(&self, letter: &[char]) -> &'static str {
        match letter {
            [c] => named_letter(*c).unwrap_or(""),
            _ => "",
        }
    }

    fn is_proclitic(&self, w: &[char]) -> bool {
        let word: String = w.iter().collect();
        super::function::find(&word).is_some()
    }

    fn is_enclitic(&self, _w: &[char]) -> bool {
        false
    }

    fn is_consonant_preposition(&self, _w: &[char]) -> bool {
        false
    }

    fn is_short_word(&self, w: &[char]) -> bool {
        let word: String = w.iter().collect();
        w.len() <= 2 && super::lexicon::lookup(&word).is_some()
    }

    fn shares_letter_names(&self) -> bool {
        false
    }

    fn alphabet(&self) -> &'static Alphabet {
        &ALPHABET
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::en::dia;

    #[test]
    fn every_letter_has_a_name_in_every_accent() {
        for accent in Accent::ALL {
            for letter in 'a'..='z' {
                let form = letter_form(letter, accent).unwrap_or_default();
                assert!(dia::is_form(form) && form.contains('\''), "{letter} {form}");
                assert_eq!(letter_form(letter.to_ascii_uppercase(), accent), Some(form));
                assert_eq!(
                    spelled_name(&letter.to_string(), accent),
                    Some(NAMED_LETTERS[(letter as u8 - b'a') as usize])
                );
            }
        }
        // zee and zed
        assert_eq!(letter_form('z', Accent::Us), Some("z'i"));
        assert_eq!(letter_form('z', Accent::Gb), Some("z'Ed"));
        assert_eq!(letter_form('Z', Accent::Au), Some("z'Ed"));
        // No two letters have one name
        let mut names: Vec<&str> = ('a'..='z').filter_map(|letter| letter_form(letter, Accent::Gb)).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 26);
        assert_eq!(spelled_name(".", Accent::Us), Some("period"));
        assert_eq!(spelled_name(".", Accent::Gb), Some("full stop"));
        assert_eq!(spelled_name("é", Accent::Au), Some("\u{FDD1}e"));
    }
}
