//! Prints what the English front end makes of a text, for each accent or for
//! one: the sounds of every word in the IPA, `ˈ` and `ˌ` before a stressed
//! syllable, `.` between syllables, `|` at a short pause, `‖` between
//! clauses.
//!
//! ```text
//! cargo run --release --example english_phones -- "far away"
//! cargo run --release --example english_phones -- --locale en-AU "far away"
//! ```
//!
//! With `--rules` it reads words from the standard input, one a line, and
//! prints for each the form the letter-to-sound rules alone give it, in the
//! lexicon's notation (an empty line where they give none):
//! `tools/english/g2p.py --engine` compares that with its own reading.
//!
//! With `--texts` it reads texts the same way and prints each with what the
//! three accents make of it (`tools/english/verify.py`); with `--forms` words,
//! and the forms the lexicon has for each in the three accents with its
//! entry; with `--map` forms in the lexicon's notation, and what each is in
//! the three accents (`tools/english/wiktionary.py`).
//!
//! With `--known` it reads words the same way and prints for each how its
//! pronunciation is known in en-US, en-GB and en-AU (`en::standing_of()`):
//! the reports count the words of a text by it.

use laprdus::language::Language;
use laprdus::languages::en;

fn main() {
    let mut locale = None;
    let mut texts = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--rules" {
            use std::io::{BufRead, Write};
            let mut out = std::io::stdout().lock();
            for word in std::io::stdin().lock().lines().map_while(Result::ok) {
                let _ = writeln!(out, "{}", en::rule_form(word.trim()).unwrap_or_default());
            }
            return;
        }
        if arg == "--forms" {
            // The lexicon's forms of every word of the input in the three
            // accents, as each is said alone
            use std::io::{BufRead, Write};
            let mut out = std::io::stdout().lock();
            for word in std::io::stdin().lock().lines().map_while(Result::ok) {
                let word = word.trim().to_lowercase();
                let forms = Language::ENGLISH.map(|language| en::forms_of(&word, language).join(" | "));
                let _ = writeln!(out, "{word}\t{}\t{}", forms.join("\t"), en::entry_of(&word).unwrap_or_default());
            }
            return;
        }
        if arg == "--map" {
            // Every form of the input (the lexicon's notation) as the three
            // accents say it
            use std::io::{BufRead, Write};
            let mut out = std::io::stdout().lock();
            for form in std::io::stdin().lock().lines().map_while(Result::ok) {
                let form = form.trim();
                let said = Language::ENGLISH.map(|language| en::map_form(form, language).unwrap_or_default());
                let _ = writeln!(out, "{form}\t{}", said.join("\t"));
            }
            return;
        }
        if arg == "--texts" {
            // Every line of the input as the three accents say it, with
            // what its sentence makes of each word
            use std::io::{BufRead, Write};
            let mut out = std::io::stdout().lock();
            for text in std::io::stdin().lock().lines().map_while(Result::ok) {
                let said = Language::ENGLISH.map(|language| en::phones_of(&text, language).unwrap_or_default());
                let _ = writeln!(out, "{text}\t{}", said.join("\t"));
            }
            return;
        }
        if arg == "--known" {
            use std::io::{BufRead, Write};
            let mut out = std::io::stdout().lock();
            for word in std::io::stdin().lock().lines().map_while(Result::ok) {
                let word = word.trim().to_lowercase();
                let standing = Language::ENGLISH.map(|language| en::standing_of(&word, language).unwrap_or("-"));
                let _ = writeln!(out, "{word}\t{}", standing.join("\t"));
            }
            return;
        }
        if arg == "--locale" {
            locale = args.next().and_then(|tag| Language::parse(&tag));
        } else {
            texts.push(arg);
        }
    }
    if texts.is_empty() {
        eprintln!("usage: english_phones [--locale en-US|en-GB|en-AU] TEXT...");
        std::process::exit(2);
    }
    let languages: Vec<Language> = match locale {
        Some(language) => vec![language],
        None => Language::ENGLISH.to_vec(),
    };
    for text in &texts {
        for &language in &languages {
            match en::phones_of(text, language) {
                Some(phones) => println!("{}\t{}", language.code(), phones),
                None => println!("{}\t(not an English locale)", language.code()),
            }
        }
    }
}
