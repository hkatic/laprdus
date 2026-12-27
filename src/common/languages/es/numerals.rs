//! Spanish number words.
//!
//! Source: RAE/ASALE, DPD "cardinales" 1-4 (the table, gender, apocope),
//! "ciento" 1, "uno" 2.2-2.3.

use crate::text::numbers::cardinal::{Numerals, ScaleAgreement};
use crate::text::numbers::scan::{Out, Text, Unit};
use crate::text::numbers::{Grammar, NumberReader};

/// What a number counts, as far as its words show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// The number itself: uno, veintiuno, doscientos.
    Name,
    /// Before a masculine noun: un, veintiún, doscientos.
    Masculine,
    /// Before a feminine noun: una, veintiuna, doscientas.
    Feminine,
    /// Before a feminine noun that begins with a stressed a: un águila,
    /// veintiún hachas, doscientas armas (DPD "cardinales" 4).
    FeminineWithUn,
}

impl Form {
    fn is_feminine(self) -> bool {
        matches!(self, Self::Feminine | Self::FeminineWithUn)
    }
}

const UNITS: &[&str] = &[
    "cero",
    "uno",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];
const TENS: [&str; 10] = ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
/// Without the ending -os or -as.
const HUNDREDS: [&str; 10] =
    ["", "", "doscient", "trescient", "cuatrocient", "quinient", "seiscient", "setecient", "ochocient", "novecient"];
/// The nouns of the long scale, one for every six digits: 10^6, 10^12 ...
const SCALES: &[&str] = &[
    "millón",
    "billón",
    "trillón",
    "cuatrillón",
    "quintillón",
    "sextillón",
    "septillón",
    "octillón",
    "nonillón",
    "decillón",
    "undecillón",
    "duodecillón",
];

/// A cardinal inside a compound (tres mil, veintidós mil).
pub(super) fn is_number_word(word: &[char]) -> bool {
    let word: String = word.iter().collect();
    UNITS[1..].contains(&word.as_str())
        || matches!(word.as_str(), "un" | "veintiún" | "veintiuna" | "cien" | "ciento")
        || TENS.contains(&word.as_str())
        || HUNDREDS[2..].iter().any(|hundred| word.strip_prefix(hundred).is_some_and(|end| end == "os" || end == "as"))
}

/// 1 to 999.
fn below_thousand(n: usize, form: Form, out: &mut Vec<String>) {
    let (hundreds, rest) = (n / 100, n % 100);
    match (hundreds, rest) {
        (0, _) => {}
        (1, 0) => out.push("cien".into()),
        (1, _) => out.push("ciento".into()),
        _ => out.push(format!("{}{}", HUNDREDS[hundreds], if form.is_feminine() { "as" } else { "os" })),
    }
    if rest == 0 {
        return;
    }
    let one = match form {
        Form::Name => "uno",
        Form::Masculine | Form::FeminineWithUn => "un",
        Form::Feminine => "una",
    };
    match rest {
        1 => out.push(one.into()),
        21 => out.push(if one == "un" { "veintiún".into() } else { format!("veinti{one}") }),
        2..30 => out.push(UNITS[rest].into()),
        _ => {
            out.push(TENS[rest / 10].into());
            if rest % 10 > 0 {
                out.push("y".into());
                out.push(if rest % 10 == 1 { one } else { UNITS[rest % 10] }.into());
            }
        }
    }
}

/// A number in words; `digits` are digits alone. A number longer than the
/// scale (10^78 and more) is read digit by digit.
pub(super) fn cardinal(digits: &str, form: Form) -> String {
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return UNITS[0].into();
    }
    if digits.len() > 6 * (SCALES.len() + 1) {
        return by_digit(digits);
    }
    let bytes = digits.as_bytes();
    let mut out = Vec::new();
    for (k, group) in bytes.rchunks(6).enumerate().collect::<Vec<_>>().into_iter().rev() {
        let value = group.iter().fold(0usize, |value, digit| value * 10 + usize::from(digit - b'0'));
        if value == 0 {
            continue;
        }
        // Before millón and its like, which are masculine nouns, uno is un.
        let form = if k > 0 { Form::Masculine } else { form };
        let (thousands, rest) = (value / 1000, value % 1000);
        if thousands > 1 {
            // veintiún mil with a noun of either gender; the hundreds agree:
            // doscientas mil personas (DPD "cardinales" 3).
            let mut words = Vec::new();
            below_thousand(thousands, Form::Masculine, &mut words);
            if form.is_feminine() && thousands >= 200 {
                words[0] = format!("{}as", HUNDREDS[thousands / 100]);
            }
            out.append(&mut words);
        }
        if thousands > 0 {
            out.push("mil".into());
        }
        below_thousand(rest, form, &mut out);
        if k > 0 {
            let scale = SCALES[k - 1];
            out.push(if value == 1 { scale.into() } else { format!("{}ones", scale.trim_end_matches("ón")) });
        }
    }
    out.join(" ")
}

