//! What the front ends of all the languages share: the word model and the
//! tokenizer, the letters, the lexicon notation, the user's accent lexicon,
//! and the flattening of a clause's words into one string of phones.
//!
//! A language's front end (`crate::languages`) supplies the letter-to-sound
//! rules, the stress and the clitics between the tokenizer and the
//! flattening, and tells the shared code what it needs to know of the
//! language through [`LanguageWords`].

pub mod letters;
pub mod notation;
pub mod sounds;
pub mod syllables;
pub mod tokenizer;
pub mod user_lexicon;
pub mod utterance;

#[cfg(test)]
mod tests;

pub use letters::{is_foreign_letter, is_letter_name, letter_name, spelling_letter};
pub use notation::LexEntry;
pub use user_lexicon::{Report, UserLexicon};

use crate::formant::phones::{Accent, Ph, Phone};

/// The letters of a language as the shared tokenizer and the spelling see
/// them.
pub struct Alphabet {
    /// Letters of the language besides a to z and č, ć, đ, š, ž, taken as
    /// they are written (Polish ą, ę, ó, ł ...), before a letter with an
    /// accent mark is taken as its base letter with the mark and a letter of
    /// another alphabet is rewritten.
    pub letters: &'static [char],
    /// The letters that are vowels.
    pub vowels: &'static [char],
    /// Letters of other alphabets, which are spelled by their names also
    /// when letters are spelled by their sounds. Where w is one of them, its
    /// name is two words (duplo ve, dvojni ve) and www is read with the name
    /// of v ([`Alphabet::w_is_a_letter`]).
    pub foreign: &'static [char],
    /// Whether an r between consonants carries a syllable (prst, krv), so
    /// that a word without a vowel letter is a word and no abbreviation.
    pub syllabic_r: bool,
    /// The consonant a letter stands for when it is sounded alone, given as
    /// `spelling_letter()` gives it (one letter, or two that are one letter
    /// of the alphabet: lj, nj, dž); `Ph::Sil` for anything else.
    pub consonant: fn(&[char]) -> Ph,
}

impl Alphabet {
    /// The alphabets of Croatian, Serbian, Bosnian and Slovenian as the
    /// shared code knows them: a to z with č, ć, đ, š, ž; q, w, x, y foreign;
    /// lj, nj, dž letters of their own; the syllabic r.
    pub const SOUTH_SLAVIC: Alphabet = Alphabet {
        letters: &[],
        vowels: &['a', 'e', 'i', 'o', 'u'],
        foreign: &['q', 'w', 'x', 'y'],
        syllabic_r: true,
        consonant: letters::letter_consonant,
    };

    /// A letter of the alphabet's own beyond a to z and č, ć, đ, š, ž, or
    /// one of those.
    pub fn is_letter(&self, c: char) -> bool {
        letters::is_base_letter(c) || self.letters.contains(&c)
    }

    /// A vowel letter of the alphabet.
    pub fn is_vowel(&self, c: char) -> bool {
        self.vowels.contains(&c)
    }

    /// A letter of another alphabet (as `spelling_letter()` gives it).
    pub fn is_foreign(&self, letter: &[char]) -> bool {
        matches!(letter, [c] if self.foreign.contains(c))
    }

    /// Whether w is a letter of the language, with a sound and a one-word
    /// name (Polish wu), and not a foreign one.
    pub fn w_is_a_letter(&self) -> bool {
        !self.foreign.contains(&'w')
    }

    /// A consonant letter, or two letters that are one consonant letter.
    pub fn is_consonant(&self, letter: &[char]) -> bool {
        (self.consonant)(letter) != Ph::Sil
    }
}

