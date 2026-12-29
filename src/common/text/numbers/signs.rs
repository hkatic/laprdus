//! Signs that say how much, in words before the numbers are read: ½, m², CO₂, 5 µg, 20 ℃.
//!
//! None of them had a reading in running text, so they were passed over and the amount was
//! another one: *Dodaj 1½ kg* was *jedan kg*, *5 µg* sounded as five grams, *65 m²* as
//! sixty-five metres, and *CO₂* was *co* (ISSUES.md I-275). A screen reader that names a sign
//! itself, as NVDA does, never sends it.

use std::borrow::Cow;

/// The words of a language for them.
pub(crate) struct SignWords {
    /// The signs of fractions, each with its words before a noun: ½ šalice is pola šalice.
    pub fractions: [(char, &'static str); 5],
    /// What joins a fraction to the number before it, and a half there: 1½ is 1 i pol.
    pub and: &'static str,
    pub half: &'static str,
    /// Behind x² and x³.
    pub squared: &'static str,
    pub cubed: &'static str,
    /// The noun of ‰ behind 1, 2, 3 and 4, any other number, and a decimal.
    pub per_mille: [&'static str; 5],
}

const SUPERSCRIPTS: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
const SUBSCRIPTS: &str = "₀₁₂₃₄₅₆₇₈₉";

/// The digits a run of small ones at the beginning of `text` stands for, and its length.
fn small_digits(text: &str, digits: &str) -> (String, usize) {
    let mut out = String::new();
    let mut length = 0;
    for c in text.chars() {
        let Some(digit) = digits.chars().position(|known| known == c) else { break };
        out.push(char::from(b'0' + digit as u8));
        length += c.len_utf8();
    }
    (out, length)
}

/// The word that `text` ends with.
fn last_word(text: &str) -> &str {
    text.rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("")
}

/// The number that `text` ends with, with its decimals.
fn last_number(text: &str) -> &str {
    let begin = text.trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')).len();
    text[begin..].trim_start_matches(['.', ','])
}

/// The text with its signs in words.
pub(super) fn write_out<'a>(text: &'a str, words: &SignWords) -> Cow<'a, str> {
    let is_sign = |c: char| {
        !c.is_ascii()
            && (matches!(c, 'µ' | 'μ' | '℃' | '℉' | 'º' | '×' | '‰' | '⁻')
                || words.fractions.iter().any(|&(sign, _)| sign == c)
                || SUPERSCRIPTS.contains(c)
                || SUBSCRIPTS.contains(c))
    };
    if !text.contains(is_sign) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let behind = &rest[c.len_utf8()..];
        if !is_sign(c) {
            out.push(c);
            rest = behind;
            continue;
        }
        let next = behind.chars().next();
        let of_word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let mut length = c.len_utf8();
        let stands = out.trim_end_matches(' ');
        let digit_before = stands.ends_with(|c: char| c.is_ascii_digit());
        let blanks = out.len() - stands.len();
        if let Some(&(_, fraction)) = words.fractions.iter().find(|&&(sign, _)| sign == c) {
            // 1½, 1 ½; not of a date or a decimal
            let whole = digit_before && blanks <= 1 && !last_number(stands).contains(['.', ',']);
            if out.ends_with(char::is_alphabetic) {
                // (MoÅ¾da: a letter of a text in the wrong code page)
                out.push(c);
            } else if whole {
                out.truncate(stands.len());
                let fraction = if c == '½' { words.half } else { fraction };
                out.push_str(&format!(" {} {fraction}", words.and));
            } else {
                if of_word(out.chars().next_back()) {
                    out.push(' ');
                }
                out.push_str(fraction);
            }
            if of_word(next) {
                out.push(' ');
            }
        } else if c == '⁻' {
            // 10⁻⁶, s⁻¹
            let (digits, small) = small_digits(behind, SUPERSCRIPTS);
            if small > 0 && blanks == 0 && of_word(out.chars().next_back()) {
                length += small;
                out.push_str(&format!(" na minus {digits}"));
                if of_word(rest[length..].chars().next()) {
                    out.push(' ');
                }
            } else {
                out.push(c);
            }
        } else if SUPERSCRIPTS.contains(c) {
            let digits;
            (digits, length) = small_digits(rest, SUPERSCRIPTS);
            let word = last_word(&out).trim_start_matches(|c: char| c.is_ascii_digit());
            // A power behind a number, a letter or a unit of length; the figure of a
            // footnote behind any other word says nothing
            let letters = !word.is_empty() && word.chars().all(char::is_alphabetic);
            let letter = letters
                && (word.chars().count() == 1 || ["mm", "cm", "dm", "km", "мм", "цм", "дм", "км"].contains(&word));
            // od 8⁰⁰ do 16⁰⁰ sati, u 19³⁰: minutes, as 8:00; 2³⁰ and 10¹⁵ are powers, but
            // before the word of a time
            let hour = last_number(&out);
            let clock = (1..=2).contains(&hour.len())
                && hour.parse::<u8>().is_ok_and(|hour| hour <= 24)
                && digits.len() == 2
                && digits.as_str() < "60"
                && digits.ends_with(['0', '5']);
            let after = rest[length..].trim_start();
            let timed = digits.starts_with('0') || ["h", "sat", "ur"].iter().any(|word| after.starts_with(word));
            // (2021¹: a footnote's; nothing is raised to the first power)
            if blanks == 0 && clock && (timed || !["2", "10"].contains(&hour)) {
                out.push_str(&format!(":{digits}"));
            } else if blanks == 0 && digits != "1" && (digit_before || letter) {
                out.push_str(&match digits.as_str() {
                    "2" => format!(" {}", words.squared),
                    "3" => format!(" {}", words.cubed),
                    _ => format!(" na {digits}"),
                });
                let behind = &rest[length..];
                if of_word(behind.chars().next()) {
                    out.push(' ');
                }
            } else {
                out.push_str(&rest[..length]);
            }
        } else if SUBSCRIPTS.contains(c) {
            // CO₂, H₂O, x₁
            let digits;
            (digits, length) = small_digits(rest, SUBSCRIPTS);
            out.push_str(if of_word(out.chars().next_back()) { &digits } else { &rest[..length] });
        } else if matches!(c, 'µ' | 'μ') {
            // 5 µg, 50 µm; not a letter of a Greek word
            let unit: String = behind.chars().take_while(|c| c.is_alphabetic()).collect();
            if !of_word(out.chars().next_back().filter(|c| !c.is_ascii_digit()))
                && ["g", "m", "l", "L", "s", "A", "V", "W", "F", "H", "mol", "Sv"].contains(&unit.as_str())
            {
                if digit_before && blanks == 0 {
                    out.push(' ');
                }
                out.push_str("mikro ");
            } else {
                out.push(c);
            }
        } else if matches!(c, '℃' | '℉') {
            out.push_str(if c == '℃' { "°C" } else { "°F" });
        } else if c == 'º' {
            // 20 ºC: the raised o of a keyboard
            out.push(if digit_before && matches!(next, Some('C' | 'F')) { '°' } else { c });
        } else if c == '×' {
            // 2 × 3 as 2×3, which is dva puta tri
            let right = behind.trim_start_matches(' ');
            if digit_before
                && blanks == 1
                && behind.len() - right.len() == 1
                && right.starts_with(|c: char| c.is_ascii_digit())
            {
                out.truncate(stands.len());
                length += 1;
            }
            out.push(c);
        } else {
            let number = last_number(stands);
            let noun = match number.bytes().rev().take(2).collect::<Vec<_>>()[..] {
                _ if number.is_empty() => 3,
                _ if number.contains(',') => 4,
                [_, b'1'] => 3,
                [b'1', ..] => 0,
                [b'2', ..] => 1,
                [b'3' | b'4', ..] => 2,
                _ => 3,
            };
            if of_word(out.chars().next_back()) {
                out.push(' ');
            }
            out.push_str(words.per_mille[noun]);
        }
        rest = &rest[length..];
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use crate::language::Language::{Bosnian, Croatian, Serbian, Slovenian};
    use crate::text::numbers::NumberReader;

    #[test]
    fn signs_of_amounts_are_said() {
        for (language, text, words) in [
            (Croatian, "Dodaj ½ žlice i 1½ kg", "Dodaj pola žlice i jedan i pol kg"),
            (Croatian, "1 ½ šalica", "jedna i pol šalica"),
            (Croatian, "¾ sata, ¼ litre", "tri četvrt sata, četvrt litre"),
            (Croatian, "stan od 65 m²", "stan od šezdeset pet m na kvadrat"),
            (Croatian, "10 m³, x², 5², 10⁶", "deset m na treću, x na kvadrat, pet na kvadrat, deset na šest"),
            (Croatian, "65m², 100 cm²", "šezdeset pet m na kvadrat, sto cm na kvadrat"),
            (Croatian, "10⁻⁶ i 2³²", "deset na minus šest i dva na trideset dva"),
            (Croatian, "Ukupno 2021¹", "Ukupno dvije tisuće dvadeset jedan ¹"),
            (Croatian, "20 ℃ i 20 ºC", "dvadeset stupnjeva Celzija i dvadeset stupnjeva Celzija"),
            (Serbian, "100 км²", "sto км na kvadrat"),
            (Croatian, "5 µg, 1 μg, 100µA", "pet mikro g, jedan mikro g, sto mikro A"),
            (Croatian, "2 × 3", "dva puta tri"),
            (Croatian, "1 ‰, 2 ‰, 0,5 ‰", "jedan promil, dva promila, nula zarez pet promila"),
            (Serbian, "1½ šolja", "jedna i po šolja"),
            (Serbian, "10 m³", "deset m na treći"),
            (Bosnian, "⅔ šolje", "dvije trećine šolje"),
            (Slovenian, "½ skodelice, 1½ kg", "pol skodelice, ena in pol kg"),
            (Slovenian, "3 ‰, 5 ‰", "trije promili, pet promilov"),
        ] {
            assert_eq!(NumberReader::new(language).convert_numbers(text), words, "{language:?} {text}");
        }
        let croatian = NumberReader::new(Croatian);
        // Raised minutes are those of a clock time
        for (raised, written) in [("od 8⁰⁰ do 16⁰⁰ sati", "od 8:00 do 16:00 sati"), ("u 19³⁰ sati", "u 19:30 sati")]
        {
            assert_eq!(croatian.convert_numbers(raised), croatian.convert_numbers(written), "{raised}");
        }
        assert!(croatian.convert_numbers("CO₂ i H₂O").replace(['\u{FDD0}', '\u{FDD1}'], "").contains("dva"));
        // The figure of a footnote and a letter of a Greek word say nothing about an amount
        for text in ["Prema autoru² to je tako.", "riječ¹ i riječ²", "μέτρο", "Nº"] {
            assert_eq!(croatian.convert_numbers(text), text);
        }
        assert!(!croatian.convert_numbers("MoÅ¾da").contains("četvrt"));
        assert_eq!(croatian.convert_digits("1½ kg"), "jedan i pol kg");
    }
}