/// The ordinal numerals 1 to 999 (DPD "ordinales" 1-4): primero, vigésimo
/// primero, decimotercero. `short` is the apocope before a masculine noun
/// (primer, tercer); empty for a number without one here, which is read as a
/// cardinal (DPD "ordinales" 6).
pub(super) fn ordinal(digits: &str, feminine: bool, short: bool) -> String {
    const ONES: [&str; 10] = ["", "primer", "segund", "tercer", "cuart", "quint", "sext", "séptim", "octav", "noven"];
    const TENS: [&str; 10] = [
        "",
        "décim",
        "vigésim",
        "trigésim",
        "cuadragésim",
        "quincuagésim",
        "sexagésim",
        "septuagésim",
        "octogésim",
        "nonagésim",
    ];
    const HUNDREDS: [&str; 10] = [
        "",
        "centésim",
        "ducentésim",
        "tricentésim",
        "cuadringentésim",
        "quingentésim",
        "sexcentésim",
        "septingentésim",
        "octingentésim",
        "noningentésim",
    ];
    let Some(n) = digits.parse::<usize>().ok().filter(|n| (1..1000).contains(n)) else { return String::new() };
    let end = if feminine { "a" } else { "o" };
    let one = |n: usize| {
        let cut = short && !feminine && matches!(n, 1 | 3);
        format!("{}{}", ONES[n], if cut { "" } else { end })
    };
    let mut words = Vec::new();
    if n >= 100 {
        words.push(format!("{}{end}", HUNDREDS[n / 100]));
    }
    match n % 100 {
        0 => {}
        rest @ 1..=9 => words.push(one(rest)),
        11 => words.push(format!("undécim{end}")),
        12 => words.push(format!("duodécim{end}")),
        // One word to 29, with its one accent: decimotercero, decimoséptimo,
        // vigesimoctavo.
        18 => words.push(format!("decimoctav{end}")),
        28 => words.push(format!("vigesimoctav{end}")),
        rest @ 13..=19 => words.push(format!("decimo{}", one(rest - 10))),
        rest @ 21..=29 => words.push(format!("vigesimo{}", one(rest - 20))),
        rest => {
            words.push(format!("{}{end}", TENS[rest / 10]));
            if rest % 10 > 0 {
                words.push(one(rest % 10));
            }
        }
    }
    words.join(" ")
}

/// The digits one after another.
pub(super) fn by_digit(digits: &str) -> String {
    let names: Vec<&str> =
        digits.bytes().filter(u8::is_ascii_digit).map(|digit| UNITS[usize::from(digit - b'0')]).collect();
    names.join(" ")
}

/// Spanish, for the shared number converter. It reads the whole text itself
/// ([`Grammar::read_text`]); the rest says what is true of Spanish, for code
/// that asks for a part.
pub(super) struct Numbers;

impl Grammar for Numbers {
    fn numerals(&self) -> &'static Numerals {
        &NUMERALS
    }

    fn units(&self) -> &'static [Unit; 4] {
        &UNITS_OF_SIGNS
    }

    fn home_country(&self) -> &'static str {
        ""
    }

    fn decimal_comma(&self) -> &'static str {
        " coma "
    }

    fn number_at(&self, _r: &NumberReader, _t: Text, _i: usize, _out: &mut Out) -> Option<usize> {
        None
    }

    fn agree(&self, _t: Text, _start: usize, _end: usize, _words: &mut String) {}

    fn ordinal_before(&self, _r: &NumberReader, _t: Text, _start: usize, _end: usize, _after: usize) -> String {
        String::new()
    }

    fn date_to_words(&self, _r: &NumberReader, groups: &[&str; 3]) -> String {
        groups.iter().map(|group| cardinal(group, Form::Name)).collect::<Vec<_>>().join(" ")
    }

    fn currency_amount(&self, _r: &NumberReader, _t: Text, _start: usize, whole: &str, _unit: &Unit) -> String {
        cardinal(whole, Form::Masculine)
    }

    fn decimal(&self, _r: &NumberReader, whole: &str, fraction: &str) -> String {
        format!("{} coma {}", cardinal(whole, Form::Name), cardinal(fraction, Form::Name))
    }

    fn read_text(&self, text: &str, by_digit: bool) -> Option<String> {
        Some(super::reading::read(text, by_digit))
    }

    fn cardinal(&self, number: &str) -> Option<String> {
        Some(cardinal(number, Form::Name))
    }
}

/// A noun that only has a number: the cases of the other languages are one
/// form in Spanish.
const fn unit(symbol: &'static str, singular: &'static str, plural: &'static str) -> Unit {
    Unit {
        symbol,
        feminine: false,
        singular,
        dual: plural,
        plural,
        accusative_plural: plural,
        genitive_plural: plural,
        genitive_singular: singular,
        accusative_singular: singular,
        dative_singular: singular,
        instrumental_singular: singular,
        dual_dative: plural,
        plural_dative: plural,
        plural_locative: plural,
        plural_instrumental: plural,
    }
}

static UNITS_OF_SIGNS: [Unit; 4] = [
    unit("%", "por ciento", "por ciento"),
    unit("€", "euro", "euros"),
    unit("$", "peso", "pesos"),
    unit("°", "grado", "grados"),
];

/// The shared description cannot hold the Spanish numbers (treinta y uno, the
/// long scale, the gender of the hundreds): it has the digits alone, and
/// [`Grammar::cardinal`] answers for the rest.
static NUMERALS: Numerals = Numerals {
    digits: ["cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve"],
    two_alone: "dos",
    teens: ["", "once", "doce", "trece", "catorce", "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve"],
    tens: ["", "diez", "veinte", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"],
    hundreds: [
        "",
        "ciento",
        "doscientos",
        "trescientos",
        "cuatrocientos",
        "quinientos",
        "seiscientos",
        "setecientos",
        "ochocientos",
        "novecientos",
    ],
    thousand: ["mil"; 4],
    million: ["llón", "llones", "llones", "llones"],
    milliard: ["llardo", "llardos", "llardos", "llardos"],
    scales: &[],
    feminine_thousand: false,
    plural_after_compound_one: false,
    ones_first: false,
    scale_agreement: ScaleAgreement::OneAndTwo { one: "un", two: "dos" },
};
