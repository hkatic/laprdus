//! Polish letters to phones for one word, and the place of its stress.
//!
//! This is the skeleton of the first step: every letter and digraph by its
//! usual sound, and the stress on the second syllable from the end, the rule
//! of the language (Zasady akcentowania wyrazów w języku polskim, Zintegrowana
//! Platforma Edukacyjna; Wielki słownik poprawnej polszczyzny PWN). The rules
//! of position (the nasal vowels, voicing, the softening i), the exceptions
//! and the lexicon follow in the next steps.

use crate::formant::phones::{Ph, Phone};
use crate::text::frontend::letters::MARK_STRESS;

/// One word turned into phones.
#[derive(Clone, Debug, Default)]
pub struct WordPhones {
    pub phones: Vec<Phone>,
    /// Letter index of each phone.
    pub letter: Vec<usize>,
    /// Phone index of each syllable nucleus.
    pub nuclei: Vec<usize>,
    /// The index into `nuclei` of the stressed syllable (`None` only for a
    /// word without a vowel).
    pub stress: Option<usize>,
}

impl WordPhones {
    fn add(&mut self, ph: Ph, letter: usize, nucleus: bool) {
        if nucleus {
            self.nuclei.push(self.phones.len());
        }
        self.letter.push(letter);
        self.phones.push(Phone { ph, nucleus, ..Phone::default() });
    }
}

/// The vowel a letter stands for; `Ph::Sil` for a consonant letter.
pub fn vowel(c: char) -> Ph {
    match c {
        'a' => Ph::A,
        'e' | 'ę' => Ph::Eh,
        'i' => Ph::I,
        'y' => Ph::Y,
        'o' | 'ą' => Ph::Oh,
        'u' | 'ó' => Ph::U,
        _ => Ph::Sil,
    }
}

/// The consonant a letter stands for by itself; `Ph::Sil` for anything else.
/// The letters of other alphabets that a Polish text may hold are read as the
/// nearest Polish sounds: v as w, q as k, č, š, ž, đ as cz, sz, ż, dź.
pub fn consonant(c: char) -> Ph {
    match c {
        'b' => Ph::B,
        'c' => Ph::C,
        'ć' => Ph::Tj,
        'č' => Ph::Ch,
        'd' => Ph::D,
        'đ' => Ph::Dj,
        'f' => Ph::F,
        'g' => Ph::G,
        'h' => Ph::H,
        'j' => Ph::J,
        'k' | 'q' => Ph::K,
        'l' => Ph::L,
        'ł' => Ph::W,
        'm' => Ph::M,
        'n' => Ph::N,
        'ń' => Ph::Nj,
        'p' => Ph::P,
        'r' => Ph::R,
        's' => Ph::S,
        'ś' => Ph::SoftS,
        'š' => Ph::Sh,
        't' => Ph::T,
        'v' | 'w' => Ph::V,
        'z' => Ph::Z,
        'ź' => Ph::SoftZ,
        'ż' | 'ž' => Ph::Zh,
        _ => Ph::Sil,
    }
}

/// The syllables of a word: its vowel letters. Polish has no syllabic
/// consonants.
pub fn syllable_count(word: &[char]) -> usize {
    word.iter().filter(|&&c| vowel(c) != Ph::Sil).count()
}

/// Letters to phones for one word. `marks` has the accent marks of each
/// letter (`MARK_STRESS` ...), which win over the rule.
pub fn phonemize(word: &[char], marks: &[u8]) -> WordPhones {
    let mut out = WordPhones::default();
    let at = |i: usize| word.get(i).copied().unwrap_or('\0');
    let mut i = 0;
    while i < word.len() {
        let c = word[i];
        let next = at(i + 1);
        let digraph = match (c, next) {
            ('c', 'h') => Some(Ph::H),
            ('c', 'z') => Some(Ph::Ch),
            ('s', 'z') => Some(Ph::Sh),
            ('r', 'z') => Some(Ph::Zh),
            ('d', 'z') => Some(Ph::DzPl),
            ('d', 'ż' | 'ž') => Some(Ph::Dzh),
            ('d', 'ź') => Some(Ph::Dj),
            _ => None,
        };
        if let Some(ph) = digraph {
            out.add(ph, i, false);
            i += 2;
            continue;
        }
        let ph = vowel(c);
        if ph != Ph::Sil {
            out.add(ph, i, true);
            i += 1;
            continue;
        }
        match consonant(c) {
            _ if c == 'x' => {
                out.add(Ph::K, i, false);
                out.add(Ph::S, i, false);
            }
            Ph::Sil => {}
            ph => out.add(ph, i, false),
        }
        i += 1;
    }

    // The stress: a mark written in the text, or the second syllable from
    // the end
    let marked = (0..out.nuclei.len()).rev().find(|&k| {
        let letter = out.letter[out.nuclei[k]];
        marks.get(letter).is_some_and(|&mark| mark & MARK_STRESS != 0)
    });
    out.stress = marked.or(match out.nuclei.len() {
        0 => None,
        syllables => Some(syllables.saturating_sub(2)),
    });
    out
}
