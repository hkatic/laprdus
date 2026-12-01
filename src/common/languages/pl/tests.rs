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
    assert_eq!(sounds("dzwon"), [Ph::DzPl, Ph::V, Ph::Oh, Ph::N]);
}

/// y, ś, ź and dz are phones of their own; y is a vowel between i and e
/// (Jassem 1992; Nowak 2006), the nasal glides are glides, and ś, ź, dz start
/// as the ś, ź and dz of the other languages
#[test]
fn the_polish_phones() {
    use crate::formant::phones::PhClass;
    let frontend = polish();
    let sounds = |text: &str| -> Vec<Ph> {
        read(&frontend, text, Punctuation::Period).phones.iter().map(|phone| phone.ph).collect()
    };
    assert_eq!(sounds("być"), [Ph::B, Ph::Y, Ph::Tj]);
    assert_eq!(sounds("oś"), [Ph::Oh, Ph::SoftS]);
    assert_eq!(sounds("źle"), [Ph::SoftZ, Ph::L, Ph::Eh]);
    let (y, i, e) = (Ph::Y.def(), Ph::I.def(), Ph::E.def());
    assert!(Ph::Y.is_vowel());
    assert!(y.f[0] > i.f[0] && y.f[0] < e.f[0], "F1 of y");
    assert!(y.f[1] < i.f[1] && y.f[1] < e.f[1], "F2 of y");
    assert_eq!(Ph::Wn.class(), PhClass::Glide);
    assert_eq!(Ph::Jn.class(), PhClass::Glide);
    assert_eq!(Ph::SoftS.def(), Ph::Sj.def());
    assert_eq!(Ph::SoftZ.def(), Ph::Zj.def());
    assert_eq!(Ph::DzPl.def(), Ph::Dz.def());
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
        // A number that ends in jeden takes the genitive plural of every
        // scale word
        ("21000000", "dwadzieścia jeden milionów"),
        ("101000000", "sto jeden milionów"),
        ("31000000000", "trzydzieści jeden miliardów"),
        ("22000000", "dwadzieścia dwa miliony"),
        ("12000000", "dwanaście milionów"),
        // The long scale (WSJP bilion, biliard; SGJP trylion, tryliard,
        // kwadrylion)
        ("1000000000000", "bilion"),
        ("3000000000000", "trzy biliony"),
        ("1000000000000000", "biliard"),
        ("1000000000000000000", "trylion"),
        ("5000000000000000000000", "pięć tryliardów"),
        ("1000000000000000000000000", "kwadrylion"),
    ] {
        assert_eq!(reader.number_to_words(number), words, "{number}");
    }
    assert_eq!(reader.convert_numbers("3,14"), "trzy przecinek czternaście");
}

/// The phones of a clause as text: words apart, ' before a stressed nucleus.
fn phones_of(utterance: &Utterance) -> String {
    const NAMES: [&str; Ph::COUNT] = [
        "_", "a", "e", "i", "o", "u", "@", "E", "O", "é", "ó", "ə", "w", "j", "v", "l", "lj", "m", "n", "nj", "ŋ", "r",
        "p", "b", "t", "d", "k", "g", "c", "ʣ", "č", "dž", "ć", "đ", "f", "s", "z", "š", "ž", "ɕ", "ʑ", "h", "ɣ", "y",
        "w̃", "j̃", "ś", "ź", "dz",
    ];
    let mut out = String::new();
    let mut word = None;
    for phone in &utterance.phones {
        if word != Some(phone.word) {
            if word.is_some() {
                out.push(' ');
            }
            word = Some(phone.word);
        }
        if phone.nucleus && phone.stressed {
            out.push('\'');
        }
        out.push_str(NAMES[phone.ph as usize]);
    }
    out
}

/// The phones of a statement, letters by their names.
fn phones(frontend: &Frontend, text: &str) -> String {
    phones_of(&read(frontend, text, Punctuation::Period))
}

/// The phones of a statement, letters by their sounds.
fn sounds(frontend: &Frontend, text: &str) -> String {
    phones_of(&frontend.process(&chars(text), Punctuation::Period, true))
}

