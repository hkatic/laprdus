//! Polish numerals: the number words and what the number converter asks of
//! the language.
//!
//! This first step has the cardinal number words and the plain readings; the
//! agreement of a number with its noun, the ordinals, the dates and the hours
//! follow in the steps on numbers.

use super::nouns::{self, Case, Class};
use crate::text::numbers::cardinal::{Numerals, ScaleAgreement};
use crate::text::numbers::scan::{Out, Text, Unit, join_parts, strip_zeros};
use crate::text::numbers::{Grammar, NumberReader};
use crate::text::table;

/// The forms of the numerals by case and gender, of the adjective jeden and
/// of the nouns tysiąc, milion ... (generated from SGJP by
/// `tools/formant/polish_words.py numbers`).
static FORMS: &str = include_str!("tables/numerals.txt");

/// The forms and classes of the nouns of units and currencies (the same).
static UNIT_FORMS: &str = include_str!("tables/units.txt");

/// The signs and abbreviations of units and currencies after a number, with
/// their nouns: the Polish currencies and the units of measure and weight as
/// the Rada Języka Polskiego writes them (Zasady pisowni i interpunkcji
/// polskiej, 6.1 b-d: gr, zł; a, ha; cm, m; dag, g, kg, l, t; EUR, €, GBP,
/// £, PLN, USD, $; § 5 of the period: km), and the other units of the same
/// system written the same way. The longer first, where one begins another.
const UNIT_SIGNS: &[(&str, &str)] = &[
    ("PLN", "złoty"),
    ("zł", "złoty"),
    ("gr", "grosz"),
    ("EUR", "euro"),
    ("€", "euro"),
    ("USD", "dolar"),
    ("$", "dolar"),
    ("GBP", "funt"),
    ("£", "funt"),
    ("%", "procent"),
    ("‰", "promil"),
    ("°C", "stopień"),
    ("°", "stopień"),
    ("ha", "hektar"),
    ("km", "kilometr"),
    ("cm", "centymetr"),
    ("mm", "milimetr"),
    ("mg", "miligram"),
    ("ml", "mililitr"),
    ("min", "minuta"),
    ("m", "metr"),
    ("kg", "kilogram"),
    ("dag", "dekagram"),
    ("g", "gram"),
    ("t", "tona"),
    ("l", "litr"),
    ("h", "godzina"),
    ("s", "sekunda"),
    ("kB", "kilobajt"),
    ("MB", "megabajt"),
    ("GB", "gigabajt"),
];

/// The scale words written short after a number: tys., mln, mld (Rada Języka
/// Polskiego, 6.1 and 6.2).
const SCALE_SIGNS: &[(&str, &str)] = &[("tys.", "tysiąc"), ("mln", "milion"), ("mld", "miliard")];

/// The smaller unit of a currency, which reads the decimal part of an amount
/// (dwanaście złotych pięćdziesiąt groszy).
const SUBUNITS: &[(&str, &str)] = &[("złoty", "grosz"), ("euro", "cent"), ("dolar", "cent"), ("funt", "pens")];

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

/// Whether a numeral agrees with its noun (dwa domy, dwaj studenci, pięciu
/// domom) or governs its genitive (pięć domów, dwóch studentów).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Agreeing,
    Governing,
}

/// The class of a numeral's form: the numerals do not tell the animate,
/// inanimate and neuter nouns apart.
fn numeral_class(class: Class) -> &'static str {
    match class {
        Class::Personal => "v",
        Class::Feminine => "f",
        Class::Collective => "c",
        Class::Animate | Class::Inanimate | Class::Neuter => "m",
    }
}

/// The form of a numeral word (its nominative, the lemma of the table) in a
/// case and class; the agreeing or governing form as asked, else the other,
/// else the non-collective one; `None` for a word the table lacks.
fn numeral_form(lemma: &str, case: Case, class: Class, kind: Kind) -> Option<&'static str> {
    let own = [numeral_class(class)];
    let classes: &[&str] = if class == Class::Collective { &["c", "m"] } else { &own };
    let kinds = match kind {
        Kind::Agreeing => ["a", "r"],
        Kind::Governing => ["r", "a"],
    };
    classes.iter().find_map(|klass| {
        kinds.iter().find_map(|kind| table::lookup(FORMS, &format!("{lemma}:{}:{klass}:{kind}", case.key())))
    })
}

