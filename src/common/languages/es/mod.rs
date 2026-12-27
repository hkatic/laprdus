//! Latin American Spanish (es-419): one cross-regional profile with seseo and
//! yeísmo.
//!
//! Written from Spanish sources alone; nothing here comes from the other
//! language folders, and the acoustics are Spanish phones of their own
//! (`phones.rs`). `docs/spanish.md` has the sources, what is measured and what
//! is provisional.

mod allophones;
mod frontend;
pub(crate) mod lexicon;
mod numerals;
mod phonemize;
pub(crate) mod phones;
mod prosody;
mod reading;
mod realization;
mod rules;
mod stress;
mod syllables;
mod text;
mod words;

pub use rules::Spanish;

#[cfg(test)]
mod tests;

/// A text as the front end reads it, one line a clause: IPA with syllables
/// (`.`) and stress (`ˈ`, `ˌ`), then the kind of the melody. For
/// `examples/spanish_phones.rs`; synthesis does not use it.
pub fn inspect(text: &str) -> Vec<String> {
    let text = text::normalize(text);
    let text = text::rewrite(&text);
    let text = crate::text::numbers::NumberReader::new(crate::language::Language::Spanish).convert_numbers(&text);
    let mut clauses = crate::text::clauses::split_clauses(&text.chars().collect::<Vec<_>>());
    text::mark_clauses(&mut clauses);
    clauses
        .iter()
        .map(|clause| {
            let (ipa, kind) = frontend::transcribe(&clause.text, clause.punct, None);
            let text: String = clause.text.iter().filter(|c| !matches!(c, '\u{FDD0}'..='\u{FDEF}')).collect();
            format!("{}\t[{ipa}]\t{kind:?}", text.trim())
        })
        .collect()
}
