//! Direct front-end tests for Polish.

use crate::formant::phones::{Accent, Ph};
use crate::language::Language;
use crate::languages::Frontend;
use crate::prosody::{ClauseKind, Utterance};
use crate::text::numbers::NumberReader;
use crate::text::{Frontend as _, Punctuation};

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

fn polish() -> Frontend {
    Frontend::new(Language::Polish)
}

/// A clause read with letter names.
fn read(frontend: &Frontend, text: &str, punct: Punctuation) -> Utterance {
    frontend.process(&chars(text), punct, false)
}

/// The index of the stressed syllable of each word of a statement that has
/// one, counted from the word's end (1 = the last syllable).
fn stresses(frontend: &Frontend, text: &str) -> Vec<usize> {
    let utterance = read(frontend, text, Punctuation::Period);
    let mut out = Vec::new();
    let words = utterance.phones.last().map_or(0, |phone| phone.word + 1);
    for word in 0..words {
        let nuclei: Vec<_> = utterance.phones.iter().filter(|phone| phone.word == word && phone.nucleus).collect();
        if let Some(at) = nuclei.iter().position(|phone| phone.stressed) {
            out.push(nuclei.len() - at);
        }
    }
    out
}

/// The language is one of the engine's, with its own rules
#[test]
fn polish_is_a_language_of_the_engine() {
    assert_eq!(Language::parse("pl"), Some(Language::Polish));
    let frontend = polish();
    let utterance = read(&frontend, "Dobry wieczor", Punctuation::Period);
    assert!(!utterance.phones.is_empty());
    assert_eq!(utterance.kind, ClauseKind::Statement);
    // Every Polish word has the plain accent, never a tone, and no long vowel
    for phone in &utterance.phones {
        assert!(matches!(phone.accent, Accent::None | Accent::Neutral));
        assert!(!phone.is_long);
    }
}

/// The stress is on the second syllable from the end (the ZPE lesson "Zasady
/// akcentowania wyrazów w języku polskim"; Wielki słownik poprawnej
/// polszczyzny PWN)
#[test]
fn the_stress_is_on_the_second_syllable_from_the_end() {
    let frontend = polish();
    assert_eq!(stresses(&frontend, "recepta"), [2]);
    assert_eq!(stresses(&frontend, "warszawianka"), [2]);
    assert_eq!(stresses(&frontend, "dom"), [1]);
    assert_eq!(stresses(&frontend, "dobry wieczor"), [2, 2]);
}

/// Digraphs are one sound each
#[test]
fn digraphs_are_one_sound() {
    let frontend = polish();
    let sounds = |text: &str| -> Vec<Ph> {
        read(&frontend, text, Punctuation::Period).phones.iter().map(|phone| phone.ph).collect()
    };
    assert_eq!(sounds("szal"), [Ph::Sh, Ph::A, Ph::L]);
    assert_eq!(sounds("czas"), [Ph::Ch, Ph::A, Ph::S]);
    assert_eq!(sounds("chata"), [Ph::H, Ph::A, Ph::T, Ph::A]);
    assert_eq!(sounds("rzeka"), [Ph::Zh, Ph::Eh, Ph::K, Ph::A]);
    assert_eq!(sounds("dzwon"), [Ph::Dz, Ph::V, Ph::Oh, Ph::N]);
}

/// Questions: a question word makes a wh-question
#[test]
fn question_words_open_a_wh_question() {
    let frontend = polish();
    assert_eq!(read(&frontend, "Gdzie mieszkasz", Punctuation::Question).kind, ClauseKind::WhQuestion);
    assert_eq!(read(&frontend, "Czy to prawda", Punctuation::Question).kind, ClauseKind::YesNoQuestion);
    assert_eq!(read(&frontend, "To prawda", Punctuation::Question).kind, ClauseKind::YesNoQuestion);
}

/// Text of any kind is read without a panic
#[test]
fn any_text_is_read() {
    let frontend = polish();
    for text in
        ["", " ", "w", "z", "W", "123", "!?", "ąęółńśźż", "ĄĘÓŁŃŚŹŻ", "Привет", "a\u{301}\u{301}", "😀", "x q v"]
    {
        for letter_sounds in [false, true] {
            let _ = frontend.process(&chars(text), Punctuation::Period, letter_sounds);
        }
    }
    for letter in ["a", "b", "w", "y", "q", "ż", ""] {
        let _ = frontend.letter_sound(&chars(letter));
    }
}

/// The cardinal number words (SGJP; WSJP PAN)
#[test]
fn cardinal_number_words() {
    let reader = NumberReader::new(Language::Polish);
    for (number, words) in [
        ("0", "zero"),
        ("7", "siedem"),
        ("15", "piętnaście"),
        ("19", "dziewiętnaście"),
        ("21", "dwadzieścia jeden"),
        ("40", "czterdzieści"),
        ("99", "dziewięćdziesiąt dziewięć"),
        ("100", "sto"),
        ("200", "dwieście"),
        ("400", "czterysta"),
        ("900", "dziewięćset"),
        ("999", "dziewięćset dziewięćdziesiąt dziewięć"),
        ("1000", "tysiąc"),
        ("1918", "tysiąc dziewięćset osiemnaście"),
        ("2000", "dwa tysiące"),
        ("2026", "dwa tysiące dwadzieścia sześć"),
        ("5000", "pięć tysięcy"),
        ("12000", "dwanaście tysięcy"),
        ("21000", "dwadzieścia jeden tysięcy"),
        ("22000", "dwadzieścia dwa tysiące"),
        ("100000", "sto tysięcy"),
        ("1000000", "milion"),
        ("2000000", "dwa miliony"),
        ("5000000", "pięć milionów"),
        ("1000000000", "miliard"),
        ("2000000000", "dwa miliardy"),
    ] {
        assert_eq!(reader.number_to_words(number), words, "{number}");
    }
    assert_eq!(reader.convert_numbers("3,14"), "trzy przecinek czternaście");
}
