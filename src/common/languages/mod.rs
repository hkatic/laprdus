//! The languages Laprdus speaks, one folder each.
//!
//! Everything a language needs lives under its code: the text front end
//! (letter-to-sound rules, stress, lexicon), the number words and their
//! grammar, the names of the letters and symbols, and its voices (`formant`,
//! `concatenative`). The folders do not use one another: Croatian, Serbian
//! and Bosnian each have their own copy of the rules they have in common.
//!
//! A language tells the engine what it has by implementing [`Rules`]. Adding
//! a language is adding its folder here, its name to
//! [`crate::language::Language`], and one line to [`rules`].

pub mod bs;
pub mod en;
pub mod es;
pub mod hr;
pub mod pl;
pub mod sl;
pub mod sr;

#[cfg(test)]
mod tests;

use crate::formant::realization::Realization;
use crate::language::Language;
use crate::prosody::Utterance;
use crate::text::Punctuation;
use crate::text::clauses::Clause;
use crate::text::frontend::{LanguageWords, UserLexicon};
use crate::text::numbers::Grammar;
use std::borrow::Cow;
use std::sync::Arc;

/// What a language gives the engine.
pub(crate) trait Rules: Sync {
    /// A front end of the language: one clause of text to phones.
    fn frontend(&self) -> Box<dyn LanguageFrontend>;

    /// The names of the letters and symbols and the short words of the
    /// language, for the shared tokenizer and the spelling of letters.
    fn words(&self) -> &'static dyn LanguageWords;

    /// The number words and the grammar of numbers in a sentence.
    fn numbers(&self) -> &'static dyn Grammar;

    /// The language's own name of a digit, mark or symbol when it is
    /// spelled, where it has one; the bundled spelling dictionary, whose
    /// names are Croatian, names the rest.
    fn spelled_name(&self, _character: &str) -> Option<&'static str> {
        None
    }

    /// What a letter is spelled as by sounds, where its sound alone is not
    /// enough: the text read for it, in which the letter standing alone is
    /// its sound (Slovenian ć, a letter Slovenian does not have: "mehki ć").
    /// `None` for the sound alone. `letter` is as `spelling_letter()` gives
    /// it.
    fn spelled_by_sound(&self, _letter: &[char]) -> Option<&'static str> {
        None
    }

    /// How the phones of a language with a sound of its own are rendered, for
    /// the utterances that name the language in `Utterance::realized_by`;
    /// `None` for the values of `ClauseBuilder`.
    fn realization(&self) -> Option<&'static dyn Realization> {
        None
    }

    /// Whether the letters of the language may be spelled by their sounds
    /// ("bə", "zə"): only where the spelling is phonemic, a letter for a
    /// sound, as in Croatian, Serbian, Bosnian and Slovenian. A language
    /// whose letters do not stand for one sound each (Polish; English, if it
    /// comes) and Spanish are spelled by the names of their letters whatever
    /// the spelling mode says, and the settings screens hide the switch while
    /// one of them is the language chosen (the maintainer's rule of
    /// 2026-12-02, after the Polish tester's report: "spelling in Polish goes
    /// with a vowel: be, gie, zet").
    fn letter_sounds(&self) -> bool {
        true
    }

    /// Whether the bundled dictionaries for every language (pronunciation,
    /// spelling, emoji), whose entries are Croatian, apply while the language
    /// is spoken. Its own bundled ones and all of the user's always do.
    fn uses_shared_dictionaries(&self) -> bool {
        true
    }

    /// Marks the clauses of a text for what the front end, which sees one
    /// clause at a time, cannot see.
    fn mark_clauses(&self, _clauses: &mut [Clause]) {}

    /// What is wrong with a verb entry of the user's accent lexicon, if the
    /// language cannot use it.
    fn check_verb_entry(&self, entry: &[char]) -> Result<(), &'static str>;

    /// The words the screen readers of the language announce a capital
    /// letter and a deleted character with, where the engine's shared lists
    /// lack them.
    fn announcements(&self) -> &'static Announcements {
        &Announcements::NONE
    }

    /// The text of a request as the language reads it, before anything else
    /// does (the announcements of a screen reader, the spelling, the
    /// dictionaries): Polish letters written with combining marks are made
    /// the letters. The default leaves the text as it is.
    fn normalize<'a>(&self, text: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(text)
    }

    /// The text with what the language reads in its own way written out,
    /// after the dictionaries and before the numbers: Polish abbreviations
    /// (np., ul., prof.) and Roman numerals. The default leaves the text as
    /// it is.
    fn rewrite_text<'a>(&self, text: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(text)
    }
}

