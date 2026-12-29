//! Slovenian letter, symbol and character names and the classes of its
//! function words (Toporišič, Slovenska slovnica: naslonke; Slovenski
//! pravopis).

use crate::text::frontend::letters::{eq, is_one_of, is_vowel_letter};

/// The two consonants that a real word of three letters begins with (vse, kdo, gre,
/// dva, šla, hči among the forms of Sloleks 3.1), and those of the short names PRO,
/// CRO, SKI, PLA and the English THE, SHE, CHI. Three letters in capitals that begin
/// otherwise are an abbreviation: FBI, NBA, GPU, KPI, JLA, HSE (ISSUES.md I-202).
#[rustfmt::skip]
const CCV_ONSETS: &[&str] = &[
    "bl", "br", "ch", "cr", "cv", "dn", "dr", "dv", "gd", "gl", "gn", "gr", "hč", "kd", "kj", "kl", "kr", "kv",
    "mr", "nj", "pl", "pn", "pr", "ps", "rd", "rj", "rt", "rž", "sh", "sk", "sl", "sm", "sn", "sp", "sr", "st",
    "sv", "šč", "šl", "št", "th", "tj", "tk", "tl", "tr", "vr", "vs", "zl", "zn", "zr", "zv", "žd", "žg", "žr",
];

/// Whether three letters in capitals, two consonants and a vowel, are a word. ZDA is
/// none, though zdi is one, nor is PSA: SUK 1.1 has ZDA 314 times and PSA 11 times, all
/// of them the abbreviation.
pub fn is_short_ccv_word(w: &[char]) -> bool {
    w.get(..2).is_some_and(|onset| is_one_of(onset, CCV_ONSETS)) && !eq(w, "psa") || eq(w, "zdi")
}

/// The words of two letters, a vowel and a consonant, which in capitals are no
/// abbreviation: VHOD IN IZHOD, ODPRTO OB SOBOTAH, 24 UR NA DAN. Until 2026-12-29 the list
/// was the Croatian one, and *in*, the commonest of them all, was spelled (ISSUES.md I-264).
const SHORT_VC_WORDS: &[&str] =
    &["in", "ob", "od", "on", "iz", "en", "ur", "um", "ah", "eh", "oh", "uh", "aj", "ej", "oj", "uf", "al"];

pub fn is_short_word(w: &[char]) -> bool {
    is_one_of(w, SHORT_VC_WORDS)
}

/// Whether four or five letters in capitals that begin with three consonants are a word:
/// v before s or z and another consonant is a prefix (VSTOP, VZHOD, VZPON, VZMET).
pub fn opens_word(w: &[char]) -> bool {
    matches!(w, ['v', 's' | 'z', c, vowel, ..] if !is_vowel_letter(*c) && is_vowel_letter(*vowel))
}

/// The words of three letters with a syllabic r between two consonants, the genitive
/// plurals (črk, zrn) among them (Slovenski pravopis 2001). Any other three in capitals
/// are an abbreviation: CRM, DRM, CRC, SRT (ISSUES.md I-260).
#[rustfmt::skip]
const CRC_WORDS: &[&str] = &[
    "brk", "brv", "brž", "črk", "črn", "črt", "črv", "drn", "drv", "drž", "grb", "grč", "grd", "grk", "grl", "grm",
    "hrt", "krč", "krk", "krn", "krp", "krt", "mrk", "prd", "prh", "prs", "prt", "prv", "srd", "srh", "srn", "srp",
    "srž", "trd", "trg", "trk", "trn", "trs", "trt", "vrb", "vrč", "vrh", "vrt", "vrv", "zrn",
];

/// Whether three letters in capitals with an r between two consonants are a word.
pub fn is_short_crc_word(w: &[char]) -> bool {
    is_one_of(w, CRC_WORDS)
}

