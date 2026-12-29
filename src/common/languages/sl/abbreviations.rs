//! STA, the Slovenian news agency, and sta, the verb (Jan in Ana sta doma); DNA, the acid,
//! and dna, the genitive of dno (iz dna duše): told by the sentence, which the front end does
//! not see, since it reads one clause at a time.

use crate::text::Punctuation::{Colon, Comma, Semicolon};
use crate::text::clauses::Clause;
use crate::text::marks::LETTER_CODE_MARK;

/// The beginnings of the number words, which the number reader writes in small letters in
/// a text of capitals too.
#[rustfmt::skip]
const NUMBERS: &[&str] = &[
    "nič", "en", "dv", "tri", "štir", "pet", "šest", "sed", "osem", "osm", "dev", "des", "sto", "tisoč", "milij",
];

/// What stands next to the acid, by the beginnings of the words: DNA TEST, ANALIZA DNA (the
/// words beside DNK in SUK 1.1, and their like).
#[rustfmt::skip]
const OF_THE_ACID: &[&str] = &[
    "test", "analiz", "molekul", "verig", "verižn", "vzor", "sekven", "profil", "polimeraz", "replikacij", "metilacij",
    "struktur", "vijačnic", "preiskav", "dokaz", "virus", "človešk", "mitohondrij", "genom", "gensk", "kromosom",
    "beljakovin", "protein", "forenz", "odtis", "sintez", "ligaz", "fragment", "nukle", "mutacij", "rna", "rnk", "dnk",
];

/// What has a bottom, behind it: DO DNA DUŠE.
#[rustfmt::skip]
const WITH_A_BOTTOM: &[&str] = &[
    "duše", "srca", "morja", "jezera", "reke", "oceana", "bazena", "ladje", "posode", "kozarca", "steklenice", "jame",
    "vodnjaka", "doline", "lonca", "ponve", "soda", "vreče", "lestvice", "potoka",
];

/// Marks STA and DNA where they are spelled.
///
/// STA is the agency, es te a (Kot so za STA povedali), also alone; in a text of capitals it
/// is the verb (KI STA JI SKUPAJ). The maintainer's answer of 2026-12-28 (ISSUES.md I-217).
/// In SUK 1.1 STA is the agency in every sentence in small letters and the verb in every
/// sentence in capitals.
///
/// DNA is the acid, de en a, by the same rule: the tester's answer of 2026-12-29, who asked
/// to mind the word dna, iz dna duše (ISSUES.md I-331). In small letters it is always that
/// word, and so it is in capitals before what has a bottom (DO DNA DUŠE); beside a word of
/// the acid it is the acid in a text of capitals too (DNA TEST).
pub fn mark_clauses(clauses: &mut [Clause]) {
    let written = |clause: &Clause| clause.text.windows(3).any(|letters| is_sta(letters) || is_dna(letters));
    if !clauses.iter().any(written) {
        return;
    }
    for sentence in clauses.chunk_by_mut(|clause, _| matches!(clause.punct, Comma | Semicolon | Colon)) {
        let (mut small, mut capitals) = (0, 0);
        let mut words: Vec<String> = Vec::new();
        for word in sentence.iter().flat_map(|clause| clause.text.split(|c| !c.is_alphabetic())) {
            if word.is_empty() {
                continue;
            }
            let lowercase: String = word.iter().flat_map(|c| c.to_lowercase()).collect();
            let number = word[0].is_lowercase() && NUMBERS.iter().any(|stem| lowercase.starts_with(stem));
            if word.len() >= 2 && !is_sta(word) && !is_dna(word) {
                if word.iter().all(|c| c.is_uppercase()) {
                    capitals += 1;
                } else if !number {
                    small += 1;
                }
            }
            words.push(lowercase);
        }
        let of_capitals = capitals > 2 * small;
        let is_acid = |k: usize| {
            let behind = words.get(k + 1).map_or("", String::as_str);
            let beside = [k.checked_sub(1).map_or("", |before| words[before].as_str()), behind];
            let of_the_acid = |word: &str| OF_THE_ACID.iter().any(|stem| word.starts_with(stem));
            !WITH_A_BOTTOM.contains(&behind) && (!of_capitals || beside.into_iter().any(of_the_acid))
        };
        let mut k = words.len();
        for clause in sentence.iter_mut().rev() {
            let text = &mut clause.text;
            let mut end = text.len();
            while let Some(last) = text[..end].iter().rposition(|c| c.is_alphabetic()) {
                let begin = text[..last].iter().rposition(|c| !c.is_alphabetic()).map_or(0, |at| at + 1);
                k -= 1;
                let word = &text[begin..=last];
                // (STA-jev novinar, vzorec DNA-ja)
                let with_ending =
                    text.get(last + 1) == Some(&'-') && text.get(last + 2).is_some_and(|c| c.is_alphabetic());
                if is_sta(word) && (with_ending || !of_capitals) || is_dna(word) && (with_ending || is_acid(k)) {
                    text.insert(last + 1, LETTER_CODE_MARK);
                }
                end = begin;
            }
        }
    }
}

fn is_sta(letters: &[char]) -> bool {
    letters == ['S', 'T', 'A']
}

fn is_dna(letters: &[char]) -> bool {
    letters == ['D', 'N', 'A']
}
