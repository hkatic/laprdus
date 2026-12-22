//! The Spanish front end: one clause of text to phones.
//!
//! The order is the one the rules need: words and signs, the sounds of each
//! word (`phonemize`), its syllables (`syllables`), its stress (`stress`), and
//! then the sounds of the whole breath group next to one another
//! (`allophones`), so that *un vaso* and *la vaca* need no rule of their own.

use super::allophones::{self, Said};
use super::phonemize::{self, Segment};
use super::syllables::{self, Role, Syllables};
use super::{lexicon, stress, text, words};
use crate::formant::phones::Phone;
use crate::language::Language;
use crate::prosody::{ClauseKind, Utterance};
use crate::text::Punctuation;
use crate::text::frontend::MAX_WORD_LETTERS;
use crate::text::marks::{ITEM_BREAK_MARK, LETTER_CODE_MARK, MINOR_BREAK_MARK, STYLE_MARK};

/// A word as it is written.
#[derive(Clone, Debug, Default)]
struct Token {
    letters: Vec<char>,
    /// Letters to be read by their names whatever they spell (A17).
    spelled: bool,
    /// The word for a sign (@, %): never an abbreviation.
    sign: bool,
    break_before: bool,
    item_break: bool,
    /// Written together with the token before it (the parts of a word with a
    /// hyphen, the letters of U.S.A., the number of A17): no pause between
    /// words stands before it.
    attached: bool,
    /// How many changes of style (`STYLE_MARK`) stand before it.
    style: u16,
}

/// A word on its way to phones.
#[derive(Clone, Debug)]
struct Word {
    /// In small letters.
    letters: Vec<char>,
    segments: Vec<Segment>,
    syllables: Syllables,
    /// The stressed syllables, the main one last; empty for an unstressed
    /// word.
    stressed: Vec<usize>,
    /// 0 unstressed, 1 light, 2 full.
    prominence: u8,
    break_before: bool,
    item_break: bool,
    attached: bool,
    style: u16,
}

impl Word {
    fn new(letters: &[char], user: Option<&lexicon::Lexicon>) -> Self {
        let segments = phonemize::segments(letters);
        let syllables = syllables::syllabify(&segments);
        let stressed = user
            .and_then(|user| user.stressed_letter(letters))
            .and_then(|letter| segments.iter().position(|segment| segment.letter == letter))
            .map(|sound| vec![syllables.of(sound)])
            .unwrap_or_else(|| stress::stressed_syllables(letters, &segments, &syllables));
        Self {
            letters: letters.to_vec(),
            segments,
            syllables,
            stressed,
            prominence: 2,
            break_before: false,
            item_break: false,
            attached: false,
            style: 0,
        }
    }

    fn unstress(&mut self) {
        self.stressed.clear();
        self.prominence = 0;
    }
}

/// The words of a clause and where its question or exclamation begins.
#[derive(Debug, Default)]
struct Tokens {
    tokens: Vec<Token>,
    /// The token after the last ¿ of the clause.
    question: Option<usize>,
    /// The token after the last ¡.
    exclamation: Option<usize>,
    /// The end of a question whose question word stands in an earlier clause.
    wh_goes_on: bool,
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic() && !matches!(c, 'º' | 'ª')
}

