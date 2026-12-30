//! The abbreviations that are written out before the numbers and the clauses are read (the
//! tester's answer of 2026-12-30: yes, but mind the context; ISSUES.md I-340):
//!
//! - a title or a form of address before a name, in the gender and the case that the name,
//!   the words before it and the verb behind it show: dr. Novak, z dr. Novak (a woman, whose
//!   surname does not decline), z dr. Novakom, ga. Kos, cerkev sv. Marka;
//! - those of one reading: npr., itd., itn., ipd., idr., tj., oz.;
//! - t. i. in the form of the word behind it: t. i. zeleni davek, o t. i. slabi banki;
//! - št. and str. before a number, and str. behind one, in the case that the words before
//!   them show: Glej št. 5 na str. 7, s št. 5, pred str. 7, na str. 5–7, ima 240 str. (the
//!   maintainer's answer of the same day to that question; I-346).
//!
//! What they stand for is in Slovenski pravopis 2001 (Fran: "npr. okrajš. na primer", "ga.
//! gospa, ge. gospe, go. gospo", "akad. akademik, akademikinja"), and the declension of the
//! nouns too. Every other abbreviation is read as it is written. Measured on SUK 1.1 by the
//! tags of the names (docs/formant.md, 4a).

use super::readings::is_given_name;
use crate::text::numbers::scan::Text;
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Locative,
    Instrumental,
}

/// Every abbreviation that can be written out, so that no other word of a text is looked at.
#[rustfmt::skip]
const ABBREVIATIONS: &[&str] = &[
    "dr", "mag", "prof", "doc", "akad", "inž", "ing", "g", "ga", "ge", "go", "gdč", "msgr", "mons", "sv", "pok", "izr",
    "red", "prim", "npr", "n", "itd", "itn", "ipd", "idr", "tj", "oz", "t", "št", "str", "tel",
];

/// The titles that can stand before another one.
#[rustfmt::skip]
const TITLES_BEFORE: &[&str] = &[
    "prof", "doc", "akad", "izr", "red", "dr", "mag", "prim", "msgr", "mons", "g", "ga", "ge", "go", "gdč", "pok",
    "inž", "ing", "sv", "asist", "as", "pred", "viš", "zasl", "univ", "dipl",
];