/// The Polish letters are letters of the word: ą and ę do not end it, ó is
/// no o with an accent mark, ł, ń, ś, ź, ż are not folded to the letters of
/// another alphabet; written with combining marks they are the same letters
#[test]
fn the_polish_letters_are_letters_of_the_word() {
    let frontend = polish();
    for (text, expected) in [
        ("idę", "'idE"),
        ("łódź", "w'uđ"),
        ("żółć", "ž'uwć"),
        ("źdźbło", "źđbw'O"),
        ("Ąę", "'OE"),
        ("ŁÓDŹ", "w'uđ"),
        ("sa\u{328}d", "s'Od"),
        ("s\u{301}wiat", "śv'iat"),
        ("z\u{307}aba", "ž'aba"),
        ("Z\u{307}O\u{301}L\u{301}", "ž'ul"),
    ] {
        assert_eq!(phones(&frontend, text), expected, "{text}");
    }
}

/// A word in capitals is a word when it can be a Polish word (its consonants
/// begin and end the words of SGJP; two letters and a word that begins with a
/// vowel only when they are a word of SGJP), and an acronym read by the names
/// of its letters, stressed on the last, when it cannot; the acronyms as WSJP
/// gives their pronunciation (ZUS [zus], VAT [wat], UFO [Ufo], GOPR [gopr],
/// TOPR [tOpr], EFTA [Efta]; USA [u-es-A], AGD [agieDE], OSP [o-es-pE], ONZ
/// [o-enzEt], PKO [pe-ka-O], UE [u-E], UJ [ujOt]) and Dunaj's examples of the
/// stress on the last letter (Zasady poprawnej wymowy polskiej, 2006, 19:
/// peesel PSL, pekape PKP, zetenpe ZNP, peteteka PTTK)
#[test]
fn a_word_in_capitals_is_a_word_or_an_acronym() {
    let frontend = polish();
    let words = |text: &str| read(&frontend, text, Punctuation::Period).phones.last().map_or(0, |phone| phone.word + 1);
    for text in [
        "BYŁ", "PRZY", "TRZY", "DRZWI", "PRZED", "SZKŁO", "WSTĘP", "ICH", "AKT", "OKO", "ALE", "EWA", "NA", "DO", "ŻE",
        "ON", "PAN", "ZUS", "PIT", "UFO", "NATO", "GOPR", "TOPR", "EFTA",
    ] {
        assert_eq!(words(text), 1, "{text} is a word");
        assert_eq!(phones(&frontend, text), phones(&frontend, &text.to_lowercase()), "{text}");
    }
    // v is read as w (VAT [wat])
    assert_eq!(phones(&frontend, "VAT"), "v'at");
    // The names of the letters, one stress on the last (PKP pe-ka-PE)
    assert_eq!(phones(&frontend, "PKP"), "pEkap'E");
    for text in [
        "PKO", "PZU", "NVDA", "HDMI", "USB", "USA", "AGD", "OSP", "ONZ", "ATM", "IT", "UJ", "SA", "SI", "KO", "PDF",
        "PSL", "ZNP", "PTTK",
    ] {
        let utterance = read(&frontend, text, Punctuation::Period);
        let stressed: Vec<_> = utterance.phones.iter().filter(|phone| phone.stressed).collect();
        assert_eq!(stressed.len(), 1, "{text}: {}", phones_of(&utterance));
        assert!(phones_of(&utterance).ends_with(|c: char| c != ' '), "{text}");
        // The names of the letters have more sounds than the letters
        assert!(utterance.phones.len() > text.len(), "{text} is spelled: {}", phones_of(&utterance));
    }
    // Letters whose names are their sounds (UE [u-E])
    assert_eq!(phones(&frontend, "UE"), "u'E");
    // Two acronyms written apart are two, each with its stress
    let two = read(&frontend, "PKO PZU", Punctuation::Period);
    assert_eq!(two.phones.iter().filter(|phone| phone.stressed).count(), 2, "{}", phones_of(&two));
}

