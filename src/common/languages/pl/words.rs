//! Polish letter, symbol and character names and the classes of its function
//! words.
//!
//! The letter names follow SGJP, the Rada Języka Polskiego and the PWN
//! advice, the names of the marks the Rada's rules and NVDA's Polish symbol
//! table, the clitics and prepositions the accentual groups of the PWN
//! advice; each list names its sources.

use crate::text::frontend::letters::{eq, is_one_of};

/// The names of the letters of the Polish alphabet, and of the letters of
/// other alphabets a Polish text may hold: the names SGJP has as nouns (be,
/// ce, cie, ef, gie, ha, jot, eł, eń, eś, fau, wu, iks, igrek, zet, ziet, żet;
/// jot, zet and żet as the Rada Języka Polskiego names them, Zasady pisowni
/// i interpunkcji polskiej 7.1, 5) and ż as żet (the Poradnia Językowa PWN,
/// "nazwy liter", 24.05.2012); ó as u kreska, the name RHVoice's Polish rules
/// give it (`spell.foma`, `lseq.foma`), by the maintainer's answer of
/// 2026-12-02 (SGJP and the PWN advice have o kreskowane).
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
    ("ó", "u kreska"),
    ("p", "pe"),
    ("q", "ku"),
    ("r", "er"),
    ("s", "es"),
    ("ś", "eś"),
    ("t", "te"),
    ("u", "u"),
    ("v", "fau"),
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

/// The names of the digits, punctuation marks and symbols when spelled: the
/// punctuation marks as the Rada Języka Polskiego names them (Zasady
/// pisowni i interpunkcji polskiej: kropka, przecinek, dwukropek, średnik,
/// wykrzyknik, pytajnik, cudzysłów, apostrof, myślnik, wielokropek, łącznik,
/// ukośnik, nawias), the other signs as NVDA's Polish symbol table names them
/// (NVDA 2026.3.1, pl/symbols.dic), the sign & as the conjunction it stands
/// for.
#[rustfmt::skip] // rows of names
const SPELLED: &[(&str, &str)] = &[
    ("0", "zero"), ("1", "jeden"), ("2", "dwa"), ("3", "trzy"), ("4", "cztery"), ("5", "pięć"), ("6", "sześć"),
    ("7", "siedem"), ("8", "osiem"), ("9", "dziewięć"),
    (".", "kropka"), (",", "przecinek"), (":", "dwukropek"), (";", "średnik"), ("!", "wykrzyknik"),
    ("?", "pytajnik"), ("\"", "cudzysłów"), ("„", "cudzysłów"), ("”", "cudzysłów"), ("“", "cudzysłów"),
    ("«", "cudzysłów"), ("»", "cudzysłów"), ("'", "apostrof"), ("’", "apostrof"), ("‘", "apostrof"),
    ("—", "myślnik"), ("–", "półpauza"), ("…", "wielokropek"), ("-", "łącznik"), ("/", "ukośnik"),
    ("(", "lewy nawias"), (")", "prawy nawias"), ("[", "lewy kwadratowy"), ("]", "prawy kwadratowy"),
    ("{", "lewy klamrowy"), ("}", "prawy klamrowy"), ("\\", "bekslesz"), ("@", "małpa"),
    ("#", "hasz"), ("$", "dolar"), ("%", "procent"), ("‰", "promil"), ("&", "i"), ("*", "gwiazdka"),
    ("+", "plus"), ("−", "minus"), ("=", "równa się"), ("<", "mniejsze"), (">", "większe"), ("^", "daszek"),
    ("_", "podkreślacz"), ("`", "akcent"), ("|", "kreska pionowa"), ("~", "tylda"), ("§", "paragraf"),
    ("°", "stopień"), ("€", "euro"), ("£", "funt"), ("¢", "cent"), ("×", "razy"), ("÷", "dzielenie"),
    ("±", "plus minus"), ("½", "jedna druga"), ("¼", "jedna czwarta"), ("¾", "trzy czwarte"),
    ("©", "znak praw autorskich"), ("®", "zarejestrowany"), ("™", "znak handlowy"), ("²", "kwadrat"),
    ("³", "sześcian"), ("•", "punktor"), ("·", "kropka środkowa"), (" ", "spacja"), ("\u{a0}", "spacja"),
    ("\t", "tab"),
];

