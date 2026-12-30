//! One clause of text to phones: the lexical stress of every word, the clitics,
//! the accents that depend on the words around a word, and the sound changes
//! between words. One text in `hr`, `sr` and `bs`, with the words of all three
//! (što and šta, dijete and dete): change them together (ISSUES.md I-199;
//! `the_three_languages_have_one_set_of_accents` checks it).

use super::english::{english_entry, english_rule, english_spelling, english_word};
use super::frontend::Frontend;
use super::lexicon::Entries;
use super::phonemize::{phonemize, syllable_count};
use super::stress::{StressResult, StressRules, VerbCue};
use super::words::{COUNTING_NUMBERS, ENCLITICS, FUNCTION_WORDS, PROCLITICS, QUESTION_WORDS, Words};
use crate::formant::phones::{Accent, Ph, PhClass, Phone};
use crate::prosody::Utterance;
use crate::text::frontend::Word;
use crate::text::frontend::letters::{
    MARK_FALL, MARK_LONG, MARK_RISE, MARK_STRESS, ends_with, ends_with_any, eq, has_at, has_inner_syllabic_r,
    has_vowel, is_one_of, is_vowel_letter, starts_with,
};
use crate::text::frontend::notation::LexEntry;
use crate::text::frontend::sounds::{is_postalveolar, voiced_of, voiceless_of};
use crate::text::frontend::tokenizer::{expand_words, join_camel, rewrite_foreign, tokenize};
use crate::text::frontend::utterance::{ensure_accent, finish_utterance};
use crate::text::{Punctuation, cyrillic};

/// The longest stem of `stems` a word begins with: the word less up to
/// three letters, and at least two letters.
fn longest_stem<'a>(stems: &'a Entries, w: &[char]) -> Option<&'a LexEntry> {
    let shortest = if w.len() > 3 { w.len() - 3 } else { 1 }.max(2);
    (shortest..=w.len()).rev().find_map(|len| stems.get(&w[..len]))
}

impl Frontend {
    fn user_stem_matches(&self, w: &[char]) -> bool {
        longest_stem(&self.user_stems, w).is_some()
    }
}

/// The voices say no length after the accent (dòbivā is *dòbiva*), as Croatian is
/// commonly spoken; the maintainer asked for it in all three languages on 26
/// December 2026 (ISSUES.md I-199). The dictionaries' lengths may stand in the
/// tables all the same. Kept are those of the words marked so (`LONG_AFTER`:
/// jùnāk, nȉvō), and what the text or the user's own entries write.
fn drop_lengths_after_the_accent(frontend: &Frontend, words: &mut [Word]) {
    for word in words {
        let Some(stress) = word.stress else { continue };
        if word.explicit_stress || word.user_accent || frontend.lexicon.long_after.contains(&word.w) {
            continue;
        }
        let letters = word.nucleus_letters();
        for (k, &letter) in letters.iter().enumerate().skip(stress + 1) {
            // The one syllable of a long ije keeps its own length (uvijek)
            let ije = letter >= 2 && has_at(&word.w, letter - 2, "ije") && !letters.contains(&(letter - 2));
            if !ije {
                word.set_long(k, false);
            }
        }
    }
}

/// Puts the stress a rule found on the word.
fn apply(word: &mut Word, r: StressResult) {
    word.stress = usize::try_from(r.nucleus).ok();
    word.accent = r.accent;
    if r.is_long {
        word.set_long(usize::try_from(r.nucleus).unwrap_or(usize::MAX), true);
    }
}

/// "ti" and "mi" are the dative clitics (Kažem ti, Daj mi) or the stressed
/// pronouns tȋ, mȋ. A clitic cannot follow a lone conjunction (A ti?, I ti i
/// ja, Ni mi ne znamo), and a verb of the second person singular does not
/// take the dative ti (that is sebi, si), so next to one the word is its
/// subject: Kako si ti?, Jesi li ti to rekao?, Što ti radiš?; mi the same
/// next to the first person plural (Što mi radimo?, Jesmo li mi?).
fn stressed_pronoun(words: &[Vec<char>], i: usize) -> bool {
    let w = &words[i];
    let you = eq(w, "ti");
    if !you && !eq(w, "mi") {
        return false;
    }
    if i > 0 && is_one_of(&words[i - 1], &["a", "i", "ni"]) {
        return true;
    }
    let agrees = |v: &[char]| {
        let long = v.iter().filter(|&&c| is_vowel_letter(c)).count() >= 2;
        if you {
            // radiš, kažeš, imaš; not naš, vaš, baš (one syllable)
            is_one_of(v, &["si", "jesi", "nisi", "ćeš", "nećeš", "hoćeš", "znaš", "daš"])
                || (long && ends_with_any(v, &["aš", "eš", "iš"]))
        } else {
            // radimo, idemo, znamo; not the adverbs samo, tamo, mimo
            is_one_of(v, &["smo", "jesmo", "nismo", "ćemo", "nećemo", "hoćemo", "bismo"])
                || (long
                    && ends_with_any(v, &["amo", "emo", "imo"])
                    && !is_one_of(
                        v,
                        &["samo", "tamo", "ovamo", "onamo", "kamo", "nekamo", "nikamo", "svakamo", "mimo"],
                    ))
        }
    };
    if i > 0 {
        // Jesi li ti
        let before = if eq(&words[i - 1], "li") && i > 1 { i - 2 } else { i - 1 };
        if agrees(&words[before]) {
            return true;
        }
    }
    words.get(i + 1).is_some_and(|next| agrees(next))
}

/// Listener preference: every Croatian tiflo- compound has an accent on
/// tiflo and one on its second component, including established loans.
/// Analyze the components independently, but join their phones into one
/// word so there is no pause or word-initial lengthening at the boundary.
/// Written accents and the user's whole-word/stem/verb entries still win.
fn split_tiflo(frontend: &Frontend, words: Vec<Word>) -> Vec<Word> {
    let mut compounds = Vec::with_capacity(words.len());
    for mut word in words {
        let tail_text = if starts_with(&word.w, "tiflo") { &word.w[5..] } else { &[] };
        let mut split = !tail_text.is_empty()
            && (has_vowel(tail_text) || has_inner_syllabic_r(tail_text))
            && !word.letter_name
            && !word.is_marked()
            && !frontend.user_exact.contains_key(&word.w)
            && !frontend.user_stem_matches(&word.w);
        if split && let Some(verbs) = frontend.user_verbs() {
            let mut probe = Word::new(&word.w);
            phonemize(&mut probe);
            let rules = StressRules::new(&probe, true, Some(verbs));
            split = !rules.verb_form_in(verbs, &mut StressResult::default());
        }
        if split {
            let tail = Word { joined: true, attached: true, before_hyphen: word.before_hyphen, ..Word::new(tail_text) };
            word.w.truncate(5);
            word.marks.truncate(5);
            word.before_hyphen = false;
            compounds.extend([word, tail]);
        } else {
            compounds.push(word);
        }
    }
    compounds
}

/// The ijekavian spelling of an ekavian or ikavian word (mleko, mliko: mlijeko),
/// whose accent it has (the maintainer, 26 December 2026, ISSUES.md I-199). Not
/// of a word with an entry of its own, the user's or the lexicon's, of a name of
/// the tables (Bela), nor of one with accents written.
fn ijekavian_word<'a>(frontend: &'a Frontend, word: &Word, first: bool) -> Option<&'a [char]> {
    let lexicon = frontend.lexicon;
    let ijekavian = lexicon.ijekavian.get(&word.w)?;
    let own = word.is_marked()
        || word.letter_name
        || word.foreign
        || lexicon.exact.contains_key(&word.w)
        || frontend.user_exact.contains_key(&word.w)
        || frontend.user_stem_matches(&word.w)
        || frontend.user_verbs().is_some_and(|verbs| {
            StressRules::new(word, true, Some(verbs)).verb_form_in(verbs, &mut StressResult::default())
        });
    let name = word.capitalized
        && !word.all_caps
        && lexicon.proper.contains_key(&word.w)
        && !((first || word.after_opening) && lexicon.proper_mid.contains(&word.w));
    (!own && !name).then_some(ijekavian)
}

/// The phones and the lexical stress of one word. `first` says the word
/// opens the clause, `at_head` that only words a command may follow stand
/// before it.
fn analyze(frontend: &Frontend, word: &mut Word, first: bool, at_head: bool, verb_cue: VerbCue) {
    let lexicon = frontend.lexicon;
    let user_verbs = frontend.user_verbs();
    phonemize(word);
    let n = word.nuclei.len();
    if n == 0 {
        word.clitic = true;
        word.prominence = 0;
        return;
    }
    if let Some(ijekavian) = ijekavian_word(frontend, word, first) {
        let mut twin = Word {
            all_caps: word.all_caps,
            capitalized: word.capitalized,
            after_opening: word.after_opening,
            ..Word::new(ijekavian)
        };
        analyze(frontend, &mut twin, first, at_head, verb_cue);
        if twin.nuclei.len() == n
            && let Some(stress) = twin.stress
        {
            word.stress = Some(stress);
            word.accent = twin.accent;
            word.user_accent = twin.user_accent;
            let long = twin.nucleus_mut(stress).is_some_and(|phone| phone.is_long);
            word.set_long(stress, long);
            return;
        }
    }

    let nucleus_letters = word.nucleus_letters();
    let nucleus_from_letter = |letter: usize| nucleus_letters.iter().position(|&at| at >= letter).unwrap_or(n - 1);
    // A word spelled the English way, unless the English table has it
    // as a native word (Emilia, Julia: the names Emilija, Julija)
    let english_shape =
        !word.letter_name && english_spelling(&word.spelled) && english_entry(&word.spelled) != Some(None);

    // 1. Accent marks written in the text
    for i in 0..word.marks.len() {
        let mark = word.marks[i];
        if mark == 0 {
            continue;
        }
        let k = nucleus_from_letter(i);
        if mark & MARK_LONG != 0 {
            word.set_long(k, true);
        }
        if mark & MARK_STRESS != 0 {
            word.stress = Some(k);
            word.explicit_stress = true;
            word.accent = if mark & MARK_FALL != 0 {
                Accent::Falling
            } else if mark & MARK_RISE != 0 {
                Accent::Rising
            } else {
                Accent::None
            };
        }
    }

    // A command at the head of its clause is the verb even where the
    // built-in lexicon has the noun of the same spelling ("Napomeni mu",
    // but "u napomeni"); the rules below find it. The user's entries
    // still win.
    let command_at_head = word.stress.is_none()
        && at_head
        && StressRules::new(word, true, user_verbs).verb_form().nucleus >= 0
        && StressRules::new(word, false, user_verbs).verb_form().nucleus < 0;

    // 2. Lexicon: exact form, then the longest stem; the user's entries
    // before the built-in ones at every step. A word of one syllable
    // spelled with a foreign letter is not the native word it is
    // rewritten to ("Wi" of Wi-Fi is not the pronoun vȋ).
    if word.stress.is_none() && !(word.foreign && n == 1) {
        // User stems and verbs must also precede built-in exact forms:
        // adding a dictionary correction must not disable an existing
        // personal accent (for example a povucite verb override).
        let mut entry: Option<LexEntry> =
            frontend.user_exact.get(&word.w).or_else(|| longest_stem(&frontend.user_stems, &word.w)).copied();
        word.user_accent = entry.is_some();
        if entry.is_none()
            && let Some(verbs) = user_verbs
        {
            let mut r = StressResult::default();
            if StressRules::new(word, at_head, user_verbs).with_verb_cue(verb_cue).verb_form_in(verbs, &mut r) {
                apply(word, r);
                word.user_accent = true;
            }
        }
        let user_stem = frontend.user_stem_matches(&word.w);
        // Place names and personal names (the tables of towns, villages,
        // regions, names and surnames) for a word written with a capital
        // letter, so that a village or a name spelled like a common word
        // does not change that word (Púla, pȕla; Mȋrna, mìrna); not in text
        // written all in capitals, where a capital says nothing (ZATVORI
        // PROZOR). The first word of a clause has its capital anyway: there
        // a name spelled like a common word (Bȃr, bar) and a word of the
        // built-in lexicon keep the common reading. A form that is only a
        // name is the name in any case (katić, KATIĆ: the maintainer's rule
        // of 2026-12-08, ISSUES.md I-36), unless the built-in lexicon has
        // the spelling or the word is a letter's name. A stem of the user's
        // comes before the tables.
        let name_only =
            lexicon.proper_any.contains(&word.w) && !lexicon.exact.contains_key(&word.w) && !word.letter_name;
        if entry.is_none()
            && !word.user_accent
            && !command_at_head
            && ((word.capitalized && !word.all_caps) || name_only)
            && !user_stem
        {
            let clause_start = first || word.after_opening;
            if !(clause_start && (lexicon.exact.contains_key(&word.w) || lexicon.proper_mid.contains(&word.w))) {
                entry = lexicon.proper.get(&word.w).copied();
            }
        }
        if entry.is_none() && !word.user_accent && !command_at_head {
            entry = lexicon.exact.get(&word.w).copied();
        }
        // The key control is k^ontrol in every form (a tester's accent; the English table
        // has contról), not kontróla (I-334). Ctrl is kontról, the Croatian word (I-337)
        let is_control = word.w.starts_with(&['k', 'o']) && word.spelled.starts_with(&['c', 'o']);
        if entry.is_none() && !word.user_accent && !user_stem && is_control {
            entry = Some(LexEntry { stress_letter: Some(1), accent: Accent::Falling, long_letters: 0 });
        }
        // English words (see "English words"): after the native
        // lexicon, before its stems, which would take English words
        // for native ones with an ending; a stem of the user's wins.
        if entry.is_none()
            && !word.user_accent
            && !word.letter_name
            && !user_stem
            && let Some(letter) = english_word(&word.spelled, english_shape)
        {
            // The nucleus of a letter of the spelling as written (x, q, w
            // and y rewritten after it)
            let rewritten = word.origin.iter().take_while(|&&origin| origin < letter).count();
            word.stress = Some(nucleus_from_letter(rewritten));
            word.english = true;
        }
        if entry.is_none() && !word.user_accent && !word.english {
            let shortest = if word.w.len() > 3 { word.w.len() - 3 } else { 1 }.max(2);
            // The comparative in -iji has an accent of its own, which the rules
            // give it (bogàtijī, not that of bȍgat*; I-201)
            let positive = ends_with_any(&word.w, &["iji", "ija", "ije", "iju"]).then_some(shortest);
            for len in (shortest..=word.w.len()).rev() {
                let prefix = &word.w[..len];
                entry = frontend.user_stems.get(prefix).copied();
                word.user_accent |= entry.is_some();
                if entry.is_none() && !command_at_head && positive != Some(len) {
                    entry = lexicon.stems.get(prefix).copied();
                }
                if entry.is_some() {
                    break;
                }
            }
            // The generated table of common words, after every entry written
            // by hand and before the rules
            if entry.is_none() && !command_at_head {
                entry = lexicon.common.get(&word.w);
            }
        }
        if let Some(entry) = entry {
            if let Some(letter) = entry.stress_letter {
                word.stress = Some(nucleus_from_letter(usize::from(letter)));
                word.accent = entry.accent;
            }
            for (k, &letter) in nucleus_letters.iter().enumerate() {
                if letter < 32 && entry.long_letters & (1 << letter) != 0 {
                    word.set_long(k, true);
                }
            }
        }
    }

    // 3. Suffix rules, 4. default: first syllable; an English word by
    // the English rules
    if word.stress.is_none() && english_shape {
        let native = StressRules::new(word, at_head, user_verbs).with_verb_cue(verb_cue).derivation();
        if native.nucleus >= 0 {
            apply(word, native);
        } else {
            // The letter of the spelling as written each nucleus comes from
            let spelled: Vec<usize> =
                nucleus_letters.iter().filter_map(|&letter| word.origin.get(letter).copied()).collect();
            word.stress = Some(english_rule(&word.spelled, &spelled));
            word.english = true;
        }
    }
    if word.stress.is_none() {
        let rules = StressRules::new(word, at_head, user_verbs).with_verb_cue(verb_cue);
        let mut r = rules.strong();
        if r.nucleus < 0 {
            r = rules.weak();
        }
        if r.nucleus >= 0 {
            apply(word, r);
        } else {
            word.stress = Some(0);
        }
    }

    // Tone: only falling accents on monosyllables, only rising accents
    // on non-initial syllables. An English word has a plain stress,
    // its pitch peak inside the stressed vowel, wherever it is.
    if n == 1 {
        word.accent = Accent::Falling;
    } else if word.english {
        word.accent = Accent::Neutral;
    } else if word.stress.is_some_and(|stress| stress > 0) {
        word.accent = Accent::Rising;
    } else if word.accent == Accent::None {
        word.accent = Accent::Neutral;
    }
}

/// uključi, isključi and preskoči are the command (uključi zvuk; "Tipka
/// uključi"), in the middle of a clause too, unless the clause shows the third
/// person (the maintainer's decision of 2026-12-15, ISSUES.md I-58, and mark
/// of 2026-12-30, I-335): after the
/// subjects and adverbs that stand by one (on uključi, netko uključi,
/// ponekad uključi), also past a clitic or "samo" (on samo uključi, on vas
/// uključi), after "se" up to four words before, the verb's own (Zaslon se
/// nakon minute uključi), within a clause that da, kad, ako, čim, dok or koji
/// opened (da se uključi, kad netko uključi svjetlo), or joined to what comes
/// before it, which process() asks only where that is no command (Ivan dođe i
/// uključi svjetlo), unless that is one after a phrase (U postavkama pronađi
/// Bluetooth i uključi ga). An adverb that opens the clause is a label's
/// (Automatski uključi titlove, Uvijek uključi), and a noun right before the
/// verb (Ivan uključi svjetlo) is no such mark: both read as the command.
fn switches_on_its_own(before: &[Vec<char>]) -> bool {
    #[rustfmt::skip] // rows of words
    const SUBJECTS: &[&str] = &[
        "on", "ona", "ono", "tko", "netko", "nitko", "svatko", "itko", "što", "nešto", "ništa", "ponekad", "često",
        "nikad", "nikada", "obično", "tada", "ko", "neko", "niko", "svako", "iko", "šta",
    ];
    const LABEL_ADVERBS: &[&str] = &["uvijek", "uvek", "automatski", "stalno", "opet"];
    const JOINING: &[&str] = &["i", "pa", "te", "ili", "a"];
    #[rustfmt::skip]
    const OPENERS: &[&str] = &[
        "da", "kad", "kada", "ako", "čim", "dok", "ukoliko", "jer", "iako", "premda", "neka", "koji", "koja", "koje",
        "gdje", "gde", "kako", "zašto",
    ];
    const BETWEEN: &[&str] = &["samo", "me", "te", "ga", "je", "ju", "nas", "vas", "ih", "mi", "ti", "mu", "im"];
    #[rustfmt::skip] // rows of words
    const COMMANDS: &[&str] = &[
        "pronađi", "otvori", "odaberi", "izaberi", "dodirni", "pritisni", "klikni", "povuci", "idi", "uđi", "prijeđi",
        "pokreni", "potraži", "nađi", "pređi",
    ];
    let subject = before.iter().rposition(|w| !is_one_of(w, BETWEEN));
    let own_se = before.iter().rev().take(4).take_while(|w| !is_one_of(w, JOINING)).any(|w| eq(w, "se"));
    let joined = before.len() > 1 && before.last().is_some_and(|w| is_one_of(w, JOINING));
    let command_before = before.first().is_some_and(|w| is_one_of(w, &["u", "na", "za", "s", "sa", "kod", "pod"]))
        && before.iter().any(|w| is_one_of(w, COMMANDS));
    subject.is_some_and(|at| is_one_of(&before[at], SUBJECTS) || (at > 0 && is_one_of(&before[at], LABEL_ADVERBS)))
        || own_se
        || before.iter().any(|w| is_one_of(w, OPENERS))
        || (joined && !command_before)
}

/// niz is the noun nȋz (niz podataka, u nizu) unless it is the preposition
/// "down": before a word in -u, the feminine accusative (niz ulicu, niz
/// strmu stijenu), where the noun has a genitive, which never ends so, or
/// before another thing one goes down (niz stepenice, niz Dunav). Of the 85
/// tokens of hr500k (CLARIN.SI 11356/1792) 80 are the noun (ISSUES.md I-58).
fn preposition_niz(spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of words
    const DOWN: &[&str] = &[
        "stepenice", "stube", "stubište", "skale", "ljestve", "put", "potok", "brdo", "brijeg", "padine", "obronak",
        "obronke", "litice", "vjetar", "obraz", "obraze", "lice", "čelo", "leđa", "ramena", "rame", "tijelo", "grlo",
        "vrat", "nos", "ruke", "noge", "zid", "zidove", "prozor", "prozore", "staklo", "krov", "uže", "popis",
        "izbornik", "hodnik", "tobogan", "dimnjak", "kanal", "dunav", "jarak", "tok", "stepenište", "merdevine", "vetar",
        "telo", "spisak", "meni", "reku", "rijeku", "reke", "rijeke", "breg", "stomak",
    ];
    let accusative = |w: &[char]| w.last().is_some_and(|&c| matches!(c, 'u' | 'e' | 'i' | 'o'));
    match (spelling.get(i + 1), spelling.get(i + 2)) {
        (Some(next), _) if is_one_of(next, DOWN) => true,
        (Some(next), _) if next.len() > 3 && ends_with(next, "u") => true,
        (Some(next), Some(second)) => {
            accusative(next) && !ends_with_any(next, &["je", "će"]) && is_one_of(second, DOWN)
        }
        _ => false,
    }
}

/// Whether what stands before a noun's genitive calls for one: a
/// preposition, a pronoun or an adjective in the genitive (od posljednjeg
/// nastupa, svog poziva), a word of quantity or a number (pet poziva, dva
/// propuštena poziva), a verbal noun (obavljanje poziva), or a noun that
/// often governs one, on a screen too (broj poziva, Pregled poziva, dan
/// nastupa; but Drugi dan nastupa Oliver is the verb).
fn calls_for_genitive(before: &[Vec<char>]) -> bool {
    #[rustfmt::skip] // rows of words
    const BEFORE: &[&str] = &[
        "od", "do", "iz", "bez", "kod", "s", "sa", "nakon", "prije", "poslije", "tijekom", "prilikom", "povodom",
        "između", "izvan", "unutar", "poput", "zbog", "radi", "uoči", "oko", "preko", "putem", "umjesto", "osim",
        "protiv", "puno", "mnogo", "koliko", "toliko", "nekoliko", "previše", "premalo", "par", "više", "manje",
        "malo", "dosta", "pet", "šest", "sedam", "osam", "devet", "sto", "dvjesto", "tristo", "petsto", "tisuću",
        "tisuće", "tisuća", "dva", "tri", "četiri", "oba", "njihova", "njegova", "njezina", "njena", "broj", "broja",
        "broju", "brojem", "cijena", "cijene", "cijenu", "slučaju", "vrsta", "vrste", "popis", "popisa", "popisu",
        "kraj", "kraja", "kraju", "početak", "početka", "početku", "način", "nema", "nemam", "ima", "sredstvo",
        "zabrana", "zabranu", "povijest", "povijesti", "pregled", "lista", "dnevnik", "zapisnik", "prijenos", "prekid",
        "postavke", "zvuk", "glasnoća", "snimka", "snimku", "tema", "naziv", "datum", "mjesto", "video", "raspored",
        "program", "dio", "tijek", "minuta", "minute", "najava", "najave", "najavu", "kvaliteta", "kvalitete",
        "kvalitetu", "organizator", "organizatori", "uspjeh", "uspjeha", "polovica", "polovice", "polovicu", "posle", "pre",
        "tokom", "usled", "uslijed", "dvesta", "dvesto", "hiljadu", "hiljade", "hiljada", "istorija", "istorije", "istoriji",
        "spisak", "spiska", "spisku", "deo", "tok", "minut", "snimak", "mesto", "jačina", "uspeh", "uspeha",
    ];
    // Nouns of time, which govern a genitive at the head of the clause or
    // after a preposition (na dan nastupa), and otherwise say when
    const TIMES: &[&str] = &["dan", "termin", "vrijeme", "vreme", "večer", "veče"];
    const PREPOSITIONS: &[&str] = &["na", "za", "u", "o", "po", "do", "od", "uz", "pred"];
    const ENDINGS: &[&str] = &[
        "og", "oga", "eg", "ega", "ih", "anje", "enje", "anja", "enja", "anju", "enju", "anjem", "enjem", "deset",
        "naest", "ost", "osti",
    ];
    #[rustfmt::skip] // rows of words
    const NOT_GENITIVE: &[&str] = &[
        "ih", "njih", "njega", "toga", "koga", "nikoga", "čega", "bog", "kolega", "gost", "gosti", "sanja", "vanja",
        "tanja", "janja", "danja",
    ];
    const COUNTED_TIMES: &[&str] = &[
        "puta", "dana", "sata", "tjedna", "nedelje", "nedjelje", "sedmice", "mjeseca", "meseca", "vikenda", "navrata",
    ];
    let Some((w, rest)) = before.split_last() else { return false };
    let opens = rest.last().is_none_or(|w| is_one_of(w, PREPOSITIONS));
    let few = rest.last().is_some_and(|w| is_one_of(w, &["dva", "tri", "četiri", "oba"]));
    is_one_of(w, BEFORE)
        || (opens && is_one_of(w, TIMES))
        // a psychologist, an epidemiologist (poziva na oprez)
        || (ends_with_any(w, ENDINGS) && !is_one_of(w, NOT_GENITIVE) && !ends_with(w, "olog"))
        || (few && ends_with(w, "a") && !is_one_of(w, COUNTED_TIMES))
        // poruka i poziva, a phone's log
        || (eq(w, "i") && rest.last().is_some_and(|w| is_one_of(w, &["poruka", "nastupa", "poziva"])))
}

/// The word before `i` that governs it, past up to two words `modifier`
/// accepts ("o svom novom radu"): its index plus one, 0 when the modifiers
/// reach the head of the clause.
fn before_modifiers(spelling: &[Vec<char>], i: usize, modifier: impl Fn(&[char]) -> bool) -> usize {
    let mut cue = i;
    while cue > 0 && i - cue < 2 && modifier(&spelling[cue - 1]) {
        cue -= 1;
    }
    cue
}

/// pita is the verb, pȋtā of pítati, unless the clause shows the pie, pȉta
/// (the accent queue of 21 December 2026, ISSUES.md I-78). The verb is by
/// far the commoner one: all 8 tokens of hr500k (CLARIN.SI 11356/1792), and
/// the default. The pie is read
/// - before what it is made of (pita od jabuka, pita s domaćim sirom), a kind
///   of it or the bread of that name (pita zeljanica, pita kruh);
/// - before "za" and a meal, at the head of the clause or after "je" with a
///   word of time before it (Danas je pita za ručak; but Marko pita za ručak,
///   Mama je pita za ručak);
/// - after an adjective of food (topla pita). Not "ova", "prva" or a
///   country's (Ova pita koliko je sati, Turska pita za cijenu);
/// - beside what is done with it or said of it, with "se" or "je" between
///   (Jede mi se pita, Kako se pravi pita, Gotova je pita, Kad je pita gotova,
///   Pita je na stolu, Pita se peče; but Dok jede pita me);
/// - beside another food (Burek i pita, Pita i jogurt);
/// - alone as a heading.
///
/// Not cues: "je" and "se" by themselves (On je pita kako je, On se pita).
/// After a number or "vrste" it is the genitive plural pȋtā (pet pita sa
/// sirom), long like the verb.
fn pita_is_a_pie(spelling: &[Vec<char>], i: usize, punct: Punctuation) -> bool {
    #[rustfmt::skip] // rows of words
    const MADE_OF: &[&str] = &[
        "jabuka", "jabuke", "sira", "mesa", "višanja", "trešanja", "krumpira", "krompira", "špinata", "spanaća",
        "bundeve", "tikve", "tikvica", "kupusa", "zelja", "blitve", "luka", "poriluka", "praziluka", "gljiva",
        "pečuraka", "šljiva", "borovnica", "maka", "oraha", "lješnjaka", "lešnika", "krušaka", "limuna", "čokolade",
        "banana", "rabarbare", "piletine", "povrća", "voća", "heljde", "kora", "jaja", "vrhnja", "pavlake", "kajmaka",
        "skute", "tune", "lososa", "šunke", "slanine", "bresaka", "breskvi", "marelica", "kajsija", "malina", "jagoda",
        "grožđa", "cimeta", "kokosa", "koprive", "tijesta", "testa", "griza", "brašna", "šparoga", "dunja", "badema",
        "mrkve", "kupina", "riže", "pirinča", "ribe", "pudinga",
    ];
    #[rustfmt::skip]
    const FILLED_WITH: &[&str] = &[
        "jabukama", "sirom", "mesom", "višnjama", "trešnjama", "krumpirom", "krompirom", "špinatom", "spanaćem",
        "bundevom", "tikvicama", "kupusom", "zeljem", "blitvom", "lukom", "porilukom", "prazilukom", "gljivama",
        "pečurkama", "šljivama", "borovnicama", "makom", "orasima", "lješnjacima", "lešnicima", "kruškama", "limunom",
        "čokoladom", "bananama", "rabarbarom", "piletinom", "povrćem", "voćem", "heljdom", "jajima", "vrhnjem",
        "pavlakom", "kajmakom", "skutom", "tunom", "lososom", "šunkom", "slaninom", "breskvama", "marelicama",
        "kajsijama", "malinama", "jagodama", "grožđem", "cimetom", "kokosom", "koprivom", "sladoledom", "jogurtom",
    ];
    #[rustfmt::skip]
    const KINDS: &[&str] = &[
        "sirnica", "zeljanica", "krumpiruša", "krompiruša", "tikvenica", "bundevara", "savijača", "štrudla",
        "kruh", "kruha", "kruhu", "kruhom", "hleb", "hleba", "hljeb", "hljeba", "giros", "gyros",
    ];
    const MEALS: &[&str] = &["ručak", "večeru", "doručak", "desert", "dezert", "užinu", "gablec", "marendu"];
    #[rustfmt::skip]
    const OF_FOOD: &[&str] = &[
        "topla", "vruća", "hladna", "mlaka", "domaća", "ukusna", "slasna", "slatka", "slana", "preslana", "preslatka",
        "fina", "odlična", "izvrsna", "pečena", "nepečena", "zapečena", "zagorena", "svježa", "sveža", "hrskava",
        "sočna", "masna", "posna", "lisnata", "vučena", "razvučena", "motana", "gotova", "bakina", "mamina", "dobra",
        "najbolja", "spremna", "ispečena", "voćna", "mesna", "lijena", "lenja", "bosanska",
    ];
    #[rustfmt::skip]
    const DONE_WITH: &[&str] = &[
        "jede", "pojela", "peče", "ispekla", "zapekla", "zagorjela", "zagorela", "ohladila", "hladi", "podgrijala",
        "podgrejala", "ostala", "reže", "seče", "siječe", "služi", "poslužuje", "miriše", "raspala", "ohladi", "ispeče",
        "zapeče", "izgorjela", "izgorela", "pravi", "priprema", "napravila",
    ];
    const PLACES: &[&str] = &["stolu", "pećnici", "rerni", "hladnjaku", "frižideru", "tanjuru", "tanjiru"];
    const DEGREES: &[&str] =
        &["jako", "vrlo", "baš", "još", "bila", "već", "sad", "sada", "tako", "stvarno", "malo", "uvijek", "uvek"];
    // pet pita, vrste pita: the genitive plural
    #[rustfmt::skip]
    const COUNTED: &[&str] = &[
        "pet", "šest", "sedam", "osam", "devet", "deset", "dvadeset", "sto", "nekoliko", "mnogo", "puno", "više",
        "manje", "malo", "koliko", "toliko", "par", "vrsta", "vrste", "vrstu", "vrsti", "komad", "komada", "recept",
        "recepti", "recepata", "bez", "od",
    ];
    // Words after which "pita s lukom" is the pie; after a noun or a name it
    // may be who asks (Konobar pita s lukom ili bez luka)
    #[rustfmt::skip]
    const BEFORE_A_NOUN: &[&str] = &[
        "je", "nije", "se", "i", "ili", "a", "ova", "ta", "jedna", "naša", "moja", "tvoja", "vaša", "njena", "svaka",
        "neka", "nova", "velika", "mala", "cijela", "cela", "bila", "danas", "kao", "uz",
    ];
    // Danas je pita za ručak; but Marko je pita za ručak asks her
    #[rustfmt::skip]
    const WHEN: &[&str] = &[
        "danas", "sutra", "jučer", "juče", "večeras", "sinoć", "sada", "sad", "opet", "tu", "tamo", "onda", "nedjeljom",
        "nedeljom", "subotom", "petkom", "uvijek", "uvek", "ovo", "to",
    ];
    const WITHOUT: &[&str] = &["kora", "glutena", "šećera", "mesa", "jaja", "kvasca", "sira"];
    const BESIDE: &[&str] =
        &["burek", "jogurt", "kolač", "kolači", "salata", "juha", "supa", "torta", "ajran", "kava", "kafa", "štrudla"];
    let before = |back: usize| i.checked_sub(back).map(|at| &spelling[at][..]);
    let after = |ahead: usize| spelling.get(i + ahead).map(Vec::as_slice);
    let is = |word: Option<&[char]>, list: &[&str]| word.is_some_and(|w| is_one_of(w, list));
    if spelling.len() == 1 {
        return matches!(punct, Punctuation::None | Punctuation::Colon | Punctuation::Newline);
    }
    // pet pita sa sirom, vrste pita: the genitive plural, long like the verb
    if is(before(1), COUNTED) {
        return false;
    }
    // Past one adjective: od kiselih jabuka, s domaćim sirom
    let of = |list: &[&str]| is(after(2), list) || is(after(3), list);
    if (is(after(1), &["od"]) && of(MADE_OF))
        || (is(after(1), &["bez"]) && of(WITHOUT))
        || (is(after(1), &["s", "sa"]) && of(FILLED_WITH) && (i == 0 || is(before(1), BEFORE_A_NOUN)))
        || is(after(1), KINDS)
        || is(before(1), OF_FOOD)
        || (is(before(1), &["i", "ili"]) && is(before(2), BESIDE))
        || (is(after(1), &["i", "ili"]) && is(after(2), BESIDE))
    {
        return true;
    }
    if is(after(1), &["za"]) && is(after(2), MEALS) {
        return i == 0
            || is(before(1), &["bila"])
            || (is(before(1), &["je", "nije"]) && (i == 1 || is(before(2), WHEN)));
    }
    let asks_someone = is(after(1), &["me", "te", "ga", "nas", "vas", "ih", "li"]) || is(after(2), &["li"]);
    if is(before(1), &["se", "je", "nije"]) && !asks_someone {
        // Jede mi se pita, Ispekla se pita, Gotova je pita, with a pronoun's
        // clitic before "se" or "je"; Kad je pita gotova, Dok se pita peče
        let past = if is(before(2), &["mi", "ti", "mu", "joj", "nam", "vam", "im"]) { 3 } else { 2 };
        let own = if is(before(1), &["se"]) { DONE_WITH } else { OF_FOOD };
        if is(before(past), DONE_WITH) || is(before(past), own) || is(after(1), own) {
            return true;
        }
    }
    // Danas se jede pita, Kako se pravi pita
    if is(before(2), &["se"]) && is(before(1), DONE_WITH) && !asks_someone {
        return true;
    }
    // Pita je vruća, Pita je bila jako ukusna, Pita mi je zagorjela, Pita
    // nije na stolu, Pita će biti gotova, Pita se peče
    let mut at = if is(after(1), &["mi", "ti", "mu", "joj", "nam", "vam", "im"]) { 2 } else { 1 };
    if is(after(at), &["je", "nije"]) || (is(after(at), &["će", "neće"]) && is(after(at + 1), &["biti"])) {
        at += if is(after(at + 1), &["biti"]) { 2 } else { 1 };
        for _ in 0..2 {
            at += usize::from(is(after(at), DEGREES));
        }
        return is(after(at), OF_FOOD)
            || is(after(at), DONE_WITH)
            || (is(after(at), &["na", "u"]) && is(after(at + 1), PLACES));
    }
    is(after(at), &["se"]) && is(after(at + 1), DONE_WITH) && !is(after(at + 2), &["li"])
}

