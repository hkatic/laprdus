//! Polish numerals: the number words and what the number converter asks of
//! the language.
//!
//! This first step has the cardinal number words and the plain readings; the
//! agreement of a number with its noun, the ordinals, the dates and the hours
//! follow in the steps on numbers.

use crate::text::numbers::cardinal::{Numerals, ScaleAgreement};
use crate::text::numbers::scan::{Out, Text, Unit, join_parts, strip_zeros};
use crate::text::numbers::{Grammar, NumberReader};

/// The Polish number words (Słownik gramatyczny języka polskiego; Wielki
/// słownik języka polskiego PAN, the entries of the numerals): zero, jeden,
/// dwa, trzy, cztery, pięć, sześć, siedem, osiem, dziewięć; jedenaście to
/// dziewiętnaście; dziesięć to dziewięćdziesiąt; sto, dwieście, trzysta,
/// czterysta, pięćset to dziewięćset. The scale words are nouns: tysiąc, dwa
/// tysiące, pięć tysięcy; milion, dwa miliony, pięć milionów; miliard, dwa
/// miliardy, pięć miliardów; a number that ends in jeden and is not one
/// takes the genitive plural (dwadzieścia jeden tysięcy, dwadzieścia jeden
/// milionów). One thousand is "tysiąc", one million "milion", without
/// "jeden".
static NUMERALS: Numerals = Numerals {
    digits: ["zero", "jeden", "dwa", "trzy", "cztery", "pięć", "sześć", "siedem", "osiem", "dziewięć"],
    two_alone: "dwa",
    teens: [
        "",
        "jedenaście",
        "dwanaście",
        "trzynaście",
        "czternaście",
        "piętnaście",
        "szesnaście",
        "siedemnaście",
        "osiemnaście",
        "dziewiętnaście",
    ],
    tens: [
        "",
        "dziesięć",
        "dwadzieścia",
        "trzydzieści",
        "czterdzieści",
        "pięćdziesiąt",
        "sześćdziesiąt",
        "siedemdziesiąt",
        "osiemdziesiąt",
        "dziewięćdziesiąt",
    ],
    hundreds: [
        "",
        "sto",
        "dwieście",
        "trzysta",
        "czterysta",
        "pięćset",
        "sześćset",
        "siedemset",
        "osiemset",
        "dziewięćset",
    ],
    // The singular for 1000 itself, the nominative plural for 2 to 4, the
    // genitive plural for the rest
    thousand: ["tysiąc", "tysiące", "tysiące", "tysięcy"],
    million: ["lion", "liony", "liony", "lionów"],
    milliard: ["liard", "liardy", "liardy", "liardów"],
    scales: SCALES,
    // tysiąc, milion and miliard are masculine: nothing agrees with them
    feminine_thousand: false,
    ones_first: false,
    plural_after_compound_one: true,
    scale_agreement: ScaleAgreement::OneAndTwo { one: "jeden", two: "dwa" },
};

/// The scale words of the long scale, a thousand times apart (WSJP: bilion
/// "tysiąc miliardów", biliard "tysiąc bilionów"), as far as SGJP has them
/// without a gap: milion, miliard, bilion, biliard, trylion, tryliard,
/// kwadrylion. SGJP has kwintylion, sekstylion, septylion and oktylion but
/// no kwadryliard, the word of 10^27, so the list ends at 10^24.
const SCALES: &[(&str, bool)] =
    &[("mi", false), ("mi", true), ("bi", false), ("bi", true), ("try", false), ("try", true), ("kwadry", false)];

/// The nouns of %, €, $ and °: procent and euro do not change after a number
/// (Wielki słownik poprawnej polszczyzny PWN: dwa procent, pięć procent; euro
/// is not declined); jeden dolar, dwa dolary, pięć dolarów; jeden stopień,
/// dwa stopnie, pięć stopni. The last form is the genitive singular, after a
/// fraction.
static UNITS: [Unit; 4] = [
    Unit::counted("%", "procent", "procent", "procent", "procent"),
    Unit::counted("€", "euro", "euro", "euro", "euro"),
    Unit::counted("$", "dolar", "dolary", "dolarów", "dolara"),
    Unit::counted("°", "stopień", "stopnie", "stopni", "stopnia"),
];

/// A number with the noun it counts: 1 takes the singular, a number that
/// ends in 2, 3 or 4 but not in 12, 13 or 14 the nominative plural, every
/// other the genitive plural (jeden dolar, dwa dolary, pięć dolarów,
/// dwanaście dolarów, dwadzieścia jeden dolarów, dwadzieścia dwa dolary).
pub(crate) fn count(r: &NumberReader, digits: &str, unit: &Unit) -> String {
    let clean = strip_zeros(digits).as_bytes();
    let teen = clean.iter().rev().nth(1) == Some(&b'1');
    let form = match clean {
        [b'1'] => unit.singular,
        [.., b'2'..=b'4'] if !teen => unit.plural,
        _ => unit.genitive_plural,
    };
    format!("{} {form}", r.number_to_words(digits))
}

/// How Polish reads numbers, as the number converter asks.
pub(crate) struct Numbers;

impl Grammar for Numbers {
    fn numerals(&self) -> &'static Numerals {
        &NUMERALS
    }

    fn units(&self) -> &'static [Unit; 4] {
        &UNITS
    }

    fn home_country(&self) -> &'static str {
        "48"
    }

    fn decimal_comma(&self) -> &'static str {
        " przecinek "
    }

    fn number_at(&self, _r: &NumberReader, _t: Text, _i: usize, _out: &mut Out) -> Option<usize> {
        None
    }

    fn agree(&self, _t: Text, _start: usize, _end: usize, _words: &mut String) {}

    fn ordinal_before(&self, _r: &NumberReader, _t: Text, _start: usize, _end: usize, _after: usize) -> String {
        String::new()
    }

    fn date_to_words(&self, r: &NumberReader, groups: &[&str; 3]) -> String {
        join_parts(groups.iter().map(|group| r.number_to_words(group)))
    }

    fn currency_amount(&self, r: &NumberReader, _t: Text, _start: usize, whole: &str, unit: &Unit) -> String {
        count(r, whole, unit)
    }

    fn decimal(&self, r: &NumberReader, whole: &str, fraction: &str) -> String {
        r.number_to_words(whole) + r.separator_words(b',') + &r.decimal_fraction(fraction)
    }
}
