//! The abbreviations that are written out before the numbers and the clauses are read:
//!
//! - br. before a number (Ulica br. 5) and the academic titles dr. sc., mr. sc., dipl. ing.
//!   and their like (the maintainer, 2026-12-29, ISSUES.md I-332);
//! - str. with a number: Otvori str. 7, na str. 5-7, ima 240 str. (the maintainer,
//!   2026-12-30, I-348);
//! - a title or a form of address before a name, in the gender and the case the name and the
//!   words before it show: dr. Horvat, prof. Ana Kos, g. Horvatom, gđa Horvat, crkva sv.
//!   Marka (the maintainer, 2026-12-30, I-336). Not where no name follows: akad. god., i dr.;
//! - those that have one reading: npr., itd., tj., odn., i sl., i dr., cca (the same day).
//!
//! Every other is read as it is written.
//!
//! The same text in `hr`, `sr` and `bs`; what differs is in [`Titles`].

use super::numerals::{Object, is_form_of, object_before};
use crate::text::numbers::scan::{Text, latin, small_value};
use std::borrow::Cow;

/// The words of the titles in which the three languages differ.
pub(super) struct Titles {
    /// doktor znanosti, doktor nauka.
    pub science: &'static str,
    /// The feminine of doktor without its ending: doktoric(a), doktork(a).
    pub woman_doctor: &'static str,
    /// The masculine economist, which declines like a feminine noun where it ends in -a.
    pub economist: &'static str,
    pub woman_economist: &'static str,
    /// The feminines of profesor and docent without their ending: profesoric(a), profesork(a).
    pub woman_professor: &'static str,
    pub woman_docent: &'static str,
    /// izv. prof. and red. prof.: izvanredn(i), redovit(i).
    pub associate: &'static str,
    pub full: &'static str,
    /// npr.
    pub example: &'static str,
    /// str. without its ending: stranic(a), stran(a).
    pub page: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Nominative,
    Genitive,
    Accusative,
    /// (and the dative, which is spelled the same)
    Locative,
    Instrumental,
}

/// Whether a word can be one that is written out, told from its length and the letter it
/// begins with, so that no other word of a text is copied.
fn can_be_written_out(word: &str) -> bool {
    let first = word.chars().next().and_then(|c| c.to_lowercase().next());
    let short = word.len() <= 8 && word.chars().count() <= 4;
    first.is_some_and(|c| short && "bdmpaigvsonctrбдмпаигвсонцтр".contains(c) || word.len() <= 16 && "gг".contains(c))
}

/// The text with br., the titles and the abbreviations of one reading written out.
pub(super) fn write_out<'a>(text: &'a str, titles: &Titles) -> Cow<'a, str> {
    let t = Text::new(text);
    let mut out = String::new();
    let mut copied = 0;
    let mut i = 0;
    // Where the last number of br. ended, and its case: između br. 5 i br. 10
    let mut last: Option<(usize, Case)> = None;
    // The same of str.: na str. 5 i str. 7
    let mut last_page: Option<(usize, Case)> = None;
    while i < t.len() {
        if !t.is_word(i) || t.is_digit(i) {
            i += 1;
            continue;
        }
        let word = t.next_word(i);
        let begin = i;
        i = word.end.max(i + 1);
        if !can_be_written_out(word.word) || !apart(t, begin) {
            continue;
        }
        let first = latin(word.word).to_lowercase();
        let written = match first.as_str() {
            "br" => number_sign(t, begin, word.end, last).map(|(from, to, word, case)| {
                last = Some((t.digits_end(t.skip_spaces(to)), case));
                (from, to, word)
            }),
            "str" => page(t, begin, word.end, last_page, titles).map(|(from, to, word, case)| {
                last_page = Some((t.digits_end(t.skip_spaces(to)), case));
                (from, to, word)
            }),
            "dr" | "mr" | "dipl" => title(t, begin, word.end, &first, titles)
                .map(|(to, words)| (begin, to, words))
                .or_else(|| before_a_name(t, begin, word.end, &first, titles)),
            _ => before_a_name(t, begin, word.end, &first, titles),
        }
        .or_else(|| of_one_reading(t, begin, word.end, &first, titles));
        let Some((from, to, words)) = written.filter(|&(from, ..)| from >= copied) else { continue };
        out.push_str(t.str(copied, from));
        if from > 0 && t.at(from - 1) == b'.' && !out.ends_with(' ') {
            out.push(' '); // kč.br. 123
        }
        push_like(&mut out, t.str(from, word.end), &words);
        if t.is_word(to) {
            out.push(' '); // br.5, dr.sc.Ana
        }
        copied = to;
        i = to.max(i);
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(t.str(copied, t.len()));
    Cow::Owned(out)
}

/// Whether a word that begins at `begin` stands apart from what is before it: no part of
/// HR-BR or a/br.
fn apart(t: Text, begin: usize) -> bool {
    begin == 0
        || matches!(t.at(begin - 1), b' ' | b'\t' | b'\n' | b'\r' | b'.' | b'(' | b'[' | b'"' | b',' | b':')
        || t.is_quotation(begin - 1)
        || t.str(0, begin).ends_with(['„', '“', '»', '«', '–', '\u{a0}'])
}

/// `words` with the capitals of the abbreviation they stand for.
fn push_like(out: &mut String, written: &str, words: &str) {
    let mut letters = written.chars().filter(|c| c.is_alphabetic());
    let capital = letters.next().is_some_and(char::is_uppercase);
    if capital && letters.clone().next().is_some() && letters.all(char::is_uppercase) {
        out.push_str(&words.to_uppercase());
    } else if capital {
        let mut rest = words.chars();
        out.extend(rest.next().into_iter().flat_map(char::to_uppercase));
        out.push_str(rest.as_str());
    } else {
        out.push_str(words);
    }
}

