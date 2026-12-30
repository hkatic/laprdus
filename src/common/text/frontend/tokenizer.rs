//! From the text of a clause to its words: the tokenizer, the names of
//! symbols, the reading of abbreviations and lone letters, and the words
//! written with inner capitals.

use super::letters::{
    accented, chars, combining_mark, ends_with, ends_with_any, eq, foreign, has_inner_syllabic_r, is_one_of,
    is_vowel_letter, to_lower,
};
use super::{Alphabet, LanguageWords, MAX_WORD_LETTERS, Word};
use crate::formant::phones::Ph;
use crate::text::marks::{ITEM_BREAK_MARK, LETTER_CODE_MARK, MINOR_BREAK_MARK, STYLE_MARK};

/// Two-letter words written vowel + consonant that are real words, so an
/// all-caps "ON" or "IZ" is not spelled out like "IT" or "UK": the list the
/// C++ engine had for every language, for a language without one of its own
/// ([`LanguageWords::is_short_word`]).
const SHORT_VC_WORDS: &[&str] =
    &["on", "od", "uz", "iz", "ih", "im", "um", "ah", "oh", "eh", "uh", "al", "il", "ej", "aj", "oj", "uf", "as", "ar"];

pub fn is_short_vc_word(w: &[char]) -> bool {
    is_one_of(w, SHORT_VC_WORDS)
}

/// The words of a name ("duplo ve"), each as a word of its own.
pub fn split_words(text: &str, out: &mut Vec<Word>) {
    out.extend(text.split(' ').filter(|word| !word.is_empty()).map(|word| Word::new(&chars(word))));
}

/// What the tokenizer keeps between the characters of a clause.
struct Tokenizer {
    words: Vec<Word>,
    current: Word,
    upper_count: usize,
    after_abbreviation_dot: bool,
    opening: bool,
    /// The blanks in a row up to here.
    blanks: usize,
    item: bool,
    /// The mark that is no blank behind the last word, if there is one.
    mark: Option<char>,
    pending_break: bool,
    pending_item: bool,
    style: u16,
    /// The next word is written together with the last one.
    attach: bool,
}

impl Tokenizer {
    fn flush(&mut self) {
        let mut word = std::mem::replace(&mut self.current, Word::empty());
        if !word.w.is_empty() {
            word.all_caps = self.upper_count == word.w.len();
            word.after_opening = std::mem::take(&mut self.opening);
            word.after_item = std::mem::take(&mut self.item);
            let mark = self.mark.take();
            word.after_mark = mark.is_some();
            word.after_dash = matches!(mark, Some('-' | '–' | '—'));
            word.break_before = self.pending_break;
            word.item_break = self.pending_break && self.pending_item;
            word.style = self.style;
            // (also the number of A17, the Signal of HSignal)
            word.attached = std::mem::take(&mut self.attach) || self.words.last().is_some_and(|last| last.code);
            self.pending_break = false;
            self.pending_item = false;
            if self.after_abbreviation_dot && word.w.len() == 1 {
                word.spell = true;
            }
            self.words.push(word);
        }
        self.upper_count = 0;
        self.after_abbreviation_dot = false;
    }

    fn push(&mut self, letter: char, mark: u8, upper: bool) {
        self.current.w.push(letter);
        self.current.marks.push(mark);
        self.upper_count += usize::from(upper);
    }
}

/// The endings that only an instrumental has beside the preposition s.
const INSTRUMENTAL: &[&str] = &["om", "em", "im", "ima", "ama", "lju", "šću"];

/// Whether the word behind the blank at the beginning of `text` is an instrumental: " mlijekom".
fn begins_instrumental(text: &[char]) -> bool {
    let letters = text.iter().skip(1).map(|&c| to_lower(c)).take_while(|c| c.is_alphabetic());
    let word: Vec<char> = letters.collect();
    word.len() > 3 && ends_with_any(&word, INSTRUMENTAL)
}

