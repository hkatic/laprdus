//! The periods inside a web or e-mail address and a name of several parts
//! (*ivan.horvat@gmail.com*, *www.zagreb.hr*, *hr.wikipedia.org*,
//! *izvjestaj.konacni.docx*) are parts of it, each to be read by name.
//!
//! A glued period stays in its clause only before a file extension or a domain
//! label of up to five letters (`clauses::period_stays_in_word()`), since a screen
//! reader glues sentences together too. So until 2026-12-29 *www.index.hr* had both
//! of its periods and *www.zagreb.hr* the second one alone: the first one ended the
//! sentence, and *ivan.horvat@gmail.com* could not be told from
//! *ivanhorvat@gmail.com* (ISSUES.md I-257). They are written as the one dot leader
//! here, before the numbers are read, which no rule takes for the end of anything
//! and the front ends name as the period.

use super::numbers::DOT_LEADER;
use std::borrow::Cow;

/// What may stand around an address and is no part of it.
fn is_around(c: char) -> bool {
    matches!(
        c,
        '(' | ')'
            | '['
            | ']'
            | '{'
            | '}'
            | '<'
            | '>'
            | '"'
            | '\''
            | '.'
            | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | '…'
            | '„'
            | '“'
            | '”'
            | '«'
            | '»'
            | '‘'
            | '’'
            | '‚'
            | '‹'
            | '›'
    )
}

/// ivan.horvat@gmail.com
fn is_mail(word: &str) -> bool {
    let Some((name, domain)) = word.split_once('@') else { return false };
    let part = |part: &str| {
        !part.is_empty() && part.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | '%'))
    };
    part(name) && part(domain) && domain.contains('.')
}

/// https://www.zagreb.hr/vijesti.html, www.zagreb.hr
fn is_web(word: &str) -> bool {
    let www = word.get(..4).is_some_and(|start| start.eq_ignore_ascii_case("www."));
    www && word.len() > 4 || word.split_once("://").is_some_and(|(scheme, rest)| !scheme.is_empty() && !rest.is_empty())
}

/// hr.wikipedia.org, izvjestaj.konacni.docx: three parts and more of two letters
/// or digits and more, in small letters behind the first, the last one an extension
/// or the end of a domain. Two parts are a file name or two sentences, which
/// `split_clauses()` tells apart; dr.med.vet. and 10.05.do are no names.
fn is_name_of_parts(word: &str) -> bool {
    let parts: Vec<&str> = word.split('.').collect();
    let small = |part: &str| part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_".contains(&b));
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else { return false };
    parts.len() > 2
        && parts.iter().all(|part| part.len() > 1)
        && first.starts_with(|c: char| c.is_ascii_alphabetic())
        && first.get(1..).is_some_and(small)
        && parts[1..].iter().all(|part| small(part))
        && (2..=5).contains(&last.len())
        && last.bytes().any(|b| b.is_ascii_lowercase())
        // red.prof.dr.sc.
        && !parts[..parts.len() - 1].iter().any(|part| super::clauses::is_title(&part.to_lowercase()))
}

/// The address a word is, or has behind a colon: hr.wikipedia.org/wiki/Zagreb,
/// mailto:ivan.horvat@gmail.com, Web:www.zagreb.hr.
fn address(word: &str) -> Option<&str> {
    if is_mail(word) || is_web(word) || word.split('/').next().is_some_and(is_name_of_parts) {
        return Some(word);
    }
    let (_, behind) = word.split_once(':')?;
    if behind.contains('.') { address(behind) } else { None }
}

/// Where the two periods of a range of numbers stand in a word: [0..23], (-180..180). They are
/// read by name; the numbers are words before the clauses are found, and between two words two
/// periods end one (Ne znam..možda).
fn range_periods(word: &str) -> Option<usize> {
    let bytes = word.as_bytes();
    let digit = |k: usize| bytes.get(k).is_some_and(u8::is_ascii_digit);
    let behind = |k: usize| digit(k) || bytes.get(k) == Some(&b'-') && digit(k + 1);
    word.match_indices("..").map(|(at, _)| at).find(|&at| at > 0 && digit(at - 1) && behind(at + 2))
}