fn tokenize(clause: &[char]) -> Tokens {
    let mut out = Tokens::default();
    let mut break_before = false;
    let mut item_break = false;
    let mut attached = false;
    let mut style = 0u16;
    let mut i = 0;
    let at = |i: usize| clause.get(i).copied();
    while i < clause.len() {
        let c = clause[i];
        if is_letter(c) {
            let mut letters = Vec::new();
            while let Some(c) = at(i) {
                // An apostrophe inside a name is silent: O'Higgins.
                if is_letter(c) {
                    letters.push(c);
                } else if !matches!(c, '\'' | '’') || !at(i + 1).is_some_and(is_letter) {
                    break;
                }
                i += 1;
            }
            let spelled = at(i) == Some(LETTER_CODE_MARK);
            out.tokens.push(Token { letters, spelled, sign: false, break_before, item_break, attached, style });
            (break_before, item_break) = (false, false);
            attached = spelled;
            continue;
        }
        let previous = i.checked_sub(1).and_then(at);
        let mut name = None;
        match c {
            MINOR_BREAK_MARK => break_before = true,
            ITEM_BREAK_MARK => (break_before, item_break) = (true, true),
            STYLE_MARK => style = style.saturating_add(1),
            text::WH_GOES_ON => out.wh_goes_on = true,
            '¿' => out.question = Some(out.tokens.len()),
            '¡' => out.exclamation = Some(out.tokens.len()),
            // The period of an abbreviation of single letters (U.S.A.) and
            // the one that ends the clause are silent.
            '.' => {
                let one_letter =
                    previous.is_some_and(is_letter) && !i.checked_sub(2).and_then(at).is_some_and(is_letter);
                if !one_letter && at(i + 1).is_some_and(char::is_alphanumeric) {
                    name = words::symbol_name(c);
                }
                attached = one_letter && at(i + 1).is_some_and(is_letter);
            }
            // The colon of https:// is silent, and one before a space ended
            // the clause already.
            ':' => {
                if at(i + 1).is_some_and(char::is_alphanumeric) {
                    name = words::symbol_name(c);
                }
            }
            // A digit the number converter did not see (a user's entry).
            c if c.is_ascii_digit() => name = words::spelled_name(c.encode_utf8(&mut [0; 4])),
            c => name = words::symbol_name(c),
        }
        if matches!(c, '-' | '\u{2010}' | '\u{2011}') {
            attached = previous.is_some_and(is_letter) && at(i + 1).is_some_and(is_letter);
        }
        for word in name.into_iter().flat_map(str::split_whitespace) {
            let letters = word.chars().collect();
            out.tokens.push(Token { letters, spelled: false, sign: true, break_before, item_break, attached, style });
            (break_before, item_break, attached) = (false, false, false);
        }
        i += 1;
    }
    out
}

/// Whether a word in capitals can be said as a word: every syllable begins and
/// ends as Spanish ones do (ONU, OTAN, IVA, against FBI, DNI, PDF, ADN).
fn is_sayable(letters: &[char]) -> bool {
    let segments = phonemize::segments(letters);
    let syllables = syllables::syllabify(&segments);
    let is_consonant = |&i: &usize| syllables.roles[i] == Role::Consonant;
    // The onsets inside the word fit by the way it is divided, the one at its
    // head may not.
    let head: Vec<usize> = (0..syllables.nuclei.first().copied().unwrap_or(0)).filter(is_consonant).collect();
    let head_fits = match head[..] {
        [] | [_] => true,
        [first, second] => syllables::is_onset(segments[first].sound, segments[second].sound),
        _ => false,
    };
    let codas_fit = syllables.nuclei.iter().enumerate().all(|(k, &nucleus)| {
        let end = syllables.begins.get(k + 1).copied().unwrap_or(segments.len());
        (nucleus + 1..end).filter(is_consonant).count() < 2
    });
    !syllables.nuclei.is_empty() && head_fits && codas_fit
}

/// How a token is read: as a word, or letter by letter.
fn is_spelled(tokens: &[Token], i: usize) -> bool {
    let token = &tokens[i];
    if token.sign {
        return false;
    }
    if token.spelled {
        return true;
    }
    let lower = lowercase(&token.letters);
    if let [c] = token.letters[..] {
        // A vowel alone is a word (a, e, o, u, y), or the letter when the
        // text says so or nothing else is there.
        if !matches!(c, 'a' | 'e' | 'o' | 'u' | 'y' | 'A' | 'E' | 'O' | 'U' | 'Y') {
            return true;
        }
        let beside = |k: Option<usize>| {
            k.and_then(|k| tokens.get(k)).is_some_and(|other| words::names_a_letter(&lowercase(&other.letters)))
        };
        return c.is_uppercase() && tokens.len() == 1
            || beside(i.checked_sub(1))
            || c.is_uppercase() && beside(Some(i + 1));
    }
    // Without a vowel it is an abbreviation (dr, pdf, www).
    if !lower.iter().any(|&c| matches!(phonemize::plain(c).0, 'a' | 'e' | 'i' | 'o' | 'u' | 'ü' | 'y')) {
        return true;
    }
    let capitals = token.letters.iter().all(|c| c.is_uppercase());
    match token.letters.len() {
        2 => capitals && !words::is_short_word(&lower),
        3..=6 => capitals && !is_sayable(&lower),
        _ => false,
    }
}

fn lowercase(letters: &[char]) -> Vec<char> {
    letters.iter().flat_map(|c| c.to_lowercase()).collect()
}