/// The adjective jeden in a case and class (jeden dom, jednego psa, jedną
/// osobę, jedno okno; a noun of the collective class as a neuter: jedno
/// dziecko).
fn jeden(case: Case, class: Class) -> Option<&'static str> {
    let klass = match class {
        Class::Personal => "v",
        Class::Animate => "a",
        Class::Inanimate => "m",
        Class::Neuter | Class::Collective => "n",
        Class::Feminine => "f",
    };
    table::lookup(FORMS, &format!("jeden:{}:{klass}:a", case.key()))
}

/// The scale noun of a group: tysiąc for the thousands, then the words of
/// `SCALES`.
fn scale_noun(groups_from_end: usize) -> Option<String> {
    match groups_from_end {
        1 => Some("tysiąc".to_owned()),
        n => {
            SCALES.get(n - 2).map(|&(prefix, milliard)| format!("{prefix}{}", if milliard { "liard" } else { "lion" }))
        }
    }
}

/// The numeral words of a group of up to three digits, as lemmas (their
/// nominatives): sto, dwadzieścia, dwa.
fn group_lemmas(group: &[u8]) -> Vec<&'static str> {
    let digit = |b: u8| usize::from(b - b'0');
    let (hundreds, tens, ones) = match *group {
        [o] => (0, 0, digit(o)),
        [t, o] => (0, digit(t), digit(o)),
        [h, t, o] => (digit(h), digit(t), digit(o)),
        _ => return Vec::new(),
    };
    let mut out = Vec::with_capacity(3);
    if hundreds > 0 {
        out.push(NUMERALS.hundreds[hundreds]);
    }
    if tens == 1 && ones > 0 {
        out.push(NUMERALS.teens[ones]);
    } else {
        if tens > 0 {
            out.push(NUMERALS.tens[tens]);
        }
        if ones > 0 {
            out.push(NUMERALS.digits[ones]);
        }
    }
    out
}

/// A number in words in a case and class: every numeral word declines, but
/// jeden inside a compound does not (dwudziestu jeden: Wielki słownik
/// poprawnej polszczyzny PWN, as SGJP gives jeden:N), and 1 alone is the
/// adjective jeden. Above the thousands in the nominative and accusative the
/// scale nouns govern their genitive as in `NUMERALS` (dwa tysiące); in the
/// other cases the numeral of each group and its scale noun are in that case
/// (dwóch tysięcy, dwoma tysiącami). `None` for 0 and for a number too long
/// for the scale words.
pub(crate) fn declined(r: &NumberReader, digits: &str, case: Case, class: Class, kind: Kind) -> Option<String> {
    let clean = strip_zeros(digits);
    if clean == "0" || !clean.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if clean == "1" {
        return jeden(case, class).map(str::to_owned);
    }
    let group_count = clean.len().div_ceil(3);
    if group_count > SCALES.len() + 2 {
        return None;
    }
    let oblique = !matches!(case, Case::Nominative | Case::Accusative);
    let first = clean.len() - (group_count - 1) * 3;
    let mut words: Vec<String> = Vec::new();
    let mut start = 0;
    for index in 0..group_count {
        let len = if index == 0 { first } else { 3 };
        let group = strip_zeros(&clean[start..start + len]);
        start += len;
        if group == "0" {
            continue;
        }
        let from_end = group_count - 1 - index;
        let lemmas = group_lemmas(group.as_bytes());
        let compound = lemmas.len() > 1;
        if from_end == 0 {
            for lemma in lemmas {
                if lemma == "jeden" && compound {
                    words.push("jeden".to_owned());
                } else {
                    words.push(numeral_form(lemma, case, class, kind)?.to_owned());
                }
            }
        } else if !oblique {
            // The scale words in the nominative, as the shared reader says them
            let place = "0".repeat(3 * from_end);
            words.push(r.number_to_words(&format!("{group}{place}")));
        } else {
            let noun = scale_noun(from_end)?;
            if group != "1" {
                for lemma in lemmas {
                    if lemma == "jeden" && compound {
                        words.push("jeden".to_owned());
                    } else {
                        words.push(numeral_form(lemma, case, Class::Inanimate, Kind::Agreeing)?.to_owned());
                    }
                }
            }
            let number = if group == "1" { "sg" } else { "pl" };
            words.push(table::lookup(FORMS, &format!("{noun}:{number}:{}", case.key()))?.to_owned());
        }
    }
    Some(words.join(" "))
}

