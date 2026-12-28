//! Roman numerals, written as the ordinary numbers before anything reads the numbers, so
//! that the grammar of those reads them: u XIX. stoljeću is u 19. stoljeću (`centuries()`),
//! II. svjetski rat 2. svjetski rat, Rocky II Rocky 2 (`numerals()`; ISSUES.md I-220). Only
//! the ordinal of a ruler is written as a word, Petar II Petrović: it may have no period,
//! and no noun behind it shows its case.

use super::NumberReader;
use super::scan::{Text, latin};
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

/// [`value`] under a name that a variable does not hide.
pub(super) fn value_of(word: &str) -> Option<usize> {
    value(word)
}

/// Writes the Roman numerals of centuries as numbers with a period, so that the numerals'
/// grammar reads them: XVIII. i XIX. stoljeće is 18. i 19. stoljeće. Any other Roman
/// numeral is left to `numerals()`.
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

/// How a language writes the other Roman numerals.
pub(crate) struct Romans {
    /// What joins two numerals: I. i II. svjetski rat.
    pub joining: &'static [&'static str],
    /// Whether a numeral without a period may be an ordinal (Serbian u II svetskom ratu), or
    /// is always a number (Slovenian Clio II).
    pub ordinal_without_period: bool,
    /// The parts of a book or a law, behind which a single letter is a numeral too: Glava V.
    pub is_part: fn(&str) -> bool,
    /// The words that a number behind them names: tip II, faza III.
    pub is_named: fn(&str) -> bool,
    /// The prepositions, which are no name with their capital: U II svetskom ratu.
    pub governs: fn(&str) -> bool,
    /// The beginnings of the words whose number a single letter is even behind a name:
    /// Zagrebu V. gimnazija, but Damir V. uhićen je.
    pub numbered: &'static [&'static str],
    /// The beginnings of adjectives that many write with a capital: II. Svjetski rat.
    pub capital_adjectives: &'static [&'static str],
    /// A ruler's name in any case, by the word before the phrase: its nominative and the
    /// ending of the ordinal.
    pub ruler: fn(&str, &str) -> Option<(&'static str, &'static str)>,
    /// The same for a title: kralja, papi.
    pub title: fn(&str, &str) -> Option<&'static str>,
    /// Names that anybody has, whose I. or V. is mostly the letter of a surname: Ivan V.
    pub everyday: &'static [&'static str],
    /// What a ruler is called behind the number: Karlo V. Habsburški. An adjective also has
    /// the ending of the ordinal (Hermana II. Celjskog), else it is empty (Njegoš).
    pub byname: fn(&str) -> Option<&'static str>,
    /// The beginnings of the names of dynasties and the like, which nobody has as a surname
    /// behind an initial.
    pub dynasties: &'static [&'static str],
    /// The beginnings of the words by which a sentence speaks of rulers: vladao, prijestolje.
    pub royal: &'static [&'static str],
    /// The endings written on to a numeral: XX-og.
    pub written_endings: &'static [&'static str],
    pub ordinal: fn(&NumberReader, &str, &str) -> String,
}

/// What a numeral becomes.
enum Reading {
    /// 2., before a word whose capital is a small letter's when `lowered`.
    Ordinal { lowered: bool },
    /// 2
    Cardinal,
    /// The ordinal of a ruler, by its ending.
    Ruler(&'static str),
}

/// The text in words, for what stands around a numeral.
struct Around<'a> {
    r: &'a NumberReader,
    language: &'a Romans,
    text: &'a str,
    words: Vec<(usize, usize)>,
    /// The letters that are an initial again and again: V. lantana, V. rufidilum.
    initials: Vec<&'a str>,
}