/// Croatian sȃt/rȃd/dȃr/bȏl/glȃs/rȇp/zvȗk/stȃn keep falling accents in D sg, but have rising
/// L sg sátu/rádu/dáru/bólu, and vlȃst, bȏl (f.), strána, vijȇst, čȃr have
/// vlásti, bóli, stráni, vijésti, čári (Školski rječnik, Mrežnik).
/// Recognize a governing locative preposition, allowing up to two
/// adjacent modifiers ("o svom novom radu", "na državnoj vlasti"). This
/// is a local cue, not a general case parser; other contexts keep the
/// exact entry.
/// N/V pl sȃti likewise differs from G pl sátī ("pet sati"). Croatian
/// omits the unstressed final length, as in the rest of its lexicon.
fn homographs(frontend: &Frontend, words: &mut [Word], spelling: &[Vec<char>], punct: Punctuation) {
    const LOCATIVE: &[&str] = &["u", "na", "o", "po", "pri"];
    let count = words.len();
    let user_verbs = frontend.user_verbs();
    let fixed = |word: &Word| word.explicit_stress || word.user_accent || word.letter_name;

    // ìspuni, ìspunē, the verb (ìspuniti), unless the clause shows the filling,
    // ȉspuna (HJP, Školski rječnik): u zubnoj ispuni, bez ispune, dvije ispune,
    // but da vlada ispuni uvjete, ako ne ispune obveze. All 27 tokens of a
    // Croatian and a Serbian news corpus are the verb. The u of EU is no
    // preposition (EU ispuni obećanje)
    let letters: Vec<bool> = words.iter().map(|word| word.letter_name).collect();
    for (i, word) in words.iter_mut().enumerate().skip(1) {
        if fixed(word) || !is_one_of(&word.w, &["ispuni", "ispune"]) {
            continue;
        }
        let previous = &spelling[i - 1];
        let filling = if word.w.last() == Some(&'i') {
            let cue = before_modifiers(spelling, i, |w: &[char]| ends_with(w, "oj"));
            cue < i
                || cue.checked_sub(1).is_some_and(|at| {
                    !letters[at] && is_one_of(&spelling[at], &["u", "na", "o", "po", "pri", "prema", "k", "ka"])
                })
        } else {
            is_one_of(
                previous,
                &[
                    "bez",
                    "iz",
                    "od",
                    "do",
                    "nakon",
                    "poslije",
                    "posle",
                    "zbog",
                    "oko",
                    "kod",
                    "umjesto",
                    "umesto",
                    "s",
                    "sa",
                    "nema",
                    "nemam",
                    "vrsta",
                    "vrste",
                    "dvije",
                    "dve",
                    "tri",
                    "četiri",
                    "obje",
                    "obe",
                    "ove",
                    "zubne",
                    "nove",
                    "stare",
                    "bijele",
                    "bele",
                    "plastične",
                    "kompozitne",
                    "amalgamske",
                    "privremene",
                    "trajne",
                    "silikonske",
                    "keramičke",
                    "zaštitne",
                ],
            ) || spelling.get(i + 1).is_some_and(|w| eq(w, "od"))
        };
        if !filling {
            word.shorten();
            word.stress = Some(0);
            word.accent = Accent::Rising;
        }
    }

    // réci, the dative and locative of réka (u reci, na velikoj reci, prema
    // reci), and rèci, the command (ISSUES.md I-89)
    for (i, word) in words.iter_mut().enumerate().skip(1) {
        if fixed(word) || !is_one_of(&word.w, &["reci"]) {
            continue;
        }
        let cue = before_modifiers(spelling, i, |w: &[char]| ends_with(w, "oj"));
        if cue < i
            || cue.checked_sub(1).is_some_and(|at| {
                !letters[at] && is_one_of(&spelling[at], &["u", "na", "o", "po", "pri", "prema", "k", "ka"])
            })
        {
            word.stress = Some(0);
            word.accent = Accent::Rising;
            word.set_long(0, true);
        }
    }

    // bȉće, bȉću, the future of bȉti in one word (Biće održano; Muzej biće
    // otvoren; all 49 tokens of a Serbian news corpus), unless the clause shows
    // the being, bíće: ljudsko biće, kao biće, biće koje, u svom biću. Not after
    // ovo, ono, to, neko: Ovo biće teško
    #[rustfmt::skip] // rows of words
    const BEINGS: &[&str] = &[
        "za", "kroz", "kao", "ljudsko", "živo", "svako", "jedno", "nijedno", "drugo", "razumno", "božansko", "duhovno",
        "moralno", "društveno", "čitavo", "cijelo", "celo", "njegovo", "njeno", "njezino", "njihovo", "moje", "tvoje",
        "svoje", "naše", "vaše", "misaono", "mitsko", "fantastično", "vanzemaljsko", "natprirodno", "nadnaravno",
        "inteligentno", "slobodno", "smrtno", "nevidljivo", "tajanstveno", "misteriozno", "čudno", "nježno", "nežno",
        "savršeno", "nepoznato", "nesvjesno", "nesvesno", "žensko", "muško", "racionalno", "političko", "vrhovno",
        "krhko", "osjećajno", "osećajno", "svjesno", "svesno",
    ];
    // Words in -o that go with the future, and neuter nouns
    #[rustfmt::skip]
    const NOT_OF_A_BEING: &[&str] = &[
        "kakvo", "takvo", "koliko", "toliko", "ukoliko", "nešto", "ništa", "zašto", "tamo", "ovamo", "ovako", "onako",
        "nikako", "nekako", "lako", "teško", "dobro", "tako", "možda", "mjesto", "mesto", "ljeto", "leto", "društvo",
        "ministarstvo", "zato", "stoga", "uskoro", "sigurno", "vjerojatno", "verovatno", "sutra", "ponovo", "samo",
        "nije", "prije", "kasnije", "ranije", "bolje", "više", "najbolje", "najviše", "uglavnom", "potrebno", "važno",
        "moguće", "dovoljno", "zanimljivo", "očito", "naravno", "obavezno",
    ];
    for (i, word) in words.iter_mut().enumerate() {
        if fixed(word) || !is_one_of(&word.w, &["biće", "biću"]) {
            continue;
        }
        let previous = i.checked_sub(1).map(|at| &spelling[at]);
        let next = spelling.get(i + 1);
        let being = if word.w.last() == Some(&'e') {
            // An adjective before the last word or before a preposition: To je
            // predrago biće, jedno slatko biće u svemiru (not Kako biće)
            let described = previous.is_some_and(|w| {
                w.len() > 4 && ends_with_any(w, &["o", "ije", "eće"]) && !is_one_of(w, NOT_OF_A_BEING)
            }) && next
                .is_none_or(|w| is_one_of(w, &["u", "na", "s", "sa", "iz", "od", "bez", "poput", "i"]));
            // No future stands next to these: Čovjek je biće, Biće je nestalo;
            // the word alone is the dictionary's
            described
                || spelling.len() == 1
                || previous.is_some_and(|w| is_one_of(w, BEINGS) || is_one_of(w, &["je", "nije"]))
                || next.is_some_and(|w| {
                    const AFTER: &[&str] = &[
                        "koje", "čije", "čiji", "čija", "čijeg", "je", "nije", "mora", "može", "ima", "nema", "želi",
                        "poput",
                    ];
                    is_one_of(w, AFTER)
                })
        } else {
            let cue = before_modifiers(spelling, i, |w: &[char]| ends_with_any(w, &["om", "ome", "omu", "em", "emu"]));
            cue < i
                || cue.checked_sub(1).is_some_and(|at| {
                    is_one_of(&spelling[at], LOCATIVE) || is_one_of(&spelling[at], &["prema", "k", "ka"])
                })
        };
        if !being {
            word.shorten();
            word.stress = Some(0);
            word.accent = Accent::Falling;
        }
    }

    // náda (hope) versus nȃda se (hopes). A nearby reflexive selects
    // the verb, unless it introduces another verb ("Nada se nadala",
    // "nada se pojavila"). Capitalized names within a clause stay names.
    for i in 0..count {
        let word = &words[i];
        if !eq(&word.w, "nada")
            || fixed(word)
            || word.nuclei.len() != 2
            || (i > 0 && word.capitalized && !word.all_caps)
        {
            continue;
        }
        let se = |at: Option<usize>| at.and_then(|at| spelling.get(at)).is_some_and(|w| eq(w, "se"));
        let another_verb = se(Some(i + 1))
            && words.get(i + 2).is_some_and(|next| StressRules::new(next, false, user_verbs).verb_form().nucleus >= 0);
        if se(i.checked_sub(1)) || (se(Some(i + 1)) && !another_verb) {
            words[i].accent = Accent::Falling;
        }
    }
    // bója, the noun (the lexicon; a Croatian tester, ISSUES.md I-58), versus
    // bòjī se, bòjē se of bojati se (HJP), and the noun pȍjava versus pòjavi
    // se, pòjavē se of pojaviti se (HJP; the maintainer, I-58): both verbs are reflexive, so the verb is
    // read where "se" follows (Boji se mraka, Pojave se greške) or stands up
    // to four words before (Čega se ljudi boje?, kad se na zaslonu pojavi).
    // Not after a preposition or an adjective (u boji, bijele boje, prirodne
    // pojave), nor where the "se" is another verb's (Boje se mogu mijenjati,
    // Što se tiče pojave virusa, Opisuju se pojave, Takve se pojave
    // događaju). Measured on hr500k (CLARIN.SI 11356/1792): the 97
    // nouns all stay the noun, and 28 of the 31 verbs are found.
    for (i, word) in words.iter_mut().enumerate() {
        let fear = is_one_of(&word.w, &["boji", "boje"]);
        if fixed(word) || !(fear || is_one_of(&word.w, &["pojavi", "pojave"])) {
            continue;
        }
        let at = |back: usize| i.checked_sub(back).map(|at| &spelling[at][..]);
        let se = |w: Option<&[char]>| w.is_some_and(|w| eq(w, "se"));
        let noun_before = at(1).is_some_and(|w| {
            is_one_of(
                w,
                &[
                    "u", "o", "po", "na", "za", "od", "do", "bez", "kod", "zbog", "te", "ove", "sve", "neke", "takve",
                    "ovakve", "iste", "druge", "razne", "nove", "mnoge", "prirodne", "česte", "slične", "dvije", "dve",
                    "tri", "četiri", "promjena", "promjene", "promena", "promene",
                ],
            ) || ends_with_any(
                w,
                &[
                    "oj", "ske", "čke", "ije", "lne", "tne", "dne", "rne", "vne", "čne", "mne", "žne", "zne", "sne",
                    "jele", "vene", "lene", "plave", "tople", "jetle", "arke",
                ],
            )
        });
        #[rustfmt::skip] // rows of words
        const OTHER_VERBS: &[&str] = &[
            "mogu", "može", "moraju", "mora", "trebaju", "treba", "smiju", "ne", "koriste", "koristi", "mijenjaju",
            "mijenja", "vide", "vidi", "biraju", "bira", "nalaze", "nalazi", "dobro", "slažu", "dijele", "dijeli",
            "temelje", "tiče", "tiču", "vrše", "prate", "prati", "bilježe", "bilježi", "opisuje", "prikazuje", "smeju",
            "menjaju", "menja", "dele", "deli", "beleže", "beleži",
        ];
        // Nouns in -aju, whose "se" is the verb's after all (Na kraju se
        // pojave titlovi, Na uređaju se pojave obavijesti)
        #[rustfmt::skip]
        const IN_AJU: &[&str] = &[
            "kraju", "slučaju", "položaju", "običaju", "događaju", "uređaju", "osjećaju", "izvještaju", "pokušaju",
            "sadržaju", "naraštaju", "razmještaju", "doživljaju", "zmaju", "raju", "osećaju", "saobraćaju",
        ];
        let plural_verb = |w: &[char]| w.len() > 4 && ends_with_any(w, &["aju", "uju", "iju"]);
        // The word before "se" or right after it is the verb it belongs to,
        // or the one before begins the noun's own phrase
        let of_another = |se_at: usize| {
            let next = &spelling[se_at + 1];
            (se_at + 1 < i && is_one_of(next, OTHER_VERBS) && !is_one_of(next, &["ne", "dobro"]))
                || se_at.checked_sub(1).is_some_and(|at| {
                    let w = &spelling[at];
                    is_one_of(w, OTHER_VERBS)
                        || is_one_of(
                            w,
                            &[
                                "bojim", "bojimo", "bojite", "plašim", "plaši", "sjećam", "sjeća", "sećam", "seća",
                                "radi",
                            ],
                        )
                        || (!fear && is_one_of(w, &["boji", "boje"]))
                        || (plural_verb(w) && !is_one_of(w, IN_AJU))
                        || (se_at + 1 == i
                            && is_one_of(w, &["te", "ove", "takve", "ovakve", "mnoge", "iste", "slične"]))
                })
        };
        // Boji se mraka, Boji li se mraka
        let follows = i + 1 + usize::from(spelling.get(i + 1).is_some_and(|w| eq(w, "li")));
        let after = se(spelling.get(follows).map(Vec::as_slice))
            && !spelling.get(follows + 1).is_some_and(|w| is_one_of(w, OTHER_VERBS) || plural_verb(w));
        let before = (1..=4).any(|back| se(at(back)) && !of_another(i - back));
        if noun_before || !(after || before) {
            continue;
        }
        // Alone at the head it is the command: Pojavi se!
        let command = eq(&word.w, "pojavi") && i == 0 && spelling.len() == 2;
        let nucleus = usize::from(command);
        word.set_long(0, false);
        word.set_long(1, command);
        word.stress = Some(nucleus);
        word.accent = Accent::Rising;
    }
    // nástupa, póziva, prístupa, prégleda, prékida, the genitives of the
    // Croatian tester's nástup, póziv ... (ISSUES.md I-58), are also the
    // third person, nàstūpā, pòzīvā, prìstūpā, prègledā, prèkīdā (HJP, Školski
    // rječnik). nastupa and poziva are more often the verb (On nastupa, Ivan
    // poziva), so they are the noun only alone or after a word that calls for
    // the genitive; the other three the verb only after its subject (tko
    // pristupa), "se", "da" or "ne". Measured on hr500k, see docs/formant.md.
    // "da" and "ne" have the verb after them (umesto da napada, mora da
    // pregleda, ne prekida), but not where the clause goes on to say that
    // there was none (da napada nije bilo)
    let after_da = |i: usize| {
        i.checked_sub(1).is_some_and(|at| is_one_of(&spelling[at], &["da", "ne"]))
            && !spelling
                .get(i + 1)
                .is_some_and(|w| is_one_of(w, &["nije", "nema", "neće", "nikad", "više", "bude", "ima", "je", "ne"]))
    };
    const THIRD_PERSONS: &[&str] = &["nastupa", "poziva", "pristupa", "pregleda", "prekida"];
    #[rustfmt::skip]
    const SUBJECTS: &[&str] = &[
        "se", "on", "ona", "tko", "netko", "nitko", "svatko", "ko", "neko", "niko", "svako", "koji", "koja",
    ];
    for (i, word) in words.iter_mut().enumerate() {
        if !is_one_of(&word.w, THIRD_PERSONS) {
            continue;
        }
        let before = i.checked_sub(1).map(|at| &spelling[at][..]);
        let verb = if is_one_of(&word.w, &["nastupa", "poziva"]) {
            count > 1 && !calls_for_genitive(&spelling[..i])
        } else {
            after_da(i) || before.is_some_and(|w| is_one_of(w, SUBJECTS))
        };
        if !verb || fixed(word) || word.nuclei.len() != 3 {
            continue;
        }
        word.shorten();
        word.stress = Some(0);
        word.accent = Accent::Rising;
    }
    // návodi, návode, the plural of návod, versus nàvodī, nàvodē of navòditi
    // (HJP; a Croatian tester, 2026-12-17, ISSUES.md I-76). The verb is the
    // commoner one, 97 of the 100 tokens of hr500k, and the default, at the
    // head of a clause too (Navodi se da, Navode kako; the maintainer's
    // decision). The noun is read where the clause shows it:
    // - after a word that agrees with it (ti navodi, medijski navodi, ruski
    //   navodi, njegove navode). The words are a list: the shape -ski is also
    //   a surname's and an adverb's (Zelenski navodi, automatski navodi).
    //   "ti" only where it can open the noun's phrase (On ti navodi primjer
    //   has the pronoun);
    // - navodi with the verb it is the subject of: su, nisu, će, bi after it,
    //   su, nisu, jesu, postoje before it (Ti su navodi netočni, Postoje
    //   navodi da, Pojavili su se navodi, Ovo su samo navodi);
    // - before "o" and what they are about (navodi o korupciji), and with no
    //   word before that could state, before whose they are, and navodi
    //   before "iz" (Navodi optužnice, Navodi iz članka; but Policija navodi
    //   prijave građana, Marulić navodi iz Petrarke, Kako navode iz
    //   policije). Not before a question word (Navodi o čemu se radi, Navodi
    //   iz kojeg je grada);
    // - navode after a preposition or beside a verb that has claims as its
    //   object, past its auxiliary and the words that agree (uz navode,
    //   negirao navode, odbacio je sve te navode, Te navode odbacio je
    //   ministar). The verbs are whole forms: the same stems begin nouns and
    //   adverbs (istraživači navode, nakon provjere navode, ponovno navode);
    // - navodi alone as a heading. With a period it follows a quotation
    //   (Sve je u redu, navodi.), and between commas it is an insertion.
    // Not cues: "te" alone, also "and" (te navode kako), "one", "prvi",
    // "drugi" and "isti", which are also who states, a country's name in
    // -ske (iz Hrvatske navode), "ranije" and "kasnije" before navode, and a
    // participle by its ending: it is as often who states (Okrivljeni navodi
    // da, Oštećeni navodi, Anketirani navode)
    for (i, word) in words.iter_mut().enumerate() {
        let plural_object = eq(&word.w, "navode");
        if fixed(word) || !(plural_object || eq(&word.w, "navodi")) || word.nuclei.len() != 3 {
            continue;
        }
        #[rustfmt::skip] // rows of words
        const AGREEING: &[&str] = &[
            "ov", "sv", "takv", "ovakv", "njegov", "njezin", "njen", "njihov", "moj", "tvoj", "svoj", "naš", "vaš",
            "nek", "mnog", "brojn", "razn", "ostal", "sličn", "nov", "star", "medijsk", "novinsk", "novinarsk",
            "služben", "neslužben", "točn", "netočn", "lažn", "istinit", "neistinit", "sporn", "naveden", "iznesen",
            "objavljen", "spomenut", "citiran", "pojedin", "određen", "ozbiljn", "tešk", "neutemeljen", "provjeren",
            "neprovjeren", "nepotvrđen", "anonimn", "takozvan", "gornj", "sljedeć", "navodn", "ključn", "glavn",
            "osnovn", "najnovij", "preliminarn", "neosnovan", "žalben", "zajedničk", "policijsk", "sudsk", "tužiteljsk",
            "optužničk", "političk", "stranačk", "oporben", "zvaničn", "nezvaničn", "tačn", "netačn", "proveren",
            "neproveren", "sledeć", "tužilačk", "opozicion",
        ];
        // Whose claims: with -i they agree (ruski navodi, raniji navodi);
        // with -e they are also a country or an adverb (iz Njemačke navode,
        // kasnije navode), so there they only stand between the claims and
        // the verb that governs them (odbacio je ruske navode)
        #[rustfmt::skip]
        const ORIGINS: &[&str] = &[
            "ranij", "kasnij", "rusk", "ukrajinsk", "američk", "britansk", "njemačk", "francusk", "talijansk", "grčk",
            "tursk", "srpsk", "hrvatsk", "bosansk", "slovensk", "mađarsk", "izraelsk", "palestinsk", "iransk",
            "kinesk", "europsk", "evropsk", "zapadn", "stran", "domać",
        ];
        #[rustfmt::skip]
        const WHOSE: &[&str] = &[
            "optužnice", "optužbe", "tužbe", "medija", "policije", "oporbe", "odvjetnika", "žalbe", "prijave", "obrane",
            "tužiteljstva", "tužitelja", "svjedoka", "svedoka", "opozicije", "advokata", "odbrane", "tužilaštva", "tužioca",
        ];
        // What is done with claims: odbaciti, demantirati, opovrgnuti,
        // potvrditi, negirati, komentirati, provjeriti, ispitati, iznijeti,
        // istražiti, osporiti, ponoviti, prenijeti, pobiti, poreći, sadržati
        const CLAIM_I: &[&str] =
            &["odbac", "potvrd", "provjer", "prover", "istraž", "ospor", "ponov", "objav", "prihvat"];
        const CLAIM_A: &[&str] = &[
            "demantir",
            "demantov",
            "negir",
            "komentir",
            "komentaris",
            "opovrgav",
            "osporav",
            "provjerav",
            "proverav",
            "ponavlj",
            "sadržav",
        ];
        #[rustfmt::skip]
        const CLAIM_FORMS: &[&str] = &[
            "odbacuje", "odbacuju", "odbacujem", "odbacujemo", "potvrđuje", "potvrđuju", "potvrđujem", "potvrđujemo",
            "istražuje", "istražuju", "ispituje", "ispituju", "ispitao", "ispitala", "ispitali", "ispitati", "iznio",
            "iznijela", "iznijeli", "iznosi", "iznose", "iznijeti", "prenio", "prenijela", "prenijeli", "prenosi",
            "prenose", "prenijeti", "pobio", "pobila", "pobili", "pobija", "pobijaju", "pobiti", "porekao", "porekla", "porijekla",
            "porekli", "poriče", "poriču", "poreći", "opovrgnuo", "opovrgnula", "opovrgnuli", "opovrgao", "opovrgla",
            "opovrgli", "opovrgnuti", "odbio", "odbila", "odbili", "odbija", "odbijaju", "odbiti", "sadrži", "sadrže", "izneo",
            "iznela", "izneli", "izneti", "preneo", "prenela", "preneli", "preneti", "demantuje", "demantuju",
            "komentariše", "komentarišu",
        ];
        // Before an infinitive; without one, Klijenti navode žalbe has who states
        #[rustfmt::skip]
        const MODALS: &[&str] = &[
            "će", "neće", "želi", "žele", "može", "mogu", "treba", "trebaju", "mora", "moraju", "hoće", "nije", "nisu",
        ];
        const AUXILIARIES: &[&str] = &["je", "su", "sam", "si", "smo", "ste", "će", "ću", "ćemo", "bi", "nije", "nisu"];
        // Words after which the noun's phrase may begin: nothing before the
        // word can then be who states
        const LINKS: &[&str] = &["da", "kako", "što", "i", "a", "ali", "jer", "ako", "te", "pa", "no", "dok", "iako"];
        let stem_of = |w: &[char], stems: &[&str], ending: char| {
            w.split_last().is_some_and(|(&last, stem)| last == ending && is_one_of(stem, stems))
        };
        let claim_verb = |w: &[char]| {
            let form = |stems: &[&str], endings: &[&str]| {
                stems.iter().any(|stem| starts_with(w, stem) && is_one_of(&w[stem.chars().count()..], endings))
            };
            is_one_of(w, CLAIM_FORMS)
                || form(CLAIM_I, &["io", "ila", "ilo", "ili", "ile", "iti", "it", "ivši", "im", "imo", "ite"])
                || form(CLAIM_A, &["ao", "ala", "alo", "ali", "ale", "ati", "at", "a", "aju", "ajući", "am", "amo"])
        };
        let question_word = |w: &[char]| {
            ["koj", "čij", "kakv", "kolik"].iter().any(|stem| starts_with(w, stem))
                || is_one_of(
                    w,
                    &[
                        "čemu", "čega", "čime", "čim", "kome", "komu", "kom", "koga", "tko", "ko", "što", "šta",
                        "gdje", "gde",
                    ],
                )
        };
        let ending = if plural_object { 'e' } else { 'i' };
        let before = |back: usize| i.checked_sub(back).map(|at| &spelling[at][..]);
        let after = |ahead: usize| spelling.get(i + ahead).map(Vec::as_slice);
        let opens_phrase = before(1).is_none_or(|w| is_one_of(w, LINKS));
        let about = |preposition: &str| {
            after(1).is_some_and(|w| eq(w, preposition)) && after(2).is_some_and(|w| !question_word(w))
        };
        let whose = after(1).is_some_and(|w| is_one_of(w, WHOSE));
        // Navodi koji su se pojavili, Navode koje je iznio
        // ... with a participle or "se" (Navodi koji su razlozi asks which)
        let which = after(1).is_some_and(|w| eq(w, if plural_object { "koje" } else { "koji" }))
            && (after(2).is_some_and(|w| eq(w, "se"))
                || (after(2)
                    .is_some_and(|w| is_one_of(w, &["su", "nisu", "će", "bi"]) || (plural_object && eq(w, "je")))
                    && (3..5).any(|ahead| {
                        after(ahead).is_some_and(|w| {
                            eq(w, "se") || ends_with_any(w, &["ao", "io", "eo", "uo", "la", "lo", "li", "le"])
                        })
                    })));
        // "Kako navode iz policije" has the verb: who states is named after it
        let from = !plural_object && about("iz");
        // Evo što mediji navode o tome, Izvješće ne navodi o uzroku, Što se
        // navodi o njemu: what is stated, or that nothing is
        let stated = before(1).is_some_and(|w| is_one_of(w, &["ne", "se"]))
            || spelling[..i].iter().any(|w| is_one_of(w, &["što", "šta", "ništa", "nešto"]));
        // Kako navode tužbe: the claimants, not their claims
        let states = plural_object && before(1).is_some_and(|w| eq(w, "kako"));
        let mut noun = (about("o") && !stated) || (opens_phrase && (from || (whose && !states) || which));
        if plural_object {
            // Past the words that agree, and "te", to what governs them
            let mut at = i;
            while at > 0 && i - at < 2 {
                let w = &spelling[at - 1];
                let agrees = stem_of(w, AGREEING, ending);
                if !(agrees || eq(w, "te") || stem_of(w, ORIGINS, ending)) {
                    break;
                }
                noun |= agrees;
                at -= 1;
            }
            fn past_auxiliary<'a>(first: Option<&'a [char]>, second: Option<&'a [char]>) -> Option<&'a [char]> {
                match first {
                    Some(w) if is_one_of(w, AUXILIARIES) => second,
                    other => other,
                }
            }
            let governor = past_auxiliary(at.checked_sub(1).map(|at| &spelling[at][..]), before(i - at + 2));
            // A verb in the plural cannot follow an auxiliary (Ministar je
            // navode nazvao lažima, Čuo sam navode da), and whose they are
            // follows a participle or an infinitive as their object (Sud je
            // razmotrio navode žalbe; but Tužitelji navode optužnice)
            let object = before(1).is_some_and(|w| {
                is_one_of(w, AUXILIARIES)
                    || (whose
                        && w.len() > 4
                        && (ends_with_any(w, &["ao", "io", "eo", "uo", "la", "li", "le"])
                            || (ends_with_any(w, &["ti"]) && spelling[..i].iter().any(|w| is_one_of(w, MODALS)))))
            });
            noun |= at.checked_sub(1).is_some_and(|at| is_one_of(&spelling[at], &["na", "za", "uz", "kroz", "u"]))
                || object
                || governor.is_some_and(claim_verb)
                || past_auxiliary(after(1), after(2)).is_some_and(|w| claim_verb(w) && !eq(w, "iznose"));
        } else {
            let agrees = |w: &[char]| stem_of(w, AGREEING, ending) || stem_of(w, ORIGINS, ending);
            // Ti navodi, Svi ti navodi; after "da" it is as often the
            // pronoun (Da ti navodi primjer), and the noun then has its verb
            // after it (da ti navodi nisu točni)
            let these = before(1).is_some_and(|w| eq(w, "ti"))
                && before(2).is_none_or(|w| agrees(w) || is_one_of(w, &["su", "nisu", "i", "a", "ali"]));
            // Pojavili su se navodi, Ovo su samo navodi, Jesu li navodi točni
            let mut back = 1;
            while back <= 2 && before(back).is_some_and(|w| is_one_of(w, &["se", "samo", "li", "još", "već", "i"])) {
                back += 1;
            }
            #[rustfmt::skip]
            const THERE_ARE: &[&str] = &[
                "su", "nisu", "jesu", "postoje", "kruže", "stižu", "slijede", "pojavljuju", "ispituju", "provjeravaju",
                "proveravaju",
            ];
            let exist = before(back).is_some_and(|w| is_one_of(w, THERE_ARE));
            noun |= before(1).is_some_and(agrees)
                || these
                || exist
                || after(1).is_some_and(|w| is_one_of(w, &["su", "nisu", "će", "neće", "bi"]))
                || (count == 1 && matches!(punct, Punctuation::None | Punctuation::Colon | Punctuation::Newline));
        }
        word.shorten();
        word.set_long(0, noun);
        word.stress = Some(0);
        word.accent = Accent::Rising;
    }
    // Bog te blagoslovi, Neka vas blagoslovi: blagòslovi of blagoslòviti,
    // where the lexicon's rule for a command past the head of its clause
    // would have the plural of blȁgoslov
    for (i, word) in words.iter_mut().enumerate() {
        #[rustfmt::skip]
        const BLESSES: &[&str] = &[
            "bog", "gospod", "gospodin", "papa", "neka", "me", "te", "ga", "je", "ju", "nas", "vas", "ih",
        ];
        if eq(&word.w, "blagoslovi")
            && !fixed(word)
            && word.nuclei.len() == 4
            && i > 0
            && !(i == 1 && is_one_of(&spelling[0], &["je", "te"]))
            && is_one_of(&spelling[i - 1], BLESSES)
        {
            word.stress = Some(1);
            word.accent = Accent::Rising;
        }
    }
    // pita: the pie pȉta where the clause shows it, else the verb's pȋta
    for (i, word) in words.iter_mut().enumerate() {
        if eq(&word.w, "pita") && !fixed(word) && word.nuclei.len() == 2 && pita_is_a_pie(spelling, i, punct) {
            word.shorten();
            word.stress = Some(0);
            word.accent = Accent::Falling;
        }
    }
    // The review of the round of 2026-12-17 (ISSUES.md I-76):
    // - Cȓnā Gòra, Rȃvnā Gòra (HJP): the definite adjective of the name,
    //   beside cŕna, rávna of the tester's list;
    // - Otvòrimo prozore, Zatvòrimo vrata: "let us" at the head of a clause,
    //   beside the present òtvorimo (kad òtvorimo);
    // - Rádi!, Ne rádi to!, Sádi drveće!, Ne kvári mi dan!: the command of
    //   raditi, saditi and kvariti in an exclamation (Školski rječnik: imp.
    //   rádi), beside the present rȃdī, which a period leaves (Radi u banci.)
    for (i, word) in words.iter_mut().enumerate() {
        if fixed(word) {
            continue;
        }
        let next = spelling.get(i + 1).map(Vec::as_slice);
        let heads = i == 0
            || (i == 1
                && is_one_of(&spelling[0], &["ne", "samo", "i", "pa", "a", "hajde", "ajde", "daj", "sad", "sada"]));
        if is_one_of(&word.w, &["crna", "ravna"]) && next.is_some_and(|w| eq(w, "gora")) {
            word.accent = Accent::Falling;
        } else if heads && count > 1 && is_one_of(&word.w, &["otvorimo", "zatvorimo"]) && word.nuclei.len() == 4 {
            word.stress = Some(1);
            word.accent = Accent::Rising;
        } else if heads
            && punct == Punctuation::Exclamation
            && is_one_of(&word.w, &["radi", "radimo", "sadi", "sadimo", "kvari", "kvarimo"])
        {
            word.accent = Accent::Rising;
        }
    }
    // porádi, the command and the third person of poráditi (the tester's, I-58;
    // Poradi na tome, da poradi na sebi), versus the preposition pȍradi (HJP),
    // which has its genitive after it: poradi toga, poradi još jednoga polja.
    // u provjeri, the noun prȍvjera in the locative, versus pròvjeri
    for (i, word) in words.iter_mut().enumerate() {
        if fixed(word) || word.nuclei.len() != 3 {
            continue;
        }
        let before = i.checked_sub(1).map(|at| &spelling[at][..]);
        let preposition = eq(&word.w, "poradi")
            && spelling.get(i + 1).is_some_and(|w| !is_one_of(w, &["na", "malo", "više", "i", "u", "samo", "o"]))
            && !before.is_some_and(|w| is_one_of(w, &["da", "ne", "kad", "ako", "neka"]));
        let noun = is_one_of(&word.w, &["provjeri", "proveri"]) && before.is_some_and(|w| is_one_of(w, LOCATIVE));
        if preposition || noun {
            word.set_long(0, false);
            word.set_long(1, false);
            word.stress = Some(0);
            word.accent = Accent::Falling;
        }
    }
    // vȅseli/vȅsele/vȅselim can also be forms of vesèliti. Keep the
    // adjective default, but recognize an adjacent reflexive/object
    // clitic ("veseli ljudi", "to me veseli", "veselim se").
    for i in 0..count {
        let word = &mut words[i];
        if fixed(word) || !is_one_of(&word.w, &["veseli", "vesele", "veselim"]) {
            continue;
        }
        let verbal_clitic = |w: &[char]| is_one_of(w, &["se", "me", "te", "ga", "nas", "vas", "ih"]);
        // "te vesele žene" has demonstrative te, not an object clitic.
        if (i > 0 && verbal_clitic(&spelling[i - 1]) && !(eq(&spelling[i - 1], "te") && eq(&word.w, "vesele")))
            || spelling.get(i + 1).is_some_and(|next| verbal_clitic(next))
        {
            word.stress = Some(1);
            word.accent = Accent::Rising;
        }
    }
    // nápada, the noun's genitive (the lexicon), versus nàpadā, the present
    // of napádati (HJP nàpadām), after an object clitic, right before it or
    // before an adverb: On me napada, On me stalno napada, Stalno ih napada.
    // Not after se: Bojim se napada is the noun
    const OBJECT_CLITICS: &[&str] = &["me", "te", "ga", "ju", "nas", "vas", "ih"];
    for i in 1..count {
        let word = &mut words[i];
        if fixed(word) || !eq(&word.w, "napada") || word.nuclei.len() != 3 {
            continue;
        }
        let adverb = |w: &[char]| {
            is_one_of(w, &["uvijek", "uvek", "opet", "još", "već", "sad", "sada", "i"])
                || (w.len() > 3 && ends_with(w, "no"))
        };
        if after_da(i)
            || is_one_of(&spelling[i - 1], OBJECT_CLITICS)
            || (i > 1 && adverb(&spelling[i - 1]) && is_one_of(&spelling[i - 2], OBJECT_CLITICS))
        {
            word.stress = Some(0);
            word.accent = Accent::Rising;
            word.set_long(0, false);
        }
    }

    // vrȅmena, ȉmena, the genitive singular (the lexicon), versus the
    // plural vremèna, imèna, G pl vreména, iména (HJP; a Croatian tester,
    // 2026-12-10, ISSUES.md I-52: "kakva su vremena" against "imam li
    // vremena", "nečijeg imena"). Measured on hr500k (CLARIN.SI 11356/1183):
    // vremena is the genitive singular in 168 of 182 tokens, imena in 25 of
    // 47. The plural is read where the clause shows it: a neuter plural
    // modifier before the word, past su (ova, stara, kakva su, recesijska),
    // a preposition that takes the accusative (na vremena, u vremena, uz
    // imena), su after it (Vremena su teška); the genitive plural after a
    // modifier in -ih (svih vremena, poznatih imena), and for imena after
    // a word of quantity (pet imena, nekoliko imena), which leaves the
    // countless vremena alone (malo vremena). A bare su before it is not a
    // cue: Imali su vremena is the genitive singular, and su after it is none
    // after a word of quantity (Puno vremena su proveli). ona is "she" as
    // often as "those": a modifier only after a preposition (u ona vremena;
    // Ona vremena nema).
    const QUANTITY: &[&str] = &[
        "koliko", "nekoliko", "toliko", "puno", "mnogo", "više", "manje", "dosta", "malo", "previše", "premalo",
        "nimalo", "imalo", "nešto",
    ];
    const NEUTER_PLURAL: &[&str] = &[
        "ta",
        "ova",
        "sva",
        "neka",
        "mnoga",
        "kakva",
        "takva",
        "ovakva",
        "onakva",
        "nekakva",
        "razna",
        "druga",
        "ista",
        "stara",
        "nova",
        "bolja",
        "gora",
        "teška",
        "teža",
        "laka",
        "lakša",
        "dobra",
        "loša",
        "lijepa",
        "lepa",
        "ljepša",
        "lepša",
        "davna",
        "prošla",
        "bivša",
        "buduća",
        "sadašnja",
        "današnja",
        "nekadašnja",
        "ranija",
        "kasnija",
        "starija",
        "novija",
        "ratna",
        "mirna",
        "krizna",
        "zlatna",
        "burna",
        "mračna",
        "ružna",
        "moderna",
        "poznata",
        "nepoznata",
        "velika",
        "slavna",
        "čudna",
        "opasna",
        "vlastita",
        "sljedeća",
        "sledeća",
        "prva",
        "posljednja",
        "poslednja",
        "zadnja",
        "moja",
        "tvoja",
        "naša",
        "vaša",
        "njihova",
        "njegova",
        "njezina",
        "njena",
        "svoja",
        "čija",
        "koja",
        "neobična",
        "različita",
        "strana",
        "domaća",
        "ženska",
        "muška",
        "osobna",
        "lažna",
        "prava",
        "pogrešna",
        "tuđa",
        "slična",
        "zanimljiva",
    ];
    const NOT_ADJECTIVES: &[&str] =
        &["maska", "daska", "točka", "tačka", "greška", "mačka", "kruška", "ljuska", "freska"];
    let neuter_plural = |w: &[char]| {
        is_one_of(w, NEUTER_PLURAL)
            || (w.len() >= 6 && starts_with(w, "naj") && ends_with(w, "a"))
            || (w.len() >= 6 && ends_with_any(w, &["ska", "čka", "ška", "ćka"]) && !is_one_of(w, NOT_ADJECTIVES))
    };
    let genitive_plural = |w: &[char]| w.len() >= 3 && ends_with(w, "ih") && !eq(w, "njih");
    #[allow(clippy::needless_range_loop)] // the words around it are read too
    for i in 0..count {
        let word = &words[i];
        let imena = eq(&word.w, "imena");
        if fixed(word) || !(imena || eq(&word.w, "vremena")) || word.nuclei.len() != 3 {
            continue;
        }
        let previous = i.checked_sub(1).map(|at| &spelling[at][..]);
        // A modifier before su: kakva su vremena
        let modifier_at = match previous {
            Some(su) if eq(su, "su") => i.checked_sub(2),
            _ => i.checked_sub(1),
        };
        let modifier = modifier_at.map(|at| &spelling[at][..]);
        let after_preposition = |at: usize| {
            at.checked_sub(1).is_some_and(|before| is_one_of(&spelling[before], &["u", "na", "za", "kroz", "uz", "po"]))
        };
        let those = modifier.is_some_and(|w| eq(w, "ona")) && modifier_at.is_some_and(after_preposition);
        let quantity = previous.is_some_and(|w| is_one_of(w, QUANTITY));
        let long_plural = modifier.is_some_and(genitive_plural)
            || (imena && previous.is_some_and(|w| is_one_of(w, COUNTING_NUMBERS) || is_one_of(w, QUANTITY)));
        let plural = long_plural
            || modifier.is_some_and(neuter_plural)
            || those
            || previous.is_some_and(|w| is_one_of(w, &["na", "u", "uz", "kroz"]))
            || (!quantity && spelling.get(i + 1).is_some_and(|next| eq(next, "su")));
        if plural {
            let word = &mut words[i];
            word.stress = Some(1);
            word.accent = Accent::Rising;
            word.shorten();
            word.set_long(1, long_plural);
        }
    }

    // prȃva, prȃvo, prȃvu, prȃvom, the adjective prȃvī (HJP: istinski,
    // izvoran; "prava stvar"), versus the noun právo, prava, pravu, pravom
    // (the lexicon), which they are spelled like. A Croatian tester's answer
    // of 2026-12-10 (question 13, ISSUES.md I-53): the adjective before a
    // noun, "To je prava stvar", "u pravom trenutku". Read where the next
    // word agrees: pravom before -u, -om, -em, -im, -oj (not s pravom);
    // pravu before -u or a feminine i-stem (pravu ljubav); pravo before a
    // neuter noun in -o or -e (pravo mjesto, u pravo vrijeme), not after an
    // adjective of law (međunarodno pravo); prava before a feminine noun
    // that its ending or a list shows (prava istina, prava stvar), never
    // before the noun's genitive complements (prava radnika, prava glasa);
    // the noun may follow je (Prava je šteta, Pravo je čudo).
    // Measured on hr500k (CLARIN.SI 11356/1183); see docs/formant.md.
    const I_STEMS: &[&str] = &[
        "stvar",
        "ljubav",
        "riječ",
        "reč",
        "savjest",
        "savest",
        "ćud",
        "čast",
        "noć",
        "smrt",
        "bol",
        "krv",
        "moć",
        "pamet",
        "vlast",
        "narav",
        "misao",
        "glad",
        "laž",
        "sol",
        "kost",
        "obitelj",
        "zvijer",
        "zver",
        "radost",
        "mladost",
        "slast",
        "strast",
        "zapovijed",
        "zapovest",
        "zapovijest",
        "srž",
    ];
    const FEMININE: &[&str] = &[
        "istina",
        "sreća",
        "prilika",
        "osoba",
        "igra",
        "borba",
        "zvijezda",
        "mjera",
        "bitka",
        "šteta",
        "katastrofa",
        "muka",
        "drama",
        "zabava",
        "priča",
        "ideja",
        "odluka",
        "pjesma",
        "glazba",
        "hrana",
        "kuća",
        "slika",
        "tema",
        "legenda",
        "ljepotica",
        "kriza",
        "vila",
        "parada",
        "dijeta",
        "muzika",
        "riba",
        "kava",
        "zima",
        "sila",
        "snaga",
        "prijateljica",
        "ljepota",
        "veza",
        "poruka",
        "namjera",
        "fora",
        "stvarnost",
        "šansa",
        "cijena",
        "cena",
        "mera",
        "rijeka",
        "reka",
        "vjera",
        "vera",
        "zvezda",
        "pesma",
        "lepota",
        "lepotica",
        "namera",
    ];
    const NOT_FEMININE: &[&str] = &["manjina", "žena", "djeteta", "građana", "glasa", "naroda"];
    let content = |w: &[char]| {
        !(is_one_of(w, FUNCTION_WORDS) || is_one_of(w, PROCLITICS) || is_one_of(w, ENCLITICS))
            && w.iter().all(|c| c.is_alphabetic())
    };
    let feminine_i = |w: &[char]| is_one_of(w, I_STEMS) || (w.len() >= 5 && ends_with_any(w, &["ost", "est"]));
    let feminine_a = |w: &[char]| {
        !is_one_of(w, NOT_FEMININE)
            && (is_one_of(w, FEMININE)
                || feminine_i(w)
                || (w.len() >= 5
                    && ends_with_any(w, &["ija", "ica", "ina", "oba", "ota", "ća", "ada", "ava", "iza"])
                    && !ends_with_any(w, &["nja", "tva"]))
                || (w.len() >= 5 && ends_with(w, "ika") && !ends_with(w, "nika")))
    };
    let neuter = |w: &[char]| {
        (ends_with(w, "o") && !(w.len() >= 5 && ends_with_any(w, &["no", "ko", "vo"])))
            || ends_with_any(w, &["nje", "će", "šće", "lje", "đe"])
            || (ends_with(w, "je") && !ends_with(w, "ije"))
            || is_one_of(
                w,
                &[
                    "vrijeme", "vreme", "ime", "srce", "lice", "more", "sunce", "dijete", "dete", "rame", "sjeme",
                    "seme", "pleme",
                ],
            )
    };
    // Past je only the nouns of the set phrases (Prava je istina, šteta,
    // sramota; Pravo je čudo, pitanje): a predicate there agrees with the
    // noun právo (Pravo je ukinuto, Pravo je sveto)
    const AFTER_JE_NEUTER: &[&str] = &[
        "čudo",
        "vrijeme",
        "vreme",
        "pitanje",
        "mjesto",
        "mesto",
        "zadovoljstvo",
        "umijeće",
        "umeće",
        "olakšanje",
        "osvježenje",
        "osveženje",
        "iznenađenje",
        "uživanje",
        "blago",
        "bogatstvo",
        "otkriće",
        "carstvo",
        "ludilo",
        "prokletstvo",
        "remek-djelo",
    ];
    // The noun's genitive after a noun that governs it (zaštita prava,
    // ostvarivanje prava; a verbal noun in -anje, -enje, not a present such
    // as počinje), and its object after imati (Imaš pravo ovdje biti:
    // every token of hr500k after a form of imati or nemati is the noun)
    const GOVERNING: &[&str] = &[
        "zaštita",
        "zaštite",
        "zaštitu",
        "zaštiti",
        "zaštitom",
        "povreda",
        "povrede",
        "povredu",
        "povredi",
        "povrijedi",
        "povredom",
        "nositelj",
        "nositelja",
        "nositelji",
        "prijenos",
        "prijenosa",
        "gubitak",
        "gubitka",
        "stjecanje",
        "sticanje",
        "kršenje",
        "kršenja",
    ];
    const HAVE: &[&str] = &[
        "imam", "imaš", "ima", "imamo", "imate", "imaju", "imao", "imala", "imalo", "imali", "imale", "imati",
        "imajući", "nemam", "nemaš", "nema", "nemamo", "nemate", "nemaju", "nemao", "nemala", "nemalo", "nemali",
        "nemale", "nemati",
    ];
    let law = |w: &[char]| {
        ends_with_any(w, &["sko", "čko", "ško", "ćko"])
            || (w.len() >= 5 && ends_with(w, "no") && !is_one_of(w, &["jedno", "njeno", "svakodnevno"]))
    };
    for i in 0..count {
        let word = &words[i];
        if fixed(word) || word.nuclei.len() != 2 || !is_one_of(&word.w, &["prava", "pravo", "pravu", "pravom"]) {
            continue;
        }
        // "Prava je šteta", "Pravo je čudo": the noun past je
        let past_je = spelling.get(i + 1).is_some_and(|w| eq(w, "je"));
        let at = i + 1 + usize::from(past_je);
        let Some(next) = spelling.get(at).map(|w| &w[..]).filter(|w| content(w)) else {
            continue;
        };
        if StressRules::new(&words[at], false, user_verbs).verb_form().nucleus >= 0 {
            continue;
        }
        let previous = i.checked_sub(1).map(|at| &spelling[at][..]);
        let governed = previous.is_some_and(|w| {
            is_one_of(w, GOVERNING)
                || is_one_of(w, HAVE)
                || (w.len() >= 6
                    && ends_with_any(w, &["anje", "enje", "anja", "enja", "anju", "enju", "anjem", "enjem"]))
        });
        let adjective = if governed {
            false
        } else if past_je {
            if eq(&words[i].w, "pravo") {
                is_one_of(next, AFTER_JE_NEUTER)
            } else {
                eq(&words[i].w, "prava") && (is_one_of(next, FEMININE) || feminine_i(next) || eq(next, "sramota"))
            }
        } else if eq(&words[i].w, "pravom") {
            ends_with_any(next, &["u", "om", "em", "im", "oj", "ome", "omu"])
                && !previous.is_some_and(|w| is_one_of(w, &["s", "sa"]))
        } else if eq(&words[i].w, "pravu") {
            (ends_with(next, "u") && next.len() > 2) || feminine_i(next)
        } else if eq(&words[i].w, "pravo") {
            neuter(next) && !previous.is_some_and(law)
        } else {
            feminine_a(next)
        };
        if adjective {
            words[i].accent = Accent::Falling;
        }
    }

    const GENITIVE_HOURS: &[&str] = &[
        "nula", "koliko", "nekoliko", "toliko", "puno", "mnogo", "malo", "više", "manje", "dosta", "par", "bez", "do",
        "od", "između", "poslije", "posle", "prije", "pre", "nakon", "oko", "usred", "tijekom", "tokom", "broj",
        "raspored",
    ];
    let plural_genitive_cue = |previous: &[char]| {
        is_one_of(previous, COUNTING_NUMBERS)
            || is_one_of(previous, &["koliko", "nekoliko", "toliko", "puno", "mnogo", "malo", "više", "manje", "dosta"])
            || (previous.len() > 2 && ends_with(previous, "ih"))
    };
    for i in 1..count {
        let word = &mut words[i];
        if fixed(word) || word.nuclei.is_empty() {
            continue;
        }
        let previous = &spelling[i - 1][..];
        let is = |list: &[&str]| is_one_of(&spelling[i], list);
        // The word that governs this one, past up to two modifiers
        let governed = |modifier: &dyn Fn(&[char]) -> bool| {
            let cue = before_modifiers(spelling, i, modifier);
            cue.checked_sub(1).map(|at| &spelling[at][..])
        };
        let shorten_first = |word: &mut Word| word.set_long(0, false);
        // zrȃka (air, G) / zrȁka (ray, N), and their homographic
        // -u/-om forms. Only clear feminine modifiers select ray;
        // arbitrary -a endings would also catch verbs such as nema.
        if is(&["zraka", "zraku", "zrakom"]) {
            const STEMS: [&str; 20] = [
                "jedn",
                "jedin",
                "ov",
                "t",
                "on",
                "nek",
                "svak",
                "nijedn",
                "moj",
                "tvoj",
                "svoj",
                "naš",
                "vaš",
                "sunčev",
                "svjetlosn",
                "svetlosn",
                "lasersk",
                "rendgensk",
                "infracrven",
                "ultraljubičast",
            ];
            let ending = &spelling[i][4..];
            let ray = STEMS.iter().any(|stem| {
                previous.len() == stem.chars().count() + ending.len()
                    && starts_with(previous, stem)
                    && previous.ends_with(ending)
            });
            if ray {
                word.stress = Some(0);
                word.accent = Accent::Falling;
                shorten_first(word);
                continue;
            }
        }
        let mut rising = false;
        if is(&[
            "satu", "radu", "daru", "vlasti", "časti", "strasti", "bolu", "boli", "strani", "vijesti", "vesti", "čari",
            "glasu", "repu", "zvuku", "stanu", "stvari", "padu", "danu", "viru", "vragu", "mraku", "zraku", "gradu",
            "miru", "planu", "nizu", "kvaru", "zidu",
        ]) {
            // "na boli", "na vijesti", "u vijesti" are the accusative
            // (žaliti se na bȏli, reagirati na vijȇsti, ući u vijȇsti)
            rising =
                governed(&|w| ends_with_any(w, &["om", "ome", "omu", "em", "emu", "oj"])).is_some_and(|preposition| {
                    is_one_of(preposition, LOCATIVE)
                        && !(is(&["boli"]) && eq(preposition, "na"))
                        && !(is(&["vijesti", "vesti", "stvari"]) && is_one_of(preposition, &["na", "u"]))
                });
            // pet/mnogo stvari is G plural stvárī; bez stvari alone
            // is ambiguous with G singular, so do not infer from it.
            if is(&["stvari"]) {
                rising = rising || plural_genitive_cue(previous);
            }
        } else if is(&["noći"]) {
            // ŠR: G sg / N/A pl nȍći, L sg and G pl nòći. Unlike
            // sátu and víru, the rising vowel remains SHORT.
            if governed(&|w| ends_with(w, "oj")).is_some_and(|w| is_one_of(w, LOCATIVE))
                || plural_genitive_cue(previous)
            {
                word.stress = Some(0);
                word.accent = Accent::Rising;
                shorten_first(word);
            }
        } else if is(&["dana"]) {
            // dȃna (one day) versus dánā (several days). Prepositions
            // alone do not disambiguate: "od dana" stays singular.
            rising = plural_genitive_cue(previous)
                || is_one_of(
                    previous,
                    &["nula", "tjedan", "nedjelju", "nedelju", "sedmicu", "mjesec", "mesec", "godinu"],
                );
        } else if is(&["duše"]) {
            // G singular dúšē versus N/A/V plural dȗše (Mrežnik).
            // Only use a governing genitive preposition, optionally
            // across two modifiers, or the fixed phrase mirne duše.
            const GENITIVE_SOUL: &[&str] =
                &["bez", "do", "od", "iz", "s", "sa", "zbog", "radi", "poput", "unutar", "izvan"];
            rising = governed(&|w| !is_one_of(w, GENITIVE_SOUL) && ends_with(w, "e"))
                .is_some_and(|w| is_one_of(w, GENITIVE_SOUL))
                || eq(previous, "mirne");
        } else if is(&["događaju", "osjećaju", "osećaju"]) {
            // Present dogáđajū / òsjećajū versus D/L of the nouns
            // dȍgađāj / ȍsjećāj. A governing preposition, optionally
            // separated by two agreeing modifiers, selects the noun:
            // "o novom događaju se govori", but "događaju se stvari".
            // An -om ending alone is not enough: adverbs such as
            // "potom" and "uglavnom" also occur before these verbs.
            let noun = is_one_of(
                previous,
                &["tom", "tome", "tomu", "ovom", "ovome", "onom", "onome", "nekom", "svakom", "takvom"],
            ) || governed(&|w| ends_with_any(w, &["om", "ome", "omu", "em", "emu"]))
                .is_some_and(|w| is_one_of(w, LOCATIVE) || is_one_of(w, &["k", "ka", "prema", "unatoč", "usprkos"]));
            if noun {
                word.shorten();
                word.stress = Some(0);
                word.accent = Accent::Falling;
            }
        } else if is(&["pada", "nebesa"]) {
            // G pȃda / nebésā after a genitive preposition, versus
            // the verb pȁdā and N/A nebèsa. Skip agreeing modifiers.
            const GENITIVE: &[&str] = &[
                "bez", "do", "od", "iz", "s", "sa", "zbog", "nakon", "prije", "pre", "poslije", "posle", "uslijed",
                "usled", "protiv", "tijekom", "tokom",
            ];
            if governed(&|w| !is_one_of(w, GENITIVE) && ends_with_any(w, &["og", "oga", "eg", "ega", "ih"]))
                .is_some_and(|w| is_one_of(w, GENITIVE))
                && let Some(stress) = word.stress
            {
                word.set_long(stress, true);
            }
        } else if is(&["ministarstva"]) && plural_genitive_cue(previous) {
            // ŠR G pl minìstārstvā, versus G sg / N/A pl ministárstva.
            word.shorten();
            word.stress = Some(1);
            word.accent = Accent::Rising;
        } else if is(&[
            "žirafa",
            "pažnja",
            "nabava",
            "društva",
            "vuka",
            "vraga",
            "komponenta",
            "zvuka",
            "snimka",
            "komoda",
            "rastava",
            "stabla",
            "anketa",
            "vještina",
            "veština",
            "tableta",
            "cigareta",
            "košara",
        ]) && plural_genitive_cue(previous)
        {
            // Homographic G plurals: žiráfā, pážnjā, nȁbāvā,
            // drúštvā, vúkā, vrágā, kompònēntā, zvúkā, snȋmkā, komódā and
            // rȁstāvā, stáblā, ankétā, vještínā, tablétā, cigarétā, kȍšārā
            // (Školski rječnik).
            let stress = if is(&["cigareta"]) {
                2
            } else {
                usize::from(is(&["žirafa", "komponenta", "komoda", "anketa", "vještina", "veština", "tableta"]))
            };
            word.stress = Some(stress);
            word.accent =
                if is(&["nabava", "snimka", "rastava", "košara"]) { Accent::Falling } else { Accent::Rising };
            word.set_long(stress, !is(&["nabava", "komponenta", "rastava", "košara"]));
        } else if is(&["komponenti"]) {
            // The isolated/G plural kompònentī contrasts with singular
            // DL komponènti. A singular modifier or a nearby governing
            // preposition identifies the latter without a global parser.
            if governed(&|w| ends_with(w, "oj"))
                .is_some_and(|w| is_one_of(w, LOCATIVE) || is_one_of(w, &["k", "ka", "prema"]))
                || ends_with(previous, "oj")
            {
                word.stress = Some(2);
                word.accent = Accent::Rising;
            }
        } else if is(&["sati"]) {
            rising = is_one_of(previous, COUNTING_NUMBERS)
                || is_one_of(previous, GENITIVE_HOURS)
                || (previous.len() > 2 && ends_with(previous, "ih"))
                // The frequent question "koliko je sati" has the same G.
                || (i >= 2 && eq(previous, "je") && eq(&spelling[i - 2], "koliko"));
        }
        if rising {
            word.stress = Some(0);
            word.accent = Accent::Rising;
            word.set_long(0, true);
        }
    }
}

