//! The function words of Croatian, the names of the symbols and of the
//! letters.

use crate::text::frontend::LanguageWords;
use crate::text::frontend::letters::{eq, is_one_of};

/// Words that lean on the next one.
pub const PROCLITICS: &[&str] = &[
    "u", "na", "o", "po", "za", "iz", "od", "do", "sa", "s", "k", "ka", "uz", "niz", "bez", "kod", "pod", "nad",
    "pred", "pri", "kroz", "i", "a", "ni", "da", "pa", "te", "no", "ne", "al",
];

/// Words that lean on the one before them.
pub const ENCLITICS: &[&str] = &[
    "sam", "si", "je", "smo", "ste", "su", "ću", "ćeš", "će", "ćemo", "ćete", "bih", "bi", "bismo", "biste", "me",
    "te", "se", "ga", "ju", "ih", "mi", "ti", "mu", "joj", "im", "nam", "vam", "li",
];

/// Cardinal numbers after which a thousand or million word stands in the
/// genitive plural (pet tisuća, dvadeset hiljada, sto milijuna).
pub const COUNTING_NUMBERS: &[&str] = &[
    "pet",
    "šest",
    "sedam",
    "osam",
    "devet",
    "deset",
    "jedanaest",
    "dvanaest",
    "trinaest",
    "četrnaest",
    "petnaest",
    "šesnaest",
    "sedamnaest",
    "osamnaest",
    "devetnaest",
    "dvadeset",
    "trideset",
    "četrdeset",
    "pedeset",
    "šezdeset",
    "sedamdeset",
    "osamdeset",
    "devedeset",
    "sto",
    "stotinu",
    "dvjesto",
    "dvjesta",
    "dvesta",
    "tristo",
    "trista",
    "četiristo",
    "petsto",
    "šeststo",
    "sedamsto",
    "osamsto",
    "devetsto",
];

/// Stressed, but weaker than content words.
pub const FUNCTION_WORDS: &[&str] = &[
    "ali", "ili", "ako", "kad", "kada", "dok", "jer", "nego", "kao", "koji", "koja", "koje", "kojeg", "kojem", "kojoj",
    "koju", "ovaj", "ova", "ovo", "taj", "ta", "to", "onaj", "ona", "ono", "on", "oni", "one", "ja", "vi", "moj",
    "moja", "moje", "tvoj", "tvoja", "tvoje", "njegov", "njen", "naš", "vaš", "svoj", "svoja", "svoje", "sve", "svi",
    "još", "već", "samo", "bio", "bila", "bilo", "bili", "biti", "jesam", "jesi", "jest", "jeste", "jesmo", "jesu",
    "nije", "nisam", "nisi", "nismo", "niste", "nisu", "neće", "neću", "hoću", "hoće", "može", "mogu", "treba", "ima",
    "nema", "zato", "tako", "tu", "oko", "preko", "prema", "poslije", "posle", "prije", "pre", "nakon", "između",
    "među", "protiv", "zbog", "radi", "osim", "iznad", "ispod", "ispred", "iza", "pokraj", "pored", "blizu", "mene",
    "tebe", "sebe", "njega", "nje", "njih", "nas", "vas", "što", "šta", "neki", "neka", "neko", "vrlo", "jako", "tež",
];

/// Words that open a wh-question.
pub const QUESTION_WORDS: &[&str] = &[
    "tko", "ko", "što", "šta", "gdje", "gde", "kada", "kad", "kako", "zašto", "koliko", "koji", "koja", "koje",
    "kojeg", "kojem", "koju", "čiji", "čija", "čije", "kamo", "kuda", "odakle", "otkud", "čime", "čega", "čemu",
    "kome", "koga", "kim", "kakav", "kakva", "kakvo",
];

/// Two-letter words written vowel + consonant that are real words, so an
/// all-caps "ON" or "IZ" is not spelled out like "IT" or "UK".
const SHORT_VC_WORDS: &[&str] =
    &["on", "od", "uz", "iz", "ih", "im", "um", "ah", "oh", "eh", "uh", "al", "il", "ej", "aj", "oj", "uf", "as", "ar"];

pub fn is_short_vc_word(w: &[char]) -> bool {
    is_one_of(w, SHORT_VC_WORDS)
}

/// The two consonants that a real word of three letters begins with (sve, tko, dva,
/// pri, zna, gđa, kći in hrLex and srLex 1.3), and those of the short names PRO, CRO,
/// SKI, PLA, and the English THE, SHE, CHI. Three letters in capitals that begin
/// otherwise are an abbreviation: FBI, NBA, GPU, CPU, KPI, NLO (ISSUES.md I-202).
#[rustfmt::skip]
const CCV_ONSETS: &[&str] = &[
    "bd", "bl", "br", "ch", "cr", "dn", "dr", "dv", "dž", "fr", "gd", "gđ", "gl", "gn", "gr", "kć", "kl", "kr", "lj",
    "mr", "nj", "pl", "pr", "ps", "rđ", "rt", "rž", "sh", "sj", "sk", "sl", "sm", "sn", "sp", "sr", "st", "sv",
    "št", "th", "tk", "tl", "tr", "vr", "zb", "zl", "zn", "zr",
];