/// The text with the titles before names and the abbreviations of one reading written out.
pub(super) fn write_out(text: &str) -> Cow<'_, str> {
    let t = Text::new(text);
    let mut out = String::new();
    let mut copied = 0;
    let mut i = 0;
    while i < t.len() {
        if !t.is_word(i) || t.is_digit(i) {
            i += 1;
            continue;
        }
        let word = t.next_word(i);
        let begin = i;
        i = word.end.max(i + 1);
        if word.word.len() > 5 || !apart(t, begin) {
            continue;
        }
        let first = word.word.to_lowercase();
        if !ABBREVIATIONS.contains(&first.as_str()) {
            continue;
        }
        let written = of_one_reading(t, begin, word.end, &first)
            .or_else(|| number_or_page(t, begin, word.end, &first))
            .or_else(|| doctor_of_medicine(t, begin, word.end, &first))
            .or_else(|| before_a_name(t, begin, word.end, &first));
        let Some((to, words)) = written else { continue };
        out.push_str(t.str(copied, begin));
        if begin > 0 && t.at(begin - 1) == b'.' && !out.ends_with(' ') {
            out.push(' '); // prof.dr. Novak
        }
        push_like(&mut out, t.str(begin, word.end), &words);
        if t.is_word(to) {
            out.push(' '); // dr.Novak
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

/// Whether a word that begins at `begin` stands apart from what is before it.
fn apart(t: Text, begin: usize) -> bool {
    begin == 0
        || matches!(t.at(begin - 1), b' ' | b'\t' | b'\n' | b'\r' | b'.' | b'(' | b'[' | b'"' | b',' | b':' | b'/')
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

/// The case a preposition governs with a person behind it.
fn case_of(preposition: &str) -> Option<Case> {
    Some(match preposition {
        "od" | "do" | "iz" | "brez" | "zaradi" | "okoli" | "okrog" | "blizu" | "izmed" | "izpod" | "izza" | "razen"
        | "glede" | "mimo" | "poleg" | "namesto" | "izven" | "prek" | "preko" => Case::Genitive,
        "k" | "h" | "proti" | "kljub" | "nasproti" | "navkljub" | "zahvaljujoč" => Case::Dative,
        "za" | "na" | "čez" | "skozi" | "zoper" => Case::Accusative,
        "o" | "ob" | "pri" | "po" | "v" => Case::Locative,
        "s" | "z" | "pred" | "med" | "nad" | "pod" => Case::Instrumental,
        _ => return None,
    })
}

/// An adjective in its case: svet(i), pokojn(i), redn(i).
fn adjective(stem: &str, is_woman: bool, case: Case) -> String {
    let ending = match (is_woman, case) {
        (false, Case::Nominative) => "i",
        (false, Case::Genitive | Case::Accusative) => "ega",
        (false, Case::Dative) => "emu",
        (false, Case::Locative) => "em",
        (false, Case::Instrumental) => "im",
        (true, Case::Nominative) => "a",
        (true, Case::Genitive) => "e",
        (true, Case::Dative | Case::Locative) => "i",
        (true, Case::Accusative | Case::Instrumental) => "o",
    };
    format!("{stem}{ending}")
}

/// The noun of a person in its case: doktor, doktorja; doktorica, doktorice; gospa, gospe.
fn noun(word: &str, case: Case) -> String {
    if let Some(stem) = word.strip_suffix('a') {
        let ending = match case {
            Case::Nominative => "a",
            Case::Genitive => "e",
            Case::Dative | Case::Locative if word == "gospa" => "e",
            Case::Dative | Case::Locative => "i",
            Case::Accusative | Case::Instrumental => "o",
        };
        return format!("{stem}{ending}");
    }
    // magister, magistra; doktor, doktorja
    let stem = match word {
        "magister" => "magistr".to_owned(),
        _ if word.ends_with('r') => format!("{word}j"),
        _ => word.to_owned(),
    };
    match case {
        Case::Nominative => word.to_owned(),
        Case::Genitive | Case::Accusative => format!("{stem}a"),
        Case::Dative | Case::Locative => format!("{stem}u"),
        Case::Instrumental if stem.ends_with('j') => format!("{stem}em"),
        Case::Instrumental => format!("{stem}om"),
    }
}

/// dr. med., dr. dent. med. and dr. vet. med., behind a name: Ana Kos, dr. med., is doktorica
/// medicine. Its end and its words.
fn doctor_of_medicine(t: Text, begin: usize, end: usize, first: &str) -> Option<(usize, String)> {
    if first != "dr" || t.at(end) != b'.' {
        return None;
    }
    let mut part = t.next_word(end + 1);
    let mut kind = match part.word {
        "dent" => "dentalne ",
        "vet" => "veterinarske ",
        _ => "",
    };
    if !kind.is_empty() && t.at(part.end) == b'.' {
        part = t.next_word(part.end + 1);
    }
    if part.word != "med" {
        return None;
    }
    // dr. med. dent.
    let behind = t.next_word(part.end + 1);
    if kind.is_empty() && t.at(part.end) == b'.' && t.at(behind.end) == b'.' {
        kind = match behind.word {
            "dent" => "dentalne ",
            "vet" => "veterinarske ",
            _ => "",
        };
        if !kind.is_empty() {
            part = behind;
        }
    }
    let mark = t.blanks_begin(begin);
    let names = if mark > 0 && t.at(mark - 1) == b',' { names_before(t, mark - 1) } else { Vec::new() };
    let is_woman = names.first().is_some_and(|name| matches!(woman(name), Some(Some(Case::Nominative) | None)));
    let period = t.at(part.end) == b'.';
    let next = t.skip_spaces(part.end + 1);
    let ends = next >= t.len() || matches!(t.at(next), b'\n' | b'\r') || t.is_letter(next) && !t.lowercase_at(next);
    let doctor = if is_woman { "doktorica" } else { "doktor" };
    Some((if period && !ends { part.end + 1 } else { part.end }, format!("{doctor} {kind}medicine")))
}

/// A title or a form of address before a name: its end and its words.
fn before_a_name(t: Text, begin: usize, end: usize, first: &str) -> Option<(usize, String)> {
    let period = t.at(end) == b'.';
    // dr Novak; DR alone is another thing
    let bare = first == "dr" && !t.str(begin, end).chars().all(char::is_uppercase) && t.at(end) == b' ';
    // (G. Orwell has a name of one letter)
    if !(period || bare) || first == "g" && !t.lowercase_at(begin) {
        return None;
    }
    let stop = if period { end + 1 } else { end };
    let mark = t.blanks_begin(begin);
    if mark == begin && begin > 0 && t.at(begin - 1) == b'.' {
        // prof.dr. Ana, but poročilo.doc Ivan
        if !TITLES_BEFORE.contains(&t.prev_word(begin - 1).word.to_lowercase().as_str()) {
            return None;
        }
    }
    // 5 g. Moke, Janez Hočevar k. g. (a guest)
    if first == "g" && mark > 0 && (t.is_digit(mark - 1) || t.prev_word(mark - 1).word == "k") {
        return None;
    }
    let next = t.next_word(stop);
    let following = next.word.to_lowercase();
    if first == "sv" {
        return Some((stop, saint(t, stop, next.word, next.lowercase, &governor(t, begin))?));
    }
    let names = names_after(t, stop);
    if names.is_empty() || t.at(t.skip_spaces(stop)) == b',' {
        return None;
    }
    if first == "ga" && !is_madam(t, begin, &names) {
        return None;
    }
    let governor = governor(t, begin);
    let (is_woman, case) = person(t, stop, &names, &governor, matches!(first, "ga" | "ge" | "go" | "gdč"));
    let (man, woman) = match first {
        "dr" => ("doktor", "doktorica"),
        "mag" => ("magister", "magistrica"),
        "prof" => ("profesor", "profesorica"),
        "doc" => ("docent", "docentka"),
        "akad" => ("akademik", "akademikinja"),
        "inž" | "ing" => ("inženir", "inženirka"),
        "g" => return Some((stop, noun("gospod", case))),
        "ga" => return Some((stop, noun("gospa", case))),
        "ge" => return Some((stop, "gospe".to_owned())),
        "go" => return Some((stop, "gospo".to_owned())),
        "gdč" => return Some((stop, noun("gospodična", case))),
        "msgr" | "mons" => return Some((stop, noun("monsinjor", case))),
        "pok" => return Some((stop, adjective("pokojn", is_woman, case))),
        "izr" if following == "prof" => return Some((stop, adjective("izredn", is_woman, case))),
        "red" if following == "prof" => return Some((stop, adjective("redn", is_woman, case))),
        // prim. dr. Novak; prim. Lk 1,28 is primerjaj
        "prim" if !is_woman && ["dr", "mag"].contains(&following.as_str()) => ("primarij", ""),
        _ => return None,
    };
    Some((stop, noun(if is_woman { woman } else { man }, case)))
}

/// Whether ga. is gospa and no pronoun at the end of its sentence: Videl sem ga. Novak je
/// odšel. It is where a pronoun cannot stand: at the head of a clause and behind a preposition,
/// a conjunction, an adjective or a verb of saying.
fn is_madam(t: Text, begin: usize, names: &[String]) -> bool {
    #[rustfmt::skip]
    const BEFORE: &[&str] = &[
        "in", "ali", "ter", "oziroma", "spoštovana", "draga", "cenjena", "naša", "vaša", "moja", "rekla", "dejala",
        "povedala", "sporočila", "zapisala", "pojasnila", "odgovorila", "pravi", "meni", "vodi", "gospod",
    ];
    if !t.lowercase_at(begin) {
        return true;
    }
    let mark = t.blanks_begin(begin);
    let before = t.prev_word(begin);
    let word = before.word.to_lowercase();
    before.word.is_empty() && (mark == 0 || !t.is_digit(mark - 1))
        || case_of(&word).is_some()
        || BEFORE.contains(&word.as_str())
        || names.len() > 1 && word.ends_with("ica")
}

/// The words with a capital behind `end`, past the other titles, in small letters.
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
        let small = word.word.to_lowercase();
        let title = TITLES_BEFORE.contains(&small.as_str()) && t.at(word.end) == b'.' || small == "dr";
        if !title && !word.lowercase {
            names.push(small);
        } else if !title || !names.is_empty() {
            break;
        }
        at = word.end;
    }
    names
}

/// The words with a capital right before `end`: Ana Novak, dr. med.
fn names_before(t: Text, end: usize) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = end;
    for _ in 0..4 {
        let word = t.prev_word(at);
        if !word.capital {
            break;
        }
        names.insert(0, word.word.to_lowercase());
        if word.ahead == word.begin {
            break;
        }
        at = word.ahead;
    }
    names
}