/// The readings the accent queue of 22 December 2026 tells apart by the
/// clause (ISSUES.md I-79; docs/formant.md, "The accent queue, 22 December
/// 2026"); `process()` calls them after `homographs()`.
fn readings_of_the_queue_of_2026_12_22(frontend: &Frontend, words: &mut [Word], spelling: &[Vec<char>]) {
    kraj_and_nas(frontend, words, spelling);
    nama_the_store(words, spelling);
    macku_of_macak(words, spelling);
    provodi_by_its_sense(frontend, words, spelling);
}

/// Whether the reading of a word is the writer's or the user's to give.
fn given(word: &Word) -> bool {
    word.explicit_stress || word.user_accent || word.letter_name
}

/// A word written with a capital inside a text that is not all in capitals,
/// and known as a name (`tables/places.txt`, `persons.txt`).
fn known_name(frontend: &Frontend, word: &Word) -> bool {
    word.capitalized && !word.all_caps && frontend.lexicon.proper.contains_key(&word.w)
}

/// The prepositions, for the readings of the queue of 22 December 2026.
#[rustfmt::skip]
const QUEUE_PREPOSITIONS: &[&str] = &[
    "bez", "za", "od", "do", "iz", "kod", "na", "u", "o", "s", "sa", "k", "ka", "po", "pri", "pred", "pod", "nad",
    "kroz", "uz", "niz", "među", "između", "kraj", "pokraj", "pored", "oko", "okolo", "iznad", "ispod", "ispred",
    "iza", "preko", "protiv", "prema", "zbog", "radi", "osim", "umjesto", "umesto", "nakon", "prije", "pre",
    "poslije", "posle", "poput", "blizu", "mimo", "duž", "izvan", "van", "unutar", "nasuprot", "naspram", "usred",
    "posred", "sred",
];

/// kraj is the noun krȃj (the lexicon; Školski rječnik krȃj, krȁja), the
/// commoner word (68 of the 78 tokens of hr500k, CLARIN.SI 11356/1792), and
/// the preposition krȁj, short (Wiktionary), where the clause shows it:
/// - before a pronoun in the genitive (Mogu li sjesti kraj tebe, Kraj mene
///   nitko ne sjedi); nas and vas, which are also the clitics of the
///   accusative, only with another sign (No kraj nas je pogodio: the end hit
///   us);
/// - after a verb of sitting, standing, lying, sleeping or living, with the
///   clitics between (Stao je kraj vrata), or one of them after the words of
///   kraj (Kraj puta je stajao čovjek, Kraj nas je sjedio stranac);
/// - after a verb of staying, passing or being found, of which the noun can
///   be the subject (Prošao je kraj godine, Gdje se nalazi kraj kabela?),
///   only before a pronoun or a name (Neka ostane kraj nas, Nalazi se kraj
///   Splita) or in the first and second person (Prolazili smo kraj crkve,
///   Prođi kraj škole);
/// - after "bio sam" and the like, whose subject cannot be the noun (Bio sam
///   kraj njegove bolesničke postelje), but not where je or su is the
///   auxiliary and sam the adjective (Bio je sam kraj sezone);
/// - written small between two names (u Voloderu kraj Kutine; Idi Na Kraj
///   Dokumenta is title case).
///
/// It stays the noun after a preposition (Sjedni na kraj klupe) or a
/// determiner (Svaki kraj), and as a predicate after to, ovo, ono with the
/// copula (To je kraj njega kao političara, Ovo je kraj nje).
///
/// nas is short, as the clitic is (On će nas uništiti), and the stressed nȃs
/// after a preposition (bez nas, za nas, kod nas, kraj nas where kraj is the
/// preposition; Školski rječnik nȃs/nas), as the maintainer marks them.
/// Everywhere else nas is short (a listener's request, the lexicon), at the
/// head of a clause too (Nas zanima vaše mišljenje). vas stays as it was (the
/// maintainer's decision of 22 December 2026).
fn kraj_and_nas(frontend: &Frontend, words: &mut [Word], spelling: &[Vec<char>]) {
    const GENITIVE_PRONOUNS: &[&str] = &["mene", "tebe", "njega", "nje", "nas", "vas", "njih", "sebe"];
    // Of these verbs the noun kraj cannot be the subject
    #[rustfmt::skip] // rows of verbs, ijekavian and ekavian
    const POSITION: &[&str] = &[
        "sjesti", "sjest", "sjednem", "sjedneš", "sjedne", "sjednemo", "sjednete", "sjednu", "sjedni", "sjednite",
        "sjeo", "sjela", "sjeli", "sjele", "sesti", "sest", "sednem", "sedne", "sedni", "sednite", "seo", "sela", "seli",
        "sjediti", "sjedim", "sjediš", "sjedi", "sjedimo", "sjedite", "sjede", "sjedio", "sjedila", "sjedili",
        "sjedile", "sjedeći", "sedeti", "sjedjeti", "sedim", "sediš", "sedi", "sedimo", "sedite", "sede", "sedeo", "sedela", "sjedjela",
        "sedeli", "sjedjeli", "sedele", "sjedjele", "stajati", "stojim", "stojiš", "stoji", "stojimo", "stojite", "stoje", "stajao",
        "stajala", "stajali", "stajale", "stojeći", "stati", "stanem", "staneš", "stane", "stanemo", "stanete",
        "stanu", "stani", "stanite", "stao", "stala", "stali", "stale", "ležati", "ležim", "ležiš", "leži", "ležimo",
        "ležite", "leže", "ležao", "ležala", "ležali", "ležale", "ležeći", "leći", "legnem", "legne", "legni",
        "legao", "legla", "legli", "spavati", "spavam", "spavaš", "spava", "spavamo", "spavate", "spavaju",
        "spavao", "spavala", "spavali", "spavale", "živjeti", "živeti", "živim", "živiš", "živi", "živimo", "živite",
        "živio", "živjela", "živjeli", "živeo", "živela", "živeli", "stanovati", "stanujem", "stanuješ", "stanuje",
        "stanujemo", "stanujete", "stanuju", "stanovao", "stanovala", "stanovali", "stanovale", "hodati", "hodam",
        "hodaš", "hoda", "hodamo", "hodate", "hodaju", "hodao", "hodala", "hodali", "hodale", "šetati", "šetam",
        "šetaš", "šeta", "šetamo", "šetate", "šetaju", "šetao", "šetala", "šetali", "šetale", "parkirao",
        "parkirala", "parkirali", "parkiran", "parkirana", "parkirano", "parkirani", "zaustavio", "zaustavila",
        "zaustavili", "smješten", "smještena", "smješteno", "smješteni", "smještene", "smešten", "smeštena",
        "smešteno", "smešteni", "smeštene", "sahranjen", "sahranjena", "sahranjeni", "pokopan", "pokopana",
        "pokopani",
    ];
    // Of these it can, but not of their first and second persons
    #[rustfmt::skip]
    const PASSING: &[&str] = &[
        "ostati", "ostane", "ostanu", "ostao", "ostala", "ostali", "ostale", "ostaje", "ostaju", "ostajao", "proći",
        "prođe", "prođu", "prošao", "prošla", "prošli", "prolaziti", "prolazi", "prolaze", "prolazio", "prolazila",
        "prolazili", "prolazeći", "nalazi", "nalaze", "nalazio", "nalazila", "nalazili",
    ];
    #[rustfmt::skip]
    const PASSING_FIRST_SECOND: &[&str] = &[
        "ostanem", "ostaneš", "ostanemo", "ostanete", "ostani", "ostanite", "ostajem", "ostaješ", "ostajemo",
        "ostajete", "prođem", "prođeš", "prođemo", "prođete", "prođi", "prođite", "prolazim", "prolaziš", "prolazimo",
        "prolazite", "nalazim", "nalaziš", "nalazimo", "nalazite",
    ];
    #[rustfmt::skip]
    const CLITICS: &[&str] = &[
        "je", "sam", "si", "smo", "ste", "su", "se", "me", "te", "ga", "ju", "ih", "mu", "joj", "im", "mi", "ti", "nam",
        "vam", "li", "bi", "bih", "bismo", "biste", "ću", "ćeš", "će", "ćemo", "ćete",
    ];
    #[rustfmt::skip]
    const FIRST_SECOND: &[&str] = &[
        "sam", "si", "smo", "ste", "nisam", "nisi", "nismo", "niste", "jesam", "jesi", "jesmo", "jeste", "bih",
        "bismo", "biste",
    ];
    const THIRD: &[&str] = &["je", "su", "nije", "nisu", "jest", "jesu"];
    const BEEN: &[&str] = &["bio", "bila", "bili", "bile", "bilo", "bijah", "bejah"];
    #[rustfmt::skip]
    const DETERMINERS: &[&str] = &[
        "ovaj", "taj", "onaj", "svaki", "nijedan", "neki", "jedan", "naš", "vaš", "moj", "tvoj", "svoj", "njegov",
        "njen", "njezin", "njihov", "cijeli", "ceo", "cio", "čitav", "sretan", "srećan", "tužan", "pravi", "novi", "drugi",
        "isti", "kakav", "takav",
    ];
    const DEMONSTRATIVES: &[&str] = &["to", "ovo", "ono"];
    // What stands somewhere, in the genitive: Kraj kuće je vrt (the maintainer, 2026-12-29;
    // ISSUES.md I-333). Not what has an end more often than a side: kraj priče, puta, sela,
    // škole, ulice, dana. hr500k 2.0 has no kraj before one of these that is the noun
    #[rustfmt::skip]
    const BESIDE: &[&str] = &[
        "kuće", "kućice", "zgrade", "jezera", "mora", "rijeke", "reke", "rike", "potoka", "obale", "prozora", "vrata",
        "stola", "kreveta", "peći", "kamina", "vatre", "ognjišta", "crkve", "džamije", "ceste", "pruge", "mosta",
        "bunara", "zdenca", "česme", "fontane", "ograde", "zida", "stabla", "drveta", "bora", "hrasta", "lipe",
        "groba", "groblja", "spomenika", "šanka", "stanice", "kolodvora", "parka", "bazena", "plaže", "luke", "auta",
        "automobila", "kapije", "dvorca", "tvornice", "fabrike", "bolnice", "trgovine", "ulaza", "izlaza",
    ];
    // Znak označava kraj ceste
    #[rustfmt::skip]
    const SHOWING: &[&str] = &[
        "označava", "označuje", "obilježava", "obeležava", "znači", "vidi", "vidim", "vidiš", "vidimo", "vide",
        "najavljuje", "predstavlja", "pokazuje", "čeka", "čekam", "traži", "tražim", "prelazi",
    ];
    #[rustfmt::skip]
    const COPULA: &[&str] = &[
        "je", "nije", "jest", "bio", "bila", "bilo", "bili", "bile", "bijaše", "beše", "će", "bi", "biti", "su", "nisu",
    ];
    const CONJUNCTIONS: &[&str] =
        &["da", "kad", "kada", "dok", "ako", "jer", "što", "i", "a", "ali", "pa", "no", "nego"];
    let count = words.len();
    let name = |word: &Word| word.capitalized && !word.all_caps;
    let mut preposition = vec![false; count];
    for i in 0..count {
        if !eq(&spelling[i], "kraj") {
            continue;
        }
        if given(&words[i]) {
            // a krȁj written with its accent is the preposition
            let word = &words[i];
            preposition[i] = word.nuclei.first().and_then(|&at| word.phones.get(at)).is_some_and(|p| !p.is_long);
            continue;
        }
        let start = spelling[..i].iter().rposition(|w| is_one_of(w, CONJUNCTIONS)).map_or(0, |at| at + 1);
        let before = &spelling[start..i];
        let governed = before.last().is_some_and(|w| is_one_of(w, QUEUE_PREPOSITIONS) || is_one_of(w, DETERMINERS));
        let predicate =
            before.iter().any(|w| is_one_of(w, DEMONSTRATIVES)) && before.iter().any(|w| is_one_of(w, COPULA));
        if governed || predicate {
            continue;
        }
        let next = spelling.get(i + 1);
        let place = |at: usize| spelling.get(at).is_some_and(|w| is_one_of(w, BESIDE));
        // (Kraj stare kuće)
        let adjective = next.is_some_and(|w| w.len() > 3 && ends_with_any(w, &["e", "og", "oga", "eg", "ega", "ih"]));
        let beside_a_place = (place(i + 1) || adjective && place(i + 2))
            && !before.iter().any(|w| is_one_of(w, SHOWING) || is_one_of(w, DETERMINERS))
            // (stražnji kraj ovog automobila)
            && !before.last().is_some_and(|w| ends_with_any(w, &["ni", "nji", "ski", "ški", "čki", "evi"]));
        let pronoun_after = next.is_some_and(|w| is_one_of(w, GENITIVE_PRONOUNS));
        let clitic_after = next.is_some_and(|w| is_one_of(w, &["nas", "vas"]));
        let mut k = i;
        while k > start && is_one_of(&spelling[k - 1], CLITICS) {
            k -= 1;
        }
        let clitics = &spelling[k..i];
        let verb_before = k > start
            && (is_one_of(&spelling[k - 1], POSITION)
                || is_one_of(&spelling[k - 1], PASSING_FIRST_SECOND)
                || (is_one_of(&spelling[k - 1], PASSING) && clitics.iter().any(|w| is_one_of(w, FIRST_SECOND))));
        let passing_before = k > start && is_one_of(&spelling[k - 1], PASSING);
        let after = spelling[i + 1..].iter().take_while(|w| !is_one_of(w, CONJUNCTIONS)).take(4);
        let verb_after = after.filter(|w| !ends_with_any(w, &["ći"])).any(|w| is_one_of(w, POSITION));
        let window = &spelling[i.saturating_sub(3).max(start)..i];
        let been = window.iter().any(|w| is_one_of(w, BEEN))
            && window.iter().any(|w| is_one_of(w, FIRST_SECOND))
            && !window.iter().any(|w| is_one_of(w, THIRD));
        let between_names = !words[i].capitalized
            && i >= 1
            && name(&words[i - 1])
            && (i >= 2 || known_name(frontend, &words[i - 1]))
            && words.get(i + 1).is_some_and(name);
        if (pronoun_after && !clitic_after)
            || beside_a_place
            || verb_before
            || verb_after
            || (passing_before && (pronoun_after || words.get(i + 1).is_some_and(name)))
            || been
            || between_names
        {
            words[i].shorten();
            words[i].accent = Accent::Falling;
            preposition[i] = true;
        }
    }
    for i in 0..count {
        if !is_one_of(&spelling[i], &["nas", "vas"]) || given(&words[i]) {
            continue;
        }
        // (za sve nas, od sve nas: "all of us" after a preposition)
        let behind = if i >= 2 && is_one_of(&spelling[i - 1], &["sve", "svih"]) { i - 2 } else { i.wrapping_sub(1) };
        let after_preposition = i > 0
            && behind < i
            && is_one_of(&spelling[behind], QUEUE_PREPOSITIONS)
            && (preposition[behind] || !eq(&spelling[behind], "kraj"));
        if after_preposition {
            words[i].set_long(0, true);
        }
    }
}

/// The department store Nama (Bila sam u robnoj kući Nami; Nama ima sve što
/// ti treba) is Nȃma, long; the pronoun nȁma is short (Ostani s nama). No
/// dictionary has the name: the falling tone is the pronoun's, only longer.
/// The store is Nami, Namu, Namom with a capital anywhere, none of which is a
/// form of the pronoun; Nama with a capital from the third word of the
/// clause on, unless a preposition (O Nama, s Nama: the pronoun's cases) or a
/// word with a capital (title case) stands before it; and Nama at the head of
/// the clause before "ima" (the maintainer's decision of 22 December 2026: any
/// other Nama at the head of a sentence is the pronoun, Nama je drago, Nama
/// treba; a) Nama je drago, Ok Nama je drago). Not in capitals, which are no
/// sign of a name, nor after an opening quote, where a sentence may begin.
fn nama_the_store(words: &mut [Word], spelling: &[Vec<char>]) {
    for i in 0..words.len() {
        let word = &words[i];
        if !word.capitalized || word.all_caps || word.after_opening || given(word) || word.nuclei.len() != 2 {
            continue;
        }
        let inside = i >= 2
            && !words[i - 1].capitalized
            && !is_one_of(&spelling[i - 1], QUEUE_PREPOSITIONS)
            && !is_one_of(&spelling[i - 1], &["sa", "među", "između"]);
        let store = is_one_of(&word.w, &["nami", "namu", "namom"])
            || (eq(&word.w, "nama") && (inside || (i == 0 && spelling.get(1).is_some_and(|next| eq(next, "ima")))));
        if store {
            let word = &mut words[i];
            word.shorten();
            word.set_long(0, true);
            word.stress = Some(0);
            word.accent = Accent::Falling;
            word.prominence = 2;
            word.clitic = false;
        }
    }
}

/// mačku is the accusative mȁčku of mačka (Vidio sam jednu mačku), and the
/// dative or locative máčku of mačak (Školski rječnik máčak, máčka) where the
/// clause shows the tomcat (only the dative was marked: the maintainer's
/// decision of 22 December 2026):
/// - after a determiner of the masculine (mom, svome, našem, kojem: Mom
///   mačku smo dali ime, Pošao sam kupiti pijesak svome mačku), with
///   adjectives between (mom crnom mačku);
/// - after one that is also the feminine instrumental (tom, ovom, svakom,
///   njegovom), right before it or with two adjectives between (Dao sam komad
///   mesa jednom lijepom crnom mačku), since "Tom četkom mačku češljaj",
///   "Jednom rukom mačku drži" have the instrumental of a noun; jednom,
///   nijednom and nekom right before it are "once", "never", "to someone"
///   (Još jednom mačku pomiluj);
/// - after prema, k, ka, pri, unatoč, usprkos, nasuprot, naspram, and after
///   o, na, po, u with an adjective between (o crnom mačku, na tom mačku), as
///   these take the accusative too (Spotaknuo sam se o mačku);
/// - in the idiom objesiti mačku o rep (Možeš to objesiti mačku pod rep).
///
/// kome, tome and the like are pronouns and end the words before it
/// (Prema tome mačku ostavljamo, Kome mačku prodaješ?).
fn macku_of_macak(words: &mut [Word], spelling: &[Vec<char>]) {
    #[rustfmt::skip] // rows of words
    const MASCULINE: &[&str] = &[
        "mom", "mome", "momu", "mojem", "mojemu", "tvom", "tvome", "tvomu", "tvojem", "tvojemu", "svom", "svome",
        "svomu", "svojem", "svojemu", "našem", "našemu", "vašem", "vašemu", "kojem", "kojemu", "čijem", "čijemu",
    ];
    #[rustfmt::skip]
    const ALSO_FEMININE: &[&str] = &[
        "jednom", "nekom", "svakom", "tom", "ovom", "onom", "njegovom", "njezinom", "njenom", "njihovom", "istom",
        "drugom", "nijednom", "nekakvom", "takvom", "ovakvom", "onakvom", "kakvom",
    ];
    const NOT_RIGHT_BEFORE: &[&str] = &["jednom", "nijednom", "nekom"];
    #[rustfmt::skip]
    const PRONOUNS: &[&str] = &[
        "kome", "komu", "nekome", "nekomu", "nikome", "nikomu", "svakome", "svakomu", "tome", "tomu", "ovome", "ovomu",
        "onome", "onomu", "jednome", "jednomu", "čemu", "nečemu", "ničemu",
    ];
    const DATIVE: &[&str] = &["prema", "k", "ka", "pri", "unatoč", "usprkos", "nasuprot", "naspram"];
    const ALSO_ACCUSATIVE: &[&str] = &["o", "na", "po", "u"];
    #[rustfmt::skip]
    const HANG: &[&str] = &[
        "objesiti", "objesit", "objesim", "objesiš", "objesi", "objesimo", "objesite", "objese", "objesio",
        "objesila", "objesili", "objesile", "obesiti", "obesit", "obesim", "obesiš", "obesi", "obesimo", "obesite",
        "obese", "obesio", "obesila", "obesili", "obesile",
    ];
    let count = words.len();
    for i in 0..count {
        if !eq(&spelling[i], "mačku") || given(&words[i]) || words[i].nuclei.len() != 2 {
            continue;
        }
        // the words of the masculine dative before it, back to a pronoun
        let mut k = i;
        let mut pronoun = false;
        while k > 0 && i - k < 3 && ends_with_any(&spelling[k - 1], &["om", "ome", "omu", "em", "emu"]) {
            if is_one_of(&spelling[k - 1], PRONOUNS) {
                pronoun = true;
                break;
            }
            k -= 1;
        }
        let chain = &spelling[k..i];
        let masculine = chain.iter().any(|w| is_one_of(w, MASCULINE));
        let also_feminine = chain.first().is_some_and(|w| is_one_of(w, ALSO_FEMININE))
            && (chain.len() >= 3 || (chain.len() == 1 && !is_one_of(&chain[0], NOT_RIGHT_BEFORE)));
        let before_chain = if pronoun || k == 0 { None } else { Some(&spelling[k - 1]) };
        let preposition =
            before_chain.is_some_and(|w| is_one_of(w, DATIVE) || (!chain.is_empty() && is_one_of(w, ALSO_ACCUSATIVE)));
        let idiom = spelling[..i].iter().any(|w| is_one_of(w, HANG))
            && spelling.get(i + 1).is_some_and(|w| is_one_of(w, &["o", "za", "pod", "na"]))
            && spelling.get(i + 2).is_some_and(|w| eq(w, "rep"));
        if masculine || also_feminine || preposition || idiom {
            let word = &mut words[i];
            word.shorten();
            word.set_long(0, true);
            word.stress = Some(0);
            word.accent = Accent::Rising;
        }
    }
}