/// br. before a number as the noun, in the case of the preposition before it: u br. 5 is u
/// broju 5, pod br. 5 pod brojem 5; r. br. 5 is redni broj 5. What it takes the place of,
/// the word and its case. In small letters it needs no period: a screen reader makes br 5 of
/// br.5. (BR 52 is a name.)
fn number_sign(t: Text, begin: usize, end: usize, last: Option<(usize, Case)>) -> Option<(usize, usize, String, Case)> {
    let stop = match t.at(end) {
        b'.' => end + 1,
        b' ' if t.lowercase_at(begin) && t.is_digit(end + 1) => end,
        _ => return None,
    };
    if !t.is_digit(t.skip_spaces(stop)) {
        return None;
    }
    let mut from = begin;
    let mut adjective = "";
    let mark = t.blanks_begin(begin);
    if mark > 0 && !t.is_item_end(mark) {
        let ordinal = t.prev_word(if t.at(mark - 1) == b'.' { mark - 1 } else { mark });
        if ["r", "red"].contains(&latin(&ordinal.word).as_str()) && apart(t, ordinal.begin) {
            from = ordinal.begin;
            adjective = "redn";
        }
    }
    let before = t.prev_word(from);
    let preposition = latin(&before.word).to_lowercase();
    let case = match last {
        Some((stop, case)) if ["i", "ili", "te", "a"].contains(&preposition.as_str()) && before.ahead == stop => case,
        // Nazovite na br. 112, but Živi na br. 5
        _ if preposition == "na" => {
            #[rustfmt::skip]
            const CALLS: &[&str] = &[
                "zov", "nazov", "pozov", "zvat", "nazva", "pozva", "jav", "pošalj", "pošal", "šalj", "poslat", "sms",
                "poruk", "uplat", "telefon", "obrat",
            ];
            let digit = t.at(t.skip_spaces(stop));
            let earlier = t.prev_word(before.ahead);
            let word = latin(&earlier.word).to_lowercase();
            let farther = latin(&t.prev_word(earlier.ahead).word).to_lowercase();
            let calls = |word: &str| CALLS.iter().any(|stem| word.starts_with(stem));
            if digit == b'0' || calls(&word) || calls(&farther) { Case::Accusative } else { Case::Locative }
        }
        _ => case_of(&preposition).unwrap_or(Case::Nominative),
    };
    let (adjective_ending, ending) = match case {
        Case::Nominative | Case::Accusative => ("i", ""),
        Case::Genitive => ("og", "a"),
        Case::Locative => ("om", "u"),
        Case::Instrumental => ("im", "em"),
    };
    let word = if adjective.is_empty() {
        format!("broj{ending}")
    } else {
        format!("{adjective}{adjective_ending} broj{ending}")
    };
    Some((from, stop, word, case))
}

/// str. with a number as stranica, in Serbian strana (I-348): Otvori str. 7 is Otvori stranicu 7, na str. 5-7 na
/// stranicama 5-7, ima 240 str. ima 240 stranica, na 7. str. na 7. stranici. What it takes the
/// place of, the word and its case. Without a number it stays as it is (str. suradnik).
fn page(
    t: Text,
    begin: usize,
    end: usize,
    last: Option<(usize, Case)>,
    titles: &Titles,
) -> Option<(usize, usize, String, Case)> {
    let pages = |case: Case, several: bool| format!("{}{}", titles.page, page_ending(case, several));
    let period = t.at(end) == b'.';
    let stop = if period { end + 1 } else { end };
    let behind = t.skip_spaces(stop);
    let mark = t.blanks_begin(begin);
    let before = t.prev_word(begin);
    let apart = t.is_item_end(mark);
    // The ordinal before it, its period behind it: 7. str.
    let ordinal = mark.checked_sub(1).filter(|&at| t.at(at) == b'.' && !apart).and_then(|at| {
        let digits = t.digits_begin(at);
        (digits < at && !t.is_written_on(digits)).then_some((digits, at))
    });
    let of_ordinal = ordinal.filter(|&(digits, at)| {
        at - digits <= 3 && case_of(&latin(&t.prev_word(digits).word).to_lowercase()).is_some()
    });

    let is_named = t.is_digit(behind) && !t.is_item_end(stop) && (period || t.lowercase_at(begin));
    if is_named && of_ordinal.is_none() {
        // sv. 2. str. 45: the number before it is another one's
        if let Some((_, at)) = ordinal.filter(|_| t.lowercase_at(begin)) {
            return Some((at, stop, format!(", {}", pages(Case::Nominative, false)), Case::Nominative));
        }
        // na str. 5 i str. 7, str. 5, str. 7
        let small = latin(&before.word).to_lowercase();
        let joined = last.filter(|&(stop, _)| {
            ["i", "ili", "te", "a"].contains(&small.as_str()) && before.ahead == stop
                || mark == stop + 1 && t.at(stop) == b','
        });
        let case = joined.map_or_else(|| page_case(t, begin, false), |(_, case)| case);
        // (s str. 7 is sa stranice 7)
        let from = if small == "s" && before.end < begin { before.begin } else { begin };
        let with = if from < begin { "sa " } else { "" };
        let word = pages(case, has_more_pages(t, behind, case));
        return Some((from, stop, format!("{with}{word}"), case));
    }

    let goes_on = t.is_word(stop) && !t.is_digit(stop) || matches!(t.at(stop), b'-' | b'_' | b'/' | b'@');
    // (a screen reader can drop the last period: ima 240 str)
    if !(period || ordinal.is_none() && t.lowercase_at(begin)) || goes_on || apart {
        return None;
    }
    let (case, several) = if let Some((digits, at)) = ordinal {
        if at - digits > 3 {
            return None;
        }
        (page_case(t, first_ordinal(t, digits), false), false)
    } else {
        // 240 str., 21 str., 2 str.
        let digits = t.digits_begin(before.end);
        if digits == before.end || digits != before.begin {
            return None;
        }
        let count = t.str(digits, before.end);
        let teen = count.len() > 1 && count.as_bytes()[count.len() - 2] == b'1';
        let case = page_case(t, digits, true);
        match count.as_bytes()[count.len() - 1] {
            b'1' if !teen => (case, false),
            b'2'..=b'4' if !teen => (Case::Nominative, true),
            _ => (Case::Genitive, true),
        }
    };
    // The period ends the sentence too: Knjiga ima 240 str. Nova je.
    let ends =
        behind >= t.len() || matches!(t.at(behind), b'\n' | b'\r') || t.is_letter(behind) && !t.lowercase_at(behind);
    Some((begin, if ends { end } else { stop }, pages(case, several), case))
}

/// The first of the ordinals that share the noun behind the last, which begins at `begin`: na 12.
/// i 13. str.
fn first_ordinal(t: Text, begin: usize) -> usize {
    const LONGEST: usize = 8;
    let mut first = begin;
    for _ in 0..LONGEST {
        let word = t.prev_word(first);
        let joint = if ["i", "ili", "te"].contains(&latin(&word.word).as_str()) {
            word.ahead
        } else {
            let mark = t.blanks_begin(first);
            if mark == 0 || t.at(mark - 1) != b',' {
                break;
            }
            mark - 1
        };
        let Some(period) = joint.checked_sub(1).filter(|&at| t.at(at) == b'.') else { break };
        let digits = t.digits_begin(period);
        if digits == period {
            break;
        }
        first = digits;
    }
    first
}

/// The ending of stranica and of strana.
fn page_ending(case: Case, several: bool) -> &'static str {
    match (case, several) {
        (Case::Nominative, false) | (Case::Genitive, true) => "a",
        (Case::Genitive, false) | (Case::Nominative | Case::Accusative, true) => "e",
        (Case::Accusative, false) => "u",
        (Case::Locative, false) => "i",
        (Case::Instrumental, false) => "om",
        (Case::Locative | Case::Instrumental, true) => "ama",
    }
}

