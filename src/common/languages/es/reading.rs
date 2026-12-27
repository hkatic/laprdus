//! The numbers of a running text, read in Spanish.
//!
//! Sources: RAE/ASALE, DPD "números", "cardinales", "ordinales", "uno",
//! "fecha", "hora"; Unicode CLDR, `es_419`: the decimal sign is the point and
//! the comma groups thousands, as in Mexico, Central America and the
//! Caribbean. Argentina, Chile, Colombia and others write them the other way
//! round, so what only one convention can mean is read by that one
//! (`1.234.567`, `1.234,56`), and only a lone sign is read by the locale:
//! `3,14` *tres coma catorce*, `3.14` *tres punto catorce*, `1,234` thousands,
//! `1.234` a decimal, but in an amount of money thousands
//! ([`Number::of_money()`]). `docs/spanish.md` lists what is left out.

use super::numerals::{self, Form};
use super::{phonemize, stress, syllables, words};
use crate::text::marks::LETTER_CODE_MARK;

const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// A unit after a number: its symbol, whether its noun is feminine, the noun.
const UNITS: &[(&str, bool, &str, &str)] = &[
    ("km/h", false, "kilómetro por hora", "kilómetros por hora"),
    ("m/s", false, "metro por segundo", "metros por segundo"),
    ("km²", false, "kilómetro cuadrado", "kilómetros cuadrados"),
    ("m²", false, "metro cuadrado", "metros cuadrados"),
    ("m³", false, "metro cúbico", "metros cúbicos"),
    ("km", false, "kilómetro", "kilómetros"),
    ("cm", false, "centímetro", "centímetros"),
    ("mm", false, "milímetro", "milímetros"),
    ("m", false, "metro", "metros"),
    ("kg", false, "kilogramo", "kilogramos"),
    ("mg", false, "miligramo", "miligramos"),
    ("g", false, "gramo", "gramos"),
    ("ml", false, "mililitro", "mililitros"),
    ("mL", false, "mililitro", "mililitros"),
    ("l", false, "litro", "litros"),
    ("L", false, "litro", "litros"),
    ("h", true, "hora", "horas"),
    ("min", false, "minuto", "minutos"),
    ("s", false, "segundo", "segundos"),
    ("ms", false, "milisegundo", "milisegundos"),
    ("KB", false, "kilobyte", "kilobytes"),
    ("kB", false, "kilobyte", "kilobytes"),
    ("MB", false, "megabyte", "megabytes"),
    ("GB", false, "gigabyte", "gigabytes"),
    ("TB", false, "terabyte", "terabytes"),
    ("Hz", false, "hercio", "hercios"),
    ("kHz", false, "kilohercio", "kilohercios"),
    ("MHz", false, "megahercio", "megahercios"),
    ("GHz", false, "gigahercio", "gigahercios"),
    ("W", false, "vatio", "vatios"),
    ("kW", false, "kilovatio", "kilovatios"),
    ("V", false, "voltio", "voltios"),
    ("dB", false, "decibelio", "decibelios"),
    ("°C", false, "grado Celsius", "grados Celsius"),
    ("ºC", false, "grado Celsius", "grados Celsius"),
    ("°F", false, "grado Fahrenheit", "grados Fahrenheit"),
    ("°", false, "grado", "grados"),
    ("ha", true, "hectárea", "hectáreas"),
];

/// A currency: its signs, its noun, the noun of its hundredth. `$` is the peso
/// of most of the region; the dollar of Panama, Ecuador and El Salvador is
/// written the same way (docs/spanish.md, decisions).
const CURRENCIES: &[(&str, &str, &str, &str)] = &[
    ("US$", "dólar", "dólares", "centavo"),
    ("USD", "dólar", "dólares", "centavo"),
    ("B/.", "balboa", "balboas", "centésimo"),
    ("PAB", "balboa", "balboas", "centésimo"),
    ("MX$", "peso", "pesos", "centavo"),
    ("MXN", "peso", "pesos", "centavo"),
    ("$", "peso", "pesos", "centavo"),
    ("€", "euro", "euros", "céntimo"),
    ("EUR", "euro", "euros", "céntimo"),
    ("£", "libra", "libras", "penique"),
    ("¥", "yen", "yenes", "sen"),
];

/// The nouns of the currencies that `CURRENCIES` has no sign for, in
/// countries that write the decimal comma (`docs/spanish.md`, section 8).
const OTHER_CURRENCIES: &[&str] = &["bolivianos", "bolívares", "colones", "guaraníes"];

/// What an amount is counted in after its number: `$1.325 millones`.
const MAGNITUDES: &[&str] = &["mil", "millón", "millones", "billón", "billones"];