/// What a number counts: 1, a number that ends in 2, 3 or 4 but not in 12,
/// 13 or 14 (whose noun is in the nominative plural), and the others (whose
/// noun is in the genitive plural in the nominative and accusative).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Count {
    One,
    TwoToFour,
    Many,
}

fn count_of(digits: &str) -> Count {
    let clean = strip_zeros(digits).as_bytes();
    let teen = clean.iter().rev().nth(1) == Some(&b'1');
    match clean {
        [b'1'] => Count::One,
        [.., b'2'..=b'4'] if !teen => Count::TwoToFour,
        _ => Count::Many,
    }
}

/// The endings of the adjectives and participles that may stand between a
/// number and its noun (pięć dużych domów, z dwiema starszymi osobami).
const ADJECTIVE_ENDINGS: &[&str] =
    &["ych", "ich", "ymi", "imi", "ym", "im", "ej", "ego", "emu", "ą", "e", "a", "i", "y"];

/// The case, class and kind of the numeral before the noun that follows it,
/// by the noun's form and the preposition before the number (do pięciu lat,
/// z dwiema osobami, w trzech domach, dwaj studenci, dwóch studentów,
/// dwoje dzieci, jedną osobę); `None` where the noun says nothing.
fn agreement(t: Text, start: usize, end: usize, digits: &str) -> Option<(Case, Class, Kind)> {
    let next = t.next_word(end);
    if next.begin != end + 1 && next.begin != end {
        return None;
    }
    let mut word = next.word.to_lowercase();
    let mut analyses = nouns::analyses(&word);
    if analyses.is_empty() && ADJECTIVE_ENDINGS.iter().any(|ending| word.ends_with(ending)) {
        word = t.next_word(next.end).word.to_lowercase();
        analyses = nouns::analyses(&word);
    }
    let preposition = nouns::preposition_cases(&t.prev_word(start).word.to_lowercase());
    let allowed = |case: Case| preposition.is_none_or(|cases| cases.has(case));
    let count = count_of(digits);
    // A compound number is said with dwóch, not dwaj (dwudziestu dwóch
    // studentów)
    let alone = strip_zeros(digits).len() == 1;
    for analysis in analyses {
        if analysis.plural == (count == Count::One) {
            continue;
        }
        let has = |case: Case| analysis.cases.has(case) && allowed(case);
        let class = analysis.class;
        // The oblique cases: the numeral in the noun's case. The collective
        // dwojgiem governs a genitive (z dwojgiem dzieci), so before a noun
        // in the instrumental the plain numeral stands (z dwoma dziećmi)
        for case in [Case::Dative, Case::Instrumental, Case::Locative] {
            if has(case) {
                let class =
                    if class == Class::Collective && case == Case::Instrumental { Class::Neuter } else { class };
                return Some((case, class, Kind::Agreeing));
            }
        }
        if count == Count::One {
            for case in [Case::Nominative, Case::Accusative, Case::Genitive] {
                if has(case) {
                    return Some((case, class, Kind::Agreeing));
                }
            }
            continue;
        }
        // A genitive after a preposition that takes it: the numeral too (do
        // pięciu lat, do dwóch domów)
        if analysis.cases.has(Case::Genitive) && preposition.is_some_and(|cases| cases.has(Case::Genitive)) {
            return Some((Case::Genitive, class, Kind::Agreeing));
        }
        let nominative = if preposition.is_some_and(|cases| cases.has(Case::Accusative)) {
            Case::Accusative
        } else if preposition.is_none() {
            Case::Nominative
        } else {
            continue;
        };
        let personal_or_collective = matches!(class, Class::Personal | Class::Collective);
        match count {
            // dwa domy, dwie osoby, dwaj studenci
            Count::TwoToFour
                if analysis.cases.has(Case::Nominative)
                    && class != Class::Collective
                    && !(class == Class::Personal && !alone) =>
            {
                return Some((nominative, class, Kind::Agreeing));
            }
            // pięć domów, dwóch studentów, dwoje dzieci, dwadzieścia jeden lat
            _ if analysis.cases.has(Case::Genitive) && (count == Count::Many || personal_or_collective) => {
                return Some((nominative, class, Kind::Governing));
            }
            _ => {}
        }
    }
    None
}