/// provodi and provodio of provòditi (Školski rječnik provòditi, pròvodīm):
/// provòdi for carrying out and leading through, as the maintainer marks it
/// (Ovaj plan se upravo provodi, On me provodi kroz situaciju), and for
/// spending time (Ona provodi vrijeme s djecom; the maintainer's decision of
/// 22 December 2026); pròvodi, pròvodio for having a good time (Dobro se
/// provodi, Dobro sam se provodio, Provodi se odlično): the reflexive with an
/// adverb of manner, the part of the clause around the verb, between
/// conjunctions, holding nothing else but pronouns, clitics, adverbs, a
/// person (Mama se dobro provodi; a name only if the table of names knows
/// it) and phrases with a preposition (Na moru se lijepo provodi, u
/// Beogradu), so that "Projekt se dobro provodi" and "Dobro se provodi
/// kontrola kvalitete" stay provòdi. Only these two forms
/// were marked; provode, provodim, provodiš keep their readings.
fn provodi_by_its_sense(frontend: &Frontend, words: &mut [Word], spelling: &[Vec<char>]) {
    #[rustfmt::skip]
    const MANNER: &[&str] = &[
        "dobro", "lijepo", "lepo", "loše", "odlično", "sjajno", "super", "fino", "krasno", "divno", "ugodno",
        "prijatno", "grozno", "užasno", "kraljevski", "ludo", "savršeno", "bolje", "najbolje", "fantastično",
        "prekrasno", "zabavno", "očajno", "bajno",
    ];
    #[rustfmt::skip]
    const BESIDE: &[&str] = &[
        "ja", "ti", "on", "ona", "ono", "mi", "vi", "oni", "one", "sam", "si", "je", "smo", "ste", "su", "se", "li",
        "bi", "bih", "bismo", "biste", "ne", "nije", "nisam", "nisi", "nismo", "niste", "nisu", "zar", "baš", "jako",
        "vrlo", "veoma", "stvarno", "zaista", "uistinu", "sigurno", "valjda", "još", "uvijek", "uvek", "sad", "sada",
        "danas", "večeras", "tamo", "ovdje", "ovde", "zbilja", "prilično", "neka", "hvala", "tek", "opet",
        "napokon", "konačno", "ponovno", "ponovo", "stalno", "često", "ipak", "bar", "barem", "također", "takođe",
    ];
    #[rustfmt::skip]
    const PEOPLE: &[&str] = &[
        "mama", "tata", "dijete", "dete", "djeca", "deca", "baka", "djed", "deda", "sin", "kći", "kćer", "ćerka",
        "brat", "sestra", "prijatelj", "prijateljica", "prijatelji", "žena", "muž", "supruga", "suprug", "cura",
        "dečko", "momak", "djevojka", "devojka", "gost", "gosti", "ekipa", "društvo", "obitelj", "porodica",
        "familija", "publika", "svatko", "svako", "svi", "netko", "neko", "mladi", "turisti", "klinci", "susjed",
        "komšija", "kolega", "kolegica", "šef", "učenici", "studenti", "svatovi",
    ];
    const CONJUNCTIONS: &[&str] =
        &["da", "kad", "kada", "dok", "ako", "jer", "što", "i", "a", "ali", "pa", "no", "nego"];
    // Whether the words from..to are those of a good time: each one allowed,
    // before the verb a preposition with the word after it, after the verb
    // anything from a preposition on
    let allowed = |words: &[Word], from: usize, to: usize, after_verb: bool| {
        let mut k = from;
        while k < to {
            let w = &spelling[k];
            if is_one_of(w, QUEUE_PREPOSITIONS) {
                if after_verb {
                    return true; // where, with whom: u Beogradu s prijateljima
                }
                k += 2;
                continue;
            }
            if !(is_one_of(w, MANNER)
                || is_one_of(w, BESIDE)
                || is_one_of(w, PEOPLE)
                || known_name(frontend, &words[k]))
            {
                return false;
            }
            k += 1;
        }
        true
    };
    for i in 0..words.len() {
        if !is_one_of(&spelling[i], &["provodi", "provodio"]) || given(&words[i]) {
            continue;
        }
        let start = spelling[..i].iter().rposition(|w| is_one_of(w, CONJUNCTIONS)).map_or(0, |at| at + 1);
        let end =
            spelling[i + 1..].iter().position(|w| is_one_of(w, CONJUNCTIONS)).map_or(spelling.len(), |at| i + 1 + at);
        let around = || spelling[start..end].iter();
        let good_time = around().any(|w| eq(w, "se"))
            && around().any(|w| is_one_of(w, MANNER))
            && allowed(words, start, i, false)
            && allowed(words, i + 1, end, true);
        let word = &mut words[i];
        word.shorten();
        word.stress = Some(if good_time { 0 } else { 1 });
        word.accent = Accent::Rising;
    }
}

/// The readings the second accent queue of 23 December 2026 tells apart by
/// the clause (ISSUES.md I-85; docs/formant.md, "The second accent queue, 23
/// December 2026"); `process()` calls them last.
fn readings_of_the_queue_of_2026_12_23(words: &mut [Word], spelling: &[Vec<char>]) {
    for i in 0..words.len() {
        if given(&words[i]) {
            continue;
        }
        // The stressed syllable, its length and its tone, where the clause
        // has another word than the lexicon's
        let reading = match &spelling[i] {
            // the question's "vozi li" is no command; "da se zahvali" is the verb
            w if eq(w, "vozi") => spelling.get(i + 1).is_some_and(|w| eq(w, "li")).then_some(Accent::Falling),
            w if eq(w, "zahvali") => {
                (i >= 2 && eq(&spelling[i - 1], "se") && is_one_of(&spelling[i - 2], &["da", "neka", "nek"]))
                    .then_some(Accent::Rising)
            }
            w if eq(w, "sanja") => sanja_the_name(words, spelling, i).then_some(Accent::Falling),
            w if eq(w, "post") => post_on_the_web(words, spelling, i).then_some(Accent::Falling),
            w if eq(w, "časti") => casti_the_verb(words, spelling, i).then_some(Accent::Falling),
            w if is_one_of(w, &["zabavi", "zabave"]) => zabavi_the_verb(spelling, i).then_some(Accent::Falling),
            w if eq(w, "kostima") => kostima_of_bones(spelling, i).then_some(Accent::Rising),
            w if is_one_of(w, &["petka", "petku", "petkom"]) => {
                petko_in_its_cases(words, spelling, i).then_some(Accent::Rising)
            }
            w if is_one_of(w, &["danijela", "danijele", "danijelu", "danijelom", "mateja", "mateju", "matejom"]) => {
                a_mans_name(words, spelling, i).then_some(Accent::Rising)
            }
            _ => None,
        };
        // All of them are short on their first syllable
        if let Some(accent) = reading {
            let word = &mut words[i];
            word.shorten();
            word.stress = Some(0);
            word.accent = accent;
        }
    }
}

/// Sanja the name, Sȁnja (Wiktionary), and sȃnjā of sánjati (HJP), as the
/// queue has them: the name with a capital inside the clause (Zovem se
/// Sanja), and at its head (Sanja je došla) unless what follows is what one
/// dreams (Sanja o sreći, Sanja da leti, Sanja li, Sanja lijepe snove). In
/// capitals, which say nothing, also not after a subject (ONA SANJA, HRVATSKA
/// SANJA FINALE). Small it is the verb.
fn sanja_the_name(words: &[Word], spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of words
    const SUBJECTS: &[&str] = &[
        "on", "ona", "ono", "tko", "ko", "netko", "neko", "nitko", "niko", "svatko", "svako", "koji", "koja", "koje",
        "ne", "još", "stalno", "često", "uvijek", "uvek", "dok", "što", "šta", "hrvatska", "srbija", "bosna",
        "zagreb", "beograd", "sarajevo", "split", "svijet", "svet", "dijete", "dete", "narod",
    ];
    let word = &words[i];
    if !word.capitalized {
        return false;
    }
    let at = |k: usize| spelling.get(i + k);
    // A dream with nothing but its adjective before it (Sanja lijepe snove, not
    // Sanja ne voli snove, Sanja prepričava san)
    let dream = at(1).is_some_and(|w| is_one_of(w, &["san", "snove", "sne"]))
        || (at(2).is_some_and(|w| is_one_of(w, &["snove", "sne"]))
            && at(1).is_some_and(|w| ends_with_any(w, &["e"]) && !is_one_of(w, &["ne", "je", "piše", "prepisuje"])))
        || (at(2).is_some_and(|w| eq(w, "san"))
            && at(1).is_some_and(|w| ends_with_any(w, &["ni", "ti", "ki", "an", "ep", "oj", "av"])));
    let dreams = dream
        || at(1).is_some_and(|w| is_one_of(w, &["o", "da"]))
        || (at(1).is_some_and(|w| eq(w, "li")) && !at(2).is_some_and(|w| is_one_of(w, &["je", "to", "će"])));
    if word.all_caps {
        return !dreams && !(i > 0 && is_one_of(&spelling[i - 1], SUBJECTS));
    }
    (i > 0 && !word.after_opening) || !dreams
}

/// post, the fast, is pȏst, as the queue marks it; the post of a social
/// network is pȍst (both in HJP), and so is the prefix and the Latin word
/// (post-produkcija, post festum) and the name of a newspaper (Washington
/// Post). The maintainer's decision of 23 December 2026: long, but short where
/// the clause shows a post on the web:
/// - a word of the social networks (Objavi post, Post na Facebooku);
/// - just before it, what is done with a post (Izbriši post, Odgovori na post,
///   Pročitaj post o molitvi);
/// - with no sign of the fast (korizmeni post, post traje, zdrav), such a word
///   anywhere in the same sentence (Post je uklonjen), a word a post is as a
///   rule said to be (novi post, super post, Trumpov post) or whose it is
///   (Post Ane Horvat), and what is said of it (Post je malo duži);
/// - "o" after it, or its date (Post o zdravlju, Post od jučer).
///
/// What stands before "da", "zašto" and the like belongs to another sentence
/// (Pročitala sam da post čisti tijelo).
fn post_on_the_web(words: &[Word], spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of the beginnings of words
    const WEB: &[&str] = &[
        "objav", "podijel", "podjel", "podel", "dijeljen", "deljen", "lajk", "komentar", "komentir", "komentiš", "facebook",
        "fejs", "fejz", "instagram", "tvit", "reddit", "redit", "linked", "linkd", "tiktok", "jutjub", "youtube",
        "telegram", "mastodon", "thread", "blog", "forum", "mrež", "link", "profil", "hešteg", "heštag", "hashtag",
        "influen", "admin", "moderator", "šera", "šeruj", "šerov", "pregleda", "sviđa",
    ];
    #[rustfmt::skip]
    const DONE_WITH_ONE: &[&str] = &[
        "napiš", "napis", "pisa", "piše", "piši", "pišu", "pročita", "čita", "obriš", "obris", "izbriš", "izbris",
        "briše", "briši", "uredi", "uređuj", "spremi", "spremlj", "spremam", "sačuva", "vidi", "vidj", "vide", "pogleda",
        "kopira", "otvor", "prijavi", "prijavlj", "doda", "stavi", "stavlj", "prikvač", "zakač", "sakri", "prevedi",
        "tipka", "kuca", "stvori", "izradi", "izrađ", "kreira", "naprav", "prikaž", "prikaz", "uklon", "uklanj",
        "makn", "dijeli", "deli", "proslijed", "prosled", "arhivir", "promovir", "promoviš", "istakn", "izmijen",
        "izmjen", "izmen", "poslan", "pošalj", "posla", "dostupan", "dodirn", "opcij", "idi", "prati", "zakazan", "korisnik",
        "slik", "fotograf", "recept", "skandal", "šokant", "pronađ", "odgovor", "reagir", "reaguj",
        "obavijest", "obavešt", "izazva", "iskren", "zanimljiv", "smiješ", "smeš", "duhovit", "poučan",
    ];
    #[rustfmt::skip]
    const OF_THE_FAST: &[&str] = &[
        "korizm", "uskr", "vaskr", "božićn", "ramazan", "ramadan", "šerijat", "iftar", "strog", "molitv", "crkv",
        "vjernic", "vernic", "pokor", "petrov", "gospojin", "filipov", "isus", "hran", "zdravlj", "autofag",
        "euharist", "organiz", "jetr", "mršav",
    ];
    #[rustfmt::skip] // rows of words
    const FAST: &[&str] = &[
        "traje", "trajao", "traju", "trajati", "počinje", "počinju", "počeo", "započinje", "završava", "završio",
        "meso", "mesa", "mesni", "zdrav", "zdravi", "tijelo", "telo", "težak", "teško", "lako", "posti", "postiti", "drži", "drže", "držim",
        "držimo", "držati", "petkom", "srijedom", "sredom",
    ];
    #[rustfmt::skip]
    const OF_ONE: &[&str] = &[
        "novi", "zadnji", "posljednji", "poslednji", "moj", "tvoj", "svoj", "njegov", "njezin", "njen", "njihov",
        "vaš", "naš", "sljedeći", "sledeći", "prethodni", "originalni", "sponzorirani", "sponzorisani", "istaknuti",
        "javni", "ovaj", "taj", "današnji", "jučerašnji", "jedan", "neki", "ovakav", "kratki", "cijeli", "ceo", "cio", "kroz",
        "super", "dobar", "odličan", "sjajan", "glup", "glupi", "kakav", "koji", "najbolji", "najnoviji", "viralni",
        "viralan", "lažni", "lažan", "stari", "prvi", "drugi", "svaki", "nijedan",
    ];
    const PAPERS: &[&str] = &[
        "washington",
        "vashington",
        "vašington",
        "york",
        "jork",
        "huffington",
        "jerusalem",
        "denver",
        "bangkok",
        "global",
    ];
    const PREFIXED: &[&str] = &[
        "festum",
        "skriptum",
        "scriptum",
        "mortem",
        "hok",
        "hoc",
        "count",
        "kount",
        "produkcija",
        "punk",
        "rock",
        "covid",
        "kovid",
    ];
    const ANOTHER_SENTENCE: &[&str] = &["da", "zašto", "kako", "kada", "kad", "jer", "ako", "li", "što", "šta", "nego"];
    let begins = |w: &Vec<char>, list: &[&str]| list.iter().any(|&beginning| starts_with(w, beginning));
    // The words of its own sentence
    let start = (0..i).rev().find(|&k| is_one_of(&spelling[k], ANOTHER_SENTENCE)).map_or(0, |k| k + 1);
    let others = || spelling.iter().enumerate().filter(|&(k, _)| k != i && k >= start).map(|(_, w)| w);
    let word = &words[i];
    let before = |back: usize| i.checked_sub(back).map(|at| &spelling[at]);
    let is = |w: Option<&Vec<char>>, list: &[&str]| w.is_some_and(|w| is_one_of(w, list));
    // "se" before "za": one gets ready for the fast (Pripremam se za post)
    if is(before(1), &["za"]) && is(before(2), &["se"]) {
        return false;
    }
    let paper = is(before(1), PAPERS)
        || (i > 0
            && word.capitalized
            && !word.all_caps
            && words[i - 1].capitalized
            && !begins(&spelling[i - 1], &["velik"]));
    if word.before_hyphen || paper || is(spelling.get(i + 1), PREFIXED) || others().any(|w| begins(w, WEB)) {
        return true;
    }
    // Only a text is about something (Post o zdravlju), and has a date (Post od jučer)
    let next = spelling.get(i + 1);
    let dated = is(next, &["od"]) && is(spelling.get(i + 2), &["prije", "pre", "jučer", "juče", "danas"]);
    if dated || is(next, &["o"]) || spelling[start.max(i.saturating_sub(3))..i].iter().any(|w| begins(w, DONE_WITH_ONE))
    {
        return true;
    }
    let fast = others().any(|w| begins(w, OF_THE_FAST) || is_one_of(w, FAST))
        || before(1).is_some_and(|w| begins(w, &["velik"]))
        || spelling.windows(2).any(|pair| eq(&pair[0], "na") && is_one_of(&pair[1], &["vodi", "ulju"]))
        // Post od šesnaest sati
        || (is(next, &["od"]) && others().any(|w| is_one_of(w, &["sati", "sata", "dana", "dan"])));
    if fast {
        return false;
    }
    let whose = i > 0
        && words[i - 1].capitalized
        && !words[i - 1].all_caps
        && ends_with_any(&spelling[i - 1], &["ov", "ev", "in"]);
    let of_whom = !word.all_caps && words.get(i + 1).is_some_and(|w| w.capitalized && !w.all_caps);
    #[rustfmt::skip] // rows of words
    const SAID_OF_ONE: &[&str] = &[
        "duži", "dug", "predug", "kraći", "kratak", "prekratak", "super", "hit", "vrh", "lažan", "javan", "genijalan",
    ];
    let said = spelling[i + 1..].iter().any(|w| is_one_of(w, SAID_OF_ONE));
    whose || of_whom || said || is(before(1), OF_ONE) || others().any(|w| begins(w, DONE_WITH_ONE))
}

/// časti, the noun's čȃsti (riječ časti), and čȁstī of čȁstiti (HJP): the verb
/// after who treats or whom, "da" or "ne" (Tko danas časti?, Kuća časti, Šef
/// nas časti, Danas Marko časti), and before whom or with what (Časti ekipu,
/// Časti kavu). "te časti" is as well the noun's (dostojan te časti), and "se"
/// another verb's (odrekao se časti).
fn casti_the_verb(words: &[Word], spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of words
    const WHO: &[&str] = &[
        "on", "ona", "tko", "ko", "netko", "neko", "koji", "kuća", "kum", "kuma", "gazda", "šef", "šefica", "tata",
        "mama", "djed", "deda", "baka", "ujak", "stric", "firma", "me", "nas", "vas", "ga", "ih", "da", "ne",
        "uvijek", "uvek", "danas", "večeras", "sutra",
    ];
    #[rustfmt::skip]
    const WHOM: &[&str] = &[
        "me", "nas", "vas", "ih", "ga", "goste", "prijatelje", "ekipu", "društvo", "djecu", "decu", "pićem", "kavom",
        "kafom", "turom", "rundom", "večerom", "ručkom", "kolačima", "tortom", "sladoledom", "piće", "kavu", "kafu",
        "pivo", "pivom", "rundu", "turu", "ručak", "večeru", "sladoled", "kolače", "tortu", "cijelo", "cijelu", "celo",
        "celu", "prvih",
    ];
    let before = |back: usize| i.checked_sub(back).map(|at| &spelling[at]);
    let is = |w: Option<&Vec<char>>, list: &[&str]| w.is_some_and(|w| is_one_of(w, list));
    if is(before(1), QUEUE_PREPOSITIONS)
        || is(before(1), &["ima", "imaš", "imam", "nema", "nemaš", "nemam"])
        || is(spelling.get(i + 1), &["ima", "nema", "neće", "dostojan", "dostojna", "dostojni"])
    {
        return false;
    }
    is(before(1), WHO)
        || is(before(2), &["tko", "ko"])
        || (i >= 2 && !words[i].capitalized && words[i - 1].capitalized && !words[i - 1].all_caps)
        || is(spelling.get(i + 1), WHOM)
}

/// zabavi, zabave, the noun's zȃbavi (na zabavi), and zȁbavī, zȁbavē of
/// zȁbaviti (HJP), which has an object (Zabavi se!, Zabavi djecu, Film nas
/// zabavi) or stands after "da" or "koji" (da zabavi publiku). "se" before it
/// is its own after "da", "neka" and the like, with who is amused between
/// (Neka se djeca dobro zabave), and elsewhere another verb's (Pridruži se
/// zabavi). "zabave" before "se" is the parties (Zabave se održavaju) but for
/// the end of the clause (Idu van i zabave se).
fn zabavi_the_verb(spelling: &[Vec<char>], i: usize) -> bool {
    const CLITICS: &[&str] = &["me", "nas", "vas", "ih", "ga"];
    #[rustfmt::skip] // rows of words
    const PEOPLE: &[&str] = &[
        "djecu", "decu", "goste", "publiku", "ekipu", "društvo", "ljude", "prijatelje", "klince", "mališane",
        "gledatelje", "gledaoce", "posjetitelje", "posetioce", "posjetioce", "mlade", "sve",
    ];
    #[rustfmt::skip]
    const AMUSED: &[&str] = &[
        "djeca", "deca", "ljudi", "gosti", "svi", "mladi", "klinci", "mališani", "malo", "dobro", "lijepo", "lepo",
        "super", "odlično", "baš", "još", "i", "stvarno", "publika", "ekipa", "društvo", "netko", "neko", "tu", "ovdje",
        "ovde", "uvijek", "uvek",
    ];
    const WELL: &[&str] = &["dobro", "lijepo", "lepo", "super", "odlično", "baš", "stvarno", "uvijek", "uvek", "malo"];
    // Another verb's "se" (Vrijeme je da se zabavi pridružimo, Ako se zabave održe)
    #[rustfmt::skip] // rows of the beginnings of words
    const OTHERS: &[&str] = &[
        "pridruž", "priključ", "prepust", "posvet", "radu", "vesel", "približ", "održ", "završ", "organizir",
        "organizuj", "nastav", "otkaž", "počn",
    ];
    const OPENERS: &[&str] = &["da", "neka", "nek", "kad", "kada", "ako", "dok", "kako", "gdje", "gde"];
    let before = |back: usize| i.checked_sub(back).map(|at| &spelling[at]);
    let is = |w: Option<&Vec<char>>, list: &[&str]| w.is_some_and(|w| is_one_of(w, list));
    let zabavi = eq(&spelling[i], "zabavi");
    if is(before(1), QUEUE_PREPOSITIONS) || is(before(2), QUEUE_PREPOSITIONS) && !is(before(1), &["i"]) {
        return false;
    }
    let next = spelling.get(i + 1);
    let own_se = (0..i).rev().find(|&k| !is_one_of(&spelling[k], AMUSED)).is_some_and(|k| {
        eq(&spelling[k], "se")
            && !spelling.iter().any(|w| OTHERS.iter().any(|&beginning| starts_with(w, beginning)))
            && (is(before(1), WELL)
                || k.checked_sub(1).is_none_or(|b| is_one_of(&spelling[b], OPENERS) || is_one_of(&spelling[b], AMUSED)))
    });
    // Film nas uvijek zabavi, not Pridružite nam se zabavi
    let whom = (0..i).rev().find(|&k| !is_one_of(&spelling[k], WELL)).is_some_and(|k| {
        is_one_of(&spelling[k], CLITICS)
            && (zabavi || k + 1 < i || k.checked_sub(1).is_some_and(|b| is_one_of(&spelling[b], OPENERS)))
    });
    own_se
        || (zabavi && (is(next, &["se"]) || is(before(1), &["da", "koji", "koja", "koje"])))
        || is(next, CLITICS)
        || is(next, PEOPLE)
        || (eq(&spelling[i], "zabave") && is(next, &["se"]) && i + 2 == spelling.len() && i > 0)
        || whom
}

/// kostima, the genitives of kòstīm (kostíma), and the bones' kòstima (kȏst,
/// Školski rječnik), which stand after a preposition the genitive of the
/// costume does not follow (bol u kostima), after an adjective of their case
/// (krhkim kostima), beside another part of the body (kostima i zglobovima) or
/// with what is good or bad for them (Kostima treba kalcij).
fn kostima_of_bones(spelling: &[Vec<char>], i: usize) -> bool {
    const PREPOSITIONS: &[&str] = &["u", "na", "po", "o", "s", "sa", "prema", "među", "nad", "pod", "k", "ka"];
    #[rustfmt::skip] // rows of the beginnings of words
    const HEALTH: &[&str] = &[
        "kalcij", "vitamin", "mlijek", "mlek", "snag", "zglob", "mišić", "štet", "osteop", "hrskavic", "tetiv",
        "ligament", "mineral", "zdravlj", "starenj", "hraniti", "hrane",
    ];
    #[rustfmt::skip] // rows of words
    const BODY: &[&str] = &["zubima", "kožom", "mesom", "mesu", "organima", "krvi"];
    let joined = |and: Option<&Vec<char>>, other: Option<&Vec<char>>| {
        and.is_some_and(|w| is_one_of(w, &["i", "ili", "te"])) && other.is_some_and(|w| is_one_of(w, BODY))
    };
    i.checked_sub(1).map(|at| &spelling[at]).is_some_and(|w| {
        is_one_of(w, PREPOSITIONS)
            || (w.len() > 3
                && ends_with_any(w, &["im"])
                && !is_one_of(w, &["vidim", "volim", "nosim", "radim", "želim"]))
    }) || spelling.iter().any(|w| HEALTH.iter().any(|&beginning| starts_with(w, beginning)))
        || joined(spelling.get(i + 1), spelling.get(i + 2))
        || (i >= 2 && joined(spelling.get(i - 1), spelling.get(i - 2)))
}

/// Petka, Petku, Petkom of the name Petko, with a short e (the maintainer's
/// answer of 23 December 2026), and pétka of pétak, the day, and of the saint
/// (Sveta Petka): the name with a capital inside the clause, but not of Veliki
/// petak or beside another day written so (Od Ponedjeljka do Petka).
fn petko_in_its_cases(words: &[Word], spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of the beginnings of words
    const DAYS: &[&str] = &[
        "ponedj", "poned", "utor", "srijed", "sreda", "srijeda", "srede", "srijede", "sredu", "srijedu", "sredom", "srijedom", "četvrt", "subot", "nedjelj",
        "nedelj",
    ];
    let word = &words[i];
    let begins = |k: usize, list: &[&str]| list.iter().any(|&beginning| starts_with(&spelling[k], beginning));
    let day = |k: usize| k != i && words[k].capitalized && begins(k, DAYS);
    i > 0
        && word.capitalized
        && !word.all_caps
        && !word.after_opening
        && !begins(i - 1, &["velik", "crn", "svet", "svijet"])
        && !is_one_of(&spelling[i - 1], &["sv", "mati"])
        && !(i.saturating_sub(2)..words.len().min(i + 3)).any(day)
        && !(i + 1 < words.len() && begins(i + 1, &["trinaest"]))
}

/// Danijela and Mateja, women's names, are stressed on their -je-, as the
/// queue marks them; the cases of Dànijel and Màtej (HJP), spelled the same,
/// on the first syllable where the clause shows a man:
/// - his title or a greeting stands before him (svetog Mateja, proroka
///   Danijela, Dragi Danijele), or a surname in the same case after him, which
///   a woman's does not take (fotografa Mateja Grgića);
/// - the case is not a woman's: -a in the genitive and accusative
///   (`his_genitive()`: Zaljubila sam se u Danijela), -u after a preposition or
///   a verb of the dative (po Mateju, Odgovori Mateju), where she has -i;
/// - "Danijele" and "Mateju" alone, which call a man.
fn a_mans_name(words: &[Word], spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of the beginnings of words
    const TITLES: &[&str] = &["apostol", "prorok", "evanđelist", "jevanđelist", "gospodin", "poštovani"];
    #[rustfmt::skip] // rows of words
    const BEFORE_HIM: &[&str] = &[
        "svetog", "svetoga", "svetom", "svijetom", "svetome", "svetim", "brata", "bratu", "bratom", "sina", "sinu", "sinom", "dragi",
        "dragog", "dragoga", "dragome", "dragim", "fra", "don", "otac", "oca", "ocu", "ocem",
    ];
    #[rustfmt::skip]
    const GREETINGS: &[&str] = &[
        "bok", "hej", "ej", "zdravo", "hvala", "bravo", "ćao", "čuj", "halo", "pozdrav", "jutro", "veče", "večer",
    ];
    #[rustfmt::skip]
    const TO_HIM: &[&str] = &[
        "o", "po", "prema", "k", "ka", "pri", "hvala", "zahvali", "odgovori", "odgovorite", "proslijedi", "prosledi",
        "čestitaj", "čestitajte", "pošalji", "pomozi", "javi", "reci", "kaži", "piši", "napiši", "dragom",
    ];
    let name = &spelling[i];
    let previous = i.checked_sub(1).map(|at| &spelling[at]);
    let is = |list: &[&str]| previous.is_some_and(|w| is_one_of(w, list));
    let wished = i >= 2
        && ((is(&["dan"]) && eq(&spelling[i - 2], "dobar"))
            || (is(&["rođendan"]) && is_one_of(&spelling[i - 2], &["sretan", "srećan"])));
    let surname = spelling.get(i + 1).is_some_and(|w| ends_with_any(w, &["ića", "iću", "ićem"]));
    surname
        || is(BEFORE_HIM)
        || previous.is_some_and(|w| TITLES.iter().any(|&title| starts_with(w, title)))
        || (is_one_of(name, &["danijele", "mateju"]) && (spelling.len() == 1 || is(GREETINGS) || wished))
        || (is_one_of(name, &["danijela", "mateja"]) && his_genitive(words, spelling, i))
        || (is_one_of(name, &["danijelu", "mateju"]) && is(TO_HIM))
}

/// Danijela, Mateja the genitive and accusative of the man (the maintainer,
/// 23 December 2026: Zaljubila sam se u Danijela, Pozdravljam moga brata
/// Danijela), where the woman's would be Danijele, Danijelu:
/// - after a preposition, an adjective or a noun of that case (za Danijela,
///   malog Danijela, prijatelja Danijela);
/// - after a verb with whom it does, which has another subject by its form
///   (Volim Danijela, Upoznao sam Danijela, Vole Danijela, Nazovi Danijela) or
///   before it (Ana voli Danijela), and no other object (Volim te Danijela);
///   before such a verb (Danijela sam upoznao);
/// - with "nema" and "nije bilo";
/// - after "i" and another name of that case (u Marka i Danijela).
///
/// Zove Danijela and Nazvala je Danijela are as well the woman's, and hers.
fn his_genitive(words: &[Word], spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of the beginnings of words
    const WITH_WHOM: &[&str] = &[
        "vol", "zavol", "pozdrav", "pozna", "upozna", "vid", "zov", "nazov", "nazva", "pozov", "pozva", "zva", "ček",
        "dočeka", "traž", "sluša", "gleda", "ugleda", "srel", "sreo", "srest", "sreta", "susre", "mrz", "ljubi",
        "poljub", "zagrl", "pita", "upita", "posjet", "poset", "pobijed", "pobjed", "pobed", "obožava", "razumij",
        "razume", "razumje", "prati", "hvali", "pohvali", "ostavi", "ostavlj", "prevari", "vara", "dove", "treba", "nađ",
        "našao", "našl", "pronađ", "pronaš", "spomen", "spominj", "čuj", "čul", "čuo", "čuti", "podrž", "zamoli",
        "moli", "probudi", "blokira", "kontaktira", "poštuj", "cijeni", "ceni", "spasi", "znam", "znaš", "znat", "znao", "naći",
        "pronaći",
    ];
    // Verbs with "se" and the genitive
    const OF_WHOM: &[&str] =
        &["sjeć", "seća", "sjeća", "sjeti", "seti", "boj", "plaš", "srami", "stid", "odrek", "riješi", "reši"];
    #[rustfmt::skip] // rows of words
    const COMMANDS: &[&str] = &[
        "pozdravi", "pozdravite", "nazovi", "nazovite", "pozovi", "pozovite", "zovi", "zovite", "pitaj", "pitajte",
        "dovedi", "dovedite", "upoznaj", "upoznajte", "zagrli", "poljubi", "posjeti", "poseti", "probudi", "nađi",
        "pronađi", "kontaktiraj", "blokiraj",
    ];
    #[rustfmt::skip]
    const I_OR_YOU: &[&str] = &[
        "sam", "nisam", "si", "nisi", "smo", "nismo", "ste", "niste", "ću", "neću", "ćeš", "nećeš", "ćemo", "nećemo",
        "ćete", "nećete", "bih", "bismo", "mogu", "hoću",
    ];
    #[rustfmt::skip]
    const BETWEEN: &[&str] = &[
        "sam", "si", "smo", "ste", "je", "su", "ću", "ćeš", "će", "ćemo", "ćete", "bih", "bi", "bismo", "li", "ne",
        "nije", "neće", "nisu", "jučer", "juče", "danas", "sinoć", "jutros", "večeras", "sutra", "opet", "jako", "puno",
        "još", "već", "samo", "stvarno", "često", "uvijek", "uvek",
    ];
    const OTHER_OBJECTS: &[&str] =
        &["te", "ti", "vas", "vam", "ga", "ju", "ih", "mu", "joj", "me", "mi", "nas", "nam", "im"];
    #[rustfmt::skip]
    const SUBJECTS: &[&str] = &[
        "on", "ona", "tko", "ko", "netko", "neko", "nitko", "niko", "svatko", "svako", "koji", "koja", "mama", "tata",
        "majka", "otac", "sestra", "brat", "baka", "djed", "deda", "žena", "muž", "prijatelj", "prijateljica", "kolega",
        "kolegica", "koleginica", "djevojka", "devojka", "dečko", "policija", "trener", "šef", "šefica",
    ];
    // A capital at the head that is no name
    #[rustfmt::skip]
    const NO_SUBJECT: &[&str] = &[
        "sada", "sad", "tada", "tad", "onda", "zatim", "kada", "kad", "napokon", "konačno", "ponovno", "ponovo", "nekad",
        "nekada", "upravo", "maloprije", "malopre", "poslije", "posle", "kasnije", "prvo", "možda", "evo", "eto", "koga",
        "što", "šta", "njega", "mene", "tebe", "njih", "kako", "gdje", "gde", "zašto", "rado", "stalno", "tamo", "ovdje",
        "ovde", "odavde", "nikad", "nikada", "zadnja", "prva", "druga",
    ];
    #[rustfmt::skip]
    const MEN: &[&str] = &[
        "muža", "prijatelja", "druga", "dečka", "kolegu", "strica", "ujaka", "djeda", "dedu", "tatu", "rođaka", "unuka",
        "nećaka", "šefa", "trenera", "pjevača", "pevača", "glumca", "doktora", "profesora", "direktora", "predsjednika",
        "predsednika", "ministra", "učitelja", "župnika", "svećenika", "sveštenika", "vozača", "igrača", "dirigenta",
        "redatelja", "reditelja", "pisca", "slikara", "skladatelja", "fotografa", "momka", "dječaka", "dečaka",
    ];
    // These are the woman's too (susjeda Danijela), but not after "našeg"
    const MEN_OR_WOMEN: &[&str] = &["susjeda", "suseda", "kuma", "pacijenta", "klijenta", "čovjeka", "čoveka"];
    // Genitives in -og, -eg that are no adjectives
    #[rustfmt::skip]
    const NO_ADJECTIVES: &[&str] = &[
        "zbog", "toga", "ovoga", "onoga", "njega", "koga", "čega", "svega", "ničega", "nečega", "nikoga", "nekoga",
        "bog", "blog", "razlog", "prijedlog", "predlog", "prilog", "nalog", "dijalog", "katalog", "snijeg", "sneg",
        "brijeg", "breg", "stoga", "nego", "tog", "razloga", "prijedloga", "predloga", "priloga", "naloga", "dijaloga",
        "kataloga", "bloga", "boga", "snijega", "snega", "brijega", "brega", "noga", "uloga", "podloga", "kolega",
    ];
    const OPENERS: &[&str] =
        &["da", "kad", "kada", "jer", "ako", "dok", "što", "šta", "kako", "i", "a", "ali", "pa", "te"];
    let at = |k: usize| spelling.get(k);
    let is = |w: Option<&Vec<char>>, list: &[&str]| w.is_some_and(|w| is_one_of(w, list));
    let begins = |w: &Vec<char>, list: &[&str]| list.iter().any(|&beginning| starts_with(w, beginning));
    let mine = |w: &Vec<char>| ends_with_any(w, &["m", "š", "mo", "ate", "ite", "ete"]);
    let previous = i.checked_sub(1).and_then(at);
    let adjective = |w: Option<&Vec<char>>| {
        w.is_some_and(|w| ends_with_any(w, &["og", "eg", "oga", "ega"]) && !is_one_of(w, NO_ADJECTIVES))
    };
    // Nema Danijela, Nije bilo Danijela; Danijela nema doma, Danijela nije bilo
    let missing = is(previous, &["nema", "bilo"])
        || (is(at(i + 1), &["nema"])
            && (i + 2 == spelling.len()
                || (i + 3 == spelling.len()
                    && is(at(i + 2), &["doma", "kući", "danas", "ovdje", "ovde", "nigdje", "nigde", "više"]))))
        || (is(previous, &["više"]) && i >= 2 && is(at(i - 2), &["nema"]))
        || (is(at(i + 1), &["nije"]) && is(at(i + 2), &["bilo"]));
    // Danijela sam upoznao, Danijela ne volim, Danijela poznajem
    let before_the_verb = (is(at(i + 1), &["sam", "smo", "nisam", "nismo"])
        && (i + 2..=i + 4).any(|k| at(k).is_some_and(|w| begins(w, WITH_WHOM))))
        || at(if is(at(i + 1), &["ne"]) { i + 2 } else { i + 1 }).is_some_and(|w| begins(w, WITH_WHOM) && mine(w));
    if is(previous, QUEUE_PREPOSITIONS)
        || adjective(previous)
        || is(previous, MEN)
        || (is(previous, MEN_OR_WOMEN) && i >= 2 && adjective(at(i - 2)))
        || missing
        || before_the_verb
    {
        return true;
    }
    // Upoznao sam Marka i Danijela, but Idem u Rijeku i Danijela ide sa mnom
    if is(previous, &["i", "ili"]) {
        return i >= 3
            && words[i - 2].capitalized
            && ends_with_any(&spelling[i - 2], &["a", "u", "e"])
            && at(i + 1).is_none_or(|w| is_one_of(w, QUEUE_PREPOSITIONS))
            && his_genitive(words, spelling, i - 2);
    }
    let start = (0..i).rev().find(|&k| is_one_of(&spelling[k], OPENERS)).map_or(0, |k| k + 1);
    let genitive_se = spelling[start..i].iter().any(|w| eq(w, "se"));
    let Some(verb) = (start..i).rev().find(|&k| !is_one_of(&spelling[k], BETWEEN) && !eq(&spelling[k], "se")) else {
        return false;
    };
    let does = &spelling[verb];
    // A man's or a thing's deed, whatever it is: Kralj je bacio Danijela u jamu
    let his_deed = ends_with_any(does, &["ao", "io", "eo", "uo"])
        && !is_one_of(does, &["kao", "posao", "dio", "deo", "bio", "postao", "studio", "radio", "video", "audio"])
        && spelling[start..i].iter().any(|w| is_one_of(w, &["je", "sam", "si", "nije", "nisam", "nisi"]))
        && !spelling[start..i].iter().any(|w| is_one_of(w, OTHER_OBJECTS) || eq(w, "se"));
    if his_deed {
        return true;
    }
    if !begins(does, if genitive_se { OF_WHOM } else { WITH_WHOM })
        || spelling[start..i].iter().any(|w| is_one_of(w, OTHER_OBJECTS))
    {
        return false;
    }
    let subject = (start..verb).rev().find(|&k| !is_one_of(&spelling[k], BETWEEN)).is_some_and(|k| {
        is_one_of(&spelling[k], SUBJECTS)
            || (words[k].capitalized
                && !is_one_of(&spelling[k], NO_SUBJECT)
                && !ends_with_any(&spelling[k], &["u", "sno", "lno", "vno", "tno", "rno", "čno", "dno"]))
    });
    let plural = is_one_of(does, &["vole", "traže", "prate", "mrze", "vide", "hvale"])
        || (ends_with_any(does, &["u", "ali", "ili", "eli", "šli"]) && !is_one_of(does, &["hvali", "pohvali"]));
    mine(does)
        || plural
        || subject
        || is_one_of(does, COMMANDS)
        || ends_with_any(does, &["ao", "io", "eo", "uo"])
        || spelling[start..i].iter().any(|w| is_one_of(w, I_OR_YOU))
        || (verb > start && mine(&spelling[verb - 1]))
}
/// The readings the third accent queue of 23 December 2026 tells apart by the
/// clause (ISSUES.md I-86; docs/formant.md, "The third accent queue, 23
/// December 2026"); `process()` calls them last.
fn readings_of_the_third_queue_of_2026_12_23(words: &mut [Word], spelling: &[Vec<char>]) {
    for i in 0..words.len() {
        if given(&words[i]) {
            continue;
        }
        let previous = i.checked_sub(1).map(|k| &spelling[k]);
        let after = |list: &[&str]| previous.is_some_and(|w| is_one_of(w, list));
        // The stressed syllable, its tone and whether it is long, where the
        // clause has another word than the lexicon's
        let reading = match &spelling[i] {
            // krȉla beside kríla, zátvori beside zatvòri
            w if is_one_of(w, &["krila", "krilo"]) => hid_not_wings(spelling, i).then_some((0, Accent::Falling, false)),
            w if is_one_of(w, &["zatvori", "zatvore"]) => prisons(spelling, i).then_some((0, Accent::Rising, true)),
            // the sheet or newspaper lȋst beside the list lȉsta
            w if is_one_of(w, &["lista", "listu", "listom"]) => sheet_of_paper(spelling, i).map(|tone| (0, tone, true)),
            // u bráku, na trećem kátu
            w if is_one_of(w, &["braku", "katu"]) => {
                let cue = before_modifiers(spelling, i, |w| ends_with_any(w, &["om", "em"]));
                cue.checked_sub(1).is_some_and(|k| is_one_of(&spelling[k], &["u", "na", "o", "po", "pri"])).then_some((
                    0,
                    Accent::Rising,
                    true,
                ))
            }
            // Dopùstimo im da odu, "let us", beside the present dòpustimo
            w if eq(w, "dopustimo") => {
                let heads = i == 0
                    || (i == 1
                        && is_one_of(
                            &spelling[0],
                            &["ne", "samo", "i", "pa", "a", "hajde", "ajde", "daj", "sad", "sada"],
                        ));
                (heads && spelling.len() > 1).then_some((1, Accent::Rising, false))
            }
            // ako mi dòpustite beside the command dopùstite, ako dòpusti
            w if eq(w, "dopustite") => allows(spelling, i).then_some((0, Accent::Rising, false)),
            w if eq(w, "dopusti") => (words[i].stress == Some(0)).then_some((0, Accent::Rising, false)),
            // Káta the name, with a capital letter, not the genitive of kat
            w if eq(w, "kata") => (words[i].capitalized && !words[i].all_caps).then_some((0, Accent::Rising, true)),
            // "o osuđenici", "mladoj osuđenici", the woman's; else the men
            w if is_one_of(w, &["osuđenici", "zatvorenici"]) => {
                (after(&["o", "po", "pri", "prema", "k", "ka", "na", "u", "je", "pomozi"])
                    || spelling.get(i + 1).is_some_and(|w| eq(w, "je"))
                    || previous.is_some_and(|w| ends_with(w, "oj")))
                .then_some((2, Accent::Rising, false))
            }
            // sȉnuti: Tada mu sinu ideja, Kad sine sunce; else sȋn
            w if eq(w, "sinu") => (after(&["mi", "ti", "mu", "joj", "nam", "vam", "im"])
                || spelling.get(i + 1).is_some_and(|w| is_one_of(w, &["ideja", "misao", "munja", "nada"])))
            .then_some((0, Accent::Falling, false)),
            w if eq(w, "sine") => spelling
                .get(i + 1)
                .is_some_and(|w| is_one_of(w, &["sunce", "ideja", "misao", "munja", "nada", "iskra"]))
                .then_some((0, Accent::Falling, false)),
            // The genitive plural žénā, budálā, svjedókā (Školski rječnik)
            w if is_one_of(w, &["žena", "budala", "svjedoka", "svedoka"]) => {
                let several = after(COUNTING_NUMBERS)
                    || after(&[
                        "koliko", "nekoliko", "toliko", "puno", "mnogo", "malo", "više", "manje", "dosta", "previše",
                        "premalo", "stotinu", "tisuću", "broj", "broja", "većina", "većine", "većinu", "skupina",
                        "skupine", "skupinu", "grupa", "grupe", "grupu", "udruga", "udruge", "desetak", "stotine",
                        "tisuće", "gomila", "gomilu", "hrpa", "hrpu", "hrpom", "posto", "odsto", "hiljadu", "hiljade",
                        "desetine", "tisuća", "hiljada", "milijun", "milijuna", "milion", "miliona", "udruženje", "udruženja", "vlasništvu", "mreža",
                    ])
                    // zaštita svjedóka, of witnesses in general
                    || (is_one_of(w, &["svjedoka", "svedoka"]) && after(&["zaštita", "zaštite", "zaštiti", "zaštitu", "zaštitom"]))
                    // bez žena: one woman is žene there; bez svjedoka is one or more
                    || (!is_one_of(w, &["svjedoka", "svedoka"]) && after(&["bez", "od", "kod", "između", "protiv", "zbog", "oko", "iz"]))
                    || previous.is_some_and(|w| w.len() > 2 && ends_with(w, "ih") && !eq(w, "njih"));
                several.then_some((usize::from(!eq(w, "žena")), Accent::Rising, true))
            }
            _ => None,
        };
        if let Some((nucleus, accent, long)) = reading {
            let word = &mut words[i];
            word.shorten();
            word.stress = Some(nucleus);
            word.accent = accent;
            word.set_long(nucleus, long);
        }
    }
}

