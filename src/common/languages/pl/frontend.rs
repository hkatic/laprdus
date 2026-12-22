//! The Polish clause: the shared tokenizer and clause structure, with the
//! letter-to-sound rules, the stress and the clitics of this folder. Polish
//! stress is dynamic and its vowels have no length: every word has a plain
//! (neutral) accent.

use std::borrow::Cow;

use super::lexicon::{self, Lexicon};
use super::phonemize::{self, consonant, phonemize, syllable_count, vowel};
use super::{melody, stress, words};
use crate::formant::phones::{Accent, Ph, Phone};
use crate::prosody::Utterance;
use crate::text::frontend::letters::{self, MARK_STRESS, is_one_of, to_lower};
use crate::text::frontend::tokenizer::{expand_words, join_camel, phonemize_letter_sound_in, tokenize};
use crate::text::frontend::utterance::{self, ensure_accent, finish_utterance, pauses_between};
use crate::text::frontend::{Alphabet, LanguageWords, Word};
use crate::text::{Punctuation, cyrillic, table};

/// The consonants that begin a Polish word (generated from SGJP by
/// `tools/formant/polish_words.py capitals`; see `spells_out()`).
static ONSETS: &str = include_str!("tables/onsets.txt");

/// The consonants that end a Polish word (the same).
static CODAS: &str = include_str!("tables/codas.txt");

/// The words of two letters and the words of up to five letters that begin
/// with a vowel (the same).
static SHORT: &str = include_str!("tables/short.txt");

/// The Polish alphabet: 32 letters, a to z without q, v, x, with ą, ć, ę,
/// ł, ń, ó, ś, ź, ż, and q, v, x in loans not adapted to Polish spelling
/// (A. Wolański, "Współczesny polski alfabet", Poradnia Językowa PWN,
/// 18.09.2019); the vowels a, ą, e, ę, i, o, ó, u, y (Rada Języka Polskiego,
/// Zasady pisowni i interpunkcji polskiej, 2026, 2.1-2.3: the oral vowels a,
/// e, o, i, y, the u written u and ó, the nasal vowels written ą and ę). q,
/// v and x are named also when the letters are spelled by their sounds. ch,
/// cz, dz, dź, dż, rz and sz are written with two letters each and are no
/// letters of their own; w is a letter with a sound of its own, named wu.
static ALPHABET: Alphabet = Alphabet {
    letters: &['ą', 'ę', 'ó', 'ł', 'ń', 'ś', 'ź', 'ż'],
    vowels: &['a', 'ą', 'e', 'ę', 'i', 'o', 'ó', 'u', 'y'],
    foreign: &['q', 'v', 'x'],
    syllabic_r: false,
    consonant: letter_consonant,
};

/// The consonant a letter stands for when it is sounded alone; the letters
/// of loans, q, v, x, have none and are named. The letters of the Serbian
/// and Croatian alphabets written with two letters (lj, nj, dž, from the
/// Cyrillic љ, њ, џ and the ligatures) have the sounds the other languages
/// give them.
fn letter_consonant(letter: &[char]) -> Ph {
    match *letter {
        ['q' | 'v' | 'x'] => Ph::Sil,
        [c] => consonant(c),
        _ => letters::letter_consonant(letter),
    }
}

/// What the shared tokenizer asks of Polish.
pub struct Polish;

impl LanguageWords for Polish {
    fn symbol_name(&self, c: char) -> Option<&'static str> {
        words::symbol_name(c)
    }

    fn letter_name(&self, letter: &[char]) -> &'static str {
        words::letter_name(letter)
    }

    fn is_proclitic(&self, w: &[char]) -> bool {
        words::is_proclitic(w)
    }

    fn is_enclitic(&self, w: &[char]) -> bool {
        words::is_enclitic(w)
    }

    /// Polish has w and z (w domu, z tobą); their forms with a vowel, we and
    /// ze, are words like any other.
    fn is_consonant_preposition(&self, w: &[char]) -> bool {
        words::is_consonant_preposition(w)
    }

    /// Before a conjunction the consonant is a letter (w i z), and before
    /// się, mi, cię, go, mu, by; before any other word it is a preposition,
    /// also before a preposition or nie (z ponad stu, w nie mniejszym
    /// stopniu).
    fn preposition_leans_on(&self, w: &[char]) -> bool {
        !words::is_conjunction(w) && !words::is_enclitic(w)
    }

    /// Polish decides in `spells_out()`; a word of the table of short words.
    fn is_short_word(&self, w: &[char]) -> bool {
        table::contains(SHORT, &w.iter().collect::<String>())
    }

    /// zet, gie, jot, wu, igrek are names of letters in Polish alone: in a
    /// user's spelling entry of another language they are words.
    fn shares_letter_names(&self) -> bool {
        false
    }

    fn alphabet(&self) -> &'static Alphabet {
        &ALPHABET
    }

    fn spells_out(&self, word: &Word) -> Option<bool> {
        spells_out(word)
    }

    fn spelling_letter(&self, c: char) -> Option<Vec<char>> {
        let lower = to_lower(c);
        ALPHABET.letters.contains(&lower).then(|| vec![lower])
    }
}