/// What the tokenizer and the reading of letters and abbreviations ask of a
/// language.
pub trait LanguageWords {
    /// The name of a symbol read wherever it stands inside a clause (".",
    /// ":", "%").
    fn symbol_name(&self, c: char) -> Option<&'static str>;
    /// The name of a letter ("b" -> "be"); empty for anything else.
    fn letter_name(&self, letter: &[char]) -> &'static str;
    fn is_proclitic(&self, w: &[char]) -> bool;
    fn is_enclitic(&self, w: &[char]) -> bool;
    /// A preposition of one consonant, which leans on the next word (s, k).
    fn is_consonant_preposition(&self, w: &[char]) -> bool;
    /// Whether a preposition of one consonant leans on this word, the next
    /// one. Not on an enclitic (unless it is also a full pronoun) and not on
    /// a proclitic but ne (s ne malo truda): before those the consonant is a
    /// letter (S i M).
    fn preposition_leans_on(&self, w: &[char]) -> bool {
        let enclitic = self.is_enclitic(w) && !self.is_pronoun_after_preposition(w);
        !enclitic && !(self.is_proclitic(w) && !letters::eq(w, "ne"))
    }
    /// An enclitic's spelling that is also the full pronoun a preposition
    /// takes (Slovenian v vas, k nam): a consonant preposition leans on it
    /// as on any word. No language but Slovenian says so.
    fn is_pronoun_after_preposition(&self, _w: &[char]) -> bool {
        false
    }
    /// Whether a preposition of one consonant stands before the small word `next`, which
    /// `after` follows: s te strane, s i bez šećera, Slovenian z že obstoječim. Before
    /// any other clitic the consonant is a letter (S je slovo; ISSUES.md I-318).
    fn preposition_takes(&self, _next: &[char], _after: &[char]) -> bool {
        false
    }
    /// Whether a capital consonant behind a dash opens a sentence as a preposition:
    /// Ljubljana - V četrtek (Slovenian; ISSUES.md I-318).
    fn capital_preposition_behind_dash(&self) -> bool {
        false
    }
    /// A real word of two letters, vowel and consonant, which in capitals is
    /// not an abbreviation (ON, IZ), where the shared rules of
    /// `tokenizer::needs_spelling()` decide.
    fn is_short_word(&self, w: &[char]) -> bool;
    /// Whether the names of this language's letters are letter names also
    /// while another language is spoken. Croatian, Serbian, Bosnian and
    /// Slovenian share theirs: a user's spelling entry "be" for b, or "ša" for
    /// š, is merely the letter's name in all four, whichever of them it was
    /// written for, and gives way to the letter's sound when letters are
    /// spelled by their sounds. A language whose names are something else in
    /// the others (the Polish zet, gie, jot, the Spanish jota, ese, uve) keeps
    /// them to itself.
    fn shares_letter_names(&self) -> bool {
        true
    }
    /// The letters of the language.
    fn alphabet(&self) -> &'static Alphabet {
        &Alphabet::SOUTH_SLAVIC
    }
    /// Whether a word is read letter by letter as an abbreviation
    /// (`Some(true)`) or as a word (`Some(false)`), where the language
    /// decides it; `None` leaves it to the shared rules of
    /// `tokenizer::needs_spelling()`.
    fn spells_out(&self, _word: &Word) -> Option<bool> {
        None
    }
    /// The letter a character stands for when it is spelled, where the
    /// language has one of its own (Polish ż, which the shared rules fold
    /// to ž); `None` leaves it to `letters::spelling_letter()`.
    fn spelling_letter(&self, _c: char) -> Option<Vec<char>> {
        None
    }
    /// Whether three letters in capitals, two consonants and a vowel, are a word
    /// (SVE, TKO, PRO) and no abbreviation spelled by its letters (FBI, NBA, GPU;
    /// ISSUES.md I-202). A language that does not say reads them all as words.
    fn is_short_ccv_word(&self, _w: &[char]) -> bool {
        true
    }
    /// Whether three letters in capitals with an r between two consonants are a word
    /// (TRG, KRV) and no abbreviation (CRM, DRM, CRC, HRK; ISSUES.md I-260). A language
    /// that does not say reads them all as words.
    fn is_short_crc_word(&self, _w: &[char]) -> bool {
        true
    }
    /// Whether four or five letters in capitals with no vowel behind the first one or two
    /// are a word (OBRT, USKRS) and no abbreviation (EBRD, OECD, ADSL; ISSUES.md I-316).
    fn is_short_vccc_word(&self, _w: &[char]) -> bool {
        true
    }
    /// Whether four or five letters in capitals begin with three consonants as a word of
    /// the language does, besides the clusters that end in a sonorant (STRAH, SKLOP).
    fn opens_word(&self, _w: &[char]) -> bool {
        false
    }
    /// Whether an l with an apostrophe behind a word is li: *Je l' dolaziš?*, *Da l' zna*
    /// (Croatian, Serbian, Bosnian; ISSUES.md I-261).
    fn elides_li(&self) -> bool {
        false
    }
    /// A word that in capitals is an abbreviation spelled by its letters,
    /// though it could be read (Croatian HRT, hrt). No language but
    /// Croatian has one.
    fn is_acronym(&self, _w: &[char]) -> bool {
        false
    }
}

/// No real word is this long; splitting keeps one runaway token from
/// becoming a single enormous prosodic word.
pub const MAX_WORD_LETTERS: usize = 48;

/// One word of a clause on its way from letters to phones.
#[derive(Clone, Debug, Default)]
pub struct Word {
    /// Plain lowercase letters.
    pub w: Vec<char>,
    /// Accent marks per letter.
    pub marks: Vec<u8>,
    pub all_caps: bool,
    /// Written with a capital first letter ("Pula").
    pub capitalized: bool,

