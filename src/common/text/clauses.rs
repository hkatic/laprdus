//! Clause segmentation: text is split at punctuation and at line breaks, and
//! every clause is spoken with the melody and the pause of what ended it.

use super::Punctuation;
use super::marks::STYLE_MARK;
use crate::params::PauseSettings;

/// One clause of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clause {
    /// The clause without the punctuation that ended it.
    pub text: Vec<char>,
    pub punct: Punctuation,
    /// Ended by a period, question mark or exclamation mark.
    pub end_of_sentence: bool,
}

impl Punctuation {
    /// The punctuation mark a character is, `None` for anything else.
    pub fn of(c: char) -> Self {
        match c {
            ',' => Self::Comma,
            '.' => Self::Period,
            '?' => Self::Question,
            '!' => Self::Exclamation,
            ';' => Self::Semicolon,
            ':' => Self::Colon,
            '…' => Self::Ellipsis,
            _ => Self::None,
        }
    }
}

impl PauseSettings {
    /// The pause after a clause ended by `punct` (ms).
    pub fn after(&self, punct: Punctuation) -> u32 {
        match punct {
            Punctuation::Comma | Punctuation::Semicolon | Punctuation::Colon => self.comma_pause_ms,
            Punctuation::Period | Punctuation::Question | Punctuation::Exclamation | Punctuation::Ellipsis => {
                self.sentence_pause_ms
            }
            Punctuation::Newline => self.newline_pause_ms,
            Punctuation::None => 0,
        }
    }
}

/// Whitespace in the sense of "what follows a clause-ending mark".
fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\n' | '\r' | '\x0C' | '\x0B' | '\u{85}' | '\u{A0}' | '\u{2000}'
            ..='\u{200B}' | '\u{2028}' | '\u{2029}' | '\u{3000}'
    )
}

/// Brackets and quotation marks: a mark followed by one of these still ends
/// the clause (`(Dobro.)`, `"Idemo!"`).
fn is_bracket_or_quote(c: char) -> bool {
    matches!(
        c,
        '(' | ')'
            | '['
            | ']'
            | '{'
            | '}'
            | '"'
            | '\''
            | '<'
            | '>'
            | '«'
            | '»'
            | '‘'
            | '’'
            | '‚'
            | '“'
            | '”'
            | '„'
            | '‹'
            | '›'
    )
}

/// A line break, in any of its encodings.
fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\x0B' | '\x0C' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// A sign that is no part of a word: an emoji, a bullet, the figure of a footnote. The marks
/// of `text::marks` and an accent on a letter are none.
fn is_sign(c: char) -> bool {
    let of_word = c.is_alphabetic() || matches!(c, '\u{300}'..='\u{36F}' | '\u{2024}' | '\u{FDD0}'..='\u{FDEF}');
    c == '*' || c >= '\u{80}' && !of_word
}

fn is_alnum(c: char) -> bool {
    c.is_ascii_alphanumeric() || c >= '\u{80}' && !is_sign(c)
}

fn is_upper(c: char) -> bool {
    c.is_ascii_uppercase() || matches!(c, 'Č' | 'Ć' | 'Đ' | 'Š' | 'Ž' | '\u{400}'..='\u{42F}')
}

/// Whether a word is an academic title or the abbreviation of one, behind which another
/// follows: dr.sc., dipl.ing., prof.dr.
pub(crate) fn is_title(word: &str) -> bool {
    const TITLES: [&str; 15] =
        ["red", "dr", "mr", "prof", "dipl", "ing", "inž", "mag", "univ", "spec", "bacc", "doc", "izv", "akad", "prim"];
    TITLES.contains(&word)
}

/// Whether the period between two words is that of an abbreviation, the word before it:
/// dr.sc., dr.med., dipl.ing., npr.on, tj.ne (ISSUES.md I-258). It then ends the clause as
/// it does before a blank; until 2026-12-29 the second word, a short one, was taken for a
/// file extension, *de er točka es ce*.
fn is_abbreviation(before: &str, label: &str) -> bool {
    #[rustfmt::skip]
    const BEHIND_TITLES: [&str; 24] = [
        "sc", "med", "vet", "oec", "iur", "stom", "dent", "phil", "theol", "rer", "nat", "art", "math", "pharm", "el",
        "techn", "stroj", "građ", "agr", "geol", "kem", "biol", "inf", "comp",
    ];
    // (npr.org is an address, spec.doc a file)
    ["npr", "tj", "tzv", "itd", "tzn", "ipd", "itn", "oz"].contains(&before)
        && !["hr", "rs", "ba", "si", "com", "org", "net", "eu"].contains(&label)
        // (red.br., ur.br., čl.st.)
        || label == "br" && ["red", "kč", "ur", "kat", "reg", "ser", "inv", "tel"].contains(&before)
        || (before, label) == ("čl", "st")
        || is_title(before) && label != "doc" && is_title(label)
        || (is_title(before) || BEHIND_TITLES.contains(&before)) && BEHIND_TITLES.contains(&label)
}

