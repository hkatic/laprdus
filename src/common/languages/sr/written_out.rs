//! The abbreviations that are written out before the numbers and the clauses are read: br.
//! before a number (Ulica br. 5) and the academic titles dr. sc., mr. sc., dipl. ing. and
//! their like (the maintainer's decision of 2026-12-29, ISSUES.md I-332). Until then the
//! century's st. was the only one (`numerals.rs`); every other is read as it is written.
//!
//! The same text in `hr`, `sr` and `bs`; what differs is in [`Titles`].

use crate::text::numbers::scan::{Text, latin};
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

/// The text with br. and the academic titles written out.
pub(super) fn write_out<'a>(text: &'a str, titles: &Titles) -> Cow<'a, str> {
    let t = Text::new(text);
    let mut out = String::new();
    let mut copied = 0;
    let mut i = 0;
    // Where the last number of br. ended, and its case: između br. 5 i br. 10
    let mut last: Option<(usize, Case)> = None;
    while i < t.len() {
        if !t.is_word(i) || t.is_digit(i) {
            i += 1;
            continue;
        }
        let word = t.next_word(i);
        let begin = i;
        i = word.end.max(i + 1);
        // Everything that is written out begins with b, d or m, in either script
        if word.word.len() > 8 || !apart(t, begin) {
            continue;
        }
        let first = latin(word.word).to_lowercase();
        let written = match first.as_str() {
            "br" => number_sign(t, begin, word.end, last).map(|(from, to, word, case)| {
                last = Some((t.digits_end(t.skip_spaces(to)), case));
                (from, to, word)
            }),
            "dr" | "mr" | "dipl" => title(t, begin, word.end, &first, titles).map(|(to, words)| (begin, to, words)),
            _ => None,
        };
        let Some((from, to, words)) = written.filter(|&(from, ..)| from >= copied) else { continue };
        out.push_str(t.str(copied, from));
        if from > 0 && t.at(from - 1) == b'.' {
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
    let behind_name = comma > 0 && t.at(comma - 1) == b',';
    let names = if behind_name { names_before(t, comma - 1) } else { names_after(t, stop) };
    let (is_woman, shown) = person(&names, behind_name);
    let governed = if behind_name { None } else { case_of(&governor(t, begin)) };
    let case = governed.or(shown).unwrap_or(Case::Nominative);

    let mut words = String::new();
    if graduated {
        words.push_str("diplomiran");
        words.push_str(match (is_woman, case) {
            (false, Case::Nominative) => "i",
            (false, Case::Genitive | Case::Accusative) => "og",
            (false, Case::Locative) => "om",
            (false, Case::Instrumental) => "im",
            (true, Case::Nominative) => "a",
            (true, Case::Genitive) => "e",
            (true, Case::Accusative) => "u",
            (true, Case::Locative) => "oj",
            (true, Case::Instrumental) => "om",
        });
        words.push(' ');
    }
    let noun = if is_woman { woman.as_str() } else { man };
    match noun.strip_suffix('a') {
        Some(stem) => {
            words.push_str(stem);
            words.push_str(match case {
                Case::Nominative => "a",
                Case::Genitive => "e",
                Case::Accusative => "u",
                Case::Locative => "i",
                Case::Instrumental => "om",
            });
        }
        None if case == Case::Nominative => words.push_str(noun),
        None => {
            words.push_str(if noun == "magistar" { "magistr" } else { noun });
            words.push_str(match case {
                Case::Locative => "u",
                Case::Instrumental => "om",
                _ => "a",
            });
        }
    }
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

/// The word that governs the title at `begin`, before the other titles: s prof. dr. sc. Anom.
fn governor(t: Text, begin: usize) -> String {
    const TITLES: [&str; 9] = ["prof", "doc", "akad", "izv", "red", "dr", "mr", "sc", "pred"];
    let mut at = begin;
    for _ in 0..4 {
        let mark = t.blanks_begin(at);
        if mark == 0 || t.at(mark - 1) != b'.' {
            break;
        }
        let word = t.prev_word(mark - 1);
        if !TITLES.contains(&latin(&word.word).to_lowercase().as_str()) {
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
        if t.at(at) == b'.' || t.at(at) == b'-' {
            at += 1;
        }
        let word = t.next_word(at);
        if word.word.is_empty() || t.is_digit(word.begin) {
            break;
        }
        if !word.lowercase {
            names.push(latin(word.word).to_lowercase());
        } else if !names.is_empty() || t.at(word.end) != b'.' {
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

/// Whether a name is a woman's, and the case it shows. The given name decides, and where a
/// woman's is spelled like a case of a man's, the last name: Ivana Horvat, Ivana Horvata.
/// The lists are the given names of hr500k 2.0 (CLARIN.SI, CC BY-SA 4.0) and of
/// `tools/formant/persons.tsv`, and their like.
fn person(names: &[String], behind_name: bool) -> (bool, Option<Case>) {
    // Men's names that end like a woman's, or like a case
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
    // Women's names that are no case of a man's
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
        "marija", "marijeta", "marinela", "marta", "maša", "melina", "melita", "merima", "mia", "mila", "milena",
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
    // Women's names that are one, so that only their other cases show a woman
    #[rustfmt::skip]
    const SHARED: &[&str] = &[
        "adriana", "aleksandra", "alena", "antonija", "bojana", "branislava", "branka", "daniela", "danijela",
        "darija", "davora", "dorijana", "dragana", "dragoslava", "franka", "gordana", "ivana", "jadranka", "josipa",
        "julija", "kristijana", "krunoslava", "marijana", "marina", "martina", "mihaela", "mihaila", "mira",
        "miroslava", "nina", "patricija", "petra", "romana", "sandra", "silvana", "silvija", "slavka", "stanislava",
        "stjepana", "tomislava", "valentina", "vedrana", "vladimira", "zdenka", "zdravka", "zorana", "zvonka",
        "željka",
    ];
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
    if names.len() == 1 {
        // (dr. sc. Horvatu; a last name alone shows no gender)
        return match given {
            _ if WOMEN.contains(&given) => (true, Some(Case::Nominative)),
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
                return (false, None);
            }
            (true, Some(if last == 'e' { Case::Genitive } else { Case::Locative }))
        }
        Some('u') if family.ends_with('u') => (false, Some(Case::Locative)),
        Some('u') => (true, Some(Case::Accusative)),
        _ if ends(given, &["om", "em"]) => (!ends(family, &["om", "em", "im"]), Some(Case::Instrumental)),
        _ => (false, None),
    }
}
