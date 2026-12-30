//! Croatian: the text front end (letter-to-sound rules, stress, lexicon),
//! the numerals, the names of the letters and symbols, and the voices.

mod abbreviations;
mod clause;
pub mod concatenative;
pub mod english;
pub mod formant;
pub mod frontend;
pub mod lexicon;
mod metres;
pub mod numerals;
pub mod phonemize;
mod rulers;
pub mod stress;
pub mod verbs;
pub mod words;
mod written_out;

use super::{LanguageFrontend, Rules};
use crate::text::clauses::Clause;
use crate::text::frontend::LanguageWords;
use crate::text::numbers::Grammar;

/// Croatian, as the engine asks for it.
pub struct Croatian;

impl Rules for Croatian {
    fn frontend(&self) -> Box<dyn LanguageFrontend> {
        Box::new(frontend::Frontend::new())
    }

    fn words(&self) -> &'static dyn LanguageWords {
        &words::Words
    }

    fn numbers(&self) -> &'static dyn Grammar {
        &numerals::Numbers
    }

    fn mark_clauses(&self, clauses: &mut [Clause]) {
        abbreviations::mark_clauses(clauses);
    }

    fn check_verb_entry(&self, entry: &[char]) -> Result<(), &'static str> {
        verbs::VerbRoot::check_entry(entry)
    }
}
