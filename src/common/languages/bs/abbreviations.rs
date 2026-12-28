//! Abbreviations in capitals that are spelled like a word, told by the sentence they
//! stand in, which the front end does not see: it reads one clause at a time. Those told
//! by their own letters are in `words.rs`.
//!
//! The same text in `hr`, `sr` and `bs`.

use crate::text::Punctuation::{Colon, Comma, Semicolon};
use crate::text::clauses::Clause;
use crate::text::cyrillic::to_latin;
use crate::text::frontend::letters::is_base_letter;
use crate::text::marks::LETTER_CODE_MARK;

/// What stands next to the acid, by the beginnings of the words: DNA TEST, ANALIZA DNA.
#[rustfmt::skip]
const OF_THE_ACID: &[&str] = &[
    "test", "analiz", "molekul", "lanac", "lanc", "uzorak", "uzork", "uzorc", "sekven", "profil", "polimeraz",
    "replikacij", "metilacij", "struktur", "zavojnic", "uzvojnic", "heliks", "vještačenj", "veštačenj", "dokaz",
    "virus", "ljudsk", "mitohondrij", "genom", "kromosom", "hromozom", "protein", "forenz", "otisak",
    "otisk", "sintez", "ligaz", "fragment", "nukle", "dvolančan", "jednolančan", "rna", "rnk", "mrna", "gen",
];

/// What stands before the genitive of dno (STIGAO SAM DO DNA, DNO DNA).
const TO_THE_BOTTOM: [&str; 10] = ["do", "dno", "dna", "dnu", "dnom", "ispod", "iznad", "blizu", "pokraj", "pri"];

/// What has a bottom, behind it: SNIMKA STRUKTURE DNA JEZERA.
#[rustfmt::skip]
const WITH_A_BOTTOM: &[&str] = &[
    "jezera", "mora", "rijeke", "reke", "oceana", "okeana", "bazena", "broda", "posude", "čaše", "jame", "bunara",
    "kanala", "doline",
];

/// The beginnings of the number words and the units the number reader writes.
#[rustfmt::skip]
const NUMBERS: &[&str] = &[
    "nul", "jed", "dva", "dvi", "dve", "tri", "čet", "pet", "šes", "sed", "osa", "osm", "dev", "des", "sto", "tis",
    "hil", "mil", "prv", "dru", "tre", "zarez", "posto", "eur", "evr",
];

/// One word of a sentence.
struct Written {
    clause: usize,
    begin: usize,
    end: usize,
    /// In small Latin letters.
    word: String,
    capitals: bool,
}

/// Marks DNA and STA where they are spelled.
///
/// DNA is the acid, de en a, and not the genitive of dno in a text written in capitals
/// (the maintainer's answer of 2026-12-28: by the context, since dna is a common word;
/// ISSUES.md I-216):
///
/// - in a sentence of small letters DNA in capitals is the acid (Molekula DNA je duga),
///   but not behind what the bottom follows (Stigao sam do DNA);
/// - in a text of capitals it is the word (RAVNO DO DNA, DUBINA DNA), but next to a word of
///   the acid (DNA TEST, ANALIZA DNA);
/// - alone it is the word; with an ending or a word written on it is the acid (DNA-a,
///   DNA-TEST, mtDNA).
///
/// STA is the news agency, es te a (the maintainer's answer of 2026-12-28; I-217), also
/// alone, but not in a text of capitals, where it is mostly šta without its diacritic
/// (STA RADIS).
pub fn mark_clauses(clauses: &mut [Clause]) {
    let written = |clause: &Clause| clause.text.windows(3).any(|letters| is_dna(letters) || is_sta(letters));
    if !clauses.iter().any(written) {
        return;
    }
    let mut begin = 0;
    while begin < clauses.len() {
        let goes_on = |clause: &Clause| matches!(clause.punct, Comma | Semicolon | Colon);
        let length =
            clauses[begin..].iter().position(|clause| !goes_on(clause)).map_or(clauses.len() - begin, |at| at + 1);
        let sentence = &mut clauses[begin..begin + length];
        if sentence.iter().any(written) {
            mark_sentence(sentence);
        }
        begin += length;
    }
}

fn is_dna(letters: &[char]) -> bool {
    matches!(letters, ['D', 'N', 'A'] | ['Д', 'Н', 'А'])
}