/// Whether four or five letters in capitals with no vowel behind the first one or two are a
/// word: the participles and nouns in a consonant and -rl, -rt (UMRL, ODPRL, ODPRT, OCVRT,
/// OBRT, OČRT), and AIDS, which is said as one. Any other is spelled: OECD, EBRD, ADSL, AUKN
/// (ISSUES.md I-316).
pub fn is_short_vccc_word(w: &[char]) -> bool {
    matches!(w, [.., c, 'r', 'l' | 't'] if !is_vowel_letter(*c)) || is_one_of(w, &["aids", "ernst", "obrv", "obrh"])
}

/// Slovenska abeceda (Slovenski pravopis 2001, § 7-9, "Imena črk"): the
/// vowels á é í ó ú, the consonants bé cé čé dé ef gé há jé ká èl èm èn pé èr
/// ès èš té vé zé žé (the rules also allow the sound with a schwa, bə, cə,
/// which is the spelling by sounds, and so dvojni və for w: `expand_words()`
/// of the shared tokenizer). The letters of other alphabets: kú, dvojni vé,
/// íks, ípsilon; ć and đ are mehki čé and mehki džé, dž is trdi džé. The
/// pronunciation of the names is in the lexicon.
const LETTER_NAMES: &[(&str, &str)] = &[
    ("a", "a"),
    ("b", "be"),
    ("c", "ce"),
    ("č", "če"),
    ("d", "de"),
    ("e", "e"),
    ("f", "ef"),
    ("g", "ge"),
    ("h", "ha"),
    ("i", "i"),
    ("j", "je"),
    ("k", "ka"),
    ("l", "el"),
    ("m", "em"),
    ("n", "en"),
    ("o", "o"),
    ("p", "pe"),
    ("r", "er"),
    ("s", "es"),
    ("š", "eš"),
    ("t", "te"),
    ("u", "u"),
    ("v", "ve"),
    ("z", "ze"),
    ("ž", "že"),
    ("q", "ku"),
    ("w", "dvojni ve"),
    ("x", "iks"),
    ("y", "ipsilon"),
    ("ć", "mehki če"),
    ("đ", "mehki dže"),
    ("lj", "el je"),
    ("nj", "en je"),
    ("dž", "trdi dže"),
];

/// Symbols read by name where they stand inside a clause: the period that is
/// not a clause end, the colon of a clock time, and the signs that follow a
/// number.
const SYMBOLS: &[(char, &str)] = &[
    ('.', "pika"),
    ('\u{2024}', "pika"), // the decimal point, from the number converter
    (':', "dvopičje"),
    ('!', "klicaj"),
    ('%', "odstotkov"),
    ('&', "in"),
    ('+', "plus"),
    ('±', "plus minus"),
    ('=', "enako"),
    ('@', "afna"),
    ('€', "evrov"),
    ('$', "dolarjev"),
    ('°', "stopinj"),
];

