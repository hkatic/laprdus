//! Slovenian.

mod abbreviations;
mod clause;
pub mod frontend;
pub mod lexicon;
pub mod marks;
pub mod nouns;
pub mod numerals;
pub mod phonemize;
pub mod readings;
mod rulers;
mod rules;
pub mod words;
mod written_out;

pub use rules::Slovenian;

#[cfg(test)]
mod fuzz;
#[cfg(test)]
mod tests;
