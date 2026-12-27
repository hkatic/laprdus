//! How the Slovenian front end reads a sentence: the helper of
//! tools/formant/slovenian_suk.py, and a quick look at a listener's report.
//!
//! Reads one sentence per line from standard input and prints, per line, the
//! sentence as the engine prepares it (numbers as words, clauses split at the
//! punctuation and marked for one another) and its phones in the notation of
//! the tests of `src/common/languages/sl/tests.rs`: words apart, `'` before a
//! stressed nucleus, `:` after a long one, `E` `O` the open e and o, `é` `ó`
//! the close ones, `ə` the schwa, `w` the l or v that is [w]; clauses are
//! separated by ` | `:
//!
//! ```text
//!     sentence <TAB> phones
//! ```
//!
//! ```text
//!     cargo run --release --example slovenian_stress < sentences.txt
//! ```
//!
//! An optional argument names another language (`hr`, `sr`, `bs`): its front
//! end reads the lines, and the mark before a stressed nucleus also gives its
//! tone, as the lexicon writes it: `^` falling, `/` rising, `'` neutral (the
//! Slovenian output, which has no tones, is unchanged).

use laprdus::formant::phones::{Accent, Ph};
use laprdus::language::Language;
use laprdus::languages::Frontend;
use laprdus::text::clauses::split_clauses;
use laprdus::text::numbers::NumberReader;
use laprdus::text::{Frontend as _, Punctuation};
use std::io::{BufRead, Write};

const NAMES: [&str; Ph::IPl as usize + 1] = [
    "_", "a", "e", "i", "o", "u", "@", "E", "O", "é", "ó", "ə", "w", "j", "v", "l", "lj", "m", "n", "nj", "ŋ", "r",
    "p", "b", "t", "d", "k", "g", "c", "dz", "č", "dž", "ć", "đ", "f", "s", "z", "š", "ž", "ś", "ź", "h", "ɣ", "y",
    "w̃", "j̃", "ɕ", "ʑ", "dz̪", "l", "l", "ɲ", "i",
];

fn main() -> std::io::Result<()> {
    let language = match std::env::args().nth(1) {
        Some(tag) => Language::parse(&tag).unwrap_or_else(|| panic!("unknown language {tag}")),
        None => Language::Slovenian,
    };
    let tones = language != Language::Slovenian;
    let frontend = Frontend::new(language);
    let numbers = NumberReader::new(language);
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let line = line.trim_end_matches('\r');
        let text: Vec<char> = numbers.convert_numbers(line).chars().collect();
        let mut clauses = split_clauses(&text);
        frontend.mark_clauses(&mut clauses);
        let mut row = String::new();
        for (k, clause) in clauses.iter().enumerate() {
            if k > 0 {
                row.push_str(" | ");
            }
            let punct: Punctuation = clause.punct;
            let utterance = frontend.process(&clause.text, punct, false);
            let mut word = None;
            for phone in &utterance.phones {
                if word != Some(phone.word) {
                    if word.is_some() {
                        row.push(' ');
                    }
                    word = Some(phone.word);
                }
                if phone.nucleus && phone.stressed {
                    row.push(match phone.accent {
                        Accent::Falling if tones => '^',
                        Accent::Rising if tones => '/',
                        _ => '\'',
                    });
                }
                row.push_str(NAMES[phone.ph as usize]);
                if phone.nucleus && phone.is_long {
                    row.push(':');
                }
            }
        }
        writeln!(out, "{line}\t{row}")?;
    }
    Ok(())
}