/// The words of a screen reader's announcements in Polish: NVDA says a
/// capital letter as "duże A" (its Polish translation of "cap %s", NVDA
/// 2026.3.1), TalkBack as "wielka litera A" (`template_capital_letter`) and
/// a deleted character as "Usunięto a" (`template_text_removed`, TalkBack
/// 16.2, values-pl).
pub(super) static ANNOUNCEMENTS: crate::languages::Announcements = crate::languages::Announcements {
    capital_first: &["duże", "wielka"],
    capital_more: &["litera"],
    deleted: &[(&["usunięto"], &[])],
};

/// The consonants and vowels of a word as the tables write them: a digraph
/// (ch, cz, dz, dź, dż, rz, sz) is one consonant, and the letters of loans
/// are the Polish ones they are read as, v as w, q as k, x as k and s (VAT,
/// VIP, QUIZ, BOX are words). `tools/formant/polish_words.py` (`units()`)
/// does the same.
fn units(w: &[char]) -> Vec<String> {
    const DIGRAPHS: &[&str] = &["ch", "cz", "dz", "dź", "dż", "rz", "sz"];
    let mut out = Vec::with_capacity(w.len() + 1);
    let mut i = 0;
    while i < w.len() {
        if i + 1 < w.len() && is_one_of(&w[i..i + 2], DIGRAPHS) {
            out.push(w[i..i + 2].iter().collect());
            i += 2;
            continue;
        }
        match w[i] {
            'v' => out.push("w".into()),
            'q' => out.push("k".into()),
            'x' => out.extend(["k".into(), "s".into()]),
            c => out.push(c.into()),
        }
        i += 1;
    }
    out
}