/// Whether more than one page is named from the number at `at` on: str. 5-7, str. 5 i 7,
/// str. 5, 7 i 9; but od str. 5 do 7, str. 7-2 (a page of the seventh part), str. 5, 2010.
fn has_more_pages(t: Text, at: usize, case: Case) -> bool {
    const LONGEST: usize = 12;
    let mut begin = at;
    for listed in 0..LONGEST {
        let end = t.digits_end(begin);
        // (str. 5. do 7.)
        let period = t.at(end) == b'.';
        let link = t.skip_spaces(end + usize::from(period));
        let word = t.next_word(link);
        let number = |at: usize| Some(t.skip_spaces(at)).filter(|&at| t.is_digit(at));
        if let Some(dash) = ["-", "–", "—"].iter().find(|dash| t.has(link, dash)) {
            let Some(right) = number(link + dash.len()) else { return false };
            let (left, right) = (t.str(begin, end), t.str(right, t.digits_end(right)));
            // (str. 145-7)
            return right.len() != left.len() || right > left;
        }
        match latin(word.word).as_str() {
            "do" if word.begin == link => return case != Case::Genitive && number(word.end).is_some(),
            "i" | "te" if word.begin == link => {
                // (str. 5 i 7. poglavlje)
                return number(word.end).is_some_and(|right| {
                    let end = t.digits_end(right);
                    period
                        || t.at(end) != b'.'
                        || !t.next_word(end + 1).lowercase
                        || t.next_word(end + 1).word.is_empty()
                });
            }
            _ => {}
        }
        match number(link + 1).filter(|_| t.at(link) == b',') {
            // (str. 5, 7, 9; str. 5, 2010.)
            Some(next) if small_value(t.str(next, t.digits_end(next))) > small_value(t.str(begin, end)) => begin = next,
            _ => return listed > 1 && !period,
        }
    }
    false
}

/// The case of stranica at `begin`, from the words before it: the preposition (na stranici, but
/// Idi na stranicu), the adjective that agrees with it (na sljedećoj), the verb whose object it
/// is (Otvori i stranicu), what it is a part of (vrh stranice). `counted`: the pages are counted
/// from the number at `begin` on.
fn page_case(t: Text, begin: usize, counted: bool) -> Case {
    #[rustfmt::skip]
    const ADJECTIVES: &[&str] = &[
        "ov", "ist", "cijel", "cel", "čitav", "naveden", "spomenut", "sljedeć", "sledeć", "prethodn", "posljednj",
        "poslednj", "zadnj", "nov", "prv", "dotičn", "tražen", "otvoren", "trenutn", "svak",
    ];
    const BETWEEN: &[&str] = &[
        "i", "samo", "još", "odmah", "sad", "sada", "opet", "ponovno", "ponovo", "molim", "zatim", "prvo", "onda", "pa",
    ];
    // What is done with a page, past the verbs of the numerals
    #[rustfmt::skip]
    const VERBS: &[&str] = &[
        "ispisa/ispiše", "ispisiva/ispisuje", "isprinta", "printa", "skenira", "kopira", "prelista", "preve/prevede",
        "prevodi", "uredi", "umetnu/umetne", "prouči", "ponovi", "pregleda", "pregledava", "provjeri", "proveri",
        "usporedi", "uporedi", "citira", "nave/navede", "učita", "učitava", "prikaziva/prikazuje", "zatvara", "odštampa",
        "tiska", "brisa/briše", "prepisa/prepiše", "nauči", "zalijepi", "zalepi", "istrgnu/istrgne", "izreza/izreže",
        "pretraži", "pretraživa/pretražuje", "premota", "popuni",
    ];
    // Nouns whose genitive a page is
    #[rustfmt::skip]
    const PARTS: &[&str] = &[
        "sadržaj", "sadržaja", "tekst", "teksta", "početak", "početka", "početku", "vrh", "vrha", "vrhu", "dno", "dna",
        "dnu", "sredina", "sredine", "sredini", "ispis", "ispisa", "kopija", "kopije", "kopiju", "preslika", "prijevod",
        "prevod", "naslov", "naslova", "naslovu", "podnožje", "podnožju", "zaglavlje", "zaglavlju", "ostatak", "kraju",
        "polovica", "polovici", "polovina", "polovini", "dio", "deo", "dijelu", "delu", "kraj",
    ];
    let small = |word: &str| latin(word).to_lowercase();
    let mut before = t.prev_word(begin);
    let mut word = small(&before.word);
    if word.is_empty() {
        // v. str. 7, usp. str. 7
        let mark = t.blanks_begin(begin);
        let short = if mark > 0 && t.at(mark - 1) == b'.' { small(&t.prev_word(mark - 1).word) } else { String::new() };
        let see = ["v", "vid", "usp", "gl", "cf"].contains(&short.as_str());
        return if see { Case::Accusative } else { Case::Nominative };
    }
    // (na sljedećoj str. 7, otvori cijelu str. 7)
    const ENDINGS: [(&str, Case); 4] =
        [("e", Case::Genitive), ("u", Case::Accusative), ("oj", Case::Locative), ("om", Case::Instrumental)];
    let agrees = |ending: &str| word.strip_suffix(ending).is_some_and(|stem| ADJECTIVES.contains(&stem));
    if let Some(&(_, case)) = ENDINGS.iter().find(|(ending, _)| !counted && agrees(ending)) {
        return case;
    }
    match word.as_str() {
        "na" if leads_to(t, before.begin) => return Case::Accusative,
        // Text from a page, but a comparison with one, and s 21 stranicom
        "s" | "sa" => {
            const WITH: &[&str] = &["zajedno", "uspore", "upore", "spoj", "povez", "povež", "podudar", "slaž", "slag"];
            let earlier = small(&t.prev_word(before.begin).word);
            let with = counted || WITH.iter().any(|stem| earlier.starts_with(stem));
            return if with { Case::Instrumental } else { Case::Genitive };
        }
        _ => {}
    }
    if let Some(case) = case_of(&word) {
        return case;
    }
    // (Nema str. 7)
    let is_missing = ["nema", "nemam", "nemaš", "nemamo", "nemate", "nemaju"].contains(&word.as_str());
    if is_missing || PARTS.contains(&word.as_str()) {
        return Case::Genitive;
    }
    let mut at = begin;
    for _ in 0..3 {
        if !BETWEEN.contains(&word.as_str()) {
            break;
        }
        at = before.begin;
        before = t.prev_word(at);
        word = small(&before.word);
    }
    // (Knjiga ima 21 str.; U knjizi ima 21 str. is there are)
    let is_object = match object_before(t, at) {
        Object::Counted => true,
        Object::Duration => false,
        Object::Nothing => is_form_of(&word, VERBS),
    };
    if is_object { Case::Accusative } else { Case::Nominative }
}

