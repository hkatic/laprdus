//! How the Polish front end reads a sentence: the helper of the cross-check
//! of tools/formant/polish_words.py, and a quick look at a tester's report.
//!
//! Reads one sentence per line from standard input and prints, per line, the
//! sentence and its phones in the notation of the tests of
//! `src/common/languages/pl/tests.rs`: words apart, `'` before a stressed
//! nucleus, `E` `O` the vowels e and o, `y` [ɨ], `w` [u̯] (ł), `v` the w,
//! `w̃` `j̃` the nasal glides, `ś` `ź` `ć` `đ` the soft consonants, `š` `ž`
//! `č` `dž` the hard ones, `ŋ` the velar n; clauses are separated by ` | `:
//!
//! ```text
//!     sentence <TAB> phones
//! ```
//!
//! With `--ipa` the phones are written in the IPA of WikiPron's broad Polish
//! transcriptions, a space between every two, words apart by ` . `, and
//! without the stress:
//!
//! ```text
//!     cargo run --release --example polish_phones < sentences.txt
//!     cargo run --release --example polish_phones -- --ipa < words.txt
//! ```

use laprdus::formant::phones::Ph;
use laprdus::language::Language;
use laprdus::languages::Frontend;
use laprdus::text::clauses::split_clauses;
use laprdus::text::numbers::NumberReader;
use laprdus::text::{Frontend as _, Punctuation};
use std::io::{BufRead, Write};

const NAMES: [&str; Ph::COUNT] = [
    "_", "a", "e", "i", "o", "u", "@", "E", "O", "é", "ó", "ə", "w", "j", "v", "l", "lj", "m", "n", "nj", "ŋ", "r",
    "p", "b", "t", "d", "k", "g", "c", "ʣ", "č", "dž", "ć", "đ", "f", "s", "z", "š", "ž", "ɕ", "ʑ", "h", "ɣ", "y", "w̃",
    "j̃", "ś", "ź", "dz",
];

/// The phones in IPA (those Polish does not use as the nearest symbol).
const IPA: [&str; Ph::COUNT] = [
    "_", "a", "e", "i", "o", "u", "ə", "ɛ", "ɔ", "e", "o", "ə", "w", "j", "v", "l", "ʎ", "m", "n", "ɲ", "ŋ", "r", "p",
    "b", "t", "d", "k", "ɡ", "ts", "dz", "tʂ", "dʐ", "tɕ", "dʑ", "f", "s", "z", "ʂ", "ʐ", "ɕ", "ʑ", "x", "ɣ", "ɨ", "w̃",
    "j̃", "ɕ", "ʑ", "dz",
];

fn main() -> std::io::Result<()> {
    let ipa = std::env::args().any(|arg| arg == "--ipa");
    let frontend = Frontend::new(Language::Polish);
    let numbers = NumberReader::new(Language::Polish);
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let line = line.trim_end_matches('\r');
        let text: Vec<char> = numbers.convert_numbers(line).chars().collect();
        let clauses = split_clauses(&text);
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
                        row.push_str(if ipa { " . " } else { " " });
                    }
                    word = Some(phone.word);
                } else if ipa {
                    row.push(' ');
                }
                if ipa {
                    row.push_str(IPA[phone.ph as usize]);
                } else {
                    if phone.nucleus && phone.stressed {
                        row.push('\'');
                    }
                    row.push_str(NAMES[phone.ph as usize]);
                }
            }
        }
        writeln!(out, "{line}\t{row}")?;
    }
    Ok(())
}
