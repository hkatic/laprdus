//! One clause of Bosnian text to phones: the lexical
//! stress of every word, the clitics, the accents that depend on the words
//! around a word, and the sound changes between words.

use super::english::{english_entry, english_rule, english_spelling, english_word};
use super::frontend::Frontend;
use super::lexicon::Entries;
use super::phonemize::{phonemize, syllable_count};
use super::stress::{StressResult, StressRules};
use super::words::{
    COUNTING_NUMBERS, ENCLITICS, FUNCTION_WORDS, NE_SHIFT_VERBS, PROCLITIC_SHIFT_HOSTS, PROCLITICS, QUESTION_WORDS,
    SHIFTING_PREPOSITIONS, Words,
};
use crate::formant::phones::{Accent, Ph, Phone};
use crate::prosody::Utterance;
use crate::text::frontend::Word;
use crate::text::frontend::letters::{
    MARK_FALL, MARK_LONG, MARK_RISE, MARK_STRESS, ends_with_any, eq, is_one_of, is_vowel_letter, starts_with,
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

/// Puts the stress a rule found on the word.
fn apply(word: &mut Word, r: StressResult) {
    word.stress = usize::try_from(r.nucleus).ok();
    word.accent = r.accent;
    if r.is_long {
        word.set_long(usize::try_from(r.nucleus).unwrap_or(usize::MAX), true);
    }
    if let Ok(after) = usize::try_from(r.long_after) {
        word.set_long(after, true);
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

/// The phones and the lexical stress of one word. `first` says the word
/// opens the clause, `at_head` that only words a command may follow stand
/// before it.
fn analyze(frontend: &Frontend, word: &mut Word, first: bool, at_head: bool) {
    let lexicon = frontend.lexicon;
    let user_verbs = frontend.user_verbs();
    phonemize(word);
    let n = word.nuclei.len();
    if n == 0 {
        word.clitic = true;
        word.prominence = 0;
        return;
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
            if StressRules::new(word, at_head, user_verbs).verb_form_in(verbs, &mut r) {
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
            for len in (shortest..=word.w.len()).rev() {
                let prefix = &word.w[..len];
                entry = frontend.user_stems.get(prefix).copied();
                word.user_accent |= entry.is_some();
                if entry.is_none() && !command_at_head {
                    entry = lexicon.stems.get(prefix).copied();
                }
                if entry.is_some() {
                    break;
                }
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
        let native = StressRules::new(word, at_head, user_verbs).derivation();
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
        let rules = StressRules::new(word, at_head, user_verbs);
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

/// Bosnian keeps the long nȃs at the head of a clause and in "i nas".
const STRESSED_NAS_AT_HEAD: bool = true;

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
/// It stays the noun after a preposition (Sjedni na kraj klupe) or a
/// determiner (Svaki kraj), and as a predicate after to, ovo, ono with the
/// copula (To je kraj njega kao političara, Ovo je kraj nje).
///
/// nas is short, as the clitic is (On će nas uništiti), and the stressed nȃs
/// after a preposition (bez nas, za nas, kod nas, kraj nas where kraj is the
/// preposition; Školski rječnik nȃs/nas), as the maintainer marks them.
/// Croatian has the short nas everywhere else (a listener's request, the
/// lexicon); Serbian and Bosnian keep the long nȃs they had at the head of a
/// clause, where no clitic stands (Nas zanima vaše mišljenje), and in "i nas",
/// "ni nas" at its end (Pozvali su i nas). vas stays as it was (the
/// maintainer's decision of 22 December 2026).
fn kraj_and_nas(frontend: &Frontend, words: &mut [Word], spelling: &[Vec<char>]) {
    const GENITIVE_PRONOUNS: &[&str] = &["mene", "tebe", "njega", "nje", "nas", "vas", "njih", "sebe"];
    // Of these verbs the noun kraj cannot be the subject
    #[rustfmt::skip] // rows of verbs, ijekavian and ekavian
    const POSITION: &[&str] = &[
        "sjesti", "sjest", "sjednem", "sjedneš", "sjedne", "sjednemo", "sjednete", "sjednu", "sjedni", "sjednite",
        "sjeo", "sjela", "sjeli", "sjele", "sesti", "sest", "sednem", "sedne", "sedni", "sednite", "seo", "sela", "seli",
        "sjediti", "sjedim", "sjediš", "sjedi", "sjedimo", "sjedite", "sjede", "sjedio", "sjedila", "sjedili",
        "sjedile", "sjedeći", "sedeti", "sedim", "sediš", "sedi", "sedimo", "sedite", "sede", "sedeo", "sedela",
        "sedeli", "sedele", "stajati", "stojim", "stojiš", "stoji", "stojimo", "stojite", "stoje", "stajao",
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
        "njen", "njezin", "njihov", "cijeli", "ceo", "čitav", "sretan", "srećan", "tužan", "pravi", "novi", "drugi",
        "isti", "kakav", "takav",
    ];
    const DEMONSTRATIVES: &[&str] = &["to", "ovo", "ono"];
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
        if !eq(&spelling[i], "nas") || given(&words[i]) {
            continue;
        }
        // (za sve nas, od sve nas: "all of us" after a preposition)
        let behind = if i >= 2 && is_one_of(&spelling[i - 1], &["sve", "svih"]) { i - 2 } else { i.wrapping_sub(1) };
        let after_preposition = i > 0
            && behind < i
            && is_one_of(&spelling[behind], QUEUE_PREPOSITIONS)
            && (preposition[behind] || !eq(&spelling[behind], "kraj"));
        let stressed =
            STRESSED_NAS_AT_HEAD && (i == 0 || (i + 1 == count && is_one_of(&spelling[i - 1], &["i", "ni"])));
        if after_preposition || stressed {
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
        "objav", "podijel", "podel", "dijeljen", "deljen", "lajk", "komentar", "komentir", "komentiš", "facebook",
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
        "javni", "ovaj", "taj", "današnji", "jučerašnji", "jedan", "neki", "ovakav", "kratki", "cijeli", "ceo", "kroz",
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
        "gledatelje", "gledaoce", "posjetitelje", "posetioce", "mlade", "sve",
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
        "ponedj", "poned", "utor", "srijed", "sreda", "srede", "sredu", "sredom", "četvrt", "subot", "nedjelj",
        "nedelj",
    ];
    let word = &words[i];
    let begins = |k: usize, list: &[&str]| list.iter().any(|&beginning| starts_with(&spelling[k], beginning));
    let day = |k: usize| k != i && words[k].capitalized && begins(k, DAYS);
    i > 0
        && word.capitalized
        && !word.all_caps
        && !word.after_opening
        && !begins(i - 1, &["velik", "crn", "svet"])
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
        "svetog", "svetoga", "svetom", "svetome", "svetim", "brata", "bratu", "bratom", "sina", "sinu", "sinom", "dragi",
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
        "razume", "prati", "hvali", "pohvali", "ostavi", "ostavlj", "prevari", "vara", "dove", "treba", "nađ",
        "našao", "našl", "pronađ", "pronaš", "spomen", "spominj", "čuj", "čul", "čuo", "čuti", "podrž", "zamoli",
        "moli", "probudi", "blokira", "kontaktira", "poštuj", "cijeni", "ceni", "spasi", "znam", "znaš", "znat", "znao", "naći",
        "pronaći",
    ];
    // Verbs with "se" and the genitive
    const OF_WHOM: &[&str] =
        &["sjeć", "seća", "sjeti", "seti", "boj", "plaš", "srami", "stid", "odrek", "riješi", "reši"];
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

/// pita is the verb, pȋtā of pítati, unless the clause shows the pie, pȉta
/// (the accent queue of 21 December 2026, ISSUES.md I-78). The verb is by
/// far the commoner one, in the Croatian hr500k (CLARIN.SI 11356/1792) all 8
/// tokens, and the default. The pie is read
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

/// The spellings of two words that the clause tells apart: navodi and
/// navode, pita.
fn homographs(words: &mut [Word], spelling: &[Vec<char>], punct: Punctuation) {
    let count = words.len();
    let fixed = |word: &Word| word.explicit_stress || word.user_accent || word.letter_name;

    // návodi, návode, the plural of návod, versus nàvodī, nàvodē of navòditi
    // (the accent queue of 21 December 2026, ISSUES.md I-78; the rule is the
    // Croatian one of I-76 with this language's words). The verb is the
    // commoner one, all 47 tokens of SETimes.SR (CLARIN.SI 11356/1843), and
    // the default, at the head of a clause too (Navodi se da, Navode kako).
    // The noun is read where the clause shows it:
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
            "zvaničn", "nezvaničn", "služben", "tačn", "netačn", "točn", "netočn", "lažn", "istinit", "neistinit",
            "sporn", "naveden", "iznesen", "objavljen", "spomenut", "citiran", "pojedin", "određen", "ozbiljn", "tešk",
            "neutemeljen", "provjeren", "neprovjeren", "nepotvrđen", "anonimn", "takozvan", "gornj", "sljedeć",
            "navodn", "ključn", "glavn", "osnovn", "najnovij", "preliminarn", "neosnovan", "žalben", "zajedničk",
            "policijsk", "sudsk", "tužilačk", "tužiteljsk", "optužničk", "političk", "stranačk", "opozicion", "sledeć",
        ];
        // Whose claims: with -i they agree (ruski navodi, raniji navodi);
        // with -e they are also a country or an adverb (iz Njemačke navode,
        // kasnije navode), so there they only stand between the claims and
        // the verb that governs them (odbacio je ruske navode)
        #[rustfmt::skip]
        const ORIGINS: &[&str] = &[
            "ranij", "kasnij", "rusk", "ukrajinsk", "američk", "britansk", "njemačk", "francusk", "talijansk", "grčk",
            "tursk", "srpsk", "hrvatsk", "bosansk", "slovensk", "mađarsk", "izraelsk", "palestinsk", "iransk",
            "kinesk", "evropsk", "zapadn", "stran", "domać",
        ];
        #[rustfmt::skip]
        const WHOSE: &[&str] = &[
            "optužnice", "optužbe", "tužbe", "medija", "policije", "opozicije", "advokata", "žalbe", "prijave",
            "odbrane", "tužilaštva", "tužioca", "tužitelja", "svedoka", "svjedoka",
        ];
        // What is done with claims: odbaciti, demantovati, opovrgnuti,
        // potvrditi, negirati, komentarisati, proveriti, provjeriti, ispitati,
        // izneti, iznijeti, istražiti, osporiti, ponoviti, preneti, prenijeti,
        // pobiti, poreći, sadržati
        const CLAIM_I: &[&str] =
            &["odbac", "potvrd", "prover", "provjer", "istraž", "ospor", "ponov", "objav", "prihvat"];
        #[rustfmt::skip]
        const CLAIM_A: &[&str] = &[
            "demantov", "demantir", "negir", "komentaris", "komentir", "opovrgav", "osporav", "proverav", "provjerav",
            "ponavlj", "sadržav",
        ];
        #[rustfmt::skip]
        const CLAIM_FORMS: &[&str] = &[
            "odbacuje", "odbacuju", "odbacujem", "odbacujemo", "potvrđuje", "potvrđuju", "potvrđujem", "potvrđujemo",
            "istražuje", "istražuju", "ispituje", "ispituju", "ispitao", "ispitala", "ispitali", "ispitati", "iznio",
            "iznijela", "iznijeli", "iznosi", "iznose", "iznijeti", "izneo", "iznela", "izneli", "izneti", "preneo",
            "prenela", "preneli", "preneti", "demantuje", "demantuju", "komentariše", "komentarišu", "prenio",
            "prenijela", "prenijeli", "prenosi", "prenose", "prenijeti", "pobio", "pobila", "pobili", "pobija",
            "pobijaju", "pobiti", "porekao", "porekla", "porekli", "poriče", "poriču", "poreći", "opovrgnuo",
            "opovrgnula", "opovrgnuli", "opovrgao", "opovrgla", "opovrgli", "opovrgnuti", "odbio", "odbila", "odbili",
            "odbija", "odbijaju", "odbiti", "sadrži", "sadrže",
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
                        "čemu", "čega", "čime", "čim", "kome", "komu", "kom", "koga", "ko", "tko", "šta", "što", "gde",
                        "gdje",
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
            left.ph = if right.ph.def().voiced { voiced_of(left.ph) } else { voiceless_of(left.ph) };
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

    // Two identical consonants across a clitic boundary merge (bez zuba,
    // iz sela, od toga).
    let mut merged: Vec<Phone> = Vec::with_capacity(ph.len());
    for &phone in ph.iter() {
        match merged.last_mut() {
            Some(last)
                if last.ph == phone.ph && phone.ph.is_obstruent() && last.word != phone.word && bound(last, &phone) =>
            {
                *last = Phone { word_start: last.word_start || phone.word_start, ..phone };
            }
            _ => merged.push(phone),
        }
    }
    *ph = merged;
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
            || english_word(spelled, english_spelling(spelled)).is_some()
    });
    let mut words = expand_words(tokens, &Words, letter_sounds);
    if words.is_empty() {
        return utt;
    }

    // ---- Per-word analysis: phones and lexical stress ----
    // A command opens its clause, alone or after a word like these ("Ne
    // zaboravi", "I potvrdi", "Molim potvrdi"); see StressRules::form_of.
    const OPENERS: &[&str] = &[
        "ne", "i", "a", "pa", "te", "ili", "ali", "da", "zatim", "onda", "sada", "sad", "molim", "molimo", "odmah",
        "prvo", "nemoj",
    ];
    let mut opens_clause = true;
    for (i, word) in words.iter_mut().enumerate() {
        let at_head = opens_clause;
        opens_clause &= is_one_of(&word.w, OPENERS);
        analyze(frontend, word, i == 0, at_head);
    }
    let count = words.len();
    let spelling: Vec<Vec<char>> = words.iter().map(|word| word.w.clone()).collect();
    let is = |i: usize, list: &[&str]| is_one_of(&spelling[i], list);

    // ---- Clitics and phrase-level accent shifts ----
    for (i, word) in words.iter_mut().enumerate() {
        // Letter names are always full words ("u" in USB is not the
        // preposition, "te" in TV is not the pronoun). A joined compound
        // component likewise retains its independent accent.
        if word.nuclei.is_empty() || word.explicit_stress || word.letter_name || word.joined {
            continue;
        }
        let proclitic = is(i, PROCLITICS);
        let enclitic = is(i, ENCLITICS);
        if proclitic && i + 1 < count {
            word.clitic = true;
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

    homographs(&mut words, &spelling, punct);
    readings_of_the_queue_of_2026_12_22(frontend, &mut words, &spelling);
    readings_of_the_queue_of_2026_12_23(&mut words, &spelling);

    // After a number the thousand words stand in the genitive plural, whose
    // accent is not the dictionary form's: pet tȉsūćā, sto hȉljādā (tìsuća,
    // hȉljada), pet milijúnā, pet milijárdī. On their own and after one to
    // four (tisuća, tisuću, dvije tisuće) they keep the lexicon's accent.
    for (i, next) in words.iter_mut().enumerate().skip(1) {
        let syllables = next.nuclei.len();
        if next.explicit_stress || syllables < 2 || !is(i - 1, COUNTING_NUMBERS) {
            continue;
        }
        if is(i, &["tisuća", "hiljada"]) {
            next.stress = Some(0);
            next.accent = Accent::Falling;
            for k in 1..syllables {
                next.set_long(k, true);
            }
        } else if is(i, &["milijuna", "miliona", "milijardi", "bilijuna", "biliona"]) {
            next.set_long(syllables - 1, true);
        }
    }

    for i in 1..count {
        let (before, after) = words.split_at_mut(i);
        let (word, next) = (&mut before[i - 1], &mut after[0]);
        if !word.clitic || next.clitic || next.nuclei.is_empty() || next.explicit_stress || next.letter_name {
            continue;
        }
        if is(i - 1, &["ne"]) {
            // "znati" hands its accent over in every person, as in Croatian:
            // nè znam, nè znamo, nè znaju.
            if (next.nuclei.len() == 1 && next.prominence > 0)
                || is(i, &["znamo", "znate", "znaju", "znajući"])
                || is(i, NE_SHIFT_VERBS)
            {
                // The two are then one word, "neznam", in timing as well.
                take_accent(word, next);
                next.joined = true;
                next.prominence = word.prominence;
            }
        } else if word.nuclei.len() == 1 && is(i - 1, SHIFTING_PREPOSITIONS) && is(i, PROCLITIC_SHIFT_HOSTS) {
            take_accent(word, next);
        }
    }

    ensure_accent(&mut words);
    let word_is_clitic = finish_utterance(&mut words, punct, |w: &[char]| is_one_of(w, QUESTION_WORDS), true, &mut utt);
    assimilate(&mut utt.phones, &word_is_clitic);
    utt
}