/// The word that governs the title at `begin`, before the other titles: z izr. prof. dr. Ano.
fn governor(t: Text, begin: usize) -> String {
    let mut at = begin;
    for _ in 0..4 {
        let mark = t.blanks_begin(at);
        if mark == 0 || t.at(mark - 1) != b'.' {
            break;
        }
        let word = t.prev_word(mark - 1);
        if !TITLES_BEFORE.contains(&word.word.to_lowercase().as_str()) {
            return String::new();
        }
        at = word.begin;
    }
    t.prev_word(at).word.to_lowercase()
}

/// The men's names in -a.
#[rustfmt::skip]
const MEN_IN_A: &[&str] = &[
    "aljoša", "andrija", "dragiša", "ilija", "jaka", "jaša", "joža", "luka", "ljubiša", "matija", "miha", "mirza",
    "mitja", "miša", "mustafa", "nebojša", "nikola", "siniša", "slaviša", "žiga", "grega", "geza", "vasja",
    "fedja", "borja", "juša", "toma", "kosta", "ivica",
];

/// The women's names that the table leaves out, because they are a man's too: Petra of Peter.
#[rustfmt::skip]
const WOMEN_IN_A: &[&str] = &[
    "albina", "andreja", "bojana", "branka", "ivana", "jerneja", "marjana", "mihaela", "pavla", "petra", "romana",
    "slavka", "stanislava", "tadeja", "zofija",
];

/// The names of men and of women.
const SHARED: &[&str] = &["saša", "vanja"];

/// The women's names that end in no -a and do not decline.
#[rustfmt::skip]
const WOMEN: &[&str] = &[
    "agnes", "astrid", "beti", "dagmar", "dolores", "doris", "eli", "ester", "evelin", "fani", "ines", "ingrid", "iris",
    "judit", "karin", "karmen", "kati", "lili", "mimi", "miriam", "mirjam", "neli", "nani", "nives", "meri", "vivian",
    "kim", "rut", "ingeborg", "elen", "helen", "iren",
];

fn is_name(word: &str) -> bool {
    is_given_name(&word.chars().collect::<Vec<_>>())
}

/// Whether a word is a woman's given name, and the case it shows; none where it does not
/// decline: Ana, Ane, Ani, Ano; Ines.
fn woman(name: &str) -> Option<Option<Case>> {
    if WOMEN.contains(&name) {
        return Some(None);
    }
    let endings = [('a', Case::Nominative), ('e', Case::Genitive), ('i', Case::Dative), ('o', Case::Accusative)];
    endings.iter().find_map(|&(ending, case)| {
        let nominative = format!("{}a", name.strip_suffix(ending)?);
        let known = is_name(&nominative) || WOMEN_IN_A.contains(&nominative.as_str());
        (known && !MEN_IN_A.contains(&nominative.as_str())).then_some(Some(case))
    })
}