/// Whether the na that begins at `at` says where to, not where: Idi na, povratak na, poveznica na.
fn leads_to(t: Text, at: usize) -> bool {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "idi", "idite", "idem", "ideš", "ide", "idemo", "idete", "idu", "ići", "išao", "išla", "išli", "ode", "otišao",
        "otišla", "otišli", "link", "linka", "linkovi", "veza", "vezu", "vodi", "vode", "stavi", "stavite", "dodaj",
        "dodajte", "pređi", "pređite",
    ];
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "prijeđ", "prijeć", "pređ", "preć", "prelaz", "prijelaz", "skoč", "skok", "vrati", "vraća", "vrać", "povrat",
        "okren", "otiđ", "otić", "dođ", "doć", "stig", "stić", "klik", "poveznic", "prebac", "premjest", "premest",
        "pomakn", "zalijep", "zalep", "umetn", "postavi", "poziv", "pozov", "ukaz", "ukaž", "odnos", "odnes", "upuć",
        "uput", "osvrn", "osvrt", "kopiraj", "prenes", "ubaci",
    ];
    let mut at = at;
    for _ in 0..4 {
        let mut before = t.prev_word(at);
        // (Kopiraj str. 3 na str. 5)
        if before.word.is_empty() && before.end > 0 && t.at(before.end - 1) == b'.' {
            before = t.prev_word(before.end - 1);
            if latin(&before.word).to_lowercase() != "str" {
                return false;
            }
        }
        let word = latin(&before.word).to_lowercase();
        if word.is_empty() {
            return false;
        }
        if WORDS.contains(&word.as_str()) || STEMS.iter().any(|stem| word.starts_with(stem)) {
            return true;
        }
        at = before.begin;
    }
    false
}

/// The case a preposition governs.
fn case_of(preposition: &str) -> Option<Case> {
    Some(match preposition {
        "od" | "do" | "iz" | "kod" | "bez" | "zbog" | "protiv" | "oko" | "pored" | "između" | "ispred" | "iza"
        | "ispod" | "iznad" | "nakon" | "poslije" | "posle" | "prije" | "pre" | "umjesto" | "umesto" | "osim"
        | "mimo" | "blizu" | "putem" => Case::Genitive,
        "s" | "sa" | "pred" | "pod" | "nad" | "među" => Case::Instrumental,
        "za" | "uz" | "kroz" => Case::Accusative,
        "u" | "na" | "o" | "po" | "pri" | "prema" | "k" | "ka" | "unatoč" | "uprkos" | "zahvaljujući" => {
            Case::Locative
        }
        _ => return None,
    })
}

/// The end of the next part of an abbreviation behind `end`, whose period may be missing:
/// dr. sc., dr.sc., dr sc. (a screen reader drops the period between two letters).
fn next_part(t: Text, end: usize) -> (String, usize) {
    let after = if t.at(end) == b'.' { end + 1 } else { end };
    let part = t.next_word(after);
    if part.word.len() > 8 || part.begin == end {
        return (String::new(), end);
    }
    (latin(part.word).to_lowercase(), part.end)
}

/// The title that begins with `first` in [begin, end), written out: its end and its words.
/// dr. sc. Ana Horvat is doktorica znanosti, s dr. sc. Ivanom Horvatom s doktorom znanosti;
/// what shows neither the case nor the gender is the masculine nominative.
fn title(t: Text, begin: usize, end: usize, first: &str, titles: &Titles) -> Option<(usize, String)> {
    let (second, stop) = next_part(t, end);
    // The noun of a man, of a woman, and what follows it
    let doctor = ("doktor", format!("{}a", titles.woman_doctor));
    let master = ("magistar", "magistra".to_owned());
    let (graduated, (man, woman), field, stop) = match (first, second.as_str()) {
        ("dr", "sc") => (false, doctor, titles.science, stop),
        ("dr", "med") => match next_part(t, stop) {
            (third, stop) if ["dent", "stom"].contains(&third.as_str()) => (false, doctor, "dentalne medicine", stop),
            (third, stop) if third == "vet" => (false, doctor, "veterinarske medicine", stop),
            _ => (false, doctor, "medicine", stop),
        },
        ("mr", "sc") => (false, master, titles.science, stop),
        ("mr", "pharm" | "ph") => (false, master, "farmacije", stop),
        ("dipl", "ing" | "inž" | "inz") => (true, ("inženjer", "inženjerka".to_owned()), "", stop),
        ("dipl", "oec" | "ecc" | "ekon") => (true, (titles.economist, titles.woman_economist.to_owned()), "", stop),
        ("dipl", "iur" | "jur") => (true, ("pravnik", "pravnica".to_owned()), "", stop),
        _ => return None,
    };

    // The name behind the title or, with a comma, before it
    let comma = t.blanks_begin(begin);
    // (but Ana Kos, dr. sc. Ivan Horvat: two people)
    let after = names_after(t, stop);
    let before = if comma > 0 && t.at(comma - 1) == b',' { names_before(t, comma - 1) } else { Vec::new() };
    let behind_name = !before.is_empty() && after.len() < 2;
    let names = if behind_name { before } else { after };
    let (is_woman, shown) = person(&names, behind_name);
    let governed = if behind_name { None } else { case_of(&governor(t, begin)) };
    let case = governed.or(shown).unwrap_or(Case::Nominative);

    let mut words = String::new();
    if graduated {
        words.push_str(&adjective("diplomiran", is_woman, case));
        words.push(' ');
    }
    words.push_str(&noun(if is_woman { &woman } else { man }, case));
    if !field.is_empty() {
        words.push(' ');
        words.push_str(field);
    }
    // The period is the abbreviation's, and ends the sentence behind a name before another
    // one: Ana Horvat, dipl. ing. Radi u Zagrebu.
    let period = t.at(stop) == b'.';
    let next = t.skip_spaces(stop + 1);
    let ends = next >= t.len()
        || matches!(t.at(next), b'\n' | b'\r')
        || (behind_name || names.is_empty()) && t.is_letter(next) && !t.lowercase_at(next);
    Some((if period && !ends { stop + 1 } else { stop }, words))
}

/// An adjective in its case: diplomiran(i), svet(i), izvanredn(i).
fn adjective(stem: &str, is_woman: bool, case: Case) -> String {
    let ending = match (is_woman, case) {
        (false, Case::Nominative) => "i",
        (false, Case::Genitive | Case::Accusative) => "og",
        (false, Case::Locative) => "om",
        (false, Case::Instrumental) => "im",
        (true, Case::Nominative) => "a",
        (true, Case::Genitive) => "e",
        (true, Case::Accusative) => "u",
        (true, Case::Locative) => "oj",
        (true, Case::Instrumental) => "om",
    };
    format!("{stem}{ending}")
}

/// The noun of a person in its case: doktor, doktora; doktorica, doktorice.
fn noun(word: &str, case: Case) -> String {
    if let Some(stem) = word.strip_suffix('a') {
        let ending = match case {
            Case::Nominative => "a",
            Case::Genitive => "e",
            Case::Accusative => "u",
            Case::Locative => "i",
            Case::Instrumental => "om",
        };
        return format!("{stem}{ending}");
    }
    let stem = if word == "magistar" { "magistr" } else { word };
    match case {
        Case::Nominative => word.to_owned(),
        Case::Genitive | Case::Accusative => format!("{stem}a"),
        Case::Locative => format!("{stem}u"),
        Case::Instrumental => format!("{stem}om"),
    }
}

