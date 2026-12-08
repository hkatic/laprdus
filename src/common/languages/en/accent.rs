//! The three reference accents.

use crate::language::Language;

/// A reference accent of English. They are reference accents, the ones
/// dictionaries and textbooks describe, and no claim about how everybody in a
/// country speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Accent {
    /// General American.
    Us,
    /// Standard Southern British English, as spoken now.
    Gb,
    /// General Australian.
    Au,
}

impl Accent {
    #[cfg(test)]
    pub(crate) const ALL: [Accent; 3] = [Accent::Us, Accent::Gb, Accent::Au];

    pub(crate) fn language(self) -> Language {
        match self {
            Accent::Us => Language::EnglishUs,
            Accent::Gb => Language::EnglishGb,
            Accent::Au => Language::EnglishAu,
        }
    }

    /// The accent a language is, `None` for a language that is not English.
    pub(crate) fn of(language: Language) -> Option<Accent> {
        match language {
            Language::EnglishUs => Some(Accent::Us),
            Language::EnglishGb => Some(Accent::Gb),
            Language::EnglishAu => Some(Accent::Au),
            _ => None,
        }
    }

    /// Whether r is said after a vowel wherever it is written (car, hard).
    pub(crate) fn rhotic(self) -> bool {
        self == Accent::Us
    }

    /// The letter of the accent in the lexicon's forms: U, G, A.
    pub(crate) fn tag(self) -> u8 {
        match self {
            Accent::Us => b'U',
            Accent::Gb => b'G',
            Accent::Au => b'A',
        }
    }

    /// The accent's place in a table of three.
    pub(crate) fn index(self) -> usize {
        self as usize
    }
}