    pub phones: Vec<Phone>,
    /// Letter index of each phone.
    pub letter: Vec<usize>,
    /// Phone index of each syllable nucleus.
    pub nuclei: Vec<usize>,
    /// Index into `nuclei`.
    pub stress: Option<usize>,
    pub accent: Accent,
    /// 0 clitic, 1 function word, 2 content word.
    pub prominence: u8,
    pub clitic: bool,
    pub explicit_stress: bool,
    /// Do not reinterpret a user's lexical accent.
    pub user_accent: bool,
    /// Part of a spelled-out abbreviation.
    pub letter_name: bool,
    /// A lone letter spoken by its sound ("Obrisano B").
    pub letter_sound: bool,
    /// A letter's name that keeps its accent (www, https, w).
    pub own_accent: bool,
    /// The first letter of an abbreviation written as one word.
    pub word_start: bool,
    /// One word with the previous ("ne znam", tiflo-).
    pub joined: bool,
    /// Written together with what stands before it: the letters of USB and
    /// s.a.r.s., the parts of ElevenLabs and s-klasa, the number of A17. No
    /// pause between words stands before it.
    pub attached: bool,
    /// A letter of a dotted abbreviation ("s.a.r.s.").
    pub spell: bool,
    /// A hyphen follows directly ("s-klasa").
    pub before_hyphen: bool,
    /// The l of an elided li ("Je l' dolaziš?"): no letter to be named.
    pub elided: bool,
    /// After an opening quote or bracket ("„S tobom").
    pub after_opening: bool,
    /// The first word of a screen reader's item behind another one ("gumb   Zatvori").
    pub after_item: bool,
    /// Behind a mark that is no blank: "3) A onda", "Ljubljana - V četrtek".
    pub after_mark: bool,
    /// ... which is a dash with blanks around it.
    pub after_dash: bool,
    /// ... or a mark written on to it that opens nothing: %s, m/s, -s.
    pub after_glued_mark: bool,
    /// Spelled with x, q, w or y ("Wi" in Wi-Fi).
    pub foreign: bool,
    /// Part of a word with inner capitals ("ElevenLabs").
    pub camel: bool,
    /// ... written together with the part before it.
    pub camel_join: bool,
    /// Read as an English word.
    pub english: bool,
    /// The letters of a designation glued to a number ("A17", "AB12").
    pub code: bool,
    /// A short pause stands before the word (`MINOR_BREAK_MARK`).
    pub break_before: bool,
    /// ... the longer one between two items (`ITEM_BREAK_MARK`).
    pub item_break: bool,
    /// How many changes of style (`STYLE_MARK`) stand before the word. A word
    /// a language makes of another may leave it at 0: `finish_utterance()`
    /// gives it that of the word before it.
    pub style: u16,
    /// The letters as written, before x, q, w, y are rewritten.
    pub spelled: Vec<char>,
    /// Letter of `spelled` each letter of `w` comes from.
    pub origin: Vec<usize>,
}

impl Word {
    pub fn new(text: &[char]) -> Self {
        Self { w: text.to_vec(), marks: vec![0; text.len()], prominence: 2, ..Self::default() }
    }

    /// An empty word, as the tokenizer starts one.
    fn empty() -> Self {
        Self::new(&[])
    }

    /// Whether an accent mark was written on any letter.
    pub fn is_marked(&self) -> bool {
        self.marks.iter().any(|&mark| mark != 0)
    }

    pub fn add_phone(&mut self, ph: Ph, letter: usize, nucleus: bool) {
        if nucleus {
            self.nuclei.push(self.phones.len());
        }
        self.phones.push(Phone { ph, nucleus, ..Phone::default() });
        self.letter.push(letter);
    }

    /// The phone of syllable `k`.
    pub fn nucleus_mut(&mut self, k: usize) -> Option<&mut Phone> {
        self.nuclei.get(k).and_then(|&at| self.phones.get_mut(at))
    }

    pub fn set_long(&mut self, k: usize, long: bool) {
        if let Some(phone) = self.nucleus_mut(k) {
            phone.is_long = long;
        }
    }

    /// Takes the length from every syllable.
    pub fn shorten(&mut self) {
        for k in 0..self.nuclei.len() {
            self.set_long(k, false);
        }
    }

    /// The letter of `w` each syllable's nucleus comes from.
    pub fn nucleus_letters(&self) -> Vec<usize> {
        self.nuclei.iter().filter_map(|&at| self.letter.get(at).copied()).collect()
    }
}
