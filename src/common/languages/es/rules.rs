//! Spanish, as the engine asks for it.

use super::{frontend, numerals, text, words};
use crate::formant::realization::Realization;
use crate::languages::{LanguageFrontend, Rules};
use crate::prosody::Utterance;
use crate::text::Punctuation;
use crate::text::clauses::Clause;
use crate::text::frontend::{LanguageWords, UserLexicon};
use crate::text::numbers::Grammar;
use std::borrow::Cow;
use std::sync::Arc;

/// Latin American Spanish, as the engine asks for it.
pub struct Spanish;

impl Rules for Spanish {
    fn frontend(&self) -> Box<dyn LanguageFrontend> {
        Box::new(Frontend { user: None })
    }

    fn words(&self) -> &'static dyn LanguageWords {
        &words::Words
    }

    fn numbers(&self) -> &'static dyn Grammar {
        &numerals::Numbers
    }

    fn spelled_name(&self, character: &str) -> Option<&'static str> {
        words::spelled_name(character)
    }

    fn realization(&self) -> Option<&'static dyn Realization> {
        Some(&super::realization::Spanish)
    }

    fn normalize<'a>(&self, text: &'a str) -> Cow<'a, str> {
        text::normalize(text)
    }

    fn rewrite_text<'a>(&self, text: &'a str) -> Cow<'a, str> {
        text::rewrite(text)
    }

    /// Spanish letters are spelled by their names alone: c, g, h, q, r, x and
    /// y have no one sound.
    fn letter_sounds(&self) -> bool {
        false
    }

    /// The bundled dictionaries for every language respell names in Croatian
    /// letters and name signs and emoji in Croatian.
    fn uses_shared_dictionaries(&self) -> bool {
        false
    }

    fn mark_clauses(&self, clauses: &mut [Clause]) {
        text::mark_clauses(clauses);
    }

    fn check_verb_entry(&self, _entry: &[char]) -> Result<(), &'static str> {
        Err("Spanish has word entries only")
    }
}

/// The Spanish front end with the user's accent lexicon.
struct Frontend {
    /// The user's lexicon as given, for its Spanish entries.
    user: Option<Arc<UserLexicon>>,
}

impl LanguageFrontend for Frontend {
    fn set_user_lexicon(&mut self, lexicon: Option<Arc<UserLexicon>>) {
        self.user = lexicon;
    }
}

impl crate::text::Frontend for Frontend {
    fn read(&self, text: &[char], punct: Punctuation, _letter_sounds: bool, word_pauses: bool) -> Utterance {
        let user = self.user.as_deref().map(|user| &user.spanish).filter(|lexicon| !lexicon.is_empty());
        frontend::process(text, punct, word_pauses, user)
    }

    /// There is no spelling by sounds: the letter's name.
    fn letter_sound(&self, letter: &[char]) -> Utterance {
        let name = match letter {
            [c] => words::letter_name(*c).unwrap_or_default(),
            _ => "",
        };
        frontend::process(&name.chars().collect::<Vec<_>>(), Punctuation::None, false, None)
    }
}
