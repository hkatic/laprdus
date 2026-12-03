//! Spanish words the rules need to know: the unstressed ones, the question
//! words, the names of letters and signs.
//!
//! Sources: RAE/ASALE, DPD "acento" 1.1 (which words are unstressed), "tilde²"
//! 3 (tú and tu, qué and que), "abecedario" and the entry of each letter (its
//! name).

use crate::text::frontend::LanguageWords;

/// Words said without a stress of their own (DPD "acento" 1.1b): articles,
/// possessives before the noun, object pronouns, relatives, conjunctions,
/// prepositions (but *según* and *vía*), *tan*, *san* and the titles before a
/// name. What is spelled like a stressed word (the noun *sobre*, the verb
/// *para*) is read as the unstressed one unless it ends the phrase.
const UNSTRESSED: &[&str] = &[
    "el", "la", "los", "las", "lo", "al", "del", // articles
    "mi", "mis", "tu", "tus", "su", "sus", "nuestro", "nuestra", "nuestros", "nuestras", "vuestro", "vuestra",
    "vuestros", "vuestras", // possessives
    "me", "te", "se", "le", "les", "nos", "os", // pronouns
    "que", "quien", "quienes", "cuyo", "cuya", "cuyos", "cuyas", "como", "cuando", "donde", "adonde", "cuanto",
    "cuanta", "cuantos", "cuantas", // relatives
    "y", "e", "o", "u", "ni", "si", "pero", "mas", "sino", "porque", "pues", "aunque", "conque", // conjunctions
    "a", "ante", "bajo", "con", "contra", "de", "desde", "durante", "en", "entre", "hacia", "hasta", "mediante",
    "para", "por", "sin", "sobre", "tras", // prepositions
    "tan", "san", "don", "doña", "fray", "sor", "aun", // adverbs, titles
];

/// Stressed words that carry little of the sentence: a smaller movement of the
/// melody than on a noun or a verb (provisional).
const LIGHT: &[&str] = &[
    "un", "una", "unos", "unas", "no", "ya", "es", "son", "era", "eran", "fue", "fueron", "ser", "soy", "eres",
    "somos", "está", "están", "estoy", "estás", "ha", "han", "he", "has", "hemos", "hay", "había", "muy", "más", "yo",
    "tú", "él", "ella", "ellos", "ellas", "usted", "ustedes", "este", "esta", "estos", "estas", "ese", "esa", "esos",
    "esas", "eso", "esto", "cada", "todo", "toda", "todos", "todas",
];

/// The question words, with the accent that makes them stressed (DPD
/// "tilde²" 3.2).
const QUESTION_WORDS: &[&str] = &[
    "qué", "quién", "quiénes", "cuál", "cuáles", "cómo", "cuándo", "dónde", "adónde", "cuánto", "cuánta", "cuántos",
    "cuántas", "cuán", "porqué", "cúyo",
];

/// Words of one or two letters that are words in capitals too, and no
/// abbreviation (UN DÍA, NO).
const SHORT_WORDS: &[&str] = &[
    "a", "e", "o", "u", "y", "al", "da", "de", "dé", "di", "el", "él", "en", "es", "fe", "ha", "he", "id", "ir", "la",
    "le", "lo", "me", "mi", "mí", "ni", "no", "os", "se", "sé", "si", "sí", "su", "te", "té", "tu", "tú", "un", "va",
    "ve", "vi", "ya", "yo", "oí", "oh", "ah",
];

fn contains(list: &[&str], w: &[char]) -> bool {
    list.iter().any(|word| word.chars().eq(w.iter().copied()))
}

pub(super) fn is_unstressed(w: &[char]) -> bool {
    contains(UNSTRESSED, w)
}

pub(super) fn is_light(w: &[char]) -> bool {
    contains(LIGHT, w)
}

pub(super) fn is_question_word(w: &[char]) -> bool {
    contains(QUESTION_WORDS, w)
}

pub(super) fn is_short_word(w: &[char]) -> bool {
    contains(SHORT_WORDS, w)
}

/// A word beside which a lone vowel letter is the letter and not the word
/// (mayúscula A, la letra o, A mayúscula).
pub(super) fn names_a_letter(w: &[char]) -> bool {
    contains(&["mayúscula", "mayúsculas", "mayús", "minúscula", "minúsculas", "letra", "letras", "tecla", "vocal"], w)
}