/// Whether a word is a man's given name, and the case it shows: Matej, Mateja; Peter, Petra;
/// Igor, Igorja; Marko, Marka; Jože, Jožeta; Luka, Luke.
fn man(name: &str) -> Option<Case> {
    let known = |name: &str| is_name(name) && !name.ends_with('a') && !WOMEN.contains(&name);
    if known(name) || MEN_IN_A.contains(&name) {
        return Some(Case::Nominative);
    }
    let of_an_a = [("e", Case::Genitive), ("i", Case::Dative), ("o", Case::Accusative), ("u", Case::Dative)];
    if let Some(case) = of_an_a.iter().find_map(|&(ending, case)| {
        let nominative = format!("{}a", name.strip_suffix(ending)?);
        MEN_IN_A.contains(&nominative.as_str()).then_some(case)
    }) {
        return Some(case);
    }
    let endings = [("a", Case::Genitive), ("u", Case::Dative), ("om", Case::Instrumental), ("em", Case::Instrumental)];
    endings.iter().find_map(|&(ending, case)| {
        let stem = name.strip_suffix(ending)?;
        // Petra, Pavla, Franca from Franc
        let fleeting = || {
            let last = stem.chars().next_back()?;
            let rest = &stem[..stem.len() - last.len_utf8()];
            Some(format!("{rest}e{last}"))
        };
        let found = known(stem)
            || known(&format!("{stem}o"))
            || known(&format!("{stem}e"))
            || stem.strip_suffix("rj").is_some_and(|stem| known(&format!("{stem}r")))
            || stem.strip_suffix('t').is_some_and(known)
            || fleeting().is_some_and(|name| known(&name));
        found.then_some(case)
    })
}

/// Whether the person is a woman and the case they stand in, from the names behind a title,
/// the word before it and, where neither tells, the verb. A man's surname declines and a
/// woman's does not: z dr. Novakom, z dr. Novak.
fn person(t: Text, stop: usize, names: &[String], governor: &str, madam: bool) -> (bool, Case) {
    // po mnenju dr. Novaka
    const OF_SOMEBODY: &[&str] =
        &["mnenju", "besedah", "navedbah", "trditvah", "zaslugi", "vodstvom", "strani", "oceni"];
    let governed = case_of(governor)
        .or(OF_SOMEBODY.contains(&governor).then_some(Case::Genitive))
        .or(["hvala", "zahvala", "čestitke"].contains(&governor).then_some(Case::Dative))
        .or(woman_in_office(governor));
    // The case that a form shows, which spells two cases alike
    let settle = |case: Case| match (case, governed) {
        (Case::Genitive, Some(Case::Accusative)) => Case::Accusative,
        (Case::Dative, Some(Case::Locative)) => Case::Locative,
        (Case::Accusative, Some(Case::Instrumental)) => Case::Instrumental,
        (case, _) => case,
    };
    // (F. Prešerna)
    let full: Vec<&str> = names.iter().map(String::as_str).filter(|name| name.chars().count() > 1).collect();
    let Some((&name, rest)) = full.split_first() else {
        return (madam, governed.unwrap_or(Case::Nominative));
    };
    let surname = rest.last().copied();
    if SHARED.contains(&name) && !madam {
        return (is_told_of_a_woman(t, stop, governor), Case::Nominative);
    }
    let by_name = match (woman(name), man(name)) {
        // Sašo and Stane are men, whatever case of Saša and Stana they are spelled like
        (Some(Some(shown)), Some(Case::Nominative)) if !madam && shown != Case::Nominative => {
            Some((false, Case::Nominative))
        }
        // dr. Petra Novak and predavanje dr. Petra Novaka
        (Some(Some(Case::Nominative)), Some(Case::Genitive)) if !madam => {
            let declined = match surname {
                Some(surname) => surname.ends_with('a') && (!governor.is_empty() || !is_name(surname)),
                None => matches!(governed, Some(Case::Genitive | Case::Accusative)),
            };
            if declined { Some((false, Case::Genitive)) } else { Some((true, Case::Nominative)) }
        }
        (Some(shown), _) => Some((true, shown.or(governed).unwrap_or(Case::Nominative))),
        // dr. Ljuba Prenner: a man's surname would decline too
        (None, Some(Case::Genitive)) if name.ends_with('a') && surname.is_some_and(ends_in_consonant) => {
            Some((true, Case::Nominative))
        }
        // biologa dr. Mitja Kaligariča
        (None, Some(Case::Nominative)) if !madam && surname.is_some_and(|name| name.ends_with('a')) => {
            Some((false, governed.or(office(governor)).unwrap_or(Case::Nominative)))
        }
        (None, Some(case)) if !madam => Some((false, case)),
        _ => None,
    };
    if let Some((is_woman, case)) = by_name {
        return (is_woman, settle(case));
    }
    if madam {
        return (true, governed.unwrap_or(Case::Nominative));
    }
    // A name that no table knows, or the surname alone
    let last = surname.unwrap_or(name);
    let alone = surname.is_none();
    let ends = |endings: &[&str]| endings.iter().any(|ending| last.len() > ending.len() + 2 && last.ends_with(ending));
    // voditelj dr. Rugova, je pojasnil dr. Žiberna
    if ends(&["a"]) && (office(governor) == Some(Case::Nominative) || SAID.contains(&governor)) {
        return (false, Case::Nominative);
    }
    if alone && ends(&["ova", "eva"]) && !matches!(governed, Some(Case::Genitive | Case::Accusative)) {
        return (true, Case::Nominative); // dr. Novakova
    }
    if alone && ends(&["ove", "eve"]) {
        return (true, Case::Genitive);
    }
    if alone && ends(&["ovi", "evi"]) {
        return (true, settle(Case::Dative));
    }
    if alone && ends(&["ovo", "evo"]) {
        return (true, settle(Case::Accusative));
    }
    if ends(&["e"]) && governed == Some(Case::Genitive) {
        return (false, Case::Genitive); // po mnenju dr. Zgage
    }
    if ends(&["om", "em"]) && governed == Some(Case::Instrumental) {
        return (false, Case::Instrumental);
    }
    if ends(&["u"]) && matches!(governed, None | Some(Case::Dative | Case::Locative)) {
        return (false, settle(Case::Dative));
    }
    if ends(&["a"]) {
        // Tatjana Đinđić, Zorana Đinđića; dr. Skala je, but predlog dr. Novaka
        if !alone && !name.ends_with('a') {
            return (false, governed.unwrap_or(Case::Nominative));
        }
        if matches!(governed, None | Some(Case::Genitive | Case::Accusative)) && !governor.is_empty() {
            return (false, settle(Case::Genitive));
        }
        if governor.is_empty() {
            return (alone && is_told_of_a_woman(t, stop, governor), Case::Nominative);
        }
    } else if !alone && name.ends_with('a') {
        return (true, governed.unwrap_or(Case::Nominative));
    }
    match governed {
        Some(case) => (true, case), // pri dr. Novak
        None => (is_told_of_a_woman(t, stop, governor), Case::Nominative),
    }
}