/// A title or a form of address before a name: its beginning, its end and its words.
fn before_a_name(t: Text, begin: usize, end: usize, first: &str, titles: &Titles) -> Option<(usize, usize, String)> {
    // gđa, gđom, gđica, gdin and g-đa have their case themselves, with or without a period
    if let Some(found) = madam_or_sir(t, begin, end, first) {
        return Some(found);
    }
    let period = t.at(end) == b'.';
    // dr Petar and mr Petar, as Serbian writes them; MR and DR alone are other things (DR Kongo)
    let bare = match first {
        "dr" => !t.str(begin, end).chars().all(char::is_uppercase),
        "mr" => t.lowercase_at(begin),
        _ => false,
    };
    // (Mr. Bean is no magistar; G. Orwell has a name of one letter)
    if !(period || bare)
        || first == "g" && !t.lowercase_at(begin)
        || first == "mr" && !t.lowercase_at(begin) && !is_all_caps(t, begin)
    {
        return None;
    }
    let stop = if period { end + 1 } else { end };
    let mark = t.blanks_begin(begin);
    if mark == begin && begin > 0 && t.at(begin - 1) == b'.' {
        // prof.dr. Ana, but izvještaj.doc Ivan
        let glued = latin(&t.prev_word(begin - 1).word).to_lowercase();
        if !TITLES_BEFORE.contains(&glued.as_str()) {
            return None;
        }
    }
    let before = t.prev_word(begin);
    let word = latin(&before.word).to_lowercase();
    if first == "g"
        && (before.word.is_empty() && mark > 0 && t.is_digit(mark - 1)
            || t.is_digit(before.begin)
            || mark > 0 && t.at(mark - 1) == b'.')
    {
        return None; // 5 g. Šećera, 2020. g. Ivan, svj. g. Zemlje
    }
    let next = t.next_word(stop);
    let following = latin(next.word).to_lowercase();
    // doktor medicine, doktor znanosti
    const FIELDS: &[&str] = &["medicine", "znanosti", "nauka", "stomatologije", "veterine", "filozofije", "prava"];
    let of_a_field = first == "dr" && next.lowercase && FIELDS.contains(&following.as_str());

    let after = names_after(t, stop);
    let after_mark = t.at(t.skip_spaces(stop)) == b',';
    // Ana Kos, prof. hrvatskoga jezika; Ana Kos, prof. Radi u školi; but Ivan Kos, prof. Ana Horvat
    let comma = mark > 0 && t.at(mark - 1) == b',';
    let named_before = if comma { names_before(t, mark - 1) } else { Vec::new() };
    let behind_name = (matches!(first, "prof" | "ing" | "inž" | "inz") || of_a_field)
        && named_before.len() >= 2
        && (after_mark || after.len() < 2);
    let holy = first == "sv" && next.lowercase && is_holy(&following);
    let names = match () {
        () if behind_name => named_before,
        () if holy => vec![following.clone()],
        () if after_mark => Vec::new(),
        () => after,
    };
    // kod dr., the one that needs no name
    let visited = first == "dr" && period && ["kod", "k"].contains(&word.as_str()) && next.word.is_empty();
    if names.is_empty() && !of_a_field && !visited && !joined_forms(t, stop, first) {
        return None;
    }
    // i dr. is and others, unless a doctor was named before (dr. Kos i dr. Horvat), or a whole
    // name or a surname by its ending follows (i dr. Ana Kos, Ivan i dr. Vučić)
    if first == "dr" && ["i", "te"].contains(&word.as_str()) && names.len() < 2 {
        const SURNAMES: &[&str] = &["ić", "ića", "iću", "ićem", "ek", "eka", "eku", "ekom", "at", "ata", "atu", "atom"];
        const DOCTORS: &[&str] = &["dr", "др", "Dr", "Др", "prof", "проф", "doktor", "доктор"];
        const NEAR: usize = 80;
        let sentence = t.str(0, before.begin);
        let near = (sentence.len().saturating_sub(NEAR)..).find(|&at| sentence.is_char_boundary(at)).unwrap_or(0);
        let sentence = &sentence[near..];
        let sentence = &sentence[sentence.rfind(['!', '?', '\n', ';']).map_or(0, |at| at + 1)..];
        let mut words = sentence.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty());
        let mut last = "";
        let named = words.any(|word| {
            let before = std::mem::replace(&mut last, word);
            DOCTORS.contains(&word) && !["i", "и"].contains(&before)
        });
        if !named && !names.iter().any(|name| SURNAMES.iter().any(|ending| name.ends_with(ending))) {
            return None;
        }
    }

    let governor = governor(t, begin);
    if first == "sv" {
        return Some((begin, stop, saint(t, stop, &names, &governor)?));
    }
    let (mut is_woman, shown) = person(&names, behind_name);
    let shown = shown.or_else(|| genitive_of_a_surname(&names, is_woman));
    // Ulica dr. F. Tuđmana, u Ulici dr. Franje Tuđmana
    const STREETS: &[&str] =
        &["ulic", "trg", "avenij", "obal", "šetališt", "cest", "put", "škol", "bolnic", "sjećanj", "secanj"];
    let street = STREETS.iter().any(|stem| governor.starts_with(stem)) && !governor.ends_with("ao");
    let governed = if behind_name { None } else { case_of(&governor).filter(|_| !street) };
    let case = governed.or(if street { Some(Case::Genitive) } else { None }).or(shown).unwrap_or(Case::Nominative);
    is_woman &= !matches!(first, "g" | "mons" | "vlč" | "vlc" | "preč");
    let woman = |stem: &str| format!("{stem}a");
    let (man, woman) = match first {
        "dr" => ("doktor", woman(titles.woman_doctor)),
        "mr" => ("magistar", "magistra".to_owned()),
        "prof" => ("profesor", woman(titles.woman_professor)),
        "doc" => ("docent", woman(titles.woman_docent)),
        "akad" => ("akademik", "akademkinja".to_owned()),
        "ing" | "inž" | "inz" => ("inženjer", "inženjerka".to_owned()),
        "gosp" | "g" => ("gospodin", "gospođa".to_owned()),
        "mons" => ("monsinjor", String::new()),
        "vlč" | "vlc" => return Some((begin, stop, adjective("velečasn", false, case))),
        "preč" => return Some((begin, stop, adjective("prečasn", false, case))),
        "pok" => return Some((begin, stop, adjective("pokojn", is_woman, case))),
        "izv" | "red" if following == "prof" => {
            let stem = if first == "izv" { titles.associate } else { titles.full };
            return Some((begin, stop, adjective(stem, is_woman, case)));
        }
        _ => return None,
    };
    let mut words = noun(if is_woman { &woman } else { man }, case);
    // The period ends the sentence too behind a name before another one: Ana Kos, prof. Radi ...
    let last = t.skip_spaces(stop);
    let ends = period
        && (last >= t.len()
            || matches!(t.at(last), b'\n' | b'\r')
            || behind_name && t.is_letter(last) && !t.lowercase_at(last));
    if ends {
        words.push('.');
    }
    Some((begin, stop, words))
}

/// The titles that can stand before another one.
const TITLES_BEFORE: &[&str] = &[
    "prof", "doc", "akad", "izv", "red", "dr", "mr", "sc", "pred", "mons", "vlč", "gosp", "g", "pok", "ing", "inž",
    "sv", "preč",
];

