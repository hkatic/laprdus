//! Abbreviations in capitals that are spelled like a word, told by the sentence they
//! stand in, which the front end does not see: it reads one clause at a time. Those told
//! by their own letters are in `words.rs`.
//!
//! The same text in `hr`, `sr` and `bs`.

use crate::text::Punctuation::{Colon, Comma, Question, Semicolon};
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

/// What stands before the name of an agency, by the beginnings of the words: IZVOR: STA,
/// AGENCIJA STA.
const BEFORE_AN_AGENCY: [&str; 4] = ["agencij", "izvor", "novinar", "dopisni"];

/// The agencies that stand beside STA: STA, HINA i APA.
const AGENCIES: [&str; 10] = ["hina", "apa", "tanjug", "fena", "srna", "beta", "ansa", "mina", "mia", "reuters"];

/// What stands before šta in its question: Ma STA RADIS?
const BEFORE_A_QUESTION: [&str; 16] =
    ["a", "ma", "pa", "i", "e", "ej", "ali", "o", "u", "na", "za", "bre", "de", "hej", "alo", "no"];

/// Behind šta, but not behind the agency, which has the third person.
#[rustfmt::skip]
const BEHIND_STA: &[&str] = &[
    "da", "li", "god", "ću", "cu", "ćeš", "ces", "ćemo", "cemo", "ćete", "cete", "sam", "si", "smo", "ste",
    "radis", "imas", "hoces", "mislis", "znas", "gledas", "cekas", "pricas", "kazes", "mozes", "zelis", "trebas",
    "pises", "slusas", "govoris",
];

/// Before šta in a sentence that asks nothing itself: Ne znam STA ima novo.
#[rustfmt::skip]
const BEFORE_STA: &[&str] = &[
    "znam", "znaš", "znas", "zna", "znamo", "znate", "znaju", "reci", "recite", "kaži", "kazi", "pitam", "pitaj",
    "pita", "vidi", "vidiš", "vidis", "vidim", "gledaj", "slušaj", "slusaj", "pogodi", "bilo",
];

/// The beginnings of the number words and the units the number reader writes.
#[rustfmt::skip]
const NUMBERS: &[&str] = &[
    "nul", "jed", "dva", "dvi", "dve", "tri", "čet", "pet", "šes", "sed", "osa", "osm", "dev", "des", "sto", "tis",
    "hil", "mil", "prv", "dru", "tre", "zarez", "posto", "eur", "evr",
    // (and so is a month behind its day: 12. TRAVNJA)
    "siječnj", "veljač", "ožujk", "travnj", "svibnj", "lipnj", "srpnj", "kolovoz", "rujn", "listopad", "studen",
    "prosin", "januar", "februar", "mart", "april", "maja", "juna", "jula", "avgust", "august", "septemb", "oktob",
    "novemb", "decemb",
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
/// STA is the news agency, es te a, also alone, or šta in capitals without its diacritic
/// (the maintainer's note of 2026-12-28; I-219): see `is_question_word()`. The word is
/// read as it is written, sta, as RADIS is.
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
            if with_ending || !is_question_word(sentence, &words, i, capitals > 2 * small) {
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

/// Whether STA at `i` is šta: at the head of a question (STA?, Ma STA RADIS?, Marko, STA ima
/// novo?), before a word that only šta has behind it (STA da radim), beside another word in
/// capitals (STA RADIS, Marko) and in a text of `capitals`. The agency is what stands behind
/// IZVOR or AGENCIJA or beside another agency.
fn is_question_word(sentence: &[Clause], words: &[Written], i: usize, capitals: bool) -> bool {
    let next = words.get(i + 1).filter(|next| next.clause == words[i].clause);
    let previous = i.checked_sub(1).map(|at| &words[at]);
    let is = |word: Option<&Written>, list: &[&str]| word.is_some_and(|word| list.contains(&word.word.as_str()));
    let of_an_agency =
        |word: Option<&Written>| word.is_some_and(|w| BEFORE_AN_AGENCY.iter().any(|stem| w.word.starts_with(stem)));
    // (Javljaju STA i Hina, FENA, STA)
    let beside = |word: Option<&Written>, past: Option<&Written>| {
        is(word, &AGENCIES) || is(word, &["i", "ili", "te"]) && is(past, &AGENCIES)
    };
    if of_an_agency(previous)
        || beside(words.get(i + 1), words.get(i + 2))
        || beside(previous, i.checked_sub(2).map(|at| &words[at]))
    {
        return false;
    }
    if capitals {
        return true;
    }
    let asks = sentence.last().is_some_and(|clause| clause.punct == Question);
    let behind_comma = previous
        .is_some_and(|word| word.clause < words[i].clause && next.is_some() && sentence[word.clause].punct == Comma);
    let led_in = i <= 2 && words[..i].iter().all(|word| is(Some(word), &BEFORE_A_QUESTION));
    let head = led_in && (next.is_some() || words.len() == i + 1) || behind_comma;
    let person = next.is_some_and(|word| word.word.ends_with('š') && word.word.chars().count() > 3);
    asks && head
        || person
        || is(next, BEHIND_STA)
        || next.is_some_and(|word| word.capitals && word.end - word.begin > 1)
        || next.is_some() && is(previous, BEFORE_STA)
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