/// Who says what is said: je pojasnil dr. Žiberna.
#[rustfmt::skip]
const SAID: &[&str] = &[
    "dejal", "rekel", "povedal", "pojasnil", "dodal", "poudaril", "opozoril", "zapisal", "menil", "odgovoril",
    "sporočil", "ugotovil", "meni", "pravi", "pojasnjuje", "poudarja", "opozarja", "ugotavlja", "razlaga", "dodaja",
];

fn ends_in_consonant(name: &str) -> bool {
    !name.ends_with(['a', 'e', 'i', 'o', 'u'])
}

/// The case of a man's office or calling before his title: voditelj, biologa, ministru.
fn office(word: &str) -> Option<Case> {
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "telj", "nik", "log", "ist", "tor", "torj", "sor", "sorj", "ministr", "minister", "škof", "župan", "ravnatelj",
        "zdravnik", "gospod", "inženir", "inženirj", "kirurg", "kolega", "filozof", "arhitekt", "doktorand", "vodja",
    ];
    if STEMS.iter().any(|stem| word.ends_with(stem)) {
        return Some(Case::Nominative);
    }
    let of = |ending: &str| word.strip_suffix(ending).is_some_and(|word| STEMS.iter().any(|stem| word.ends_with(stem)));
    [("a", Case::Genitive), ("u", Case::Dative), ("om", Case::Instrumental), ("em", Case::Instrumental)]
        .into_iter()
        .find_map(|(ending, case)| of(ending).then_some(case))
}

/// The case of a woman's office before her title: pri zdravnici dr. Kos, z ministrico dr. Kos.
fn woman_in_office(word: &str) -> Option<Case> {
    #[rustfmt::skip]
    const STEMS: &[&str] = &["nic", "ric", "ork", "inj", "istk"];
    let of = |ending: &str| word.strip_suffix(ending).is_some_and(|word| STEMS.iter().any(|stem| word.ends_with(stem)));
    [("i", Case::Dative), ("o", Case::Accusative)].into_iter().find_map(|(ending, case)| of(ending).then_some(case))
}

/// Whether the words around a surname tell of a woman: Dr. Novak je povedala, je dejala dr.
/// Novak, ministrica dr. Kos.
fn is_told_of_a_woman(t: Text, stop: usize, governor: &str) -> bool {
    let feminine = |word: &str| word.len() > 4 && word.ends_with("la");
    if feminine(governor) || governor.len() > 5 && (governor.ends_with("ica") || governor.ends_with("inja")) {
        return true;
    }
    let mut at = stop;
    let mut auxiliary = false;
    for _ in 0..9 {
        if t.at(at) == b'.' {
            at += 1; // dr. J. Novak
        }
        let word = t.next_word(at);
        if word.word.is_empty() || t.is_digit(word.begin) {
            return false;
        }
        at = word.end;
        if !auxiliary && (!word.lowercase || TITLES_BEFORE.contains(&word.word)) {
            continue;
        }
        if auxiliary {
            if feminine(word.word) {
                return true;
            }
            if word.word.ends_with(['l', '.']) && word.word.len() > 3 {
                return false;
            }
        } else {
            auxiliary = ["je", "ni", "bo", "bi", "se", "si", "pa", "ne"].contains(&word.word);
            if !auxiliary {
                return false;
            }
        }
    }
    false
}