/// The words of a clause, with the letters of an abbreviation as words of
/// their own.
fn read_words(tokens: &[Token], user: Option<&lexicon::Lexicon>) -> Vec<(usize, Word)> {
    let mut words: Vec<(usize, Word)> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let first = words.len();
        let lower = lowercase(&token.letters);
        let known = user.is_some_and(|user| user.stressed_letter(&lower).is_some());
        if !known && is_spelled(tokens, i) {
            for &c in &lower {
                for name in words::letter_name(c).unwrap_or_default().split_whitespace() {
                    let mut word = Word::new(&name.chars().collect::<Vec<_>>(), None);
                    word.prominence = 1;
                    words.push((i, word));
                }
            }
            if let Some((_, last)) = words.last_mut().filter(|_| !lower.is_empty()) {
                last.prominence = 2;
            }
        } else {
            // A runaway token is cut, so that it cannot become one enormous
            // word.
            for part in lower.chunks(MAX_WORD_LETTERS) {
                let mut word = Word::new(part, user);
                if words::is_unstressed(part) && !known {
                    word.unstress();
                } else if words::is_light(part) {
                    word.prominence = 1;
                }
                words.push((i, word));
            }
        }
        for (k, (_, word)) in words[first..].iter_mut().enumerate() {
            word.break_before = k == 0 && token.break_before;
            word.item_break = k == 0 && token.item_break;
            word.attached = k > 0 || token.attached;
            word.style = token.style;
        }
    }
    words.retain(|(_, word)| !word.segments.is_empty());
    let count = words.len();
    for k in 0..count {
        let next = words.get(k + 1).map(|(_, word)| word.letters.clone());
        let next = next.as_deref().unwrap_or_default();
        let word = &mut words[k].1;
        let is = |letters: &[char], text: &str| text.chars().eq(letters.iter().copied());
        // The first part of a compound name or number leans on the next: tres
        // mil [tresmíl], Buenos Aires [buenosáires], Nueva York (DPD "acento"
        // 1.1b).
        let compound = is(next, "mil") && super::numerals::is_number_word(&word.letters)
            || is(&word.letters, "buenos") && is(next, "aires")
            || is(&word.letters, "nueva") && is(next, "york");
        if compound {
            word.unstress();
        }
        // A word said alone or last keeps its stress (DPD "acento" 1.1: every
        // word said in isolation has one).
        if k + 1 == count && word.stressed.is_empty() {
            word.stressed = stress::stressed_syllables(&word.letters, &word.segments, &word.syllables);
            word.prominence = 1;
        }
    }
    words
}

/// The kind of the clause and the word that carries the question.
fn clause_kind(tokens: &Tokens, words: &[(usize, Word)], punct: Punctuation) -> (ClauseKind, i32) {
    let scope = tokens.question.unwrap_or(0);
    // A question word asks when only unstressed words stand before it in the
    // question (¿De dónde vienes?, not ¿Sabes qué hora es?).
    let asks = || {
        let first = words.iter().position(|(token, word)| *token >= scope && !word.stressed.is_empty())?;
        words::is_question_word(&words[first].1.letters).then_some(first)
    };
    let closed_question = punct == Punctuation::Question;
    let goes_on = matches!(punct, Punctuation::Comma | Punctuation::Semicolon | Punctuation::Colon);
    // ¿ without its ? (the host took the sign away) is a question still.
    let question = closed_question || tokens.question.is_some() && !goes_on;
    if question {
        if tokens.wh_goes_on && tokens.question.is_none() {
            return (ClauseKind::WhQuestion, -1);
        }
        return match asks() {
            Some(word) => (ClauseKind::WhQuestion, i32::try_from(word).unwrap_or(-1)),
            None => (ClauseKind::YesNoQuestion, -1),
        };
    }
    let kind = match punct {
        _ if goes_on => ClauseKind::Continuation,
        Punctuation::Exclamation => ClauseKind::Exclamation,
        _ if tokens.exclamation.is_some() => ClauseKind::Exclamation,
        _ => ClauseKind::Statement,
    };
    // The head of a question that goes on after a comma has its high question
    // word all the same.
    let focus = if tokens.question.is_some() { asks() } else { None };
    (kind, focus.and_then(|word| i32::try_from(word).ok()).unwrap_or(-1))
}

/// One clause of text.
pub(super) fn process(
    clause: &[char],
    punct: Punctuation,
    word_pauses: bool,
    user: Option<&lexicon::Lexicon>,
) -> Utterance {
    let tokens = tokenize(clause);
    let words = read_words(&tokens.tokens, user);
    let (kind, focus_word) = clause_kind(&tokens, &words, punct);
    let mut utterance = build(&words, word_pauses);
    link_syllables(&mut utterance.phones);
    utterance.kind = kind;
    utterance.focus_word = focus_word;
    utterance
}