/// The generated tables are sorted lines without empty ones, as
/// `text::table` looks them up
#[test]
fn the_tables_are_sorted() {
    for (name, table) in [
        ("onsets", include_str!("tables/onsets.txt")),
        ("codas", include_str!("tables/codas.txt")),
        ("short", include_str!("tables/short.txt")),
    ] {
        assert!(table.ends_with('\n') && !table.contains('\r'), "{name}");
        let lines: Vec<&str> = table.lines().collect();
        assert!(lines.iter().all(|line| !line.is_empty() && line.trim() == *line), "{name}");
        assert!(lines.windows(2).all(|pair| pair[0] < pair[1]), "{name} is not sorted");
    }
}

/// Polish has no syllabic r: a word without a vowel letter is spelled (krk,
/// which is a Croatian word)
#[test]
fn a_word_without_a_vowel_is_spelled() {
    let frontend = polish();
    assert_eq!(phones(&frontend, "krk"), "kaErk'a");
    let croatian = Frontend::new(Language::Croatian);
    assert!(!phones_of(&read(&croatian, "krk", Punctuation::Period)).contains('a'));
}

/// w and z are prepositions of one consonant that lean on the next word,
/// also at the head of a clause with a capital and before nie or another
/// preposition; alone, or before a conjunction, they are letters
#[test]
fn w_and_z_lean_on_the_next_word() {
    let frontend = polish();
    assert_eq!(phones(&frontend, "w domu"), "v d'Omu");
    assert_eq!(phones(&frontend, "W domu"), "v d'Omu");
    assert_eq!(phones(&frontend, "z tobą"), "z t'ObO");
    assert_eq!(phones(&frontend, "w nie mniejszym"), "v niE mni'Ejšym");
    assert_eq!(phones(&frontend, "z ponad stu"), "z p'Onad st'u");
    // Letters: alone and before a conjunction
    assert_eq!(phones(&frontend, "w"), "v'u");
    assert_eq!(phones(&frontend, "w i z"), "v'u i z'Et");
    // ... and the letter by its sound in letter-sound mode
    assert_eq!(sounds(&frontend, "litera w"), "lit'Era v'ə");
    // www is three times the name of w, each with its stress
    assert_eq!(phones(&frontend, "www"), "v'u v'u v'u");
}

/// A letter alone is a word only where it is one (a, i, o, u)
#[test]
fn a_lone_letter_is_a_letter() {
    let frontend = polish();
    assert_eq!(phones(&frontend, "a"), "'a");
    assert_eq!(phones(&frontend, "y"), "'igrEk");
    assert_eq!(phones(&frontend, "ą"), "'O");
    // q, v and x keep their names when the letters are spelled by their sounds
    assert_eq!(sounds(&frontend, "litera q"), phones(&frontend, "litera q"));
    assert_eq!(sounds(&frontend, "litera x"), phones(&frontend, "litera x"));
    assert_eq!(sounds(&frontend, "litera v"), phones(&frontend, "litera v"));
    assert!(sounds(&frontend, "litera b").ends_with("b'ə"));
}

/// The sounds of the letters spelled alone: vowels as syllables, consonants
/// with a short vowel after them, the letters of loans none
#[test]
fn the_sounds_of_the_letters() {
    let frontend = polish();
    let sound = |letter: &str| phones_of(&frontend.letter_sound(&chars(letter)));
    assert_eq!(sound("ł"), "w'@");
    assert_eq!(sound("ż"), "ž'@");
    assert_eq!(sound("ś"), "ś'@");
    assert_eq!(sound("w"), "v'@");
    assert_eq!(sound("ó"), "'u");
    assert_eq!(sound("a"), "'a");
    for letter in ["q", "v", "x", ""] {
        assert!(frontend.letter_sound(&chars(letter)).phones.is_empty(), "{letter}");
    }
    // The letters of the Serbian and Croatian alphabets written with two
    // letters (Cyrillic љ, њ, џ) have their sounds and the names of the
    // letters they are written with
    assert_eq!(sound("lj"), "lj'@");
    assert_eq!(sound("nj"), "nj'@");
    assert_eq!(sound("dž"), "dž'@");
    assert_eq!(super::words::letter_name(&chars("lj")), "el jot");
    assert_eq!(super::words::letter_name(&chars("dž")), "de żet");
}