/// A single period glued to the next character stays in the clause, to be
/// read by name, only after a single letter (the dot of an abbreviation,
/// "s.a.r.s.", "U.S.A.", which the front end silences and spells) and before
/// a file extension or domain label: one to five letters or digits in one
/// case, with a letter among them, and nothing of a word after them
/// ("datoteka.txt", "pjesma.mp3", "www.index.hr", "README.TXT"), and where it
/// begins a word in one case, the name of a file or its extension (".gitignore",
/// "„.source“"). Any other
/// glued period ends the clause like one before a space; a screen reader
/// glues the items of a label that way ("Preslušano.Nestajuća poruka",
/// "1.Prvi"). A decimal point never gets here: the number converter writes it
/// as another character.
fn period_stays_in_word(text: &[char], i: usize) -> bool {
    if i + 1 >= text.len() {
        return false;
    }
    if i > 0 && is_alnum(text[i - 1]) && (i == 1 || !is_alnum(text[i - 2])) {
        return true;
    }
    let label: Vec<char> = text[i + 1..].iter().copied().take_while(|&c| is_alnum(c)).collect();
    let before = text[..i].iter().rev().take(6).take_while(|&&c| is_alnum(c)).count();
    let small = |word: &[char]| word.iter().collect::<String>().to_lowercase();
    if is_abbreviation(&small(&text[i - before..i]), &small(&label[..label.len().min(6)])) {
        return false;
    }
    let letters = || label.iter().filter(|c| !c.is_ascii_digit());
    let (upper, lower) = (letters().any(|&c| is_upper(c)), letters().any(|&c| !is_upper(c)));
    let begins_word = || {
        let before = text[..i].iter().rev().find(|&&c| !is_bracket_or_quote(c) && !is_sign(c));
        before.is_none_or(|&c| is_space(c))
    };
    // (./datoteka: the folder one is in)
    if matches!(text[i + 1], '/' | '\\') {
        return begins_word();
    }
    // (*.prečice, but Hvala .doviđenja)
    let of_file = || i > 0 && text[i - 1] == '*' || label.iter().all(char::is_ascii_alphanumeric);
    (upper || lower) && !(lower && upper) && ((1..=5).contains(&label.len()) || of_file() && begins_word())
}