/// sveti Peter, cerkev svetega Marka, sveta Ana, pri Svetem Juriju; sveto pismo.
fn saint(t: Text, stop: usize, name: &str, small: bool, governor: &str) -> Option<String> {
    let name = name.to_lowercase();
    let governed = case_of(governor);
    // v Sv. Juriju is the locative, v Sv. Jurij the accusative
    match name.as_str() {
        "treh" => return Some("svetih".to_owned()),
        "trije" => return Some("sveti".to_owned()),
        "tremi" => return Some("svetimi".to_owned()),
        _ => {}
    }
    if small || name.starts_with("pism") {
        // sv. pismo, sv. maša
        let of = |stem: &str| name.strip_prefix(stem).map(str::to_owned);
        if let Some(ending) = of("pism") {
            let ending = match ending.as_str() {
                "o" => return Some("sveto".to_owned()),
                "a" => Case::Genitive,
                "u" if governed == Some(Case::Locative) => Case::Locative,
                "u" => Case::Dative,
                "om" => Case::Instrumental,
                _ => return None,
            };
            return Some(adjective("svet", false, ending));
        }
        let feminine = of("maš").or_else(|| of("birm")).or_else(|| of("evharistij"));
        if let Some(ending) = feminine {
            let case = match ending.as_str() {
                "a" => Case::Nominative,
                "e" => Case::Genitive,
                "i" => Case::Dative,
                "o" => Case::Accusative,
                _ => return None,
            };
            return Some(adjective("svet", true, case));
        }
        return match name.as_str() {
            "oče" => Some("sveti".to_owned()),
            "očeta" => Some("svetega".to_owned()),
            "očetu" => Some("svetemu".to_owned()),
            "obhajilo" => Some("sveto".to_owned()),
            "obhajila" => Some("svetega".to_owned()),
            _ => None,
        };
    }
    if name.chars().count() < 2 || t.is_digit(t.skip_spaces(stop)) {
        return None;
    }
    // na Sv. Višarjih
    if let Some(ending) = name.strip_prefix("višarj") {
        return ["e", "ih", "am", "ami"]
            .contains(&ending)
            .then(|| format!("svet{}", ending.replace("ami", "imi").replace("am", "im")));
    }
    // The women saints, and the feminine things that are holy
    #[rustfmt::skip]
    const HOLY_WOMEN: &[&str] = &[
        "an", "marij", "katarin", "lucij", "barbar", "helen", "jelen", "agat", "agnez", "než", "cecilij", "klar",
        "terezij", "rit", "magdalen", "margaret", "marjet", "marg", "uršul", "notburg", "apolonij", "veronik", "monik",
        "lidij", "sofij", "brigit", "elizabet", "mart", "kunigund", "radegund", "ruperti", "trojic", "družin", "zemlj",
        "gor", "mam", "hildegard", "favstin", "filomen", "genovef", "julijan", "evfemij", "eulalij", "valburg", "dorotej",
        "krištin", "kristin", "justin", "pavlin", "bernardk", "suzan", "petronil", "hem",
    ];
    // The men whose names end like a woman's
    const HOLY_MEN: &[&str] = &["luk", "matij", "tom", "kozm", "sav", "ilij", "andrij", "nikol", "bonaventur"];
    let ending_of = |stems: &[&str]| {
        ["a", "e", "i", "o"]
            .into_iter()
            .find(|ending| name.strip_suffix(ending).is_some_and(|stem| stems.contains(&stem)))
    };
    if let Some(ending) = ending_of(HOLY_WOMEN) {
        let case = match ending {
            "a" => Case::Nominative,
            "e" => Case::Genitive,
            "i" => Case::Dative,
            _ => Case::Accusative,
        };
        return Some(adjective("svet", true, case));
    }
    let at_a_place = ["v", "na", "pri", "o", "ob", "po"].contains(&governor);
    let case = match ending_of(HOLY_MEN) {
        Some("a") if governor.is_empty() || ["in", "je"].contains(&governor) => Case::Nominative,
        Some("a" | "e") => Case::Genitive,
        Some("i") if at_a_place => Case::Locative,
        Some("i") => Case::Dative,
        Some(_) if governed == Some(Case::Instrumental) => Case::Instrumental,
        Some(_) => Case::Accusative,
        None if name.ends_with("om") || name.ends_with("em") && governed == Some(Case::Instrumental) => {
            Case::Instrumental
        }
        None if name.ends_with('a') || name.ends_with('e') && !governor.is_empty() => Case::Genitive,
        // (v Bujah, Sv. Vinčenatu: a place)
        None if name.ends_with('u') && (at_a_place || governor.is_empty()) => Case::Locative,
        None if name.ends_with('u') => Case::Dative,
        None => Case::Nominative,
    };
    Some(adjective("svet", false, case))
}

/// The abbreviations that have one reading wherever they stand. In small letters, or at the
/// head of a sentence; OZ is a law and NPR a radio.
fn of_one_reading(t: Text, begin: usize, end: usize, first: &str) -> Option<(usize, String)> {
    let period = t.at(end) == b'.';
    let behind = if period { end + 1 } else { end };
    let glued = |i: usize| i > 0 && matches!(t.at(i), b'.' | b'-' | b'_' | b'/' | b'@') || t.is_word(i);
    // (www.npr.org)
    if begin > 0 && t.at(begin - 1) == b'.' || !t.str(begin, end).chars().skip(1).all(char::is_lowercase) {
        return None;
    }
    if period && first == "t" || first == "n" {
        let second = t.next_word(behind);
        let last = second.end;
        if !period || t.at(last) != b'.' || second.begin > behind + 1 {
            return None;
        }
        return match (first, second.word) {
            ("n", "pr") => Some((last + 1, "na primer".to_owned())),
            ("t", "i") if !t.is_word(last + 1) => {
                so_called(t, begin, last + 1).map(|ending| (last + 1, format!("tako imenovan{ending}")))
            }
            _ => None,
        };
    }
    if glued(behind) {
        return None;
    }
    let words = match first {
        "npr" => "na primer",
        "itd" => "in tako dalje",
        "itn" => "in tako naprej",
        "ipd" => "in podobno",
        // Novak, Kos idr. are drugi, barvanje idr. drugo
        "idr" => {
            let before = t.prev_word(begin);
            if before.capital && before.word.chars().count() > 1 { "in drugi" } else { "in drugo" }
        }
        "tj" if period => "to je",
        "oz" if period => "oziroma",
        _ => return None,
    };
    let next = t.skip_spaces(behind);
    let ends = period
        && !matches!(first, "npr" | "tj" | "oz")
        && (next >= t.len() || matches!(t.at(next), b'\n' | b'\r') || t.is_letter(next) && !t.lowercase_at(next));
    Some((if ends { end } else { behind }, words.to_owned()))
}