/// dopustite at `i` is the present, "if you allow": after the word that opens
/// its clause, with nothing but clitics, a pronoun or "ne" between (ako mi
/// dopustite, da to ne dopustite), or before "li". Else it is the command.
fn allows(spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // rows of words
    const OPENS: &[&str] = &[
        "ako", "ukoliko", "šta", "kad", "kada", "da", "dok", "čim", "što", "koji", "koje", "koju", "kojima", "kojem",
        "kojoj", "kome", "jer", "zašto", "kako", "možete", "li",
    ];
    #[rustfmt::skip]
    const BETWEEN: &[&str] = &[
        "mi", "nam", "mu", "joj", "im", "to", "ga", "ju", "je", "ih", "se", "si", "ne", "vi", "meni", "nama", "njemu",
        "njoj", "njima", "sami", "ikad", "ikada", "nikome", "nikomu", "ikome",
    ];
    spelling.get(i + 1).is_some_and(|w| eq(w, "li"))
        || spelling[..i].iter().rev().find(|w| !is_one_of(w, BETWEEN)).is_some_and(|w| is_one_of(w, OPENS))
}

/// krila and krilo of kriti, krȉla (HJP), beside the wings, krílo (the queue):
/// - with an auxiliary before it that no other participle has (Ana je krila
///   istinu, Zašto je majka krila istinu, but Dobio je krila), or after it at
///   the head of the clause (Krila mu je istinu, but Vrh krila je oštećen);
/// - with a "se" that is no other verb's (Dugo se krila u podrumu, but Šire
///   se krila, Krila se otvaraju);
/// - after "i" and what else she did (Sjedila je u kutu i krila suze).
///
/// krilo is hid only after a neuter subject (Vodstvo je krilo podatke).
fn hid_not_wings(spelling: &[Vec<char>], i: usize) -> bool {
    const AUXILIARY: &[&str] = &["je", "sam", "si", "bi", "bih", "nije", "nisam", "nisi", "jesi", "jesam"];
    const CLITICS: &[&str] =
        &["mi", "ti", "mu", "joj", "nam", "vam", "im", "me", "te", "ga", "ju", "nas", "vas", "ih", "li"];
    // Where another sentence begins
    #[rustfmt::skip] // rows of words
    const LINKS: &[&str] = &[
        "da", "što", "šta", "gde", "kako", "jer", "koja", "koju", "koje", "koji", "kojeg", "kojoj", "kojem", "gdje",
        "kad", "kada", "ako", "dok", "ali", "a", "zašto", "iako", "čim",
    ];
    // Words that end like a participle: the commonest of hr500k
    #[rustfmt::skip]
    const NO_PARTICIPLE: &[&str] = &[
        "kao", "ili", "ali", "vrlo", "malo", "dio", "deo", "beli", "bela", "bele", "belo", "celi", "cela", "cele",
        "celo", "ceo", "telo", "tela", "delo", "dela", "dijela", "odelo", "svetlo", "svetla", "vrelo", "ždrela", "ždrijela", "cijeli",
        "cijele", "cijela", "cijelo", "cio", "bijeli", "bijela", "bijele", "bijelo", "mala", "male", "mali", "zla",
        "zlo", "zle", "topla", "tople", "toplo", "vesela", "gola", "debela", "nagla", "naglo", "posle", "poslije",
        "dakle", "odatle", "dokle", "ostali", "ostale", "prošle", "obli", "škola", "škole", "školi", "vila", "sila",
        "sile", "hvala", "budala", "skala", "šala", "šale", "magla", "magle", "pčela", "ptičica", "svila", "strijela",
        "stijela", "grla", "žila", "kola", "kula", "kontrola", "kontrole", "misao", "zamisao", "posao", "pakao",
        "tijelo", "tijela", "djelo", "djela", "selo", "sela", "odijelo", "staklo", "stakla", "svjetlo", "svjetla",
        "čelo", "grlo", "ogledalo", "zrcalo", "vozilo", "vozila", "računalo", "računala", "pravilo", "pravila", "radio",
        "video", "studio", "kabela", "stabla", "stablo", "debla", "tla", "tlo", "obala", "obale", "obali", "pola",
        "žao", "veoma", "pomalo", "uokolo", "zamalo", "solo", "kolo", "stado", "dozvola", "uprizorila", "krila",
        "krilo", "karla", "paula", "danijela", "gabrijela", "nikola", "angela", "anđela", "mihaela", "rafaela",
        "emanuela", "manuela", "izabela", "pamela", "marcela", "stela", "nela", "ela", "bela", "adela", "mirela",
        "marijela", "kamila", "ursula", "šejla", "lejla", "leila", "sibila", "dalila", "mila", "fabiola", "viola",
        "carla", "sanela", "radmila", "ljubomila", "ivanela", "ornela", "fidela", "graciela", "estela", "pavao",
        "mario", "silvio", "fabio", "vlasteli", "doli", "dolje", "ako", "barili", "tvrtkali", "okolo", "nimalo",
        "kamoli", "neveselo", "veselo", "voli", "misli", "moli", "dijeli", "želi", "žali", "hvali", "boli", "vesele",
        "zmija", "zjala", "daniela", "fabijela", "uršula", "kapela",
    ];
    // What wings do, or is done with them
    #[rustfmt::skip]
    const OF_WINGS: &[&str] = &[
        "su", "nisu", "šire", "lome", "vide", "tope", "skupe", "sklope", "mogu", "moraju", "miču", "suše", "tresu",
        "vidi", "otvara", "zatvara", "lomi", "savija", "kreće", "miče", "peku", "prže", "kuhaju", "raširi", "rašire",
        "otvori", "otvore", "vrte", "dižu", "spuste", "podignu", "pomiču", "pojave", "zovu", "nalaze", "stave",
        "stavljaju", "ispeku", "koriste", "režu", "serviraju", "jedu", "prodaju", "zaledi", "zalede", "gradi", "grade",
        "renovira", "čuju", "drže",
    ];
    // Made, eaten, got: Kupila je batake i krila
    #[rustfmt::skip]
    const HER_WINGS: &[&str] = &[
        "kupila", "pojela", "donela", "videla", "volela", "jela", "naručila", "ispekla", "ispržila", "skuhala",
        "donijela", "imala", "raširila", "širila", "dobila", "vidjela", "nacrtala", "sklopila", "uzela", "voljela",
        "stavila", "izgubila", "dala", "oštetila", "slikala", "naslikala", "crtala", "pripremila", "marinirala",
        "začinila",
    ];
    // Before the wings: their measure and parts, and what has them
    #[rustfmt::skip]
    const OF_THE_WINGS: &[&str] = &[
        "raspon", "vrh", "par", "dio", "pola", "porcija", "kilogram", "kilo", "kila", "širina", "površina", "rub",
        "oblik", "profil", "dva", "tri", "četiri", "oba", "nekoliko", "mnogo", "puno", "bijela", "crna", "velika",
        "mala", "duga", "lijeva", "desna", "leva", "nova", "njegova", "njena", "njihova", "slomljena", "raširena",
        "skupljena", "pileća", "anđeoska", "udarna", "ova", "ta", "druga", "bilo", "tamo", "pečena", "pohana", "pržena",
        "leptirova",
    ];
    // Verbs of others before "se": Šire se krila
    let start = (0..i).rev().find(|&k| is_one_of(&spelling[k], LINKS)).map_or(0, |k| k + 1);
    let end = (i + 1..spelling.len()).find(|&k| is_one_of(&spelling[k], LINKS)).unwrap_or(spelling.len());
    let is = |k: usize, list: &[&str]| k < end && is_one_of(&spelling[k], list);
    let wing = eq(&spelling[i], "krilo");
    let preposition = |k: usize| is_one_of(&spelling[k], QUEUE_PREPOSITIONS);
    let participle = |k: usize| {
        let w = &spelling[k];
        k != i
            && ends_with_any(w, &["la", "lo", "li", "le", "ao", "io", "eo", "uo"])
            && w.len() > 2
            && !is_one_of(w, NO_PARTICIPLE)
            // a noun after its preposition: iza stabla, u selo
            && !(k > 0 && preposition(k - 1))
            // another sentence's: Tajna koju je krila izašla je na vidjelo
            && !(k > i && is(k + 1, AUXILIARY))
    };
    let wings_do = |k: usize| is(k, OF_WINGS) || ends_with_any(&spelling[k], &["aju", "uju"]);
    let conjunction = |k: usize| is_one_of(&spelling[k], &["i", "pa", "te", "ni", "niti"]);
    // Another participle in the clause that "i" does not join to this one
    let another = (start..end).any(|k| participle(k) && !(k > i + 1 && conjunction(k - 1)));
    if i > start && preposition(i - 1) {
        return false;
    }
    // What is hid, and no wings
    #[rustfmt::skip]
    const HIDDEN: &[&str] = &[
        "istinu", "tajnu", "tajne", "osmeh", "nameru", "namjeru", "namere", "greške", "osećanja", "osjećanja", "suze", "lice", "bolest",
        "strah", "tugu", "radost", "sreću", "osjećaje", "dugove", "gubitke", "dokaze", "podatke", "tragove", "osmijeh",
        "ljubav", "trudnoću", "namjere", "pogreške",
    ];
    if spelling.get(i + 1).is_some_and(|w| is_one_of(w, HIDDEN) || starts_with(w, "svoj")) {
        return true;
    }
    let se = |k: usize| eq(&spelling[k], "se");
    if wing {
        // Sunce se krilo iza oblaka, U škrinji se krilo blago; but Gradi se
        // krilo, Slomilo se krilo
        if let Some(k) = (start..i).rev().find(|&k| se(k)) {
            let verb = |k: usize| {
                wings_do(k)
                    || (ends_with_any(&spelling[k], &["i", "a"])
                        && !is_one_of(
                            &spelling[k],
                            &["godinama", "danima", "tjednima", "mjesecima", "nikada", "sada", "tada"],
                        )
                        && !(start.max(k.saturating_sub(2))..k).any(preposition)
                        && !preposition(k))
            };
            let subject = if k > start {
                !verb(k - 1)
            } else {
                k > 0 && is_one_of(&spelling[k - 1], &["što", "šta", "gdje", "gde", "koje"])
            };
            return subject && !(k + 1..i).any(verb) && !another && !is(i + 1, OF_WINGS);
        }
        // Vodstvo kluba je krilo dugove: a neuter subject, its auxiliary and
        // what stands between; but Lijevo je krilo slomljeno
        #[rustfmt::skip]
        const BETWEEN: &[&str] = &[
            "dugo", "uvijek", "nikad", "nikada", "stalno", "samo", "dobro", "godinama", "još", "često", "nešto",
        ];
        let Some(k) = (0..i).rev().find(|&k| !is_one_of(&spelling[k], BETWEEN)) else {
            return false;
        };
        #[rustfmt::skip]
        const SUBJECTS: &[&str] = &[
            "dijete", "što", "koje", "selo", "dete", "šta", "preduzeće", "veće", "more", "jezero", "poduzeće", "vijeće",
            "nebo", "osoblje", "mače", "sunce", "lice",
        ];
        return is_one_of(&spelling[k], &["je", "nije", "bi"])
            && !another
            && (i + 1 < spelling.len() || eq(&spelling[i - 1], "nešto"))
            && spelling[..k]
                .iter()
                .any(|w| is_one_of(w, SUBJECTS) || (w.len() > 5 && ends_with_any(w, &["stvo", "štvo"])));
    }
    let governed = i > start
        && (is(i - 1, OF_THE_WINGS)
            || is(i - 1, COUNTING_NUMBERS)
            || (spelling[i - 1].len() > 3 && ends_with(&spelling[i - 1], "ih"))
            || spelling[..i].iter().any(|w| eq(w, "koliko")));
    // What she did besides: Sjedila je u kutu i krila suze, Bojala se i krila
    if i > start + 1 && eq(&spelling[i - 1], "i") {
        if is(i + 1, &["su", "nisu"]) || (i + 1..end).any(|k| participle(k) && !conjunction(k - 1)) {
            return false;
        }
        if is(i + 1, &["je"]) {
            return true;
        }
        let Some(did) = (start..i - 1).rev().find(|&k| participle(k) && ends_with(&spelling[k], "la")) else {
            return false;
        };
        // Lagala mi je i krila: the participle and its clitics alone
        let only = (did + 1..i - 1).all(|k| is(k, CLITICS) || is(k, AUXILIARY));
        return !is(did, HER_WINGS)
            && (i + 1 < spelling.len() || (start..i).any(se))
            && (only || !is(i - 2, AUXILIARY));
    }
    // Dugo se krila, U šumi se godinama krila zvijer
    if let Some(k) = (start..i).rev().find(|&k| se(k)) {
        #[rustfmt::skip]
        const NO_VERBS: &[&str] = &[
            "gdje", "gde", "dalje", "ovde", "onde", "nigde", "negde", "vreme", "mesece", "dulje", "duže", "prije",
            "poslije", "ovdje", "ondje", "nigdje", "negdje", "vrijeme", "godine", "dane", "mjesece", "tu", "kući",
            "dobro", "ne", "nije", "sve", "cijele", "one", "te",
        ];
        let verb = |k: usize| {
            wings_do(k)
                || (ends_with_any(&spelling[k], &["e", "u"])
                    && !is_one_of(&spelling[k], NO_VERBS)
                    && !preposition(k)
                    && !(start.max(k.saturating_sub(2))..k).any(preposition))
        };
        let children = spelling[start..i].iter().any(|w| eq(w, "djeca"));
        let plural = (start..end).any(|k| is(k, &["su", "nisu"]));
        // "da se krila otvore": the verb of the wings follows them
        let theirs =
            is(i + 1, OF_WINGS) || (i + 1 < end && ends_with_any(&spelling[i + 1], &["aju", "uju", "ore", "ale"]));
        let others = (k > start && verb(k - 1)) || (k + 1..i).any(verb);
        return children || !(plural || others || theirs || another || governed);
    }
    // Krila se iza vrata, Krila se tjednima; Krila se stave u pećnicu
    if i + 1 < end && se(i + 1) {
        let opens = i == start || (i == start + 1 && !ends_with(&spelling[start], "a"));
        #[rustfmt::skip]
        const WHERE_OR_WHEN: &[&str] = &[
            "tamo", "ondje", "ovdje", "ovde", "onde", "negde", "nedeljama", "nedjeljama", "negdje", "dugo", "danima", "tjednima",
            "mjesecima", "godinama", "satima", "i", "cijelo", "cijelu", "cijeli", "uvijek", "stalno", "je", "vješto",
            "kao",
        ];
        let hides = i + 2 >= end || preposition(i + 2) || is(i + 2, WHERE_OR_WHEN);
        return hides && (opens || eq(&spelling[i - 1], "ona")) && !another && !(i + 2..end).any(wings_do);
    }
    // Zašto je majka krila istinu, Nikad nisam ništa krila
    if (start.saturating_sub(1)..i).any(|k| is_one_of(&spelling[k], AUXILIARY)) {
        return !another && !governed && !(i + 1..end).any(|k| is(k, &["su", "nisu"]));
    }
    // Krila je istinu, Krila mu ga je; but Krila je teško nacrtati
    let opens = (start..i).all(|k| is_one_of(&spelling[k], &["i", "a", "ali", "pa", "možda", "samo"]));
    let helped =
        (i + 1..end).find(|&k| !is_one_of(&spelling[k], CLITICS)).filter(|&k| is_one_of(&spelling[k], AUXILIARY));
    #[rustfmt::skip]
    const OF_A_TASK: &[&str] = &[
        "teško", "lako", "moguće", "nemoguće", "potrebno", "važno", "najbolje", "lakše", "teže", "bilo", "najlakše",
        "dobro", "bolje", "poželjno", "najteže", "dovoljno",
    ];
    // Krila ga u podrumu
    let whom = is(i + 1, &["ga", "ju", "ih", "me", "te", "nas", "vas"]);
    opens && !another && (whom || helped.is_some_and(|k| !is(k + 1, OF_A_TASK)))
}

/// zatvori and zatvore, the prisons, zátvori (the queue; Školski rječnik),
/// where the clause shows them; else the command and the present of zatvoriti
/// (Zatvori prozor, da se zatvore vrata), the commoner words:
/// - beside what is said of several (Zatvori su puni, Zatvori u Hrvatskoj su
///   puni, Gdje su zatvori);
/// - after a word that agrees (hrvatski zatvori, nove zatvore);
/// - after a preposition (u zatvore), what is built or filled, or an
///   auxiliary (Posjetili smo zatvore);
/// - beside another place of the kind (logori i zatvori).
fn prisons(spelling: &[Vec<char>], i: usize) -> bool {
    #[rustfmt::skip] // the beginnings of adjectives and determiners
    const KINDS: &[&str] = &[
        "ov", "takv", "brojn", "nov", "star", "hrvatsk", "srpsk", "bosansk", "slovensk", "američk", "rusk", "tursk",
        "europsk", "evropsk", "balkansk", "državn", "gradsk", "žensk", "mušk", "tajn", "pun", "prepun", "pretrpan",
        "istražn", "zloglasn", "hercegovačk", "zapadn", "istočn", "privatn", "vojn", "najgor",
    ];
    #[rustfmt::skip]
    const BUILT: &[&str] = &[
        "gradi", "grade", "gradili", "graditi", "izgraditi", "izgradili", "pune", "puniti", "posjećuje", "obilazi",
        "su", "smo", "ste", "sam", "si", "imamo", "posećuje", "nemamo", "imaju", "nemaju",
    ];
    let plural = eq(&spelling[i], "zatvori");
    let (ending, places): (&str, &[&str]) = if plural {
        ("i", &["logori", "kaznionice", "popravilišta", "ludnice"])
    } else {
        ("e", &["logore", "kaznionice", "popravilišta", "ludnice", "sudove"])
    };
    let agrees = |w: &Vec<char>| {
        KINDS.iter().any(|&stem| starts_with(w, stem) && w.len() == stem.chars().count() + 1 && ends_with(w, ending))
    };
    let previous = i.checked_sub(1).map(|k| &spelling[k]);
    let is = |k: usize, list: &[&str]| spelling.get(k).is_some_and(|w| is_one_of(w, list));
    let joined = |link: usize, place: usize| is(link, &["i", "ili"]) && is(place, places);
    if previous.is_some_and(agrees) || (i >= 2 && joined(i - 1, i - 2)) || joined(i + 1, i + 2) {
        return true;
    }
    if !plural {
        // Vlada je izgradila zatvore, kroz mnoge zatvore
        let made =
            previous.is_some_and(|w| {
                ends_with_any(w, &["la", "li", "ao", "io"])
                    && !is_one_of(w, &["ili", "ali", "li", "dali", "posao", "kao", "bili"])
            }) && spelling[..i - 1].iter().any(|w| is_one_of(w, &["je", "su", "smo", "sam", "ste", "nisu", "nije"]));
        let through = i >= 2 && is(i - 2, &["u", "kroz"]) && is(i - 1, &["mnoge", "neke", "naše", "sve", "razne"]);
        return made || through || previous.is_some_and(|w| is_one_of(w, &["u", "za", "kroz"]) || is_one_of(w, BUILT));
    }
    // Zatvori u Hrvatskoj su puni; not Zatvori na stolu knjige koje su
    let stop =
        (i + 1..spelling.len().min(i + 6)).find(|&k| is(k, &["koji", "koje", "koja", "što", "da", "jer", "ako"]));
    previous.is_some_and(|w| is_one_of(w, &["svi", "su"]))
        || (i >= 2 && is(i - 1, &["li"]) && is(i - 2, &["jesu", "nisu"]))
        || is(i + 1, &["su", "nisu", "postaju", "imaju", "nemaju", "moraju", "bi"])
        || (is(i + 1, &["će", "neće"]) && !is(i + 2, &["se"]))
        || (is(i + 1, &["se"]) && is(i + 2, &["grade", "pune"]))
        || (is(i + 1, &["u", "na", "diljem", "širom"])
            && (i + 2..stop.unwrap_or(spelling.len().min(i + 6))).any(|k| is(k, &["su", "nisu"])))
}

/// lista, listu and listom of lȋst, the sheet or the newspaper (the queue;
/// Školski rječnik lȋst, lȋsta, L lístu), where the grammar of the clause
/// shows it; else they are the list, lȉsta. The tone, or none for the list:
/// - lista is a genitive: after a preposition of it (iz lista), a modifier in
///   it (Jutarnjeg lista), a number or "dva" (pet lista), an editor or a part
///   (urednik lista, na dnu lista). The genitive plural of the list is lȋstā,
///   read alike (kandidacijskih lista);
/// - listu is a dative or locative after a modifier in -om, -em (u Jutarnjem
///   listu), or after who told it (Kazao je listu); the list's has -oj, its
///   accusative -u;
/// - listom after one in -im (s Jutarnjim listom); the list's has -om.
fn sheet_of_paper(spelling: &[Vec<char>], i: usize) -> Option<Accent> {
    #[rustfmt::skip] // rows of words
    const GENITIVE: &[&str] = &[
        "iz", "od", "do", "s", "sa", "bez", "zbog", "nakon", "kod", "ispod", "iznad", "iza", "ispred", "pored",
        "protiv", "između", "unutar", "izvan", "preko", "osim", "umjesto", "putem", "tijekom", "poput", "uoči", "radi",
    ];
    #[rustfmt::skip]
    const COUNTING: &[&str] = &[
        "dva", "tri", "četiri", "oba", "pola", "koliko", "nekoliko", "toliko", "puno", "mnogo", "više", "manje", "broj",
        "broja", "broju", "brojem", "vrsta", "desetak", "stotinu", "dnu", "dno", "vrhu", "vrh", "kraju", "rubu", "rub",
        "sredini", "poleđini",
    ];
    // Of the paper: beginnings, but no adjective of the list (urednička lista)
    #[rustfmt::skip]
    const OF_A_PAPER: &[&str] = &[
        "urednik", "uredništv", "novinar", "dopisni", "čitatelj", "izdanj", "naslovnic", "redakcij", "nakladni",
        "vlasni", "pisanj", "osnivač", "direktor", "glasnogovorni", "nositelj", "naklad", "tiraž", "suradni",
        "reporter", "kolumnist", "poleđin", "format", "veličin", "preimenovanj", "spajanj", "upravljanj", "arhiv",
        "naslov", "početk", "informacij", "navod", "izvor",
    ];
    // No modifiers: nouns in -og, pronouns, adverbs in -om
    #[rustfmt::skip]
    const NO_MODIFIER: &[&str] = &[
        "blog", "katalog", "prilog", "nalog", "prijedlog", "razlog", "dijalog", "bog", "ih", "njih", "im", "njim",
        "toga", "čega", "njega", "svega", "koga", "nečega", "ničega", "nikoga", "nekoga", "ovoga", "onoga", "kolega",
        "tome", "tomu", "čemu", "svemu", "njemu", "nečemu", "ovome", "onome", "kome", "potom", "uglavnom", "odjednom",
        "većinom", "redom", "mahom",
    ];
    const LOCATIVE: &[&str] = &["u", "na", "o", "po", "pri"];
    // Of what a sheet is: na listu papira, prekrij listom kupusa
    let sheet = spelling
        .get(i + 1)
        .is_some_and(|w| is_one_of(w, &["papira", "papiru", "celofana", "kupusa", "salate", "kelja", "kalendara"]));
    if i == 0 {
        return (sheet && eq(&spelling[i], "listom")).then_some(Accent::Falling);
    }
    let previous = &spelling[i - 1];
    let modifies = |w: &[char], endings: &[&str]| ends_with_any(w, endings) && !is_one_of(w, NO_MODIFIER);
    if eq(&spelling[i], "lista") {
        let paper = OF_A_PAPER.iter().any(|&beginning| starts_with(previous, beginning))
            && !ends_with_any(previous, &["ska", "čka", "na"]);
        // dva lovorova lista
        let paucal =
            ends_with(previous, "a") && i >= 2 && is_one_of(&spelling[i - 2], &["dva", "tri", "četiri", "oba"]);
        let genitive = is_one_of(previous, GENITIVE)
            || is_one_of(previous, COUNTING)
            || is_one_of(previous, COUNTING_NUMBERS)
            || modifies(previous, &["og", "oga", "eg", "ega", "ih"]);
        return (paper || paucal || genitive).then_some(Accent::Falling);
    }
    if eq(&spelling[i], "listom") {
        return (sheet || modifies(previous, &["im"])).then_some(Accent::Falling);
    }
    if (sheet && is_one_of(previous, LOCATIVE))
        || (i >= 2 && is_one_of(previous, &["tome", "jednom"]) && is_one_of(&spelling[i - 2], &["u", "na"]))
    {
        return Some(Accent::Rising);
    }
    // Kazao je listu Bild
    let told = i >= 2
        && is_one_of(previous, &["je", "su", "za"])
        && is_one_of(
            &spelling[i - 2],
            &["kazao", "kazala", "rekao", "rekla", "kazala", "izjavio", "izjavila", "potvrdio", "potvrdila"],
        );
    if told {
        return Some(Accent::Falling);
    }
    let cue = before_modifiers(spelling, i, |w| modifies(w, &["om", "ome", "omu", "em", "emu"]));
    if cue == i {
        return None;
    }
    match cue.checked_sub(1).map(|k| &spelling[k]) {
        Some(w) if is_one_of(w, LOCATIVE) => Some(Accent::Rising),
        Some(w) if is_one_of(w, &["k", "ka", "prema", "unatoč"]) => Some(Accent::Falling),
        // Dao je izjavu Večernjem listu; not a noun's instrumental, not "once"
        _ => (!eq(previous, "jednom")
            && ends_with_any(
                previous,
                &["skom", "čkom", "škom", "rnjem", "vnom", "dnom", "tnom", "čnom", "ome", "omu"],
            ))
        .then_some(Accent::Falling),
    }
}

/// A word of a clause and the words around it, for the readings below.
#[derive(Clone, Copy)]
struct Around<'a> {
    spelling: &'a [Vec<char>],
    i: usize,
}

impl<'a> Around<'a> {
    /// The word `by` places on: -1 is the one before.
    fn word(self, by: isize) -> Option<&'a [char]> {
        self.i.checked_add_signed(by).and_then(|k| self.spelling.get(k)).map(Vec::as_slice)
    }

    fn is(self, by: isize, list: &[&str]) -> bool {
        self.word(by).is_some_and(|w| is_one_of(w, list))
    }

    fn ends(self, by: isize, endings: &[&str]) -> bool {
        self.word(by).is_some_and(|w| ends_with_any(w, endings))
    }

    fn begins(self, by: isize, stems: &[&str]) -> bool {
        self.word(by).is_some_and(|w| stems.iter().any(|stem| starts_with(w, stem)))
    }

    /// Whether any word of the clause begins so
    fn anywhere(self, stems: &[&str]) -> bool {
        self.spelling.iter().any(|w| stems.iter().any(|stem| starts_with(w, stem)))
    }

    /// Whether the word before is an adjective of the genitive plural or a
    /// number that takes it: toplih voda, pet nogu
    fn of_several(self) -> bool {
        (self.ends(-1, &["ih"])
            && !self.is(-1, &["ih", "njih", "mnogih", "starih", "starijih", "mladih", "mlađih", "nekih"]))
            || (self.is(-1, COUNTING_NUMBERS) && !self.is(-2, &["u"]))
            || self.is(-1, &["nekoliko", "bezbroj"])
    }

    /// Whether what stands before counts the word: pet slova, nekoliko slova, malih
    /// slova, dovoljno slova, and over a verb Koliko je slova, Puno ima slova
    fn of_a_quantity(self) -> bool {
        #[rustfmt::skip] // rows of words
        const QUANTITIES: &[&str] = &[
            "koliko", "nekoliko", "toliko", "puno", "mnogo", "više", "manje", "najviše", "najmanje", "previše",
            "premalo", "dovoljno", "nedovoljno", "dosta", "malo", "par", "pola", "bezbroj",
        ];
        const BETWEEN: &[&str] =
            &["je", "ima", "imaju", "imaš", "imam", "imate", "imamo", "još", "tu", "li", "ti", "vam", "sadrži"];
        let past = (1..=2).take_while(|&by| self.is(-by, BETWEEN)).count() as isize;
        self.of_several() || (0..=past).any(|by| self.is(-by - 1, QUANTITIES))
    }
}

/// The accent queue of 25 December 2026 (ISSUES.md I-171): spellings of two
/// words, which the words around them tell apart. The reading the voices had
/// stays wherever nothing speaks for the other one. Tried on hr500k,
/// SETimes.SR, Tatoeba's sentences and 1,800 written against the rules
/// (docs/formant.md).
fn readings_of_the_queue_of_2026_12_25(words: &mut [Word], spelling: &[Vec<char>], punct: Punctuation) {
    // The stressed syllable, its tone, and whether it is long
    const LONG_FALLING: (usize, Accent, bool) = (0, Accent::Falling, true);
    const LONG_RISING: (usize, Accent, bool) = (0, Accent::Rising, true);
    const SHORT: (usize, Accent, bool) = (0, Accent::Falling, false);
    const COMMAND: (usize, Accent, bool) = (1, Accent::Rising, true);
    let exclaimed = punct == Punctuation::Exclamation;
    for i in 0..words.len() {
        if given(&words[i]) {
            continue;
        }
        let a = Around { spelling, i };
        let is = |list: &[&str]| a.is(0, list);
        let capital = |k: usize| words.get(k).is_some_and(|word| word.capitalized && !word.all_caps);
        let name = i > 0 && capital(i);
        let opens = i == 0 && words[i].capitalized;
        let reading = if is(&["sam"]) {
            // sȃm, alone or himself, beside the auxiliary sam
            (!name && alone_not_am(a, opens)).then_some(LONG_FALLING)
        } else if is(&["samo"]) {
            by_itself(a).then_some(LONG_RISING)
        } else if is(&["te"]) {
            // tȇ žene, tȇ ljude beside the conjunction and the pronoun te
            those_of_them(a, opens).then_some(LONG_FALLING)
        } else if is(&["kod"]) {
            // kȏd, the code, beside the preposition kod
            code_not_at(a, words).then_some(LONG_FALLING)
        } else if is(&["misli"]) {
            // mȋsli, thoughts, beside mȉslī, he thinks
            thoughts(a)
        } else if is(&["vode"]) {
            // vȍdē, they lead, beside vòdē, of water
            they_lead(a).then_some(SHORT)
        } else if is(&["voda"]) {
            (a.of_several() || a.is(-1, WATERS)).then_some(LONG_RISING)
        } else if is(&["nogu"]) {
            // bez ruku i nogu; but slomio je ruku i nogu
            let both =
                a.is(-1, &["i", "ni", "ili"]) && a.is(-2, &["ruku", "očiju"]) && (a.is(-3, LEGS) || a.is(-3, &["ni"]));
            (a.of_several() || a.is(-1, LEGS) || both || a.is(-1, &["koliko", "mnogo"])).then_some(LONG_RISING)
        } else if is(&["šuma"]) {
            // the genitives šȗmā of the forests and šȗma of the noise, long
            // both, beside the forest šȕma
            genitive_of_noise_or_forests(a).map(|_| LONG_FALLING)
        } else if is(&["šumu"]) {
            // o šúmu, u pozadinskom šúmu, prema šȗmu, the noise; the forest
            // is o šumi and u gustu šȕmu
            if a.is(-1, &["o", "po", "pri"])
                || (a.ends(-1, &["om", "em", "ome", "omu"]) && a.is(-2, &["u", "o", "po", "na", "pri", "prema"]))
            {
                Some(LONG_RISING)
            } else {
                a.is(-1, &["prema", "zahvaljujući", "unatoč", "usprkos"]).then_some(LONG_FALLING)
            }
        } else if is(&["šumom"]) {
            // jakim šȗmom beside the forest's gustom šȕmom; sa šȗmom na srcu
            let in_the_ear = a.is(-1, &["s", "sa"])
                && (a.begins(-2, &["problem"]) || a.anywhere(&["srcu", "uhu", "glavi", "srčan"]));
            // not the verb of trčim šumom
            let of_a_noise = a.ends(-1, &["kim", "him", "gim", "ćim", "tnim", "dnim", "čnim", "avim"])
                || a.is(-1, &["bijelim", "belim", "ovim", "onim", "tim"])
                || (a.ends(-1, &["im"]) && a.is(-2, &["s", "sa", "pod"]));
            (of_a_noise || in_the_ear || a.anywhere(HEARD_THROUGH)).then_some(LONG_FALLING)
        } else if is(&["šumi"]) {
            // šúmī, it rustles, beside the forest's u šȕmi
            (!in_the_forest(a, opens)).then_some(LONG_RISING)
        } else if is(&["šume"]) {
            // valovi šúmē beside the forests šȕme
            they_rustle(a).then_some(LONG_RISING)
        } else if is(&["živa", "žive", "živu", "živom"]) {
            // žȉva, mercury, beside žíva, alive
            mercury(a).then_some(SHORT)
        } else if is(&["rasulo"]) {
            // lišće se rȁsulo beside the noun rasúlo
            scattered(a).then_some(SHORT)
        } else if is(&["rasula"]) {
            // do rasúla, potpunog rasúla beside kosa se rȁsula
            (a.is(-1, CHAOS) || a.ends(-1, &["og", "eg"])).then_some(COMMAND)
        } else if is(&["odrasti"]) {
            // Daj odrásti!, the command, beside the infinitive òdrāsti
            (a.is(-1, &["daj", "dajte", "hajde", "ajde", "ma"])
                || (a.is(-1, &["te"]) && a.is(-2, &["molim"]))
                || (a.is(-1, &["jednom"]) && exclaimed)
                || (exclaimed && i == 0 && a.word(1).is_none())
                || (opens && exclaimed && !spelling.iter().any(|w| is_one_of(w, &["je", "nije", "znači"])))
                || (opens && a.is(1, &["već", "više", "malo", "konačno", "napokon"])))
            .then_some(COMMAND)
        } else if is(&["uštedi"]) {
            // Uštédi novac beside ùštēdī and the dative ȕštedi
            ((opens && (exclaimed || a.word(1).is_some()) && !a.is(1, &["se", "li", "je", "i"]))
                || (a.is(-1, &["te"]) && a.is(-2, &["molim"]))
                || (a.is(-1, &["i"]) && spelling.first().is_some_and(|w| is_one_of(w, OFFERS))))
            .then_some(COMMAND)
        } else if is(&["napustimo", "propustimo"]) && (opens || a.is(-1, LETS) || (a.is(-1, &["ne"]) && exclaimed)) {
            // Napústimo zgradu! beside da nàpustimo zgradu
            Some(COMMAND)
        } else if is(&["napustite", "propustite", "učinite", "načinite", "provlačite"]) {
            // ako to ùčinīte beside the command učìnite; što god odmah učinite
            let passed = spelling[..i].iter().rev().take_while(|w| is_one_of(w, BETWEEN_THEM)).count();
            (allows(spelling, i) || (passed > 0 && allows(spelling, i - passed))).then_some((0, Accent::Rising, false))
        } else if is(&["luk"]) {
            // lȗk, the bow and the arch, beside the onion lȕk
            (!name && (a.anywhere(BOWS) || a.begins(-1, BENT))).then_some(LONG_FALLING)
        } else if is(&["luka", "luku", "lukom"]) {
            // lúka, the harbour and the name, is long in every case; so is the
            // bow (s lȗkom i strijelom). The onion is lȕka, lȕku, lȕkom.
            if name || opens {
                None
            } else if a.anywhere(BOWS) {
                Some(LONG_FALLING)
            } else if is(&["luku"]) && in_an_arc(a) {
                Some(LONG_RISING)
            } else {
                onion(a, capital(i + 1)).then_some(SHORT)
            }
        } else if is(&["tim"]) {
            // Tim, the name; tȋm is a team (Vaš Tim, Krizni Tim), or those
            let team = a.is(-1, &["vaš", "naš", "moj", "tvoj", "njihov", "ovaj", "taj"])
                || a.ends(-1, &["ni", "ski", "čki"])
                || (i > 0 && capital(i - 1) && a.word(1).is_none());
            ((name && !team) || (opens && (capital(i + 1) || (a.is(1, &["i"]) && capital(i + 2))))).then_some(SHORT)
        } else if is(&["vlasi", "vlasima"]) {
            // Vlasi, the people; vlȃsi is hair
            (name || (opens && a.is(1, &["su", "žive", "imaju", "u"]) && !a.is(2, DATIVES))).then_some(SHORT)
        } else if is(&["baku"]) {
            // the city; báku is the grandmother's accusative
            (name || (opens && (a.is(1, &["leži"]) || (a.is(1, &["je"]) && a.is(2, &["glavni", "grad", "najveći"])))))
                .then_some((0, Accent::Neutral, false))
        } else if is(&["koka", "koke", "koki", "koku", "kokom"]) {
            a.is(1, &["kola", "cola", "kole", "cole", "koli", "coli", "kolu", "colu", "kolom", "colom"])
                .then_some(SHORT)
        } else if is(&["fata", "fate", "fati", "fatu", "fatom"]) {
            a.begins(1, &["morgan"]).then_some(SHORT)
        } else {
            None
        };
        let Some((nucleus, accent, long)) = reading else { continue };
        // Three of them lean on their neighbour in the other reading; the
        // demonstrative is as strong as taj and to are
        let strength = if is(&["te"]) { 1 } else { 2 };
        // At the end of the clause they had nothing to lean on and are no
        // clitics by now, but still weak: PIN kod, živim sam
        let weak = is(&["sam", "te", "kod"]);
        let word = &mut words[i];
        if word.clitic || weak {
            word.clitic = false;
            word.prominence = strength;
        }
        word.shorten();
        word.stress = Some(nucleus);
        word.accent = accent;
        word.set_long(nucleus, long);
    }
}

