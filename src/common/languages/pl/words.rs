//! Polish letter, symbol and character names and the classes of its function
//! words.
//!
//! The lists of this first step are the ones the skeleton needs; each is
//! completed, with its sources, in the step that deals with it (the letter
//! and symbol names with the spelling, the clitics with the stress).

use crate::text::frontend::letters::{eq, is_one_of};

/// The names of the letters of the Polish alphabet, and of the letters of
/// other alphabets a Polish text may hold.
const LETTER_NAMES: &[(&str, &str)] = &[
    ("a", "a"),
    ("ą", "ą"),
    ("b", "be"),
    ("c", "ce"),
    ("ć", "cie"),
    ("d", "de"),
    ("e", "e"),
    ("ę", "ę"),
    ("f", "ef"),
    ("g", "gie"),
    ("h", "ha"),
    ("i", "i"),
    ("j", "jot"),
    ("k", "ka"),
    ("l", "el"),
    ("ł", "eł"),
    ("m", "em"),
    ("n", "en"),
    ("ń", "eń"),
    ("o", "o"),
    ("ó", "o kreskowane"),
    ("p", "pe"),
    ("q", "ku"),
    ("r", "er"),
    ("s", "es"),
    ("ś", "eś"),
    ("t", "te"),
    ("u", "u"),
    ("v", "fał"),
    ("w", "wu"),
    ("x", "iks"),
    ("y", "igrek"),
    ("z", "zet"),
    ("ź", "ziet"),
    ("ż", "żet"),
    ("č", "ce z haczykiem"),
    ("š", "es z haczykiem"),
    ("ž", "zet z haczykiem"),
    ("đ", "de z kreską"),
    // The letters of the Serbian and Croatian alphabets written with two
    // letters (Cyrillic љ, њ, џ and the ligatures), by the names of the
    // letters they are written with
    ("lj", "el jot"),
    ("nj", "en jot"),
    ("dž", "de żet"),
];

/// Symbols read by name where they stand inside a clause: the period that is
/// not a clause end, the colon of a clock time, and the signs that follow a
/// number.
const SYMBOLS: &[(char, &str)] = &[
    ('.', "kropka"),
    ('\u{2024}', "kropka"), // the decimal point, from the number converter
    (':', "dwukropek"),
    ('!', "wykrzyknik"),
    ('%', "procent"),
    ('&', "i"),
    ('+', "plus"),
    ('=', "równa się"),
    ('@', "małpa"),
    ('€', "euro"),
    ('$', "dolarów"),
    ('°', "stopni"),
];

/// The names of the digits when spelled.
const SPELLED: &[(&str, &str)] = &[
    ("0", "zero"),
    ("1", "jeden"),
    ("2", "dwa"),
    ("3", "trzy"),
    ("4", "cztery"),
    ("5", "pięć"),
    ("6", "sześć"),
    ("7", "siedem"),
    ("8", "osiem"),
    ("9", "dziewięć"),
];

/// Proclitics: the one-syllable prepositions and conjunctions and the
/// negation, without a stress of their own.
const PROCLITICS: &[&str] = &[
    "w", "we", "z", "ze", "do", "na", "po", "za", "od", "ode", "o", "u", "przy", "przez", "pod", "nad", "bez", "dla",
    "ku", "i", "a", "że", "bo", "lecz", "czy", "ni", "nie",
];

/// Enclitics: the reflexive, the short pronouns and the conditional particle.
const ENCLITICS: &[&str] = &["się", "mi", "cię", "go", "mu", "by"];

/// Stressed, but weaker than content words.
const FUNCTION_WORDS: &[&str] = &[
    "ja", "ty", "on", "ona", "ono", "my", "wy", "oni", "one", "ten", "ta", "to", "te", "ci", "je", "ją", "ich", "im",
    "nas", "was", "nam", "wam", "jest", "są", "był", "była", "było", "byli", "były", "tak", "też", "już", "tylko",
    "bardzo", "tu", "tam",
];

/// Words that open a wh-question.
#[rustfmt::skip] // rows of words
const QUESTION_WORDS: &[&str] = &[
    "kto", "co", "gdzie", "kiedy", "jak", "dlaczego", "czemu", "ile", "który", "która", "które", "jaki", "jaka",
    "jakie", "czyj", "czyja", "czyje", "skąd", "dokąd", "którędy", "kogo", "komu", "kim", "czego", "czym",
];

/// The conjunctions a consonant preposition cannot stand before: w or z
/// before one of them is a letter (w i z).
const CONJUNCTIONS: &[&str] =
    &["i", "a", "oraz", "albo", "lub", "ani", "ni", "czy", "ale", "lecz", "że", "iż", "bo", "więc", "zaś"];

/// The name of a letter in Polish ("b" -> "be", "ż" -> "żet"); empty for
/// anything else.
pub fn letter_name(letter: &[char]) -> &'static str {
    LETTER_NAMES.iter().find(|&&(l, _)| eq(letter, l)).map_or("", |&(_, name)| name)
}

/// The name of a symbol read wherever it stands inside a clause (".", ":",
/// "%": kropka, dwukropek, procent); `None` otherwise.
pub fn symbol_name(c: char) -> Option<&'static str> {
    SYMBOLS.iter().find(|&&(symbol, _)| symbol == c).map(|&(_, name)| name)
}

/// The name of a digit, a punctuation mark or a symbol when spelled; `None`
/// for a character without one.
pub fn spelled_name(character: &str) -> Option<&'static str> {
    SPELLED.iter().find(|&&(c, _)| c == character).map(|&(_, name)| name)
}

/// A word that leans on the next one.
pub fn is_proclitic(w: &[char]) -> bool {
    is_one_of(w, PROCLITICS)
}

/// A word that leans on the one before it.
pub fn is_enclitic(w: &[char]) -> bool {
    is_one_of(w, ENCLITICS)
}

/// A conjunction (i, oraz, lub, czy, że ...).
pub fn is_conjunction(w: &[char]) -> bool {
    is_one_of(w, CONJUNCTIONS)
}

/// A preposition of one consonant, spoken with the word after it.
pub fn is_consonant_preposition(w: &[char]) -> bool {
    is_one_of(w, &["w", "z"])
}

/// A word stressed more weakly than a content word.
pub fn is_function_word(w: &[char]) -> bool {
    is_one_of(w, FUNCTION_WORDS)
}

/// A word that opens a wh-question (kto, co, gdzie, jak, dlaczego ...).
pub fn is_question_word(w: &[char]) -> bool {
    is_one_of(w, QUESTION_WORDS)
}