/// številka before its number, telefonska številka, and stran before or behind its number.
/// Their forms are SP 2001's: številka -e; stran strani, s stranjo, pl. strani, stranem,
/// straneh, stranmi.
fn number_or_page(t: Text, begin: usize, end: usize, first: &str) -> Option<(usize, String)> {
    let period = t.at(end) == b'.';
    let stop = if period { end + 1 } else { end };
    if first == "tel" {
        let number = t.next_word(stop);
        if !period || number.word != "št" || t.at(number.end) != b'.' {
            return None;
        }
        let case = case_before(t, begin, true);
        return Some((number.end + 1, format!("{} {}", adjective("telefonsk", true, case), noun("številka", case))));
    }
    if !matches!(first, "št" | "str") {
        return None;
    }
    let digit = t.skip_spaces(stop);
    let before = t.prev_word(begin);
    // (št. II is št. 2)
    let roman = first == "št" && {
        let number = t.next_word(stop).word;
        !number.is_empty() && number.bytes().all(|letter| matches!(letter, b'I' | b'V' | b'X'))
    };
    if !(t.is_digit(digit) || roman) || t.is_item_end(stop) {
        // 240 str., 1 str.
        let digits = t.digits_begin(before.end);
        let ends_there = !t.is_word(stop) && !matches!(t.at(stop), b'-' | b'_' | b'/' | b'@');
        if first != "str" || !period || !ends_there || digits == before.end || digits != before.begin {
            return None;
        }
        let count = t.str(digits, before.end);
        let one = count == "1" || count.ends_with("01");
        let words = match case_before(t, digits, false) {
            Case::Instrumental if one => "stranjo",
            Case::Nominative | Case::Accusative if one => "stran",
            Case::Dative if !one => "stranem",
            Case::Locative if !one => "straneh",
            Case::Instrumental => "stranmi",
            _ => "strani",
        };
        let ends =
            digit >= t.len() || matches!(t.at(digit), b'\n' | b'\r') || t.is_letter(digit) && !t.lowercase_at(digit);
        return Some((if ends { end } else { stop }, words.to_owned()));
    }
    if first == "št" {
        // pr. n. št. is before our era; zap. št. 5, opr. št. 7 have the preposition before both
        let mark = t.blanks_begin(begin);
        let short = if mark > 0 && t.at(mark - 1) == b'.' { t.prev_word(mark - 1) } else { t.prev_word(0) };
        if short.word == "n" {
            return None;
        }
        let abbreviated = ["zap", "opr", "kat", "inv", "ser", "mat", "dav", "vl", "dok", "ev", "reg", "arh"];
        let governed = if abbreviated.contains(&short.word.as_str()) { short.begin } else { begin };
        // An adjective before it has its ending: pod zaporedno št. 5, hišna št. 12
        #[rustfmt::skip]
        const KINDS: &[&str] = &[
            "telefonsk", "hišn", "zaporedn", "matičn", "davčn", "serijsk", "inventarn", "opraviln", "katalošk", "poštn",
            "mobiln", "parceln", "registrsk", "evidenčn", "tekoč", "vpisn", "naročilnišk", "kontaktn",
        ];
        let kind = before.word.strip_suffix(['a', 'e', 'i', 'o']).is_some_and(|stem| KINDS.contains(&stem));
        let words = match before.word.chars().next_back() {
            Some(ending) if kind => format!("številk{ending}"),
            _ => noun("številka", case_before(t, governed, true)),
        };
        return Some((stop, words));
    }
    // More than one page: str. 5–7, od str. 5 do 7 (one form), na str. 5 in 7
    let last = t.digits_end(digit);
    let link = t.skip_spaces(last);
    let word = t.next_word(last);
    let dash = ["-", "–", "—"].iter().find(|dash| t.has(link, dash)).map(|dash| link + dash.len());
    let joined = dash.or_else(|| matches!(word.word, "do" | "in" | "ter" | "ali").then_some(word.end));
    let several = joined.is_some_and(|behind| t.is_digit(t.skip_spaces(behind)));
    // s str. 7 is from it, s stráni
    let words = match case_before(t, begin, false) {
        _ if matches!(before.word.as_str(), "s" | "z") => "strani",
        Case::Dative if several => "stranem",
        Case::Locative if several => "straneh",
        Case::Instrumental if several && word.word == "in" => "stranema",
        Case::Instrumental if several => "stranmi",
        Case::Instrumental => "stranjo",
        Case::Nominative | Case::Accusative if !several => "stran",
        _ => "strani",
    };
    Some((stop, words.to_owned()))
}