/// Feminine nouns whose ending does not say so, as they follow a number.
const FEMININE: &[&str] = &[
    "mano",
    "manos",
    "noche",
    "noches",
    "tarde",
    "tardes",
    "vez",
    "veces",
    "parte",
    "partes",
    "calle",
    "calles",
    "clase",
    "clases",
    "llave",
    "llaves",
    "mujer",
    "mujeres",
    "flor",
    "flores",
    "foto",
    "fotos",
    "moto",
    "motos",
    "ley",
    "leyes",
    "red",
    "redes",
    "pared",
    "paredes",
    "voz",
    "voces",
    "luz",
    "luces",
    "cruz",
    "cruces",
    "nube",
    "nubes",
    "torre",
    "torres",
    "madre",
    "madres",
    "serie",
    "series",
    "fase",
    "fases",
    "base",
    "bases",
    "frase",
    "frases",
    "sede",
    "sedes",
    "clave",
    "claves",
    "fuente",
    "fuentes",
    "imagen",
    "imágenes",
    "señal",
    "señales",
];
/// Masculine nouns in -a.
const MASCULINE: &[&str] = &[
    // The currencies of Panama, Honduras and Nicaragua (CLDR es "balboas
    // panameños, lempiras hondureños"; es.wiktionary.org for all three).
    "balboa",
    "balboas",
    "lempira",
    "lempiras",
    "córdoba",
    "córdobas",
    "día",
    "días",
    "problema",
    "problemas",
    "tema",
    "temas",
    "sistema",
    "sistemas",
    "programa",
    "programas",
    "idioma",
    "idiomas",
    "mapa",
    "mapas",
    "planeta",
    "planetas",
    "poema",
    "poemas",
    "drama",
    "dramas",
    "clima",
    "climas",
    "esquema",
    "esquemas",
    "lema",
    "lemas",
    "dilema",
    "dilemas",
    "síntoma",
    "síntomas",
    "diploma",
    "diplomas",
    "telegrama",
    "telegramas",
    "diagrama",
    "diagramas",
    "fantasma",
    "fantasmas",
    "teorema",
    "teoremas",
    "poeta",
    "poetas",
    "tranvía",
    "tranvías",
    "colega",
    "colegas",
    "atleta",
    "atletas",
    "cometa",
    "cometas",
    "aroma",
    "aromas",
    "dálmata",
    "dálmatas",
    "pijama",
    "pijamas",
    "pirata",
    "piratas",
    "policía",
    "policías",
    "gorila",
    "gorilas",
];
/// A number after one of these is its name and counts nothing (Canal 1
/// transmite).
const LABELS: &[&str] = &[
    "número",
    "canal",
    "página",
    "capítulo",
    "nivel",
    "opción",
    "grupo",
    "parte",
    "tomo",
    "sección",
    "paso",
    "versión",
    "piso",
    "línea",
    "ruta",
    "fila",
    "columna",
    "artículo",
    "figura",
    "tabla",
    "volumen",
    "lección",
    "unidad",
    "fase",
    "etapa",
    "clase",
    "tipo",
    "año",
    "habitación",
    "sala",
    "siglo",
    "windows",
    "android",
    "punto",
];

fn is(word: &[char], text: &str) -> bool {
    text.chars().eq(word.iter().copied())
}

fn one_of(word: &[char], list: &[&str]) -> bool {
    list.iter().any(|text| is(word, text))
}

/// Whether the word is a currency's noun in the plural.
fn is_currency(word: &[char]) -> bool {
    one_of(word, OTHER_CURRENCIES) || CURRENCIES.iter().any(|(_, _, many, _)| is(word, many))
}

/// A text with its numbers in words; `by_digit` names every digit.
pub(super) fn read(text: &str, by_digit: bool) -> String {
    if !text.contains(|c: char| c.is_ascii_digit() || matches!(c, 'I' | 'V' | 'X' | '½' | '¼' | '¾')) {
        return text.to_owned();
    }
    let t: Vec<char> = text.chars().collect();
    let mut reader = Reader { t: &t, out: String::with_capacity(text.len() * 2), by_digit };
    let mut i = 0;
    while i < t.len() {
        i = reader.step(i);
    }
    reader.out
}

/// A number as it is written.
struct Number {
    whole: String,
    /// The decimal sign and what follows it.
    decimal: Option<(char, String)>,
    end: usize,
}

impl Number {
    /// The number as an amount of money: one point before exactly three
    /// digits groups thousands, `$1.500` *mil quinientos pesos*. That is an
    /// everyday price where the comma is the decimal sign, and a price has two
    /// decimals where the point is. Our decision of 2026-12-03, not a rule of
    /// the DPD; the cost is a price with three decimals. `$0.985` stays a
    /// decimal.
    fn of_money(self) -> Number {
        match &self.decimal {
            Some(('.', group))
                if group.len() == 3 && (1..=3).contains(&self.whole.len()) && !self.whole.starts_with('0') =>
            {
                Number { whole: format!("{}{group}", self.whole), decimal: None, end: self.end }
            }
            _ => self,
        }
    }
}

struct Reader<'a> {
    t: &'a [char],
    out: String,
    by_digit: bool,
}