/// The words of a clause, with the symbols that are read by name wherever
/// they stand as the words of their names.
pub fn tokenize(text: &[char], language: &dyn LanguageWords) -> Vec<Word> {
    // The letters of the language: a to z and č, ć, đ, š, ž, and its own
    let alphabet = language.alphabet();
    let is_letter = |c: char| alphabet.is_letter(c);
    let mut t = Tokenizer {
        words: Vec::new(),
        current: Word::empty(),
        upper_count: 0,
        after_abbreviation_dot: false,
        opening: false,
        blanks: 0,
        item: false,
        mark: None,
        pending_break: false,
        pending_item: false,
        style: 0,
        attach: false,
    };

    let letter_at = |pos: Option<usize>, want_upper: bool| {
        pos.and_then(|pos| text.get(pos)).is_some_and(|&raw| {
            let lower = to_lower(raw);
            is_letter(lower) && (lower != raw) == want_upper
        })
    };
    let letters_from = |pos: usize| text[pos..].iter().take_while(|&&c| is_letter(to_lower(c))).count();
    // Names written with a capital inside, after small letters, are made
    // of words, and each part is read as a word of its own: Eleven Labs,
    // Chat GPT, Power Point. Only after two small letters, so not after a
    // single one (iPhone, eUprava, BiH, PhD, McDonald, and the Lj, Nj, Dž
    // of Serbian Cyrillic capitals: ЉУБАВЉУ is LjUBAVLjU), and not before a
    // single capital at the end. Capitals followed by small letters stay
    // one word (PDFom, SMSati, KONZUMklik). join_camel() puts back together
    // the words the lexicons know and those made of one-syllable parts
    // (TikTok, TalkBack).
    let camel_break = |letters: usize, pos: usize| {
        letters >= 2
            && letter_at(pos.checked_sub(1), false)
            && letter_at(pos.checked_sub(2), false)
            && letters_from(pos) >= 2
    };
    // One capital before a word written with a capital is a letter of its
    // own (the maintainer's report of 2026-11-25: HSignal is H Signal, not
    // hsignal, and ESignal is stressed on its si): HSignal, ESignal, EUprava,
    // ICloud, JBuilder, VActor. Not two capitals or more (TVGuide, PDFom,
    // SMSati), and not an abbreviation of two letters with an ending or a
    // suffix (CDom, TVima, CDovima, PCovski, Slovenian TVjem, PCjevske): the
    // small letters after the second capital are at least three, begin with
    // no j, ov or ev, and are not -ama, -ima. A capitalized acronym's letters
    // inside a word (REXX's REstructured) cannot be told from these.
    let initial_break = |letters: usize, pos: usize| {
        if letters != 1 || !letter_at(pos.checked_sub(1), true) {
            return false;
        }
        let small: String = text[pos + 1..].iter().take_while(|&&c| is_letter(c) && to_lower(c) == c).collect();
        small.chars().count() >= 3
            && !["j", "ov", "ev"].iter().any(|start| small.starts_with(start))
            && !["ama", "ima"].contains(&small.as_str())
    };

    for (pos, &raw) in text.iter().enumerate() {
        let c = to_lower(raw);
        let upper = c != raw;

        if t.current.w.len() >= MAX_WORD_LETTERS {
            t.flush();
        }

        // The number converter's marks: a short pause before the next word,
        // and the letters of a designation such as A17
        if raw == MINOR_BREAK_MARK || raw == ITEM_BREAK_MARK {
            t.flush();
            t.pending_break = true;
            t.pending_item |= raw == ITEM_BREAK_MARK;
            continue;
        }
        // The engine's mark: another style from the next word on
        if raw == STYLE_MARK {
            t.flush();
            t.blanks = 0; // its own blanks are no border of two items
            t.style = t.style.saturating_add(1);
            continue;
        }
        if raw == LETTER_CODE_MARK {
            let spelled = matches!(t.current.w[..], ['d', 'n', 'a'] | ['s', 't', 'a']);
            t.current.code = !t.current.w.is_empty() && t.current.w.len() <= 2 || spelled;
            t.flush();
            continue;
        }

        if c != ' ' {
            t.blanks = 0;
        }
        if is_letter(c) {
            if upper && initial_break(t.current.w.len(), pos) {
                t.current.code = true;
                t.flush();
            }
            if upper && camel_break(t.current.w.len(), pos) {
                t.current.camel = true;
                t.flush();
                t.attach = true;
                t.current.camel = true;
                t.current.camel_join = true;
            }
            if t.current.w.is_empty() && pos > 0 {
                // (**V soboto**, _s razlogom_: marks of emphasis, which say nothing of the
                // letter; -s mlijekom: an item of a list, and no option)
                let mark = text[pos - 1];
                let inside = pos > 1 && (text[pos - 2].is_alphanumeric() || text[pos - 2] == '%');
                let option = mark == '-' && (text.get(pos + 1) != Some(&' ') || !begins_instrumental(&text[pos + 1..]));
                t.current.after_glued_mark = option || "/%$+=&\\^@".contains(mark) || "*_~#".contains(mark) && inside;
            }
            t.current.capitalized |= upper && t.current.w.is_empty();
            t.push(c, 0, upper);
            continue;
        }

        let mark = combining_mark(c);
        if mark != 0 {
            if let Some(last) = t.current.marks.last_mut() {
                *last |= mark;
            }
            continue;
        }

        if let Some((base, mark)) = accented(c) {
            t.current.capitalized |= upper && t.current.w.is_empty();
            t.push(base, mark, upper);
            continue;
        }
        if let Some(replacement) = foreign(c) {
            t.current.capitalized |= upper && t.current.w.is_empty();
            for letter in replacement.chars() {
                t.push(letter, 0, upper);
            }
            continue;
        }

        // Apostrophes join (elided vowels: "al'", "k'o"), and so does a letter
        // or a mark on a letter that has no reading here: it is left out, as
        // in version 1.0, and the word stays one (ISSUES.md I-130). Everything
        // else splits.
        if c == '\'' || c == '\u{2019}' {
            // (Je l' dolaziš?: the li without its vowel, said with the word before it)
            let ends = text.get(pos + 1).is_none_or(|next| !next.is_alphanumeric());
            if t.current.w == ['l'] && language.elides_li() && ends && pos > 1 && text[pos - 2] == ' ' {
                // Je l' is jel, with its melody too (ISSUES.md I-326)
                if !t.pending_break
                    && let Some(word) = t.words.last_mut()
                    && eq(&word.w, "je")
                {
                    word.w.push('l');
                    word.marks.push(0);
                    word.all_caps &= t.upper_count == 1;
                    t.current = Word::empty();
                    t.upper_count = 0;
                    continue;
                }
                t.current.elided |= !t.words.is_empty();
            }
            // (Rekao je 'A što ti misliš': an opening mark; not of 'O', a letter)
            let letter = text.get(pos + 2) == Some(&'\'');
            if t.current.w.is_empty() && !ends && !letter && pos > 0 && text[pos - 1] == ' ' {
                t.mark = Some(c);
            }
            continue;
        }
        let unknown_letter = c.is_alphabetic() || matches!(c, '\u{300}'..='\u{36F}');
        if unknown_letter && language.symbol_name(c).is_none() {
            continue;
        }

        // A period after a single letter is the dot of an abbreviation
        // ("s.a.r.s.", "U.S.A.", "t.j."): it is silent, and the letter
        // before it and a single letter after it are read by name, as
        // synthesizer B reads them. (The dot after the last letter is
        // a clause end and never reaches the front end.)
        if c == '.' && t.current.w.len() == 1 {
            t.current.spell = true;
            t.flush();
            t.after_abbreviation_dot = true;
            t.attach = true;
            continue;
        }

        // (s.peric@gmail.com: the letter of an address, whose period is read)
        if c == '\u{2024}' && t.current.w.len() == 1 {
            t.current.spell = true;
        }

        let hyphen = matches!(c, '-' | '\u{2010}' | '\u{2011}');
        if hyphen {
            t.current.before_hyphen = true;
        }
        let after_word = !t.current.w.is_empty();
        t.flush();
        t.attach = hyphen && after_word;
        // Quotes and brackets open a sentence of their own (Rekla je „S tobom
        // nikad“); spaces keep that, every other character ends it.
        if matches!(c, '"' | '(' | '[' | '{' | '„' | '“' | '‚' | '‘' | '«' | '»') {
            t.opening = true;
        } else if c != ' ' {
            t.opening = false;
        }
        if c != ' ' && t.current.w.is_empty() {
            t.mark = Some(c);
        }
        // Three blanks stand between two items of a screen reader (NVDA ends each with two,
        // its driver joins them with one), and each is a sentence of its own: poveznica   K
        // moru, gumb   Zatvori (ISSUES.md I-269)
        t.blanks = if c == ' ' { t.blanks + 1 } else { 0 };
        if t.blanks == 3 && !t.words.is_empty() {
            t.opening = true;
            t.item = true;
        }
        // The colon of a web address ("https://", "ftp://") is silent, like
        // the slashes after it.
        if c == ':' && text.get(pos + 1) == Some(&'/') && text.get(pos + 2) == Some(&'/') {
            continue;
        }
        if let Some(name) = language.symbol_name(c) {
            let named = t.words.len();
            split_words(name, &mut t.words);
            t.words[named..].iter_mut().for_each(|word| word.style = t.style);
        }
    }
    t.flush();
    t.words
}