/// The names of digits, punctuation and symbols when spelled (the Croatian
/// ones are in `data/dictionary/spelling.json`). Slovenian usage: Slovenski
/// pravopis 2001, "Ločila"; the names of the computer symbols as the
/// Slovenian localizations of NVDA and Windows give them.
const SPELLED: &[(&str, &str)] = &[
    ("0", "nič"),
    ("1", "ena"),
    ("2", "dve"),
    ("3", "tri"),
    ("4", "štiri"),
    ("5", "pet"),
    ("6", "šest"),
    ("7", "sedem"),
    ("8", "osem"),
    ("9", "devet"),
    (" ", "presledek"),
    (".", "pika"),
    (",", "vejica"),
    ("!", "klicaj"),
    ("?", "vprašaj"),
    (";", "podpičje"),
    (":", "dvopičje"),
    ("-", "vezaj"),
    ("_", "podčrtaj"),
    ("'", "opuščaj"),
    ("\"", "narekovaj"),
    ("(", "oklepaj"),
    (")", "zaklepaj"),
    ("[", "oglati oklepaj"),
    ("]", "oglati zaklepaj"),
    ("{", "zaviti oklepaj"),
    ("}", "zaviti zaklepaj"),
    ("/", "poševnica"),
    ("\\", "leva poševnica"),
    ("@", "afna"),
    ("#", "lojtra"),
    ("$", "dolar"),
    ("%", "odstotek"),
    ("^", "strešica"),
    ("&", "in"),
    ("*", "zvezdica"),
    ("+", "plus"),
    ("=", "enačaj"),
    ("<", "manjše"),
    (">", "večje"),
    ("|", "navpičnica"),
    ("~", "tilda"),
    ("`", "krativec"),
    ("€", "evro"),
    ("£", "funt"),
    ("°", "stopinja"),
    ("§", "paragraf"),
    ("–", "pomišljaj"),
    ("—", "dolgi pomišljaj"),
    ("…", "tripičje"),
    ("„", "narekovaj"),
    ("“", "narekovaj"),
    ("”", "narekovaj"),
    ("«", "narekovaj"),
    ("»", "narekovaj"),
    ("‚", "opuščaj"),
    ("‘", "opuščaj"),
    ("’", "opuščaj"),
    ("©", "avtorske pravice"),
    ("®", "registrirana znamka"),
    ("™", "blagovna znamka"),
    ("·", "pika na sredini"),
    ("•", "krogec"),
    ("×", "krat"),
    ("÷", "deljeno"),
    ("±", "plus minus"),
    ("‰", "promil"),
    ("²", "na kvadrat"),
    ("³", "na tretjo"),
    ("µ", "mikro"),
    ("→", "puščica desno"),
    ("←", "puščica levo"),
    ("↑", "puščica gor"),
    ("↓", "puščica dol"),
    ("¼", "četrt"),
    ("½", "pol"),
    ("¾", "tri četrt"),
];

/// Proclitics: prepositions and conjunctions without a stress of their own.
const PROCLITICS: &[&str] = &[
    "v", "na", "za", "pri", "po", "s", "z", "k", "h", "o", "ob", "od", "do", "iz", "brez", "čez", "med", "nad", "pod",
    "pred", "skozi", "proti", "zoper", "u", "in", "pa", "ter", "ali", "da", "ki", "ko", "ker", "če", "a", "ne", "naj",
    "saj", "le", "še", "že", "ni", "niti",
];

/// Enclitics: the forms of biti, the future auxiliary, the conditional
/// particle and the short pronouns.
const ENCLITICS: &[&str] = &[
    "sem", "si", "je", "sva", "sta", "smo", "ste", "so", "bom", "boš", "bo", "bova", "bosta", "bomo", "boste", "bodo",
    "bi", "me", "te", "se", "ga", "jo", "ju", "jih", "mi", "ti", "mu", "ji", "jim", "nam", "vam", "nas", "vas", "nju",
];

/// Stressed, but weaker than content words. Not bila, bilo, bili, bile: the
/// participle of biti is a verb with an accent of its own on the last
/// syllable (bilà biló bilí bilè), which as a function word's small movement
/// was lost after the higher bi and heard on the first syllable.
const FUNCTION_WORDS: &[&str] = &[
    "jaz", "ti", "on", "ona", "ono", "mi", "vi", "oni", "one", "midva", "vidva", "onadva", "ta", "to", "tisti",
    "tista", "tisto", "tega", "temu", "tem", "teh", "tej", "moj", "moja", "moje", "tvoj", "tvoja", "tvoje", "njegov",
    "njegova", "njen", "njena", "naš", "naša", "vaš", "vaša", "svoj", "svoja", "svoje", "njihov", "njihova", "vse",
    "vsi", "ves", "vsa", "vsak", "vsaka", "vsako", "nekaj", "nekdo", "nič", "nihče", "nekateri", "neki", "neka",
    "neko", "tudi", "samo", "le", "zelo", "prav", "tako", "tam", "tu", "tukaj", "zdaj", "sedaj", "potem", "nato",
    "zato", "torej", "pa", "sicer", "ampak", "vendar", "toda", "kajti", "zakaj", "bil", "biti", "bodi", "bodite",
    "nisem", "nisi", "ni", "nismo", "niste", "niso", "nisva", "nista", "bova", "bosta", "ima", "imam", "imaš", "imamo",
    "imate", "imajo", "nima", "nimam", "lahko", "mora", "moram", "treba", "more", "morem", "mene", "tebe", "sebe",
    "njega", "nje", "njih", "njo", "njim", "njemu", "njej", "nama", "vama", "naju", "vaju", "okoli", "okrog", "poleg",
    "zraven", "mimo", "blizu", "zaradi", "glede", "namesto", "razen", "kljub", "preko", "prek", "izza", "izpod",
    "iznad", "izpred", "kot", "kakor", "kadar", "dokler", "preden", "medtem", "čeprav", "četudi", "ja", "da", "ne",
    "seveda", "morda", "mogoče", "verjetno",
];