/// The case of številka and stran at `begin`, from the preposition or the verb right before
/// them: pod številko, na strani, but Pojdi na stran and Pokličite na številko; Glej številko,
/// but hišo številka 12, whose number stands beside its noun (SP 2001: soba številka pet).
fn case_before(t: Text, begin: usize, is_number: bool) -> Case {
    #[rustfmt::skip]
    const VERBS: &[&str] = &[
        "glej", "glejte", "poglej", "poglejte", "odpri", "odprite", "preberi", "preberite", "beri", "berite", "izberi",
        "izberite", "vnesi", "vnesite", "vtipkaj", "vtipkajte", "zavrti", "zavrtite", "pokliči", "pokličite", "kliči",
        "kličite", "primerjaj", "primerjajte", "vpiši", "vpišite", "poišči", "poiščite", "navedi", "navedite",
        "prosim", "imam", "ima", "imamo", "imajo", "dobiš", "dobite", "nosi", "nosijo",
    ];
    // Verbs of going, calling and sending, whose na has the accusative
    #[rustfmt::skip]
    const TOWARDS: &[&str] = &[
        "pojdi", "skoči", "preskoči", "obrni", "preidi", "premakni", "vrni", "grem", "gre", "greš", "gremo", "pokliči",
        "kliči", "poklič", "klič", "pošlji", "pošljete", "pošljem", "nakaži", "nakaž", "javi", "sporoči", "zavrti",
        "telefonira",
    ];
    let before = t.prev_word(begin);
    let word = before.word.to_lowercase();
    if matches!(word.as_str(), "na" | "v" | "po") {
        let mut at = before.begin;
        for _ in 0..4 {
            let verb = t.prev_word(at);
            let small = verb.word.to_lowercase();
            if small.is_empty() {
                break;
            }
            if TOWARDS.iter().any(|stem| small.starts_with(stem)) {
                return if word == "po" { Case::Locative } else { Case::Accusative };
            }
            at = verb.begin;
        }
        return Case::Locative;
    }
    match case_of(&word) {
        Some(case) => case,
        None if is_number && VERBS.contains(&word.as_str()) => Case::Accusative,
        None => Case::Nominative,
    }
}

/// The ending of tako imenovani before the word at `at`, whose own ending shows it: t. i.
/// zelenega davka, o t. i. slabi banki, t. i. karenca, t. i. program. Nothing where it does
/// not (iz t. i. sklada and t. i. banka are spelled alike).
fn so_called(t: Text, begin: usize, at: usize) -> Option<&'static str> {
    let first = t.next_word(at);
    if first.word.chars().count() < 4 || !first.lowercase || t.is_digit(first.begin) || first.begin > at + 1 {
        return None;
    }
    let second = t.next_word(first.end);
    // t. i. pogojno zamenljivih obveznic
    let adverb = first.word.ends_with("no")
        && ["ega", "emu", "ih", "imi", "ne", "ni", "na"].iter().any(|tail| second.word.ends_with(tail))
        && !["nje", "anje", "enje"].iter().any(|tail| second.word.ends_with(tail));
    let (word, next) = if adverb { (second.word, t.next_word(second.end).word) } else { (first.word, second.word) };
    let governor = t.prev_word(begin).word.to_lowercase();
    let governed = case_of(&governor);
    let ends = |tails: &[&str]| tails.iter().any(|tail| word.ends_with(tail));
    // (sistemu, problemu and kolega are nouns)
    let noun = ends(&["stemu", "blemu", "tremu", "kolega"]);
    for ending in ["ega", "emu", "imi", "ih"] {
        if word.ends_with(ending) && !noun {
            return Some(ending);
        }
    }
    // An adjective before its noun
    let adjective = next.chars().count() > 2
        && ["n", "sk", "šk", "čk", "ov", "ev", "iv", "av", "en", "rt", "ozn", "eč", "oč", "ih", "ab", "el", "il"]
            .iter()
            .any(|stem| word.strip_suffix(['a', 'e', 'i', 'o']).is_some_and(|rest| rest.ends_with(stem)));
    match word.chars().next_back()? {
        'm' if ends(&["em"]) && governed == Some(Case::Locative) => Some("em"),
        'm' if ends(&["im"]) || ends(&["om", "em"]) && governed == Some(Case::Instrumental) => Some("im"),
        'm' if ends(&["am"]) && governed == Some(Case::Dative) => Some("im"),
        'i' if ends(&["mi"]) && governed == Some(Case::Instrumental) => Some("imi"),
        'i' => Some("i"),
        'o' => Some("o"),
        // t. i. sproščanje, but t. i. tretje vstaje
        'e' if ends(&["nje", "tje", "šče"]) && !next.ends_with('e') => Some("o"),
        'e' => Some("e"),
        'a' if adjective || ends(&["ija", "ica", "nca", "ika", "tka", "ura", "tva"]) && governed.is_none() => Some("a"),
        'a' if governed == Some(Case::Genitive) => Some("ega"),
        'u' if governed == Some(Case::Locative) => Some("em"),
        'u' => Some("emu"),
        'h' if ends(&["ah"]) => Some("ih"),
        _ if ends(&["ov", "ev", "ic", "cij"]) => Some("ih"),
        _ if ends(&["ost"]) || governed.is_some_and(|case| case != Case::Accusative) => None,
        c if !"aeiou".contains(c) => Some("i"),
        _ => None,
    }
}