/// The class of a unit's noun (złoty is animate: jednego złotego).
fn unit_class(lemma: &str) -> Class {
    match table::lookup(UNIT_FORMS, lemma) {
        Some("a") => Class::Animate,
        Some("f") => Class::Feminine,
        Some("n") => Class::Neuter,
        Some("v") => Class::Personal,
        _ => Class::Inanimate,
    }
}

/// A form of a unit's or scale word's noun.
fn noun_form(lemma: &str, plural: bool, case: Case) -> String {
    let number = if plural { "pl" } else { "sg" };
    let key = format!("{lemma}:{number}:{}", case.key());
    table::lookup(UNIT_FORMS, &key).or_else(|| table::lookup(FORMS, &key)).unwrap_or(lemma).to_owned()
}

/// A number and the noun it counts, in a case: 1 with the singular, 2 to 4
/// with the nominative plural, the rest with the genitive plural in the
/// nominative and accusative; in the other cases the numeral and the plural
/// in that case (jeden złoty, dwa złote, pięć złotych, do pięciu złotych, z
/// dwoma złotymi). procent stays procent after a number in the nominative and
/// accusative (dwa procent, pięć procent: Wielki słownik poprawnej
/// polszczyzny PWN).
fn counted(r: &NumberReader, digits: &str, lemma: &str, case: Case) -> String {
    let class = unit_class(lemma);
    let count = count_of(digits);
    let oblique = !matches!(case, Case::Nominative | Case::Accusative);
    let (kind, plural, noun_case) = match count {
        Count::One => (Kind::Agreeing, false, case),
        Count::TwoToFour => (Kind::Agreeing, true, if oblique { case } else { Case::Nominative }),
        Count::Many if oblique => (Kind::Agreeing, true, case),
        Count::Many => (Kind::Governing, true, Case::Genitive),
    };
    let number = declined(r, digits, case, class, kind).unwrap_or_else(|| r.number_to_words(digits));
    let noun = if lemma == "procent" && !oblique && count != Count::One {
        "procent".to_owned()
    } else {
        noun_form(lemma, plural, noun_case)
    };
    format!("{number} {noun}")
}

/// The case of a number by the preposition before it: the genitive after one
/// that takes it and not the accusative (do, od, bez, z), the accusative after
/// one that takes it (na, w, o, za, przez), the dative, instrumental or
/// locative after one that takes only that (dzięki, przy), the nominative
/// otherwise.
fn case_before(t: Text, start: usize) -> Case {
    let Some(cases) = nouns::preposition_cases(&t.prev_word(start).word.to_lowercase()) else {
        return Case::Nominative;
    };
    if cases.has(Case::Genitive) && !cases.has(Case::Accusative) {
        Case::Genitive
    } else if cases.has(Case::Accusative) {
        Case::Accusative
    } else {
        [Case::Dative, Case::Instrumental, Case::Locative]
            .into_iter()
            .find(|&case| cases.has(case))
            .unwrap_or(Case::Nominative)
    }
}