/// The names of the letters (DPD, the entry of each letter). Where America has
/// several, one was chosen: *uve* for v, recommended because it is not heard
/// as be ("v" 1); *doble u* for w, the name of Mexico and part of Central
/// America and the Caribbean ("w" 1); *ye* for y, the first name given
/// ("y" 1). Of each the others (ve corta, ve chica; uve doble, ve doble; i
/// griega) are equally right.
const LETTER_NAMES: &[(char, &str)] = &[
    ('a', "a"),
    ('b', "be"),
    ('c', "ce"),
    ('d', "de"),
    ('e', "e"),
    ('f', "efe"),
    ('g', "ge"),
    ('h', "hache"),
    ('i', "i"),
    ('j', "jota"),
    ('k', "ka"),
    ('l', "ele"),
    ('m', "eme"),
    ('n', "ene"),
    ('ñ', "eñe"),
    ('o', "o"),
    ('p', "pe"),
    ('q', "cu"),
    ('r', "erre"),
    ('s', "ese"),
    ('t', "te"),
    ('u', "u"),
    ('v', "uve"),
    ('w', "doble u"),
    ('x', "equis"),
    ('y', "ye"),
    ('z', "zeta"),
];

/// The name of a letter alone, whatever its accent.
pub(super) fn letter_name(c: char) -> Option<&'static str> {
    let c = match super::phonemize::plain(c).0 {
        // Folded for their sound there; the name is the letter's.
        'č' => 'c',
        'ü' => 'u',
        'ñ' if c != 'ñ' => 'n',
        'z' if c == 'ß' => 's',
        plain => plain,
    };
    LETTER_NAMES.iter().find(|&&(letter, _)| letter == c).map(|&(_, name)| name)
}

/// Accented letters by name when they are spelled. á and the like have the
/// *acento* of the DPD ("acento²"), ü the *diéresis*.
const ACCENTED_NAMES: &[(char, &str)] = &[
    ('á', "a con acento"),
    ('é', "e con acento"),
    ('í', "i con acento"),
    ('ó', "o con acento"),
    ('ú', "u con acento"),
    ('ý', "ye con acento"),
    ('ü', "u con diéresis"),
    ('ä', "a con diéresis"),
    ('ë', "e con diéresis"),
    ('ï', "i con diéresis"),
    ('ö', "o con diéresis"),
    ('ÿ', "ye con diéresis"),
    ('à', "a con acento grave"),
    ('è', "e con acento grave"),
    ('ì', "i con acento grave"),
    ('ò', "o con acento grave"),
    ('ù', "u con acento grave"),
    ('â', "a con circunflejo"),
    ('ê', "e con circunflejo"),
    ('î', "i con circunflejo"),
    ('ô', "o con circunflejo"),
    ('û', "u con circunflejo"),
    ('ã', "a con virgulilla"),
    ('õ', "o con virgulilla"),
    ('ç', "ce con cedilla"),
    ('å', "a con anillo"),
    ('ø', "o con barra"),
    ('æ', "a e"),
    ('œ', "o e"),
    ('š', "ese con anticircunflejo"),
    ('ž', "zeta con anticircunflejo"),
    ('č', "ce con anticircunflejo"),
    ('ć', "ce con acento"),
];

