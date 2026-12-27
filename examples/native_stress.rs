//! Helper of tools/formant/stress_words.py.
//!
//! Reads one lowercase word per line from standard input and prints, per word,
//! how the Croatian front end reads it (Serbian and Bosnian have the same
//! accents), built with whatever `tables/stress.txt` holds (stress_words.py
//! builds it first with empty tables):
//!
//! ```text
//!     word  letters  accent  source
//! ```
//!
//! letters is the letter each syllable nucleus comes from (comma-separated),
//! accent the stressed syllable from 1, its tone (^ falling, / rising, '
//! neutral) and : when it is long, "-" for a word without stress. source is
//! where the accent comes from: L the word among the entries written by hand, S a
//! stem there, J an ekavian or
//! ikavian spelling read as its ijekavian word, T the table, V the rules for
//! verbs, R any other rule or none.
//!
//! ```text
//!     cargo run --release --example native_stress < words.txt
//! ```

use laprdus::formant::phones::Accent;
use laprdus::language::Language;
use laprdus::languages::Frontend;
use laprdus::languages::hr::lexicon::Lexicon;
use laprdus::languages::hr::phonemize::phonemize;
use laprdus::languages::hr::stress::StressRules;
use laprdus::text::frontend::Word;
use laprdus::text::{Frontend as _, Punctuation};
use std::io::{BufRead, Write};

fn main() -> std::io::Result<()> {
    let frontend = Frontend::new(Language::Croatian);
    let lexicon: &Lexicon = Lexicon::builtin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let letters: Vec<char> = line.chars().collect();
        let mut word = Word::new(&letters);
        phonemize(&mut word);
        let nuclei: Vec<String> = word.nucleus_letters().iter().map(usize::to_string).collect();
        let shortest = if letters.len() > 3 { letters.len() - 3 } else { 1 }.max(2);
        let stem = (shortest..=letters.len()).any(|len| lexicon.stems.contains_key(&letters[..len]));
        let source = if lexicon.exact.contains_key(&letters) {
            'L'
        } else if stem {
            'S'
        } else if lexicon.ijekavian.contains_key(&letters) {
            'J'
        } else if lexicon.common.get(&letters).is_some() {
            'T'
        } else if StressRules::new(&word, false, None).verb_form().nucleus >= 0 {
            'V'
        } else {
            'R'
        };
        // Behind another word, as in a sentence: at the head of a clause a
        // word can be a command
        let text: Vec<char> = "Riječ ".chars().chain(letters).collect();
        let utterance = frontend.process(&text, Punctuation::Period, false);
        let accents: Vec<String> = utterance
            .phones
            .iter()
            .filter(|phone| phone.word == 1 && phone.nucleus)
            .enumerate()
            .filter(|(_, phone)| phone.stressed)
            .map(|(syllable, phone)| {
                let tone = match phone.accent {
                    Accent::Falling => '^',
                    Accent::Rising => '/',
                    _ => '\'',
                };
                format!("{}{tone}{}", syllable + 1, if phone.is_long { ":" } else { "" })
            })
            .collect();
        let accent = if accents.len() == 1 { accents[0].as_str() } else { "-" };
        writeln!(out, "{line}\t{}\t{accent}\t{source}", nuclei.join(","))?;
    }
    Ok(())
}