/// Splits text into clauses.
///
/// A line break ends the clause, with the newline pause: the lines of a post,
/// a list or a label are phrases of their own ("Javno" / "S ponosom
/// predstavljam"), and the next line starts a sentence of its own. A run of
/// breaks and spaces (a blank line, "\r\n") is one boundary; after a mark
/// that ended the clause it adds nothing.
///
/// A run of marks ("...", "?!", ".)") is one boundary. A mark ends the clause
/// only when whitespace, a bracket or quote, a sign that is no part of a word
/// (Hvala!👍) or the end of the text follows it. A mark glued to a letter or a
/// digit is part of a word ("12:30", "Hej!ti") and stays in the clause text,
/// where the front end reads it by name; a glued period does so only in a file
/// name or after an abbreviated letter. An ellipsis always ends the clause, the
/// character and three periods alike.
pub fn split_clauses(text: &[char]) -> Vec<Clause> {
    let mut clauses = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < text.len() {
        if is_line_break(text[i]) {
            let run_end = i + 1 + text[i + 1..].iter().take_while(|&&c| is_space(c)).count();
            if !text[start..i].iter().all(|&c| is_space(c)) {
                clauses.push(Clause {
                    text: text[start..i].to_vec(),
                    punct: Punctuation::Newline,
                    end_of_sentence: false,
                });
            }
            (start, i) = (run_end, run_end);
            continue;
        }
        if Punctuation::of(text[i]) == Punctuation::None {
            i += 1;
            continue;
        }

        let run_end = i + text[i..].iter().take_while(|&&c| Punctuation::of(c) != Punctuation::None).count();
        let run = &text[i..run_end];
        let has = |punct| run.iter().any(|&c| Punctuation::of(c) == punct);
        // (Ne znam...možda: three periods are the ellipsis, whatever follows)
        let ellipsis = has(Punctuation::Ellipsis) || run.iter().filter(|&&c| c == '.').count() >= 3;
        let lone_period = run == ['.'];
        // Ne znam..možda: two typed for three; not 1..10 and [a..z]
        let letters = |at: Option<usize>| at.and_then(|at| text.get(at)).is_some_and(|c| c.is_alphabetic());
        let slip =
            run == ['.', '.'] && letters(i.checked_sub(1)) && letters(i.checked_sub(2)) && letters(Some(run_end));
        // A change of style behind the mark says nothing about it
        let ends_clause = ellipsis
            || text[run_end..]
                .iter()
                .find(|&&c| c != STYLE_MARK)
                .is_none_or(|&c| is_space(c) || is_bracket_or_quote(c) || is_sign(c))
            || slip
            || (lone_period && !period_stays_in_word(text, i));
        if ends_clause {
            let punct = if ellipsis {
                Punctuation::Ellipsis
            } else if has(Punctuation::Question) {
                Punctuation::Question
            } else if has(Punctuation::Exclamation) {
                Punctuation::Exclamation
            } else {
                Punctuation::of(text[i])
            };
            if i > start {
                clauses.push(Clause {
                    text: text[start..i].to_vec(),
                    punct,
                    end_of_sentence: matches!(
                        punct,
                        Punctuation::Period | Punctuation::Question | Punctuation::Exclamation
                    ),
                });
            }
            start = run_end;
        }
        i = run_end;
    }

    // What is left has no trailing punctuation.
    if start < text.len() {
        clauses.push(Clause { text: text[start..].to_vec(), punct: Punctuation::None, end_of_sentence: false });
    }
    clauses
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(text: &str) -> Vec<(String, Punctuation)> {
        let text: Vec<char> = text.chars().collect();
        split_clauses(&text).into_iter().map(|clause| (clause.text.into_iter().collect(), clause.punct)).collect()
    }

    #[test]
    fn marks_end_clauses_only_before_a_space() {
        use Punctuation::*;
        assert_eq!(split("Dobar dan, kako ste?"), [("Dobar dan".into(), Comma), (" kako ste".into(), Question)]);
        assert_eq!(split("u 12:30 sati"), [("u 12:30 sati".into(), None)]);
        assert_eq!(split("datoteka.txt i www.index.hr."), [("datoteka.txt i www.index.hr".into(), Period)]);
        assert_eq!(split("Preslušano.Nestajuća"), [("Preslušano".into(), Period), ("Nestajuća".into(), None)]);
        assert_eq!(split("s.a.r.s. je"), [("s.a.r.s".into(), Period), (" je".into(), None)]);
        assert_eq!(split("Što?! Da..."), [("Što".into(), Question), (" Da".into(), Ellipsis)]);
        assert_eq!(split("Javno\r\n\nS ponosom"), [("Javno".into(), Newline), ("S ponosom".into(), None)]);
        assert_eq!(split("(Dobro.) Da"), [("(Dobro".into(), Period), (") Da".into(), None)]);
        // The period of an abbreviation ends it, that of a file or an address does not (ISSUES.md I-258)
        for (text, clauses) in [
            ("dr.sc. Ivan", 3),
            ("dipl.ing.el. Ivan", 4),
            ("dr.med.vet. Ana", 4),
            ("red.prof.dr.sc. Ana", 5),
            ("npr.on", 2),
            ("ur.br. pet", 3),
            ("uol.com.br", 1),
            ("spec.doc", 1),
            ("prof.doc", 1),
            ("npr.org", 1),
            ("red.txt", 1),
            ("Prečice (*.prečice)", 1),
            ("Hvala .doviđenja", 2),
        ] {
            assert_eq!(split(text).len(), clauses, "{text}");
        }
        // Before an emoji and other signs too, and three periods before anything
        assert_eq!(split("Hvala!👍 Da"), [("Hvala".into(), Exclamation), ("👍 Da".into(), None)]);
        assert_eq!(split("Stiglo je.😀 Da"), [("Stiglo je".into(), Period), ("😀 Da".into(), None)]);
        assert_eq!(split("Je.¹ Da"), [("Je".into(), Period), ("¹ Da".into(), None)]);
        assert_eq!(split("**Napomena:** ovo"), [("**Napomena".into(), Colon), ("** ovo".into(), None)]);
        assert_eq!(split("Ne znam...možda"), [("Ne znam".into(), Ellipsis), ("možda".into(), None)]);
        assert_eq!(split("Ne znam..možda"), [("Ne znam".into(), Period), ("možda".into(), None)]);
        assert_eq!(split("od 1..10 i [a..z]").len(), 1);
        assert_eq!(split("...i još"), [("i još".into(), None)]);
        assert_eq!(split("../mapa čas.č"), [("../mapa čas.č".into(), None)]);
        // A name that begins with a period, but no typing error and no quotation before one
        assert_eq!(split("U .gitignore, („.source“)").len(), 2);
        assert_eq!(split("pokreni ./izgradi.sh i „./upiši“").len(), 1);
        assert_eq!(split("„kraj“.sljedeći red"), [("„kraj“".into(), Period), ("sljedeći red".into(), None)]);
        assert_eq!(split("Kraj .Novi red"), [("Kraj ".into(), Period), ("Novi red".into(), None)]);
    }
}
