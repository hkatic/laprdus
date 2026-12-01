//! How Polish reads the numbers of a text: reads one sentence per line from
//! standard input and prints the sentence and the text the number converter
//! makes of it:
//!
//! ```text
//!     sentence <TAB> words
//! ```
//!
//! ```text
//!     cargo run --release --example polish_numbers < sentences.txt
//! ```

use laprdus::language::Language;
use laprdus::text::numbers::NumberReader;
use std::io::{BufRead, Write};

fn main() -> std::io::Result<()> {
    let numbers = NumberReader::new(Language::Polish);
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let line = line.trim_end_matches('\r');
        writeln!(out, "{line}\t{}", numbers.convert_numbers(line))?;
    }
    Ok(())
}
