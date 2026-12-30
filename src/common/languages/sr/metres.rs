//! Square and cubic metres in words, before the numbers are read: 65 m² is 65 metara
//! kvadratnih, 10 €/m² is 10 € po metru kvadratnom (the maintainer, 2026-12-30, ISSUES.md
//! I-275). Until then they were *em na kvadrat*, and the m2 that a Linux desktop makes of m²
//! (Speech Dispatcher normalizes every text, NFKC) *em dva*. The noun agrees with its number,
//! and the number then with the noun, as before any other (`numerals.rs`).

use std::borrow::Cow;

/// The forms of kvadratni metar that a text asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    /// 1, 21 metar kvadratni
    One,
    /// od 21 metra kvadratnog, pola metra kvadratnog
    OfOne,
    /// po metru kvadratnom
    AtOne,
    /// s 1 metrom kvadratnim
    WithOne,
    /// 2, 3, 4 metra kvadratna
    Few,
    /// 5 metara kvadratnih
    Many,
    /// a heading: Površina (m²), metri kvadratni
    All,
    /// u metrima kvadratnim
    InThem,
}

const UNITS: [(&str, &str); 10] = [
    ("mm", "mili"),
    ("cm", "centi"),
    ("dm", "deci"),
    ("km", "kilo"),
    ("m", ""),
    ("мм", "mili"),
    ("цм", "centi"),
    ("дм", "deci"),
    ("км", "kilo"),
    ("м", ""),
];

/// The prepositions of the genitive, and what is said of one metre of many.
#[rustfmt::skip] // rows of words
const OF: &[&str] = &[
    "od", "do", "iz", "bez", "oko", "preko", "nakon", "poslije", "posle", "prije", "pre", "umjesto", "umesto",
    "cijena", "cijene", "cijeni", "cijenu", "cijenom", "cena", "cene", "ceni", "cenu", "cenom", "vrijednost",
    "vrednost", "trošak", "troškovi", "četvrt", "pola", "zakup", "najam", "izgradnja", "gradnja",
];

/// What counts metres without a figure: tisuću m², 5 mil. m², nekoliko m².
#[rustfmt::skip] // rows of words
const MANY: &[&str] = &[
    "koliko", "nekoliko", "toliko", "puno", "mnogo", "više", "manje", "previše", "premalo", "dovoljno", "dosta", "malo",
    "broj", "broja", "broju", "par", "sto", "stotinu", "desetak", "mil", "tis", "mlrd", "pet", "šest", "sedam", "osam",
    "devet",
];

/// The noun of a number written in figures.
fn counted(number: &str, before: &str) -> Form {
    // 1.200 has thousands; 1.5 and 1,5 decimals
    let decimals = number.rsplit_once(',').or_else(|| number.rsplit_once('.').filter(|(_, last)| last.len() != 3));
    let figure = decimals.map_or(number, |(_, last)| last).as_bytes();
    let teen = figure.len() > 1 && figure[figure.len() - 2] == b'1';
    match figure.last() {
        Some(b'1') if !teen && decimals.is_none() => one(before),
        Some(b'1') if !teen => Form::One,
        Some(b'2'..=b'4') if !teen => Form::Few,
        _ => Form::Many,
    }
}

/// One metre, in the case that the word before it, or before its number, asks for.
fn one(before: &str) -> Form {
    let ends = |endings: &[&str]| before.len() > 3 && endings.iter().any(|ending| before.ends_with(ending));
    if OF.contains(&before) || ends(&["og", "oga"]) {
        Form::OfOne
    } else if ["o", "po", "pri", "prema", "k", "ka"].contains(&before) || ends(&["om", "ome"]) {
        Form::AtOne
    } else if ["s", "sa", "pred", "nad", "pod"].contains(&before) || ends(&["im"]) {
        Form::WithOne
    } else {
        Form::One
    }
}

/// The noun behind words, or behind nothing.
fn uncounted(text: &str, before: &str) -> Form {
    let glued = text.trim_end();
    if ["dva", "dvije", "dve", "tri", "četiri", "oba"].contains(&before) {
        Form::Few
    } else if MANY.contains(&before)
        || ["naest", "deset", "sto", "tisuća", "tisuće", "tisuću", "ih"].iter().any(|ending| before.ends_with(ending))
        || ["hiljad", "milijun", "milion", "milijard", "stotin", "desetin"].iter().any(|stem| before.starts_with(stem))
    {
        Form::Many
    } else if before == "u" {
        Form::InThem
    } else if glued.ends_with(['(', '[']) {
        Form::All
    } else {
        one(before)
    }
}