/// English words of names and buttons with nothing but consonants behind their first vowels:
/// MY APPS, GOOGLE EARTH, MIDDLE EAST.
#[rustfmt::skip]
const ENGLISH_VCCC: &[&str] = &[
    "acts", "adds", "apps", "arch", "arms", "arts", "asks", "auth", "each", "earn", "ears", "earth", "east", "eats",
    "eggs", "eight", "ends", "inch", "oath", "odds", "ours", "outs",
];

/// Abbreviations without a vowel and short all-caps tokens are read letter by
/// letter ("HR" -> "ha er", "USB" -> "u es be"). A word whose only syllable
/// would be an r at its end is an abbreviation too ("dr", "mr", "str", "npr",
/// "hr"): a syllabic r stands inside a word (prst, vrt, krv) or at its head
/// (rt, rđa), never alone at the end after consonants.
pub fn needs_spelling(word: &Word, language: &dyn LanguageWords) -> bool {
    if let Some(spells) = language.spells_out(word) {
        return spells;
    }
    let alphabet = language.alphabet();
    let w = &word.w[..];
    if word.all_caps && w.len() > 1 && language.is_acronym(w) {
        return true;
    }
    let vowel = w.iter().any(|&c| alphabet.is_vowel(c) || c == 'y');
    // (politika.rs: no word of three languages begins and ends so)
    if w == ['r', 's'] || !vowel && !(alphabet.syllabic_r && has_inner_syllabic_r(w)) {
        return true;
    }
    // RTV, RTL, RTS: capitals without a vowel that open with r and two more
    // consonants are an acronym; a word's syllabic r at the head has one
    // consonant after it (rt, rž)
    if !vowel && word.all_caps && w.len() >= 3 && w[0] == 'r' {
        return true;
    }
    if !word.all_caps || w.len() > 5 {
        return false;
    }
    let v = |i: usize| alphabet.is_vowel(w[i]);
    match w.len() {
        1 => !v(0),
        // CV; VC that is no word; VV, CC
        2 => (v(0) || !v(1)) && !(v(0) && !v(1) && language.is_short_word(w)),
        // CVC, CVV; VCV are words, VCC and VVC are not, CCV where the language has words
        // that begin so (SVE, TKO; not FBI, GPU), and an r between two consonants where
        // it has the word (TRG, KRV; not CRM, DRM)
        3 if !vowel => !language.is_short_crc_word(w),
        3 => {
            let ccv_word = !v(0) && !v(1) && v(2) && language.is_short_ccv_word(w);
            !(!v(0) && v(1)) && !(v(0) && !v(1) && v(2)) && !ccv_word
        }
        // EBRD, OECD, ADSL, ISBN: nothing but consonants behind the vowel or two at the
        // head, unless the language has the word (OBRT, Slovenian ODPRT; ISSUES.md I-316)
        // or English does. The y of ANDY, ENTRY is a vowel
        _ if v(0) => {
            let consonants = w.iter().skip_while(|&&c| alphabet.is_vowel(c)).copied().collect::<Vec<_>>();
            w.len() - consonants.len() <= 2
                && consonants.len() + usize::from(v(1)) >= 3
                && !consonants.iter().any(|&c| alphabet.is_vowel(c))
                && !consonants.contains(&'y')
                // OHHH, UFFF, AJJJ
                && !matches!(consonants[..], [c @ ('f' | 'h' | 'j' | 'm' | 'r'), .., d, e] if c == d && d == e)
                && !is_one_of(w, ENGLISH_VCCC)
                && !language.is_short_vccc_word(w)
        }
        // NVDA, HDMI: three consonants that cannot open a word. Native
        // clusters end in a sonorant (STRAH, SKLOP, STVAR) and stay words,
        // and so does a syllabic r after the first letter with a vowel
        // later (VRSTA, ČRKA, KRKA, SRBI, ŽRTEV) or before a final st (PRST,
        // TRST, KRST); SRDF stays an acronym (ISSUES.md I-42: 44 words and
        // 4 acronyms of this shape in capitals in the Slovenian corpus SUK
        // 1.1, two of them read as words now, PRSPO and CRPOV)
        _ => {
            let syllabic_r = w[1] == 'r' && (vowel || w.ends_with(&['s', 't']));
            !v(0) && !v(1) && !v(2) && !matches!(w[2], 'r' | 'l' | 'v' | 'j') && !syllabic_r && !language.opens_word(w)
        }
    }
}