/// The phones of the words, said without a pause between them but for the
/// marked ones and, with `word_pauses`, the user's between the words.
fn build(words: &[(usize, Word)], word_pauses: bool) -> Utterance {
    let mut said: Vec<(Said, bool)> = Vec::new(); // and whether a pause stands before it
    let mut phones: Vec<Phone> = Vec::new();
    let mut syllable_base = 0;
    for (index, (_, word)) in words.iter().enumerate() {
        for (k, segment) in word.segments.iter().enumerate() {
            let syllable = word.syllables.of(k);
            let role = word.syllables.roles[k];
            let pause = k == 0 && word.break_before;
            let word_pause = word_pauses && k == 0 && index > 0 && !word.attached;
            said.push((Said { sound: segment.sound, role }, pause || word_pause));
            phones.push(Phone {
                nucleus: role == Role::Nucleus,
                stressed: word.stressed.contains(&syllable) && !word.syllables.nuclei.is_empty(),
                word_start: k == 0,
                break_before: pause,
                item_break: pause && word.item_break,
                word_pause,
                style: word.style,
                prominence: if word.stressed.len() > 1 && word.stressed[0] == syllable { 1 } else { word.prominence },
                word: u16::try_from(index).unwrap_or(u16::MAX),
                syllable: i16::try_from(syllable_base + syllable).unwrap_or(i16::MAX),
                word_syllables: u8::try_from(word.syllables.nuclei.len().max(1)).unwrap_or(u8::MAX),
                ..Phone::default()
            });
        }
        syllable_base += word.syllables.nuclei.len().max(1);
    }
    for i in 0..said.len() {
        let previous = i.checked_sub(1).filter(|_| !said[i].1).map(|previous| said[previous].0);
        let next = said.get(i + 1).filter(|next| !next.1).map(|next| next.0);
        phones[i].ph = allophones::phone(previous, said[i].0, next);
    }
    Utterance {
        phones,
        syllable_count: i32::try_from(syllable_base).unwrap_or(i32::MAX),
        realized_by: Some(Language::Spanish),
        word_pauses,
        ..Utterance::default()
    }
}

/// A consonant at the end of a word begins the syllable of a vowel that
/// follows: un amigo [u.na.mi.go], los otros. The syllables of the spelling
/// are those of the word alone; this is how they are said.
fn link_syllables(phones: &mut [Phone]) {
    for i in 1..phones.len().saturating_sub(1) {
        let next = phones[i + 1];
        let last_of_word = next.word != phones[i].word;
        let consonant = !phones[i].ph.is_spanish_vowel() && !phones[i].nucleus;
        // A lone consonant only: the next word begins with its nucleus, and
        // the sound before is of the vowel's part of the syllable.
        if last_of_word
            && next.nucleus
            && !next.break_before
            && !next.word_pause
            && consonant
            && phones[i - 1].word == phones[i].word
            && phones[i - 1].ph.is_spanish_vowel()
        {
            phones[i].syllable = next.syllable;
            phones[i].stressed = next.stressed;
            phones[i].prominence = next.prominence;
        }
    }
}

/// A clause in IPA with syllables, stress marks and the kind of its melody,
/// for the tests and the inspection example.
pub(super) fn transcribe(clause: &[char], punct: Punctuation, user: Option<&lexicon::Lexicon>) -> (String, ClauseKind) {
    let tokens = tokenize(clause);
    let words = read_words(&tokens.tokens, user);
    let (kind, _) = clause_kind(&tokens, &words, punct);
    let utterance = build(&words, false);
    let mut out = String::new();
    let mut last: Option<Phone> = None;
    for phone in &utterance.phones {
        let new_word = last.is_none_or(|last| last.word != phone.word);
        if phone.break_before {
            out.push_str(" |");
        }
        if new_word && last.is_some() {
            out.push(' ');
        }
        // The syllables of each word alone, before its last consonant goes to
        // the vowel of the next.
        if last.is_none_or(|last| last.syllable != phone.syllable) {
            if !new_word {
                out.push('.');
            }
            if phone.stressed {
                out.push(if phone.prominence == 1 && phone.word_syllables > 2 && has_later_stress(&utterance, phone) {
                    'ˌ'
                } else {
                    'ˈ'
                });
            }
        }
        out.push_str(super::phones::ipa(phone.ph));
        last = Some(*phone);
    }
    (out, kind)
}

/// Whether the word of a phone has another stressed syllable after this one.
fn has_later_stress(utterance: &Utterance, phone: &Phone) -> bool {
    utterance.phones.iter().any(|other| other.word == phone.word && other.stressed && other.syllable > phone.syllable)
}