/// Whether a word is read letter by letter, as an acronym.
///
/// A letter alone is a word only where it is one: the conjunctions a, i, the
/// prepositions o, u (w and z, which lean on the next word, are taken by the
/// tokenizer before it asks). A word written in capitals of up to five
/// letters is read as WSJP gives the pronunciation of acronyms (Wielki
/// słownik języka polskiego PAN; ZUS [zus], PIT [pit], VAT [wat], PAN [pan],
/// UFO [Ufo]; OSP [o-es-pE], ONZ [o-enzEt], USA [u-es-A], AGD [agieDE], PKO
/// [pe-ka-O], PZU [pe-zet-U], UE [u-E], UJ [ujOt], ABW, AWF, NFZ, PCK, PSL):
///
/// - two letters, and a word that begins with a vowel, are a word when they
///   are a word of SGJP (NA, DO, ŻE, ON, ICH, AKT, OKO, ALE, EWA; the table
///   `SHORT`), letters otherwise;
/// - a word that begins with a consonant is a word when it has a vowel and
///   begins and ends with consonants that begin and end the words of SGJP
///   (BYŁ, PRZY, TRZY, DRZWI, SZKŁO, WSTĘP; the tables `ONSETS` and `CODAS`),
///   letters otherwise (PKO, PZU, NVDA, HDMI: no Polish word begins with pk,
///   pz, nv, hd);
/// - a few acronyms are read against these patterns, as WSJP gives them:
///   OSP by its letters (a form of ospa is spelled so), GOPR [gopr], TOPR
///   [tOpr], EFTA [Efta] and AIDS [ajts] as words (WSJP entries 95413,
///   72241, 96136, 93744, 1876; the Rada Języka Polskiego writes toprowiec
///   and declines EFTA as a noun: Zasady pisowni i interpunkcji polskiej,
///   7.2, 7.1.5; AIDS's reading is an entry of `lexicon::HAND_ENTRIES`);
///   DNA (WSJP 1920 deenA), CIA, NGO, SSO, DOC and DOTM by their letters,
///   which the patterns would read as words, PFRON as a word (WSJP 97561
///   [pEfron], the lexicon's `pfron=pefron`);
/// - the initialisms of RHVoice's Polish list (github.com/RHVoice/Polish,
///   `userdict/src/dict.txt`, the entries marked `/i`) by their letters in
///   small letters too (usb, nvda, pzu, hdmi): the Polish tester's report of
///   2026-12-02 ("abbreviations are read with these letter names too"), and
///   with them the abbreviations of that list, doc, etc, itd, itp and odp,
///   which Polish reads as the words they stand for (the maintainer's answer
///   of 2026-12-02: RHVoice's reading for now; `abbreviations.rs` keeps
///   their periods). Not dna, a form of dno, which the list has in capitals.
///
/// Other text, in small letters or longer, is left to the shared rules.
fn spells_out(word: &Word) -> Option<bool> {
    const LETTERS: &[&str] = &["cia", "dna", "doc", "dotm", "ngo", "osp", "sso"];
    const WORDS: &[&str] = &["aids", "efta", "gopr", "pfron", "topr"];
    const INITIALISMS: &[&str] = &[
        "agd", "ak", "awf", "ax", "axm", "ccir", "cia", "cpu", "dcim", "dlna", "doc", "docx", "dotm", "edc", "edp",
        "edt", "efsi", "ert", "etc", "hdmi", "itd", "itp", "lte", "msi", "nba", "ngo", "nvda", "nzoz", "ocr", "odp",
        "odt", "olx", "omr", "onz", "opp", "ovh", "pge", "pko", "pzu", "rna", "sso", "tpsa", "uac", "uia", "umcs",
        "upc", "upnp", "usa", "usb", "usd", "ussd", "utf", "uv", "uw", "uwp", "uwr", "ux",
    ];
    let w = &word.w[..];
    if w.len() == 1 {
        return Some(!is_one_of(w, &["a", "i", "o", "u"]));
    }
    if is_one_of(w, INITIALISMS) {
        return Some(true);
    }
    if !word.all_caps || w.len() > 5 {
        return None;
    }
    if is_one_of(w, LETTERS) {
        return Some(true);
    }
    if is_one_of(w, WORDS) {
        return Some(false);
    }
    let parts = units(w);
    let is_vowel = |part: &String| {
        let mut letters = part.chars();
        matches!((letters.next(), letters.next()), (Some(c), None) if ALPHABET.is_vowel(c))
    };
    let (Some(first), Some(last)) = (parts.iter().position(is_vowel), parts.iter().rposition(is_vowel)) else {
        return Some(true);
    };
    if w.len() == 2 || first == 0 {
        return Some(!table::contains(SHORT, &w.iter().collect::<String>()));
    }
    let begins = table::contains(ONSETS, &parts[..first].join(" "));
    let ends = last + 1 == parts.len() || table::contains(CODAS, &parts[last + 1..].join(" "));
    Some(!(begins && ends))
}

/// [`compose`] for the text of a request: the same text when it has no
/// combining mark that makes a Polish letter.
pub fn compose_text(text: &str) -> Cow<'_, str> {
    if text.contains(['\u{301}', '\u{307}', '\u{328}']) {
        let chars: Vec<char> = text.chars().collect();
        Cow::Owned(compose(&chars).into_iter().collect())
    } else {
        Cow::Borrowed(text)
    }
}