/// The prepositions "s" and "k" are single consonants that lean on the next
/// word ("s njom", "k meni"); alone they are just letters. A capital says
/// nothing at the head of a sentence ("S tobom sam htio sve", "K meni") or in
/// all-caps text ("ALI SAM S NJOM"), so the letter is a preposition there too;
/// a capital anywhere else is a letter ("Mercedes S klasa", "pritisnite S za
/// spremanje"), unless an instrumental follows it ("Javno S ponosom", where
/// a host joined two lines with a space): no letter S stands before one.
/// Never before a hyphen ("S-klasa", "k-pop"), a single letter ("S i M") or a
/// word no preposition is followed by ("S je slovo").
fn leaning_preposition(tokens: &[Word], t: usize, language: &dyn LanguageWords) -> bool {
    let token = &tokens[t];
    // S22, K5
    let (true, false, false, Some(next)) =
        (language.is_consonant_preposition(&token.w), token.before_hyphen, token.code, tokens.get(t + 1))
    else {
        return false;
    };
    // 5 m/s zbog vjetra, -s zamijeni: a unit, an option; gumb   S   gumb   M: an item. A small
    // letter leans over the border too, which also stands where a link begins inside a
    // sentence: u suradnji s   poveznica   Hrvatskim savezom
    if token.after_glued_mark || next.after_item && token.all_caps {
        return false;
    }
    // The Slovenian h is k before k and g (h komu, H gospodu; SP 2001), and written before others
    // too; but H premakne kazalko is a key
    if eq(&token.w, "h") && token.all_caps && !matches!(next.w.first(), Some('k' | 'g')) {
        return false;
    }
    let opens = t == 0 || token.after_opening;
    // (Ljubljana - V četrtek; but A - Z po abecedi)
    let behind_dash = token.after_dash
        && language.capital_preposition_behind_dash()
        && tokens[..t].last().is_some_and(|before| before.w.len() > 1);
    // S te strane, s po dva, z že obstoječim; but S je slovo, »s« po dva
    // (nor s te z, s in z, S do XXL: letters)
    let after = tokens
        .get(t + 2)
        .filter(|word| {
            if word.w.len() == 1 { language.alphabet().is_vowel(word.w[0]) } else { !needs_spelling(word, language) }
        })
        .map_or(&[][..], |word| &word.w);
    if (!token.all_caps || opens || behind_dash)
        && !next.all_caps
        && !next.after_mark
        && language.preposition_takes(&next.w, after)
    {
        return true;
    }
    // s ne malo truda
    if next.w.len() == 1 || !language.preposition_leans_on(&next.w) {
        return false;
    }
    if !token.all_caps || opens || behind_dash {
        return true;
    }
    let caps_word = |w: &Word| w.all_caps && w.w.len() > 1 && !needs_spelling(w, language);
    if eq(&token.w, "s") && !next.all_caps && ends_with_any(&next.w, INSTRUMENTAL) {
        return true; // Javno S ponosom
    }
    caps_word(next) || (next.all_caps && caps_word(&tokens[t - 1])) // S USB KABELOM
}