/// Signs by name when they are spelled. Opening and closing marks are told
/// apart; ¿ ? ¡ ! are the two halves of the signs of DPD "interrogación y
/// exclamación (signos de)". # is *numeral* in most of America (*gato* in
/// Mexico).
const SIGN_NAMES: &[(char, &str)] = &[
    (' ', "espacio"),
    ('\u{A0}', "espacio"),
    ('\t', "tabulador"),
    ('\n', "nueva línea"),
    ('\r', "retorno"),
    ('0', "cero"),
    ('1', "uno"),
    ('2', "dos"),
    ('3', "tres"),
    ('4', "cuatro"),
    ('5', "cinco"),
    ('6', "seis"),
    ('7', "siete"),
    ('8', "ocho"),
    ('9', "nueve"),
    ('.', "punto"),
    ('\u{2024}', "punto"),
    (',', "coma"),
    (';', "punto y coma"),
    (':', "dos puntos"),
    ('…', "puntos suspensivos"),
    ('¿', "abre interrogación"),
    ('?', "cierra interrogación"),
    ('¡', "abre exclamación"),
    ('!', "cierra exclamación"),
    ('(', "abre paréntesis"),
    (')', "cierra paréntesis"),
    ('[', "abre corchete"),
    (']', "cierra corchete"),
    ('{', "abre llave"),
    ('}', "cierra llave"),
    ('"', "comillas"),
    ('“', "abre comillas"),
    ('”', "cierra comillas"),
    ('«', "abre comillas latinas"),
    ('»', "cierra comillas latinas"),
    ('‘', "abre comillas simples"),
    ('’', "cierra comillas simples"),
    ('\'', "apóstrofo"),
    ('-', "guion"),
    ('\u{2011}', "guion"),
    ('–', "semirraya"),
    ('—', "raya"),
    ('_', "guion bajo"),
    ('/', "barra"),
    ('\\', "barra invertida"),
    ('|', "barra vertical"),
    ('@', "arroba"),
    ('#', "numeral"),
    ('%', "por ciento"),
    ('‰', "por mil"),
    ('&', "signo et"),
    ('*', "asterisco"),
    ('+', "más"),
    ('−', "menos"),
    ('=', "igual"),
    ('≠', "no igual"),
    ('<', "menor que"),
    ('>', "mayor que"),
    ('≤', "menor o igual que"),
    ('≥', "mayor o igual que"),
    ('±', "más menos"),
    ('×', "por"),
    ('÷', "dividido por"),
    ('~', "virgulilla"),
    ('^', "circunflejo"),
    ('`', "acento grave"),
    ('´', "acento agudo"),
    ('¨', "diéresis"),
    ('°', "grado"),
    ('º', "o volada"),
    ('ª', "a volada"),
    ('$', "signo de pesos"),
    ('€', "euro"),
    ('£', "libra"),
    ('¥', "yen"),
    ('¢', "centavo"),
    ('§', "párrafo"),
    ('·', "punto centrado"),
    ('•', "viñeta"),
];

/// The name of a letter, digit or sign that is spelled.
pub(super) fn spelled_name(character: &str) -> Option<&'static str> {
    let mut chars = character.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    let c = c.to_lowercase().next().unwrap_or(c);
    let named = |list: &[(char, &'static str)]| list.iter().find(|&&(sign, _)| sign == c).map(|&(_, name)| name);
    named(ACCENTED_NAMES).or_else(|| named(SIGN_NAMES)).or_else(|| letter_name(c))
}

/// The signs read by name inside running text; any other is silent.
pub(super) fn symbol_name(c: char) -> Option<&'static str> {
    Some(match c {
        '.' | '\u{2024}' => "punto",
        ':' => "dos puntos",
        '@' => "arroba",
        '%' => "por ciento",
        '‰' => "por mil",
        '&' => "y",
        '+' => "más",
        '=' => "igual",
        '×' => "por",
        '÷' => "dividido por",
        '±' => "más menos",
        '≤' => "menor o igual que",
        '≥' => "mayor o igual que",
        '≠' => "no igual",
        '−' => "menos",
        '°' => "grados",
        '€' => "euros",
        '$' => "pesos",
        '£' => "libras",
        '¥' => "yenes",
        '#' => "numeral",
        _ => return None,
    })
}

/// Spanish for the parts of the engine the languages share. The Spanish front
/// end does its own tokenizing, so only the names matter here.
pub(super) struct Words;

impl LanguageWords for Words {
    fn symbol_name(&self, c: char) -> Option<&'static str> {
        symbol_name(c)
    }

    fn letter_name(&self, letter: &[char]) -> &'static str {
        match letter {
            [c] => letter_name(*c).unwrap_or(""),
            _ => "",
        }
    }

    fn is_proclitic(&self, w: &[char]) -> bool {
        is_unstressed(w)
    }

    fn is_enclitic(&self, _w: &[char]) -> bool {
        false
    }

    fn is_consonant_preposition(&self, _w: &[char]) -> bool {
        false
    }

    fn shares_letter_names(&self) -> bool {
        false
    }

    fn is_short_word(&self, w: &[char]) -> bool {
        is_short_word(w)
    }
}