/// Whether the word at `begin` belongs to a text in capitals: MR. HORVAT.
fn is_all_caps(t: Text, begin: usize) -> bool {
    let word = t.next_word(begin);
    let next = t.next_word(word.end + usize::from(t.at(word.end) == b'.'));
    next.word.chars().count() > 1 && next.word.chars().all(char::is_uppercase)
}

/// g. i gđa Horvat: a form of address joined to the next.
fn joined_forms(t: Text, stop: usize, first: &str) -> bool {
    let and = t.next_word(stop);
    let next = latin(t.next_word(and.end).word).to_lowercase();
    matches!(first, "g" | "gosp") && latin(and.word) == "i" && (next.starts_with("gđ") || next.starts_with("gosp"))
}

/// gđa, gđica, gdin and g-đa, g-din in any case, in full.
fn madam_or_sir(t: Text, begin: usize, end: usize, first: &str) -> Option<(usize, usize, String)> {
    let (word, end) = if first == "g" && t.at(end) == b'-' && t.is_letter(end + 1) {
        let rest = t.next_word(end + 1);
        (format!("g{}", latin(rest.word).to_lowercase()), rest.end)
    } else {
        (first.to_owned(), end)
    };
    const ENDINGS: &[&str] = &["a", "e", "i", "u", "o", "om", "ama"];
    let words = if let Some(ending) = word.strip_prefix("gđic").filter(|ending| ENDINGS.contains(ending)) {
        format!("gospođic{ending}")
    } else if let Some(ending) = word.strip_prefix("gđ").filter(|ending| ENDINGS.contains(ending)) {
        format!("gospođ{ending}")
    } else {
        let ending = word
            .strip_prefix("gdin")
            .or_else(|| word.strip_prefix("gosp").filter(|rest| rest.starts_with("din")).map(|rest| &rest[3..]))?;
        if !["", "a", "u", "om", "e"].contains(&ending) {
            return None;
        }
        format!("gospodin{ending}")
    };
    // (gđa. Horvat: the period is the abbreviation's)
    let named = t.at(end) == b'.' && !names_after(t, end + 1).is_empty();
    Some((begin, if named { end + 1 } else { end }, words))
}

/// The endings of a man's surname in the genitive: Vučića, Horvata, Tuđmana, Mengelea.
const GENITIVE_SURNAMES: &[&str] =
    &["ića", "eka", "aca", "ata", "ara", "ana", "ova", "eva", "aka", "ača", "ina", "ea", "skog", "čkog"];

/// The genitive that a surname shows where it stands alone: otkriće dr. Vučića.
fn genitive_of_a_surname(names: &[String], is_woman: bool) -> Option<Case> {
    // (F. Tuđmana)
    let mut full = names.iter().filter(|name| name.chars().count() > 1);
    let (Some(name), None) = (full.next(), full.next()) else { return None };
    (!is_woman
        && !is_given_name(name)
        && GENITIVE_SURNAMES.iter().any(|ending| name.ends_with(ending))
        && name.chars().count() > 4)
        .then_some(Case::Genitive)
}

/// The holy things that are written small: sv. misa, nakon sv. pričesti.
fn is_holy(word: &str) -> bool {
    ["mis", "krunic", "pričest", "ispovijed", "ispovest", "potvrd", "krizm"]
        .iter()
        .any(|stem| word.strip_prefix(stem).is_some_and(|ending| ["", "a", "e", "i", "u", "om"].contains(&ending)))
}

/// sveti Marko, crkva svetog Marka, sveta Ana,u svetoj Mariji Bistrici; sveta misa and sveto
/// Pismo, whose nouns are no saints.
fn saint(t: Text, stop: usize, names: &[String], governor: &str) -> Option<String> {
    let name = names.first()?.as_str();
    let after = t.next_word(t.next_word(stop).end);
    // The stems of women saints and of the holy things that are feminine
    #[rustfmt::skip]
    const WOMEN: &[&str] = &[
        "an", "marij", "katarin", "lucij", "barbar", "jelen", "helen", "agat", "agnez", "cecilij", "klar", "terezij",
        "terez", "rit", "magdalen", "margaret", "margit", "nedjelj", "nedelj", "petk", "eufemij", "fum", "stošij",
        "anastazij", "apolonij", "veronik", "monik", "faustin", "bernardic", "lidij", "sofij", "uršul", "brigit",
        "obitelj", "porodic", "zemlj", "stolic", "mis", "gor", "krv", "mart", "elizabet", "majk", "euharistij",
        "rozalij", "filomen", "genovev", "pričest", "ispovijed", "ispovest", "potvrd", "krizm", "jul","julij", "eulalij", "justin", "krunic", "god", "vodic",
    ];
    // The saints whose nominative ends like a case
    #[rustfmt::skip]
    const MEN: &[&str] = &[
        "nikola", "luka", "matija", "ilija", "toma", "sava", "kuzma", "andrija", "jeremija", "zaharija", "bonaventura",
        "ignacije", "blasije", "đorđe", "dimitrije", "duje", "ante", "lovre", "mate", "sergije", "atanasije",
    ];
    if name == "pismo" || name == "trojstvo" {
        return Some("sveto".to_owned());
    }
    if ["pisma", "pismu", "trojstva", "trojstvu", "pismom", "trojstvom"].contains(&name) {
        let ending = if name.ends_with('a') {
            "og"
        } else if name.ends_with('u') {
            "om"
        } else {
            "im"
        };
        return Some(format!("svet{ending}"));
    }
    let governed = case_of(governor);
    let woman = ["a", "e", "i", "u", "om", ""]
        .iter()
        .find(|ending| name.strip_suffix(*ending).is_some_and(|stem| WOMEN.contains(&stem)));
    if let Some(&ending) = woman {
        let case = match ending {
            "e" => Case::Genitive,
            "i" => Case::Locative,
            "u" => Case::Accusative,
            "om" => Case::Instrumental,
            "" => governed.unwrap_or(Case::Nominative),
            _ => Case::Nominative,
        };
        return Some(adjective("svet", true, case));
    }
    // Nikola, Nikole, Nikoli, Nikolu, and Franjo, whose cases are those of Franja
    let of_an_a = |ending: &str| {
        name.strip_suffix(ending).is_some_and(|stem| {
            [
                "nikol",
                "luk",
                "matij",
                "ilij",
                "tom",
                "sav",
                "kuzm",
                "andrij",
                "franj",
                "pav",
                "jeremij",
                "zaharij",
                "iv",
                "bonaventur",
            ]
            .contains(&stem)
        })
    };
    // crkva sv. Duje, whose cases are spelled alike
    let of_something = !governor.is_empty() && governed.is_none() && MEN.contains(&name) && name.ends_with('e');
    let case = if name.ends_with("om") || name.ends_with("em") && governed == Some(Case::Instrumental) {
        Case::Instrumental
    } else if MEN.contains(&name) {
        governed.unwrap_or(if of_something { Case::Genitive } else { Case::Nominative })
    } else if of_an_a("u") {
        Case::Accusative
    } else if of_an_a("i") {
        Case::Locative
    } else if of_an_a("e") || name.ends_with('a') {
        Case::Genitive
    } else if name.ends_with('u') {
        Case::Locative
    } else {
        Case::Nominative
    };
    // crkva sv. Petra i Pavla
    if case == Case::Genitive && latin(after.word) == "i" {
        let second = t.next_word(after.end);
        if !second.lowercase && !second.word.is_empty() && latin(second.word).ends_with(['a', 'e']) {
            return Some("svetih".to_owned());
        }
    }
    Some(adjective("svet", false, case))
}