/// A consonant letter standing alone as a word (b, s, њ): what a screen
/// reader reports as a character ("veliko slovo B", "Obrisano B", "B
/// deleted"). Not one before a hyphen, which is part of a compound
/// (S-klasa, k-pop), and not a letter of another alphabet, named in both
/// spelling modes (q, x, y; w, whose name is two words: expand_words()).
fn lone_consonant_letter(token: &Word, alphabet: &Alphabet) -> bool {
    !token.before_hyphen && alphabet.is_consonant(&token.w)
}

/// A capital A, O, I or U alone in the middle of a clause that is a letter and no small word:
/// Plan A nije uspio, od A do Ž, Pritisnite O za otvaranje (ISSUES.md I-320). In a text in
/// capitals or a title (RAT I MIR, Rat I Mir), behind a mark (3) A onda) and before what a
/// preposition stands before (Odaberite U redu, O aplikaciji) it is the word.
fn lone_capital_vowel(tokens: &[Word], t: usize, language: &dyn LanguageWords) -> bool {
    let token = &tokens[t];
    if token.w.len() != 1
        || !language.alphabet().is_vowel(token.w[0])
        || !token.all_caps
        || t == 0
        || token.before_hyphen
        || token.break_before
    {
        return false;
    }
    let next = tokens.get(t + 1);
    if token.after_opening || token.after_mark {
        // Plan "A" nije uspio, tipka [O]; not Rekao je "A što ti misliš"
        return token.after_opening && next.is_none_or(|next| next.after_mark);
    }
    let Some(next) = next else { return true };
    if next.capitalized || next.all_caps || next.break_before {
        return false;
    }
    let small = language.is_enclitic(&next.w) || is_one_of(&next.w, &["za", "i", "ili", "in", "ali", "do", "na", "od"]);
    token.w[0] == 'a' || small
}