/// kilometara kvadratnih
fn noun(prefix: &str, adjective: &str, form: Form) -> String {
    let (metre, ending) = match form {
        Form::One => ("metar", "i"),
        Form::OfOne => ("metra", "og"),
        Form::AtOne => ("metru", "om"),
        Form::WithOne => ("metrom", "im"),
        Form::Few => ("metra", "a"),
        Form::Many => ("metara", "ih"),
        Form::All => ("metri", "i"),
        Form::InThem => ("metrima", "im"),
    };
    format!("{prefix}{metre} {adjective}{ending}")
}

/// The last word of a text, in small letters, unless a mark stands behind it.
fn last_word(text: &str) -> String {
    let text = text.trim_end_matches([' ', '\u{A0}']);
    let text =
        text.strip_suffix('.').filter(|rest| ["mil", "tis", "mlrd"].iter().any(|w| rest.ends_with(w))).unwrap_or(text);
    text.rsplit(|c: char| !c.is_alphabetic()).next().unwrap_or("").to_lowercase()
}

/// The unit that `text` begins with, its power and its length: m², km3. A figure for the
/// power counts only in small letters and as a word of its own (not m2.txt, m2a).
fn unit(text: &str) -> Option<(&'static str, char, usize, bool)> {
    UNITS.iter().find_map(|&(sign, prefix)| {
        let length = sign.len();
        let written = text.get(..length)?;
        let mut rest = text[length..].chars();
        let (power, raised) = match rest.next()? {
            '²' => ('2', true),
            '³' => ('3', true),
            c @ ('2' | '3') => (c, false),
            _ => return None,
        };
        if written != sign && !(raised && written.to_lowercase() == sign) {
            return None;
        }
        let (next, after) = (rest.next(), rest.next());
        let ends = match next {
            None => true,
            Some(c) if c.is_alphanumeric() || matches!(c, '_' | '²' | '³' | '⁻') => false,
            Some('.' | '-') if !raised => !after.is_some_and(char::is_alphanumeric),
            Some(_) => true,
        };
        ends.then_some((prefix, power, length + if raised { 2 } else { 1 }, raised))
    })
}