/// The words of three letters with a syllabic r between two consonants. Any other three
/// in capitals are an abbreviation: CRM, DRM, CRC, SRT, HRK (ISSUES.md I-260).
#[rustfmt::skip]
const CRC_WORDS: &[&str] = &[
    "brk", "brz", "crn", "crv", "drž", "grb", "grč", "grk", "grm", "hrt", "krč", "krk", "krn", "krš", "krv", "mrk",
    "mrs", "mrš", "prd", "srđ", "srp", "srž", "trg", "trk", "trn", "trs", "vrč", "vrg", "vrh", "vrt",
];

/// The words of four or five letters with no vowel behind the first (hrLex, srLex 1.3), and
/// the abbreviations of this shape that are said as words (AIDS, OEBS, OESS). Any other in
/// capitals is spelled: EBRD, OECD, ADSL, ISBN, UNDP (ISSUES.md I-316).
#[rustfmt::skip]
const VCCC_WORDS: &[&str] = &[
    "aids", "engl", "ernst", "istrt", "obrt", "oebs", "oess", "opšt", "osvrt", "ovrh", "uprt", "uskrs", "utrt", "uvrh",
    "uštrb", "eltz",
];

/// Symbols that are read by name wherever they stand: the symbol and its
/// Croatian name. The marks are here for the cases where the clause
/// splitter leaves them inside a clause: glued to the next character, as in
/// "datoteka.txt", "3.14", "12:30" (synthesizer B reads them the same way; a
/// comma, semicolon or question mark inside a word is silent there and here).
const SYMBOLS: [(char, &str); 13] = [
    ('.', "točka"),
    // The decimal point, from the number converter
    ('\u{2024}', "točka"),
    (':', "dvotočka"),
    ('!', "uskličnik"),
    ('%', "posto"),
    ('&', "i"),
    ('+', "plus"),
    ('±', "plus minus"),
    ('=', "jednako"),
    ('@', "et"),
    ('€', "eura"),
    ('$', "dolara"),
    ('°', "stupnjeva"),
];

/// Names of the letters, by the Croatian orthography: a, be, ce, če, će, de,
/// dže, đe, e, ef, ge, ha, i, je, ka, el, elj, em, en, enj, o, pe, er, es,
/// eš, te, u, ve, ze, že. The foreign letters: ku, duplo ve, iks, ipsilon
/// (the reading of w by sounds, duplo və, is the tokenizer's).
const LETTER_NAMES: [(&str, &str); 34] = [
    ("a", "a"),
    ("b", "be"),
    ("c", "ce"),
    ("č", "če"),
    ("ć", "će"),
    ("d", "de"),
    ("dž", "dže"),
    ("đ", "đe"),
    ("e", "e"),
    ("f", "ef"),
    ("g", "ge"),
    ("h", "ha"),
    ("i", "i"),
    ("j", "je"),
    ("k", "ka"),
    ("l", "el"),
    ("lj", "elj"),
    ("m", "em"),
    ("n", "en"),
    ("nj", "enj"),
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
    ("w", "duplo ve"),
    ("x", "iks"),
    ("y", "ipsilon"),
];

/// The name of a letter; empty for anything that is not a letter.
pub fn letter_name(letter: &[char]) -> &'static str {
    LETTER_NAMES.iter().find(|(known, _)| eq(letter, known)).map_or("", |&(_, name)| name)
}

/// What the shared tokenizer asks of Croatian.
pub struct Words;

impl LanguageWords for Words {
    fn symbol_name(&self, c: char) -> Option<&'static str> {
        SYMBOLS.iter().find(|&&(symbol, _)| symbol == c).map(|&(_, name)| name)
    }

    fn letter_name(&self, letter: &[char]) -> &'static str {
        letter_name(letter)
    }

    fn is_proclitic(&self, w: &[char]) -> bool {
        is_one_of(w, PROCLITICS)
    }

    fn is_enclitic(&self, w: &[char]) -> bool {
        is_one_of(w, ENCLITICS)
    }

    fn is_consonant_preposition(&self, w: &[char]) -> bool {
        is_one_of(w, &["s", "k"])
    }

    fn preposition_takes(&self, next: &[char], after: &[char]) -> bool {
        !after.is_empty() && is_one_of(next, &["te", "po", "do"]) || eq(next, "i") && eq(after, "bez")
    }

    fn is_short_word(&self, w: &[char]) -> bool {
        is_short_vc_word(w)
    }

    fn is_short_ccv_word(&self, w: &[char]) -> bool {
        w.get(..2).is_some_and(|onset| is_one_of(onset, CCV_ONSETS))
    }

    fn is_short_crc_word(&self, w: &[char]) -> bool {
        is_one_of(w, CRC_WORDS)
    }

    fn is_short_vccc_word(&self, w: &[char]) -> bool {
        is_one_of(w, VCCC_WORDS)
    }

    fn elides_li(&self) -> bool {
        true
    }

    fn is_acronym(&self, w: &[char]) -> bool {
        // HRT in capitals is the Croatian radio-television, hrt and Hrt the
        // greyhound: the Croatian tester's answer of 2026-12-09 (ISSUES.md
        // I-45), against the rule that the letters do not change the reading
        is_one_of(w, &["hrt"])
    }
}