/// Hm, hmm, mhm, hm-hm at the head of a clause: a hum and no abbreviation (ISSUES.md I-322);
/// 5 hm is a length.
fn is_hum(token: &Word) -> bool {
    let w = &token.w[..];
    let w = w.strip_prefix(&['m']).unwrap_or(w);
    !token.all_caps && matches!(w, ['h', hum @ ..] if !hum.is_empty() && hum.iter().all(|&c| c == 'm'))
}

/// The letters read one by one, each with its accent, in the prefix of a web
/// address in any case: a listener's report of November 2026, "ha te te pe es"
/// for https, "ef te pe" for ftp and "ve ve ve" for www, in every language; the
/// usual reading of www names the v, not the w, where w is a foreign letter
/// whose name is two words. `None` for any other word.
fn address_letters(w: &[char], alphabet: &Alphabet) -> Option<Vec<char>> {
    if eq(w, "www") {
        Some(if alphabet.w_is_a_letter() { w.to_vec() } else { chars("vvv") })
    } else {
        is_one_of(w, &["http", "https", "ftp", "ftps", "sftp"]).then(|| w.to_vec())
    }
}

/// Appends the names of `letters`, one after another, as words that are
/// letter names; `mark` sets what else they are.
fn push_letter_names(
    letters: &[char],
    language: &dyn LanguageWords,
    words: &mut Vec<Word>,
    mark: impl Fn(&mut Word),
) -> usize {
    let start = words.len();
    for letter in letters {
        split_words(language.letter_name(std::slice::from_ref(letter)), words);
    }
    for word in &mut words[start..] {
        word.letter_name = true;
        mark(word);
    }
    start
}

/// Tokens to words: the letters of abbreviations and designations by their
/// names, a lone letter by its name or its sound. With `letter_sounds` a lone
/// consonant letter is spoken by its sound ("bə"), as when it is spelled in
/// that mode, instead of by its name ("be").
pub fn expand_words(tokens: Vec<Word>, language: &dyn LanguageWords, letter_sounds: bool) -> Vec<Word> {
    // Decided before the loop below moves the tokens away.
    let leaning: Vec<bool> = (0..tokens.len()).map(|t| leaning_preposition(&tokens, t, language)).collect();
    let letters: Vec<bool> = (0..tokens.len()).map(|t| lone_capital_vowel(&tokens, t, language)).collect();
    let hums = tokens.iter().take_while(|token| is_hum(token)).count();

    let mut words: Vec<Word> = Vec::new();
    for (t, ((mut token, leaning), letter)) in tokens.into_iter().zip(leaning).zip(letters).enumerate() {
        token.code |= letter;
        if t < hums {
            token.letter_sound = true;
            token.letter_name = true;
            words.push(token);
            continue;
        }
        // The short pause before a token stands before the first word made of it
        let made_from = words.len();
        let (pause, item) = (token.break_before, token.item_break);
        let (style, attached) = (token.style, token.attached);
        expand_token(&mut token, leaning, language, letter_sounds, &mut words);
        for (i, word) in words[made_from..].iter_mut().enumerate() {
            word.style = style;
            word.attached = i > 0 || attached;
        }
        if pause && let Some(first) = words.get_mut(made_from) {
            first.break_before = true;
            first.item_break = item;
        }
    }
    words
}

