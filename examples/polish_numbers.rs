//! How Polish reads the numbers and abbreviations of a text: reads one
//! sentence per line from standard input and prints the sentence and the
//! text the language's rewriting (abbreviations, Roman numerals) and the
//! number converter make of it, as the engine prepares it:
//!
//! ```text
//!     sentence <TAB> words
//! ```
//!
//! ```text
//!     cargo run --release --example polish_numbers < sentences.txt
//! ```

use laprdus::language::Language;
use laprdus::languages::Frontend;
use laprdus::text::numbers::NumberReader;
use std::io::{BufRead, Write};

fn main() -> std::io::Result<()> {
    let numbers = NumberReader::new(Language::Polish);
    let frontend = Frontend::new(Language::Polish);
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let line = line.trim_end_matches('\r');
        let normalized = frontend.normalize(line);
        let rewritten = frontend.rewrite_text(&normalized);
        writeln!(out, "{line}\t{}", numbers.convert_numbers(&rewritten))?;
    }
    Ok(())
}