/// The text with the periods inside its addresses as one dot leaders; those between
/// two digits (192.168.1.1, 2.0.1) stay the numbers' own.
pub(crate) fn mark_periods(text: &str) -> Cow<'_, str> {
    if !text.contains('.') {
        return Cow::Borrowed(text);
    }
    let mut out = String::new();
    let mut copied = 0;
    let mut begin = 0;
    for piece in text.split_inclusive(char::is_whitespace) {
        let word = piece.trim_end().trim_matches(is_around);
        if word.contains('.')
            && let Some(mut word) = address(word)
        {
            let mut start = begin + (word.as_ptr() as usize - piece.as_ptr() as usize);
            // (.gcov.json.gz: the one before it too)
            if start > begin && text[..start].ends_with('.') && !text[begin..start - 1].contains(['.', '…']) {
                start -= 1;
                word = &text[start..start + 1 + word.len()];
            }
            let bytes = word.as_bytes();
            for (at, _) in word.match_indices('.') {
                let digit = |k: usize| bytes.get(k).is_some_and(u8::is_ascii_digit);
                if !(at > 0 && digit(at - 1) && digit(at + 1)) {
                    out.push_str(&text[copied..start + at]);
                    out.push(DOT_LEADER);
                    copied = start + at + 1;
                }
            }
        } else if let Some(at) = range_periods(piece) {
            out.push_str(&text[copied..begin + at]);
            out.extend([DOT_LEADER; 2]);
            copied = begin + at + 2;
        }
        begin += piece.len();
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_periods_of_an_address_are_its_own() {
        for (text, expected) in [
            ("ivan.horvat@gmail.com", "ivan․horvat@gmail․com"),
            ("Pišite na ana.kovačić@net.hr.", "Pišite na ana․kovačić@net․hr."),
            ("(i.horvat85@pmf.unizg.hr)", "(i․horvat85@pmf․unizg․hr)"),
            ("www.zagreb.hr", "www․zagreb․hr"),
            ("Vidi https://www.facebook.com/ivan.horvat, danas.", "Vidi https://www․facebook․com/ivan․horvat, danas."),
            ("http://192.168.1.1/index.html", "http://192.168.1.1/index․html"),
            ("hr.wikipedia.org i jquery.min.js", "hr․wikipedia․org i jquery․min․js"),
            ("Izvjestaj.konacni.docx", "Izvjestaj․konacni․docx"),
            ("zapiše .gcov.json.gz datoteku", "zapiše ․gcov․json․gz datoteku"),
            ("hr.wikipedia.org/wiki/Zagreb", "hr․wikipedia․org/wiki/Zagreb"),
            ("mailto:ivan.horvat@gmail.com", "mailto:ivan․horvat@gmail․com"),
            ("Web:www.zagreb.hr,", "Web:www․zagreb․hr,"),
            ("dan (0..6), kut [-180..-90]", "dan (0․․6), kut [-180․․-90]"),
        ] {
            assert_eq!(mark_periods(text), expected);
        }
        // One period is for the clauses to judge, and sentences, abbreviations and
        // numbers are no addresses
        for text in [
            "datoteka.txt",
            "Preslušano.Nestajuća poruka.Danas",
            "Stigao je.Otišao je.",
            "dr.med.vet. Ana",
            "red.prof.dr.sc. Ana",
            "u 12:30.Danas",
            "Ne znam..možda, 1...10, a..z",
            "od 10.05.do 15.05.",
            "7.listopada.u 20:03",
            "s.a.r.s. i d.o.o.",
            "u 8.30, 192.168.1.1, 2.0.1",
            "Cijena @ 5.50",
            "@ivan.",
            "...",
            "www.",
        ] {
            assert!(matches!(mark_periods(text), Cow::Borrowed(_)), "{text}: {}", mark_periods(text));
        }
    }
}