/// Polish letters written with combining marks, as some text has them: a or
/// e and an ogonek (U+0328), c, n, o, s or z and an acute (U+0301), z and a
/// dot above (U+0307), small and capital, are the letters ą, ę, ć, ń, ó, ś,
/// ź, ż. Any other mark stays, an accent mark for the stress.
pub fn compose(text: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    let mut chars = text.iter().copied().peekable();
    while let Some(c) = chars.next() {
        let composed = chars.peek().and_then(|&mark| match (c, mark) {
            ('a', '\u{328}') => Some('ą'),
            ('A', '\u{328}') => Some('Ą'),
            ('e', '\u{328}') => Some('ę'),
            ('E', '\u{328}') => Some('Ę'),
            ('c', '\u{301}') => Some('ć'),
            ('C', '\u{301}') => Some('Ć'),
            ('n', '\u{301}') => Some('ń'),
            ('N', '\u{301}') => Some('Ń'),
            ('o', '\u{301}') => Some('ó'),
            ('O', '\u{301}') => Some('Ó'),
            ('s', '\u{301}') => Some('ś'),
            ('S', '\u{301}') => Some('Ś'),
            ('z', '\u{301}') => Some('ź'),
            ('Z', '\u{301}') => Some('Ź'),
            ('z', '\u{307}') => Some('ż'),
            ('Z', '\u{307}') => Some('Ż'),
            _ => None,
        });
        match composed {
            Some(letter) => {
                out.push(letter);
                chars.next();
            }
            None => out.push(c),
        }
    }
    out
}

/// The sound of one letter alone, for spelling by sounds: a vowel letter as a
/// stressed syllable, a consonant letter as the consonant and a short neutral
/// vowel ("bə"). q, v and x have no sound of their own and are named. ą and
/// ę alone keep their nasal glide, as their names do.
pub fn letter_sound(letter: &[char]) -> Utterance {
    let mut utt = utterance::letter_sound_in(letter, vowel, &ALPHABET);
    if matches!(letter, ['ą' | 'ę']) {
        push_nasal_glide(&mut utt.phones);
    }
    utt
}

/// The nasal glide [w̃] after the vowel of ą or ę said alone.
fn push_nasal_glide(phones: &mut Vec<Phone>) {
    if let Some(&vowel) = phones.last() {
        phones.push(Phone { ph: Ph::Wn, nucleus: false, stressed: false, ..vowel });
    }
}