/// Words that open a wh-question.
#[rustfmt::skip] // rows of words
const QUESTION_WORDS: &[&str] = &[
    "kdo", "kaj", "kje", "kam", "kod", "kdaj", "kako", "zakaj", "koliko", "kateri", "katera", "katero", "katerega",
    "kateremu", "katerem", "katerih", "katerim", "katere", "čigav", "čigava", "čigavo", "kakšen", "kakšna", "kakšno",
    "kakšni", "kakšne", "kolikšen", "kolikšna", "odkod", "odkje", "doklej", "komu", "koga", "kom", "čemu", "česa",
    "čim", "kolikokrat",
];

/// The name of a letter in Slovenian ("b" -> "be", "š" -> "eš", "w" ->
/// "dvojni ve"; Slovenski pravopis § 7); empty for anything else. The letter
/// is as `spelling_letter()` returns it.
pub fn letter_name(letter: &[char]) -> &'static str {
    LETTER_NAMES.iter().find(|&&(l, _)| eq(letter, l)).map_or("", |&(_, name)| name)
}

/// What a letter is spelled as by sounds where its sound alone is not
/// enough: ć and đ, which the Slovenian alphabet does not have, are "mehki
/// ć" and "mehki đ", the letter by its sound, when they are spelled or typed
/// (the maintainer's requests of 2026-12-02; by names they are mehki če and
/// mehki dže, Slovenski pravopis § 7, and in running text, Katić, Đurić,
/// they are read as before). The text goes through the front end, which
/// reads the lone letter by its sound in that mode. `None` for any other
/// letter: its sound alone.
pub fn spelled_by_sound(letter: &[char]) -> Option<&'static str> {
    if eq(letter, "ć") {
        Some("mehki ć")
    } else if eq(letter, "đ") {
        Some("mehki đ")
    } else {
        None
    }
}

/// The name of a symbol read wherever it stands inside a clause (".", ":",
/// "%": pika, dvopičje, odstotkov); `None` otherwise.
pub fn symbol_name(c: char) -> Option<&'static str> {
    SYMBOLS.iter().find(|&&(symbol, _)| symbol == c).map(|&(_, name)| name)
}

/// The name of a digit, a punctuation mark or a symbol when spelled ("1" ->
/// "ena", "." -> "pika", "@" -> "afna"); `None` for a character without one.
pub fn spelled_name(character: &str) -> Option<&'static str> {
    SPELLED.iter().find(|&&(c, _)| c == character).map(|&(_, name)| name)
}

/// A word that leans on the next one: the monosyllabic prepositions and
/// conjunctions, ne, naj.
pub fn is_proclitic(w: &[char]) -> bool {
    is_one_of(w, PROCLITICS)
}

/// A word that leans on the one before it: the forms of biti and the future,
/// bi, the short pronouns.
pub fn is_enclitic(w: &[char]) -> bool {
    is_one_of(w, ENCLITICS)
}

/// A word stressed more weakly than a content word.
pub fn is_function_word(w: &[char]) -> bool {
    is_one_of(w, FUNCTION_WORDS)
}

/// A word that opens a wh-question (kdo, kaj, kje, kako, zakaj, kateri, ...).
pub fn is_question_word(w: &[char]) -> bool {
    is_one_of(w, QUESTION_WORDS)
}
