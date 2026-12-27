//! Polish.
//!
//! Standard contemporary Polish in its exemplary norm (norma wzorcowa). The
//! sources of every rule are named where the rule is written and collected in
//! "4b. Polish" of `docs/formant.md`: Wielki słownik języka polskiego PAN
//! (wsjp.pl) and its rules of compilation, the Zasady pisowni i interpunkcji
//! polskiej of the Rada Języka Polskiego (2026), Wielki słownik poprawnej
//! polszczyzny PWN as the two cite it, and Słownik gramatyczny języka
//! polskiego (SGJP) for the word forms.

pub mod abbreviations;
mod apart;
pub mod frontend;
pub mod lexicon;
pub mod melody;
pub mod nouns;
pub mod numerals;
pub mod phonemize;
mod rules;
pub mod stress;
pub mod words;

pub use rules::Polish;

#[cfg(test)]
mod tests;
