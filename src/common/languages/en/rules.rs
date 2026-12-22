//! What English gives the engine (`languages::Rules`), an accent each.

use super::accent::Accent;
use super::{frontend, numerals, realization, text, words};
use crate::formant::realization::Realization;
use crate::languages::{LanguageFrontend, Rules};
use crate::prosody::Utterance;
use crate::text::Punctuation;
use crate::text::clauses::Clause;
use crate::text::frontend::{LanguageWords, UserLexicon};
use crate::text::marks::LETTER_CODE_MARK;
use crate::text::numbers::Grammar;
use std::borrow::Cow;
use std::sync::Arc;

/// English in one accent.
pub struct English {
    accent: Accent,
}

/// General American.
pub static US: English = English { accent: Accent::Us };
/// Standard Southern British.
pub static GB: English = English { accent: Accent::Gb };
/// General Australian.
pub static AU: English = English { accent: Accent::Au };

impl Rules for English {
    fn frontend(&self) -> Box<dyn LanguageFrontend> {
        Box::new(Frontend { accent: self.accent, user: None })
    }

    fn words(&self) -> &'static dyn LanguageWords {
        match self.accent {
            Accent::Us => &words::US,
            Accent::Gb => &words::GB,
            Accent::Au => &words::AU,
        }
    }

    fn numbers(&self) -> &'static dyn Grammar {
        match self.accent {
            Accent::Us => &numerals::US,
            Accent::Gb => &numerals::GB,
            Accent::Au => &numerals::AU,
        }
    }

    fn spelled_name(&self, character: &str) -> Option<&'static str> {
        words::spelled_name(character, self.accent)
    }

    fn realization(&self) -> Option<&'static dyn Realization> {
        Some(match self.accent {
            Accent::Us => &realization::US,
            Accent::Gb => &realization::GB,
            Accent::Au => &realization::AU,
        })
    }

    /// English spelling is not phonemic: a letter has no one sound, so the
    /// letters are spelled by their names in both spelling modes.
    fn letter_sounds(&self) -> bool {
        false
    }

    /// The bundled dictionaries for every language are Croatian.
    fn uses_shared_dictionaries(&self) -> bool {
        false
    }

    fn mark_clauses(&self, clauses: &mut [Clause]) {
        text::mark_clauses(clauses, self.accent);
    }

    fn check_verb_entry(&self, _entry: &[char]) -> Result<(), &'static str> {
        Err("an English accent lexicon has word entries only")
    }

    fn normalize<'a>(&self, text: &'a str) -> Cow<'a, str> {
        text::normalize(text)
    }

    fn rewrite_text<'a>(&self, text: &'a str) -> Cow<'a, str> {
        text::rewrite(text)
    }
}

/// The English front end of an accent, with the user's own entries.
struct Frontend {
    accent: Accent,
    user: Option<Arc<UserLexicon>>,
}

impl LanguageFrontend for Frontend {
    fn set_user_lexicon(&mut self, lexicon: Option<Arc<UserLexicon>>) {
        self.user = lexicon;
    }
}

impl crate::text::Frontend for Frontend {
    fn read(&self, text: &[char], punct: Punctuation, _letter_sounds: bool, word_pauses: bool) -> Utterance {
        frontend::process(text, punct, self.accent, word_pauses, self.user.as_deref())
    }

    /// English has no spelling by sounds: the letter's name.
    fn letter_sound(&self, letter: &[char]) -> Utterance {
        let mut text = Vec::with_capacity(letter.len() * 2);
        for &c in letter {
            text.extend([LETTER_CODE_MARK, c]);
        }
        frontend::process(&text, Punctuation::None, self.accent, false, self.user.as_deref())
    }
}
