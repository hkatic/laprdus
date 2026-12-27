//! Running text before and after the number converter: composed letters,
//! the spacing of ¿ and ¡, abbreviations, and what one clause has to tell the
//! next.

use crate::text::Punctuation;
use crate::text::clauses::Clause;
use std::borrow::Cow;

/// Where the period of an abbreviation may also end the sentence.
#[derive(Clone, Copy, PartialEq, Eq)]
enum After {
    /// A name or a number follows: the period is the abbreviation's alone.
    GoesOn,
    /// Before a capital or the end of the text the sentence ends.
    MayEnd,
    /// Read only before a number (art. 5, tel. 6123-4567).
    Number,
}

/// Abbreviations with their words: RAE/ASALE, DPD, "Apéndice 2. Lista de
/// abreviaturas" (the ones a text on a screen has most; the plurals by DPD
/// "abreviatura" 5). `m.` (metro, meridiano, masculine) and `c/` are left out.
const ABBREVIATIONS: &[(&str, &str, After)] = &[
    ("EE. UU.", "Estados Unidos", After::MayEnd),
    ("EE.UU.", "Estados Unidos", After::MayEnd),
    ("a. C.", "antes de Cristo", After::MayEnd),
    ("d. C.", "después de Cristo", After::MayEnd),
    ("a. m.", "AM", After::MayEnd),
    ("a.m.", "AM", After::MayEnd),
    ("p. m.", "PM", After::MayEnd),
    ("p.m.", "PM", After::MayEnd),
    ("p. ej.", "por ejemplo", After::GoesOn),
    ("S. A.", "SA", After::MayEnd),
    ("Sr.", "señor", After::GoesOn),
    ("Sra.", "señora", After::GoesOn),
    ("Srta.", "señorita", After::GoesOn),
    ("Sres.", "señores", After::GoesOn),
    ("Sras.", "señoras", After::GoesOn),
    ("Dr.", "doctor", After::GoesOn),
    ("Dra.", "doctora", After::GoesOn),
    ("Dres.", "doctores", After::GoesOn),
    ("Prof.", "profesor", After::GoesOn),
    ("Lic.", "licenciado", After::GoesOn),
    ("Ing.", "ingeniero", After::GoesOn),
    ("Arq.", "arquitecto", After::GoesOn),
    ("Gral.", "general", After::GoesOn),
    ("Mons.", "monseñor", After::GoesOn),
    ("Sto.", "santo", After::GoesOn),
    ("Sta.", "santa", After::GoesOn),
    ("Ud.", "usted", After::MayEnd),
    ("Uds.", "ustedes", After::MayEnd),
    ("Vd.", "usted", After::MayEnd),
    ("Vds.", "ustedes", After::MayEnd),
    ("Cía.", "compañía", After::MayEnd),
    ("Av.", "avenida", After::GoesOn),
    ("Avda.", "avenida", After::GoesOn),
    ("av.", "avenida", After::GoesOn),
    ("avda.", "avenida", After::GoesOn),
    ("dpto.", "departamento", After::GoesOn),
    ("prov.", "provincia", After::GoesOn),
    ("etc.", "etcétera", After::MayEnd),
    ("aprox.", "aproximadamente", After::MayEnd),
    ("máx.", "máximo", After::MayEnd),
    ("mín.", "mínimo", After::MayEnd),
    ("pág.", "página", After::Number),
    ("págs.", "páginas", After::Number),
    ("núm.", "número", After::Number),
    ("nro.", "número", After::Number),
    ("n.º", "número", After::Number),
    ("n.°", "número", After::Number),
    ("nº", "número", After::Number),
    ("n°", "número", After::Number),
    ("art.", "artículo", After::Number),
    ("cap.", "capítulo", After::Number),
    ("fig.", "figura", After::Number),
    ("vol.", "volumen", After::Number),
    ("tel.", "teléfono", After::Number),
    ("teléf.", "teléfono", After::Number),
    ("tfno.", "teléfono", After::Number),
];

/// The abbreviation at the head of `rest` and its length in bytes.
fn abbreviation(rest: &str) -> Option<(&'static str, usize)> {
    ABBREVIATIONS.iter().find_map(|&(short, words, after)| {
        // The small ones also with the capital of a sentence's head (Pág. 5).
        let capital = rest.starts_with(|c: char| c.is_uppercase()) && after == After::Number;
        let length: usize = rest.chars().take(short.chars().count()).map(char::len_utf8).sum();
        let here = &rest[..length];
        let same = here == short
            || capital
                && here
                    .chars()
                    .zip(short.chars())
                    .enumerate()
                    .all(|(k, (a, b))| a == b || k == 0 && a.to_lowercase().eq(b.to_lowercase()));
        if !same || here.is_empty() {
            return None;
        }
        let tail = &rest[length..];
        let blank = |c: char| matches!(c, ' ' | '\u{A0}' | '\u{202F}');
        let next = tail.trim_start_matches(blank).chars().next();
        if tail.starts_with(|c: char| c.is_alphabetic())
            || after == After::Number && !next.is_some_and(|c| c.is_ascii_digit())
        {
            return None;
        }
        let ends = short.ends_with('.')
            && after != After::Number
            && match next {
                None | Some('\n' | '\r') => true,
                Some(c) => after == After::MayEnd && (c.is_uppercase() || matches!(c, '¿' | '¡')),
            };
        Some((words, if ends { length - 1 } else { length }))
    })
}