/// The abbreviations that have one reading wherever they stand: npr., itd., tj., odn., cca, and
/// sl. and dr. behind i. In small letters, or npr. at the head of a sentence (NPR is a radio).
fn of_one_reading(t: Text, begin: usize, end: usize, first: &str, titles: &Titles) -> Option<(usize, usize, String)> {
    let period = t.at(end) == b'.';
    let behind = if period { end + 1 } else { end };
    let glued = |i: usize| i > 0 && matches!(t.at(i), b'.' | b'-' | b'_' | b'/' | b'@') || t.is_word(i);
    // (www.npr.org, itd-a)
    if begin > 0 && t.at(begin - 1) == b'.'
        || glued(behind)
        || !t.str(begin, end).chars().skip(1).all(char::is_lowercase)
    {
        return None;
    }
    let before = t.prev_word(begin);
    let and = ["i", "ili", "te"].contains(&latin(&before.word).to_lowercase().as_str()) && before.end + 1 == begin;
    let words = match first {
        "npr" => titles.example.to_owned(),
        "itd" => "i tako dalje".to_owned(),
        "itsl" => "i tome slično".to_owned(),
        "tj" => "to jest".to_owned(),
        "odn" if period => "odnosno".to_owned(),
        "cca" => "cirka".to_owned(),
        "sl" if and => "slično".to_owned(),
        // Ivan Horvat i dr. are drugi, knjige i dr. drugo
        "dr" if and && period => {
            let listed = t.prev_word(before.ahead);
            let earlier = t.prev_word(listed.ahead.saturating_sub(usize::from(t.at(listed.ahead.max(1) - 1) == b',')));
            let of_them = listed.word.ends_with(['a', 'e'])
                && earlier.capital
                && earlier.word.ends_with('a')
                && ![&listed.word, &earlier.word].iter().any(|name| is_given_name(&latin(name).to_lowercase()));
            match listed.capital && listed.word.chars().count() > 1 {
                true if of_them => "drugih",
                true => "drugi",
                false => "drugo",
            }
            .to_owned()
        }
        _ => return None,
    };
    let next = t.skip_spaces(behind);
    let ends = period
        && !matches!(first, "npr" | "tj" | "odn" | "cca")
        && (next >= t.len() || matches!(t.at(next), b'\n' | b'\r') || t.is_letter(next) && !t.lowercase_at(next));
    Some((begin, if ends { end } else { behind }, words))
}

/// The word that governs the title at `begin`, before the other titles: s prof. dr. sc. Anom.
fn governor(t: Text, begin: usize) -> String {
    let mut at = begin;
    for _ in 0..4 {
        let mark = t.blanks_begin(at);
        if mark == 0 || t.at(mark - 1) != b'.' {
            break;
        }
        let word = t.prev_word(mark - 1);
        if !TITLES_BEFORE.contains(&latin(&word.word).to_lowercase().as_str()) {
            return String::new();
        }
        at = word.begin;
    }
    latin(&t.prev_word(at).word).to_lowercase()
}

/// The words with a capital behind `end`, past the other titles, in small Latin letters.
fn names_after(t: Text, end: usize) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = end;
    for _ in 0..8 {
        // (the period behind a name ends the sentence, behind a title and an initial it does not)
        let whole = names.last().is_some_and(|name: &String| name.chars().count() > 1);
        if t.at(at) == b'.' && !whole || t.at(at) == b'-' {
            at += 1;
        }
        let word = t.next_word(at);
        if word.word.is_empty() || t.is_digit(word.begin) {
            break;
        }
        if !word.lowercase {
            names.push(latin(word.word).to_lowercase());
        } else if !names.is_empty() || t.at(word.end) != b'.' && !["dr", "mr", "др", "мр"].contains(&word.word) {
            break;
        }
        at = word.end;
    }
    names
}

/// The words with a capital right before `end`: Ana Horvat, dr. med.
fn names_before(t: Text, end: usize) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = end;
    for _ in 0..4 {
        let word = t.prev_word(at);
        if !word.capital {
            break;
        }
        names.insert(0, latin(&word.word).to_lowercase());
        if word.ahead == word.begin {
            break;
        }
        at = word.ahead;
    }
    names
}

/// Whether a word, in small letters, is a given name of the lists below, in the nominative.
fn is_given_name(name: &str) -> bool {
    MEN.contains(&name) || WOMEN.contains(&name) || SHARED.contains(&name) || FOREIGN_WOMEN.contains(&name)
}

/// Whether a name is a woman's, and the case it shows. The given name decides, and where a
/// woman's is spelled like a case of a man's, the last name: Ivana Horvat, Ivana Horvata.
/// The lists are the given names of hr500k 2.0 (CLARIN.SI, CC BY-SA 4.0) and of
/// `tools/formant/persons.tsv`, and their like.
fn person(names: &[String], behind_name: bool) -> (bool, Option<Case>) {
    let Some(family) = names.last() else { return (false, None) };
    // (Odgovara Milan Mazalin, dr. med.: the first word of the sentence is no name)
    let given = match names {
        [first, _, .., _] if behind_name && !WOMEN.contains(&first.as_str()) => &names[names.len() - 2],
        [first, ..] => first,
        [] => return (false, None),
    };
    let given = given.as_str();
    let ends = |word: &str, tails: &[&str]| tails.iter().any(|tail| word.ends_with(tail));
    if MEN.contains(&given) {
        return (false, None);
    }
    if FOREIGN_WOMEN.contains(&given) {
        return (true, None);
    }
    if names.len() == 1 {
        let of_a_woman = |ending: &str, last: &str| {
            given.strip_suffix(ending).is_some_and(|stem| WOMEN.contains(&format!("{stem}{last}").as_str()))
        };
        // (dr. sc. Horvatu; a last name alone shows no gender)
        return match given {
            _ if WOMEN.contains(&given) || SHARED.contains(&given) => (true, Some(Case::Nominative)),
            _ if of_a_woman("e", "a") => (true, Some(Case::Genitive)),
            _ if of_a_woman("i", "a") => (true, Some(Case::Locative)),
            _ if of_a_woman("om", "a") => (true, Some(Case::Instrumental)),
            _ if ends(given, &["om", "em"]) => (false, Some(Case::Instrumental)),
            _ if ends(given, &["u"]) => (false, Some(Case::Locative)),
            _ => (false, None),
        };
    }
    match given.chars().last() {
        Some('a') if WOMEN.contains(&given) || !family.ends_with('a') => (true, Some(Case::Nominative)),
        Some('a') => (false, Some(Case::Genitive)),
        // (Marije Horvat, but Dimitrije, Claude and Gianni)
        Some(last @ ('e' | 'i')) => {
            let lemma = format!("{}a", given.trim_end_matches(last));
            // (Ankici, Ivanki: k is c before the i of Ivanci)
            let hard = lemma.strip_suffix("ca").map(|stem| format!("{stem}ka"));
            let known = |name: &str| WOMEN.contains(&name) || SHARED.contains(&name);
            if !known(&lemma) && !hard.is_some_and(|name| last == 'i' && known(&name)) {
                // (Franje Tuđmana, Ante Starčevića)
                let genitive = last == 'e' && GENITIVE_SURNAMES.iter().any(|ending| family.ends_with(ending));
                return (false, genitive.then_some(Case::Genitive));
            }
            (true, Some(if last == 'e' { Case::Genitive } else { Case::Locative }))
        }
        // (Danielu Kelavi, but Danielu Horvat)
        Some('u') if family.ends_with(['u', 'i']) => (false, Some(Case::Locative)),
        Some('u') => {
            let lemma = format!("{}a", given.trim_end_matches('u'));
            let known = WOMEN.contains(&lemma.as_str()) || SHARED.contains(&lemma.as_str());
            (known, known.then_some(Case::Accusative))
        }
        _ if ends(given, &["om", "em"]) => (!ends(family, &["om", "em", "im"]), Some(Case::Instrumental)),
        _ => (false, None),
    }
}