/// Proclitics, without a stress of their own: the one-syllable prepositions
/// and the negation nie before a verb of two syllables or more (A. Czesak,
/// "akcent wyrazów jednosylabowych", Poradnia Językowa PWN, 11.05.2004,
/// after H. Jadacka, "Akcent", Nowy słownik poprawnej polszczyzny PWN, 1999:
/// do sądu, nad ranem, nie żałuję), and the one-syllable conjunctions.
const PROCLITICS: &[&str] = &[
    "w", "we", "z", "ze", "do", "na", "po", "za", "od", "ode", "o", "u", "przy", "przez", "pod", "nad", "bez", "dla",
    "ku", "przed", "spod", "znad", "sprzed", "zza", "prócz", "wśród", "i", "a", "że", "bo", "lecz", "czy", "ni", "nie",
];

/// Enclitics, leaning on the word before them: the reflexive, the one-
/// syllable forms of the personal pronouns (Czesak 2004: przeczytam ci) and
/// the conditional particle.
const ENCLITICS: &[&str] = &["się", "mi", "ci", "cię", "go", "mu", "by"];

/// The prepositions a one-syllable pronoun after them leans on, stressed on
/// their last syllable (Czesak 2004: do nas, koło nas).
const PREPOSITIONS: &[&str] = &[
    "do", "na", "po", "za", "od", "ode", "o", "u", "przy", "przez", "pod", "nad", "bez", "dla", "ku", "przed", "we",
    "ze", "spod", "znad", "sprzed", "zza", "prócz", "wśród", "przede", "beze", "nade", "pode", "koło", "obok", "poza",
    "ponad", "przeciw", "między", "wobec", "według", "oprócz", "mimo", "wokół", "około",
];

/// The one-syllable forms of the personal pronouns after a preposition.
const PRONOUNS_AFTER_PREPOSITION: &[&str] =
    &["mnie", "mną", "nas", "nam", "was", "wam", "cię", "nim", "niej", "nich", "nią", "nie"];

/// Set phrases of a preposition and a word of one syllable stressed on the
/// preposition (Czesak 2004: pojechać na wieś, wyjść za mąż, trzy po trzy;
/// K. Kłosińska, "Akcent w wyrażeniach przyimkowych", Poradnia Językowa PWN,
/// 22.01.2018: za mąż, na noc, na dzień, za coś). Elsewhere the word after
/// the preposition keeps its stress (bez burz, do kin, za wsią: Kłosińska).
const SET_PHRASES: &[(&str, &str)] =
    &[("na", "wieś"), ("za", "mąż"), ("po", "trzy"), ("na", "noc"), ("na", "dzień"), ("za", "coś")];

/// The personal pronouns that are subjects, which keep their stress after
/// nie.
const SUBJECT_PRONOUNS: &[&str] = &["ja", "ty", "on", "my", "wy"];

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

/// A preposition a one-syllable pronoun leans on.
pub fn is_preposition(w: &[char]) -> bool {
    is_one_of(w, PREPOSITIONS)
}

/// A one-syllable form of a personal pronoun after a preposition.
pub fn is_pronoun_after_preposition(w: &[char]) -> bool {
    is_one_of(w, PRONOUNS_AFTER_PREPOSITION)
}

/// A set phrase stressed on its preposition.
pub fn is_set_phrase(preposition: &[char], word: &[char]) -> bool {
    SET_PHRASES.iter().any(|&(p, w)| eq(preposition, p) && eq(word, w))
}

/// A personal pronoun that is a subject.
pub fn is_subject_pronoun(w: &[char]) -> bool {
    is_one_of(w, SUBJECT_PRONOUNS)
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