/// Put at the head of a clause that ends a question whose question word is in
/// an earlier clause (¿Qué quieres, Juan?): the question falls as a wh-question
/// does. A noncharacter, as the marks of `text/marks.rs`, and none of theirs.
pub(super) const WH_GOES_ON: char = '\u{FDE0}';

/// A letter and the combining mark after it as one letter (a host may send
/// either): the acute of á, the tilde of ñ, the diaeresis of ü.
pub(super) fn normalize(text: &str) -> Cow<'_, str> {
    if !text.chars().any(|c| matches!(c, '\u{300}'..='\u{36F}' | '\u{AD}')) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '\u{AD}' {
            // A soft hyphen is no letter and no hyphen.
            continue;
        }
        if !matches!(c, '\u{300}'..='\u{36F}') {
            out.push(c);
            continue;
        }
        if let Some(composed) = out.chars().last().and_then(|letter| compose(letter, c)) {
            out.pop();
            out.push(composed);
        }
        // A mark no letter of the table takes is left out.
    }
    Cow::Owned(out)
}

fn compose(letter: char, mark: char) -> Option<char> {
    let (from, to) = match mark {
        '\u{301}' => ("aeiouyAEIOUY", "áéíóúýÁÉÍÓÚÝ"),
        '\u{303}' => ("nNaoAO", "ñÑãõÃÕ"),
        '\u{308}' => ("uUaeioAEIO", "üÜäëïöÄËÏÖ"),
        '\u{300}' => ("aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        '\u{302}' => ("aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        '\u{327}' => ("cC", "çÇ"),
        '\u{30C}' => ("cszCSZ", "čšžČŠŽ"),
        _ => return None,
    };
    from.chars().zip(to.chars()).find(|&(plain, _)| plain == letter).map(|(_, composed)| composed)
}

/// Rewrites running text after the dictionaries: a space before a glued ¿ or
/// ¡, so that the sentence before it ends (Hola!¿Qué tal?), and the
/// abbreviations.
pub(super) fn rewrite(text: &str) -> Cow<'_, str> {
    let mut out = String::with_capacity(text.len() + 8);
    let mut previous = ' ';
    let mut skip = 0;
    for (at, c) in text.char_indices() {
        if at < skip {
            continue;
        }
        if c.is_alphabetic()
            && !previous.is_alphanumeric()
            && !matches!(previous, '.' | '@' | '/' | '-')
            && let Some((words, length)) = abbreviation(&text[at..])
        {
            out.push_str(words);
            skip = at + length;
            previous = ' ';
            continue;
        }
        if matches!(c, '¿' | '¡')
            && (previous.is_alphanumeric() || matches!(previous, '.' | ',' | ';' | ':' | '?' | '!' | '…'))
        {
            out.push(' ');
        }
        out.push(c);
        previous = c;
    }
    if out == text { Cow::Borrowed(text) } else { Cow::Owned(out) }
}

/// Carries an open question over its commas: the clause with the question word
/// is not the one with the question mark.
pub(super) fn mark_clauses(clauses: &mut [Clause]) {
    let mut open_wh = false;
    for clause in clauses {
        let opening = clause.text.iter().rposition(|&c| c == '¿');
        if open_wh && opening.is_none() {
            clause.text.insert(0, WH_GOES_ON);
        }
        let goes_on = matches!(clause.punct, Punctuation::Comma | Punctuation::Semicolon | Punctuation::Colon);
        if let Some(opening) = opening {
            open_wh = asks_first(&clause.text[opening + 1..]);
        }
        if !goes_on {
            open_wh = false;
        }
    }
}

/// Whether the first stressed word is a question word.
fn asks_first(text: &[char]) -> bool {
    text.split(|c| !c.is_alphabetic())
        .filter(|word| !word.is_empty())
        .map(|word| word.iter().flat_map(|c| c.to_lowercase()).collect::<Vec<char>>())
        .find(|word| !super::words::is_unstressed(word))
        .is_some_and(|word| super::words::is_question_word(&word))
}