/// The text with its square and cubic metres in words; `cubic` is the adjective of the
/// language without its ending (kubičn, kubn).
pub(super) fn write_out<'a>(text: &'a str, cubic: &str) -> Cow<'a, str> {
    let powers = ["²", "³", "m2", "m3", "м2", "м3"];
    if !powers.iter().any(|power| text.contains(power)) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 32);
    let mut copied = 0;
    for (i, c) in text.char_indices() {
        if i < copied || !matches!(c, 'm' | 'c' | 'd' | 'k' | 'M' | 'C' | 'D' | 'K' | 'м' | 'ц' | 'д' | 'к') {
            continue;
        }
        let Some((prefix, power, length, raised)) = unit(&text[i..]) else { continue };
        let before = &text[copied..i];
        // What stands before it in the whole text, as far as it is written out
        let ahead = format!("{out}{before}");
        let stands = ahead.trim_end_matches([' ', '\u{A0}']);
        let blanks = ahead[stands.len()..].chars().count();
        if ahead.ends_with(|c: char| c.is_alphabetic() || matches!(c, '_' | '-' | '.' | '@' | '#' | '\\')) || blanks > 2
        {
            continue;
        }
        let fraction = stands.ends_with(['½', '¼', '¾', '⅓', '⅔']);
        let whole = stands.trim_end_matches(['½', '¼', '¾', '⅓', '⅔']).trim_end();
        let number_begin = whole.trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')).len();
        let number = whole[number_begin..].trim_start_matches(['.', ',']);
        // (soba A5 m2: the figures of a name)
        let glued = &whole[..whole.len() - number.len()];
        let times =
            glued.strip_suffix('x').is_some_and(|rest| rest.ends_with(|c: char| c.is_ascii_digit() || c == ' '));
        let is_number = number.ends_with(|c: char| c.is_ascii_digit())
            && (times || !glued.ends_with(|c: char| c.is_alphabetic() || c == '_'));
        let price = stands.ends_with('/') && !stands.trim_end_matches('/').is_empty();
        let word = last_word(if is_number { &whole[..number_begin] } else { stands });
        let of_metres = OF.contains(&word.as_str()) || MANY.contains(&word.as_str()) || word == "po";
        if !raised && !is_number && !fraction && !price && !of_metres {
            continue;
        }
        let form = if price {
            Form::AtOne
        } else if is_number {
            counted(number, &word)
        } else if fraction {
            Form::OfOne
        } else {
            uncounted(stands, &word)
        };
        if price {
            out.push_str(before.trim_end_matches([' ', '\u{A0}']).trim_end_matches('/').trim_end());
            out.push_str(" po ");
        } else {
            out.push_str(before);
            if out.ends_with(|c: char| c.is_alphanumeric()) {
                out.push(' ');
            }
        }
        out.push_str(&noun(prefix, if power == '2' { "kvadratn" } else { cubic }, form));
        copied = i + length;
        // 5 m³/h, 3 m³/s
        for (sign, words) in [("/h", " na sat"), ("/s", " na sekundu"), ("/dan", " na dan")] {
            if let Some(rest) = text[copied..].strip_prefix(sign)
                && !rest.starts_with(char::is_alphanumeric)
            {
                out.push_str(words);
                copied += sign.len();
            }
        }
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::write_out;

    #[test]
    fn metres_agree_with_their_number() {
        #[rustfmt::skip]
        let cases = [
            ("Stan ima 65 m².", "Stan ima 65 metara kvadratnih."), ("Stan ima 65 m2.", "Stan ima 65 metara kvadratnih."),
            ("65m2 i 3 km2", "65 metara kvadratnih i 3 kilometra kvadratna"), ("1 m²", "1 metar kvadratni"),
            ("21 m²", "21 metar kvadratni"), ("11 m²", "11 metara kvadratnih"), ("12 m²", "12 metara kvadratnih"),
            ("od 1 m²", "od 1 metra kvadratnog"), ("s 1 m²", "s 1 metrom kvadratnim"), ("na 1 m²", "na 1 metar kvadratni"),
            ("1.200 m²", "1.200 metara kvadratnih"), ("1 200 m²", "1 200 metara kvadratnih"),
            ("31,16 m2", "31,16 metara kvadratnih"), ("2,2 m²", "2,2 metra kvadratna"), ("0,5 m³", "0,5 metara kubičnih"),
            ("1½ m²", "1½ metar kvadratni"), ("½ m²", "½ metra kvadratnog"), ("2½ m²", "2½ metra kvadratna"),
            ("60-70 m²", "60-70 metara kvadratnih"), ("2x3 m²", "2x3 metra kvadratna"),
            ("10 €/m²", "10 € po metru kvadratnom"), ("10 € / m²", "10 € po metru kvadratnom"),
            ("10 €/m2", "10 € po metru kvadratnom"), ("5 kWh/m²", "5 kWh po metru kvadratnom"),
            ("Cijena po m²", "Cijena po metru kvadratnom"), ("cijena m2", "cijena metra kvadratnog"),
            ("svaki m²", "svaki metar kvadratni"), ("svakog m²", "svakog metra kvadratnog"),
            ("u m²", "u metrima kvadratnim"), ("Površina (m²)", "Površina (metri kvadratni)"),
            ("m²", "metar kvadratni"), ("dvije tisuće m²", "dvije tisuće metara kvadratnih"),
            ("5 mil. m²", "5 mil. metara kvadratnih"), ("nekoliko m²", "nekoliko metara kvadratnih"),
            ("10 m³ vode", "10 metara kubičnih vode"), ("5 m³/h", "5 metara kubičnih na sat"),
            ("100 cm², 3 mm²", "100 centimetara kvadratnih, 3 milimetra kvadratna"),
            ("STAN 65 M²", "STAN 65 metara kvadratnih"),
        ];
        for (text, words) in cases {
            assert_eq!(write_out(text, "kubičn"), words, "{text}");
        }
        assert_eq!(write_out("100 км² и 5 м³", "kubn"), "100 kilometara kvadratnih и 5 metara kubnih");
    }

    #[test]
    fn other_words_with_a_figure_stay() {
        for text in [
            "m2.txt",
            "soba-m2",
            "Masa m1 i masa m2",
            "Apple M2",
            "x²",
            "am²",
            "5 m2a",
            "m2",
            "A5m2",
            "65 m",
            "Formula m2 = 5",
            "10 m⁻²",
            "5 m²³",
        ] {
            assert_eq!(write_out(text, "kubičn"), text);
        }
    }
}