fn is_sta(letters: &[char]) -> bool {
    matches!(letters, ['S', 'T', 'A'] | ['С', 'Т', 'А'])
}

fn mark_sentence(sentence: &mut [Clause]) {
    let words = words_of(sentence);
    // (the words of a number are written in small letters in a text of capitals too)
    let count = |capitals: bool| {
        let counted = |word: &&Written| {
            word.capitals == capitals
                && word.word.chars().count() > 1
                && !["dna", "sta"].contains(&word.word.as_str())
                && (capitals || !NUMBERS.iter().any(|stem| word.word.starts_with(stem)))
        };
        words.iter().filter(counted).count()
    };
    let (small, capitals) = (count(false), count(true));
    let small_letters = small > capitals;
    // From the last to the first, so that a mark moves none of the places still to come
    for (i, word) in words.iter().enumerate().rev() {
        let text = &sentence[word.clause].text;
        let letter = |at: Option<usize>| at.and_then(|at| text.get(at)).is_some_and(|c| c.is_alphabetic());
        let hyphen = |at: Option<usize>| {
            at.and_then(|at| text.get(at)).is_some_and(|c| matches!(c, '-' | '\u{2010}' | '\u{2011}'))
        };
        let with_ending = hyphen(Some(word.end)) && letter(Some(word.end + 1));
        if is_sta(&text[word.begin..word.end]) {
            if with_ending || capitals <= 2 * small {
                sentence[word.clause].text.insert(word.end, LETTER_CODE_MARK);
            }
            continue;
        }
        let Some(dna) = word.end.checked_sub(3).filter(|&at| at >= word.begin && is_dna(&text[at..word.end])) else {
            continue;
        };
        // mtDNA, cDNA; not PADNA
        let prefix = &text[word.begin..dna];
        if prefix.len() > 2 || prefix.iter().any(|c| c.is_uppercase()) {
            continue;
        }
        let written_on =
            !prefix.is_empty() || with_ending || hyphen(word.begin.checked_sub(1)) && letter(word.begin.checked_sub(2));
        let next = words.get(i + 1);
        let previous = i.checked_sub(1).map(|at| &words[at]);
        let is = |word: Option<&Written>, list: &[&str]| word.is_some_and(|w| list.contains(&w.word.as_str()));
        if written_on || is_acid(&words, i) || small_letters && !is(previous, &TO_THE_BOTTOM) {
            if !small_letters && !written_on && is(next, WITH_A_BOTTOM) {
                continue;
            }
            let text = &mut sentence[word.clause].text;
            text.insert(word.end, LETTER_CODE_MARK);
            if dna > word.begin {
                text.insert(dna, LETTER_CODE_MARK);
            }
        }
    }
}

/// Whether a word of the acid stands next to the word at `i`, past a conjunction (DNA I RNA).
fn is_acid(words: &[Written], i: usize) -> bool {
    let of_the_acid = |word: &Written| {
        // (gen, geni, not general)
        OF_THE_ACID.iter().any(|&stem| {
            word.word
                .strip_prefix(stem)
                .is_some_and(|ending| stem != "gen" || ["", "a", "i", "e", "u"].contains(&ending))
        })
    };
    let conjunction = |word: &&Written| !["i", "ili", "te"].contains(&word.word.as_str());
    words[i + 1..].iter().take(2).find(conjunction).is_some_and(of_the_acid)
        || words[..i].iter().rev().take(2).find(conjunction).is_some_and(of_the_acid)
}

fn words_of(sentence: &[Clause]) -> Vec<Written> {
    let mut words = Vec::new();
    let is_letter = |c: char| c.is_alphabetic() || is_base_letter(c);
    for (clause, text) in sentence.iter().map(|clause| &clause.text).enumerate() {
        let mut end = 0;
        while let Some(begin) = text[end..].iter().position(|&c| is_letter(c)).map(|at| end + at) {
            end = text[begin..].iter().position(|&c| !is_letter(c)).map_or(text.len(), |at| begin + at);
            let letters = &text[begin..end];
            words.push(Written {
                clause,
                begin,
                end,
                word: to_latin(letters).into_iter().flat_map(char::to_lowercase).collect(),
                capitals: letters.iter().all(|c| c.is_uppercase()),
            });
        }
    }
    words
}