fn expand_token(
    token: &mut Word,
    leaning: bool,
    language: &dyn LanguageWords,
    letter_sounds: bool,
    words: &mut Vec<Word>,
) {
    let alphabet = language.alphabet();
    let keep = |token: &mut Word, words: &mut Vec<Word>| words.push(std::mem::take(token));
    let as_sound = |token: &mut Word| {
        token.letter_sound = true;
        token.letter_name = true;
    };
    let begin_word = |words: &mut Vec<Word>, start: usize| {
        if let Some(first) = words.get_mut(start) {
            first.word_start = true;
        }
    };

    if token.spell {
        push_letter_names(&token.w[..token.w.len().min(1)], language, words, |_| ());
        return;
    }
    // Abbreviations are not expanded (dr., npr., km): they are read as
    // written, by the rules for any other word.
    if token.is_marked() {
        return keep(token, words);
    }
    if let Some(letters) = address_letters(&token.w, alphabet) {
        push_letter_names(&letters, language, words, |word| word.own_accent = true);
        return;
    }
    // w alone is two words, "dvojni ve", "duplo ve"; by sounds the second
    // is the sound of the v: "dvojni və", "duplo və" (the same report). In a
    // language whose letter it is, w is a letter like any other.
    if eq(&token.w, "w") && !token.before_hyphen && !alphabet.w_is_a_letter() {
        let first = push_letter_names(&token.w, language, words, |word| word.own_accent = true);
        if letter_sounds && words.len() > first {
            let mut sound = Word::new(&['v']);
            as_sound(&mut sound);
            sound.own_accent = true;
            words.pop();
            words.push(sound);
        }
        return;
    }
    // The letters of a designation glued to a number (A17, S22, NA5:
    // LETTER_CODE_MARK) are letters whatever word they are spelled
    // like: one letter by the spelling mode, as any lone letter, two
    // by their names, as an abbreviation. Without this the A of A17
    // was the conjunction a and leaned on the number ("Marjan A17" was
    // heard as "Marijana 17"), U21 began with the preposition u and
    // S22, at the head of a clause, with the preposition s.
    if token.code && !eq(&token.w, "w") {
        if token.w.len() == 1 && letter_sounds && alphabet.is_consonant(&token.w) {
            as_sound(token);
            return keep(token, words);
        }
        let start = push_letter_names(&token.w, language, words, |_| ());
        return begin_word(words, start);
    }
    if token.elided {
        return keep(token, words);
    }
    if letter_sounds && !leaning && lone_consonant_letter(token, alphabet) {
        // A full word of its own, never a clitic (see letter_name)
        as_sound(token);
        return keep(token, words);
    }
    if token.w.len() == 2 && lone_consonant_letter(token, alphabet) {
        // A digraph alone is one letter (Њ, nj): "nje", not "en je"
        let start = words.len();
        split_words(language.letter_name(&token.w), words);
        for word in &mut words[start..] {
            word.letter_name = true;
        }
        return begin_word(words, start);
    }
    if !leaning && needs_spelling(token, language) {
        let start = push_letter_names(&token.w, language, words, |_| ());
        return begin_word(words, start);
    }
    keep(token, words);
}

/// Whether a word is the English control, the name of a key, with a case ending: its c is k
/// (the maintainer, 2026-12-29; ISSUES.md I-334), as that of no other English word.
pub(super) fn is_control(letters: &[char]) -> bool {
    letters.strip_prefix(&['c', 'o', 'n', 't', 'r', 'o', 'l']).is_some_and(is_ending_of_a_key)
}

/// Whether a word is what stands on that key, with a case ending: Ctrl, Ctrla.
fn is_ctrl(letters: &[char]) -> bool {
    letters.strip_prefix(&['c', 't', 'r', 'l']).is_some_and(is_ending_of_a_key)
}

fn is_ending_of_a_key(ending: &[char]) -> bool {
    const ENDINGS: [&str; 11] = ["", "a", "u", "e", "i", "om", "em", "ov", "ih", "ima", "oma"];
    ENDINGS.iter().any(|known| eq(ending, known))
}