/// The accent queue of 26 December 2026 (ISSUES.md I-200): kúpiti, to buy, and
/// kȕpiti, to gather; kȕnē se beside the kúne; and the nouns prólaz and própust,
/// whose plurals are spelled like the verbs prȍlazi and pròpusti.
fn readings_of_the_queue_of_2026_12_26(words: &mut [Word], spelling: &[Vec<char>]) {
    const SHORT: (usize, Accent, bool) = (0, Accent::Falling, false);
    const LONG_RISING: (usize, Accent, bool) = (0, Accent::Rising, true);
    for i in 0..words.len() {
        if given(&words[i]) {
            continue;
        }
        let a = Around { spelling, i };
        let is = |list: &[&str]| a.is(0, list);
        let reading = if starts_with(&spelling[i], "kup") && is(TO_BUY_OR_GATHER) {
            gathers(a).then_some(SHORT)
        } else if is(&["kune", "kuni", "kunu"]) {
            swears(a).then_some((0, Accent::Rising, false))
        } else if is(&["prolazi", "prolaze", "propusti", "propuste"]) {
            passages_or_omissions(a).then_some(LONG_RISING)
        } else if is(&["proizvodi", "proizvode"]) {
            they_produce(a).then_some((1, Accent::Rising, false))
        } else if is_one_of(&words[i].w, &["dela", "dijela", "delu", "dijelu", "delom", "dijelom"]) {
            works_or_deeds(&words[i].w, a).then_some(SHORT)
        } else {
            None
        };
        let Some((nucleus, accent, long)) = reading else { continue };
        let word = &mut words[i];
        word.shorten();
        word.stress = Some(nucleus);
        word.accent = accent;
        word.set_long(nucleus, long);
    }
}

/// Sjevernog póla, oba póla, na pólu, of the poles, beside pȍla, half, and the first part of
/// polu mat (HJP; ISSUES.md I-339).
fn half_or_pole(words: &mut [Word], spelling: &[Vec<char>]) {
    const POLES: &[&str] = &[
        "sjevern",
        "severn",
        "južn",
        "magnetn",
        "magnetsk",
        "geografsk",
        "geomagnetsk",
        "nebesk",
        "zemljin",
        "pozitivn",
        "negativn",
        "suprotn",
        "istoimen",
        "raznoimen",
        "hladn",
        "istog",
        "jednog",
        "drugog",
    ];
    for (i, word) in words.iter_mut().enumerate() {
        let a = Around { spelling, i };
        if given(word) || !a.is(0, &["pola", "polu"]) {
            continue;
        }
        let pole = match a.is(0, &["polu"]) {
            true => a.is(-1, &["na", "o", "po", "pri", "prema", "k"]) || a.begins(-1, POLES),
            false => a.is(-1, &["oba"]) || a.begins(-1, POLES) && a.ends(-1, &["og", "oga"]),
        };
        if pole {
            word.stress = Some(0);
            word.accent = Accent::Rising;
            word.set_long(0, true);
        }
    }
}

/// slova and nula, short, are long in the genitive plural, slȏvā and nȗlā (the
/// accent queue of 30 December 2026, ISSUES.md I-335; HJP): behind a number, a
/// word of quantity or a noun that counts or describes letters (Koliko je slova,
/// 30 slova, broj slova, veličina slova; Koliko nula, previše nula). Everything
/// else is the short one: do zadnjeg slova, Ne preskači slova, ni slova.
fn letters_and_zeros(words: &mut [Word], spelling: &[Vec<char>]) {
    for (i, word) in words.iter_mut().enumerate() {
        let a = Around { spelling, i };
        if given(word) || !a.is(0, &["slova", "nula"]) {
            continue;
        }
        if a.is(0, &["slova"]) && (a.of_a_quantity() || a.is(-1, OF_LETTERS)) || a.is(0, &["nula"]) && zeros(a) {
            word.stress = Some(0);
            word.accent = Accent::Falling;
            word.set_long(0, true);
        }
    }
}

/// What letters have many of, or what is said of them all: veličina slova, the
/// size of the letters. Not početak slova, zvuk slova, of one letter.
#[rustfmt::skip] // rows of words
const OF_LETTERS: &[&str] = &[
    "broj", "broja", "broju", "brojem", "veličina", "veličine", "veličini", "veličinu", "veličinom", "vrsta", "vrste",
    "vrstu", "vrsti", "vrstom", "visina", "visine", "visinu", "debljina", "debljine", "debljinu", "širina", "širine",
    "širinu", "boja", "boje", "boju", "bojom", "razmak", "razmaka", "redoslijed", "redosled", "raspored", "izgled",
    "oblik", "niz", "niza", "nizu", "nizom", "skup", "skupa", "skupu", "kombinacija", "kombinacije", "kombinaciju",
    "kombinacijom", "između", "par", "bezbroj", "desetak", "stotinjak", "petnaestak", "dvadesetak", "tridesetak",
    "većina", "većinu", "većine", "polovica", "polovicu", "hrpa", "hrpu", "gomila", "gomilu", "stil", "stila",
    "desetaka", "stotina", "stotine", "deseci", "desetine",
];

/// Whether nula is the genitive plural: a quantity of zeros. "Šest nula" is the
/// number with six of them, but 6-0 is a score, 0800 500 a number spelled out, and
/// 0,2 behind any word begins an amount (za sitnih 0,2 posto).
fn zeros(a: Around) -> bool {
    const SCORES: &[&str] = &["pobijed", "pobjed", "pobed", "izgub", "poraz", "rezultat", "set", "gem", "vod", "gol"];
    const AMOUNTS: &[&str] = &["zarez", "točka", "tačka", "do", "posto", "odsto", "sati", "kuna", "eura", "bodova"];
    let digit = |by: isize| {
        a.is(by, COUNTING_NUMBERS)
            || a.is(by, &["nula", "jedan", "jedna", "jedno", "dva", "dvije", "dve", "tri", "četiri"])
    };
    if digit(1) || a.is(1, AMOUNTS) {
        return false;
    }
    if a.is(-1, COUNTING_NUMBERS) {
        return !digit(-2) && !a.anywhere(SCORES) && !a.is(1, &["je"]);
    }
    a.of_a_quantity()
        || a.is(-1, &["broj", "broja", "niz", "niza", "nizom", "bezbroj", "hrpa", "hrpu", "gomila", "par"])
}

/// Whether the ekavian dela, delu, delom are those of delo (djȅlo, short), a
/// work or a deed, and not of deo (dijéla, long), a part, which is the commoner:
/// - the genitive plural of deo is delova, so what stands behind a plural in -ih
///   is a deed (krivičnih dela), and so is what a plural neuter in -a names
///   (velika dela, njegova dela) or what opens a sentence (Dela su jača od reči);
/// - behind an adjective of deeds and works (krivičnog dela, umetničkim delom);
/// - na delu with nothing after it whose part it could be (Uhvaćen je na delu).
fn works_or_deeds(word: &[char], a: Around) -> bool {
    const DEEDS: &[&str] =
        &["krivičn", "kaznen", "umetničk", "umjetničk", "književn", "muzičk", "likovn", "naučn", "životn", "herojsk"];
    const NEUTER_PLURALS: &[&str] = &["ova", "ta", "ona", "sva", "zla", "sama", "čija", "koja", "druga"];
    #[rustfmt::skip] // what ends in -a and is no adjective
    const NOT_ADJECTIVES: &[&str] = &[
        "pola", "nema", "ima", "oba", "između", "dosta", "bila", "trećina", "četvrtina", "polovina", "većina",
        "cena", "cijena", "površina", "dužina", "širina", "težina", "strana", "vrednost", "vrijednost", "promena", "promjena", "izgradnja",
        "obnova", "zamena", "zamjena", "prodaja", "kupovina", "kopija", "slika", "boja", "ivica", "oznaka", "lista",
    ];
    let Some(before) = a.word(-1) else { return eq(word, "dela") && a.word(1).is_some() };
    if DEEDS.iter().any(|&stem| starts_with(before, stem)) || eq(before, "remek") {
        return true;
    }
    if eq(word, "delu") {
        return eq(before, "na") && a.word(1).is_none();
    }
    eq(word, "dela")
        && (ends_with(before, "ih")
            || is_one_of(before, NEUTER_PLURALS)
            || (before.len() > 4
                && ends_with_any(before, &["na", "ka", "va", "ja", "ta", "ra"])
                && !is_one_of(before, NOT_ADJECTIVES)))
}

/// kúpiti, to buy, and kȕpiti, to gather
const TO_BUY_OR_GATHER: &[&str] = &[
    "kupi", "kupite", "kupimo", "kupe", "kupim", "kupiš", "kupiti", "kupit", "kupio", "kupila", "kupilo", "kupili",
    "kupile", "kupeći",
];

/// Whether somebody gathers: Kupi prnje!, Kupi se i odlazi, Kupi to što si
/// prosuo!, Kupi svoje krpe i izađi van!, Usisavač kupi prašinu. Buying is by
/// far the commoner, so it needs one of these:
/// - what lies about and nobody buys (prnje, krpe, mrvice, smeće), or one's own
///   things (svoje stvari, svoje igračke), but not for somebody (Kupi mi krpe);
/// - "se" and nothing one buys: Kupi se!, Kupi se odavde;
/// - what somebody has spilled or scattered, or the floor it is on.
fn gathers(a: Around) -> bool {
    #[rustfmt::skip] // rows of words
    const LYING_ABOUT: &[&str] = &[
        "prnje", "prnjice", "krpe", "krpice", "pinkle", "smeće", "smetje", "đubre", "otpad", "otpatke", "mrve",
        "mrvice", "opuške", "čikove", "krhotine", "prašinu", "paučinu", "dronjke", "ostatke", "kosti", "vlagu",
        "bale", "balove", "sijeno", "seno", "lišće", "suze",
    ];
    #[rustfmt::skip]
    const ONES_OWN: &[&str] = &[
        "stvari", "stvarčice", "igračke", "kofere", "kufere", "torbe", "torbu", "kovčege", "knjige", "papire",
        "odjeću", "odeću", "robu", "čarape", "alat",
    ];
    const LEAVING: &[&str] =
        &["odlazi", "izađi", "izlazi", "idi", "gubi", "nosi", "nestani", "bježi", "beži", "briši", "tornjaj", "kreni"];
    const FOR_WHOM: &[&str] = &["mi", "nam", "ti", "mu", "joj", "im", "vam", "sebi", "si"];
    if a.is(0, &["kupeći"]) {
        return true;
    }
    if a.is(1, FOR_WHOM) || (a.is(-1, FOR_WHOM) && !a.is(-1, &["ti"])) {
        return false;
    }
    let later = |list: &[&str]| a.spelling[a.i + 1..].iter().any(|w| is_one_of(w, list));
    let own = a.is(1, &["svoje", "svoju", "te", "tvoje", "ove", "one"]);
    let spilled = a.anywhere(&["prosu", "prosip", "razbaca", "razasu", "rasu", "pobaca", "ispust", "poispad", "ispal"]);
    // Kupi se! and Kupi se i odlazi; but Kako se kupi karta, Kupi se kruh
    let oneself = a.is(1, &["se"])
        && (a.word(2).is_none()
            || a.is(2, &["odavde", "odatle", "van", "vani", "kući", "doma", "napolje", "odmah", "već", "više"])
            || (a.is(2, &["i", "pa", "te"]) && later(LEAVING)));
    later(LYING_ABOUT) && (a.is(1, LYING_ABOUT) || own || a.is(2, LYING_ABOUT) || later(LEAVING))
        || own && later(ONES_OWN) && !later(&["novac", "novcem", "novca"])
        || spilled
        || later(&["poda", "podu", "tla"])
        || oneself
}

/// kȕnē se, they swear, and kȕni, the command, beside kúna, the marten and
/// the money
fn swears(a: Around) -> bool {
    const WHOM: &[&str] = &["se", "me", "te", "ga", "ju", "nas", "vas", "ih"];
    a.is(1, WHOM) && !a.is(-1, COUNTING_NUMBERS) && !a.is(-1, &["dvije", "dve", "tri", "četiri", "tisuće", "hiljade"])
        || a.is(-1, &["se", "ne", "me", "ga"])
}

/// The passages and the omissions, not that somebody passes or misses: kroz
/// prólaze, sigurnosni própusti, za própuste
fn passages_or_omissions(a: Around) -> bool {
    let before: &[&str] = if a.is(0, &["prolazi", "propusti"]) {
        &["svi", "ovi", "ti", "oni", "ovakvi", "takvi", "brojni", "veliki", "mali", "podzemni", "tajni", "uski"]
    } else {
        &[
            "kroz", "na", "za", "uz", "sve", "ove", "te", "one", "moje", "svoje", "naše", "vaše", "njihove", "tvoje",
            "njegove", "njezine", "brojne", "velike", "male", "neke",
        ]
    };
    // An adjective: sigurnosni, podzemni, ozbiljne
    let last = if a.is(0, &["prolazi", "propusti"]) { 'i' } else { 'e' };
    let adjective = a.word(-1).is_some_and(|w| {
        w.len() > 4
            && w[w.len() - 1] == last
            && (ends_with_any(&w[..w.len() - 1], &["sk", "čk", "šk"])
                || (w[w.len() - 2] == 'n' && !is_vowel_letter(w[w.len() - 3])))
    });
    a.is(-1, before) && !a.is(1, &["se", "ga", "je", "ih", "kroz"]) || adjective && !a.is(1, &["kroz"])
}

/// The verb proìzvodi, proìzvode beside the noun pròizvod (the maintainer,
/// 27 December 2026): Tvrtka proizvodi hranu, Proizvodi se u Kini, krave koje
/// proizvode mlijeko; but Naši proizvodi, Proizvodi su skuplji, Kupujem
/// proizvode. Read on the 74 of them in hr500k and SETimes.SR.
fn they_produce(a: Around) -> bool {
    const WHO: &[&str] = &[
        "koji", "koja", "koje", "što", "šta", "tko", "ko", "da", "ne", "on", "ona", "ono", "oni", "one", "ga", "ih",
        "ju", "još", "uvijek", "uvek", "također", "takođe", "sami", "sebi", "ljudi", "mi", "ti",
    ];
    // Proizvodi hranu, proizvode struju; not proizvode u, proizvodi su
    let object = a.word(1).is_some_and(|w| w.len() > 3 && w[w.len() - 1] == 'u' && !ends_with(w, "ju"))
        || a.is(1, &["struju", "energiju", "se", "li", "ga", "ih", "ju"]);
    if a.is(0, &["proizvode"]) {
        let who = a.is(-1, WHO) && !(a.is(-1, &["one"]) && a.is(-2, &["za", "na", "u", "sve"]));
        let several =
            a.ends(-1, &["ice", "ije", "tke", "jke"]) || a.is(-1, &["krave", "pčele", "firme", "zemlje", "države"]);
        return who
            || a.is(-1, &["se"])
            || a.is(-2, &["se"]) && (!a.ends(-1, &["e"]) || a.is(-1, &["inače", "danas"]))
            || several
            || object;
    }
    if object && !a.is(1, &["se"]) {
        return true;
    }
    // Many things: su, koji su, postaju, mogu
    let many = a.is(1, &["su", "nisu", "jesu", "koji", "kojima", "kojih", "mogu", "moraju", "trebaju", "imaju", "bi"])
        || a.ends(1, &["aju", "uju", "eju"])
        || a.is(-1, &["su", "nisu", "jesu", "postoje", "nude", "koriste", "nalaze", "kriju", "ovo", "to"])
        || a.ends(-1, &["aju", "uju"]);
    let whose = a.ends(-1, &["ski", "čki", "ški", "vi", "ti", "ni", "ji", "ši"])
        || a.is(-1, &["dobri", "stari", "drugi", "neki", "mnogi", "mali", "ostali", "skupi", "jeftini"]);
    if many || (whose && !a.is(-1, WHO) && !a.is(-1, &["ni", "niti"])) {
        return false;
    }
    // The head of a sentence or a heading: Proizvodi, Proizvodi za kosu
    object || a.word(-1).is_some_and(|w| !is_one_of(w, &["i", "ili", "te"]))
}

const DATIVES: &[&str] = &["mi", "ti", "mu", "joj", "nam", "vam", "im"];

/// What governs the genitive plural vódā: zaštita voda
#[rustfmt::skip]
const WATERS: &[&str] = &[
    "bogatstva", "bogatstvo", "ispuštanje", "korištenje", "korišćenje", "kvalitet", "kvaliteta", "ministarstva",
    "ministarstvo", "odvodnja", "odvodnje", "odvodnju", "onečišćenje", "prečišćavanje", "pročišćavanje", "uređenje",
    "zagađenje", "zagađenju", "zaštita", "zaštite", "zaštiti", "zaštitu",
];
/// What governs nógū; na, u, za, niz and uz nogu are the accusative
#[rustfmt::skip]
const LEGS: &[&str] = &[
    "bez", "blizu", "bol", "bolovi", "depilacija", "depilacije", "depilaciju", "do", "duljina", "dužina", "dvoje",
    "ispod", "ispred", "iz", "iza", "između", "iznad", "jačanja", "jačanje", "jačanju", "kod", "masaža", "masaže",
    "masažu", "miris", "mišića", "mišiće", "mišići", "mišićima", "od", "oko", "operacija", "operacije", "operaciju",
    "oticanje", "par", "para", "pari", "pokraj", "pokrete", "pokreti", "položaj", "pored", "pranje", "preko",
    "protiv", "s", "sa", "snaga", "snagu", "trening", "treninga", "troje", "udarcima", "vena", "vene", "zbog",
    "četvero", "četvoro", "širenje",
];
/// What is said of a noise, šȗm
#[rustfmt::skip]
const NOISE: &[&str] = &[
    "filtar", "filter", "filtriranje", "generator", "generatora", "izvor", "izvori", "jačina", "jačinu", "količina",
    "količine", "količinu", "kontrola", "kontrolu", "nivo", "odnos", "omer", "omjer", "osećaj", "osim", "osjećaj",
    "poništavanja", "poništavanje", "potiskivanje", "prag", "problem", "problema", "razina", "razine", "razinu",
    "redukcija", "redukcije", "redukciju", "signala", "smanjenja", "smanjenje", "smanjivanje", "suzbijanje",
    "terapija", "terapiju", "uklanjanja", "uklanjanje", "uzroci", "uzrok", "znakova", "znakovi", "zvuk",
];
/// Words that govern a genitive: malo šuma, nema šuma, zemlja puna šuma
#[rustfmt::skip]
const HOW_MUCH: &[&str] = &[
    "dosta", "ima", "imalo", "koliko", "malo", "manje", "mnogo", "najmanje", "najviše", "nema", "nemaju", "nemam",
    "nemamo", "nemate", "nemaš", "nimalo", "premalo", "prepun", "prepuna", "prepune", "prepuni", "prepuno",
    "prepunu", "previše", "pun", "puna", "pune", "puni", "puno", "punu", "toliko",
];
/// Where a noise is heard: šuma u zvučnicima, sa šumom u slušalicama
const HEARD_THROUGH: &[&str] =
    &["zvučni", "slušalic", "mikrofon", "snimk", "snimc", "snimak", "signal", "audio", "ušim", "linij"];
/// What governs the genitive plural of the forest, or the singular of the noise
#[rustfmt::skip]
const FORESTS: &[&str] = &[
    "bez", "blizu", "bogatstvo", "dela", "deo", "dijela", "dio", "do", "gospodar", "gospodarenje", "gospodari",
    "hektar", "hektara", "hektare", "hektari", "ispod", "iz", "između", "iznad", "karta", "karte", "kartu", "kod",
    "kralj", "krčenja", "krčenje", "kvadrata", "lepota", "lepote", "ljepota", "ljepote", "ministarstvo", "miris",
    "mirisa", "nakon", "nestanak", "nestanka", "njega", "njegu", "obnova", "obnove", "obnovom", "obnovu", "od",
    "oko", "područja", "područje", "polovina", "polovine", "polovinu", "postotak", "površina", "površine",
    "površini", "površinu", "požar", "požara", "požare", "požari", "požarima", "požarom", "procenat", "prodaja",
    "prodaju", "protiv", "sadnja", "sadnju", "seča", "seče", "siječe", "sečom", "seču", "sječa", "sječe", "sječom", "sječu",
    "stanja", "stanje", "tajna", "tajne", "tajnu", "tip", "trećina", "trećine", "trećinu", "uništavanje", "uprava",
    "uprave", "upravi", "upravom", "većina", "većine", "većinu", "vlasnici", "vlasnicima", "vlasnik", "vlasnika",
    "vlasništva", "vlasništvo", "vrsta", "vrste", "vrstu", "zakon", "zaštita", "zaštite", "zaštitom", "zaštitu",
    "zbog", "četvrtina", "četvrtine", "čuvar", "čuvara", "čuvari", "šetnja",
];
/// What stands before rasúla, the genitive of chaos
#[rustfmt::skip]
const CHAOS: &[&str] = &[
    "bez", "do", "ivici", "iz", "nakon", "od", "posle", "poslije", "rubu", "stanja", "stanje", "stanju", "usred",
    "uzroci", "uzrok", "zbog",
];
/// Kupi sada i uštédi!
const OFFERS: &[&str] =
    &["kupi", "kupuj", "naruči", "plati", "preuzmi", "rezerviraj", "rezerviši", "aktiviraj", "isprobaj", "odaberi"];

/// Hajdemo, napústimo ovo mjesto
const LETS: &[&str] = &["hajde", "hajdemo", "ajde", "ajmo"];

/// What stands between "ako", "što" and the verb
const BETWEEN_THEM: &[&str] = &["god", "odmah", "nešto", "sada", "sad", "ponovno", "ponovo", "opet"];

/// sȃm, "alone" or "himself", and not the auxiliary: at the head of a
/// sentence (Sam ću otići, Sam naziv), after a word the auxiliary cannot
/// follow (i sam, on sam, na sam dan, bio je sam, popravio ga sam, nisam sam),
/// before ću and bih, and as the second sam of a clause (Danas sam sam, Sve
/// sam napravio sam). The auxiliary is much the commoner, so a clause without
/// a comma (Ne mogu doći bolestan sam) keeps it.
fn alone_not_am(a: Around, opens: bool) -> bool {
    #[rustfmt::skip]
    const OPENS: &[&str] = &[
        "ako", "ali", "budući", "da", "dakle", "dok", "gde", "gdje", "iako", "ili", "jer", "kad", "kada", "kakav",
        "kako", "kakva", "kakvo", "kakvog", "kamo", "kim", "ko", "koga", "koja", "koje", "kojeg", "kojega", "kojem",
        "kojemu", "koji", "kojih", "kojim", "kojima", "kojoj", "koju", "koliko", "kome", "kuda", "mada", "nego", "no",
        "odakle", "otkad", "otkako", "pa", "premda", "te", "tko", "ukoliko", "već", "zato", "zašto", "čega", "čemu",
        "čija", "čije", "čiji", "čiju", "čim", "čime", "šta", "što",
    ];
    // Forms beside which the auxiliary has no place
    #[rustfmt::skip]
    const FINITE: &[&str] = &[
        "ću", "ćeš", "će", "ćemo", "ćete", "neću", "nećeš", "neće", "bih", "bi", "bismo", "nisam", "nisi", "nije",
        "nismo", "niste", "nisu", "jesi", "jest", "jeste", "su", "smo", "ste", "si", "je",
    ];
    // Verbs of what one does alone, some of them also nouns: Počela igra sam zaspao
    #[rustfmt::skip]
    const DOES: &[&str] = &[
        "radim", "radiš", "radi", "živim", "živiš", "živi", "idem", "ideš", "ide", "putujem", "putuje", "putuješ",
        "sjedim", "sjedi", "sedim", "sedi", "spavam", "spava", "ostajem", "ostaje", "dolazim", "dolazi", "hodam",
        "kuham", "kuha", "kuvam", "kuva", "vozim", "vozi", "učim", "uči", "odlučujem", "odlučuje", "biram", "bira",
        "mogu", "možeš", "može", "moram", "moraš", "želim", "želiš", "treba", "trebaš", "trebam", "nemoj", "hoću",
        "hoćeš", "hoće", "budem", "budeš", "bude", "jedem", "jedeš", "jede", "ostanem", "ostane", "večeram", "ručam", "igram", "mora",
        "živite", "putujete",
    ];
    #[rustfmt::skip]
    const COMMANDS: &[&str] = &[
        "uradi", "napravi", "učini", "odluči", "provjeri", "proveri", "probaj", "pogledaj", "popravi", "riješi", "reši",
        "ostani", "idi", "dođi", "izradi", "biraj",
    ];
    #[rustfmt::skip]
    const ON_ONESELF: &[&str] = &[
        "jede", "poznaje", "voli", "vara", "laže", "hvali", "gleda", "kažnjava", "krivi", "priča", "razgovara",
        "poštuje",
    ];
    const MODALS: &[&str] =
        &["mogu", "možeš", "može", "moram", "moraš", "mora", "hoću", "hoćeš", "hoće", "želim", "želiš", "želi"];
    let participle = |w: &[char]| {
        w.len() > 3
            && ends_with_any(w, &["ao", "io", "uo", "eo", "la"])
            && !is_one_of(
                w,
                &[
                    "posao", "kao", "hvala", "pola", "cijela", "cela", "bijela", "bela", "šala", "mala", "skala",
                    "obala",
                ],
            )
    };
    let infinitive = |w: &[char]| {
        w.len() > 3
            && ends_with_any(w, &["ti", "ći"])
            && !is_one_of(w, &["kući", "sati", "vlasti", "noći", "sreći", "smrti", "pomoći", "odjeći", "obući"])
            && !ends_with(w, "osti")
    };
    let sebe = |by: isize| a.is(by, &["sebe", "sebi", "sobom"]);
    let last = a.word(1).is_none();
    let Some(previous) = a.word(-1) else {
        // A sentence opens with it; after a comma only before ću and bih
        return if opens { !last } else { a.is(1, &["ću", "ćeš", "će", "ćemo", "bih", "bi", "bismo"]) };
    };
    let before = &a.spelling[..a.i];
    let start = before.iter().rposition(|w| is_one_of(w, OPENS)).map_or(0, |at| at + 1);
    let clause = &before[start..];
    // Whether the auxiliary of a participle may follow: igra sam zaspao
    let participle_after = a.spelling[a.i + 1..].iter().any(|w| participle(w));
    if a.is(-1, &["i", "a", "ni"]) {
        return true;
    }
    if a.is(-1, &["na", "u", "pred", "pod", "uz", "za", "nad", "niz", "kroz", "do", "po", "o"]) {
        return !last;
    }
    if eq(previous, "sam") {
        // Danas sam sam; but I sam sam to vidio, where the first is "himself"
        return (a.i >= 2 || last) && !a.is(-2, &["i", "a", "ni", "niti", "on"]);
    }
    // The auxiliary comes before the other clitics: dao sam ga, but dao ga sam
    if a.is(-1, &["on", "se", "ga", "ih", "ju", "mu", "joj", "im"]) || is_one_of(previous, FINITE) {
        return true;
    }
    if is_one_of(previous, DOES) && !participle_after {
        // Čovjek mora sam odlučiti; but Zbog mora sam se preselio
        return !eq(previous, "mora") || a.i == 1 || !a.is(-2, SEA);
    }
    if a.is(1, &["ću", "ćeš", "će", "ćemo", "bih", "bismo"]) {
        return true;
    }
    // Mogu li sam otići? Jesi li sam doma? Putuješ li sam? but Da li sam
    if eq(previous, "li") && (a.is(-2, MODALS) || a.is(-2, DOES) || a.is(-2, &["jesi", "je", "smijem", "smem"])) {
        return true;
    }
    // Moram to sam napraviti, Uradio je to sam
    let finite = clause.iter().any(|w| is_one_of(w, FINITE));
    if a.is(-1, &["to", "sve", "ovo"]) && (a.is(-2, MODALS) || (last && finite)) {
        return true;
    }
    if (eq(previous, "biti") && !participle_after) || (a.i == 1 && is_one_of(previous, COMMANDS)) {
        return true; // Volim biti sam, Uradi sam
    }
    if last
        && a.is(-1, &["opet", "ponovno", "ponovo", "uvijek", "uvek"])
        && (finite || clause.iter().any(|w| eq(w, "sam")))
    {
        return true; // Marko je opet sam
    }
    if is_one_of(previous, ON_ONESELF) && (sebe(1) || (a.is(1, &["sa"]) && sebe(2))) {
        return true;
    }
    // Problem sam po sebi nije velik, Riješilo se sam od sebe
    let of_itself = clause.iter().any(|w| is_one_of(w, &["se", "je", "će"]));
    if a.is(1, &["po"]) && a.is(2, &["sebi"]) && !participle(previous) {
        return of_itself || a.word(3).is_none() || a.is(3, &["je", "nije", "ne", "može"]);
    }
    if a.is(1, &["od"]) && a.is(2, &["sebe"]) && of_itself {
        return true;
    }
    // Pas je ostao sam u stanu: the participle has its auxiliary already
    if start == 0 && participle(previous) && a.is(-2, &["je", "nije", "bi", "si", "nisi"]) {
        return true;
    }
    if !last {
        return false;
    }
    // Sve sam napravio sam, with one participle for the two; Ne mogu to
    // napraviti sam; Osjećam se potpuno sam
    let twice = start == 0
        && participle(previous)
        && clause.iter().any(|w| eq(w, "sam"))
        && clause.iter().filter(|w| participle(w)).count() == 1;
    let by_himself =
        infinitive(previous) && (finite || clause.iter().any(|w| is_one_of(w, DOES) || is_one_of(w, WISHES)));
    // Napravio sam to sam, Uvijek sam bio sam: the auxiliary stands there already; but
    // Bolestan sam i zaljubljen sam, Kao što sam rekao umoran sam (ISSUES.md I-190)
    let again = clause.iter().position(|w| eq(w, "sam")).is_some_and(|first| {
        (start == 0 || participle(previous))
            && !clause[first..].iter().any(|w| is_one_of(w, &["i", "a", "ni"]))
            && clause.iter().filter(|w| participle(w)).count() <= 1
    });
    twice || again || by_himself || a.is(-1, &["potpuno", "sasvim", "posve", "skroz"])
}

/// Ne smijem ići sam: what stands before the infinitive
const WISHES: &[&str] =
    &["volim", "voliš", "voli", "vole", "želi", "mora", "znam", "zna", "smijem", "smije", "smem", "sme"];

/// Kraj mora, zbog mora: the sea and not the verb
const SEA: &[&str] = &[
    "kraj", "zbog", "blizu", "kod", "od", "do", "iz", "preko", "uz", "pokraj", "pored", "sred", "usred", "obala",
    "obali", "oko", "ispod", "iznad", "dno", "dnu", "razina", "razine", "miris", "poslije", "posle", "nakon", "bez",
];

/// sámo po sebi, riješit će se sámo od sebe, of what does so by itself; but
/// Očekujem samo od sebe najviše, only.
fn by_itself(a: Around) -> bool {
    let demands =
        a.anywhere(&["očekuj", "traž", "zahtijev", "zahtev", "zahtjev", "sudi", "boji", "ovis", "zavis", "uzim"]);
    let happens =
        a.spelling[..a.i].iter().any(|w| is_one_of(w, &["se", "će", "je", "nije", "došlo", "dođe", "dolazi"]));
    let by = a.is(1, &["po"]) && a.is(2, &["sebi"]);
    let of = a.is(1, &["od"]) && a.is(2, &["sebe"]);
    !demands && ((by && (happens || a.is(3, &["je", "nije", "ne", "razumljivo", "dovoljno"]))) || (of && happens))
}