/// One clause of Polish text to phones, with the user's accent entries.
pub fn process(
    text: &[char],
    punct: Punctuation,
    letter_sounds: bool,
    word_pauses: bool,
    user: Option<&Lexicon>,
) -> Utterance {
    // The melody and the final lengthening of Polish ("The melody of a word
    // said alone" and "The end of a Polish statement and the wh-question" in
    // 4b of docs/formant.md)
    let mut utt = Utterance {
        falling_nucleus: true,
        long_final_nasal: true,
        melody: melody::MELODY,
        word_pauses,
        ..Utterance::default()
    };
    let tokens = tokenize(&cyrillic::to_latin(&compose(text)), &Polish);
    let tokens = join_camel(tokens, syllable_count, |_| false);
    let mut words = expand_words(tokens, &Polish, letter_sounds);
    if words.is_empty() {
        return utt;
    }

    // ---- Per-word analysis: phones and stress ----
    // The phones written w and rz of each word, for the voicing
    let mut origins: Vec<Vec<u8>> = Vec::with_capacity(words.len());
    for word in &mut words {
        word.explicit_stress = word.marks.iter().any(|&mark| mark & MARK_STRESS != 0);
        word.accent = Accent::Neutral;
        if word.letter_sound {
            phonemize_letter_sound_in(word, &ALPHABET);
            origins.push(vec![0; word.phones.len()]);
            continue;
        }
        // A word the user's lexicon or the built-in one reads, unless the
        // text marks its stress
        let reading = (!word.explicit_stress && !word.letter_name)
            .then(|| user.and_then(|user| user.lookup(&word.w)).or_else(|| lexicon::builtin().lookup(&word.w)))
            .flatten();
        let phones = match &reading {
            Some(reading) => phonemize(&reading.letters, &reading.marks),
            None => phonemize(&word.w, &word.marks),
        };
        word.phones = phones.phones;
        word.letter = phones.letter;
        word.nuclei = phones.nuclei;
        word.stress = phones.stress;
        // The classes of exceptions to the stress on the second syllable
        // from the end: of the word, or of the letters a lexicon reads it
        // with where the entry marks no stress (marznęliśmy=marznęliśmy with
        // r and z apart, weekendu=łikendu)
        let unmarked = reading.as_ref().is_none_or(|reading| reading.marks.iter().all(|&mark| mark & MARK_STRESS == 0));
        if unmarked && !word.explicit_stress && !word.letter_name {
            let letters: Vec<char> = match &reading {
                Some(reading) => reading.letters.iter().copied().filter(|&c| c != '-').collect(),
                None => word.w.clone(),
            };
            word.stress = stress::place(&letters, word.nuclei.len());
        }
        let mut origin = phones.origin;
        // The name of ę keeps its nasal glide, which a final ę of a word
        // loses
        if word.letter_name && word.w == ['ę'] {
            let letter = word.w.len() - 1;
            word.add_phone(Ph::Wn, letter, false);
            origin.push(0);
        }
        origins.push(origin);
        // A word without a vowel (w, z) leans on its neighbour
        if word.nuclei.is_empty() {
            word.clitic = true;
            word.prominence = 0;
        }
    }

    // An acronym read by the names of its letters has one stress, on its last
    // letter (PKP pe-ka-PE, GPS: the lesson "Zasady akcentowania wyrazów w
    // języku polskim" of the Zintegrowana Platforma Edukacyjna): the names
    // before it lean on it. Letters read by their sounds keep a stress each,
    // and so do the letters of a web address's prefix (www); two acronyms
    // written apart are two. The names keep their own sounds: the s of es is
    // not voiced before be (USB u-es-be), as RHVoice's Polish rules join the
    // names of an acronym (`lseq.foma`, no voicing between them; the
    // maintainer's answer of 2026-12-02)
    let count = words.len();
    let named = |word: &Word| word.letter_name && !word.letter_sound && !word.own_accent;
    let mut own_end = vec![false; count];
    let mut i = 0;
    while i < count {
        if !named(&words[i]) {
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < count && named(&words[end]) && !words[end].word_start {
            end += 1;
        }
        for k in i..end - 1 {
            if words[k].nuclei.is_empty() {
                continue;
            }
            words[k].clitic = true;
            words[k].prominence = 0;
            words[k + 1].joined = true;
            own_end[k] = true;
        }
        i = end;
    }

    // ---- Clitics ----
    for (i, word) in words.iter_mut().enumerate() {
        if word.nuclei.is_empty() || word.explicit_stress || word.letter_name || word.joined {
            continue;
        }
        let proclitic = words::is_proclitic(&word.w);
        let enclitic = words::is_enclitic(&word.w);
        if (proclitic && i + 1 < count) || (enclitic && i > 0) {
            word.clitic = true;
            word.prominence = 0;
        } else if proclitic || enclitic || words::is_function_word(&word.w) {
            word.prominence = 1;
        }
    }

    // ---- Accentual groups ----
    // A word of one syllable that leans on the word before it, which takes
    // the stress (Czesak 2004, after Jadacka 1999): a verb after nie (nie
    // wiem), a personal pronoun after a preposition, on the preposition's last
    // syllable (do nas, koło nas), and the set phrases (na wieś, za mąż)
    for i in 1..count {
        let (before, after) = words.split_at_mut(i);
        let (word, next) = (&mut before[i - 1], &mut after[0]);
        let free = |w: &Word| !w.explicit_stress && !w.letter_name && !w.letter_sound && !w.joined;
        if !free(word) || !free(next) || word.nuclei.is_empty() || next.nuclei.len() != 1 || next.break_before {
            continue;
        }
        let group = if word.w == ['n', 'i', 'e'] {
            !words::is_proclitic(&next.w)
                && !words::is_enclitic(&next.w)
                && !words::is_conjunction(&next.w)
                && !words::is_subject_pronoun(&next.w)
        } else {
            words::is_preposition(&word.w)
                && (words::is_pronoun_after_preposition(&next.w) || words::is_set_phrase(&word.w, &next.w))
        };
        if group {
            word.clitic = false;
            word.prominence = 2;
            word.stress = Some(word.nuclei.len() - 1);
            next.joined = true;
            next.clitic = true;
            next.prominence = 2;
        }
    }

    // ---- Voicing across the clause ----
    // A preposition leans on its host and keeps its voicing before a vowel
    // or sonorant (w oknie, z ojcem)
    let leans: Vec<bool> =
        (0..count).map(|i| i + 1 < count && (words::is_proclitic(&words[i].w) || words[i].nuclei.is_empty())).collect();
    // (nothing reaches over the user's pause between words)
    let paused = if word_pauses { pauses_between(&words) } else { vec![false; count] };
    phonemize::assimilate(&mut words, &origins, &leans, &own_end, &paused);

    ensure_accent(&mut words);
    finish_utterance(&mut words, punct, words::is_question_word, false, &mut utt);
    utt
}