/// Foreign letters: x = ks, q = k (qu = kv), w = v, y = i or j; the c of control = k.
pub fn rewrite_foreign(word: &mut Word) {
    let spelled = std::mem::take(&mut word.w);
    let old_marks = std::mem::take(&mut word.marks);
    let mut origin = Vec::with_capacity(spelled.len());
    let mut i = 0;
    // Ctrl, the key, is its name: kontrol (the maintainer, 2026-12-30; ISSUES.md I-337)
    if is_ctrl(&spelled) {
        for (letter, from) in [('k', 0), ('o', 0), ('n', 0), ('t', 1), ('r', 2), ('o', 2), ('l', 3)] {
            word.w.push(letter);
            word.marks.push(0);
            origin.push(from);
        }
        i = 4;
    }
    while i < spelled.len() {
        let c = spelled[i];
        let mark = old_marks.get(i).copied().unwrap_or(0);
        let vowel_at = |at: Option<usize>| at.and_then(|at| spelled.get(at)).is_some_and(|&c| is_vowel_letter(c));
        let mut put = |letter: char, mark: u8, from: usize| {
            word.w.push(letter);
            word.marks.push(mark);
            origin.push(from);
        };
        match c {
            'x' => {
                put('k', 0, i);
                put('s', 0, i);
            }
            'q' => {
                put('k', 0, i);
                if spelled.get(i + 1) == Some(&'u') && vowel_at(Some(i + 2)) {
                    put('v', 0, i + 1);
                    i += 1;
                }
            }
            'w' => put('v', 0, i),
            'c' if i == 0 && is_control(&spelled) => put('k', 0, i),
            'y' => {
                let glide = vowel_at(i.checked_sub(1)) || vowel_at(Some(i + 1));
                put(if glide { 'j' } else { 'i' }, if glide { 0 } else { mark }, i);
            }
            _ => put(c, mark, i),
        }
        i += 1;
    }
    word.foreign = word.w != spelled;
    word.spelled = spelled;
    word.origin = origin;
}

/// A lone consonant letter in letter-sound mode: the consonant and a
/// stressed neutral vowel, "bə", the syllable a letter's sound alone has
/// when it is spelled. The full schwa vowel, which both kinds of voices
/// render inside running speech (the recorded voices by their e).
pub fn phonemize_letter_sound(word: &mut Word) {
    phonemize_letter_sound_in(word, &Alphabet::SOUTH_SLAVIC);
}

/// [`phonemize_letter_sound`] with the letters of a language's alphabet.
pub fn phonemize_letter_sound_in(word: &mut Word, alphabet: &Alphabet) {
    // Hm: the vowel stands before the m it is hummed with
    if let Some(h) = word.w.iter().rposition(|&c| c == 'h').filter(|&h| h + 1 < word.w.len()) {
        for (i, c) in word.w.clone().into_iter().enumerate() {
            if i == h + 1 {
                word.add_phone(Ph::Ax, i, true);
            }
            word.add_phone((alphabet.consonant)(&[c]), i, false);
        }
        word.stress = Some(0);
        return;
    }
    let consonant = match (alphabet.consonant)(&word.w) {
        Ph::Sil => word.w.first().map_or(Ph::Sil, |&c| (alphabet.consonant)(&[c])),
        ph => ph,
    };
    word.add_phone(consonant, 0, false);
    word.add_phone(Ph::Ax, word.w.len().saturating_sub(1), true);
    word.stress = Some(0);
}

/// Joins the parts of a word with inner capitals back into one word where
/// `known` knows the whole, or where every part is one syllable (counted by
/// `syllables`), the last perhaps with a case ending: TalkBack, TalkBacku,
/// GitHub, PayPal are compounds stressed on their first part, not two words.
pub fn join_camel(
    tokens: Vec<Word>,
    syllables: impl Fn(&[char]) -> usize,
    known: impl Fn(&[char]) -> bool,
) -> Vec<Word> {
    let one_syllable = |part: &[char], last: bool| {
        syllables(part) == 1
            || (last
                && ["a", "u", "e", "i", "om", "em", "ov", "ova"].iter().any(|ending| {
                    let length = ending.chars().count();
                    part.len() > length + 1 && ends_with(part, ending) && syllables(&part[..part.len() - length]) == 1
                }))
    };
    let mut out: Vec<Word> = Vec::with_capacity(tokens.len());
    let mut tokens = tokens.into_iter().peekable();
    while let Some(first) = tokens.next() {
        let mut parts = vec![first];
        while let Some(part) = tokens.next_if(|next| next.camel_join) {
            parts.push(part);
        }
        if parts.len() > 1 {
            let joined: Vec<char> = parts.iter().flat_map(|part| part.w.iter().copied()).collect();
            let last = parts.len() - 1;
            let short_parts = parts.iter().enumerate().all(|(i, part)| one_syllable(&part.w, i == last));
            if short_parts || known(&joined) {
                let mut parts = parts.into_iter();
                let mut word = parts.next().unwrap_or_default();
                for part in parts {
                    word.w.extend(part.w);
                    word.marks.extend(part.marks);
                    word.all_caps &= part.all_caps;
                    word.before_hyphen = part.before_hyphen;
                }
                word.camel = false;
                out.push(word);
                continue;
            }
        }
        out.extend(parts);
    }
    out
}