/// Writes the Roman numerals up to 39 as numbers. A single I, V or X is mostly a word or an
/// initial (I. Kant, V. Nazor): it counts before the noun of an ordinal, behind a part of a
/// book and behind a ruler.
pub(crate) fn numerals<'a>(r: &NumberReader, text: &'a str, language: &Romans) -> Cow<'a, str> {
    let mut around = Around { r, language, text, words: words_of(text), initials: Vec::new() };
    around.initials = around.recurring_initials();
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut k = 0;
    while k < around.words.len() {
        let Some(chain) = around.chain(k) else {
            if let Some(edit) = around.numbered_ruler(k) {
                edits.push(edit);
            }
            k += 1;
            continue;
        };
        k = chain[chain.len() - 1] + 1;
        match around.reading(chain[0], chain[chain.len() - 1]) {
            Some(reading) => edits.extend(chain.iter().flat_map(|&at| around.write(at, &reading))),
            // (I. Marko i II. razred have nothing in common)
            None if chain.len() > 1 => {
                for &at in &chain {
                    let reading = around.reading(at, at);
                    edits.extend(reading.into_iter().flat_map(|reading| around.write(at, &reading)));
                }
            }
            None => {}
        }
    }
    if edits.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut copied = 0;
    for (from, to, with) in &edits {
        out.push_str(&text[copied..*from]);
        out.push_str(with);
        copied = *to;
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

fn words_of(text: &str) -> Vec<(usize, usize)> {
    let mut words = Vec::new();
    let mut end = 0;
    while let Some(at) = text[end..].find(char::is_alphanumeric) {
        let begin = end + at;
        end = text[begin..].find(|c: char| !c.is_alphanumeric()).map_or(text.len(), |at| begin + at);
        words.push((begin, end));
    }
    words
}

fn is_blank(gap: &str) -> bool {
    !gap.is_empty() && gap.chars().all(|c| matches!(c, ' ' | '\t'))
}

fn is_capital(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
}

impl<'a> Around<'a> {
    fn word(&self, k: usize) -> &'a str {
        let (begin, end) = self.words[k];
        &self.text[begin..end]
    }

    fn small(&self, k: usize) -> String {
        small_latin(self.word(k))
    }

    /// What stands behind the word `k`, up to the next one.
    fn behind(&self, k: usize) -> &'a str {
        let end = self.words.get(k + 1).map_or(self.text.len(), |&(begin, _)| begin);
        &self.text[self.words[k].1..end]
    }

    fn has_period(&self, k: usize) -> bool {
        self.behind(k).starts_with('.') && !self.behind(k).starts_with("..")
    }

    /// What stands behind the numeral `k` and its period.
    fn behind_numeral(&self, k: usize) -> &'a str {
        let gap = self.behind(k);
        if self.has_period(k) { &gap[1..] } else { gap }
    }

    /// The word before `k` in its phrase.
    fn before(&self, k: usize) -> Option<usize> {
        k.checked_sub(1).filter(|&k| is_blank(self.behind(k)))
    }

    /// The word behind the numeral `k` in its phrase.
    fn after(&self, k: usize) -> Option<usize> {
        let gap = self.behind_numeral(k);
        // (II.razred, but not I.G.)
        let written_on = gap.is_empty() && self.has_period(k);
        let next = Some(k + 1).filter(|&next| next < self.words.len() && (is_blank(gap) || written_on))?;
        let small = self.word(next).starts_with(char::is_lowercase) && self.word(next).chars().count() > 1;
        (!written_on || small).then_some(next)
    }

    /// The Roman numeral `k`, unless something is written on to it that makes it a part of a
    /// longer word: V-Ships, XXII/7, I.G., d'X. `joined`: another numeral stands before it.
    fn numeral(&self, k: usize, joined: bool) -> Option<usize> {
        let value = value(self.word(k))?;
        let before = self.text[..self.words[k].0].chars().next_back();
        let set_off = |c: char| c.is_whitespace() || "([{\"„“”»«‚‘,;:–—…•*".contains(c);
        if !(joined || before.is_none_or(set_off)) {
            return None;
        }
        // (the group N. A. Š. I., the suspect J. V.)
        let initials = k.checked_sub(1).is_some_and(|before| {
            let letter = self.word(before);
            letter.chars().count() == 1 && is_capital(letter) && value_of(letter).is_none() && self.has_period(before)
        });
        if initials && self.word(k).chars().count() == 1 {
            return None;
        }
        let gap = self.behind_numeral(k);
        let next = self.words.get(k + 1).map(|_| self.word(k + 1));
        let free = match gap.chars().next() {
            None if next.is_none() => true,
            None => self.has_period(k) && self.after(k).is_some(),
            Some(c @ ('-' | '\u{2011}' | '/')) if gap.len() == c.len_utf8() => {
                next.is_some_and(|next| value_of(next).is_some()) || self.written_ending(k)
            }
            Some(c) => c.is_whitespace() || ".,;:!?)]}\"„“”»«‘’–—…-/*".contains(c),
        };
        free.then_some(value)
    }

    /// Whether the ending of an ordinal is written on to `k`: XX-og.
    fn written_ending(&self, k: usize) -> bool {
        matches!(self.behind(k), "-" | "\u{2011}")
            && self.words.get(k + 1).is_some()
            && self.word(k).len() > 1
            && self.language.written_endings.contains(&self.small(k + 1).as_str())
            && self.word(k + 1).starts_with(char::is_lowercase)
    }

    /// The numerals that stand together from `k` on: I. i II., I–IV, I, II i III.
    fn chain(&self, k: usize) -> Option<Vec<usize>> {
        self.numeral(k, false)?;
        let mut chain = vec![k];
        loop {
            let last = chain[chain.len() - 1];
            let gap = self.behind_numeral(last);
            let next = if last + 1 >= self.words.len() || self.written_ending(last) {
                break;
            } else if matches!(gap.trim_matches([' ', '\t']), "-" | "\u{2011}" | "–" | "/" | ",") {
                last + 1
            } else if is_blank(gap)
                && last + 2 < self.words.len()
                && is_blank(self.behind(last + 1))
                && self.language.joining.contains(&self.small(last + 1).as_str())
                && self.word(last + 1).starts_with(char::is_lowercase)
            {
                last + 2
            } else {
                break;
            };
            if self.numeral(next, true).is_none() || chain.len() >= 16 {
                break;
            }
            chain.push(next);
        }
        Some(chain)
    }

    /// Whether the words around `k` are written in capitals.
    fn in_capitals(&self, k: usize) -> bool {
        let near = k.saturating_sub(5)..(k + 6).min(self.words.len());
        let mut words = near.map(|k| self.word(k)).filter(|word| word.chars().count() > 1 && value(word).is_none());
        let letters = |word: &str| word.chars().all(char::is_alphabetic);
        words.clone().any(letters) && !words.any(|word| word.contains(char::is_lowercase))
    }

    /// Whether the number of the numerals `first` to `last` is an ordinal before the word
    /// behind them: II. svjetski rat, not II. je.
    fn is_counted(&self, first: usize, last: usize) -> bool {
        let Some(value) = value(self.word(last)).or_else(|| self.word(last).parse().ok()) else {
            return false;
        };
        let begin = self.words[first].0;
        let mut from = begin.saturating_sub(120);
        while !self.text.is_char_boundary(from) {
            from -= 1;
        }
        let rest = &self.text[self.words[last].1 + usize::from(self.has_period(last))..];
        let rest = &rest[..rest.char_indices().nth(120).map_or(rest.len(), |(at, _)| at)];
        let number = value.to_string();
        let sentence = format!("{}{number}.{rest}", &self.text[from..begin]);
        let (start, end) = (begin - from, begin - from + number.len());
        let t = Text::new(&sentence);
        let grammar = self.r.grammar;
        !grammar.is_command(t, start, t.skip_spaces(end + 1))
            && !grammar.ordinal_before(self.r, t, start, end, end + 1).is_empty()
    }

    /// What the numerals from `first` to `last` are read as; nothing where they stay.
    fn reading(&self, first: usize, last: usize) -> Option<Reading> {
        let language = self.language;
        let before = self.before(first);
        let name = before.map(|k| self.small(k)).unwrap_or_default();
        let name = name.as_str();
        let single = self.word(last).chars().count() == 1;
        let period = self.has_period(last);
        let capitals = self.in_capitals(first);
        if let Some(ending) = before.and_then(|k| self.ruler_ending(k, first, last)) {
            return Some(Reading::Ruler(ending));
        }
        if self.written_ending(last) {
            return Some(Reading::Cardinal);
        }
        let ordinal = Reading::Ordinal { lowered: false };
        let part = !capitals && (language.is_part)(name);
        let next = self.after(last);
        let word = next.map(|k| self.word(k)).unwrap_or_default();
        if word.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let small = word.starts_with(char::is_lowercase);
        let adjective = !small
            && !capitals
            && next.is_some_and(|k| {
                let word = self.small(k);
                language.capital_adjectives.iter().any(|stem| word.starts_with(stem))
            });
        if period {
            // (V. d. direktora)
            let abbreviation = word.chars().count() == 1 && next.is_some_and(|k| self.behind(k).starts_with('.'));
            return match () {
                () if small && abbreviation => None,
                () if adjective => Some(Reading::Ordinal { lowered: true }),
                () if part || !single => Some(ordinal),
                () if small => {
                    let behind = small_latin(word);
                    let person = before.is_some_and(|k| is_capital(self.word(k)))
                        && !(language.governs)(name)
                        && !language.numbered.iter().any(|stem| behind.starts_with(stem));
                    (!person && self.is_counted(first, last) && !self.initials.contains(&self.word(last)))
                        .then_some(ordinal)
                }
                () => None,
            };
        }
        if part {
            return Some(Reading::Cardinal);
        }
        // XX hromosomi; VI ste rekli (but VI razred)
        let head = before.is_none() && !(small && language.ordinal_without_period && self.is_counted(first, last));
        let pronoun = self.word(last) == "VI" && (capitals || head || word.ends_with("te"));
        if single || pronoun || matches!(self.word(last), "XX" | "XXX" | "ХХ" | "ХХХ") {
            return None;
        }
        if language.ordinal_without_period {
            // (Zadar II ima, ERM II mehanizam: the number of what is named)
            let named = (language.is_named)(name)
                || before.is_some_and(|k| is_capital(self.word(k))) && !(language.governs)(name);
            if adjective && !named {
                return Some(Reading::Ordinal { lowered: true });
            }
            if small && !named && self.is_counted(first, last) {
                return Some(ordinal);
            }
        }
        Some(Reading::Cardinal)
    }

    /// The letters with a period that stand before more than two different words. Found once
    /// for the whole text, which can be long.
    fn recurring_initials(&self) -> Vec<&'a str> {
        let mut behind: Vec<(&'a str, Vec<&'a str>)> = Vec::new();
        for k in 0..self.words.len() {
            let letter = self.word(k);
            if value_of(letter).is_none() || letter.chars().nth(1).is_some() || !self.has_period(k) {
                continue;
            }
            let Some(next) = self.after(k).map(|next| self.word(next)) else { continue };
            match behind.iter_mut().find(|(known, _)| *known == letter) {
                Some((_, words)) if words.len() < 3 && !words.contains(&next) => words.push(next),
                Some(_) => {}
                None => behind.push((letter, vec![next])),
            }
        }
        behind.into_iter().filter(|(_, words)| words.len() > 2).map(|(letter, _)| letter).collect()
    }

    /// The word before the phrase that the name `k` ends, over names and titles: o papi
    /// Ivanu Pavlu.
    fn governor(&self, k: usize) -> String {
        let mut at = k;
        while let Some(before) = self.before(at) {
            let word = self.small(before);
            let of_the_name = is_capital(self.word(before)) && !(self.language.governs)(&word);
            if !of_the_name && (self.language.title)(&word, "").is_none() {
                return word;
            }
            at = before;
        }
        String::new()
    }

    /// The title before the name `k` (kralj Karlo, papa Ivan Pavao).
    fn title(&self, k: usize, governor: &str) -> Option<&'static str> {
        let mut at = k;
        for _ in 0..2 {
            at = self.before(at)?;
            if let Some(ending) = (self.language.title)(&self.small(at), governor) {
                return Some(ending);
            }
        }
        None
    }

    /// The ending of the ordinal behind the ruler whose name ends with the word `name`; the
    /// numerals are `first` to `last`.
    fn ruler_ending(&self, name: usize, first: usize, last: usize) -> Option<&'static str> {
        let language = self.language;
        if !is_capital(self.word(name)) {
            return None;
        }
        let single = self.word(first).chars().count() == 1 && first == last;
        let period = self.has_period(last);
        let governor = self.governor(name);
        let title = self.title(name, &governor);
        let next = self.after(last);
        let word = next.map(|k| self.small(k)).unwrap_or_default();
        // (PETAR I MARKO, Karel V Ljubljani)
        if single && !period && (self.in_capitals(first) || !language.ordinal_without_period) {
            return None;
        }
        if let Some((nominative, ending)) = (language.ruler)(&self.small(name), &governor) {
            let before = self.before(name).map(|k| self.small(k));
            let two_names = before.is_some_and(|before| (language.ruler)(&before, "").is_some());
            // (Ivan V. (34) je uhićen, Ivan V. Petrović)
            let dynasty = |k: Option<usize>| {
                k.filter(|&k| k < self.words.len() && is_capital(self.word(k)))
                    .map(|k| self.small(k))
                    .is_some_and(|word| language.dynasties.iter().any(|stem| word.starts_with(stem)))
            };
            // (Karlo V. Habsburški, Filipu V. Španjolskom, Nikola I. Petrović Njegoš)
            let called = dynasty(next)
                || dynasty(next.map(|next| next + 1))
                || next.is_some_and(|k| {
                    let agrees = |byname: &str| byname.eq_ignore_ascii_case(ending);
                    is_capital(self.word(k)) && (language.byname)(&word).is_some_and(agrees)
                });
            let known = title.is_some() || two_names || called || self.is_royal(name);
            let initial = single && period && language.everyday.contains(&nominative) && !known;
            let surname =
                next.is_some_and(|k| is_capital(self.word(k))) && word.ends_with("ić") && !(title.is_some() || called);
            return (!initial && !(single && period && surname)).then_some(ending);
        }
        if title.is_some() {
            return title;
        }
        // Hermana II. Celjskog
        let called = next.filter(|&k| is_capital(self.word(k)) && !single && !self.in_capitals(first));
        if let Some(ending) = called.and_then(|_| (language.byname)(&word)).filter(|ending| !ending.is_empty()) {
            return Some(ending);
        }
        // A name that is not in the list: Antioh IV. (vladao do 164.), Ramzes III., faraon
        let gap = self.behind_numeral(last).trim_start();
        let sentence_goes_on = gap.starts_with(['(', ',']) || next.is_some_and(|_| !self.is_counted(first, last));
        let small = next.is_none_or(|k| self.word(k).starts_with(char::is_lowercase));
        let name = self.word(name);
        let foreign = period
            && !single
            && sentence_goes_on
            && small
            && !(language.is_named)(&small_latin(name))
            && !(language.governs)(&small_latin(name))
            && name.chars().skip(1).all(char::is_lowercase)
            && name.chars().count() > 3
            && !name.ends_with(['a', 'e', 'i', 'o', 'u', 'а', 'е', 'и', 'о', 'у']);
        foreign.then_some("i")
    }

    /// Whether what stands around the name `name` speaks of rulers: Petar I. bio je kralj, Luja
    /// XIV. i Filipa V., Karlo I. (1600. - 1649.).
    fn is_royal(&self, name: usize) -> bool {
        let near = name.saturating_sub(40)..(name + 40).min(self.words.len());
        near.clone().any(|k| {
            let word = self.small(k);
            let year = word.len() == 4 && word.parse().is_ok_and(|year: usize| (500..1900).contains(&year));
            let numbered = self.word(k).len() > 1
                && value_of(self.word(k)).is_some()
                && self.before(k).is_some_and(|k| (self.language.ruler)(&self.small(k), "").is_some());
            year || numbered
                || (self.language.title)(&word, "").is_some()
                || self.language.royal.iter().any(|stem| word.starts_with(stem))
        })
    }

    /// A ruler with an ordinary number, where no small letter follows that shows the ordinal:
    /// Posjet Ivana Pavla 2. Hrvatskoj, O Ivanu Pavlu 2. pišu.
    fn numbered_ruler(&self, k: usize) -> Option<(usize, usize, String)> {
        let digits = self.word(k);
        let number: usize = digits.parse().ok().filter(|_| digits.len() <= 2)?;
        let name = self.before(k)?;
        if !self.has_period(k) || !(1..=30).contains(&number) || !is_capital(self.word(name)) {
            return None;
        }
        // (1. Luj 2. Henrik 3. Karlo)
        if name.checked_sub(1).is_some_and(|k| self.word(k).starts_with(|c: char| c.is_ascii_digit())) {
            return None;
        }
        let governor = self.governor(name);
        let (nominative, ending) = (self.language.ruler)(&self.small(name), &governor)?;
        let two_names =
            self.before(name).is_some_and(|before| (self.language.ruler)(&self.small(before), "").is_some());
        let titled = self.title(name, &governor).is_some() || two_names;
        if self.language.everyday.contains(&nominative) && !titled {
            return None;
        }
        if let Some(next) = self.after(k) {
            let word = self.word(next);
            // 1. Luj 2. Henrik 3. Karlo; kralj Petar 12. i 13. svibnja
            let list = self.has_period(next) && next + 1 < self.words.len()
                || self.words.get(next + 1).is_some() && self.word(next + 1).starts_with(|c: char| c.is_ascii_digit());
            let small = word.starts_with(char::is_lowercase);
            let day = self.language.joining.contains(&word) || self.is_counted(k, k);
            if word.starts_with(|c: char| c.is_ascii_digit()) || !small && list || small && (!titled || day) {
                return None;
            }
        } else if !self.behind_numeral(k).is_empty() && self.behind_numeral(k).starts_with(['-', '/', '.']) {
            return None;
        }
        self.write(k, &Reading::Ruler(ending)).into_iter().next()
    }

    /// The change that makes the numeral `k` what it is read as.
    fn write(&self, k: usize, reading: &Reading) -> Vec<(usize, usize, String)> {
        let Some(value) = value(self.word(k)).or_else(|| self.word(k).parse().ok()) else {
            return Vec::new();
        };
        let (begin, end) = self.words[k];
        let period = usize::from(self.has_period(k));
        let number = value.to_string();
        match reading {
            Reading::Cardinal if period == 0 => vec![(begin, end, number)],
            Reading::Cardinal => vec![(begin, end + 1, number + ".")],
            Reading::Ordinal { lowered } => {
                let mut edits = vec![(begin, end + period, number + ".")];
                if let Some(next) = self.after(k).filter(|&next| *lowered && value_of(self.word(next)).is_none()) {
                    let from = self.words[next].0;
                    let letter = self.text[from..].chars().next().unwrap_or_default();
                    if letter.is_uppercase() {
                        edits.push((from, from + letter.len_utf8(), letter.to_lowercase().collect()));
                    }
                }
                edits
            }
            Reading::Ruler(ending) => {
                let mut words = (self.language.ordinal)(self.r, &number, ending);
                if period == 1 && self.ends_sentence(k, ending) {
                    words.push('.');
                }
                vec![(begin, end + period, words)]
            }
        }
    }

    /// Whether the period of the ruler's number `k` also ends the sentence: at the end of the
    /// text or of a line, and before a capital that is no byname.
    fn ends_sentence(&self, k: usize, ending: &str) -> bool {
        let gap = self.behind_numeral(k);
        let closed = gap.trim_start_matches(['"', '“', '”', '»', '«', ')', ']', '\'', '’']);
        if closed.trim_start_matches([' ', '\t']).starts_with(['\n', '\r']) {
            return true;
        }
        let Some(next) = self.words.get(k + 1).map(|_| self.word(k + 1)) else {
            return closed.trim().is_empty();
        };
        closed.chars().all(char::is_whitespace)
            && is_capital(next)
            && !(self.language.byname)(&small_latin(next))
                .is_some_and(|byname| byname.is_empty() || byname.eq_ignore_ascii_case(ending))
    }
}

/// The nominative and the ending of the ordinal for a name in one of its cases. `names` have
/// their nominative and the stem of the other cases, `cases` the endings of the name and
/// those of the ordinal, and `nominative` is that of the ordinal.
pub(crate) fn declined(
    name: &str,
    names: &'static [(&'static str, &'static str)],
    nominative: &'static str,
    cases: &[(&str, &'static str)],
) -> Option<(&'static str, &'static str)> {
    names.iter().find_map(|&(whole, stem)| {
        if name == whole {
            return Some((whole, nominative));
        }
        let ending = name.strip_prefix(stem)?;
        cases.iter().find(|(case, _)| *case == ending).map(|&(_, ordinal)| (whole, ordinal))
    })
}
