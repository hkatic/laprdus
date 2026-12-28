//! Centuries in Roman numerals: u XIX. stoljeću is u 19. stoljeću (ISSUES.md I-218).

use super::scan::latin;
use std::borrow::Cow;

/// How a language writes its centuries.
pub(crate) struct Centuries {
    /// Whether a word, in small Latin letters, is the noun: stoljeće, vek.
    pub is_noun: fn(&str) -> bool,
    /// The abbreviations of the noun, which have their period: st.
    pub abbreviations: &'static [&'static str],
    /// What joins two numerals: XVIII. i XIX. stoljeće.
    pub joining: &'static [&'static str],
    /// The prepositions of a passage from one century to the next (iz XIX. u XX. stoljeće):
    /// what stands before the first and what before the second.
    pub passage: [&'static [&'static str]; 2],
    /// Whether the numeral may stand without a period: XX век, but Slovenian V stoletju.
    pub without_period: bool,
}

/// A Roman numeral that a century may follow.
struct Numeral {
    begin: usize,
    end: usize,
    value: usize,
    /// Its period, or the dash or slash that stands for it (XVI–XVII. st.).
    period: bool,
    dash: bool,
    /// A word stands before it in the sentence.
    inside: bool,
    from: bool,
}

/// The most words behind a conjunction before the next numeral: i u prvoj polovici XX.
const WORDS_BETWEEN: usize = 5;

/// The number of a Roman numeral up to 39, also with the Cyrillic letters that look like
/// the Latin ones (a Serbian keyboard has no X).
fn value(word: &str) -> Option<usize> {
    const ONES: [&str; 10] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    if word.len() > 14 || !word.starts_with(['I', 'V', 'X', 'Х', 'І']) {
        return None;
    }
    let word = word.replace('Х', "X").replace('І', "I");
    let ones = word.trim_start_matches('X');
    let tens = word.len() - ones.len();
    let ones = ONES.iter().position(|&letters| letters == ones)?;
    (tens <= 3).then_some(tens * 10 + ones).filter(|&value| value > 0)
}

/// Writes the Roman numerals of centuries as numbers with a period, so that the numerals'
/// grammar reads them: XVIII. i XIX. stoljeće is 18. i 19. stoljeće. Any other Roman
/// numeral stays as it is.
///
/// Without its period the numeral I may be the conjunction (I u XX. stoljeću), and VI the
/// pronoun in a text of capitals: I counts only inside a sentence, and both only before a
/// noun in small letters.
pub(crate) fn centuries<'a>(text: &'a str, language: &Centuries) -> Cow<'a, str> {
    let mut found: Vec<Numeral> = Vec::new();
    // The numerals whose noun has not come yet, and the words since the last of them
    let mut waiting: Vec<Numeral> = Vec::new();
    let mut words = 0;
    let mut previous = "";
    let mut end = 0;
    let mut rest = text;
    while let Some(at) = rest.find(char::is_alphanumeric) {
        let begin = text.len() - rest.len() + at;
        let word = &text[begin..];
        let word = &word[..word.find(|c: char| !c.is_alphanumeric()).unwrap_or(word.len())];
        let mut gap = &text[end..begin];
        end = begin + word.len();
        rest = &text[end..];

        let behind = words == 0 && !waiting.is_empty();
        if behind && let Some(after) = gap.strip_prefix('.') {
            gap = after;
            waiting.last_mut().unwrap().period = true;
        }
        let blank = gap.chars().all(|c| matches!(c, ' ' | '\t'));
        let numeral = value(word);
        let noun = if waiting.is_empty() { String::new() } else { small_latin(word) };
        if behind && blank && is_century(&noun, word, rest, language) {
            let small = word.starts_with(char::is_lowercase);
            let last = waiting.last_mut().unwrap();
            if last.period || language.without_period && counts_without_period(last, small) {
                last.period = true;
                found.extend(waiting.drain(..).filter(|numeral| {
                    numeral.period || numeral.dash || language.without_period && counts_without_period(numeral, small)
                }));
            }
            waiting.clear();
        } else if let Some(value) = numeral {
            let dash = behind && matches!(gap.trim_matches([' ', '\t']), "-" | "\u{2011}" | "\u{2013}" | "/");
            let listed = behind && gap.trim_end() == ",";
            if dash && let Some(last) = waiting.last_mut() {
                last.dash = true;
            }
            if !(dash || listed || words > 0 && blank) {
                waiting.clear();
            }
            let inside = blank && !previous.is_empty();
            let from = blank && language.passage[0].contains(&small_latin(previous).as_str());
            waiting.push(Numeral { begin, end, value, period: false, dash: false, inside, from });
            words = 0;
        } else if behind {
            let joins = language.joining.contains(&noun.as_str())
                || waiting.last().is_some_and(|numeral| numeral.from) && language.passage[1].contains(&noun.as_str());
            if blank && joins { words = 1 } else { waiting.clear() }
        } else if !waiting.is_empty() {
            words += 1;
            if !blank || words > WORDS_BETWEEN {
                waiting.clear();
            }
        }
        if waiting.is_empty() {
            words = 0;
        }
        previous = word;
    }
    if found.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for numeral in &found {
        out.push_str(&text[copied..numeral.begin]);
        out.push_str(&numeral.value.to_string());
        out.push('.');
        copied = numeral.end + usize::from(text[numeral.end..].starts_with('.'));
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

fn small_latin(word: &str) -> String {
    latin(&word.to_lowercase())
}

/// Whether a word behind a numeral is the noun: in small letters or in capitals throughout,
/// since one with a capital begins a sentence (Napoleon I. Stoljeće poslije ...). Behind
/// an abbreviation a number is the paragraph of a law (Glava II. st. 3).
fn is_century(noun: &str, word: &str, rest: &str, language: &Centuries) -> bool {
    let mut letters = word.chars();
    if letters.next().is_some_and(char::is_uppercase) && letters.any(char::is_lowercase) {
        return false;
    }
    if !language.abbreviations.contains(&noun) {
        return (language.is_noun)(noun);
    }
    let number = |after: &str| after.trim_start().starts_with(|c: char| c.is_ascii_digit());
    rest.strip_prefix('.').is_some_and(|after| !number(after)) && word.starts_with(char::is_lowercase)
}

fn counts_without_period(numeral: &Numeral, small: bool) -> bool {
    match numeral.value {
        1 => numeral.inside && small,
        6 => small,
        _ => true,
    }
}
