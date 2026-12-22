//! Polish, as the engine asks for it: the front end with the user's accent
//! entries, the number words and the hooks of the number converter.

use super::frontend::{self, Polish as Words};
use super::{numerals, words};
use crate::languages::{Announcements, LanguageFrontend, Rules};
use crate::prosody::Utterance;
use crate::text::Punctuation;
use crate::text::frontend::{LanguageWords, UserLexicon};
use crate::text::numbers::Grammar;
use std::borrow::Cow;
use std::sync::Arc;

/// Polish, as the engine asks for it.
pub struct Polish;

impl Rules for Polish {
    fn frontend(&self) -> Box<dyn LanguageFrontend> {
        Box::new(Frontend { user: None })
    }

    fn words(&self) -> &'static dyn LanguageWords {
        &Words
    }

    fn numbers(&self) -> &'static dyn Grammar {
        &numerals::Numbers
    }

    fn spelled_name(&self, character: &str) -> Option<&'static str> {
        words::spelled_name(character)
    }

    /// Polish letters are spelled by their names, never by their sounds:
    /// the spelling is not phonemic (ch, cz, rz, ó, the soft ci, si ...),
    /// and "spelling in Polish goes with a vowel: be, gie, ka, fał; z is
    /// zet" (the Polish tester, 2026-12-02).
    fn letter_sounds(&self) -> bool {
        false
    }

    fn check_verb_entry(&self, _entry: &[char]) -> Result<(), &'static str> {
        Err("Polish has word entries only")
    }

    fn announcements(&self) -> &'static Announcements {
        &frontend::ANNOUNCEMENTS
    }

    fn normalize<'a>(&self, text: &'a str) -> Cow<'a, str> {
        frontend::compose_text(text)
    }

    fn rewrite_text<'a>(&self, text: &'a str) -> Cow<'a, str> {
        super::abbreviations::rewrite(text)
    }
}

/// The Polish front end with the user's accent lexicon.
struct Frontend {
    /// The user's lexicon as given, for its Polish entries.
    user: Option<Arc<UserLexicon>>,
}

impl LanguageFrontend for Frontend {
    fn set_user_lexicon(&mut self, lexicon: Option<Arc<UserLexicon>>) {
        self.user = lexicon;
    }
}

impl crate::text::Frontend for Frontend {
    fn read(&self, text: &[char], punct: Punctuation, letter_sounds: bool, word_pauses: bool) -> Utterance {
        // The user's entries for Polish, when there are any
        let user = self.user.as_deref().map(|user| &user.polish).filter(|lexicon| !lexicon.is_empty());
        frontend::process(text, punct, letter_sounds, word_pauses, user)
    }

    fn letter_sound(&self, letter: &[char]) -> Utterance {
        frontend::letter_sound(letter)
    }
}