/// The words a screen reader says around a character it announces: a capital
/// letter ("veliko N", "cap N") or a deleted character ("Tekst w je
/// izbrisan"). The engine knows those of Croatian, Serbian, Bosnian,
/// Slovenian and English for every language; a language adds its own. The
/// words are written in small letters, in the letters of the language.
pub struct Announcements {
    /// The first word before a capital letter.
    pub capital_first: &'static [&'static str],
    /// The words that may follow it before the letter.
    pub capital_more: &'static [&'static str],
    /// The words before and after a deleted character.
    pub deleted: &'static [(&'static [&'static str], &'static [&'static str])],
}

impl Announcements {
    /// No words of the language's own: the shared lists alone.
    pub const NONE: Announcements = Announcements { capital_first: &[], capital_more: &[], deleted: &[] };
}

/// A language's front end, with the user's accent entries.
pub(crate) trait LanguageFrontend: crate::text::Frontend + Send + Sync {
    /// Uses the user's accent entries for the language; `None` removes them.
    fn set_user_lexicon(&mut self, lexicon: Option<Arc<UserLexicon>>);
}

/// The rules of a language.
pub(crate) fn rules(language: Language) -> &'static dyn Rules {
    match language {
        Language::Croatian => &hr::Croatian,
        Language::Serbian => &sr::Serbian,
        Language::Bosnian => &bs::Bosnian,
        Language::Slovenian => &sl::Slovenian,
        Language::Polish => &pl::Polish,
        Language::Spanish => &es::Spanish,
        Language::EnglishUs => &en::US,
        Language::EnglishGb => &en::GB,
        Language::EnglishAu => &en::AU,
    }
}

/// The text front end of the language spoken.
pub struct Frontend {
    rules: &'static dyn Rules,
    frontend: Box<dyn LanguageFrontend>,
}

impl Frontend {
    pub fn new(language: Language) -> Self {
        let rules = rules(language);
        Self { rules, frontend: rules.frontend() }
    }

    /// Uses the user's accent entries for this language; `None` removes them.
    pub fn set_user_lexicon(&mut self, lexicon: Option<Arc<UserLexicon>>) {
        self.frontend.set_user_lexicon(lexicon);
    }

    /// The language's own name of a digit, mark or symbol when it is
    /// spelled, where it has one; the bundled spelling dictionary, whose
    /// names are Croatian, names the rest.
    pub fn spelled_name(&self, character: &str) -> Option<&'static str> {
        self.rules.spelled_name(character)
    }

    /// What a letter is spelled as by sounds, where its sound alone is not
    /// enough: the text read for it, in which the letter standing alone is
    /// its sound (Slovenian ć: "mehki ć"); `None` for the sound alone.
    pub fn spelled_by_sound(&self, letter: &[char]) -> Option<&'static str> {
        self.rules.spelled_by_sound(letter)
    }

    /// Whether the letters of the language may be spelled by their sounds
    /// ([`Rules::letter_sounds`]); the names otherwise, in every mode.
    pub fn letter_sounds(&self) -> bool {
        self.rules.letter_sounds()
    }

    /// Whether the bundled dictionaries for every language apply.
    pub fn uses_shared_dictionaries(&self) -> bool {
        self.rules.uses_shared_dictionaries()
    }

    /// Marks the clauses of a text for what the front end, which sees one
    /// clause at a time, does not see, where the language needs that.
    pub fn mark_clauses(&self, clauses: &mut [Clause]) {
        self.rules.mark_clauses(clauses);
    }

    /// What the tokenizer and the spelling ask of the language: its letters
    /// and their names.
    pub fn words(&self) -> &'static dyn LanguageWords {
        self.rules.words()
    }

    /// The language's own words of a screen reader's announcements.
    pub fn announcements(&self) -> &'static Announcements {
        self.rules.announcements()
    }

    /// The text of a request as the language reads it ([`Rules::normalize`]).
    pub fn normalize<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.rules.normalize(text)
    }

    /// The language's own rewriting of a text ([`Rules::rewrite_text`]).
    pub fn rewrite_text<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.rules.rewrite_text(text)
    }
}

impl crate::text::Frontend for Frontend {
    /// A lone letter in the text is its sound only where the spelling mode
    /// asks for it and the language allows it ([`Rules::letter_sounds`]).
    fn read(&self, text: &[char], punct: Punctuation, letter_sounds: bool, word_pauses: bool) -> Utterance {
        self.frontend.read(text, punct, letter_sounds && self.rules.letter_sounds(), word_pauses)
    }

    fn letter_sound(&self, letter: &[char]) -> Utterance {
        self.frontend.letter_sound(letter)
    }
}
