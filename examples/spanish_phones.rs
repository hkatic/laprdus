//! Prints how the Spanish front end reads a text: one line a clause, with the
//! clause as the number converter left it, its sounds in IPA with syllables
//! and stress, and the kind of its melody. Nothing is synthesized.
//!
//! ```bash
//! cargo run --release --example spanish_phones -- "¿Cómo está Rafael?"
//! echo "un vaso, la vaca" | cargo run --release --example spanish_phones
//! ```

use std::io::{BufRead, stdin};

fn main() {
    let text: Vec<String> = std::env::args().skip(1).collect();
    let print = |text: &str| laprdus::languages::es::inspect(text).iter().for_each(|clause| println!("{clause}"));
    if text.is_empty() {
        stdin().lock().lines().map_while(Result::ok).for_each(|line| print(&line));
    } else {
        print(&text.join(" "));
    }
}