/// Men's names that end like a woman's, or like a case
#[rustfmt::skip]
const MEN: &[&str] = &[
    "adem", "aleksa", "alija", "aljoša", "andre", "andrija", "ante", "avdija", "blagoje", "bore", "borna",
    "deni", "dragiša", "dragoje", "dule", "edhem", "ekrem", "enri", "feri", "frane", "georgi", "grga", "hamza",
    "henri", "hrvoje", "ilija", "imre", "ive", "ivica", "jakša", "jaša", "joca", "jova", "joze", "jura", "jure",
    "jurica", "kerem", "kosta", "krste", "laza", "ljubiša", "lovre", "lujica", "luka", "mate", "matija", "mika",
    "miki", "mile", "miloje", "mirza", "miša", "muharem", "muja", "mustafa", "nebojša", "nemanja", "nikica",
    "nikola", "nikša", "novica", "pavle", "pera", "perica", "rade", "radiša", "radoje", "robi", "roni", "rudi",
    "salem", "sava", "saša", "seneka", "sima", "siniša", "staniša", "steva", "stipa", "stipe", "tom", "toma",
    "tome", "tomica", "toni", "tonći", "tonči", "vanja", "vasa", "velija", "vice", "vidoje", "vili", "vlade",
    "zija", "zoki", "đani", "đorđe", "đura", "đurđe", "šime", "žika",
];
/// Women's names that are no case of a man's
#[rustfmt::skip]
const WOMEN: &[&str] = &[
    "ada", "agata", "agneza", "alma", "amanda", "amela", "amina", "amra", "ana", "anamarija", "anastazija",
    "andrijana", "anica", "anita", "anka", "ankica", "antonela", "anđa", "anđela", "anđelina", "azra", "barbara",
    "beba", "bernarda", "biljana", "biserka", "blanka", "blaženka", "borjana", "božena", "božica", "brankica",
    "brigita", "cecilija", "cvijeta", "cvita", "dalila", "diana", "dijana", "dora", "dorotea", "doroteja",
    "draga", "dragica", "dubravka", "dunja", "dušanka", "dženana", "edita", "elena", "elizabeta", "elvira",
    "ema", "emilija", "emina", "ena", "eta", "eva", "evica", "fata", "fatima", "gabrijela", "gina", "gloria",
    "grozdana", "hana", "hatidža", "helena", "ida", "ika", "ina", "inga", "ira", "irena", "irma", "ivanka",
    "ivka", "izabela", "izidora", "izvorka", "jagoda", "janica", "janja", "jasenka", "jasmina", "jasna",
    "jelena", "jelica", "jelisaveta", "jelka", "jovanka", "jozefina", "judita", "kaja", "karolina", "kata",
    "katarina", "katica", "katja", "klara", "klaudija", "korina", "kristina", "ksenija", "lada", "lamija",
    "lana", "laura", "lea", "lejla", "lena", "leonora", "lidija", "ljerka", "ljiljana", "ljubica", "ljupka",
    "lorena", "lucija", "magda", "magdalena", "maja", "majda", "manda", "margareta", "margita", "marica",
    "maria", "marija", "marijeta", "marinela", "marta", "maša", "melina", "melita", "merima", "mia", "mila", "milena",
    "milica", "milka", "mimoza", "mirela", "mirjana", "mirna", "monika", "morana", "nada", "nadica", "natalija",
    "nataša", "neda", "nela", "nermina", "nevena", "nevenka", "nikolina", "nora", "olga", "olja", "paula",
    "paulina", "rahela", "rajna", "rebeka", "rita", "ruža", "ružica", "sabina", "sanda", "sanela", "sanja",
    "sara", "savka", "selma", "senada", "senka", "slavica", "slađana", "smilja", "snežana", "snježana", "sofija",
    "sonja", "stana", "stela", "suada", "sunčica", "suzana", "svetlana", "svjetlana", "tajana", "tamara",
    "tanja", "tatjana", "tea", "tena", "tereza", "terezija", "tihana", "tijana", "valerija", "vera", "verica",
    "verona", "veronika", "vesna", "vida", "vidosava", "viktorija", "violeta", "višnja", "vjera", "vlasta",
    "zlata", "zora", "zorica", "zumra", "đula", "đurđa", "đurđica", "štefanija", "štefica", "štefka", "žaklina",
    "željana",
];
/// Women's names that are one, so that only their other cases show a woman
#[rustfmt::skip]
const SHARED: &[&str] = &[
    "adriana", "aleksandra", "alena", "antonija", "bojana", "branislava", "branka", "daniela", "danijela",
    "darija", "davora", "dorijana", "dragana", "dragoslava", "franka", "gordana", "ivana", "jadranka", "josipa",
    "julija", "kristijana", "krunoslava", "marijana", "marina", "martina", "mihaela", "mihaila", "mira",
    "miroslava", "nina", "patricija", "petra", "romana", "sandra", "silvana", "silvija", "slavka", "stanislava",
    "stjepana", "tomislava", "valentina", "vedrana", "vladimira", "zdenka", "zdravka", "zorana", "zvonka",
    "željka",
];
/// Women's names that end like a man's and do not decline.
#[rustfmt::skip]
const FOREIGN_WOMEN: &[&str] = &[
    "anne", "astrid", "beti", "carmen", "caroline", "catherine", "charlotte", "claire", "deborah", "dolores", "doris",
    "elisabeth", "elizabeth", "emily", "gertrud", "gudrun", "hannah", "helen", "ines", "inès", "ingrid", "iris", "jane",
    "janet", "jennifer", "judith", "karen", "karin", "karmen", "kate", "kim", "lili", "lucy", "margaret", "mary",
    "mercedes", "meri", "miriam", "nancy", "nicole", "nives", "noemi", "rachel", "ruth", "sarah", "sharon", "sophie",
    "susan", "yvonne",
];