impl Reader<'_> {
    fn at(&self, i: usize) -> Option<char> {
        self.t.get(i).copied()
    }

    fn before(&self, i: usize) -> Option<char> {
        i.checked_sub(1).and_then(|i| self.at(i))
    }

    fn digit(&self, i: usize) -> bool {
        self.at(i).is_some_and(|c| c.is_ascii_digit())
    }

    /// The end of the digits at `i`.
    fn digits(&self, i: usize) -> usize {
        (i..self.t.len()).find(|&k| !self.digit(k)).unwrap_or(self.t.len())
    }

    fn slice(&self, from: usize, to: usize) -> String {
        self.t[from..to].iter().collect()
    }

    fn has(&self, i: usize, text: &str) -> bool {
        text.chars().enumerate().all(|(k, c)| self.at(i + k) == Some(c))
    }

    fn skip_space(&self, i: usize) -> usize {
        if matches!(self.at(i), Some(' ' | '\u{A0}' | '\u{2009}' | '\u{202F}')) { i + 1 } else { i }
    }

    /// The word of letters at `i`, in small letters.
    fn word(&self, i: usize) -> Vec<char> {
        self.t[i.min(self.t.len())..].iter().take_while(|c| c.is_alphabetic()).flat_map(|c| c.to_lowercase()).collect()
    }

    /// The word of letters that ends before `i`, a space between.
    fn word_before(&self, i: usize) -> Vec<char> {
        let end = self.t[..i].iter().rposition(|c| !matches!(c, ' ' | '\u{A0}')).map_or(0, |last| last + 1);
        let begin = self.t[..end].iter().rposition(|c| !c.is_alphabetic()).map_or(0, |last| last + 1);
        self.t[begin..end].iter().flat_map(|c| c.to_lowercase()).collect()
    }

    /// The words of digits, as the mode asks.
    fn name(&self, digits: &str, form: Form) -> String {
        let zeros = digits.len() - digits.trim_start_matches('0').len();
        if self.by_digit {
            numerals::by_digit(digits)
        } else if zeros > 0 && digits.len() > 1 {
            // 007: the zeros are part of it.
            let rest = &digits[zeros..];
            let mut words = vec!["cero"; zeros.min(if rest.is_empty() { digits.len() } else { zeros })].join(" ");
            if !rest.is_empty() {
                words = format!("{words} {}", numerals::cardinal(rest, form));
            }
            words
        } else {
            numerals::cardinal(digits, form)
        }
    }

    /// The digits after a decimal sign: up to three as a number after their
    /// zeros (3.14 punto catorce, 3.05 punto cero cinco), more one by one.
    fn fraction(&self, digits: &str) -> String {
        if digits.len() > 3 { numerals::by_digit(digits) } else { self.name(digits, Form::Name) }
    }

    /// Writes words set off from what stands beside them.
    fn write(&mut self, words: &str) {
        if self.out.chars().last().is_some_and(char::is_alphanumeric) {
            self.out.push(' ');
        }
        self.out.push_str(words);
    }

    /// A space where a letter follows the number directly.
    fn finish(&mut self, end: usize) -> usize {
        if self.at(end).is_some_and(char::is_alphanumeric) {
            self.out.push(' ');
        }
        end
    }

    /// Reads what stands at `i` and returns the position after it.
    fn step(&mut self, i: usize) -> usize {
        let c = self.t[i];
        let at_head = !self.before(i).is_some_and(char::is_alphanumeric);
        if at_head && let Some(end) = self.roman(i) {
            return end;
        }
        if matches!(c, '½' | '¼' | '¾') {
            let after_number = self.before(i).is_some_and(|c| c.is_ascii_digit());
            let noun = self.word(self.skip_space(i + 1));
            self.write(match (c, after_number) {
                ('½', true) => "y medio",
                // media taza, medio litro (DPD "fraccionarios").
                ('½', false) if is_feminine(&noun) => "media",
                ('½', false) => "medio",
                ('¼', true) => "y un cuarto",
                ('¼', false) => "un cuarto",
                (_, true) => "y tres cuartos",
                (_, false) => "tres cuartos",
            });
            return self.finish(i + 1);
        }
        if let Some(end) = self.prefixed_currency(i) {
            return end;
        }
        // A glued minus is the sign of the number or the amount: -5, -$5.
        if matches!(c, '-' | '−')
            && (self.digit(i + 1) || self.amount_at(i + 1))
            && !self.before(i).is_some_and(|c| c.is_alphanumeric() || c == ')')
        {
            self.write("menos ");
            return i + 1;
        }
        if c == '+'
            && self.digit(i + 1)
            && let Some(end) = self.phone(i)
        {
            return end;
        }
        if c == '('
            && let Some(end) = self.phone(i)
        {
            return end;
        }
        if !c.is_ascii_digit() {
            self.out.push(c);
            return i + 1;
        }
        if at_head && let Some(end) = self.hexadecimal(i) {
            return self.finish(end);
        }
        self.set_off_letters(i);
        let end = self
            .phone(i)
            .or_else(|| self.date(i))
            .or_else(|| self.time(i))
            .or_else(|| self.first_of_month(i))
            .or_else(|| self.ordinal(i))
            .or_else(|| self.common_fraction(i))
            .unwrap_or_else(|| self.number(i));
        self.finish(end)
    }

    /// A hexadecimal number written with 0x, the code of an error or an address, is
    /// dictated character by character: 0x80070005 cero equis ocho cero cero siete ...
    /// Two digits or more: 0x5 may be a product (ISSUES.md I-179).
    fn hexadecimal(&mut self, i: usize) -> Option<usize> {
        if self.at(i) != Some('0') || !matches!(self.at(i + 1), Some('x' | 'X')) {
            return None;
        }
        let end = (i + 2..self.t.len()).find(|&k| !self.t[k].is_ascii_hexdigit()).unwrap_or(self.t.len());
        if end < i + 4 || self.at(end).is_some_and(char::is_alphanumeric) {
            return None;
        }
        for k in i..end {
            let c = self.t[k];
            if c.is_ascii_digit() {
                self.write(&numerals::by_digit(&c.to_string()));
            } else {
                self.out.push(' ');
                self.out.push(c.to_ascii_uppercase());
                self.out.push(LETTER_CODE_MARK);
            }
            if k + 1 < end {
                self.out.push(' ');
            }
        }
        Some(end)
    }

    /// The letters a number is glued to are set off from it, and one or two
    /// capitals are letters, not the word they spell (A17, MP3).
    fn set_off_letters(&mut self, i: usize) {
        let begin = self.t[..i].iter().rposition(|c| !c.is_alphabetic()).map_or(0, |last| last + 1);
        let letters = &self.t[begin..i];
        if letters.is_empty() {
            return;
        }
        if letters.len() <= 2 && letters.iter().all(|c| c.is_ascii_uppercase()) {
            self.out.push(LETTER_CODE_MARK);
        }
        self.out.push(' ');
    }

    /// The number at `i` with its decimal sign and its groups of thousands.
    fn parse(&self, i: usize) -> Number {
        let first = self.digits(i);
        let mut groups = vec![(None, self.slice(i, first))];
        let mut end = first;
        while let Some(sign @ ('.' | ',')) = self.at(end)
            && self.digit(end + 1)
        {
            let next = self.digits(end + 1);
            groups.push((Some(sign), self.slice(end + 1, next)));
            end = next;
        }
        let first_fits = (1..=3).contains(&groups[0].1.len()) && !groups[0].1.starts_with('0');
        let join =
            |groups: &[(Option<char>, String)]| groups.iter().map(|(_, group)| group.as_str()).collect::<String>();
        if groups.len() == 1 {
            // 1 000 000: thousands set off by spaces (DPD "números" 1.1b).
            let mut spaced = vec![groups[0].1.clone()];
            let mut at = first;
            while first_fits
                && matches!(self.at(at), Some(' ' | '\u{A0}' | '\u{2009}' | '\u{202F}'))
                && self.digit(at + 1)
            {
                let next = self.digits(at + 1);
                spaced.push(self.slice(at + 1, next));
                at = next;
            }
            let before = self.t[..i].iter().rposition(|c| !c.is_whitespace()).map(|last| self.t[last]);
            let grouped = spaced.len() > 1
                && spaced[1..].iter().all(|group| group.len() == 3)
                && !before.is_some_and(|c| c.is_ascii_digit())
                && !self.before(i).is_some_and(char::is_alphabetic);
            if grouped {
                // 1 234.5, 8 327 451,743
                if let Some(sign @ ('.' | ',')) = self.at(at)
                    && self.digit(at + 1)
                {
                    let next = self.digits(at + 1);
                    return Number {
                        whole: spaced.concat(),
                        decimal: Some((sign, self.slice(at + 1, next))),
                        end: next,
                    };
                }
                return Number { whole: spaced.concat(), decimal: None, end: at };
            }
            return Number { whole: groups.remove(0).1, decimal: None, end };
        }
        let last = groups.len() - 1;
        let sign = groups[last].0.unwrap_or('.');
        let others_same =
            |from: usize, to: usize, sign: char| groups[from..to].iter().all(|group| group.0 == Some(sign));
        let threes = |from: usize, to: usize| groups[from..to].iter().all(|group| group.1.len() == 3);
        // Both signs: the last one is the decimal sign (1,234.56; 1.234,56).
        if last > 1 && first_fits {
            let other = if sign == '.' { ',' } else { '.' };
            if others_same(1, last, other) && threes(1, last) {
                return Number { whole: join(&groups[..last]), decimal: Some((sign, groups[last].1.clone())), end };
            }
            // The same sign again and again: thousands (1.000.000).
            if others_same(1, last + 1, sign) && threes(1, last + 1) && !self.in_ip_address(i) {
                return Number { whole: join(&groups), decimal: None, end };
            }
        }
        if last == 1 {
            if sign == ',' && first_fits && groups[1].1.len() == 3 {
                return Number { whole: join(&groups), decimal: None, end };
            }
            return Number { whole: groups[0].1.clone(), decimal: Some((sign, groups[1].1.clone())), end };
        }
        // An address or a version, 192.168.1.1: group by group.
        Number { whole: groups[0].1.clone(), decimal: None, end: first }
    }

    /// Whether the number at `i` belongs to an IP address, 192.168.100.200:
    /// four groups up to 255 with a point between them, none beginning with a
    /// zero (`Text::is_ip_address()` of the shared reader; ISSUES.md I-150).
    /// An amount of money, $1.200.100.200, is none.
    fn in_ip_address(&self, i: usize) -> bool {
        let mut begin = i;
        while begin > 0 && matches!(self.t[begin - 1], '0'..='9' | '.') {
            begin -= 1;
        }
        let mut end = begin;
        while matches!(self.at(end), Some('0'..='9' | '.')) {
            end += 1;
        }
        // The period of the sentence
        if end > begin && self.t[end - 1] == '.' {
            end -= 1;
        }
        let address = self.slice(begin, end);
        let groups: Vec<&str> = address.split('.').collect();
        let blank = begin.checked_sub(1).filter(|&k| matches!(self.t[k], ' ' | '\u{A0}')).unwrap_or(begin);
        let after = self.skip_space(end);
        let money = |(sign, ..): &(&str, &str, &str, &str)| {
            let length = sign.chars().count();
            self.has(after, sign) || blank >= length && self.has(blank - length, sign)
        };
        groups.len() == 4
            && groups.iter().all(|group| {
                !group.is_empty()
                    && (group.len() == 1 || !group.starts_with('0'))
                    && group.parse::<u32>().is_ok_and(|value| value <= 255)
            })
            && !CURRENCIES.iter().any(money)
            && !is_currency(&self.word(after))
    }

    /// The words of a number with its decimals.
    fn words(&self, number: &Number, form: Form) -> String {
        match &number.decimal {
            Some((sign, fraction)) => {
                let sign = if *sign == ',' { "coma" } else { "punto" };
                format!("{} {sign} {}", self.name(&number.whole, Form::Name), self.fraction(fraction))
            }
            None => self.name(&number.whole, form),
        }
    }

    /// The number at `i`, with a unit, a currency or a noun after it, or the
    /// end of a range.
    fn number(&mut self, i: usize) -> usize {
        let mut number = self.parse(i);
        let mut end = number.end;
        let after = self.skip_space(end);
        let noun = self.word(after);
        if is_currency(&noun) {
            number = number.of_money();
        }
        let singular = number.decimal.is_none() && number.whole.trim_start_matches('0') == "1";
        if let Some(&(sign, one, many, hundredth)) = CURRENCIES.iter().find(|(sign, ..)| {
            self.has(after, sign) && !self.at(after + sign.chars().count()).is_some_and(char::is_alphanumeric)
        }) {
            let words = self.amount(&number.of_money(), one, many, hundredth);
            self.write(&words);
            return after + sign.chars().count();
        }
        if let Some(&(sign, feminine, one, many)) = UNITS.iter().find(|(sign, ..)| {
            let next = self.at(after + sign.chars().count());
            self.has(after, sign)
                && !next.is_some_and(|c| c.is_alphanumeric() || matches!(c, '²' | '³' | '/' | '\'' | '-'))
        }) {
            let form = if feminine { Form::Feminine } else { Form::Masculine };
            let words = format!("{} {}", self.words(&number, form), if singular { one } else { many });
            self.write(&words);
            return after + sign.chars().count();
        }
        let form = if number.decimal.is_some() { Form::Name } else { self.form_before(i, after) };
        let words = self.words(&number, form);
        self.write(&words);
        // The period that joins the groups of an address or version.
        if self.at(end) == Some('.') && self.digit(end + 1) {
            self.out.push_str(" punto");
            return end + 1;
        }
        // A range: 10-15, 1991–2000 diez a quince. Only upwards (a result,
        // 3-1, is two numbers).
        if let Some('-' | '–' | '—') = self.at(end)
            && self.digit(end + 1)
        {
            let next = self.parse(end + 1);
            let value = |number: &Number| number.whole.parse::<u64>().unwrap_or(u64::MAX);
            let rising = value(&number) < value(&next) && !number.whole.starts_with('0') && next.whole.len() <= 4;
            let alone = !self.before(i).is_some_and(|c| matches!(c, '-' | '–' | '/'))
                && !matches!(self.at(next.end), Some('-' | '–' | '/'));
            self.out.push_str(if rising && alone { " a" } else { "" });
            end += 1;
        } else if matches!(self.at(end), Some('/' | ':')) && self.digit(end + 1) {
            end += 1;
        }
        end
    }

    /// The gender of what the number at `i` counts, the next word beginning at
    /// `after`; the name of the number where it counts nothing.
    fn form_before(&self, i: usize, after: usize) -> Form {
        let word = self.word(after);
        let counts_one = {
            let end = self.digits(i);
            self.slice(i, end) == "1"
        };
        if word.len() < 3
            || words::is_unstressed(&word)
            || words::is_light(&word)
            || one_of(&self.word_before(i), LABELS)
            || one_of(&word, &["por", "mil", "millón", "millones", "aquí", "llegó", "está", "fue"])
            || !counts_one && word.last() != Some(&'s')
        {
            return if one_of(&word, &["mil", "millón", "millones"]) { Form::Masculine } else { Form::Name };
        }
        // un águila, veintiún hachas (DPD "cardinales" 4).
        let segments = phonemize::segments(&word);
        let syllables = syllables::syllabify(&segments);
        let stressed_a = segments.first().is_some_and(|first| first.sound == phonemize::Sound::A)
            && stress::stressed_syllables(&word, &segments, &syllables) == [0];
        match (is_feminine(&word), stressed_a) {
            (true, false) => Form::Feminine,
            (true, true) => Form::FeminineWithUn,
            _ => Form::Masculine,
        }
    }

    /// An amount of money: $1,234.50 mil doscientos treinta y cuatro pesos con
    /// cincuenta centavos; 1 000 000 un millón de pesos (DPD "cardinales" 6).
    /// $0.50 cincuenta centavos: where the whole part is zero, usually only the
    /// decimal part is said (DPD "números", on reading decimals).
    fn amount(&self, number: &Number, one: &str, many: &str, hundredth: &str) -> String {
        let form = if one == "libra" { Form::Feminine } else { Form::Masculine };
        let singular = number.whole.trim_start_matches('0') == "1";
        let of = !self.by_digit && number.whole.len() > 6 && number.whole.ends_with("000000");
        let noun = format!("{}{}", if of { "de " } else { "" }, if singular { one } else { many });
        match &number.decimal {
            Some((_, cents)) if cents.len() == 2 => {
                let whole = format!("{} {noun}", self.name(&number.whole, form));
                if cents == "00" {
                    return whole;
                }
                let plural = if hundredth == "sen" { "" } else { "s" };
                let cents = cents.trim_start_matches('0');
                let noun = if cents == "1" { hundredth.to_owned() } else { format!("{hundredth}{plural}") };
                let cents = format!("{} {noun}", self.name(cents, Form::Masculine));
                if number.whole == "0" && !self.by_digit { cents } else { format!("{whole} con {cents}") }
            }
            Some(_) => format!("{} {many}", self.words(number, Form::Name)),
            None => format!("{} {noun}", self.name(&number.whole, form)),
        }
    }

    /// Whether an amount of money that begins with its currency stands at `i`.
    fn amount_at(&self, i: usize) -> bool {
        CURRENCIES
            .iter()
            .find(|(sign, ..)| self.has(i, sign))
            .is_some_and(|(sign, ..)| self.digit(self.skip_space(i + sign.chars().count())))
    }

    /// $5, US$ 5, B/. 5, $-5, $5 millones.
    fn prefixed_currency(&mut self, i: usize) -> Option<usize> {
        if self.before(i).is_some_and(char::is_alphanumeric) {
            return None;
        }
        let &(sign, one, many, hundredth) = CURRENCIES.iter().find(|(sign, ..)| self.has(i, sign))?;
        let mut start = self.skip_space(i + sign.chars().count());
        let minus = matches!(self.at(start), Some('-' | '−')) && self.digit(start + 1);
        if minus {
            start += 1;
        }
        if !self.digit(start) {
            return None;
        }
        let number = self.parse(start);
        if minus {
            self.write("menos ");
        }
        // $1.325 millones: three decimals are nothing unusual there.
        if let Some(end) = self.counted_in_magnitudes(&number, many) {
            return Some(end);
        }
        let number = number.of_money();
        let words = self.amount(&number, one, many, hundredth);
        self.write(&words);
        Some(self.finish(number.end))
    }

    /// $5 millones cinco millones de pesos, $5 mil cinco mil pesos, $5 mil
    /// millones; the noun follows with de, as in un millón de pesos (DPD
    /// "cardinales" 6). Where the currency is written out after it, $5
    /// millones de pesos, it is said once.
    fn counted_in_magnitudes(&mut self, number: &Number, many: &str) -> Option<usize> {
        let mut end = number.end;
        let mut words = match number.decimal {
            Some(_) => self.words(number, Form::Name),
            None => self.name(&number.whole, Form::Masculine),
        };
        let mut last = Vec::new();
        loop {
            let begin = self.skip_space(end);
            let word = self.word(begin);
            if begin == end || !one_of(&word, MAGNITUDES) {
                break;
            }
            end = begin + word.len();
            words.push(' ');
            words.extend(&word);
            last = word;
        }
        if last.is_empty() {
            return None;
        }
        let next = self.skip_space(end);
        let counted = self.word(self.skip_space(next + 2));
        let written_out = one_of(&self.word(next), &["de"]) && is_currency(&counted);
        if !written_out {
            words.push_str(if one_of(&last, &["mil"]) { " " } else { " de " });
            words.push_str(many);
        }
        self.write(&words);
        Some(end)
    }

    /// A telephone number: after a plus, with the code in brackets, or in
    /// groups joined by hyphens that end in four digits (6123-4567,
    /// 555-123-4567), read digit by digit with a comma's pause between the
    /// groups. Anything else is a number.
    fn phone(&mut self, i: usize) -> Option<usize> {
        let plus = self.at(i) == Some('+');
        let mut at = if plus { i + 1 } else { i };
        let mut groups: Vec<String> = Vec::new();
        let mut hyphens = 0;
        let mut brackets = false;
        loop {
            let open = self.at(at) == Some('(');
            let begin = if open { at + 1 } else { at };
            let end = self.digits(begin);
            if end == begin {
                break;
            }
            if open {
                if self.at(end) != Some(')') {
                    return None;
                }
                brackets = true;
            }
            groups.push(self.slice(begin, end));
            at = if open { end + 1 } else { end };
            let separated = match self.at(at) {
                Some('-' | '\u{2011}') => {
                    hyphens += 1;
                    true
                }
                Some(' ' | '\u{A0}') => true,
                _ => open,
            };
            let next =
                if separated && !(open && self.at(at).is_some_and(|c| c.is_ascii_digit())) { at + 1 } else { at };
            let follows = self.digit(next) || self.at(next) == Some('(') && self.digit(next + 1);
            if !separated || !follows {
                break;
            }
            at = next;
        }
        let count: usize = groups.iter().map(String::len).sum();
        let last = groups.last().map_or(0, String::len);
        let hyphenated = hyphens > 0
            && hyphens + 1 == groups.len()
            && last == 4
            && (3..=4).contains(&groups[groups.len().checked_sub(2)?].len())
            && count >= 7;
        let fits = (7..=15).contains(&count)
            && (plus && count >= 8
                || brackets && last == 4 && groups.len() > 1
                || hyphenated && count <= 12 && !self.is_year_range(&groups));
        if !fits || self.before(i).is_some_and(char::is_alphanumeric) || self.at(at).is_some_and(char::is_alphanumeric)
        {
            return None;
        }
        // A long group is said in parts of three and four digits.
        let mut parts: Vec<String> = Vec::new();
        for group in &groups {
            let mut rest = group.as_str();
            while rest.len() > 4 {
                let (head, tail) = rest.split_at(if rest.len() == 8 { 4 } else { 3 });
                parts.push(numerals::by_digit(head));
                rest = tail;
            }
            parts.push(numerals::by_digit(rest));
        }
        let words = format!("{}{}", if plus { "más " } else { "" }, parts.join(", "));
        self.write(&words);
        Some(at)
    }

    /// 1991-2000 is no telephone number.
    fn is_year_range(&self, groups: &[String]) -> bool {
        let year = |group: &String| group.len() == 4 && (group.starts_with("1") || group.starts_with("20"));
        groups.len() == 2 && groups.iter().all(year)
    }

    /// A date: 12/05/2026, 12-05-2026, 12.5.2026 *doce de mayo de dos mil
    /// veintiséis*, the day first as the DPD asks ("fecha" 1a); 05/23/2026,
    /// where the second number is no month, the month first; 2026-05-12, the
    /// year first (1c). The first of the month is *primero*, the American use
    /// (2b). Also "12. 5. 2026", periods with a space: the NVDA add-on writes
    /// a date so where NVDA would drop its slashes or hyphens.
    fn date(&mut self, i: usize) -> Option<usize> {
        let first = self.digits(i);
        let sign = self.at(first).filter(|c| matches!(c, '/' | '-' | '.' | '\u{2011}'))?;
        let gap = usize::from(sign == '.' && self.at(first + 1) == Some(' ')) + 1;
        let second = self.digits(first + gap);
        let third = self.digits(second + gap);
        if self.at(second) != Some(sign)
            || second == first + gap
            || third == second + gap
            || gap == 2 && self.at(second + 1) != Some(' ')
        {
            return None;
        }
        if self.before(i).is_some_and(|c| matches!(c, '/' | '-' | '.'))
            || self.at(third).is_some_and(|c| c.is_alphanumeric() || matches!(c, '/' | '-'))
            || self.at(third) == Some('.') && self.digit(third + 1)
        {
            return None;
        }
        let parts = [self.slice(i, first), self.slice(first + gap, second), self.slice(second + gap, third)];
        let value = |k: usize| parts[k].parse::<usize>().unwrap_or(0);
        let short = |k: usize| parts[k].len() <= 2;
        let is_day = |n: usize| (1..=31).contains(&n);
        let is_month = |n: usize| (1..=12).contains(&n);
        let (day, month, year) =
            if parts[0].len() == 4 && short(1) && short(2) && is_month(value(1)) && is_day(value(2)) {
                (2, 1, 0)
            } else if short(0) && short(1) && (parts[2].len() == 4 || parts[2].len() == 2 && sign == '/') {
                if is_day(value(0)) && is_month(value(1)) {
                    (0, 1, 2)
                } else if is_month(value(0)) && is_day(value(1)) {
                    (1, 0, 2)
                } else {
                    return None;
                }
            } else {
                return None;
            };
        let words = if self.by_digit {
            let digits = [day, month, year].map(|part| numerals::by_digit(&parts[part]));
            digits.join(&format!(" {} ", crate::text::marks::MINOR_BREAK_MARK))
        } else {
            format!(
                "{} de {} de {}",
                if value(day) == 1 {
                    "primero".into()
                } else {
                    numerals::cardinal(&value(day).to_string(), Form::Name)
                },
                MONTHS[value(month) - 1],
                numerals::cardinal(&parts[year], Form::Name)
            )
        };
        self.write(&words);
        Some(third)
    }

    /// A clock time: 12:05 *doce y cinco*, 1:30 *una y treinta* (DPD "hora"
    /// 2.1.1, the minutes after *y*), 14:00 *catorce*, with h or horas *catorce
    /// horas*; seconds are read with their nouns.
    fn time(&mut self, i: usize) -> Option<usize> {
        let first = self.digits(i);
        let second = self.digits(first + 1);
        if self.at(first) != Some(':') || second != first + 3 || first - i > 2 || self.before(i) == Some(':') {
            return None;
        }
        let hours = self.slice(i, first);
        let minutes = self.slice(first + 1, second);
        let value = |digits: &str| digits.parse::<usize>().unwrap_or(99);
        if value(&hours) > 24 || value(&minutes) > 59 {
            return None;
        }
        let seconds = (self.at(second) == Some(':') && self.digits(second + 1) == second + 3)
            .then(|| self.slice(second + 1, second + 3))
            .filter(|seconds| value(seconds) <= 59);
        let mut end = if seconds.is_some() { second + 3 } else { second };
        if self.digit(end) || self.at(end) == Some(':') && self.digit(end + 1) {
            return None;
        }
        // The h of 19:00 h; the una has none said (DPD "hora" 5.4).
        let after = self.skip_space(end);
        let symbol = self.at(after) == Some('h') && !self.at(after + 1).is_some_and(char::is_alphanumeric);
        if symbol {
            end = after + 1;
        }
        let plain = |digits: &str| if self.by_digit { digits.to_owned() } else { value(digits).to_string() };
        let name = |digits: &str, form: Form| self.name(&plain(digits), form);
        let one = value(&hours) == 1;
        let words = match seconds {
            Some(seconds) => format!(
                "{} {} {} {} y {} {}",
                name(&hours, Form::Feminine),
                if one { "hora" } else { "horas" },
                name(&minutes, Form::Masculine),
                if value(&minutes) == 1 { "minuto" } else { "minutos" },
                name(&seconds, Form::Masculine),
                if value(&seconds) == 1 { "segundo" } else { "segundos" },
            ),
            None => {
                let noun = if (symbol || value(&hours) == 0) && !one { " horas" } else { "" };
                let hours = name(&hours, Form::Feminine);
                match value(&minutes) {
                    0 => format!("{hours}{noun}"),
                    _ if noun.is_empty() => format!("{hours} y {}", name(&minutes, Form::Name)),
                    _ => format!("{hours}{noun} {}", name(&minutes, Form::Name)),
                }
            }
        };
        self.write(&words);
        Some(end)
    }

    /// 1 de mayo: *primero de mayo*, the American use (DPD "fecha" 2b).
    fn first_of_month(&mut self, i: usize) -> Option<usize> {
        let end = self.digits(i);
        let de = self.skip_space(end);
        let month = self.skip_space(de + 2);
        let first = !self.by_digit && matches!(self.slice(i, end).as_str(), "1" | "01") && de > end && month > de + 2;
        if !first || !self.has(de, "de") || !one_of(&self.word(month), &MONTHS) {
            return None;
        }
        self.write("primero");
        Some(end)
    }

    /// 1.º, 2.ª, 3.er and, as America writes them too, 1ro, 2do, 3ra (DPD
    /// "ordinales" 8). Before a masculine noun primero and tercero are cut
    /// (4).
    fn ordinal(&mut self, i: usize) -> Option<usize> {
        let end = self.digits(i);
        let sign = if self.at(end) == Some('.') { end + 1 } else { end };
        let mut after = sign + 1;
        let (feminine, short) = match self.at(sign)? {
            'º' => (false, false),
            'ª' => (true, false),
            // A degree sign written for º: 1° de mayo, but 20° and 20 °C.
            '°' if sign > end => (false, false),
            _ => {
                let word = self.word(sign);
                after = sign + word.len();
                match word.iter().collect::<String>().as_str() {
                    "er" => (false, true),
                    "ro" | "do" | "to" | "mo" | "vo" | "no" => (false, false),
                    "ra" | "da" | "ta" | "ma" | "va" | "na" => (true, false),
                    _ => return None,
                }
            }
        };
        let next = self.word(self.skip_space(after));
        let noun = next.len() > 2 && !words::is_unstressed(&next) && self.skip_space(after) > after;
        let digits = self.slice(i, end);
        let mut words = numerals::ordinal(&digits, feminine, short || noun && !feminine);
        if words.is_empty() {
            words = self.name(&digits, if feminine { Form::Feminine } else { Form::Name });
        }
        self.write(&words);
        Some(after)
    }

    /// 1/2, 1/3, 2/3, 1/4, 3/4; any other is two numbers (24/7).
    fn common_fraction(&mut self, i: usize) -> Option<usize> {
        let end = i + 3;
        if self.at(i + 1) != Some('/')
            || self.digit(end)
            || matches!(self.at(end), Some('/'))
            || self.before(i) == Some('/')
        {
            return None;
        }
        // 1 1/2 tazas
        let after_number = self.t[..i].iter().rfind(|c| !c.is_whitespace()).is_some_and(char::is_ascii_digit);
        let words = match (self.at(i)?, self.at(i + 2)?) {
            // media taza, medio litro: it agrees with the noun (DPD
            // "fraccionarios": medio libro, media tortilla).
            ('1', '2') => match self.form_before(i, self.skip_space(end)) {
                Form::Feminine | Form::FeminineWithUn if after_number => "y media",
                Form::Feminine | Form::FeminineWithUn => "media",
                _ if after_number => "y medio",
                Form::Masculine => "medio",
                Form::Name => "un medio",
            },
            ('1', '3') => "un tercio",
            ('2', '3') => "dos tercios",
            ('1', '4') => "un cuarto",
            ('3', '4') => "tres cuartos",
            _ => return None,
        };
        self.write(words);
        Some(end)
    }

    /// A Roman numeral of I, V and X where the text around it shows that it is
    /// one (DPD "números" 2.3): siglo XXI, Juan XXIII, Felipe IV, capítulo II,
    /// II Congreso.
    fn roman(&mut self, i: usize) -> Option<usize> {
        let end = (i..self.t.len()).find(|&k| !matches!(self.t[k], 'I' | 'V' | 'X')).unwrap_or(self.t.len());
        if end == i || self.at(end).is_some_and(char::is_alphanumeric) {
            return None;
        }
        let value = roman_value(&self.t[i..end])?;
        let digits = value.to_string();
        let before = self.word_before(i);
        let begin = self.t[..i].iter().rposition(|c| !matches!(c, ' ' | '\u{A0}')).map_or(0, |last| last + 1);
        let name_before = !before.is_empty()
            && self.t[begin - before.len().min(begin)].is_uppercase()
            && !self.t[begin - 1].is_uppercase();
        let words = if one_of(&before, &["siglo", "siglos"]) {
            if value <= 10 { numerals::ordinal(&digits, false, false) } else { numerals::cardinal(&digits, Form::Name) }
        } else if one_of(
            &before,
            &[
                "capítulo",
                "tomo",
                "volumen",
                "libro",
                "acto",
                "título",
                "parte",
                "escena",
                "artículo",
                "fase",
                "tipo",
                "grado",
            ],
        ) {
            numerals::cardinal(&digits, Form::Name)
        } else if name_before
            && (end - i > 1
                || one_of(
                    &before,
                    &[
                        "carlos", "felipe", "alfonso", "enrique", "luis", "pío", "juan", "fernando", "jorge", "pedro",
                        "león", "sixto",
                    ],
                ))
        {
            let feminine = one_of(&before, &["isabel", "catalina", "maría", "cristina", "juana", "margarita"]);
            if value <= 10 {
                numerals::ordinal(&digits, feminine, false)
            } else {
                numerals::cardinal(&digits, Form::Name)
            }
        } else if end - i > 1
            && self.at(end) == Some(' ')
            && self.at(end + 1).is_some_and(char::is_uppercase)
            && self.at(end + 2).is_some_and(char::is_lowercase)
        {
            let noun = self.word(end + 1);
            numerals::ordinal(&digits, is_feminine(&noun), true)
        } else {
            return None;
        };
        self.write(&words);
        Some(end)
    }
}

/// The value of a well-formed numeral up to 39.
fn roman_value(letters: &[char]) -> Option<usize> {
    const ONES: [&str; 10] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    let text: String = letters.iter().collect();
    (1..40).find(|n| text == format!("{}{}", "X".repeat(n / 10), ONES[n % 10]))
}

/// Whether a noun after a number is feminine, by its ending and the lists
/// above.
fn is_feminine(word: &[char]) -> bool {
    if one_of(word, FEMININE) {
        return true;
    }
    if one_of(word, MASCULINE) {
        return false;
    }
    let word: String = word.iter().collect();
    let stem = word.strip_suffix("es").unwrap_or(&word);
    // futbolistas, artistas: both genders; the masculine is the plain one.
    if word.ends_with("istas") || word.ends_with("ista") {
        return false;
    }
    word.ends_with('a')
        || word.ends_with("as")
        || ["ción", "cion", "sión", "sion", "gión", "gion", "dad", "tad", "tud", "umbr", "umbre"]
            .iter()
            .any(|end| stem.ends_with(end))
}