/// tȇ, "those" or "of that": after a preposition (iz te zemlje), and before a
/// noun where neither the conjunction nor the pronoun fits: at the head of a
/// sentence (Te večeri), behind i and sve, and behind a verb whose object
/// cannot be "you" (vidim te ljude, vidio sam te slike, zatvori te prozore).
/// The conjunction joins nouns (kruh te jabuke) and the pronoun stands before
/// a verb or its subject (gdje te boli, bole li te noge), so any other place
/// keeps them.
fn those_of_them(a: Around, opens: bool) -> bool {
    // Nouns seen or likely after it, in -e and, for the i-stems, in -i
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "adrese", "akcije", "aktivnosti", "ambulante", "aplikacije", "argumente", "bajke", "bake", "banke",
        "barijere", "baterije", "biljke", "bojazni", "boje", "bolesnike", "bolesti", "boli", "bolnice", "brodove",
        "brojeve", "brojke", "cene", "cevi", "cijene", "cijevi", "ciljeve", "cipele", "crkve", "curice", "cvetove", "cvjetove",
        "cvijeće", "dane", "datoteke", "datume", "delatnosti", "delove", "devojke", "dečke", "dijelove",
        "djelatnosti", "djevojke", "dobrote", "događaje", "dojke", "dokaze", "dokumente", "države", "dugove", "ekipe",
        "emisije", "emocije", "energije", "fajlove", "fakultete", "filmiće", "filmove", "firme", "fore", "funkcije",
        "glasove", "gluposti", "godine", "gospođe", "gradove", "greške", "grupe", "gubitke", "haljine", "hemikalije",
        "hipoteze", "hlače", "hrane", "ideje", "igre", "inflacije", "informacije", "inicijative", "iritacije",
        "ispite", "isplate", "izjave", "izvore", "jabuke", "jakne", "jeseni", "juhe", "kafe", "kape", "karte",
        "kategorije", "kave", "kazne", "kemikalije", "klauzule", "ključeve", "knjige", "kolače", "kolege", "količine",
        "kompanije", "kosti", "krajeve", "krize", "kuhinje", "kune", "kuće", "kćeri", "lampe", "laži", "lekove",
        "lepote", "lijekove", "linije", "ljepote", "ljubavi", "ljude", "lokacije", "lozinke", "majice", "majke",
        "manjine", "materijale", "mačke", "mere", "mesece", "metode", "misli", "mjere", "mjesece", "mladosti",
        "mogućnosti", "momke", "momčadi", "mreže", "munje", "nade", "naočale", "naočare", "navike", "nedelje", "nedjelje",
        "nesreće", "noge", "note", "novce", "novine", "novosti", "noći", "obaveze", "obitelji", "oblasti", "oblike",
        "obveze", "odluke", "odnose", "odredbe", "opcije", "optužbe", "organizacije", "osobe", "osobnosti", "oči",
        "papire", "patnje", "pesme", "pice", "pite", "pizze", "pjesme", "planove", "platforme", "pobede", "pobjede",
        "podatke", "pogreške", "policije", "pomoći", "ponude", "poraze", "poreze", "porodice", "poruke", "poslove",
        "postavke", "potrebe", "pozicije", "pozive", "pošte", "predloge", "predmete", "presude", "prijave",
        "prijedloge", "primere", "primjere", "priče", "probleme", "programe", "projekte", "promene", "promjene",
        "prosvjede", "proteine", "proteste", "prozore", "pse", "ptice", "puteve", "putove", "radionice", "radosti",
        "radove", "rane", "rasprave", "razloge", "račune", "reforme", "regije", "reprezentacije", "rezultate", "reči",
        "ribice", "riječi", "ruke", "rupe", "ručkove", "ruže", "sate", "savete", "savjete", "serije", "sestre",
        "situacije", "skupine", "slastice", "slike", "snove", "sobe", "sporove", "sposobnosti", "sreće", "stavke",
        "stihove", "stolice", "stolove", "strahove", "strane", "stranice", "stranke", "strasti", "stvari",
        "stvarčice", "sume", "supe", "susede", "susjede", "susrete", "svađe", "svote", "tablete", "tačke", "telefone",
        "teme", "tjedne", "torbe", "torte", "točke", "tradicije", "trenutke", "trećine", "troškove", "tuge", "tužbe",
        "tvrdnje", "tvrtke", "udruge", "ulice", "uložnice", "uplate", "uređaje", "uslove", "utakmice", "uvjete",
        "vaze", "vesti", "veze", "večere", "večeri", "vijesti", "vlakove", "vlasti", "vojske", "vrednosti",
        "vrijednosti", "vrste", "zadaće", "zahteve", "zahtjeve", "zakone", "zemlje", "zgrade", "zimi", "zločine",
        "znakove", "ćerke", "časopise", "činjenice", "članke", "čokolade", "šifre", "škole", "želje", "žene", "žice",
        "životinje",
        // ... and more of hr500k (I-339)
        "aluzije", "ambicije", "analize", "bakterije", "biljege", "dionice", "dvorane", "efikasnosti", "fotografije",
        "glazbe", "građevine", "ispovijesti", "jagode", "kapljice", "katedre", "klime", "kreature", "kulture",
        "momčadi", "muzike", "novele", "obrade", "organizme", "otopine", "pojave", "posljedice", "posledice",
        "potvrde", "prognoze", "prostorije", "rasprave", "reakcije", "rečenice", "roditelje", "sadnice", "sastavnice",
        "senzacije", "simptome", "smjese", "smese", "sprave", "stepenice", "studije", "svjetlosti", "svetlosti",
        "ustanove", "vještine", "veštine", "vožnje", "zapreke", "zidove", "zone", "zvukove", "činove", "štete",
    ];
    // Of those, the ones that are verbs too: svi te cijene, gdje te boli
    #[rustfmt::skip]
    const VERBS_TOO: &[&str] = &[
        "boli", "cijene", "cene", "hrane", "kazne", "prijave", "isplate", "uplate", "misli", "ocjene", "ocene",
        "nagrade", "prevare", "zaštite", "zabrane", "obrane", "odbrane", "zamijene", "vode", "povrede", "uvrede",
    ];
    // Nouns in the accusative alone, which cannot be who does it
    #[rustfmt::skip]
    const OBJECTS: &[&str] = &[
        "ljude", "dugove", "probleme", "datume", "izvore", "rezultate", "dokaze", "argumente", "podatke", "papire",
        "prozore", "zahtjeve", "zahteve", "dokumente", "gubitke", "nedostatke", "strahove", "izglede", "trenutke",
        "uvjete", "uslove", "savjete", "savete", "znakove", "novce", "momke", "lijekove", "lekove", "dijelove",
        "delove", "kolače", "predmete", "članke", "tekstove", "komentare", "odgovore", "pozive", "brojeve", "stihove",
    ];
    #[rustfmt::skip]
    const ADJECTIVES: &[&str] = &[
        "alergijske", "američke", "balkanske", "bele", "belgijske", "besmislene", "bijele", "bosanske", "buduće",
        "crkvene", "crne", "crvene", "desne", "dečje", "divne", "dječje", "dobre", "drage", "druge", "društvene",
        "državne", "dve", "dvije", "ekonomske", "etničke", "europske", "evropske", "glupe", "gospodarske", "gradske",
        "hrvatske", "impozantne", "iste", "jadne", "javne", "jednostanične", "jeftine", "kreativne", "lake",
        "lekovite", "lepe", "leve", "lijepe", "lijeve", "ljekovite", "ljudske", "loše", "male", "manje", "mlade",
        "moje", "muške", "nabrojane", "naše", "neke", "nemačke", "njegove", "njemačke", "njene", "njezine", "njihove",
        "nove", "obe", "obje", "ovakve", "plave", "političke", "posebne", "poslednje", "posljednje", "poznate",
        "prateće", "predivne", "privatne", "proklete", "prošle", "prve", "razne", "ruske", "ružne", "skupe", "sretne",
        "srećne", "srpske", "stare", "strašne", "stroge", "sve", "svoje", "takve", "terapeutske", "terapijske",
        "teške", "treće", "trgovačke", "tri", "tužne", "tvoje", "ugledne", "vaše", "važne", "velike", "više",
        "vodene", "zadnje", "zanimljive", "zelene", "četiri", "čudne", "ženske", "žute",
    ];
    #[rustfmt::skip]
    const NOT_NOUNS: &[&str] = &[
        "bolje", "bude", "dakle", "dalje", "dete", "dijete", "dobije", "dobre", "dole", "dolje", "dođe", "druge",
        "duže", "gde", "gdje", "gore", "hoće", "ide", "ime", "inače", "ipak", "izađe", "je", "još", "kasnije", "kaže",
        "koje", "kraće", "krene", "kreće", "kune", "leže", "manje", "međutim", "misle", "moje", "more", "može",
        "naprave", "nastane", "nađe", "naše", "ne", "neće", "njegove", "njene", "njezine", "njihove", "obje", "odmah",
        "oduzme", "onde", "ondje", "one", "ostale", "ostane", "ovde", "ovdje", "ove", "piše", "pokaže", "polje",
        "ponekad", "posle", "poslije", "postaje", "postane", "pozivaju", "počne", "pođe", "pre", "prestane", "prije",
        "primjerice", "rade", "ranije", "se", "slične", "srce", "ste", "stoje", "sunce", "sve", "svoje", "također",
        "te", "tijelo", "time", "traže", "tvoje", "ukaže", "uzme", "uđe", "vaše", "već", "vide", "više", "vole",
        "vreme", "vrijeme", "vuče", "zahtijeva", "zove", "će", "čije", "žele",
    ];
    #[rustfmt::skip]
    const PREPOSITIONS: &[&str] = &[
        "bez", "za", "od", "do", "iz", "kod", "na", "u", "o", "s", "sa", "po", "pri", "pred", "pod", "nad", "kroz",
        "uz", "niz", "među", "između", "pokraj", "pored", "iznad", "ispod", "ispred", "iza", "preko", "protiv",
        "prema", "zbog", "osim", "umjesto", "umesto", "nakon", "prije", "pre", "poslije", "posle", "blizu", "izvan",
        "unutar", "tijekom", "tokom", "prilikom", "povodom", "unatoč", "uoči", "vezi", "slučaju",
    ];
    // Forms of the first and the second person: "you" cannot be their object
    // beside another one, or at all
    #[rustfmt::skip]
    const I_OR_YOU: &[&str] = &[
        "sam", "smo", "nisam", "nismo", "ću", "ćemo", "neću", "nećemo", "bih", "bismo", "si", "ste", "nisi", "niste",
        "ćeš", "ćete", "nećeš", "nećete", "jesi", "vidim", "vidiš", "vidite", "gledam", "gledaš", "slušam", "slušaš",
        "čitam", "čitaš", "imam", "imaš", "imate", "nemam", "nemaš", "nemate", "volim", "voliš", "volite", "poznajem",
        "poznaješ", "poznajete", "znam", "znaš", "znate", "želim", "želiš", "želite", "mrzim", "trebam", "trebaš",
        "razumijem", "razumem", "podržavam", "prihvaćam", "prihvatam", "prihvaćate", "pratim", "pratiš", "koristim",
        "koristiš", "koristite", "smišljate", "pamtim", "kupujem", "nosim", "nosiš", "tražim", "tražiš",
    ];
    #[rustfmt::skip]
    const COMMANDS: &[&str] = &[
        "pogledaj", "pogledajte", "vidi", "zatvori", "zatvorite", "otvori", "otvorite", "uzmi", "uzmite", "donesi",
        "donesite", "daj", "dajte", "ostavi", "ostavite", "baci", "bacite", "obriši", "obrišite", "izbriši",
        "izbrišite", "makni", "maknite", "pročitaj", "pročitajte", "poslušaj", "zaboravi", "zaboravite", "skini",
        "pošalji", "pošaljite", "spremi", "spremite", "stavi", "stavite", "kupi", "probaj", "nađi", "pronađi",
        "riješi", "reši", "promijeni", "popravi", "izbaci", "provjeri", "proveri", "provjerite", "proverite",
        "operi", "pojedi", "ugasi", "pusti", "isključi", "uključi", "očisti", "sakrij", "vrati", "prodaj", "premjesti",
        "kopiraj", "preuzmi", "instaliraj", "pokaži", "pokažite", "dodaj", "dodajte",
    ];
    // čelnik te zemlje, članica te stranke
    #[rustfmt::skip]
    const OF_A_BODY: &[&str] = &[
        "čelnik", "čelnika", "čelnici", "predsjednik", "predsjednika", "predsednik", "predsednika", "predsjednica",
        "premijer", "premijera", "ministar", "ministra", "vlada", "vlade", "vladu", "vlasti", "građani", "građana",
        "građanima", "pripadnik", "pripadnici", "pripadnika", "član", "članovi", "članova", "članica", "članstva",
        "članstvo", "predstavnik", "predstavnici", "predstavnika", "ulaska", "ulazak", "pristupanje", "policije",
        "policija", "vojska", "vojske", "povijest", "povijesti", "istorija", "istorije", "dio", "deo", "dijelu", "delu",
        "većina", "lider", "lidera", "lideri", "vođa", "vođe", "direktor", "glasnogovornik", "portparol", "parlament",
        "parlamenta", "granice", "granica", "teritorij", "teritoriju", "teritorija", "stanovnici", "stanovnika",
        "državljani", "državljanin", "državljanina", "poslova", "sudionici", "učesnici", "gospodarstvo", "ekonomija",
        "ekonomije", "ime", "granicama", "okviru", "sklopu", "nositelji", "zakoni", "zastava", "kraj", "kraju",
    ];
    #[rustfmt::skip]
    const BODIES: &[&str] = &[
        "zemlje", "države", "stranke", "organizacije", "tvrtke", "kompanije", "firme", "institucije", "regije",
        "republike", "grupe", "skupine", "udruge", "zajednice", "epohe", "partije", "agencije", "pokrajine",
    ];
    #[rustfmt::skip]
    const POSSESSED: &[&str] = &[
        "autor", "autorica", "vlasnik", "vlasnica", "naslov", "cijena", "cena", "ime", "kraj", "početak", "sredina",
        "većina", "dio", "deo", "sadržaj", "tema", "junak",
    ];
    // What stands before those things and never before "you" and a noun
    #[rustfmt::skip]
    const BEFORE_THOSE: &[&str] = &[
        "je", "se", "nema", "nemaju", "upravo", "samo", "baš", "barem", "duž", "poput", "tiče", "putem", "smislu",
        "duhu", "svrhu", "polovicu", "polovica", "polovinu", "polovina", "trećina", "trećinu", "četvrtina",
        "četvrtinu", "većinu", "ostatak", "početkom", "krajem", "sredinom", "znači", "znače", "nalogu", "strane",
    ];
    const TIMES: &[&str] = &["godine", "večeri", "noći"];
    const TIME_UNITS: &[&str] =
        &["mjesec", "mjeseci", "mjeseca", "mesec", "meseci", "meseca", "dan", "dani", "dana", "li"];
    const MODALS: &[&str] = &[
        "želim", "želiš", "želi", "mogu", "možeš", "može", "treba", "trebam", "moram", "moraš", "mora", "ću", "ćeš",
        "će", "bih", "bi", "nemoj", "nemojte", "kako", "teško", "lako", "potrebno", "moguće", "morate", "možete",
        "želite", "prestani",
    ];
    const JOINING: &[&str] = &["da", "kad", "kada", "ako", "jer", "što", "dok", "li"];
    if a.is(-1, &["jedne"]) {
        return false; // jedne te iste
    }
    let noun_like = |by: isize| {
        a.word(by).is_some_and(|w| {
            (w.len() > 3 && ends_with(w, "e") && !is_one_of(w, NOT_NOUNS))
                || is_one_of(w, &["stvari", "riječi", "reči", "noći", "večeri", "vijesti", "vesti", "vlasti", "misli"])
        })
    };
    // Te su godine, Te je noći, a te su analize
    let mut by = 1;
    let clitic = a.is(1, &["su", "bi", "će", "nam", "mi", "im", "vam", "mu", "joj", "se", "je", "sam", "smo"]);
    if clitic && (opens || a.is(-1, &["a", "i"])) {
        by += 1;
    }
    let first = by;
    while by < 4
        && !a.is(by, NOUNS)
        && (a.is(by, ADJECTIVES)
            || (a.ends(by, &["ske", "čke", "ške"]) && noun_like(by + 1))
            || (a.ends(by, &["ne", "ive", "aste", "ovite"]) && a.is(by + 1, NOUNS)))
    {
        by += 1;
    }
    let noun = a.is(by, NOUNS) || a.is(by, OBJECTS);
    if a.word(-1).is_none() {
        return opens && (noun || ((first == 1 || a.is(1, &["su"])) && noun_like(first)));
    }
    if a.is(-1, PREPOSITIONS) {
        return noun || noun_like(1) || a.is(1, ADJECTIVES) || a.is(1, &["strane"]);
    }
    if a.is(1, &["naopake"]) {
        return true;
    }
    if !noun || (a.is(by, VERBS_TOO) && by == first && !(a.is(-1, &["sve"]) && !a.is(by, &["boli"]))) {
        return false;
    }
    if a.is(1, TIMES) || a.is(1, &["vrste"]) {
        return !a.is(-1, JOINING) && !a.is(-1, TIME_UNITS) && !a.is(-1, TIMES);
    }
    if a.is(-1, &["i", "a", "ni", "čak", "sve", "svih", "ove", "oko"]) || a.is(-1, COMMANDS) {
        return true;
    }
    // Izgovaram te riječi, Radim te stvari: the first person of any verb (the accent queue of
    // 30 December 2026, I-339). Not problem te zemlje, s njim te žene
    let i_do = a.ends(-1, &["am", "em", "im", "amo", "emo", "imo"])
        && a.word(-1).is_some_and(|w| w.len() > 3)
        && !a.is(-1, &["osam", "kojim", "kojem", "njim", "njem", "svojim", "drugim", "samo", "ovim", "onim", "svim"])
        && !a.is(-2, PREPOSITIONS);
    // The pronoun stands before je and se: ponovio je te riječi, da se te banke spoje; and
    // nema te bojazni, upravo te dvije zemlje, slanjem te poruke, u smislu te riječi
    if (i_do && !a.is(by, &["ljubavi", "ljudi", "curice"])) || a.is(-1, BEFORE_THOSE) || a.ends(-1, &["nju", "njem"]) {
        return true;
    }
    // koja će te informacije pružiti, kako bi te ciljeve ostvarili; but will the women see you
    #[rustfmt::skip]
    const PEOPLE: &[&str] = &[
        "žene", "djevojke", "devojke", "majke", "bake", "kolege", "sestre", "gospođe", "susjede", "susede", "kćeri",
        "ćerke", "curice", "ptice", "mačke", "životinje", "osobe", "ljudi",
    ];
    if a.is(-1, &["će", "bi"]) && !a.is(by, PEOPLE) {
        return true;
    }
    // Donesi mi te papire, Ne diraj te žice, Vidiš li te ljude?
    let told = (a.is(-1, DATIVES) && a.is(-2, COMMANDS)) || (a.is(-2, &["ne"]) && a.ends(-1, &["aj", "uj", "ij"]));
    let asks_you = a.is(-1, &["li"]) && a.ends(-2, &["aš", "eš", "iš"]);
    // Sviđaju mi se te cipele, Bojim se te bolesti
    let itself = a.is(-1, &["se"]) && (a.is(-2, DATIVES) || a.ends(-2, &["bojim", "sjećam", "sećam", "boji", "sjeća"]));
    // Autor te knjige je nepoznat
    let of_one = a.i == 1 && a.is(-1, POSSESSED);
    if told || asks_you || itself || of_one || a.is(-1, &["koštaju", "izgledaju"]) {
        return true;
    }
    if a.is(-1, I_OR_YOU) {
        // Volim te ljubavi, Molim te ljudi
        return !a.is(by, &["ljubavi", "ljudi", "curice"]);
    }
    // Gdje su te knjige? Jesu li te cipele nove? but Bole li te noge?
    let asked = ["gdje", "gde", "odakle", "čije", "kakve", "koje", "tko", "ko", "što", "šta"];
    let whose = a.is(-1, &["su"]) && a.is(-2, &asked);
    let zvali = a.spelling[a.i..].iter().any(|w| w.len() > 3 && ends_with_any(w, &["ali", "ile", "ili", "ale"]));
    if (whose && !zvali) || (a.is(-1, &["li"]) && a.is(-2, &["jesu"])) {
        return true;
    }
    if a.is(by, OBJECTS) && a.is(-1, JOINING) {
        return !a.is(-1, &["li"]);
    }
    if a.is(-1, OF_A_BODY) && a.is(by, BODIES) {
        return true;
    }
    // Vidio je te slike, Želim vidjeti te ljude
    let before = &a.spelling[..a.i];
    let auxiliary = before.iter().any(|w| is_one_of(w, &["je", "si", "sam", "nije", "nisam", "bi", "bih"]));
    let participle = a.ends(-1, &["ao", "io", "uo", "eo", "ala", "ila", "ela", "ula"])
        && !a.is(
            -1,
            &["posao", "kao", "dio", "deo", "cijela", "cela", "bijela", "bela", "sala", "hala", "skala", "šala"],
        );
    let infinitive = a.ends(-1, &["ati", "iti", "eti", "uti", "ći"])
        && !a.is(-1, &["sati", "rezultati", "kandidati", "aparati", "kući", "noći", "moći", "pomoći", "sreći"]);
    (auxiliary && participle) || (infinitive && (a.i == 1 || before.iter().any(|w| is_one_of(w, MODALS))))
}

/// kȏd, the code: at the end of its clause (Unesite kod), before a word that
/// is no genitive (kod je, kod koji, kod za, kod prihvaćen), and after the
/// adjectives and abbreviations of codes (programski kod, QR kod, bar kod)
/// unless a person follows (kod mene, kod Ane).
fn code_not_at(a: Around, words: &[Word]) -> bool {
    #[rustfmt::skip]
    const NEXT: &[&str] = &[
        "je", "se", "nije", "nisu", "će", "neće", "bi", "koji", "kojim", "kojemu", "i", "za", "u", "na", "iz", "s",
        "sa", "od", "do", "kako", "ako", "gdje", "gde", "pa", "ali", "kad", "radi", "funkcionira", "funkcioniše",
        "sadrži", "može", "treba", "vrijedi", "važi", "vredi", "postoji", "piše", "nalazi", "prikazuje", "omogućuje",
        "omogućava", "prolazi", "ne", "ovdje", "ovde", "ispod", "iznad", "ima", "nema", "istječe", "ističe", "poslat",
        "stiže", "stigne", "telefonom", "mobitelom", "skenerom", "kamerom", "jednom", "mi", "ti", "mu", "joj", "nam",
        "vam", "im", "čim", "ni",
    ];
    #[rustfmt::skip]
    const KINDS: &[&str] = &[
        "programski", "izvorni", "strojni", "mašinski", "binarni", "sigurnosni", "bezbednosni", "aktivacijski",
        "aktivacioni", "verifikacijski", "verifikacioni", "promotivni", "poštanski", "pristupni", "pozivni", "crtični",
        "jedinstveni", "izvršni", "morseov", "swift", "svift",
    ];
    // Read as words; unlike the adjectives they can end before a preposition
    const SHORT_NAMES: &[&str] = &["pin", "puk", "zip", "bar"];
    const ENTERED: &[&str] = &[
        "unesite",
        "unesi",
        "upišite",
        "upiši",
        "upotrijebite",
        "upotrijebi",
        "upotrebite",
        "iskoristite",
        "iskoristi",
    ];
    #[rustfmt::skip]
    const DIGITS: &[&str] = &[
        "nula", "jedan", "dva", "tri", "četiri", "pet", "šest", "sedam", "osam", "devet", "deset", "sto", "tisuću",
        "hiljadu",
    ];
    const PERSON: &[&str] = &["mene", "tebe", "sebe", "njega", "nje", "nas", "vas", "njih", "kuće"];
    // bar kod roditelja, u bar kod plaže: at least at, a bar by
    #[rustfmt::skip]
    const SOMEBODY: &[&str] = &[
        "babe", "bake", "brata", "curice", "dece", "deda", "dečka", "djece", "djeda", "doktora", "drugih", "drugoga",
        "frizera", "frizerke", "komšija", "komšije", "lekara", "liječnika", "ljekara", "ljudi", "majke", "mame",
        "mlađih", "mog", "moje", "mojeg", "mojih", "muškaraca", "muža", "naše", "naših", "nekih", "nekoga", "oca",
        "odraslih", "onih", "ostalih", "ovih", "prijatelja", "prijateljice", "roditelja", "sestre", "starijih",
        "strica", "susjeda", "susjede", "svog", "svoje", "svojih", "tate", "tetke", "tvog", "tvoje", "tvojih",
        "ujaka", "većine", "zubara", "žena", "žene",
    ];
    #[rustfmt::skip]
    const SOMEWHERE: &[&str] = &[
        "bolnice", "crkve", "fakulteta", "hotela", "jezera", "kina", "kolodvora", "luke", "marine", "mora", "mosta",
        "parka", "pijace", "plaže", "posla", "pošte", "reke", "rijeke", "stadiona", "stanice", "trga", "tržnice",
        "zgrade", "škole",
    ];
    if a.word(1).is_none() {
        return true;
    }
    let named = words[a.i + 1].capitalized && !words[a.i + 1].all_caps;
    // pozivni kod Hrvatske: the adjective needs its noun
    if a.is(-1, KINDS) {
        return true;
    }
    let at = a.is(1, SOMEBODY) || a.is(1, SOMEWHERE) || a.is(-2, &["u"]);
    if named || a.is(1, PERSON) || (a.is(-1, &["bar", "puk"]) && at) {
        return false;
    }
    let said_of_it = a.ends(1, &["en", "an", "ao"]) && a.word(1).is_some_and(|w| w.len() > 4) && !a.is(1, &["kakao"]);
    let number = a.is(1, DIGITS) || a.ends(1, &["deset", "naest", "sto", "tisuća", "hiljada"]);
    // QR, HTML, PIN: read by their letters
    let letters = a.i > 1
        && words[a.i - 1].letter_name
        && words[a.i - 2].letter_name
        && [("ku", "er"), ("em", "el"), ("em", "es"), ("es", "es"), ("te", "pe"), ("ve", "ve")]
            .iter()
            .any(|&(x, y)| a.is(-2, &[x]) && a.is(-1, &[y]));
    a.is(1, NEXT)
        || said_of_it
        || letters
        || a.is(-1, SHORT_NAMES)
        || a.is(-1, ENTERED)
        || (a.is(1, &["više"]) && a.is(2, &["ne", "nije", "nisu"]))
        // Pošalji kod ponovno; but kod ponovno izabranih
        || (a.is(1, &["ponovno", "ponovo", "ručno", "odmah"]) && a.word(2).is_none())
        || (a.is(-1, &["genetski"]) && !a.is(1, SOMEBODY))
        || (number && a.is(-1, &["vaš", "tvoj", "moj", "taj", "ovaj", "novi", "unesite", "unesi"]))
}

/// The noun misao in the forms spelled misli: mȋsli, and the genitive plural
/// míslī (mojih misli, bez misli). None where it is the verb.
fn thoughts(a: Around) -> Option<(usize, Accent, bool)> {
    #[rustfmt::skip]
    const KINDS: &[&str] = &[
        "besmislene", "brižne", "crne", "depresivne", "dobre", "duboke", "glavne", "glupe", "iste", "izgovorene",
        "jasne", "lepe", "lijepe", "ljudske", "loše", "lude", "moje", "mračne", "mudre", "najdublje",
        "najpozitivnije", "nametljive", "naopake", "naše", "negativne", "neke", "neugodne", "nečije", "nečiste",
        "njegove", "njene", "njezine", "njihove", "nove", "onakve", "one", "opsesivne", "ovakve", "ove", "poslednje",
        "posljednje", "pozitivne", "prljave", "prve", "razne", "ružne", "skrivene", "slične", "slobodne", "sopstvene",
        "stare", "suicidalne", "svoje", "tajne", "takve", "tamne", "te", "teške", "tmurne", "tuđe", "tužne", "tvoje",
        "vaše", "vedre", "velike", "vesele", "vlastite", "zadnje", "zle", "čije", "čudne",
    ];
    #[rustfmt::skip]
    const OF_THOUGHTS: &[&str] = &[
        "mojih", "tvojih", "svojih", "njegovih", "njezinih", "njenih", "njihovih", "naših", "vaših", "loših", "crnih",
        "ružnih", "lijepih", "lepih", "vedrih", "pozitivnih", "negativnih", "takvih", "ovakvih", "dobrih", "mračnih",
        "teških", "tužnih", "tajnih", "skrivenih", "dubokih", "opsesivnih", "ljudskih", "vlastitih", "sopstvenih",
        "ovih", "nametljivih", "prljavih", "tmurnih", "mudrih", "čudnih",
    ];
    #[rustfmt::skip]
    const GOVERNS: &[&str] = &[
        "bez", "nekoliko", "bezbroj", "pomoću", "od", "iz", "tijek", "tijeka", "tok", "toka", "vlak", "čitanje",
        "čitanja", "čitač", "slijed", "vrtlog", "bujica", "struja", "hrpa", "gomila", "mnoštvo", "pun", "puna", "puni",
        "snaga", "moć", "zbirka", "razmjena", "izmjena", "riznica",
    ];
    const READS: &[&str] = &["čitati", "čita", "čitaš", "čitam", "pročitao", "pročitala", "čitao", "čitala", "čitate"];
    #[rustfmt::skip]
    const OBJECT_OF: &[&str] = &[
        "pročistiti", "sabrati", "saberi", "srediti", "sredi", "usmjeri", "usmjeravam", "podijeliti", "podeliti", "u",
        "kroz", "za", "između", "među", "skrene", "skrenuti", "skrenuo",
    ];
    const NEXT: &[&str] = &["su", "nisu", "bivaju", "lete", "koje", "naviru", "lutaju", "dolaze", "roje"];
    #[rustfmt::skip]
    const JOINED: &[&str] = &[
        "osjećaji", "osjećaje", "osećanja", "osjećanja", "osećaji", "osećaje", "sjećanja", "sećanja", "riječi", "reči", "djela",
        "dela", "dijela", "slike", "ideje", "emocije", "želje", "molitve", "snovi", "snove", "osjećaja", "osećaja",
    ];
    const NOUN: Option<(usize, Accent, bool)> = Some((0, Accent::Falling, true));
    const PLURAL: Option<(usize, Accent, bool)> = Some((0, Accent::Rising, true));
    // On te misli prevariti, Ove misli prodati, On loše misli o meni
    let infinitive = a.word(1).is_some_and(|w| w.len() > 4 && ends_with_any(w, &["ti", "ći"]));
    if infinitive
        || a.is(1, &["da", "kako", "li", "što", "kao"])
        || (a.is(1, &["o", "na", "za"]) && a.is(-1, &["te", "loše", "sve", "neke", "druge"]))
    {
        return None;
    }
    // Većina naših misli drukčije
    let some_of = a.is(-2, &["većina", "pola", "nitko", "niko", "netko", "neko", "jedan", "jedna", "dio", "deo"]);
    let many = a.is(-1, &["mnogo", "puno", "previše"]) && a.is(1, &["koje"]);
    let counted = a.is(-1, COUNTING_NUMBERS) && !a.is(-1, &["sto"]) && !a.is(-2, &["njih", "nas", "vas"]);
    if (a.is(-1, OF_THOUGHTS) && !some_of) || a.is(-1, GOVERNS) || counted || many {
        return PLURAL;
    }
    let locative = a.ends(-1, &["oj"]) && a.is(-2, &["u", "na", "o", "po", "pri", "prema"]);
    let read = a.is(-1, READS) || (a.is(-1, DATIVES) && a.is(-2, READS));
    let ours = a.is(-1, &["su", "nisu"]) && a.is(-2, &["naše", "moje", "tvoje", "vaše", "njihove", "njegove", "sve"]);
    let mine = a.is(-1, DATIVES) && a.is(-2, &["su"]);
    let gathered = a.is(-1, &["je", "sam"]) && a.is(-2, &["sabrao", "sabrala"]);
    let wander = a.is(1, DATIVES) && a.is(2, &["lutaju", "lete", "odlutaju", "bježe", "beže", "naviru"]);
    let joined = (a.is(1, &["i"]) && a.is(2, JOINED)) || (a.is(-1, &["i"]) && a.is(-2, JOINED));
    let after = a.is(1, NEXT) && !a.is(-1, &["on", "ona", "tko", "ko", "netko", "neko", "što"]);
    let noun = a.is(-1, KINDS)
        || a.is(-1, OBJECT_OF)
        || after
        || locative
        || mine
        || gathered
        || read
        || ours
        || wander
        || joined;
    if noun { NOUN } else { None }
}

/// vȍdē of voditi: after who leads (koji vode, me vode), before what is led
/// (vode računa, vode ljubav, vode psa) and of roads (svi putovi vode u Rim);
/// else the water, vòdē, which mi, ti and se stand before as well (daj mi
/// vode, bojim se vode).
fn they_lead(a: Around) -> bool {
    #[rustfmt::skip]
    const LED: &[&str] = &[
        "bake", "bitke", "bitku", "blog", "borbe", "borbu", "brigu", "decu", "dete", "dijalog", "dijete", "djecu",
        "dnevnik", "društvo", "državu", "ekipu", "emisiju", "evidenciju", "firmu", "glavnu", "glazbu", "goste",
        "grupu", "hotel", "istragu", "kafić", "kampanju", "knjige", "kompaniju", "kćer", "ljubav", "momčad", "obrt",
        "polemiku", "politiku", "poslovanje", "pregovore", "projekat", "projekt", "projekte", "psa", "pse",
        "radionice", "radionicu", "rasprave", "raspravu", "rat", "ratove", "razgovore", "računa", "račune",
        "restoran", "reč", "riječ", "sina", "spor", "sporove", "stranku", "svađe", "tečaj", "turiste", "tvrtku",
        "udrugu", "zemlju", "ćerku", "školu",
    ];
    const TALKS: &[&str] = &[
        "pregovori",
        "razgovori",
        "rasprave",
        "bitke",
        "borbe",
        "ratovi",
        "postupci",
        "polemike",
        "debate",
        "sporovi",
        "istrage",
    ];
    #[rustfmt::skip]
    const ROADS: &[&str] = &[
        "putovi", "putevi", "ceste", "autoceste", "staze", "stepenice", "stube", "vrata", "tragovi", "ulice",
        "prolazi", "hodnici", "tračnice", "pruge", "linkovi", "drumovi", "mostovi", "tuneli", "koraci", "poveznice",
    ];
    #[rustfmt::skip]
    const OF_WATER: &[&str] = &[
        "nestašica", "nestašice", "nestašicu", "cijena", "cijene", "cijenu", "cena", "cene", "cenu", "kvaliteta",
        "kvalitete", "nedostatak", "čaša", "čašu", "čaše", "boca", "bocu", "boce", "litra", "litru", "litara", "malo",
        "puno", "dosta", "više", "manje", "previše", "dovoljno", "koliko",
    ];
    // Said of water: vode ima, vode nema, vode su
    #[rustfmt::skip]
    const OF_IT: &[&str] = &[
        "ima", "nema", "imaju", "nemaju", "bude", "je", "nije", "su", "nisu", "treba", "trebaju", "nedostaje", "fali",
        "piju", "koje", "koja", "u",
    ];
    let preposition = |by: isize| a.is(by, QUEUE_PREPOSITIONS);
    if preposition(-1) || a.is(-1, OF_WATER) || (a.is(-1, &["koje", "one", "ove", "te"]) && preposition(-2)) {
        return false;
    }
    // vode veliku borbu, vode toliko neizvjesnu borbu; not: vode izaziva spor
    let between = |by: isize| {
        a.is(by, &["svoje", "moje", "naše", "svoj", "novi", "mali"])
            || a.word(by).is_some_and(|w| w.len() > 3 && ends_with_any(w, &["u", "o", "e"]) && !ends_with(w, "je"))
    };
    let led = a.is(1, LED) || (between(1) && (a.is(2, LED) || (between(2) && a.is(3, LED))));
    if led {
        return true;
    }
    if a.is(-1, &["se", "trenutno"]) || a.is(1, &["se"]) {
        return a.spelling[a.i + 1..].iter().any(|w| is_one_of(w, TALKS));
    }
    if a.is(1, &["ga", "me", "ih", "nas", "vas", "ju"]) || a.is(1, &["li"]) && a.is(2, &["te", "ga", "me", "ih", "vas"])
    {
        return a.i == 0 || a.is(-1, &["da", "kad", "kada", "ako", "dok", "i"]);
    }
    if a.is(-1, ROADS) {
        let to = &["u", "na", "do", "ka", "k", "prema", "iz", "kroz", "od", "preko", "gore", "dolje", "dole", "ravno"];
        return a.is(1, to);
    }
    if a.is(-1, &["domaći", "gosti", "hrvati", "vatreni"]) && (a.is(1, &["jedan", "dva", "tri", "četiri", "sa", "s"]))
    {
        return true;
    }
    let who = a.is(-1, &["koji", "koja", "kojim", "kojima", "kamo", "kuda", "ne", "ih", "ga", "me", "ju", "sobom"])
        || (a.is(-1, &["i"]) && a.is(-2, &["ih", "ga", "me"]));
    if who {
        return !a.is(1, &["ima", "nema", "imaju", "nemaju", "bude", "je", "nije", "treba"]);
    }
    let they = a.is(-1, &["da", "svi", "koje", "one"])
        || (a.is(-1, &["oni"]) && (a.i == 1 || a.is(-2, &["i", "a", "da", "ako", "kad", "jer", "dok"])));
    they && !a.is(1, OF_IT)
}

/// žȉva, the metal: beside another metal, with a thermometer, and in the
/// phrases of its own (milimetara žive, trovanje živom, živa je tekući metal);
/// but oni žive od metala, živa ograda.
fn mercury(a: Around) -> bool {
    #[rustfmt::skip]
    const METALS: &[&str] = &[
        "olovo", "olova", "olovom", "kadmij", "kadmija", "kadmijum", "kadmijuma", "arsen", "arsena", "arsenom",
        "srebro", "srebra", "zlato", "zlata", "azbest", "azbesta", "amalgam",
    ];
    const GAUGES: &[&str] = &["toplomjer", "toplomer", "termomet", "tlakomjer", "tlakomer", "baromet"];
    const SPILT: &[&str] = &["iscurila", "procurila", "isparila", "prosula", "razlila"];
    const IS: &[&str] = &["tekući", "tečni", "metal", "otrovna", "kemijski", "hemijski", "element", "teški"];
    #[rustfmt::skip]
    const AMOUNTS: &[&str] = &[
        "milimetara", "milimetar", "milimetra", "milimetri", "milimetre", "pare", "para", "količina", "količine",
        "količinu", "količini", "koncentracija", "koncentracije", "koncentraciju", "sadržaj", "razina", "razine",
        "razinu", "kapljica", "kapljice", "kapi", "kap", "stupac", "stupca", "emisija", "emisije", "ispuštanje",
    ];
    #[rustfmt::skip]
    const HOLDS: &[&str] = &[
        "sadrži", "sadrže", "sadržavati", "sadržava", "sadržavaju", "sadržati", "ispušta", "ispuštaju", "prosuo",
        "prosula",
    ];
    const POISONED: &[&str] = &[
        "trovanje",
        "trovanja",
        "trovanju",
        "otrovan",
        "otrovana",
        "otrovani",
        "zagađen",
        "zagađena",
        "zagađeno",
        "onečišćen",
        "onečišćena",
        "onečišćeno",
        "kontaminirana",
        "kontaminiran",
    ];
    let joined = (a.is(-1, &["i", "ili"]) && a.is(-2, METALS)) || (a.is(1, &["i", "ili"]) && a.is(2, METALS));
    let gauge = a.anywhere(GAUGES);
    if joined {
        return true;
    }
    if a.is(0, &["žive"]) {
        return a.is(-1, AMOUNTS) || (gauge && a.is(-1, &["iz", "od", "bez"]));
    }
    if a.is(0, &["živu"]) {
        return gauge || a.is(-1, HOLDS);
    }
    if a.is(0, &["živom"]) {
        return gauge || a.is(-1, POISONED);
    }
    let alive = a.is(-1, &["sam", "si", "ostala", "još", "jedva"]) || a.is(1, &["sam", "si"]);
    (gauge && !alive) || (a.is(1, &["je"]) && a.is(2, IS)) || (a.is(-1, &["je"]) && a.is(-2, SPILT))
}

/// rȁsulo of rasuti, beside its se: Rasulo se lišće, lišće se rasulo; but
/// dogodilo se rasulo, rasulo se širi, the noun.
fn scattered(a: Around) -> bool {
    #[rustfmt::skip]
    const GOES_ON: &[&str] = &[
        "širi", "nastavlja", "nastavi", "produbljuje", "vidi", "osjeća", "oseća", "događa", "nazire", "sprema",
        "dogodi", "stvara", "zove", "će", "dogodilo",
    ];
    if a.is(1, &["se"]) {
        return !a.is(2, GOES_ON);
    }
    let whether = a.is(-2, &["ako", "kad", "kada", "da"]) && (a.is(1, GOES_ON) || a.is(1, &["ne", "smiri", "stiša"]));
    a.is(-1, &["se"]) && !whether && !a.is(-2, GOES_ON) && !a.ends(-2, &["ilo", "alo", "elo", "ulo"])
}

