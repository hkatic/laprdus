//! STA, the Slovenian news agency, and sta, the verb (Jan in Ana sta doma): told by the
//! sentence, which the front end does not see, since it reads one clause at a time.

use crate::text::Punctuation::{Colon, Comma, Semicolon};
use crate::text::clauses::Clause;
use crate::text::marks::LETTER_CODE_MARK;

/// The beginnings of the number words, which the number reader writes in small letters in
/// a text of capitals too.
#[rustfmt::skip]
const NUMBERS: &[&str] = &[
    "nič", "en", "dv", "tri", "štir", "pet", "šest", "sed", "osem", "osm", "dev", "des", "sto", "tisoč", "milij",
];

/// Marks STA where it is the agency, spelled es te a (Kot so za STA povedali), also alone;
/// in a text of capitals it is the verb (KI STA JI SKUPAJ). The maintainer's answer of
/// 2026-12-28 (ISSUES.md I-217). In SUK 1.1 STA is the agency in every sentence in small
/// letters and the verb in every sentence in capitals.
pub fn mark_clauses(clauses: &mut [Clause]) {
    let written = |clause: &Clause| clause.text.windows(3).any(|letters| letters == ['S', 'T', 'A']);
    if !clauses.iter().any(written) {
        return;
    }
    for sentence in clauses.chunk_by_mut(|clause, _| matches!(clause.punct, Comma | Semicolon | Colon)) {
        let (mut small, mut capitals) = (0, 0);
        for word in sentence.iter().flat_map(|clause| clause.text.split(|c| !c.is_alphabetic())) {
            let number = || {
                let word: String = word.iter().collect();
                NUMBERS.iter().any(|stem| word.starts_with(stem))
            };
            if word.len() < 2 || word == ['S', 'T', 'A'] {
                continue;
            }
            if word.iter().all(|c| c.is_uppercase()) {
                capitals += 1;
            } else if !number() {
                small += 1;
            }
        }
        for clause in sentence {
            let text = &mut clause.text;
            for at in (0..text.len().saturating_sub(2)).rev() {
                let letter = |at: usize| text.get(at).is_some_and(|c| c.is_alphabetic());
                if text[at..].starts_with(&['S', 'T', 'A']) && !(at > 0 && letter(at - 1)) && !letter(at + 3) {
                    // (STA-jev novinar)
                    let with_ending = text.get(at + 3) == Some(&'-') && letter(at + 4);
                    if with_ending || capitals <= 2 * small {
                        text.insert(at + 3, LETTER_CODE_MARK);
                    }
                }
            }
        }
    }
}