/// The sign of `signs` written at `pos`, not followed by a letter or digit,
/// and its end.
fn sign_at<'a>(t: Text, pos: usize, signs: &'a [(&'a str, &'a str)]) -> Option<(&'a str, usize)> {
    signs.iter().find_map(|&(sign, lemma)| {
        let end = pos + sign.len();
        let next = t.at(end);
        (t.has(pos, sign) && !(next.is_ascii_alphanumeric() || next >= 0x80 && t.lowercase_at(end)))
            .then_some((lemma, end))
    })
}

/// A space between the groups of three digits of a number: a space, a
/// no-break space or a thin one.
fn group_space(t: Text, pos: usize) -> usize {
    if t.at(pos) == b' ' {
        1
    } else if t.has(pos, "\u{a0}") {
        2
    } else if t.has(pos, "\u{2009}") || t.has(pos, "\u{202f}") {
        3
    } else {
        0
    }
}

/// A number written with spaces between its groups of three digits (1 299,
/// 10 000, 1 500 000: Rada Języka Polskiego, the digits of a number grouped
/// by threes), with its digits and end; `None` for a number without such
/// groups. Nine digits in three groups and nothing counted after them are a
/// telephone number, not a number.
fn grouped(t: Text, i: usize) -> Option<(String, usize)> {
    // Not from the middle of numbers written apart (123 456 789)
    let before = t.blanks_begin(i);
    if before < i && before > 0 && t.is_digit(before - 1) {
        return None;
    }
    let first = t.digits_end(i);
    if first - i > 3 {
        return None;
    }
    let mut digits = t.str(i, first).to_owned();
    let mut end = first;
    let mut groups = 1;
    loop {
        let space = group_space(t, end);
        if space == 0 || !t.is_digit(end + space) || t.digits_end(end + space) != end + space + 3 {
            break;
        }
        digits.push_str(t.str(end + space, end + space + 3));
        end += space + 3;
        groups += 1;
    }
    // Not a group glued to a decimal point or another separator
    (groups > 1 && !matches!(t.at(end), b'.' | b':' | b'/' | b'-')
        || groups > 1 && t.at(end) == b'.' && !t.is_digit(end + 1))
    .then_some((digits, end))
    .filter(|(digits, _)| !(groups == 3 && digits.len() == 9 && first - i == 3))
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

    /// A number with spaces between its groups of three digits, and a number
    /// with a unit, a currency or a short scale word after it, in the case
    /// the preposition before it asks for: 1 299 zł tysiąc dwieście
    /// dziewięćdziesiąt dziewięć złotych, 12,50 zł dwanaście złotych
    /// pięćdziesiąt groszy, 5 % pięć procent, do 5 kg do pięciu kilogramów,
    /// 25 °C dwadzieścia pięć stopni Celsjusza, 3 mln zł trzy miliony złotych.
    fn number_at(&self, r: &NumberReader, t: Text, i: usize, out: &mut Out) -> Option<usize> {
        if i > 0 && (t.is_digit(i - 1) || matches!(t.at(i - 1), b'.' | b',' | b':' | b'/' | b'-')) {
            return None;
        }
        let (digits, end) = match grouped(t, i) {
            Some(found) => found,
            None => (t.str(i, t.digits_end(i)).to_owned(), t.digits_end(i)),
        };
        let groups = end - i > digits.len();
        let (fraction, end) = if t.at(end) == b',' && t.is_digit(end + 1) && !t.is_digit(end + 1 + 3) {
            let stop = t.digits_end(end + 1);
            (Some(t.str(end + 1, stop)), stop)
        } else {
            (None, end)
        };
        let after = t.skip_spaces(end);
        let scale = sign_at(t, after, SCALE_SIGNS);
        let unit_pos = scale.map_or(after, |(_, stop)| t.skip_spaces(stop));
        let unit = sign_at(t, unit_pos, UNIT_SIGNS);
        let case = case_before(t, i);
        let words = match (scale, unit) {
            (None, None) if groups => {
                let mut words = r.number_to_words(&digits);
                if let Some(fraction) = fraction {
                    words = r.number_to_words(&digits) + r.separator_words(b',') + &r.decimal_fraction(fraction);
                } else if let Some((case, class, kind)) = agreement(t, i, end, &digits)
                    && let Some(declined) = declined(r, &digits, case, class, kind)
                {
                    words = declined;
                }
                out.push_str(&words);
                return Some(end);
            }
            (None, None) => return None,
            (Some((noun, _)), unit) => {
                // 5 tys. pięć tysięcy, 3 mln zł trzy miliony złotych
                let number = match fraction {
                    Some(fraction) => format!(
                        "{}{}{} {}",
                        r.number_to_words(&digits),
                        r.separator_words(b','),
                        r.decimal_fraction(fraction),
                        noun_form(noun, false, Case::Genitive)
                    ),
                    None => counted(r, &digits, noun, case),
                };
                match unit {
                    Some((unit, _)) => format!("{number} {}", noun_form(unit, true, Case::Genitive)),
                    None => number,
                }
            }
            (None, Some((unit, _))) => match fraction {
                Some(fraction) => match SUBUNITS.iter().find(|&&(whole, _)| whole == unit) {
                    // 12,50 zł dwanaście złotych pięćdziesiąt groszy
                    Some(&(_, small)) if fraction.len() <= 2 => {
                        let cents = if fraction.len() == 1 { format!("{fraction}0") } else { fraction.to_owned() };
                        let mut parts = Vec::new();
                        if strip_zeros(&digits) != "0" {
                            parts.push(counted(r, &digits, unit, case));
                        }
                        if strip_zeros(&cents) != "0" || parts.is_empty() {
                            parts.push(counted(r, &cents, small, case));
                        }
                        parts.join(" ")
                    }
                    // 1,5 kg jeden przecinek pięć kilograma
                    _ => format!(
                        "{}{}{} {}",
                        r.number_to_words(&digits),
                        r.separator_words(b','),
                        r.decimal_fraction(fraction),
                        if unit == "procent" { "procent".to_owned() } else { noun_form(unit, false, Case::Genitive) }
                    ),
                },
                None => counted(r, &digits, unit, case),
            },
        };
        let stop = unit.map_or_else(|| scale.map_or(end, |(_, stop)| stop), |(_, stop)| stop);
        out.push_str(&words);
        if unit.is_some_and(|(lemma, _)| lemma == "stopień") && t.has(unit_pos, "°C") {
            out.push_str(" Celsjusza");
        }
        Some(stop)
    }

    /// The number in the case and gender its noun and the preposition before
    /// it ask for (SGJP's paradigms of the numerals; the agreement of
    /// `agreement()`).
    fn agree(&self, t: Text, start: usize, end: usize, words: &mut String) {
        let digits = t.str(start, end);
        if !digits.bytes().all(|b| b.is_ascii_digit()) {
            return;
        }
        let Some((case, class, kind)) = agreement(t, start, end, digits) else {
            return;
        };
        let reader = NumberReader::new(crate::language::Language::Polish);
        if let Some(declined) = declined(&reader, digits, case, class, kind) {
            *words = declined;
        }
    }

    fn ordinal_before(&self, _r: &NumberReader, _t: Text, _start: usize, _end: usize, _after: usize) -> String {
        String::new()
    }

    fn date_to_words(&self, r: &NumberReader, groups: &[&str; 3]) -> String {
        join_parts(groups.iter().map(|group| r.number_to_words(group)))
    }

    /// An amount in euros or dollars, in the case the preposition before it
    /// asks for (jedno euro, dwa dolary, do pięciu dolarów).
    fn currency_amount(&self, r: &NumberReader, t: Text, start: usize, whole: &str, unit: &Unit) -> String {
        counted(r, whole, unit.singular, case_before(t, start))
    }

    fn decimal(&self, r: &NumberReader, whole: &str, fraction: &str) -> String {
        r.number_to_words(whole) + r.separator_words(b',') + &r.decimal_fraction(fraction)
    }
}
