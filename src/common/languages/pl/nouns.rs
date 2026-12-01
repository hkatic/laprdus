//! What the agreement of a number needs to know of the word after it: the
//! class, number and cases of a noun form, and the cases a preposition takes
//! (tables generated from SGJP by `tools/formant/polish_words.py numbers`).

use crate::text::table;

/// The noun forms of Zipf frequency 2 or more with their analyses.
static NOUNS: &str = include_str!("tables/nouns.txt");

/// The prepositions with the cases they take.
static PREPOSITIONS: &str = include_str!("tables/prepositions.txt");

/// A case of the agreement (the vocative never follows a number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Instrumental,
    Locative,
}

impl Case {
    pub const ALL: [Case; 6] =
        [Case::Nominative, Case::Genitive, Case::Dative, Case::Accusative, Case::Instrumental, Case::Locative];

    /// The case's letter in the tables (n g d a i l).
    pub fn letter(self) -> char {
        ['n', 'g', 'd', 'a', 'i', 'l'][self as usize]
    }

    /// The case's name in the keys of the numeral table.
    pub fn key(self) -> &'static str {
        ["nom", "gen", "dat", "acc", "inst", "loc"][self as usize]
    }

    fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// A set of cases.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cases(u8);

impl Cases {
    fn parse(letters: &str) -> Cases {
        Cases(Case::ALL.iter().filter(|case| letters.contains(case.letter())).fold(0, |bits, case| bits | case.bit()))
    }

    pub fn has(self, case: Case) -> bool {
        self.0 & case.bit() != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// The class of a noun for the agreement: masculine personal (studenci),
/// animate (psy), inanimate (domy), neuter, feminine, and the nouns that take
/// a collective numeral (dzieci, drzwi).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Personal,
    Animate,
    Inanimate,
    Neuter,
    Feminine,
    Collective,
}

/// One analysis of a noun form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Analysis {
    pub class: Class,
    pub plural: bool,
    pub cases: Cases,
}

/// The analyses of a noun form in small letters; empty for a word the table
/// does not have.
pub fn analyses(form: &str) -> Vec<Analysis> {
    let Some(text) = table::lookup(NOUNS, form) else {
        return Vec::new();
    };
    text.split(',')
        .filter_map(|analysis| {
            let mut letters = analysis.chars();
            let class = match letters.next()? {
                'v' => Class::Personal,
                'a' => Class::Animate,
                'm' => Class::Inanimate,
                'n' => Class::Neuter,
                'f' => Class::Feminine,
                'c' => Class::Collective,
                _ => return None,
            };
            let plural = letters.next()? == 'p';
            Some(Analysis { class, plural, cases: Cases::parse(letters.as_str()) })
        })
        .collect()
}

/// The cases a preposition in small letters takes; `None` for any other
/// word.
pub fn preposition_cases(word: &str) -> Option<Cases> {
    table::lookup(PREPOSITIONS, word).map(Cases::parse)
}