/// šȗmā, of the forests, and šȗma, of the noise, are both genitives, long
/// beside the nominative šȕma: Some(true) for the noise, None for the
/// nominative.
fn genitive_of_noise_or_forests(a: Around) -> Option<bool> {
    let heard = a.anywhere(HEARD_THROUGH);
    let noise = (a.ends(-1, &["og", "eg"]) && !a.is(-1, &["bog", "drug", "zbog"]))
        || a.is(-1, NOISE)
        || (a.is(-1, &["i"]) && (a.begins(-2, &["signal"]) || a.is(-2, &["buke", "zvuka", "brujanja"])))
        || a.is(1, &["vjetra", "vetra", "valova", "talasa"]);
    // Nema više šuma, čuje se više šuma; but tu više šuma ne raste
    let more = a.is(-1, &["više"])
        && (heard
            || a.is(
                -2,
                &["nema", "nemam", "nemamo", "ima", "imam", "imamo", "imaju", "bez", "još", "sve", "puno", "mnogo"],
            )
            || a.begins(-3, &["čuj"]));
    // poništavanjem šuma, uništavanja šuma: a verbal noun governs a genitive
    let verbal = a.ends(-1, &["anje", "anja", "anju", "anjem", "enje", "enja", "enju", "enjem"])
        && !a.is(-1, &["skretanja", "imanja", "putovanja", "svitanja", "naselja", "predanja"]);
    let governed = more
        || verbal
        || (a.is(-1, &["li"]) && a.is(-2, &["ima", "imate", "imaš"]))
        || (a.is(-1, &["dan", "dana"]) && a.begins(-2, &["međunarodn", "svjetsk", "svetsk"]))
        || a.of_several()
        || a.is(-1, FORESTS)
        || a.is(-1, HOW_MUCH)
        || (a.is(-1, &["i"]) && a.is(-2, &["poljoprivrede"]));
    (noise || governed).then_some(noise || heard)
}

/// u šȕmi, the forest: after a preposition or an adjective in -oj, also with
/// "se" between (u mračnoj mi se šumi; šumiti has no se), and beside a verb of
/// the dative. Everywhere else "šumi" is the verb: voda šúmī.
fn in_the_forest(a: Around, opens: bool) -> bool {
    #[rustfmt::skip]
    const BEFORE: &[&str] = &[
        "u", "po", "na", "o", "pri", "prema", "k", "ka", "se", "blizu", "nasuprot", "unatoč", "usprkos", "nadomak",
        "zahvaljujući", "hvala",
    ];
    #[rustfmt::skip]
    const NOT_ADJECTIVES: &[&str] = &[
        "moj", "tvoj", "svoj", "stroj", "roj", "boj", "broj", "znoj", "njoj", "joj", "sloj", "spoj", "kroj", "loj",
    ];
    // u grmlju, livadama, šumi; u polju i šumi
    let listed = (a.i == 0 && !opens && (a.word(1).is_none() || a.is(1, &["i", "ili"])))
        || (a.is(-1, &["i", "ili", "ni", "te"])
            && (a.is(-3, BEFORE) || a.is(-4, BEFORE))
            && !a.is(-3, &["se"])
            && a.ends(-2, &["i", "u", "ama", "ima"]));
    listed
        || a.is(-1, BEFORE)
        || (a.ends(-1, &["oj"]) && !a.is(-1, NOT_ADJECTIVES))
        || a.begins(
            -1,
            &[
                "štet",
                "prijet",
                "pomaž",
                "pomog",
                "pripad",
                "približ",
                "približav",
                "vjeruj",
                "veruj",
                "nanes",
                "nanijet",
                "nanet",
            ],
        )
        || a.is(1, &["se", "prijeti", "prijete", "preti", "prete", "pripada", "pripadaju"])
}

/// šúmē, they rustle, beside šȕme, the forests: next to what makes the sound
/// (valovi šume, šume mi uši), and in the wind (jele šume na vjetru).
fn they_rustle(a: Around) -> bool {
    #[rustfmt::skip]
    const SOUNDERS: &[&str] = &[
        "borovi", "hrastovi", "jablani", "mikrofoni", "potoci", "slapovi", "slušalice", "talasi", "uši", "valovi",
        "ventilatori", "vetrovi", "vjetrovi", "zvučnici", "jele", "smreke", "bukve", "topole", "breze", "lipe", "vrbe",
        "jasike", "jablanovi", "cijevi", "cevi",
    ];
    #[rustfmt::skip]
    const BETWEEN: &[&str] = &[
        "mi", "ti", "mu", "joj", "nam", "vam", "im", "tiho", "glasno", "lagano", "stalno", "jako", "samo", "opet",
        "još", "često", "uvijek", "uvek", "koji", "koje",
    ];
    a.is(-1, SOUNDERS)
        || (a.is(-1, BETWEEN) && (a.is(-2, SOUNDERS) || (a.is(-2, BETWEEN) && a.is(-3, SOUNDERS))))
        || a.is(1, SOUNDERS)
        || (a.is(1, BETWEEN) && a.is(2, SOUNDERS))
        || (a.is(1, &["na"]) && a.is(2, &["vjetru", "vetru", "povjetarcu", "povetarcu"]))
}

/// lúku of lȗk, the arc: izbjegava ga u širokom luku; not u crvenom luku
fn in_an_arc(a: Around) -> bool {
    #[rustfmt::skip]
    const ONIONS: &[&str] = &[
        "crvenom", "bijelom", "belom", "crnom", "mladom", "ljubičastom", "žutom", "zelenom", "srebrnom", "prženom",
        "sjeckanom", "seckanom", "nasjeckanom", "naseckanom", "dinstanom", "pirjanom", "karameliziranom", "svježem",
        "svežem", "domaćem", "kiselom", "sirovom", "pečenom",
    ];
    a.is(-2, &["u"]) && a.ends(-1, &["om", "em"]) && !a.is(-1, ONIONS)
}

/// What goes with the bow, and what is said of a bow, an arch or an arc: they
/// are lȗk, long like the harbour
const BOWS: &[&str] = &["strijel", "strel", "strjelic"];
const BENT: &[&str] = &["trijumf", "slavn", "gotičk", "kamen", "električ", "napet", "zategnut", "zglobn", "zidan"];

/// The onion's lȕka, lȕku, lȕkom. The harbour and the name are long in every
/// case (the maintainer's rule, ISSUES.md I-172), so the onion is what
/// something in the clause shows: a masculine adjective, since the harbour is
/// feminine (crvenog luka, bijelom luku, s bijelim lukom), a preposition the
/// harbour has another case after (po luku), how it is measured, and food.
fn onion(a: Around, name_after: bool) -> bool {
    #[rustfmt::skip]
    const FOOD: &[&str] = &[
        "ajvar", "alergi", "burek", "burger", "dinst", "doda", "ekstrakt", "frižider", "gljiv", "govedin", "grickal",
        "gul", "gulaš", "hamburger", "hladnjak", "hleb", "hljeb", "homeop", "isec", "iseck", "isjec", "isjeck",
        "ispec", "isprž", "izrež", "jagnjetin", "janjetin", "jestiv", "jetric", "kajgan", "kajmak", "kečap",
        "kilogram", "kobasic", "krastav", "krompir", "kruh", "krumpir", "kuh", "kuhinj", "kupus", "kuv", "lepinj",
        "ljušt", "lonac", "lonc", "majonez", "marinad", "maslinov", "mrkv", "musak", "nareza", "narež", "nareži",
        "naseck", "nasjeck", "ogul", "okus", "omlet", "paprik", "paradajz", "pasulj", "pavlak", "peci", "pecite",
        "peku", "pećnic", "pečurk", "piletin", "pirinč", "pirj", "pizz", "pljeskavic", "pogač", "pomeš", "pomiješ",
        "popirj", "poprž", "posad", "posađ", "posipa", "pospi", "povrć", "prebran", "prehlad", "prelij", "preparat",
        "preprž", "priprav", "propirj", "proprž", "prž", "punjen", "rajčic", "recept", "rern", "salat", "sarm",
        "sastoj", "seck", "sendvič", "senf", "sirup", "sirćet", "sjeck", "skuh", "skuv", "slanin", "smrd", "somun",
        "stavi", "stavlja", "svinjetin", "tanjir", "tanjur", "teletin", "testenin", "tjesten", "tunjevin", "ukus",
        "umac", "umak", "umeš", "umiješ", "variva", "varivo", "vegansk", "vegetarijan", "vinegret", "vrhnj", "zapec",
        "zarež", "zasad", "začin", "ćevap", "češnj", "čorb", "špaget", "šunk",
    ];
    #[rustfmt::skip]
    const FOOD_WORDS: &[&str] = &[
        "biber", "bibera", "celer", "celera", "gradele", "grah", "graha", "grahom", "jaja", "jaje", "jajima", "jede",
        "jedem", "jedemo", "jedeš", "jedi", "jedite", "jedu", "jela", "jelima", "jelo", "jelu", "jeo", "jesti",
        "juha", "juhe", "juhi", "juhom", "juhu", "limun", "limuna", "limunom", "med", "meda", "medom", "mesa",
        "mesnim", "meso", "mesom", "mesu", "miso", "ocat", "octa", "octom", "oči", "papar", "papra", "paprom",
        "peršin", "peršina", "peršinom", "pita", "pitom", "pitu", "pojedi", "pojela", "pojeo", "riža", "riže",
        "rižom", "rižu", "roštilj", "roštilja", "roštilju", "sir", "sira", "sirom", "sol", "soli", "solju", "sos",
        "sosa", "sosom", "sosu", "supa", "supe", "supi", "supom", "supu", "suze", "suzim", "tava", "tavi", "tavu",
        "tuna", "tune", "tunom", "tunu", "ulja", "ulje", "uljem", "ulju", "čaj", "čaja",
    ];
    #[rustfmt::skip]
    const HARBOUR: &[&str] = &[
        "aerodrom", "autocest", "autoput", "avion", "brod", "carin", "dizalic", "držav", "država", "dubin", "dunav",
        "gradnj", "gradov", "hrvatsk", "iskrc", "isplov", "izgrad", "izgradn", "jadran", "jaht", "jedr", "kapetan",
        "koncesij", "kontejner", "kopn", "lučk", "marin", "mornar", "nautič", "obal", "ostrv", "otoc", "otok",
        "plaž", "plov", "pomor", "povez", "pristaj", "pristan", "putnik", "putnič", "ravnatelj", "razvoj", "sidr",
        "slet", "tegljač", "teret", "terminal", "trajekt", "ukrc", "ulaganj", "uplov", "uprav", "upravlj",
        "vazduhoplov", "vazdušn", "zaliv", "zaljev", "zemlj", "zračn", "štrajk", "željez",
    ];
    #[rustfmt::skip]
    const HARBOUR_WORDS: &[&str] = &[
        "cesta", "ceste", "cestu", "grad", "grada", "gradom", "gradu", "mesta", "mesto", "mestu", "mjesta", "mjesto",
        "mjestu", "more", "morem", "morske", "moru", "promet", "prometa", "pruga", "pruge", "prugu", "rečne",
        "ribarske", "riječne", "sela", "selo", "trgovačke", "ugovor", "ugovora", "vojne",
    ];
    #[rustfmt::skip]
    const MEASURE: &[&str] = &[
        "berba", "berbu", "bez", "cena", "cenu", "cijena", "cijenu", "dag", "deka", "dkg", "donesi", "glavica",
        "glavice", "glavici", "glavicu", "gram", "grama", "guljenja", "guljenje", "ima", "imam", "jedem", "još",
        "kašika", "kašike", "kašiku", "kg", "kila", "kile", "kilu", "kolut", "koluti", "kolutići", "kolutove",
        "kolutovi", "komad", "komada", "komadić", "komadića", "kriška", "kriške", "kupi", "kupila", "kupio",
        "kupite", "kupiti", "ljuska", "ljuske", "ljušćenja", "ljušćenje", "malo", "miris", "nema", "nemam", "nemamo",
        "nemate", "nemaš", "od", "ploška", "ploške", "pola", "poput", "prah", "proizvođač", "proizvođača",
        "proizvođače", "proizvođači", "protiv", "red", "reda", "redova", "redove", "rezanja", "rezanje", "rezanju",
        "sadnja", "sadnju", "sorta", "sorte", "sortu", "treba", "trebam", "trebamo", "uzgajivač", "uzgajivača",
        "uzgajivači", "uzgoj", "vezica", "vezice", "vezicu", "volim", "vreća", "vreće", "vrećica", "vrećice",
        "vrećicu", "vreću", "zbog", "čen", "čena", "čeni", "češanj", "šalica", "šalice", "šalicu", "žlica", "žlice",
        "žlicu", "žličica", "žličice",
    ];
    #[rustfmt::skip]
    const OF_A_HARBOUR: &[&str] = &[
        "nova", "stara", "velika", "mala", "glavna", "ova", "ta", "ona", "jedna", "svaka", "naša", "vaša", "njihova",
        "neka", "koja", "prva", "druga", "najveća", "je", "između", "ulaz",
    ];
    // Razgovarao sam s lukom, s lukom sam išla: a person, in small letters
    const COMPANY: &[&str] = &["sam", "si", "smo", "ste", "se"];
    let any = |stems: &[&str], list: &[&str]| a.anywhere(stems) || a.spelling.iter().any(|w| is_one_of(w, list));
    let is = |list: &[&str]| a.is(0, list);
    if a.begins(-1, BENT) {
        return false;
    }
    let food = any(FOOD, FOOD_WORDS);
    // U avionu su nam dali sendvič bez luka, kamion pun luka
    let of_food = |by: isize| a.begins(by, FOOD) || a.is(by, FOOD_WORDS);
    let packed = a.begins(-2, &["kamion", "gajb", "sanduk", "vreć", "prikolic"]) && a.begins(-1, &["pun"]);
    let served = (of_food(-2) && a.is(-1, &["s", "sa", "bez", "od", "pun", "puna", "puno"])) || packed;
    // Ujutro luka miriše na sol; but kilogram luka je euro
    #[rustfmt::skip]
    const SAID_OF_IT: &[&str] = &[
        "je", "nije", "će", "neće", "bi", "se", "miriše", "radi", "spava", "živi", "izgleda", "postaje", "ostaje",
        "bila", "ima", "nudi", "vrvi", "čeka",
    ];
    let subject = a.is(1, SAID_OF_IT) && !a.is(-1, &["i"]) && !a.is(-1, MEASURE) && !of_food(-1);
    let harbour = name_after || any(HARBOUR, HARBOUR_WORDS);
    if is(&["luku"]) {
        // u luku, na luku is the harbour's accusative
        return (a.ends(-1, &["om", "em", "ome", "omu"]) && !a.is(-1, &["jednom", "sjedom"]))
            || a.is(-1, &["o", "po", "prema", "pri"])
            || (a.begins(-1, &["doda"]) && a.spelling.iter().any(|w| is_one_of(w, FOOD_WORDS)))
            || (a.is(-1, &["na"]) && food && !harbour);
    }
    if is(&["lukom"]) {
        if a.ends(-1, &["im"]) && !a.is(-1, &["njim"]) {
            return true;
        }
        // Sendvič na brodu bio je s lukom; but otok s lukom
        let place = a.begins(-2, HARBOUR) || a.is(-2, HARBOUR_WORDS);
        let with_food = a.is(-1, &["s", "sa"]) && food && !name_after && !place && !a.anywhere(&["povez", "upravlj"]);
        if served || with_food || (of_food(-2) && a.is(-1, &["i"])) {
            return true;
        }
        // starom lukom, zračnom lukom
        if harbour || (a.ends(-1, &["om"]) && !a.is(-1, FOOD_WORDS)) {
            return false;
        }
        let company = a.is(-2, COMPANY) || a.is(1, COMPANY);
        return food || (a.is(-1, &["s", "sa"]) && !company);
    }
    if served || (a.ends(-1, &["og", "eg"]) && !a.is(-1, &["zbog", "bog", "drug"])) {
        return true;
    }
    if harbour
        || subject
        || a.is(-1, OF_A_HARBOUR)
        || (a.ends(-1, &["ska", "čka", "ška", "čna", "tna", "dna", "vna", "lna", "jna", "rna"]) && !a.is(-1, MEASURE))
        || a.of_several()
        || (a.i == 0 && !a.is(1, &["i", "ili", "te"]))
    {
        return false;
    }
    food || a.is(-1, MEASURE) || (a.is(-1, &["li"]) && a.is(-2, &["ima", "imate", "imaš"]))
}

// end of the queue of 25 December 2026
/// "boli", "bole" are the cases of bȏl (the lexicon), and the present of
/// bòljeti (it hurts: bòlī, bòlē) where the words around make the verb
/// plain: a pronoun clitic right after it or before it, with at most
/// two adverbs between ("Boli me glava", "Boli li te?", "Što te boli?",
/// "Glava me jako boli"), "je" after it at the head of the clause ("Boli
/// je glava"), and before it negation, an adverb, a conjunction, a
/// stressed pronoun or a part of the body ("Ne boli", "To jako boli",
/// "Gdje boli?", "ako boli", "Mene boli glava", "Srce boli"). Never
/// within two words after a preposition ("bez boli", "zbog jake boli ga
/// je ...", "protiv te boli").
fn boli_is_verb(spelling: &[Vec<char>], i: usize) -> bool {
    const CLITICS: &[&str] = &["me", "te", "ga", "ju", "nas", "vas", "ih", "mi", "ti", "mu", "joj", "nam", "vam", "im"];
    const ADVERBS: &[&str] = &[
        "ne", "jako", "tako", "još", "stvarno", "užasno", "strašno", "baš", "uvijek", "uvek", "opet", "stalno", "isto",
        "sad", "sada", "često", "i", "dalje", "nimalo", "uopće", "uopšte",
    ];
    const CUES: &[&str] = &[
        "gdje",
        "gde",
        "kako",
        "što",
        "šta",
        "ako",
        "kad",
        "kada",
        "dok",
        "jer",
        "čim",
        "mene",
        "tebe",
        "njega",
        "nju",
        "njih",
        "glava",
        "srce",
        "noga",
        "ruka",
        "zub",
        "grlo",
        "trbuh",
        "želudac",
        "stomak",
        "uho",
        "duša",
        "koljeno",
        "rame",
        "vrat",
        "leđa",
        "noge",
        "ruke",
        "zubi",
        "oči",
        "uši",
        "koljena",
        "ramena",
        "prsa",
        "prst",
        "prsti",
        "kičma",
        "kralježnica",
        "bubreg",
        "bubrezi",
        "mišići",
        "zglobovi",
    ];
    const PREPOSITIONS: &[&str] = &[
        "u", "na", "o", "po", "pri", "bez", "od", "do", "zbog", "iz", "s", "sa", "za", "nakon", "protiv", "kroz",
        "pod", "nad", "pred", "među", "između", "uz", "prema", "usprkos", "unatoč", "poput",
    ];
    let count = spelling.len();
    let before = |back: usize| &spelling[i - back][..];
    if (1..=i.min(2)).any(|back| is_one_of(before(back), PREPOSITIONS)) {
        return false;
    }
    let after = if spelling.get(i + 1).is_some_and(|next| eq(next, "li")) { i + 2 } else { i + 1 };
    if spelling.get(after).is_some_and(|next| is_one_of(next, CLITICS))
        || (i == 0 && count > 1 && eq(&spelling[1], "je"))
    {
        return true;
    }
    for back in 1..=i.min(3) {
        // A clitic cannot open its clause: "Te boli" is the demonstrative
        if back < i && is_one_of(before(back), CLITICS) {
            return true;
        }
        if !is_one_of(before(back), ADVERBS) {
            break;
        }
    }
    i > 0 && (is_one_of(before(1), CUES) || (is_one_of(before(1), ADVERBS) && !eq(before(1), "i")))
}

/// The word takes the accent of the word after it, which leans on it.
fn take_accent(host: &mut Word, donor: &mut Word) {
    host.clitic = false;
    host.prominence = if donor.prominence > 0 { donor.prominence } else { 2 };
    host.stress = Some(0);
    host.accent = Accent::Rising;
    donor.clitic = true;
    donor.prominence = 0;
}

/// Sound changes inside words and clitic groups.
fn assimilate(ph: &mut Vec<Phone>, word_is_clitic: &[bool]) {
    let clitic = |phone: &Phone| word_is_clitic.get(usize::from(phone.word)).copied().unwrap_or(false);
    // True when two phones are pronounced without a word break
    let bound =
        |left: &Phone, right: &Phone| !right.word_pause && (left.word == right.word || clitic(left) || clitic(right));

    for i in (1..ph.len()).rev() {
        let right = ph[i];
        let left = &mut ph[i - 1];
        if !bound(left, &right) {
            continue;
        }
        // Regressive voicing assimilation between obstruents
        // (predsjednik -> [pretsjednik], s bratom -> [zbratom]).
        if left.ph.is_obstruent() && right.ph.is_obstruent() {
            let voiced = left.ph.def().voiced;
            left.ph = if right.ph.def().voiced { voiced_of(left.ph) } else { voiceless_of(left.ph) };
            // The d of pod tim, whose voice begins the long t (see below)
            let devoiced = voiced && !left.ph.def().voiced;
            left.voiced_onset =
                devoiced && left.word != right.word && left.ph == right.ph && left.ph.class() == PhClass::Stop;
        }
        // s, z before š ž č ć dž đ (s čim -> [ščim]); š, ž before ć, đ.
        if is_postalveolar(right.ph) {
            left.ph = match left.ph {
                Ph::S => Ph::Sh,
                Ph::Z => Ph::Zh,
                other => other,
            };
        }
        if matches!(right.ph, Ph::Tj | Ph::Dj) {
            left.ph = match left.ph {
                Ph::Sh => Ph::Sj,
                Ph::Zh => Ph::Zj,
                other => other,
            };
        }
        // Nasal place: n before k, g is velar; n before p, b is m.
        if left.ph == Ph::N {
            if matches!(right.ph, Ph::K | Ph::G) {
                left.ph = Ph::Ng;
            } else if matches!(right.ph, Ph::P | Ph::B) && left.word == right.word {
                left.ph = Ph::M;
            }
        }
    }

    // Two identical consonants across a clitic boundary are one long one (bez
    // zuba, iz sela, od toga). As one short one until 2026-12-29 iz sela was i
    // sela, and pod tim uvjetima po tim uvjetima (ISSUES.md I-315).
    let mut merged: Vec<Phone> = Vec::with_capacity(ph.len());
    for &phone in ph.iter() {
        match merged.last_mut() {
            Some(last)
                if last.ph == phone.ph && phone.ph.is_obstruent() && last.word != phone.word && bound(last, &phone) =>
            {
                *last = Phone {
                    word_start: last.word_start || phone.word_start,
                    is_long: true,
                    voiced_onset: last.voiced_onset,
                    ..phone
                };
            }
            _ => merged.push(phone),
        }
    }
    *ph = merged;
}

/// The prepositions s and k before a word that begins with the same sound, sa and ka
/// (Hrvatski pravopis, "Prijedlozi": sa before s, š, z, ž, ka before k, g). Written without
/// their vowel, as they are before a number (porasla s 17 na 18 eura) and where the writer
/// did not know better, they were lost in that sound (ISSUES.md I-315).
fn with_vowel(words: &mut [Word]) {
    for i in 1..words.len() {
        let (before, after) = words.split_at_mut(i);
        let (word, next) = (&mut before[i - 1], &after[0]);
        let vowel = match word.w[..] {
            ['s'] => matches!(next.w.first(), Some('s' | 'š' | 'z' | 'ž')),
            ['k'] => matches!(next.w.first(), Some('k' | 'g')),
            _ => false,
        };
        if vowel && !word.letter_name && !word.elided && !next.break_before {
            word.w.push('a');
        }
    }
}

pub(super) fn process(
    frontend: &Frontend,
    text: &[char],
    punct: Punctuation,
    letter_sounds: bool,
    word_pauses: bool,
) -> Utterance {
    let lexicon = frontend.lexicon;
    let mut utt = Utterance { word_pauses, ..Utterance::default() };
    let tokens = tokenize(&cyrillic::to_latin(text), &Words);
    // A name with inner capitals that a lexicon knows as one word stays one
    // word: TikTok and TikToka (the built-in lexicon's Tȉktok), PowerPoint
    // and JavaScript (the English table), or the user's own entry.
    let tokens = join_camel(tokens, syllable_count, |spelled| {
        let mut probe = Word::new(spelled);
        rewrite_foreign(&mut probe);
        let w = &probe.w[..];
        frontend.user_exact.contains_key(w)
            || lexicon.exact.contains_key(w)
            || frontend.user_stem_matches(w)
            // TifloNova and tiflonova share the component boundary below.
            || starts_with(w, "tiflo")
            || english_word(spelled, english_spelling(spelled)).is_some()
    });
    let mut words = split_tiflo(frontend, expand_words(tokens, &Words, letter_sounds));
    if words.is_empty() {
        return utt;
    }
    with_vowel(&mut words);

    // ---- Per-word analysis: phones and lexical stress ----
    // A command opens its clause, alone or after a word like these ("Ne
    // zaboravi", "I potvrdi", "Molim potvrdi", "Potom zadrži tipku"; a
    // gesture's "Dvaput dodirni i zadrži": ISSUES.md I-76); see
    // StressRules::form_of.
    const OPENERS: &[&str] = &[
        "ne", "i", "a", "pa", "te", "ili", "ali", "da", "zatim", "onda", "sada", "sad", "molim", "molimo", "odmah",
        "prvo", "nemoj", "dvaput", "triput", "potom", "najprije", "najpre", "hajde", "ajde", "daj", "barem",
        "obavezno", "svakako",
    ];
    // "Dugo pritisni i zadrži", "Kratko dodirni": dugo and kratko open a
    // command only before the verb of a gesture. Elsewhere they are a
    // narrative's adverbs (Kratko zaključi da je sve u redu) or an adjective
    // (Dugo odgovori nisu stizali)
    #[rustfmt::skip]
    const GESTURES: &[&str] = &[
        "pritisni", "pritisnite", "dodirni", "dodirnite", "drži", "držite", "zadrži", "zadržite", "klikni",
        "kliknite", "kucni", "kucnite",
    ];
    // A command's object may stand between a word of sequence at the head
    // and the command (Dodirni stavku, zatim je zadrži; Upiši lozinku, a onda
    // je ponovi). Only the verbs whose third person is apart from their
    // command are read so: "je" is as well the auxiliary before a noun
    // spelled like a command (Zatim je prijavi dodao novi dokaz)
    const SEQUENCE: &[&str] = &["zatim", "onda", "potom", "pa", "i", "te", "ili", "odmah", "sada", "sad"];
    // Commands that are no third person as well (pritisne, upiše, odabere),
    // besides those in a consonant and -ni (dodirni, klikni, stisni)
    #[rustfmt::skip]
    const COMMANDS_ONLY: &[&str] = &[
        "upiši", "napiši", "odaberi", "izaberi", "unesi", "povuci", "prijeđi", "uđi", "izađi", "idi", "dođi", "pošalji",
        "uzmi", "reci", "kreni", "pokreni", "stani", "skini", "prekini", "okreni", "pričekaj", "pokušaj", "kopiraj", "pređi",
        "sačekaj",
    ];
    // ... and the third persons in a consonant and -ni (On objasni i ponovi)
    const THIRD_PERSONS_IN_NI: &[&str] = &["objasni", "razjasni", "pojasni", "kazni", "zakasni", "isprazni"];
    // Words a command opening its clause is spelled like, though they are
    // none: pronouns, determiners and the adjectives that most often open a
    // sentence. A name in -i (Toni dođe i uključi) still counts as a command;
    // the -i after it is then read as before the round of 2026-12-10, like
    // the command
    #[rustfmt::skip] // rows of words
    const NOT_COMMANDS: &[&str] = &[
        "svi", "oni", "ovi", "mi", "vi", "ti", "koji", "neki", "svaki", "sami", "ljudi", "dani", "naši", "vaši", "moj",
        "tvoj", "svoj", "taj", "ovaj", "onaj", "kraj", "broj", "čiji", "nikoji", "ikoji", "isti", "drugi", "prvi",
        "treći", "zadnji", "posljednji", "poslednji", "sljedeći", "sledeći", "celi", "ostali", "novi", "stari", "mladi", "veliki", "mali", "glavni",
        "jedini", "pravi", "dobri", "cijeli", "mnogi", "brojni", "pojedini", "određeni",
    ];
    const NOT_AFTER_COMMAND: &[&str] =
        &["su", "nisu", "jesu", "neće", "bi", "bili", "bile", "mogu", "moraju", "trebaju", "imaju", "nemaju"];
    let spelling: Vec<Vec<char>> = words.iter().map(|word| word.w.clone()).collect();
    let mut opens_clause = true;
    // The clause opened with a word shaped like a command (Otvori, Pritisni,
    // Daj, Odaberite)
    let mut command_clause = false;
    let mut previous: Vec<char> = Vec::new();
    let mut before_previous: Vec<char> = Vec::new();
    let mut previous_at_head = false;
    let mut before_previous_at_head = false;
    for (i, word) in words.iter_mut().enumerate() {
        let next = spelling.get(i + 1);
        // Dogovori su potpisani, Izrazi nisu jasni: no command stands before
        // these, so the word is the noun (Zatvori će se sami is the future)
        // (gumb   Zatvori: a screen reader's item is a sentence of its own)
        opens_clause |= word.after_item && word.capitalized;
        let at_head = opens_clause && !next.is_some_and(|w| is_one_of(w, NOT_AFTER_COMMAND));
        opens_clause &= is_one_of(&word.w, OPENERS)
            || (is_one_of(&word.w, &["dugo", "kratko"]) && next.is_some_and(|w| is_one_of(w, GESTURES)));
        // A word shaped like a command (Otvori, Pritisni, Daj, Odaberite)
        let command_shaped = |w: &[char]| {
            w.len() > 2
                && ["i", "ite", "imo", "j", "jte", "jmo"].iter().any(|ending| ends_with(w, ending))
                && !is_one_of(w, NOT_COMMANDS)
        };
        // da zàvrši, ali ne zàvrši: the third person, though the clause has
        // not yet left its head ("Ne izgubi" alone stays the command). The
        // command after "samo" or "slobodno" opening the clause, after
        // "molim vas", and after a conjunction in a clause that opened with
        // a command (Samo isključi zvuk, Molim vas proslijedi poruku,
        // Pritisni tipku i uključi zvuk; but On samo ùključi, On vas ùključi:
        // the review of the round of 2026-12-10); see VerbCue. The review of
        // the round of 2026-12-17 (ISSUES.md I-76): a name with a capital
        // inside the clause is a button's or a menu item's (Kliknite Dovrši,
        // Odaberite Zadrži obje datoteke); a conjunction right after a
        // command that is no third person joins a second one wherever the
        // first stands (Za više opcija dodirni i zadrži; but On razmisli i
        // zàključi, Dugo radi i zàvrši, whose first verb is as well a third
        // person); a command clause, or an exclamation still at its head,
        // keeps its command after "ne" (Pazi i ne ponovi grešku, I ne ponovi
        // to više!); before "li" the verb is a condition's (Ponovi li se
        // pogreška, Izgubimo li)
        let command_only = |w: &[char]| {
            is_one_of(w, COMMANDS_ONLY)
                || (w.len() > 4
                    && ends_with(w, "ni")
                    && !is_vowel_letter(w[w.len() - 3])
                    && !is_one_of(w, THIRD_PERSONS_IN_NI))
        };
        let label = i > 0 && word.capitalized && !word.all_caps;
        let joins = is_one_of(&previous, &["i", "pa", "te", "ili"]);
        let negated = is_one_of(&previous, &["ne"]) && i > 1;
        let forbids = negated && (command_clause || (at_head && punct == Punctuation::Exclamation));
        let object = is_one_of(&previous, &["je", "ga", "ih", "ju"])
            && before_previous_at_head
            && is_one_of(&before_previous, SEQUENCE);
        let verb_cue = if label || forbids {
            VerbCue::Command
        } else if is_one_of(&previous, &["da"]) || negated || next.is_some_and(|w| eq(w, "li")) {
            VerbCue::Present
        } else if (previous_at_head && is_one_of(&previous, &["samo", "slobodno"]))
            || (eq(&previous, "vas") && is_one_of(&before_previous, &["molim", "molimo"]))
            || (command_clause && (joins || eq(&previous, "a")))
            || (joins && command_only(&before_previous))
            || object
            // Ti ponovi za mnom: the pronoun has no third person after it
            // (ti rasporedi, those schedules, is the one noun so spelled)
            || (i == 1 && eq(&previous, "ti") && !eq(&word.w, "rasporedi"))
        {
            VerbCue::Command
        } else if is_one_of(&word.w, &["uključi", "isključi", "preskoči"]) {
            if !at_head && switches_on_its_own(&spelling[..i]) { VerbCue::Present } else { VerbCue::Command }
        } else if spelling.len() == 1 {
            VerbCue::Alone
        } else {
            VerbCue::None
        };
        analyze(frontend, word, i == 0, at_head, verb_cue);
        if at_head && !opens_clause {
            command_clause = command_shaped(&word.w);
        }
        before_previous = std::mem::replace(&mut previous, word.w.clone());
        before_previous_at_head = std::mem::replace(&mut previous_at_head, at_head);
    }
    // Once more: the analysis writes the letters as they are read (by as bi).
    // The readings below ask for ijekavian words, so an ekavian or ikavian one
    // stands here as that (lepa vremena is lijepa vremena)
    let spelling: Vec<Vec<char>> =
        words.iter().map(|word| frontend.lexicon.ijekavian.get(&word.w).unwrap_or(&word.w).clone()).collect();
    let count = words.len();
    let is = |i: usize, list: &[&str]| is_one_of(&spelling[i], list);

    // ---- Clitics and phrase-level accent shifts ----
    for (i, word) in words.iter_mut().enumerate() {
        // Letter names are always full words ("u" in USB is not the
        // preposition, "te" in TV is not the pronoun). A joined compound
        // component likewise retains its independent accent.
        if word.nuclei.is_empty() || word.explicit_stress || word.letter_name || word.joined {
            continue;
        }
        let proclitic = is(i, PROCLITICS) && !(is(i, &["niz"]) && !preposition_niz(&spelling, i));
        let enclitic = is(i, ENCLITICS);
        if proclitic && i + 1 < count {
            word.clitic = true;
            if is(i, &["niz"]) {
                word.shorten(); // the length is the noun's
            }
        } else if enclitic && i > 0 && !stressed_pronoun(&spelling, i) {
            // Enclitics cannot open a clause; there the same form is a full
            // word ("Ti si...", "Je li..."). They have no length either: the
            // long vowel of the pronouns tȋ, mȋ is not that of the dative
            // clitics ("Kažem ti", "Daj mi").
            word.clitic = true;
            word.shorten();
        } else if proclitic || enclitic || is(i, FUNCTION_WORDS) {
            word.prominence = 1;
        }
        if word.clitic {
            word.prominence = 0;
        }
    }

    // "Novi Sad": the town has the long falling sȃd (Nȍvī Sȃd, Novog Sáda),
    // the adverb the short sȁd. The adverb is the far commoner word and
    // keeps the lexicon's short vowel on its own; only after "novi" is the
    // town meant.
    for (i, next) in words.iter_mut().enumerate().skip(1) {
        if is(i - 1, &["novi", "novog", "novoga", "novom", "novome", "novim"])
            && is(i, &["sad", "sada", "sadu", "sadom"])
            && !next.explicit_stress
            && !next.nuclei.is_empty()
        {
            next.set_long(0, true);
            next.stress = Some(0);
            next.accent = if next.nuclei.len() == 1 { Accent::Falling } else { Accent::Rising };
        }
    }

    for (i, word) in words.iter_mut().enumerate() {
        if is(i, &["boli", "bole"])
            && !word.explicit_stress
            && !word.user_accent
            && word.nuclei.len() == 2
            && boli_is_verb(&spelling, i)
        {
            word.set_long(0, false);
            word.stress = Some(0);
            word.accent = Accent::Rising;
        }
    }

    // After a number the thousand words stand in the genitive plural, whose
    // accent is not the dictionary form's: pet tȉsūćā, sto hȉljādā (tìsuća,
    // hȉljada). On their own and after one to
    // four (tisuća, tisuću, dvije tisuće) they keep the lexicon's accent.
    for (i, next) in words.iter_mut().enumerate().skip(1) {
        let syllables = next.nuclei.len();
        if next.explicit_stress || syllables < 2 || !is(i - 1, COUNTING_NUMBERS) {
            continue;
        }
        if is(i, &["tisuća", "hiljada"]) {
            next.stress = Some(0);
            next.accent = Accent::Falling;
        }
    }

    homographs(frontend, &mut words, &spelling, punct);
    readings_of_the_queue_of_2026_12_22(frontend, &mut words, &spelling);
    readings_of_the_queue_of_2026_12_23(&mut words, &spelling);
    readings_of_the_third_queue_of_2026_12_23(&mut words, &spelling);
    readings_of_the_queue_of_2026_12_25(&mut words, &spelling, punct);
    readings_of_the_queue_of_2026_12_26(&mut words, &spelling);
    half_or_pole(&mut words, &spelling);
    letters_and_zeros(&mut words, &spelling);

    for i in 1..count {
        let (before, after) = words.split_at_mut(i);
        let (word, next) = (&mut before[i - 1], &mut after[0]);
        if !word.clitic || next.clitic || next.nuclei.is_empty() || next.explicit_stress || next.letter_name {
            continue;
        }
        if is(i - 1, &["ne"]) {
            // "znati" hands its accent over in every person: nè znam, nè
            // znamo, nè znaju. The other verbs of more syllables keep theirs
            // (ne mȍgu), as Croatian has it (the maintainer, 26 December 2026).
            if (next.nuclei.len() == 1 && next.prominence > 0) || is(i, &["znamo", "znate", "znaju", "znajući"]) {
                // The two are then one word, "neznam", in timing as well.
                take_accent(word, next);
                next.joined = true;
                next.prominence = word.prominence;
                next.shorten();
            }
        }
    }

    drop_lengths_after_the_accent(frontend, &mut words);
    ensure_accent(&mut words);
    let word_is_clitic = finish_utterance(&mut words, punct, |w: &[char]| is_one_of(w, QUESTION_WORDS), true, &mut utt);
    assimilate(&mut utt.phones, &word_is_clitic);
    utt
}
